//! Live proof of the reminder HTTP API against the running host — the
//! whole point of which is that a program, not a model, decides.
//!
//! It mints a real automation key, drives the three routes with `reqwest`
//! the way a cron job would, and checks the rows that actually landed. It
//! also asserts the two refusals that make the key safe to hand out: the
//! key's own short code must NOT be redeemable over the network, and a
//! request with no key at all must be turned away.
//!
//! #[ignore] — needs the host app running on this machine.
use kinai::config::AppConfig;
use kinai::db::HOST_PEER;

async fn open_db() -> kinai::db::Db {
    kinai::db::Db::open(AppConfig::config_dir().join("kinai.db"))
        .await
        .expect("open the host's live database")
}

async fn open_pool() -> sqlx::SqlitePool {
    let path = AppConfig::config_dir().join("kinai.db");
    sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(2)
        .connect(&format!("sqlite://{}", path.display()))
        .await
        .expect("open pool on the host's live database")
}

#[tokio::test]
#[ignore = "live: requires the KinAI host app to be running"]
async fn a_script_can_write_a_reminder_without_talking_to_a_model() {
    let cfg = AppConfig::load_or_default();
    let db = open_db().await;
    let pool = open_pool().await;
    let base = format!("http://127.0.0.1:{}", cfg.host.port);
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .unwrap();

    let key = kinai::network::invite::create_scoped(
        &pool,
        &cfg,
        "reminders api live test",
        1,
        kinai::auth::AUTOMATION_SCOPE,
        HOST_PEER,
    )
    .await
    .expect("mint an automation key");

    // How many the host bucket already holds — this is the family's real
    // database, so assert on deltas, never on absolute counts.
    let before: Vec<String> =
        db.list_reminders(HOST_PEER).await.unwrap().into_iter().map(|r| r.id).collect();

    // ---- 1. No key at all is turned away. ----
    let anon = http.get(format!("{base}/v1/reminders")).send().await.expect("GET");
    assert_eq!(anon.status().as_u16(), 401, "an unauthenticated read must be refused");

    // ---- 2. The key's short code is NOT redeemable over the network. ----
    // An automation token can act as the host, so a guessed code that
    // resolved to one would be an escalation past any family invite.
    let redeem = http
        .get(format!("{base}/v1/invite/redeem"))
        .query(&[("code", key.short_code.as_str())])
        .send()
        .await
        .expect("redeem");
    assert_eq!(
        redeem.status().as_u16(),
        404,
        "an automation key's code must look exactly like a code that does not exist"
    );

    // ---- 3. A refusal is a 422 with a stable machine code. ----
    let bad = http
        .post(format!("{base}/v1/reminders"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "text": "too soon", "in_minutes": 0 }))
        .send()
        .await
        .expect("POST");
    assert_eq!(bad.status().as_u16(), 422);
    let body: serde_json::Value = bad.json().await.expect("json body");
    assert_eq!(body["code"], "too_soon", "body was {body}");

    // A caller that names no time at all gets its own code.
    let nowhen = http
        .post(format!("{base}/v1/reminders"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "text": "when?" }))
        .send()
        .await
        .expect("POST");
    assert_eq!(nowhen.status().as_u16(), 422);
    let body: serde_json::Value = nowhen.json().await.unwrap();
    assert_eq!(body["code"], "no_when", "body was {body}");

    // ---- 4. The happy path. ----
    let created = http
        .post(format!("{base}/v1/reminders"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({
            "text": "test: take the bins out",
            "in_minutes": 90
        }))
        .send()
        .await
        .expect("POST");
    assert_eq!(created.status().as_u16(), 201, "created");
    let row: serde_json::Value = created.json().await.expect("json body");
    let id = row["id"].as_str().expect("an id").to_string();
    println!("[created] id={} due_local={} tz={}", &id[..8], row["due_local"], row["tz"]);

    // It landed in the HOST bucket — the one the Calendar reads. A cron
    // writing into its own invite's bucket instead would fire into nothing.
    assert_eq!(row["peer_id"], HOST_PEER, "an act_as:host key writes the host's calendar");
    assert_eq!(row["status"], "scheduled");

    // ---- 5. It is listed. ----
    let listed = http
        .get(format!("{base}/v1/reminders"))
        .bearer_auth(&key.jwt)
        .send()
        .await
        .expect("GET");
    assert_eq!(listed.status().as_u16(), 200);
    let rows: Vec<serde_json::Value> = listed.json().await.expect("json list");
    assert!(
        rows.iter().any(|r| r["id"] == id.as_str()),
        "the new reminder should be in the caller's own list"
    );

    // ---- 6. An unknown verb is a 422, not a 500. ----
    let oops = http
        .post(format!("{base}/v1/reminders/{id}/action"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "action": "cancel" }))
        .send()
        .await
        .expect("POST action");
    assert_eq!(oops.status().as_u16(), 422, "\"cancel\" is not one of the verbs");

    // ---- 6b. The alarm of a reminder that already exists can be changed —
    // and the value has to be said. ----
    let alarm = |body: serde_json::Value| {
        http.post(format!("{base}/v1/reminders/{id}/action"))
            .bearer_auth(&key.jwt)
            .json(&body)
            .send()
    };
    let silent = alarm(serde_json::json!({ "action": "alarm" })).await.expect("POST action");
    assert_eq!(silent.status().as_u16(), 422, "an alarm action without a value is refused");
    let odd = alarm(serde_json::json!({ "action": "alarm", "alarm": "siren" })).await.expect("POST action");
    assert_eq!(odd.status().as_u16(), 422, "an unknown alarm kind is refused");
    let on = alarm(serde_json::json!({ "action": "alarm", "alarm": "sound" })).await.expect("POST action");
    assert_eq!(on.status().as_u16(), 200);
    let on: serde_json::Value = on.json().await.expect("json");
    assert_eq!(on["reminder"]["alarm"], "sound");
    assert_eq!(
        db.get_reminder(HOST_PEER, &id).await.unwrap().expect("still there").alarm,
        "sound",
        "the stored row carries the alarm"
    );
    let off = alarm(serde_json::json!({ "action": "alarm", "alarm": "off" })).await.expect("POST action");
    assert_eq!(off.status().as_u16(), 200);
    let off: serde_json::Value = off.json().await.expect("json");
    assert_eq!(off["reminder"]["alarm"], "");
    let nobody = http
        .post(format!("{base}/v1/reminders/00000000-not-a-reminder/action"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "action": "alarm", "alarm": "both" }))
        .send()
        .await
        .expect("POST action");
    assert_eq!(nobody.status().as_u16(), 404, "an id that is not an open reminder is a 404");

    // ---- 6c. A script's long text is shortened cleanly, not refused. ----
    // Before 0.2.167 the API refused anything over 600 characters, so
    // scripts chopped their own text at 600 and the reminder ended in half
    // a word. Now up to 2,000 are kept, and past that the text ends after
    // a whole sentence or word with "…". Invented text, due far enough
    // away that it never fires.
    let sentence = "The test build reads long prompts a little faster than the last one did. ";
    let long_text = sentence.repeat(40); // ~2,900 characters
    let long = http
        .post(format!("{base}/v1/reminders"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "text": long_text, "in_minutes": 95 }))
        .send()
        .await
        .expect("POST");
    assert_eq!(long.status().as_u16(), 201, "a long text is accepted, not refused");
    let long_row: serde_json::Value = long.json().await.expect("json body");
    let kept = long_row["text"].as_str().expect("text").to_string();
    let kept_chars = kept.chars().count();
    println!("[long] sent {} chars, kept {kept_chars}", long_text.trim().chars().count());
    assert!(kept_chars <= 2000, "kept {kept_chars} characters");
    assert!(kept_chars > 1500, "most of the room is used, kept {kept_chars}");
    assert!(kept.ends_with(". …"), "ends after a whole sentence: …{}", &kept[kept.len() - 20..]);
    let long_id = long_row["id"].as_str().expect("an id").to_string();
    let long_gone = http
        .post(format!("{base}/v1/reminders/{long_id}/action"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "action": "delete" }))
        .send()
        .await
        .expect("POST action");
    assert_eq!(long_gone.status().as_u16(), 200);

    // ---- 7. Delete it again, and leave the database as we found it. ----
    let gone = http
        .post(format!("{base}/v1/reminders/{id}/action"))
        .bearer_auth(&key.jwt)
        .json(&serde_json::json!({ "action": "delete" }))
        .send()
        .await
        .expect("POST action");
    assert_eq!(gone.status().as_u16(), 200);

    let after: Vec<String> =
        db.list_reminders(HOST_PEER).await.unwrap().into_iter().map(|r| r.id).collect();
    assert_eq!(after, before, "the host's calendar is exactly as we found it");

    kinai::network::invite::revoke(&pool, &key.id).await.ok();
}
