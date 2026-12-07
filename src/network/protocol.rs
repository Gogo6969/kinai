//! Envelope shared between Host and Client over WebSocket.

use serde::{Deserialize, Serialize};

use crate::db::{Message, ThreadMeta};
use crate::tools::loop_pipeline::ToolEvent;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnMetricsWire {
    pub first_token_ms: u64,
    pub total_ms: u64,
    pub output_tokens: u64,
    pub tps: f64,
    /// LLM model id that produced this reply (e.g. "olares/gpt-oss-20b").
    /// Empty when the turn was a slash command (no model involved).
    /// Surfaced in the per-message metrics row so users can tell at a
    /// glance which model answered — especially relevant with the
    /// fast/deep dual-slot routing introduced in v0.2.25.
    #[serde(default)]
    pub model: String,
    /// Slot label: "fast", "deep", or "" when not applicable.
    #[serde(default)]
    pub slot: String,
    /// True when the conversation was on auto and KinAI chose `slot` for
    /// this message (0.2.162+). Lets the composer keep saying "auto"
    /// while the badge names the model that answered.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto: bool,
    /// Id of the user message this reply answered (fact-check pairing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question_msg_id: Option<String>,
}

/// One active model slot as advertised to clients in `Welcome`. Clients
/// have no local LLM config, so without this they can't know which
/// `/fast` / `/balanced` / `/deep` switches the host actually serves —
/// the slash menu on client peers stayed empty (0.2.79 bug).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostSlotWire {
    /// Slot slug: "fast", "balanced", or "deep".
    pub slug: String,
    /// Model id served by that slot (e.g. "Laguna-XS-2.1") — shown in
    /// the client's slash-menu entry. Informational only.
    pub model: String,
    /// Whether the slot's model server answered a liveness probe at
    /// connect time. `None` = unknown (older host, or probe skipped).
    /// Connect-time snapshot only — mid-session outages are handled by
    /// the turn-level failover, not by refreshing this flag.
    #[serde(default)]
    pub alive: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Envelope {
    Hello {
        token: String,
        display_name: String,
        client_version: String,
        /// IANA zone of the client machine ("Europe/Berlin"), so reminders
        /// fire at the member's local time. Empty on older clients or when
        /// the OS lookup fails; the host validates it before use.
        #[serde(default)]
        tz: String,
    },
    Welcome {
        family_name: String,
        host_version: String,
        /// The model the host is serving — surfaced read-only on the client so
        /// users can see what's actually running, but never expose anything
        /// they could use to override the host.
        #[serde(default)]
        host_model: String,
        /// Search engine the host has configured (`duckduckgo` / `exa`). Same
        /// rationale — informational only.
        #[serde(default)]
        host_search_engine: String,
        /// One-line label for the vision setup ("Gemini 2.5 Flash",
        /// "Local llava", "off"). Empty / "off" means the host can't
        /// process image attachments — clients use this to disable the
        /// image-attach button preemptively rather than letting the
        /// user paste an image and get a wire-time error.
        #[serde(default)]
        host_vision: String,
        /// `@username` of the host's Telegram bot, or empty string when
        /// the host hasn't configured one yet. Clients display this so
        /// the family member knows which bot to expect when scanning
        /// the QR; it also gates the "Connect Telegram" button on the
        /// client (no bot configured → no point pairing).
        #[serde(default)]
        host_telegram_bot: String,
        /// Active model slots in `slash::SLOTS` order. Drives the
        /// `/fast` / `/balanced` / `/deep` entries in the client's
        /// slash menu (≥2 slots → show the switches, same rule as the
        /// host UI). Snapshot at connect time — refreshed on the next
        /// reconnect if the host owner re-configures slots.
        #[serde(default)]
        host_slots: Vec<HostSlotWire>,
        /// Whether the host has the ONLINE fact-check model configured —
        /// gates the per-message "fact check" button on client peers.
        #[serde(default)]
        host_fact_check: bool,
        /// Host applies thread delete/rename sent by a client (0.2.86+).
        /// Older hosts silently kept the thread, so the client's delete
        /// came back on the next launch.
        #[serde(default)]
        host_thread_ops: bool,
        /// Host understands `ReportAnswer` (0.2.85+). Absent/false on
        /// older hosts, whose envelope parser would reject the frame with
        /// a generic error the client can't correlate — the report would
        /// hang until its timeout. Gate the button on this.
        #[serde(default)]
        host_reports: bool,
        /// Host schedules and delivers reminders (0.2.120+) — gates the
        /// Calendar entry and the reminder envelopes on the client.
        #[serde(default)]
        host_reminders: bool,
        /// Host applies a client's own-prompt delete (0.2.139+) — gates the
        /// delete action on client peers so it never hangs against an older host.
        #[serde(default)]
        host_message_delete: bool,
        /// Host changes the alarm of an existing reminder (0.2.161+) —
        /// gates the alarm switch on client peers.
        #[serde(default)]
        host_alarm_edit: bool,
        /// Host knows `/auto` — it picks the fast or the high model for each
        /// message — and has both set up (0.2.162+). Gates the auto entry
        /// in the client's model menu; an older host would hand `/auto` to
        /// the model as text.
        #[serde(default)]
        host_auto: bool,
    },
    /// Client → Host: please mint a pairing token for me (the requesting
    /// client peer). The host responds with `TelegramPair`. No payload —
    /// the client peer is identified by the WS session (`context_peer`).
    RequestTelegramPair,
    /// Host → Client: the pairing token's URL + how long it's valid for
    /// + the bot username (so the client can label the QR card).
    TelegramPair {
        url: String,
        expires_in_secs: i64,
        bot_username: String,
    },
    /// Client → Host: what's my current Telegram pairing state? Used
    /// when the Settings card first mounts on a client, and during the
    /// 2s poll loop after the user starts a pairing handshake so the
    /// UI flips from "QR shown" → "✓ Paired" automatically.
    RequestTelegramStatus,
    /// Host → Client: snapshot of the requesting peer's pairing row.
    TelegramStatus {
        bot_configured: bool,
        bot_username: String,
        paired: bool,
        username: Option<String>,
        first_name: Option<String>,
        paired_at: Option<String>,
    },
    /// Client → Host: drop my Telegram pairing. Host responds with
    /// `TelegramUnpairDone` so the UI can refresh deterministically
    /// (rather than relying on the user clicking Refresh).
    RequestTelegramUnpair,
    /// Host → Client: pairing removed; please refresh.
    TelegramUnpairDone,
    SendMessage {
        thread_id: String,
        content: String,
        sender: String,
        client_msg_id: String,
        /// Files the user attached to this turn — images, PDFs, etc.
        /// Empty for plain text. The host extracts text from supported
        /// types (PDF today) and may also route the turn to a vision
        /// endpoint if an image is present (future).
        #[serde(default)]
        attachments: Vec<crate::db::Attachment>,
    },
    StopGeneration {
        client_msg_id: String,
    },
    /// Streaming assistant token.
    Token {
        client_msg_id: String,
        delta: String,
    },
    /// Streaming chain-of-thought trace from a reasoning model.
    Reasoning {
        client_msg_id: String,
        delta: String,
    },
    /// Tool execution event surfaced to the user.
    Tool {
        client_msg_id: String,
        event: ToolEvent,
    },
    /// A complete message has been persisted (user or assistant).
    Message {
        message: Message,
    },
    /// End-of-turn — assistant finished.
    AssistantDone {
        client_msg_id: String,
        message: Message,
        metrics: TurnMetricsWire,
    },
    ListThreads,
    Threads {
        threads: Vec<ThreadMeta>,
    },
    LoadThread {
        thread_id: String,
    },
    ThreadMessages {
        thread_id: String,
        messages: Vec<Message>,
    },
    Ping,
    Pong,
    Error {
        message: String,
    },
    /// Diagnostic snapshot of the full prompt that was sent to the LLM
    /// for a given turn. Emitted right after `AssistantDone` so the
    /// frontend can show a "🔍 prompt" toggle next to the metrics line.
    /// Per-session in-memory cache only — never persisted, so older
    /// messages from before this session won't have a snapshot.
    PromptDebug {
        /// ID of the assistant message this prompt produced.
        assistant_msg_id: String,
        /// Pretty-printed JSON of the full ChatMessage array sent to the
        /// LLM (system prompt + memory recalls + recent turns + current).
        prompt: String,
    },

    // ---- User facts (persistent memory) — client ↔ host ----
    //
    // The host stores per-peer user_facts in its DB, scoped by peer_id.
    // The LLM already reads them in build_context — what these envelopes
    // add is a way for the CLIENT to see/edit its own facts via the
    // Settings → Memory page. Without these, the client's UI reads its
    // local DB (which is empty because the LLM runs on the host).
    //
    // Privacy: every host-side handler dispatches with `context_peer`
    // (the connecting client's peer_id), so a peer can only ever see/
    // modify its own facts. A client cannot impersonate another peer's
    // scope because the peer_id is derived from the connection's JWT,
    // not the envelope body.
    //
    // The host responds to ALL four mutations with a fresh `UserFacts`
    // list. That keeps the client UI in sync with one round-trip per
    // action and removes the need for separate ack envelopes.
    /// Client → Host: delete one of MY threads on the host. Clients hold
    /// no authoritative copy — their list comes from the host on every
    /// launch — so a delete that only touched the local DB looked like
    /// it worked and then reappeared after a restart (field report).
    DeleteThread {
        thread_id: String,
    },
    /// Client → Host: rename one of MY threads. Same reasoning as above.
    RenameThread {
        thread_id: String,
        title: String,
    },
    /// Client → Host: delete one of MY prompts together with the reply it
    /// got (0.2.139+). Same authority reasoning as `DeleteThread`; the
    /// host answers with `ThreadOpAck` for the thread.
    DeleteMessage {
        thread_id: String,
        message_id: String,
    },
    /// Host → Client: the thread operation landed (or why it didn't).
    ThreadOpAck {
        thread_id: String,
        ok: bool,
        message: String,
    },
    /// Client → Host: "this answer doesn't make sense". Carries a
    /// SNAPSHOT of the exchange the reporter chose to share — the host
    /// does not go read the peer's thread, which is what keeps the
    /// "your conversations are invisible to the host" promise true:
    /// reporting is the one deliberate hand-over, scoped to one answer.
    ReportAnswer {
        message_id: String,
        question: String,
        answer: String,
        #[serde(default)]
        model: String,
        #[serde(default)]
        slot: String,
    },
    /// Host → Client: the report was stored (or refused, with a reason).
    ReportAck {
        message_id: String,
        ok: bool,
        message: String,
    },
    /// Client → Host: fact-check the assistant message `message_id`
    /// with the host's ONLINE checker model. The host verifies the
    /// message belongs to THIS peer's threads before running anything.
    FactCheckRequest {
        message_id: String,
    },
    /// Host → Client: the checker's markdown report (or a plain-language
    /// error with `ok: false`). Ephemeral — never persisted.
    FactCheckResult {
        message_id: String,
        ok: bool,
        report: String,
    },
    /// Client → Host: fresh liveness for the advertised slots (the
    /// Welcome snapshot is connect-time only). Host answers `SlotHealth`
    /// from its short-TTL probe cache, so this is cheap to call when the
    /// slash menu opens.
    RequestSlotHealth,
    /// Host → Client: the active slots with up-to-date `alive` flags.
    SlotHealth {
        slots: Vec<HostSlotWire>,
    },
    ListUserFacts,
    SaveUserFact {
        key: String,
        value: String,
    },
    DeleteUserFact {
        id: String,
    },
    ClearUserFacts,
    UserFacts {
        facts: Vec<crate::db::UserFact>,
    },
    // ---- Reminders (0.2.120+). Gated on `Welcome.host_reminders`: an
    // older host answers an unknown variant with a generic Error the
    // client cannot correlate, so the client never sends these without
    // the flag. ----
    /// Client → Host: my reminders, please. Answered with `Reminders`.
    ListReminders,
    /// Host → Client: the member's reminders, soonest first.
    Reminders {
        items: Vec<crate::db::Reminder>,
    },
    /// Client → Host: `action` is "ack", "snooze", "stop", "delete" or
    /// "alarm"; `snooze_minutes` only matters for "snooze" (0 = default
    /// 10), `alarm` only for "alarm" ("frame", "sound", "both", or "" to
    /// take the alarm off — 0.2.161+, gated on `Welcome.host_alarm_edit`).
    /// An older host ignores the field and refuses the unknown action
    /// with an ordinary `ReminderActionAck`, so nothing hangs.
    ReminderAction {
        id: String,
        action: String,
        #[serde(default)]
        snooze_minutes: u32,
        #[serde(default)]
        alarm: String,
    },
    /// Host → Client: outcome of a `ReminderAction`. `reminder` is the
    /// updated row, or None after a delete or on failure.
    ReminderActionAck {
        id: String,
        ok: bool,
        message: String,
        #[serde(default)]
        reminder: Option<crate::db::Reminder>,
    },
    /// Host → Client, UNSOLICITED: a reminder just came due. The client
    /// raises the popup and the OS notification from this.
    Reminder {
        reminder: crate::db::Reminder,
    },
}

#[cfg(test)]
mod delete_message_wire_tests {
    use super::Envelope;

    /// The wire shape a client sends and the host parses.
    #[test]
    fn delete_message_round_trips() {
        let raw = r#"{"type":"delete_message","thread_id":"t1","message_id":"m1"}"#;
        match serde_json::from_str::<Envelope>(raw).unwrap() {
            Envelope::DeleteMessage { thread_id, message_id } => {
                assert_eq!((thread_id.as_str(), message_id.as_str()), ("t1", "m1"));
            }
            other => panic!("parsed as {other:?}"),
        }
        let back = serde_json::to_string(&Envelope::DeleteMessage {
            thread_id: "t1".into(),
            message_id: "m1".into(),
        })
        .unwrap();
        assert!(back.contains(r#""type":"delete_message""#), "{back}");
    }
}
