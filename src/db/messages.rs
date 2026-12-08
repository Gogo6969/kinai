//! Thread + message persistence (async via SQLx).

use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

/// Sentinel peer_id used for the host machine's own conversations. Real
/// client peers use their invite's 6-char short_code (the JWT `sub`) as
/// peer_id, so this string is reserved and can't collide.
pub const HOST_PEER: &str = "host";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadMeta {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub peer_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Attachment {
    pub kind: String,
    pub mime: Option<String>,
    pub name: Option<String>,
    pub data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub thread_id: String,
    pub role: String,
    pub sender: String,
    pub content: String,
    pub attachments: Vec<Attachment>,
    pub created_at: String,
    pub summarized_into: Option<String>,
    /// JSON blob for per-turn perf metrics (TurnMetricsWire). Optional.
    #[serde(default)]
    pub metrics: Option<serde_json::Value>,
}

pub async fn list_threads(pool: &SqlitePool, peer_id: &str) -> Result<Vec<ThreadMeta>> {
    let rows = sqlx::query(
        "SELECT id, title, created_at, updated_at, peer_id
         FROM threads WHERE peer_id = ?1
         ORDER BY updated_at DESC",
    )
    .bind(peer_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ThreadMeta {
            id: r.get("id"),
            title: r.get("title"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
            peer_id: r.get("peer_id"),
        })
        .collect())
}

/// What a conversation is set to when it is made: KinAI picks the model
/// for each message (see `crate::auto`). Written into the row, so that only
/// NEW conversations get it — one made before this existed has no value
/// there and keeps answering with the fast model, as it always did, until
/// its owner types `/auto`.
pub const NEW_THREAD_SLOT: &str = "auto";

pub async fn create_thread(
    pool: &SqlitePool,
    peer_id: &str,
    title: Option<&str>,
) -> Result<ThreadMeta> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let title = title.unwrap_or("New conversation").to_string();
    sqlx::query(
        "INSERT INTO threads (id, title, created_at, updated_at, peer_id, active_slot)
         VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
    )
    .bind(&id)
    .bind(&title)
    .bind(&now)
    .bind(peer_id)
    .bind(NEW_THREAD_SLOT)
    .execute(pool)
    .await?;
    Ok(ThreadMeta {
        id,
        title,
        created_at: now.clone(),
        updated_at: now,
        peer_id: peer_id.into(),
    })
}

/// Derive a short, human-readable thread title from the first user
/// message, mirroring the client's `deriveThreadTitle` in
/// `frontend/src/lib/stores/app.svelte.ts` so both surfaces agree.
///
/// Why the host needs its own copy: a CLIENT's thread row does not exist
/// on the host until its first message arrives (`create_thread` writes
/// only to the client's local DB — unlike list/rename/delete it has no
/// `Mode::Client` branch). The client's auto-rename therefore fires
/// against a thread the host has never heard of, and `rename_thread`
/// silently no-ops on a missing row. The row is then created here, and
/// because `upsert_thread` is INSERT OR IGNORE the first title sticks
/// forever. Titling it after the sender gave every family device a
/// sidebar full of one device name: of the 61 non-Telegram client threads in the
/// family DB exactly 1 ever got a real auto-title (57 carry the device
/// name, 3 were renamed by hand days later), while on the host — where
/// `create_thread` has already written the row the rename lands on — 26
/// of 26 eligible threads are titled from their first message.
///
/// Rules (kept in lockstep with the TS):
///   - collapse whitespace
///   - prefer the first sentence ending 10..=60 chars in
///   - else cap at 47 chars + ellipsis
///   - strip trailing punctuation
///   - empty input yields None so the caller can fall back
pub fn derive_thread_title(text: &str) -> Option<String> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.is_empty() {
        return None;
    }
    let chars: Vec<char> = flat.chars().collect();
    // First sentence-ending punctuation between 10 and 60 chars in, and
    // only when it actually ends the sentence (whitespace or end of text).
    let mut title: Option<String> = None;
    for (i, c) in chars.iter().enumerate() {
        // `i` is the count of chars BEFORE the punctuation, matching the
        // `.{10,60}?` in the TS regex. Comparing `i + 1` here shifted both
        // bounds by one and made the two surfaces disagree: "Pool open?
        // We want to ..." became "Pool open" on the host but the 47-char
        // cut on the client, so the sidebar title changed on restart.
        if i < 10 || i > 60 {
            continue;
        }
        if matches!(c, '.' | '!' | '?') {
            let ends = chars.get(i + 1).map_or(true, |n| n.is_whitespace());
            if ends {
                title = Some(chars[..=i].iter().collect());
                break;
            }
        }
    }
    let mut title = title.unwrap_or_else(|| {
        if chars.len() > 50 {
            let head: String = chars[..47].iter().collect();
            format!("{}…", head.trim_end())
        } else {
            flat.clone()
        }
    });
    title = title
        .trim_end_matches(['.', '!', '?', ',', ';', ':'])
        .trim()
        .to_string();
    (!title.is_empty()).then_some(title)
}

/// Insert a thread with a caller-supplied ID, no-op if it already exists.
/// Used on the host when a client sends a message for a thread that lives
/// only in the client's local DB — without this, the FK on `messages` would
/// reject the insert. The `peer_id` is the JWT-bound short_code of the
/// connecting client, so each family member's threads land in their own
/// bucket and never get listed under another peer.
pub async fn upsert_thread(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
    title: &str,
) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT OR IGNORE INTO threads (id, title, created_at, updated_at, peer_id, active_slot)
         VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
    )
    .bind(id)
    .bind(title)
    .bind(&now)
    .bind(peer_id)
    .bind(NEW_THREAD_SLOT)
    .execute(pool)
    .await?;
    Ok(())
}

