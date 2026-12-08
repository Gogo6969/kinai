//! `/auto` and `/high` against the running host, as a family device sees
//! them: a new conversation is on auto, an everyday question is answered
//! by the fast model, one that needs working out by the high model, the
//! follow-up stays there, `/fast` and `/high` overrule auto, `/auto`
//! brings it back, and a conversation from before auto stays on fast.
//!
//! Needs the fast and the high (`balanced`) slot set up on the host.
//!
//!   cargo test --test auto_live -- --ignored --nocapture
//!
//! #[ignore] — needs the host app (0.2.162 or newer) running on this machine.
use futures_util::{SinkExt, StreamExt};
use kinai::config::AppConfig;
use kinai::network::protocol::Envelope;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message as WsMessage;

struct Answer {
    slot: String,
    auto: bool,
    model: String,
    total_ms: u64,
    content: String,
}

async fn wait_done<S>(source: &mut S, client_msg_id: &str, secs: u64) -> Option<Answer>
where
    S: StreamExt<Item = Result<WsMessage, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    let fut = async {
        while let Some(Ok(msg)) = source.next().await {
            if let WsMessage::Text(t) = msg {
                match serde_json::from_str::<Envelope>(&t) {
                    Ok(Envelope::AssistantDone { client_msg_id: id, message, metrics }) if id == client_msg_id => {
                        return Some(Answer {
                            slot: metrics.slot.clone(),
                            auto: metrics.auto,
                            model: metrics.model.clone(),
                            total_ms: metrics.total_ms as u64,
                            content: message.content,
                        });
                    }
                    Ok(Envelope::Error { message }) => {
                        println!("  [error frame] {message}");
                        return None;
                    }
                    _ => {}
                }
            }
        }
        None
    };
    tokio::time::timeout(Duration::from_secs(secs), fut).await.unwrap_or(None)
}

#[tokio::test]
#[ignore = "live: requires the KinAI host app to be running"]
async fn a_family_device_gets_auto_high_and_the_overrides() {
    let cfg = AppConfig::load_or_default();
    assert!(
        kinai::slash::auto_available(&cfg),
        "this test needs the fast and the high slot set up on the host"
    );
    let path = AppConfig::config_dir().join("kinai.db");
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(2)
        .connect(&format!("sqlite://{}", path.display()))
        .await
        .expect("open pool on the host's live database");
    let db = kinai::db::Db::open(path).await.expect("open the host's live database");

    let invite = kinai::network::invite::create(&pool, &cfg, "auto smoke", 1).await.expect("create invite");
    let peer = invite.short_code.clone();
    let url = invite.host_url.replace("kinai://", "");
    let (ws, _) = tokio_tungstenite::connect_async(&url).await.expect("host must be running for this test");
    let (mut sink, mut source) = ws.split();
    sink.send(WsMessage::Text(
        serde_json::to_string(&Envelope::Hello {
            token: invite.jwt.clone(),
            display_name: "Auto Smoke".into(),
            client_version: env!("CARGO_PKG_VERSION").into(),
            tz: String::new(),
        })
        .unwrap()
        .into(),
    ))
    .await
    .expect("send hello");
    let mut host_auto = None;
    while let Some(Ok(msg)) = source.next().await {
        if let WsMessage::Text(t) = msg {
            if let Ok(Envelope::Welcome { host_auto: a, .. }) = serde_json::from_str::<Envelope>(&t) {
                host_auto = Some(a);
                break;
            }
        }
    }
    println!("[welcome] host_auto={host_auto:?}");

    // A conversation the HOST has never seen: it makes the row itself, the
    // way it does for a family device's new chat.
    let fresh = uuid::Uuid::new_v4().to_string();
    // A conversation from before auto: no value in its row.
    let old = db.create_thread(&peer, Some("auto smoke, old")).await.expect("create thread");
    db.set_thread_active_slot(&peer, &old.id, None).await.expect("clear slot");

    let steps: Vec<(&str, &str, &str, &str, Option<bool>, &str)> = vec![
        // (name, thread, text, expected slot, expected auto, the reply must contain)
        ("everyday", &fresh, "Answer with one word: what colour is a ripe lime?", "fast", Some(true), ""),
        ("comparison", &fresh, "Compare a bicycle with a scooter for a 3 km commute, in two sentences.", "balanced", Some(true), ""),
        ("follow-up", &fresh, "And in the rain? One sentence.", "balanced", Some(true), ""),
        ("bare /fast", &fresh, "/fast", "", None, "**fast**"),
        ("after /fast", &fresh, "Compare tea with coffee in one sentence.", "fast", Some(false), ""),
        ("bare /auto", &fresh, "/auto", "", None, "Switched to **auto**"),
        ("after /auto", &fresh, "What is 17 * 23? Just the number.", "balanced", Some(true), "391"),
        ("/high with a question", &fresh, "/high Answer with one word: what colour is the sky on a clear day?", "balanced", Some(false), ""),
        ("old conversation", &old.id, "Compare tea with coffee in one sentence.", "fast", Some(false), ""),
    ];

    let mut wrong: Vec<String> = Vec::new();
    for (i, (name, thread, text, want_slot, want_auto, must_contain)) in steps.iter().enumerate() {
        let id = format!("auto-smoke-{i}");
        sink.send(WsMessage::Text(
            serde_json::to_string(&Envelope::SendMessage {
                thread_id: thread.to_string(),
                content: text.to_string(),
                sender: "Auto Smoke".into(),
                client_msg_id: id.clone(),
                attachments: vec![],
            })
            .unwrap()
            .into(),
        ))
        .await
        .expect("send message");
        match wait_done(&mut source, &id, 300).await {
            None => {
                println!("AUTO {name:<22} NO ANSWER");
                wrong.push(format!("{name}: no answer"));
            }
            Some(a) => {
                let line: String = a.content.trim().replace('\n', " ").chars().take(90).collect();
                let ok = a.slot == *want_slot
                    && want_auto.is_none_or(|w| w == a.auto)
                    && a.content.contains(must_contain)
                    && !a.content.trim().is_empty();
                println!(
                    "AUTO {name:<22} {} slot={:<8} auto={:<5} {:>6}ms {} | {line}",
                    if ok { "ok  " } else { "WRONG" },
                    if a.slot.is_empty() { "-" } else { &a.slot },
                    a.auto,
                    a.total_ms,
                    a.model
                );
                if !ok {
                    wrong.push(format!("{name}: slot={} auto={} (wanted {want_slot} {want_auto:?})", a.slot, a.auto));
                }
            }
        }
    }
    let stored = db.thread_active_slot(&peer, &fresh).await.ok().flatten();
    println!("[stored] the new conversation's setting at the end: {stored:?}");

    db.delete_thread(&peer, &fresh).await.ok();
    db.delete_thread(&peer, &old.id).await.ok();
    kinai::network::invite::revoke(&pool, &invite.id).await.ok();

    assert_eq!(host_auto, Some(true), "the host must say it knows /auto");
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(stored.as_deref(), Some("balanced"), "the last command was /high");
}