/// Rename only if the thread belongs to the calling peer. Returns Ok even
/// on a no-match so callers can't probe whether a thread_id exists under
/// some other peer.
pub async fn rename_thread(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
    title: &str,
) -> Result<()> {
    sqlx::query("UPDATE threads SET title = ?1, updated_at = ?2 WHERE id = ?3 AND peer_id = ?4")
        .bind(title)
        .bind(Utc::now().to_rfc3339())
        .bind(id)
        .bind(peer_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_thread(pool: &SqlitePool, peer_id: &str, id: &str) -> Result<()> {
    sqlx::query("DELETE FROM threads WHERE id = ?1 AND peer_id = ?2")
        .bind(id)
        .bind(peer_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Read the per-thread sticky LLM-slot ("fast" / "deep" / None).
/// None = use the global default. Cheap one-column lookup; called
/// once per chat turn so the user doesn't have to repeat /fast or
/// /deep on every message after they switch.
pub async fn thread_active_slot(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
) -> Result<Option<String>> {
    let row = sqlx::query("SELECT active_slot FROM threads WHERE id = ?1 AND peer_id = ?2")
        .bind(id)
        .bind(peer_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.and_then(|r| r.try_get::<Option<String>, _>("active_slot").ok().flatten()))
}

/// Give a conversation that has no model setting this one; a conversation
/// that has one — someone chose it — is left alone. True when it was set.
pub async fn set_thread_slot_if_unset(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
    slot: &str,
) -> Result<bool> {
    let r = sqlx::query(
        "UPDATE threads SET active_slot = ?1 WHERE id = ?2 AND peer_id = ?3 AND active_slot IS NULL",
    )
    .bind(slot)
    .bind(id)
    .bind(peer_id)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// What the person wrote in this conversation most recently, newest first:
/// the text of up to `limit` of their messages. For the auto model choice,
/// which looks a few messages back (`crate::auto::pick`).
pub async fn recent_user_texts(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    limit: i64,
) -> Result<Vec<String>> {
    let rows = sqlx::query(
        "SELECT m.content FROM messages m JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.peer_id = ?2 AND m.role = 'user'
         ORDER BY m.created_at DESC, m.rowid DESC LIMIT ?3",
    )
    .bind(thread_id)
    .bind(peer_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(|r| r.get::<String, _>("content")).collect())
}

/// Set (or clear with `None`) the sticky LLM-slot for `id`. Idempotent;
/// no-op when the row doesn't exist or belongs to a different peer.
pub async fn set_thread_active_slot(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
    slot: Option<&str>,
) -> Result<()> {
    sqlx::query("UPDATE threads SET active_slot = ?1 WHERE id = ?2 AND peer_id = ?3")
        .bind(slot)
        .bind(id)
        .bind(peer_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// A thread's running summary of the messages that scrolled out of the
/// model's view, and the `created_at` of the newest message it covers
/// (`context::compaction`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadDigest {
    pub text: String,
    pub through: String,
}

/// The thread's digest, if a fold ever happened. Peer-scoped like every
/// other thread read.
pub async fn thread_digest(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
) -> Result<Option<ThreadDigest>> {
    let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT digest, digest_through FROM threads WHERE id = ?1 AND peer_id = ?2",
    )
    .bind(id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        Some((Some(text), Some(through))) if !text.trim().is_empty() => {
            Some(ThreadDigest { text, through })
        }
        _ => None,
    })
}

/// Store a new digest — only if the stored coverage is still
/// `expected_through` (what the caller read before summarizing). Two
/// folds of one thread racing must not overwrite each other: the loser's
/// summary was built on a stale base. Returns whether this write won.
/// Never touches `updated_at` — a fold is not activity, and the sidebar
/// orders by it.
pub async fn set_thread_digest(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
    text: &str,
    through: &str,
    expected_through: Option<&str>,
) -> Result<bool> {
    let res = sqlx::query(
        "UPDATE threads SET digest = ?1, digest_through = ?2
         WHERE id = ?3 AND peer_id = ?4 AND digest_through IS ?5",
    )
    .bind(text)
    .bind(through)
    .bind(id)
    .bind(peer_id)
    .bind(expected_through)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// The newest message of a thread that carries a picture: either one the
/// sender attached, or a reply showing a picture KinAI made (`/v1/pic/…`).
/// Returns its text and attachments. Used by `/edit` to find the picture to
/// change. No peer check here: the caller has already resolved `thread_id`
/// for the peer whose turn this is.
pub async fn latest_picture_message(
    pool: &SqlitePool,
    thread_id: &str,
) -> Result<Option<(String, Vec<Attachment>)>> {
    let row = sqlx::query(
        "SELECT content, attachments FROM messages
         WHERE thread_id = ?1
           AND (attachments LIKE '%data:image/%'
                OR (role = 'assistant' AND content LIKE '%/v1/pic/%'))
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(thread_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| {
        let content: String = r.get("content");
        let raw: String = r.try_get("attachments").unwrap_or_default();
        (content, serde_json::from_str(&raw).unwrap_or_default())
    }))
}

pub async fn load(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    limit: i64,
) -> Result<Vec<Message>> {
    // Cross-peer access guard: join with threads so a peer can only read
    // messages of threads they actually own. Without the JOIN, a peer who
    // somehow learned another peer's thread_id (UUID guessing aside, it
    // could leak through a forwarded link, an old backup, etc.) could
    // request their messages over the WebSocket.
    //
    // Pagination semantic — read carefully: we want the MOST RECENT `limit`
    // messages, returned in chronological (oldest-first) order. The old
    // SQL was `ORDER BY created_at ASC LIMIT N` which silently gave the
    // OLDEST N once the thread exceeded N messages — meaning the LLM
    // context-builder (which calls this with limit=50) saw the very first
    // 50 turns of the thread forever, and never the recent ones. That's
    // what was causing "model thinks I asked for a joke five months ago"
    // and the matching Telegram context-loss bug. Switch to DESC + reverse
    // so we always return the tail in ASC order.
    let rows = sqlx::query(
        "SELECT m.id, m.thread_id, m.role, m.sender, m.content, m.attachments,
                m.created_at, m.summarized_into, m.metrics
         FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.peer_id = ?2
         ORDER BY m.created_at DESC LIMIT ?3",
    )
    .bind(thread_id)
    .bind(peer_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    let mut messages: Vec<Message> = rows.into_iter().map(row_to_message).collect();
    messages.reverse();
    Ok(messages)
}

/// `load_messages`, but for the LLM context builder: history rows drop their
/// image payloads AT THE SQL LAYER. Measured on a real family DB, 75MB of an
/// 81MB messages table was attachment base64 — and the context builder was
/// pulling, allocating, and JSON-parsing those multi-MB blobs on EVERY turn
/// in an image-bearing thread, only for the vision router to discard them
/// (vision sends the current turn's image plus the newest recent one —
/// see `IMAGE_CARRY_ROWS`).
///
/// The CASE keeps two things intact:
///   * PDF-bearing rows pass through whole — `format_user` re-extracts their
///     text each turn, so follow-up questions about an uploaded PDF keep
///     working;
///   * image rows collapse to a tiny placeholder attachment (no data_url),
///     so the model still sees "[attached image: …]" continuity markers
///     without the megabytes.
/// The UI listing path (`load_messages`) is untouched — thumbnails still
/// render from full rows.
/// Total messages ever stored in a thread. The context builder uses it
/// as an ABSOLUTE ordinal base so the history window can anchor to a
/// message identity instead of a slice-relative index — the 0.2.102
/// audit proved a relative anchor stops working the moment the LIMIT-50
/// load starts sliding (the index stays constant while the messages
/// under it change every turn, re-prefilling the whole prompt).
pub async fn count_in_thread(pool: &SqlitePool, thread_id: &str) -> Result<i64> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM messages WHERE thread_id = ?1")
        .bind(thread_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// How many stored rows back — not counting the message being answered —
/// the newest image keeps its payload in the context load. A photo question
/// is rarely one turn: "Continue", "can you do it?", "what does the second
/// paragraph say?" all refer to the picture the family member just sent,
/// and a stripped row turned every one of those into "the image shows as
/// omitted" (Telegram field report). Six rows is three exchanges — long
/// enough for a follow-up, short enough that an old photo does not ride on
/// every request for the rest of the thread.
pub const IMAGE_CARRY_ROWS: usize = 6;

/// `load_messages` for the LLM context builder. Image payloads are stripped
/// at the SQL layer (rationale above `count_in_thread`), with ONE exception:
/// the newest image-bearing user row within `IMAGE_CARRY_ROWS` of the end is
/// reloaded whole, so a text follow-up about a just-sent photo still
/// carries the photo. `current_msg_id` is the row being answered — the
/// builder appends it separately with its live attachments, so it neither
/// counts toward the window nor gets reloaded.
pub async fn load_for_context(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    limit: i64,
    current_msg_id: Option<&str>,
    // Only rows newer than this `created_at` — the thread's digest covers
    // everything up to it (`context::compaction`). `None` = the whole tail.
    after: Option<&str>,
) -> Result<Vec<Message>> {
    // PDF detection matches the serialized `"mime":"application/pdf"` field
    // or a PDF data-URL prefix — NOT the bare substring 'application/pdf',
    // which a filename could contain (an image named "see application/pdf
    // notes.png" must still get its payload stripped, not ride through).
    let rows = sqlx::query(
        "SELECT m.id, m.thread_id, m.role, m.sender, m.content,
                CASE
                  WHEN m.attachments LIKE '%\"mime\":\"application/pdf\"%'
                    OR m.attachments LIKE '%data:application/pdf%' THEN m.attachments
                  WHEN m.attachments LIKE '%data:image%'
                    THEN '[{\"kind\":\"image\",\"name\":\"(earlier image, not shown again)\"}]'
                  ELSE m.attachments
                END AS attachments,
                m.created_at, m.summarized_into, m.metrics
         FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.peer_id = ?2
           AND (?4 IS NULL OR m.created_at > ?4)
         ORDER BY m.created_at DESC LIMIT ?3",
    )
    .bind(thread_id)
    .bind(peer_id)
    .bind(limit)
    .bind(after)
    .fetch_all(pool)
    .await?;
    let mut messages: Vec<Message> = rows.into_iter().map(row_to_message).collect();
    // Rows arrive newest-first. Reload the payload of the newest recent
    // image — one row, one small query, not the every-row parse the strip
    // exists to avoid.
    let carry = messages
        .iter()
        .filter(|m| Some(m.id.as_str()) != current_msg_id)
        .take(IMAGE_CARRY_ROWS)
        .find(|m| m.role == "user" && has_stripped_image(m))
        .map(|m| m.id.clone());
    if let Some(id) = carry {
        let full = attachments_of(pool, &id).await?;
        if let Some(m) = messages.iter_mut().find(|m| m.id == id) {
            m.attachments = full;
        }
    }
    messages.reverse();
    Ok(messages)
}

/// Delete one of the member's own prompts together with the reply it got:
/// the `user` row `message_id` and every row after it up to (not
/// including) the next `user` row — the assistant's answer plus anything
/// that belonged to that turn. Deleting only the question would leave the
/// model reading an answer to nothing, and leak what was asked.
///
/// Peer-scoped through the `threads` join: a member cannot delete a row
/// in another member's thread by guessing an id (0 rows). Only `user`
/// rows qualify — a reply is deleted with its question, never alone.
/// Like `delete_from`, a delete that reaches into what the thread's digest
/// summarizes clears the digest; the next fold rebuilds it from what is
/// left, so the model does not keep quoting a deleted exchange.
pub async fn delete_pair(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    message_id: &str,
) -> Result<u64> {
    let target: Option<(String, String)> = sqlx::query_as(
        "SELECT m.created_at, m.role FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.id = ?1 AND m.thread_id = ?2 AND t.peer_id = ?3",
    )
    .bind(message_id)
    .bind(thread_id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?;
    let Some((at, role)) = target else { return Ok(0) };
    if role != "user" {
        anyhow::bail!("only a prompt of your own can be deleted (a reply goes with its question)");
    }
    let next_user: Option<String> = sqlx::query_scalar(
        "SELECT created_at FROM messages
         WHERE thread_id = ?1 AND role = 'user' AND created_at > ?2
         ORDER BY created_at ASC LIMIT 1",
    )
    .bind(thread_id)
    .bind(&at)
    .fetch_optional(pool)
    .await?;
    let res = sqlx::query(
        "DELETE FROM messages
         WHERE thread_id = ?1 AND created_at >= ?2
           AND (?3 IS NULL OR created_at < ?3)
           AND thread_id IN (SELECT id FROM threads WHERE id = ?1 AND peer_id = ?4)",
    )
    .bind(thread_id)
    .bind(&at)
    .bind(next_user.as_deref())
    .bind(peer_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "UPDATE threads SET digest = NULL, digest_through = NULL
         WHERE id = ?1 AND peer_id = ?2 AND digest_through >= ?3",
    )
    .bind(thread_id)
    .bind(peer_id)
    .bind(&at)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE threads SET updated_at = ?1 WHERE id = ?2 AND peer_id = ?3")
        .bind(Utc::now().to_rfc3339())
        .bind(thread_id)
        .bind(peer_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

/// An image attachment whose payload the context load stripped.
fn has_stripped_image(m: &Message) -> bool {
    m.attachments
        .iter()
        .any(|a| a.kind == "image" && a.data_url.is_none())
}

/// The stored attachments of one message, payloads included.
async fn attachments_of(pool: &SqlitePool, id: &str) -> Result<Vec<Attachment>> {
    let att: Option<String> =
        sqlx::query_scalar("SELECT attachments FROM messages WHERE id = ?1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(att
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default())
}

/// One cross-thread search result: the matching message plus its thread's
/// title and a highlighted snippet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub thread_id: String,
    pub thread_title: String,
    pub message_id: String,
    pub snippet: String,
    pub created_at: String,
}

/// Full-text search over ONE peer's messages, across all their threads.
/// Peer scoping via the `threads` join is the privacy boundary — a peer
/// can never match another peer's (or the host's) messages. Ranked by
/// bm25; `snippet()` builds a `[match]`-highlighted excerpt.
pub async fn search(
    pool: &SqlitePool,
    peer_id: &str,
    query: &str,
    limit: i64,
) -> Result<Vec<SearchHit>> {
    // Prefix mode ("inves"* matches "investment") — the sidebar searches
    // live while the user types, so whole-token matching would return
    // nothing until the word is typed out exactly.
    let fts_query = crate::db::memory::sanitize_fts_prefix(query);
    if fts_query.is_empty() {
        return Ok(Vec::new()); // empty / too-short query → no results
    }
    let rows = sqlx::query(
        "SELECT m.id        AS message_id,
                m.thread_id  AS thread_id,
                t.title      AS thread_title,
                m.created_at AS created_at,
                snippet(messages_fts, 0, '[', ']', '…', 12) AS snippet
         FROM messages_fts
         JOIN messages m ON m.rowid = messages_fts.rowid
         JOIN threads  t ON t.id    = m.thread_id
         WHERE messages_fts MATCH ?1 AND t.peer_id = ?2
         ORDER BY bm25(messages_fts) ASC
         LIMIT ?3",
    )
    .bind(&fts_query)
    .bind(peer_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| SearchHit {
            thread_id: r.get("thread_id"),
            thread_title: r.get("thread_title"),
            message_id: r.get("message_id"),
            snippet: r.get("snippet"),
            created_at: r.get("created_at"),
        })
        .collect())
}

pub async fn append(
    pool: &SqlitePool,
    thread_id: &str,
    role: &str,
    sender: &str,
    content: &str,
    attachments: &[Attachment],
) -> Result<Message> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let att = serde_json::to_string(attachments)?;
    sqlx::query(
        "INSERT INTO messages (id, thread_id, role, sender, content, attachments, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )
    .bind(&id)
    .bind(thread_id)
    .bind(role)
    .bind(sender)
    .bind(content)
    .bind(&att)
    .bind(&now)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE threads SET updated_at = ?1 WHERE id = ?2")
        .bind(&now)
        .bind(thread_id)
        .execute(pool)
        .await?;
    Ok(Message {
        id,
        thread_id: thread_id.into(),
        role: role.into(),
        sender: sender.into(),
        content: content.into(),
        attachments: attachments.to_vec(),
        created_at: now,
        summarized_into: None,
        metrics: None,
    })
}

/// Attach perf metrics to an already-persisted assistant message.
pub async fn set_metrics(
    pool: &SqlitePool,
    id: &str,
    metrics: &serde_json::Value,
) -> Result<()> {
    sqlx::query("UPDATE messages SET metrics = ?1 WHERE id = ?2")
        .bind(metrics.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_content(pool: &SqlitePool, id: &str, new_content: &str) -> Result<()> {
    sqlx::query("UPDATE messages SET content = ?1 WHERE id = ?2")
        .bind(new_content)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Delete every message in `thread_id` with `created_at >= from_created_at`
/// (inclusive). Peer-scoped via the `IN (SELECT … WHERE peer_id = ?)`
/// subquery — SQLite has no `DELETE … JOIN`, so this is the idiomatic
/// equivalent and preserves the same ownership guarantee as `load`. Bumps
/// the thread's `updated_at` so the sidebar re-sorts. Returns rows removed.
/// Used by regenerate/edit-and-resend to truncate a turn before re-running.
pub async fn delete_from(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    from_created_at: &str,
) -> Result<u64> {
    let res = sqlx::query(
        "DELETE FROM messages
         WHERE thread_id = ?1
           AND created_at >= ?2
           AND thread_id IN (SELECT id FROM threads WHERE id = ?1 AND peer_id = ?3)",
    )
    .bind(thread_id)
    .bind(from_created_at)
    .bind(peer_id)
    .execute(pool)
    .await?;
    // A deletion reaching into what the digest already summarizes would
    // leave it describing messages that no longer exist, so the digest
    // goes too; the next fold rebuilds it from what remains.
    sqlx::query(
        "UPDATE threads SET digest = NULL, digest_through = NULL
         WHERE id = ?1 AND peer_id = ?2 AND digest_through >= ?3",
    )
    .bind(thread_id)
    .bind(peer_id)
    .bind(from_created_at)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE threads SET updated_at = ?1 WHERE id = ?2 AND peer_id = ?3")
        .bind(Utc::now().to_rfc3339())
        .bind(thread_id)
        .bind(peer_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

/// Fetch a single message by id, but only if it lives in a thread owned by
/// `peer_id`. Returns `None` for a wrong peer or unknown id — the
/// regenerate/edit commands use this to resolve the cut point AND to
/// re-confirm ownership before mutating, so a forged id can't reach
/// another peer's data.
pub async fn get_by_id(
    pool: &SqlitePool,
    peer_id: &str,
    id: &str,
) -> Result<Option<Message>> {
    let row = sqlx::query(
        "SELECT m.id, m.thread_id, m.role, m.sender, m.content, m.attachments,
                m.created_at, m.summarized_into, m.metrics
         FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.id = ?1 AND t.peer_id = ?2",
    )
    .bind(id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(row_to_message))
}

pub async fn count_since_summary(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
) -> Result<i64> {
    let row = sqlx::query(
        "SELECT COUNT(*) as n FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.peer_id = ?2 AND m.summarized_into IS NULL",
    )
    .bind(thread_id)
    .bind(peer_id)
    .fetch_one(pool)
    .await?;
    Ok(row.get::<i64, _>("n"))
}

pub async fn oldest_unsummarized(
    pool: &SqlitePool,
    peer_id: &str,
    thread_id: &str,
    keep_recent: i64,
) -> Result<Vec<Message>> {
    // `'[]' AS attachments`: the summarizer reads only role/content — never
    // pay the multi-MB image-blob parse for rows headed into a text summary.
    let rows = sqlx::query(
        "SELECT m.id, m.thread_id, m.role, m.sender, m.content,
                '[]' AS attachments,
                m.created_at, m.summarized_into, m.metrics
         FROM messages m
         JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.peer_id = ?2 AND m.summarized_into IS NULL
         ORDER BY m.created_at ASC",
    )
    .bind(thread_id)
    .bind(peer_id)
    .fetch_all(pool)
    .await?;

    let mut all: Vec<Message> = rows.into_iter().map(row_to_message).collect();
    let len = all.len() as i64;
    if len <= keep_recent {
        return Ok(Vec::new());
    }
    all.truncate((len - keep_recent) as usize);
    Ok(all)
}

pub async fn mark_summarized(pool: &SqlitePool, ids: &[String], summary_id: &str) -> Result<()> {
    let mut tx = pool.begin().await?;
    for id in ids {
        sqlx::query("UPDATE messages SET summarized_into = ?1 WHERE id = ?2")
            .bind(summary_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

fn row_to_message(r: sqlx::sqlite::SqliteRow) -> Message {
    let att: String = r.get("attachments");
    let metrics_str: Option<String> = r.try_get("metrics").ok();
    let metrics = metrics_str
        .and_then(|s| serde_json::from_str(&s).ok());
    Message {
        id: r.get("id"),
        thread_id: r.get("thread_id"),
        role: r.get("role"),
        sender: r.get("sender"),
        content: r.get("content"),
        attachments: serde_json::from_str(&att).unwrap_or_default(),
        created_at: r.get("created_at"),
        summarized_into: r.try_get("summarized_into").ok(),
        metrics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    /// In-memory DB with the REAL migrations applied (threads + messages +
    /// the FTS index + sync triggers), so these tests also validate that
    /// the new `messages_fts` DDL is well-formed. `max_connections(1)` is
    /// required: each connection to `sqlite::memory:` is a separate DB.
    async fn fresh_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open in-memory sqlite");
        super::super::migrate::run(&pool).await.expect("apply migrations");
        pool
    }

    async fn seed_thread(pool: &SqlitePool, peer: &str, title: &str) -> String {
        create_thread(pool, peer, Some(title)).await.unwrap().id
    }

    #[tokio::test]
    async fn delete_from_is_inclusive_and_peer_scoped() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let user = append(&pool, &tid, "user", "me", "hello there", &[]).await.unwrap();
        let asst = append(&pool, &tid, "assistant", "KinAI", "hi back", &[]).await.unwrap();

        // Wrong peer can't truncate: 0 rows removed.
        let removed = delete_from(&pool, "BOB", &tid, &asst.created_at).await.unwrap();
        assert_eq!(removed, 0, "cross-peer delete must be a no-op");
        assert_eq!(load(&pool, HOST_PEER, &tid, 50).await.unwrap().len(), 2);

        // Owner truncates from the assistant's timestamp (inclusive): the
        // assistant goes, the earlier user message stays.
        let removed = delete_from(&pool, HOST_PEER, &tid, &asst.created_at).await.unwrap();
        assert_eq!(removed, 1);
        let remaining = load(&pool, HOST_PEER, &tid, 50).await.unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, user.id);
    }

    #[tokio::test]
    async fn get_by_id_is_peer_scoped() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let m = append(&pool, &tid, "user", "me", "secret note", &[]).await.unwrap();
        assert!(get_by_id(&pool, HOST_PEER, &m.id).await.unwrap().is_some());
        assert!(
            get_by_id(&pool, "BOB", &m.id).await.unwrap().is_none(),
            "a foreign peer must not be able to fetch another peer's message"
        );
    }

    #[tokio::test]
    async fn search_is_peer_scoped() {
        let pool = fresh_pool().await;
        let host_t = seed_thread(&pool, HOST_PEER, "Host thread").await;
        let bob_t = seed_thread(&pool, "BOB", "Bob thread").await;
        append(&pool, &host_t, "user", "me", "the budget meeting is friday", &[]).await.unwrap();
        append(&pool, &bob_t, "user", "bob", "budget budget budget", &[]).await.unwrap();

        let host_hits = search(&pool, HOST_PEER, "budget", 50).await.unwrap();
        assert_eq!(host_hits.len(), 1);
        assert_eq!(host_hits[0].thread_id, host_t);

        let bob_hits = search(&pool, "BOB", "budget", 50).await.unwrap();
        assert_eq!(bob_hits.len(), 1);
        assert_eq!(bob_hits[0].thread_id, bob_t);
    }

    #[tokio::test]
    async fn search_index_syncs_on_delete_and_edit() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let m = append(&pool, &tid, "user", "me", "pineapple upside down", &[]).await.unwrap();
        assert_eq!(search(&pool, HOST_PEER, "pineapple", 50).await.unwrap().len(), 1);

        // Edit retracts the old body, indexes the new one (messages_au).
        update_content(&pool, &m.id, "oranges and lemons").await.unwrap();
        assert_eq!(search(&pool, HOST_PEER, "pineapple", 50).await.unwrap().len(), 0);
        assert_eq!(search(&pool, HOST_PEER, "oranges", 50).await.unwrap().len(), 1);

        // Delete retracts the rowid (messages_ad) — no ghost hit.
        delete_from(&pool, HOST_PEER, &tid, &m.created_at).await.unwrap();
        assert_eq!(search(&pool, HOST_PEER, "oranges", 50).await.unwrap().len(), 0);
    }

    #[tokio::test]
    async fn search_matches_word_prefixes() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        append(&pool, &tid, "user", "me", "what is the best investment right now", &[])
            .await
            .unwrap();
        // The sidebar searches live while typing: every prefix of the
        // word the user is typing must already match.
        for q in ["in", "inv", "invest", "investmen", "investment", "INVEST"] {
            assert_eq!(
                search(&pool, HOST_PEER, q, 50).await.unwrap().len(),
                1,
                "prefix {q:?} should match 'investment'"
            );
        }
        assert!(search(&pool, HOST_PEER, "investmentx", 50).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn search_neutralizes_fts_syntax_and_short_queries() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        append(&pool, &tid, "user", "me", "zebra quantum flux", &[]).await.unwrap();
        // Injection attempts, single chars, bare operators, and
        // punctuation-only tokens sanitize to an empty or harmless MATCH
        // → never a SQL error. ("OR" survives as the quoted literal
        // prefix '"OR"*', not the FTS boolean operator — it just doesn't
        // match this content.)
        for q in ["\") OR 1=1 --", "a", "   ", "*", "OR", "--", "_", "...."] {
            assert!(
                search(&pool, HOST_PEER, q, 50).await.unwrap().is_empty(),
                "query {q:?} should yield no results and no error"
            );
        }
        // And the quoted-operator semantics cut the other way too: a
        // legitimate 2-char prefix that happens to spell an FTS operator
        // is treated as text. "or" must find "ordinary".
        append(&pool, &tid, "user", "me", "ordinary content here", &[]).await.unwrap();
        assert_eq!(search(&pool, HOST_PEER, "OR", 50).await.unwrap().len(), 1);
    }

    fn img_attachment(name: &str) -> Attachment {
        Attachment {
            kind: "image".into(),
            mime: Some("image/png".into()),
            name: Some(name.into()),
            data_url: Some(format!("data:image/png;base64,{}", "A".repeat(64))),
        }
    }

    fn pdf_attachment() -> Attachment {
        Attachment {
            kind: "file".into(),
            mime: Some("application/pdf".into()),
            name: Some("manual.pdf".into()),
            data_url: Some(format!("data:application/pdf;base64,{}", "B".repeat(64))),
        }
    }

    #[tokio::test]
    async fn context_load_strips_images_keeps_pdfs() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        append(&pool, &tid, "user", "me", "look at this", &[img_attachment("pic.png")])
            .await
            .unwrap();
        append(&pool, &tid, "user", "me", "and this doc", &[pdf_attachment()])
            .await
            .unwrap();
        append(&pool, &tid, "user", "me", "plain", &[]).await.unwrap();
        // Image whose NAME contains the pdf mime string — must still strip
        // (the LIKE must key on the mime field, not any substring).
        let current = append(
            &pool,
            &tid,
            "user",
            "me",
            "tricky",
            &[img_attachment("see application/pdf notes.png")],
        )
        .await
        .unwrap();

        let msgs = load_for_context(&pool, HOST_PEER, &tid, 50, Some(&current.id), None)
            .await
            .unwrap();
        assert_eq!(msgs.len(), 4);
        // Oldest image row: the newest image before the current turn, and
        // within the carry window — payload reloaded so a follow-up about
        // it still sees it.
        assert_eq!(msgs[0].attachments.len(), 1);
        assert_eq!(msgs[0].attachments[0].kind, "image");
        assert!(
            msgs[0].attachments[0]
                .data_url
                .as_deref()
                .unwrap_or("")
                .starts_with("data:image/png"),
            "newest recent image is carried whole"
        );
        // PDF row: passes through whole (text re-extraction needs it).
        assert_eq!(msgs[1].attachments.len(), 1);
        assert!(
            msgs[1].attachments[0].data_url.as_deref().unwrap_or("").starts_with("data:application/pdf"),
            "pdf payload preserved"
        );
        // Plain row untouched.
        assert!(msgs[2].attachments.is_empty());
        // The current turn's row: stripped by the load (the builder appends
        // the live message itself) — and the pdf-ish filename must not
        // defeat the strip. Still an attachment, so the "[attached image:
        // …]" continuity hint survives.
        assert_eq!(msgs[3].attachments.len(), 1);
        assert!(msgs[3].attachments[0].data_url.is_none(), "pdf-ish filename must not defeat the strip");

        // The UI path is unaffected — full payloads still come back.
        let full = load(&pool, HOST_PEER, &tid, 50).await.unwrap();
        assert!(full[0].attachments[0].data_url.is_some(), "UI listing keeps payloads");
    }

    #[tokio::test]
    async fn context_load_carries_only_the_newest_recent_image() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        append(&pool, &tid, "user", "me", "old photo", &[img_attachment("old.png")])
            .await
            .unwrap();
        append(&pool, &tid, "assistant", "KinAI", "I see a cat", &[]).await.unwrap();
        append(&pool, &tid, "user", "me", "new photo", &[img_attachment("new.png")])
            .await
            .unwrap();
        append(&pool, &tid, "assistant", "KinAI", "Let me look that up", &[])
            .await
            .unwrap();
        let current = append(&pool, &tid, "user", "me", "Continue", &[]).await.unwrap();

        let msgs = load_for_context(&pool, HOST_PEER, &tid, 50, Some(&current.id), None)
            .await
            .unwrap();
        assert_eq!(msgs.len(), 5);
        assert!(msgs[0].attachments[0].data_url.is_none(), "older image stays stripped");
        assert!(
            msgs[2].attachments[0].data_url.is_some(),
            "the newest recent image rides along for the follow-up"
        );
    }

    #[tokio::test]
    async fn context_load_image_expires_after_the_carry_window() {
        let pool = fresh_pool().await;
        let filler = |i: usize| if i % 2 == 0 { ("assistant", "KinAI") } else { ("user", "me") };

        // IMAGE_CARRY_ROWS rows between the photo and the current turn: the
        // photo has left the window and is not re-sent.
        let tid = seed_thread(&pool, HOST_PEER, "expired").await;
        append(&pool, &tid, "user", "me", "photo", &[img_attachment("pic.png")]).await.unwrap();
        for i in 0..IMAGE_CARRY_ROWS {
            let (role, sender) = filler(i);
            append(&pool, &tid, role, sender, "…", &[]).await.unwrap();
        }
        let current = append(&pool, &tid, "user", "me", "unrelated", &[]).await.unwrap();
        let msgs = load_for_context(&pool, HOST_PEER, &tid, 50, Some(&current.id), None)
            .await
            .unwrap();
        assert!(
            msgs[0].attachments[0].data_url.is_none(),
            "an image older than the carry window is not re-sent"
        );

        // One row fewer: still inside the window, so it rides along. The
        // current turn's own row must not count toward the window.
        let tid = seed_thread(&pool, HOST_PEER, "inside").await;
        append(&pool, &tid, "user", "me", "photo", &[img_attachment("pic.png")]).await.unwrap();
        for i in 0..IMAGE_CARRY_ROWS - 1 {
            let (role, sender) = filler(i);
            append(&pool, &tid, role, sender, "…", &[]).await.unwrap();
        }
        let current = append(&pool, &tid, "user", "me", "and the photo?", &[]).await.unwrap();
        let msgs = load_for_context(&pool, HOST_PEER, &tid, 50, Some(&current.id), None)
            .await
            .unwrap();
        assert!(msgs[0].attachments[0].data_url.is_some(), "just inside the window: carried");
    }

    /// Digest round trip, compare-and-set, and peer scoping: the second
    /// of two racing folds (built on the same stale base) must lose, and
    /// another peer can neither read nor write the thread's digest.
    #[tokio::test]
    async fn digest_is_compare_and_set_and_peer_scoped() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        assert_eq!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap(), None);

        assert!(set_thread_digest(&pool, HOST_PEER, &tid, "- likes tea", "T1", None).await.unwrap());
        // A second writer that also read "no digest yet" loses.
        assert!(!set_thread_digest(&pool, HOST_PEER, &tid, "- other", "T9", None).await.unwrap());
        let d = thread_digest(&pool, HOST_PEER, &tid).await.unwrap().unwrap();
        assert_eq!(d, ThreadDigest { text: "- likes tea".into(), through: "T1".into() });

        // The next fold names the coverage it built on.
        assert!(set_thread_digest(&pool, HOST_PEER, &tid, "- likes tea\n- has a dog", "T2", Some("T1"))
            .await
            .unwrap());

        // Other peers see nothing and change nothing.
        assert_eq!(thread_digest(&pool, "BOB", &tid).await.unwrap(), None);
        assert!(!set_thread_digest(&pool, "BOB", &tid, "x", "T3", Some("T2")).await.unwrap());
        assert_eq!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap().unwrap().through, "T2");
    }

    /// `after` hides exactly the messages the digest covers.
    #[tokio::test]
    async fn context_load_skips_what_the_digest_covers() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let a = append(&pool, &tid, "user", "me", "one", &[]).await.unwrap();
        let b = append(&pool, &tid, "assistant", "KinAI", "two", &[]).await.unwrap();
        let c = append(&pool, &tid, "user", "me", "three", &[]).await.unwrap();
        let all = load_for_context(&pool, HOST_PEER, &tid, 50, None, None).await.unwrap();
        assert_eq!(all.len(), 3);
        let tail = load_for_context(&pool, HOST_PEER, &tid, 50, None, Some(&b.created_at))
            .await
            .unwrap();
        assert_eq!(tail.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec![c.id.as_str()]);
        assert!(tail.iter().all(|m| m.id != a.id));
    }

    /// Deleting into summarized history clears the digest; deleting only
    /// newer messages keeps it.
    #[tokio::test]
    async fn deleting_into_summarized_history_clears_the_digest() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let _a = append(&pool, &tid, "user", "me", "one", &[]).await.unwrap();
        let b = append(&pool, &tid, "assistant", "KinAI", "two", &[]).await.unwrap();
        let c = append(&pool, &tid, "user", "me", "three", &[]).await.unwrap();
        let _d = append(&pool, &tid, "assistant", "KinAI", "four", &[]).await.unwrap();
        set_thread_digest(&pool, HOST_PEER, &tid, "- one, two", &b.created_at, None)
            .await
            .unwrap();

        delete_from(&pool, HOST_PEER, &tid, &c.created_at).await.unwrap();
        assert!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap().is_some(), "newer-only delete kept it");

        delete_from(&pool, HOST_PEER, &tid, &b.created_at).await.unwrap();
        assert_eq!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap(), None);
    }

    /// Deleting a prompt takes its reply and nothing else — the next
    /// exchange is untouched, whether the pair sits in the middle or at
    /// the end of the thread.
    #[tokio::test]
    async fn deleting_a_prompt_takes_its_reply_and_nothing_else() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let u1 = append(&pool, &tid, "user", "me", "first question", &[]).await.unwrap();
        let _a1 = append(&pool, &tid, "assistant", "KinAI", "first answer", &[]).await.unwrap();
        let u2 = append(&pool, &tid, "user", "me", "second question", &[]).await.unwrap();
        let a2 = append(&pool, &tid, "assistant", "KinAI", "second answer", &[]).await.unwrap();

        assert_eq!(delete_pair(&pool, HOST_PEER, &tid, &u1.id).await.unwrap(), 2);
        let left: Vec<String> = load(&pool, HOST_PEER, &tid, 50).await.unwrap().into_iter().map(|m| m.id).collect();
        assert_eq!(left, vec![u2.id.clone(), a2.id.clone()]);

        assert_eq!(delete_pair(&pool, HOST_PEER, &tid, &u2.id).await.unwrap(), 2, "last pair goes too");
        assert!(load(&pool, HOST_PEER, &tid, 50).await.unwrap().is_empty());
    }

    /// Only the member's own `user` rows qualify, and only in their own
    /// thread: a reply alone is refused, another peer removes nothing.
    #[tokio::test]
    async fn only_own_prompts_can_be_deleted() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let u1 = append(&pool, &tid, "user", "me", "q", &[]).await.unwrap();
        let a1 = append(&pool, &tid, "assistant", "KinAI", "a", &[]).await.unwrap();
        assert!(delete_pair(&pool, HOST_PEER, &tid, &a1.id).await.is_err(), "a reply alone is refused");
        assert_eq!(delete_pair(&pool, "BOB", &tid, &u1.id).await.unwrap(), 0, "another peer removes nothing");
        assert_eq!(load(&pool, HOST_PEER, &tid, 50).await.unwrap().len(), 2);
    }

    /// A delete that reaches into summarized history clears the digest;
    /// one entirely after the digest's coverage keeps it.
    #[tokio::test]
    async fn deleting_a_summarized_pair_clears_the_digest() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let u1 = append(&pool, &tid, "user", "me", "old q", &[]).await.unwrap();
        let a1 = append(&pool, &tid, "assistant", "KinAI", "old a", &[]).await.unwrap();
        let u2 = append(&pool, &tid, "user", "me", "new q", &[]).await.unwrap();
        let _a2 = append(&pool, &tid, "assistant", "KinAI", "new a", &[]).await.unwrap();
        set_thread_digest(&pool, HOST_PEER, &tid, "- old q was asked", &a1.created_at, None).await.unwrap();

        delete_pair(&pool, HOST_PEER, &tid, &u2.id).await.unwrap();
        assert!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap().is_some(), "a delete after the coverage keeps the digest");
        delete_pair(&pool, HOST_PEER, &tid, &u1.id).await.unwrap();
        assert_eq!(thread_digest(&pool, HOST_PEER, &tid).await.unwrap(), None, "a delete inside the coverage clears it");
    }

    /// The deleted prompt leaves the search index with it.
    #[tokio::test]
    async fn a_deleted_prompt_is_gone_from_search() {
        let pool = fresh_pool().await;
        let tid = seed_thread(&pool, HOST_PEER, "t").await;
        let u1 = append(&pool, &tid, "user", "me", "the zebrafinch question", &[]).await.unwrap();
        append(&pool, &tid, "assistant", "KinAI", "an answer", &[]).await.unwrap();
        assert_eq!(search(&pool, HOST_PEER, "zebrafinch", 10).await.unwrap().len(), 1);
        delete_pair(&pool, HOST_PEER, &tid, &u1.id).await.unwrap();
        assert!(search(&pool, HOST_PEER, "zebrafinch", 10).await.unwrap().is_empty());
    }
}

/// The (question, answer) pair for a fact-check: the assistant message
/// `id` plus the closest preceding user message in the same thread.
/// Peer-scoped through the thread's owner — a WS peer can only check
/// messages in its own threads (same isolation rule as user_facts).
pub async fn question_answer_for_fact_check(
    pool: &SqlitePool,
    peer_id: &str,
    message_id: &str,
) -> Result<Option<(String, String)>> {
    let row: Option<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT m.thread_id, m.role, m.content, m.created_at, m.metrics
         FROM messages m JOIN threads t ON t.id = m.thread_id
         WHERE m.id = ? AND t.peer_id = ?",
    )
    .bind(message_id)
    .bind(peer_id)
    .fetch_optional(pool)
    .await?;
    let Some((thread_id, role, answer, created_at, metrics)) = row else {
        return Ok(None);
    };
    if role != "assistant" {
        return Ok(None);
    }
    // Prefer the pairing recorded at generation time (metrics.question_msg_id,
    // 0.2.82+) — a created_at heuristic can mispair after edits/regenerates.
    // Same-thread constraint keeps the lookup peer-safe even if metrics were
    // somehow tampered with.
    if let Some(qid) = metrics
        .as_deref()
        .and_then(|m| serde_json::from_str::<serde_json::Value>(m).ok())
        .and_then(|v| v.get("question_msg_id").and_then(|q| q.as_str().map(String::from)))
    {
        let question: Option<(String,)> = sqlx::query_as(
            "SELECT content FROM messages WHERE id = ? AND thread_id = ? AND role = 'user'",
        )
        .bind(&qid)
        .bind(&thread_id)
        .fetch_optional(pool)
        .await?;
        if let Some((q,)) = question {
            return Ok(Some((q, answer)));
        }
    }
    let question: Option<(String,)> = sqlx::query_as(
        "SELECT content FROM messages
         WHERE thread_id = ? AND role = 'user' AND created_at <= ? AND id != ?
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&thread_id)
    .bind(&created_at)
    .bind(message_id)
    .fetch_optional(pool)
    .await?;
    Ok(Some((
        question.map(|q| q.0).unwrap_or_default(),
        answer,
    )))
}

#[cfg(test)]
mod thread_title_tests {
    use super::derive_thread_title;

    /// First messages of the three shapes seen in a household DB (a plain
    /// question, a long lowercase sentence, a long comma-joined sentence).
    /// Before the fix every one of these produced the sender's device name
    /// because the host had nothing else to title the row with.
    #[test]
    fn real_client_messages_get_their_topic() {
        // A plain question: the trailing "?" is dropped, nothing else changes.
        assert_eq!(
            derive_thread_title("What is the tallest mountain on Mars?").unwrap(),
            "What is the tallest mountain on Mars"
        );
        // A long lowercase sentence with no early break: the host must
        // reproduce the client's 47-char + ellipsis cut exactly.
        assert_eq!(
            derive_thread_title("what is the best ready to use coolant for a small hatchback from 2017")
                .unwrap(),
            "what is the best ready to use coolant for a sma…"
        );
        // Long, comma-joined, no early sentence break.
        let t = derive_thread_title(
            "In our building, Maple Court, the caretaker told us that we need to arrange \
             our own bicycle storage",
        )
        .unwrap();
        assert!(t.starts_with("In our building, Maple Court"), "got {t:?}");
        assert!(t.ends_with('…'), "long input must be elided: {t:?}");
    }

    /// Ground truth produced by running the client's own regex in node
    /// over these exact strings. The first two are the cases where the
    /// original port diverged: punctuation sitting at char index 9 is
    /// NOT a sentence break, because `.{10,60}?` requires ten characters
    /// BEFORE it. Getting this wrong made the host store "Pool open"
    /// while the client stored the full elided sentence, so the sidebar
    /// title changed under the user on the next restart.
    #[test]
    fn matches_client_ground_truth_on_the_sentence_window_edges() {
        assert_eq!(
            derive_thread_title("Pool open? We want to bring the kids on Saturday afternoon and stay late.").unwrap(),
            "Pool open? We want to bring the kids on Saturda…"
        );
        assert_eq!(
            derive_thread_title("Christmas. We should plan the family dinner for the holidays this year properly.").unwrap(),
            "Christmas. We should plan the family dinner for…"
        );
        assert_eq!(
            derive_thread_title("Is the pool open yet? I wanted to take the kids on Saturday afternoon.").unwrap(),
            "Is the pool open yet"
        );
    }

    #[test]
    fn short_messages_are_kept_whole_and_depunctuated() {
        assert_eq!(derive_thread_title("test").unwrap(), "test");
        assert_eq!(derive_thread_title("Why is the sky blue?").unwrap(), "Why is the sky blue");
    }

    #[test]
    fn a_sentence_break_wins_over_the_length_cut() {
        // Sentence ends at 21 chars — inside the 10..=60 window — so the
        // title stops there instead of running to the 47-char cut.
        let t = derive_thread_title(
            "Is the pool open yet? I wanted to take the kids on Saturday afternoon.",
        )
        .unwrap();
        assert_eq!(t, "Is the pool open yet");
    }

    /// The sentence window is 10..=60 chars BEFORE the punctuation, exactly
    /// like the TS `.{10,60}?`. Comparing one-based lengths instead shifted
    /// both edges and made host and client disagree on these two inputs.
    #[test]
    fn the_sentence_window_matches_the_client_regex_at_both_edges() {
        // 9 chars before the "?" — too short, so the length cut wins.
        assert_eq!(
            derive_thread_title(
                "Pool open? We want to bring the kids on Saturday afternoon if it is warm."
            )
            .unwrap(),
            "Pool open? We want to bring the kids on Saturda…"
        );
        // 59 chars before the "." — inside the window, so the sentence wins
        // even though the whole message is longer than the 50-char cut.
        assert_eq!(
            derive_thread_title(
                "This sentence is exactly fiftynine characters before the dot. tail text follows here"
            )
            .unwrap(),
            "This sentence is exactly fiftynine characters before the dot"
        );
    }

    #[test]
    fn a_decimal_point_does_not_end_the_sentence() {
        // "3.5" must not be treated as a sentence end — the client's regex
        // requires whitespace-or-end after the punctuation, and so must we.
        let t = derive_thread_title("Our mortgage rate is 3.5 percent, should we refinance?")
            .unwrap();
        assert!(t.starts_with("Our mortgage rate is 3.5 percent"), "got {t:?}");
    }

    #[test]
    fn whitespace_is_collapsed_and_empty_falls_back_to_none() {
        assert_eq!(derive_thread_title("  hello\n\n   world  ").unwrap(), "hello world");
        // None lets the caller keep using the device name, so an empty
        // message can never produce a blank sidebar row.
        assert!(derive_thread_title("   \n\t ").is_none());
        assert!(derive_thread_title("").is_none());
        assert!(derive_thread_title("...").is_none());
    }

    #[test]
    fn multibyte_text_is_cut_on_a_char_boundary() {
        // Slicing by byte would panic here; the family writes German too.
        let t = derive_thread_title(
            "Können wir für die Wohnung in Barcelona eine Versicherung abschließen die auch Wasserschäden abdeckt",
        )
        .unwrap();
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 48, "got {} chars", t.chars().count());
    }
}
