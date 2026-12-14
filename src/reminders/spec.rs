//! The one place a reminder's text and due-time are checked.
//!
//! Until 0.2.124 these guards lived inline in the `set_reminder` arm of
//! `tools::registry`, which meant the chat path was the *only* validated
//! way into the table. `db::reminders::create` checks two things — text
//! non-empty and text within the store's ceiling (`MAX_STORED_TEXT_CHARS`,
//! a script's limit; the chat's tighter one is checked here) — so anything calling it
//! directly could store a reminder due in the past, or hand chrono an
//! offset big enough to panic. `tests/reminders_live.rs` writes a row due
//! five seconds ago through exactly that gap, and it succeeds.
//!
//! So the rule is: every caller that creates a reminder goes through
//! [`plan`], and [`Planned`] is the only thing that should reach
//! `db.create_reminder`.
//!
//! One check set, two renderings. A refusal is not an error — it is a
//! sentence a person should read, or a code a program should branch on:
//!
//!   * [`Rejected::prose`] — what the model says back to the family. The
//!     tool loop treats an `Err` as a failed lookup and tells the family
//!     their web search broke, so these must stay `Ok(text)` refusals.
//!     The strings are byte-identical to the ones that shipped inline.
//!   * [`Rejected::code`] — a stable machine token. Callers that are
//!     programs should not have to parse prose.

use chrono::{DateTime, Duration, Utc};

/// Longest reminder KinAI writes from a chat. Owned by the store, mirrored
/// here so a caller can check the limit without reaching into `db`.
pub const MAX_TEXT_CHARS: usize = crate::db::reminders::MAX_TEXT_CHARS;
/// Longest reminder a script sends through the HTTP API. Longer text is
/// not refused but shortened by [`fit_text`]: refusing taught every script
/// to chop its own text at the limit, mid-word (2026-12-14).
pub const MAX_API_TEXT_CHARS: usize = crate::db::reminders::MAX_STORED_TEXT_CHARS;

/// Trim `text` and, if it is longer than `max` characters, shorten it so it
/// ends cleanly: after the last whole sentence that leaves most of the room
/// used, otherwise after the last whole word, followed by "…". Returns the
/// text and whether it was shortened. Never longer than `max` characters,
/// never cuts inside a character.
pub fn fit_text(text: &str, max: usize) -> (String, bool) {
    let text = text.trim();
    if text.chars().count() <= max || max == 0 {
        return (text.to_string(), false);
    }
    // Room for the text itself; the end is " …" (two characters) after a
    // whole sentence, "…" after a word.
    let room = max.saturating_sub(2);
    let head: String = text.chars().take(room).collect();
    // `head` is a prefix of `text`, so a byte index means the same in both;
    // "what comes next" is read from `text`, which goes on past `head`.
    let next_after = |i: usize| text[i..].chars().next();
    // A boundary is only worth it if it keeps most of what fits — a
    // sentence ending in the first few words would throw away the rest.
    let floor = room * 6 / 10;
    let byte_floor = head.char_indices().nth(floor).map(|(i, _)| i).unwrap_or(head.len());
    let sentence_end = head
        .char_indices()
        .filter(|&(i, c)| {
            i >= byte_floor
                && (c == '\n'
                    // A full stop counts only when a space or the end of the
                    // text follows, so "1.3.10" or "e.g.x" is no sentence end.
                    || (matches!(c, '.' | '!' | '?')
                        && next_after(i + c.len_utf8()).map_or(true, char::is_whitespace)))
        })
        .map(|(i, c)| i + c.len_utf8())
        .last();
    let cut = match sentence_end {
        Some(end) => return (format!("{} …", head[..end].trim_end()), true),
        None => {
            // The next character decides whether `head` already ends on a
            // word boundary.
            let ends_on_word = next_after(head.len()).map_or(true, char::is_whitespace);
            let word_end = if ends_on_word {
                Some(head.len())
            } else {
                head.char_indices()
                    .filter(|&(i, c)| c.is_whitespace() && i >= byte_floor)
                    .map(|(i, _)| i)
                    .last()
            };
            let kept = match word_end {
                Some(end) => &head[..end],
                // One enormous "word" (a long link, say): cut it.
                None => head.as_str(),
            };
            // A trailing comma, dash or separator reads as broken before "…".
            kept.trim_end()
                .trim_end_matches(|c: char| matches!(c, ',' | ';' | ':' | '-' | '|' | '(' | '–' | '—'))
                .trim_end()
                .to_string()
        }
    };
    (format!("{cut}…"), true)
}

/// The furthest ahead `in_minutes` may reach, in minutes.
///
/// This is not only a product rule. `now + Duration::minutes(m)` PANICS on
/// overflow, which would kill the member's whole turn instead of answering
/// it, so the bound is checked BEFORE the arithmetic — never after.
pub const MAX_MINUTES: i64 = 366 * 24 * 60;
/// The furthest ahead any due time may land.
pub const MAX_AHEAD_DAYS: i64 = 366;
/// How many unfinished reminders one member may hold at once.
///
/// This is a runaway guard, not a quota. Every reminder that fires is a
/// notification on the member's devices AND a Telegram message, so a
/// script that loops — a cron that misfires, a retry that never settles —
/// spends the household's attention rather than just disk. A person who
/// genuinely wants their two-hundredth live reminder can finish one first.
pub const MAX_LIVE_PER_PEER: i64 = 200;

/// How often a reminder comes back.
///
/// Deliberately a short, closed vocabulary rather than an RRULE subset.
/// These are the shapes a household actually asks for out loud, each one
/// is unambiguous in every time zone, and a model choosing between five
/// words is far more reliable than one composing a grammar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    /// Fires once and is finished. The default, and what every row
    /// written before recurrence existed carries.
    #[default]
    Once,
    Daily,
    /// Monday to Friday.
    Weekdays,
    /// The same weekday, seven days on.
    Weekly,
    /// The same day of the month, clamped — the 31st becomes the 28th,
    /// 29th or 30th where a month is shorter, and does NOT then stay
    /// clamped for good, because each step is taken from the stored
    /// wall-clock date.
    Monthly,
}

/// How a reminder announces itself when it is due, beyond the popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alarm {
    /// The popup only. The default, and every row written before alarms.
    #[default]
    None,
    /// A red frame blinks around the whole screen.
    Frame,
    /// An alarm sound repeats.
    Sound,
    /// Frame and sound.
    Both,
}

impl Alarm {
    /// `""` means no alarm. Anything unrecognised is refused rather than
    /// treated as none: somebody who asked for an alarm and misspelled the
    /// word must hear about it now, not find out by missing the reminder.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "none" | "off" | "false" => Some(Alarm::None),
            "frame" | "blink" | "visual" => Some(Alarm::Frame),
            "sound" | "audio" => Some(Alarm::Sound),
            "both" | "on" | "true" | "frame+sound" => Some(Alarm::Both),
            _ => None,
        }
    }

    /// What goes in the database column and over the wire.
    pub fn as_str(self) -> &'static str {
        match self {
            Alarm::None => "",
            Alarm::Frame => "frame",
            Alarm::Sound => "sound",
            Alarm::Both => "both",
        }
    }

    /// For a confirmation sentence: "with a red frame and an alarm sound".
    pub fn human(self) -> &'static str {
        match self {
            Alarm::None => "",
            Alarm::Frame => "with a blinking red frame around the screen",
            Alarm::Sound => "with an alarm sound",
            Alarm::Both => "with a blinking red frame around the screen and an alarm sound",
        }
    }
}

impl Repeat {
    /// `""` means once; anything unrecognised is refused rather than
    /// silently treated as once, which would quietly drop the repeat a
    /// member asked for.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "once" | "none" => Some(Repeat::Once),
            "daily" | "day" | "every day" => Some(Repeat::Daily),
            "weekdays" | "weekday" => Some(Repeat::Weekdays),
            "weekly" | "week" | "every week" => Some(Repeat::Weekly),
            "monthly" | "month" | "every month" => Some(Repeat::Monthly),
            _ => None,
        }
    }

    /// What goes in the database column.
    pub fn as_str(self) -> &'static str {
        match self {
            Repeat::Once => "",
            Repeat::Daily => "daily",
            Repeat::Weekdays => "weekdays",
            Repeat::Weekly => "weekly",
            Repeat::Monthly => "monthly",
        }
    }

    /// What a person reads.
    pub fn human(self) -> &'static str {
        match self {
            Repeat::Once => "once",
            Repeat::Daily => "every day",
            Repeat::Weekdays => "every weekday",
            Repeat::Weekly => "every week",
            Repeat::Monthly => "every month",
        }
    }

    pub fn repeats(self) -> bool {
        self != Repeat::Once
    }
}

/// The next wall-clock occurrence after `current`.
///
/// Computed in LOCAL time and only then converted back, which is the
/// whole trick: "every day at 9am" has to stay 9am through a clock change,
/// and adding 24 hours of elapsed time would silently make it 8am or 10am
/// for half the year.
pub fn next_local(current: chrono::NaiveDateTime, repeat: Repeat) -> Option<chrono::NaiveDateTime> {
    use chrono::{Datelike, Days, Months, Weekday};
    let date = current.date();
    let next = match repeat {
        Repeat::Once => return None,
        Repeat::Daily => date.checked_add_days(Days::new(1))?,
        Repeat::Weekly => date.checked_add_days(Days::new(7))?,
        Repeat::Weekdays => {
            let mut d = date.checked_add_days(Days::new(1))?;
            while matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
                d = d.checked_add_days(Days::new(1))?;
            }
            d
        }
        // chrono clamps a short month for us: 31 Jan + 1 month = 28 Feb.
        Repeat::Monthly => date.checked_add_months(Months::new(1))?,
    };
    Some(next.and_time(current.time()))
}

/// A local wall clock turned into an instant, which never fails.
///
/// `tools::datetime::local_to_utc` refuses a time the clock skips, and for
/// a one-off that is right — the member picked an hour that does not exist
/// and can pick another. A SERIES cannot be refused: "02:30 every day"
/// meets a skipped 02:30 once a year, and returning an error there would
/// end the series silently, which is the single worst thing this feature
/// can do. On that one morning it fires at the first moment that does
/// exist instead, and is back at 02:30 the next day.
pub fn local_to_utc_forgiving(
    naive: chrono::NaiveDateTime,
    tz: Option<chrono_tz::Tz>,
) -> DateTime<Utc> {
    use chrono::{LocalResult, TimeZone};
    let attempt = |n: chrono::NaiveDateTime| -> Option<DateTime<Utc>> {
        let resolved = match tz {
            Some(zone) => zone.from_local_datetime(&n).map(|d| d.with_timezone(&Utc)),
            None => chrono::Local.from_local_datetime(&n).map(|d| d.with_timezone(&Utc)),
        };
        match resolved {
            // The earlier of an ambiguous pair: when the clocks go back,
            // 02:30 happens twice and the first one is the one the member
            // is awake for.
            LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => Some(dt),
            LocalResult::None => None,
        }
    };
    // Walk forward in quarter hours until the clock admits the time
    // exists. A DST gap is at most two hours anywhere on earth.
    let mut candidate = naive;
    for _ in 0..12 {
        if let Some(dt) = attempt(candidate) {
            return dt;
        }
        candidate += Duration::minutes(15);
    }
    // Unreachable in practice; never leave a series without a next time.
    Utc::now() + Duration::days(1)
}

/// The first occurrence strictly after `now`.
///
/// Returns `(wall clock to store as occurrence_local, the instant to store
/// as due_at, how many occurrences were stepped over)`.
///
/// STEP FROM `occurrence_local`, never from `due_local` and never from
/// `fired_at`. `due_local` can be anywhere a snooze put it, and `fired_at`
/// is the moment delivery happened — half a minute late on a good tick,
/// two minutes after a stuck lease is released, days after an outage.
/// Stepping the series from either re-phases it permanently.
///
/// Never yields an instant at or before `now`: a repeating row whose
/// `due_at` is in the past is leased again on the very next tick, which is
/// a notification and a Telegram message every thirty seconds.
pub fn advance(
    from_local: chrono::NaiveDateTime,
    repeat: Repeat,
    tz: Option<chrono_tz::Tz>,
    now: DateTime<Utc>,
) -> Option<(chrono::NaiveDateTime, DateTime<Utc>, u32)> {
    if !repeat.repeats() {
        return None;
    }
    let mut local = from_local;
    let mut skipped = 0u32;
    // Bounded: a daily series resumed after three years is ~1100 steps,
    // and the bound stops a malformed row spinning forever.
    for _ in 0..2000 {
        local = next_local(local, repeat)?;
        let at = local_to_utc_forgiving(local, tz);
        if at > now {
            return Some((local, at, skipped));
        }
        skipped += 1;
    }
    None
}

/// How the caller expressed "when". Modelled as an enum so "you gave me
/// neither" is unrepresentable here and stays a surface-specific message.
#[derive(Debug, Clone, Copy)]
pub enum When<'a> {
    /// Minutes from `now`.
    InMinutes(i64),
    /// `YYYY-MM-DDTHH:MM` in the member's own zone.
    DueLocal(&'a str),
}

/// A refusal a person should read. Never an infrastructure failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejected {
    Empty,
    TooLong { len: usize, max: usize },
    TooSoon,
    TooFar,
    Unparseable(String),
    InPast { due_local: String, now_local: String, tz: String },
}

/// A reminder that has passed every check. The only thing that should be
/// handed to `db.create_reminder`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub text: String,
    pub due_at: DateTime<Utc>,
    pub tz_name: String,
    pub repeat: Repeat,
    /// The wall clock of this occurrence, "YYYY-MM-DDTHH:MM".
    ///
    /// Usually identical to `local_display(due_at, tz)`. They differ on
    /// exactly one morning a year: a 02:30 series meets the hour the
    /// clocks skip, fires at 03:00, and must still step from 02:30
    /// tomorrow. Storing the instant's rendering instead would move the
    /// series to 03:00 permanently, and nobody would ever connect that to
    /// a clock change six months earlier.
    pub occurrence_local: String,
}

/// The text rule on its own, returning the trimmed text.
///
/// [`plan`] calls this first, so most callers never need it. The tool does,
/// because it has to decide "you gave me no time at all" — a question
/// [`When`] makes unrepresentable here — and 0.2.123 answered the
/// over-long complaint BEFORE the missing-time one. A member who dictates
/// a long note and forgets the time should be told about the length, not
/// sent round again for a time that is about to be refused anyway.
pub fn check_text(text: &str) -> Result<&str, Rejected> {
    check_text_within(text, MAX_TEXT_CHARS)
}

/// [`check_text`] with the limit named: the chat's 600, or a script's
/// [`MAX_API_TEXT_CHARS`].
pub fn check_text_within(text: &str, max: usize) -> Result<&str, Rejected> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Rejected::Empty);
    }
    let len = text.chars().count();
    if len > max {
        return Err(Rejected::TooLong { len, max });
    }
    Ok(text)
}

/// Validate a reminder request.
///
/// `now` is a parameter rather than `Utc::now()` so the bounds are
/// testable without a clock — they were unreachable from a unit test while
/// they lived inline behind `execute("set_reminder", …)`.
///
/// Check order matches what shipped inline and is load-bearing: text
/// first, then the offset bound (before any chrono arithmetic), then the
/// past check, then the ceiling.
pub fn plan(
    text: &str,
    when: When<'_>,
    repeat: Repeat,
    tz: Option<chrono_tz::Tz>,
    tz_name: &str,
    now: DateTime<Utc>,
) -> Result<Planned, Rejected> {
    plan_within(text, MAX_TEXT_CHARS, when, repeat, tz, tz_name, now)
}

/// [`plan`] with the text limit named — the HTTP API passes
/// [`MAX_API_TEXT_CHARS`] after [`fit_text`]; everything else is identical.
pub fn plan_within(
    text: &str,
    max_text: usize,
    when: When<'_>,
    repeat: Repeat,
    tz: Option<chrono_tz::Tz>,
    tz_name: &str,
    now: DateTime<Utc>,
) -> Result<Planned, Rejected> {
    let text = check_text_within(text, max_text)?;

    let due = match when {
        When::InMinutes(m) => {
            if m < 1 {
                return Err(Rejected::TooSoon);
            }
            if m > MAX_MINUTES {
                return Err(Rejected::TooFar);
            }
            // `m` is bounded above, so `Duration::minutes` cannot panic.
            // `checked_add_signed` keeps the guard honest if someone later
            // widens MAX_MINUTES without re-reading the comment on it.
            now.checked_add_signed(Duration::minutes(m)).ok_or(Rejected::TooFar)?
        }
        When::DueLocal(local) => match crate::tools::datetime::local_to_utc(local, tz) {
            Ok(d) => d,
            Err(e) => return Err(Rejected::Unparseable(e.to_string())),
        },
    };

    // The wall clock this occurrence is anchored to. For an absolute time
    // it is exactly what the member typed; for an offset it is the
    // rendering of the instant we computed.
    let mut wall = match when {
        When::DueLocal(s) => chrono::NaiveDateTime::parse_from_str(s.trim(), "%Y-%m-%dT%H:%M")
            .unwrap_or_else(|_| naive_of(due, tz_name)),
        When::InMinutes(_) => naive_of(due, tz_name),
    };
    let mut due = due;

    if due <= now {
        // A one-off in the past is a mistake worth telling the member
        // about. A SERIES in the past is not: "every weekday at 8am" said
        // at two in the afternoon means starting tomorrow, and refusing it
        // would be pedantry.
        match advance(wall, repeat, tz, now) {
            Some((next_wall, next_at, _)) => {
                wall = next_wall;
                due = next_at;
            }
            None => {
                return Err(Rejected::InPast {
                    due_local: crate::db::reminders::local_display(due, tz_name),
                    now_local: crate::db::reminders::local_display(now, tz_name),
                    tz: tz_name.to_string(),
                })
            }
        }
    }
    let ceiling = now
        .checked_add_signed(Duration::days(MAX_AHEAD_DAYS))
        .ok_or(Rejected::TooFar)?;
    if due > ceiling {
        return Err(Rejected::TooFar);
    }

    Ok(Planned {
        text: text.to_string(),
        due_at: due,
        tz_name: tz_name.to_string(),
        repeat,
        occurrence_local: wall.format("%Y-%m-%dT%H:%M").to_string(),
    })
}

/// The naive wall clock of an instant in a named zone.
fn naive_of(at: DateTime<Utc>, tz_name: &str) -> chrono::NaiveDateTime {
    chrono::NaiveDateTime::parse_from_str(
        &crate::db::reminders::local_display(at, tz_name),
        "%Y-%m-%dT%H:%M",
    )
    .unwrap_or_else(|_| at.naive_utc())
}

impl Rejected {
    /// What the model says back. Byte-identical to the strings that
    /// shipped inline in `tools::registry` — the tests at the bottom of
    /// that module assert on these substrings and must not need changing.
    pub fn prose(&self) -> String {
        match self {
            Rejected::Empty => "A reminder needs something to say — nothing was set.".into(),
            Rejected::TooLong { len, max } => format!(
                "That reminder text is too long ({len} characters; the limit is {max}). Shorten it \
                 to the essentials and try again — nothing was set."
            ),
            Rejected::TooSoon => {
                "A reminder needs to be at least one minute away — nothing was set.".into()
            }
            Rejected::TooFar => "That's more than a year away — nothing was set. Pick a date within \
                                 the next year."
                .into(),
            Rejected::Unparseable(e) => format!(
                "I couldn't read that time ({e}). Give it as YYYY-MM-DDTHH:MM in the \
                 user's timezone, or say how many minutes from now. Nothing was set."
            ),
            Rejected::InPast { due_local, now_local, tz } => format!(
                "{} ({}) is already in the past — it's {} now. Did you mean tomorrow, or \
                 another day? Nothing was set.",
                pretty_local(due_local),
                tz,
                pretty_local(now_local),
            ),
        }
    }

    /// A stable token for a caller that is a program, not a person.
    /// These are an API surface: changing one is a breaking change.
    pub fn code(&self) -> &'static str {
        match self {
            Rejected::Empty => "empty",
            Rejected::TooLong { .. } => "text_too_long",
            Rejected::TooSoon => "too_soon",
            Rejected::TooFar => "too_far",
            Rejected::Unparseable(_) => "bad_due_local",
            Rejected::InPast { .. } => "in_past",
        }
    }
}

/// "2026-09-10T09:00" → "Wed 10 Sep, 09:00" for confirmations and lists.
pub fn pretty_local(due_local: &str) -> String {
    chrono::NaiveDateTime::parse_from_str(due_local, "%Y-%m-%dT%H:%M")
        .map(|d| d.format("%a %-d %b, %H:%M").to_string())
        .unwrap_or_else(|_| due_local.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TZ: &str = "Europe/Berlin";

    #[test]
    fn alarm_words_are_parsed_and_unknown_ones_refused() {
        assert_eq!(Alarm::parse(""), Some(Alarm::None));
        assert_eq!(Alarm::parse(" Both "), Some(Alarm::Both));
        assert_eq!(Alarm::parse("frame"), Some(Alarm::Frame));
        assert_eq!(Alarm::parse("sound"), Some(Alarm::Sound));
        assert_eq!(Alarm::parse("true"), Some(Alarm::Both));
        assert_eq!(Alarm::parse("siren"), None, "refused, not silently no alarm");
        for a in [Alarm::None, Alarm::Frame, Alarm::Sound, Alarm::Both] {
            assert_eq!(Alarm::parse(a.as_str()), Some(a), "what is stored reads back");
        }
    }

    fn zone() -> Option<chrono_tz::Tz> {
        Some("Europe/Berlin".parse().unwrap())
    }

    /// A fixed clock: 2026-09-10 12:00 UTC, which is 14:00 in Berlin.
    /// Built rather than parsed — an RFC3339 literal with seconds and a Z
    /// reads as a pasted log line to `scripts/privacy-guard.sh`.
    fn now() -> DateTime<Utc> {
        utc(2026, 9, 10, 12, 0)
    }

    fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        use chrono::TimeZone;
        Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).single().expect("a real instant")
    }

    #[test]
    fn a_plain_relative_reminder_is_planned() {
        let p = plan("water the plants", When::InMinutes(30), Repeat::Once, zone(), TZ, now()).unwrap();
        assert_eq!(p.text, "water the plants");
        assert_eq!(p.due_at, utc(2026, 9, 10, 12, 30));
        assert_eq!(p.tz_name, TZ);
    }

    #[test]
    fn text_is_trimmed_and_emptiness_is_refused() {
        let p = plan("  spaced  ", When::InMinutes(5), Repeat::Once, zone(), TZ, now()).unwrap();
        assert_eq!(p.text, "spaced");
        for blank in ["", "   ", "\n\t "] {
            assert_eq!(plan(blank, When::InMinutes(5), Repeat::Once, zone(), TZ, now()), Err(Rejected::Empty));
        }
    }

    #[test]
    fn check_text_is_the_same_rule_plan_applies() {
        // The tool asks this on its own, before it knows the "when", so
        // the two must never drift apart.
        let over = "z".repeat(MAX_TEXT_CHARS + 1);
        assert_eq!(check_text(&over).unwrap_err(), Rejected::TooLong {
            len: MAX_TEXT_CHARS + 1,
            max: MAX_TEXT_CHARS
        });
        assert_eq!(
            plan(&over, When::InMinutes(30), Repeat::Once, zone(), TZ, now()).unwrap_err(),
            check_text(&over).unwrap_err()
        );
        assert_eq!(check_text("  trimmed  ").unwrap(), "trimmed");
        assert_eq!(check_text("   ").unwrap_err(), Rejected::Empty);
    }

    #[test]
    fn the_text_cap_is_counted_in_characters_not_bytes() {
        // Exactly at the cap is fine; one past it is a refusal. Using a
        // multi-byte character proves the count is chars, not bytes — a
        // byte count would refuse this at a third of the real limit.
        let at_cap = "é".repeat(MAX_TEXT_CHARS);
        assert!(plan(&at_cap, When::InMinutes(5), Repeat::Once, zone(), TZ, now()).is_ok());

        let over = "é".repeat(MAX_TEXT_CHARS + 1);
        let err = plan(&over, When::InMinutes(5), Repeat::Once, zone(), TZ, now()).unwrap_err();
        assert_eq!(err, Rejected::TooLong { len: MAX_TEXT_CHARS + 1, max: MAX_TEXT_CHARS });
        assert_eq!(err.code(), "text_too_long");
        assert!(err.prose().contains("too long"), "{}", err.prose());
    }

    #[test]
    fn the_offset_bound_is_checked_before_the_arithmetic() {
        // `now + Duration::minutes(m)` panics on overflow. If the bound
        // were checked after the add, these would abort the whole turn.
        // The test is the assertion that we return at all.
        for m in [MAX_MINUTES + 1, 525_600_000_000, 160_000_000_000_000, i64::MAX] {
            let err = plan("far off", When::InMinutes(m), Repeat::Once, zone(), TZ, now()).unwrap_err();
            assert_eq!(err, Rejected::TooFar, "in_minutes={m}");
            assert!(err.prose().contains("more than a year"), "in_minutes={m}");
        }
    }

    #[test]
    fn the_offset_floor_is_one_minute() {
        for m in [0i64, -1, i64::MIN] {
            assert_eq!(
                plan("too soon", When::InMinutes(m), Repeat::Once, zone(), TZ, now()).unwrap_err(),
                Rejected::TooSoon,
                "in_minutes={m}"
            );
        }
        assert!(plan("just enough", When::InMinutes(1), Repeat::Once, zone(), TZ, now()).is_ok());
    }

    #[test]
    fn the_boundaries_of_the_offset_bound_are_inclusive() {
        assert!(plan("exactly a year", When::InMinutes(MAX_MINUTES), Repeat::Once, zone(), TZ, now()).is_ok());
        assert_eq!(
            plan("a minute past", When::InMinutes(MAX_MINUTES + 1), Repeat::Once, zone(), TZ, now()).unwrap_err(),
            Rejected::TooFar
        );
    }

    #[test]
    fn an_absolute_time_is_read_in_the_members_zone() {
        // 14:00 Berlin in September is 12:00Z (CEST, UTC+2).
        let p = plan("call back", When::DueLocal("2026-09-10T14:30"), Repeat::Once, zone(), TZ, now()).unwrap();
        assert_eq!(p.due_at, utc(2026, 9, 10, 12, 30));
    }

    #[test]
    fn a_time_in_the_past_is_refused_and_says_both_clocks() {
        let err = plan("too late", When::DueLocal("2001-01-01T09:00"), Repeat::Once, zone(), TZ, now())
            .unwrap_err();
        assert_eq!(err.code(), "in_past");
        let prose = err.prose();
        assert!(prose.contains("in the past"), "{prose}");
        assert!(prose.contains("Nothing was set"), "{prose}");
        // Both the due time and "now" are rendered, in the member's zone.
        assert!(prose.contains("Mon 1 Jan, 09:00"), "{prose}");
        assert!(prose.contains("Thu 10 Sep, 14:00"), "{prose}");
        assert!(prose.contains(TZ), "{prose}");
    }

    #[test]
    fn now_itself_is_in_the_past() {
        // `due <= now`, not `<`. A reminder for this exact instant has
        // already missed.
        let err = plan("right now", When::DueLocal("2026-09-10T14:00"), Repeat::Once, zone(), TZ, now())
            .unwrap_err();
        assert_eq!(err.code(), "in_past");
    }

    #[test]
    fn an_absolute_time_beyond_the_ceiling_is_refused() {
        let err = plan("far future", When::DueLocal("2030-01-01T09:00"), Repeat::Once, zone(), TZ, now())
            .unwrap_err();
        assert_eq!(err, Rejected::TooFar);
    }

    #[test]
    fn an_unreadable_time_is_a_refusal_carrying_the_reason() {
        for bad in ["nine-ish", "", "2026-13-45T99:99", "10/09/2026 14:00"] {
            let err = plan("garbled", When::DueLocal(bad), Repeat::Once, zone(), TZ, now()).unwrap_err();
            assert_eq!(err.code(), "bad_due_local", "input {bad:?}");
            let prose = err.prose();
            assert!(prose.contains("couldn't read that time"), "{prose}");
            assert!(prose.contains("Nothing was set"), "{prose}");
        }
    }

    #[test]
    fn a_skipped_dst_hour_is_handled_not_panicked() {
        // Europe/Berlin springs forward 2027-03-28 02:00 → 03:00, so
        // 02:30 does not exist. It must resolve or refuse, never panic.
        // (The 2027 gap, not 2026's — the 2026 one is behind `now` and
        // would be refused as in-past before the zone logic is reached.)
        let out = plan("dst gap", When::DueLocal("2027-03-28T02:30"), Repeat::Once, zone(), TZ, now());
        match out {
            Ok(p) => assert!(p.due_at > now(), "resolved forward"),
            Err(e) => assert_eq!(e.code(), "bad_due_local"),
        }
        // And the ambiguous hour when the clocks go back (2026-10-25).
        let out = plan("dst fold", When::DueLocal("2026-10-25T02:30"), Repeat::Once, zone(), TZ, now());
        match out {
            Ok(p) => assert!(p.due_at > now(), "resolved to one of the two"),
            Err(e) => assert_eq!(e.code(), "bad_due_local"),
        }
    }

    #[test]
    fn an_unknown_zone_still_plans() {
        // `tz: None` is what a member with no zone on file gets; the
        // caller passes the host's zone name for display.
        let p = plan("no zone", When::InMinutes(10), Repeat::Once, None, "UTC", now()).unwrap();
        assert_eq!(p.due_at, utc(2026, 9, 10, 12, 10));
        assert_eq!(p.tz_name, "UTC");
    }

    #[test]
    fn the_machine_codes_are_stable() {
        // These are an API contract for a non-LLM caller. Changing one is
        // a breaking change, so pin them.
        assert_eq!(Rejected::Empty.code(), "empty");
        assert_eq!(Rejected::TooLong { len: 1, max: 0 }.code(), "text_too_long");
        assert_eq!(Rejected::TooSoon.code(), "too_soon");
        assert_eq!(Rejected::TooFar.code(), "too_far");
        assert_eq!(Rejected::Unparseable("x".into()).code(), "bad_due_local");
        assert_eq!(
            Rejected::InPast { due_local: "a".into(), now_local: "b".into(), tz: "c".into() }
                .code(),
            "in_past"
        );
    }

    #[test]
    fn every_refusal_says_nothing_was_set() {
        // The family must never be left wondering whether it half-worked.
        let all = [
            Rejected::Empty,
            Rejected::TooLong { len: 999, max: 600 },
            Rejected::TooSoon,
            Rejected::TooFar,
            Rejected::Unparseable("bad".into()),
            Rejected::InPast {
                due_local: "2026-01-01T09:00".into(),
                now_local: "2026-06-01T09:00".into(),
                tz: "UTC".into(),
            },
        ];
        for r in all {
            let p = r.prose();
            assert!(
                p.contains("nothing was set") || p.contains("Nothing was set"),
                "{:?} → {p}",
                r.code()
            );
        }
    }

    #[test]
    fn the_sentences_are_pinned() {
        // These shipped inline in `tools::registry` through 0.2.123 and
        // are transcribed here character for character. They are what the
        // family reads, and the refusal tests in that module assert on
        // substrings of them — so a reword is a deliberate act, not a
        // tidy-up. Reflow the source freely; changing a word is a change.
        assert_eq!(
            Rejected::TooSoon.prose(),
            "A reminder needs to be at least one minute away — nothing was set."
        );
        assert_eq!(
            Rejected::TooFar.prose(),
            "That's more than a year away — nothing was set. Pick a date within the next year."
        );
        assert_eq!(
            Rejected::TooLong { len: 601, max: 600 }.prose(),
            "That reminder text is too long (601 characters; the limit is 600). Shorten it to the essentials and try again — nothing was set."
        );
        assert_eq!(
            Rejected::Unparseable("bad input".into()).prose(),
            "I couldn't read that time (bad input). Give it as YYYY-MM-DDTHH:MM in the user's timezone, or say how many minutes from now. Nothing was set."
        );
        assert_eq!(
            Rejected::InPast {
                due_local: "2001-01-01T09:00".into(),
                now_local: "2026-09-10T14:00".into(),
                tz: "Europe/Berlin".into(),
            }
            .prose(),
            "Mon 1 Jan, 09:00 (Europe/Berlin) is already in the past — it's Thu 10 Sep, 14:00 now. Did you mean tomorrow, or another day? Nothing was set."
        );
    }

    fn naive(s: &str) -> chrono::NaiveDateTime {
        chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").unwrap()
    }

    #[test]
    fn repeat_words_round_trip_and_nonsense_is_refused() {
        for (input, want) in [
            ("", Repeat::Once),
            ("daily", Repeat::Daily),
            ("Every Day", Repeat::Daily),
            ("weekdays", Repeat::Weekdays),
            ("weekly", Repeat::Weekly),
            ("monthly", Repeat::Monthly),
        ] {
            assert_eq!(Repeat::parse(input), Some(want), "input {input:?}");
        }
        // Refused, not silently downgraded to Once — dropping a repeat the
        // member asked for is worse than saying no.
        for bad in ["fortnightly", "every other tuesday", "yearly", "0 9 * * *"] {
            assert_eq!(Repeat::parse(bad), None, "input {bad:?}");
        }
        assert_eq!(Repeat::Daily.as_str(), "daily");
        assert_eq!(Repeat::Once.as_str(), "", "Once is the empty column value");
        assert!(!Repeat::Once.repeats());
        assert!(Repeat::Weekdays.repeats());
    }

    #[test]
    fn the_next_occurrence_keeps_the_time_of_day() {
        assert_eq!(next_local(naive("2026-09-11T09:00"), Repeat::Daily), Some(naive("2026-09-12T09:00")));
        assert_eq!(next_local(naive("2026-09-11T09:00"), Repeat::Weekly), Some(naive("2026-09-18T09:00")));
        assert_eq!(next_local(naive("2026-09-11T09:00"), Repeat::Monthly), Some(naive("2026-10-11T09:00")));
        assert_eq!(next_local(naive("2026-09-11T09:00"), Repeat::Once), None);
    }

    #[test]
    fn weekdays_steps_over_the_weekend() {
        // 2026-09-11 is a Friday.
        assert_eq!(
            next_local(naive("2026-09-11T08:00"), Repeat::Weekdays),
            Some(naive("2026-09-14T08:00")),
            "Friday's next weekday is Monday"
        );
        // And an ordinary midweek step is just tomorrow.
        assert_eq!(
            next_local(naive("2026-09-14T08:00"), Repeat::Weekdays),
            Some(naive("2026-09-15T08:00"))
        );
    }

    #[test]
    fn monthly_clamps_a_short_month_without_getting_stuck_there() {
        // 31 Jan + 1 month has no 31 Feb; chrono clamps to the 28th.
        assert_eq!(next_local(naive("2027-01-31T07:00"), Repeat::Monthly), Some(naive("2027-02-28T07:00")));
        // 2028 is a leap year, so the clamp lands on the 29th.
        assert_eq!(next_local(naive("2028-01-31T07:00"), Repeat::Monthly), Some(naive("2028-02-29T07:00")));
    }

    #[test]
    fn a_daily_nine_am_stays_nine_am_across_both_clock_changes() {
        // THE test for this feature. Adding 24 hours of elapsed time
        // instead of a local day would make this 08:00 or 10:00 for half
        // the year, on every repeating reminder the household has.
        let berlin: chrono_tz::Tz = "Europe/Berlin".parse().unwrap();
        use chrono::TimeZone;

        // Spring forward: 2027-03-28, clocks go 02:00 -> 03:00.
        let before = naive("2027-03-27T09:00");
        let after = next_local(before, Repeat::Daily).unwrap();
        assert_eq!(after, naive("2027-03-28T09:00"));
        let as_utc = local_to_utc_forgiving(after, Some(berlin));
        assert_eq!(as_utc.with_timezone(&berlin).format("%H:%M").to_string(), "09:00");

        // Autumn back: 2026-10-25, clocks go 03:00 -> 02:00.
        let before = naive("2026-10-24T09:00");
        let after = next_local(before, Repeat::Daily).unwrap();
        let as_utc = local_to_utc_forgiving(after, Some(berlin));
        assert_eq!(as_utc.with_timezone(&berlin).format("%H:%M").to_string(), "09:00");

        // And the UTC offsets really did differ across the boundary,
        // otherwise the assertions above prove nothing.
        let a = berlin.from_utc_datetime(&local_to_utc_forgiving(naive("2026-10-24T09:00"), Some(berlin)).naive_utc());
        let b = berlin.from_utc_datetime(&local_to_utc_forgiving(naive("2026-10-26T09:00"), Some(berlin)).naive_utc());
        assert_ne!(a.offset().to_string(), b.offset().to_string(), "the clocks did change");
    }

    #[test]
    fn a_series_survives_the_hour_the_clock_skips() {
        // 02:30 daily in Berlin meets 2027-03-28, when 02:30 does not
        // exist. A one-off is refused there and the member picks again; a
        // series cannot be, because refusing ends it silently. It fires at
        // the first moment that does exist instead.
        let berlin: chrono_tz::Tz = "Europe/Berlin".parse().unwrap();
        let gap = naive("2027-03-28T02:30");
        let dt = local_to_utc_forgiving(gap, Some(berlin));
        let local = dt.with_timezone(&berlin);
        assert_eq!(local.format("%Y-%m-%d").to_string(), "2027-03-28");
        assert_eq!(local.format("%H:%M").to_string(), "03:00", "shifted to the first real minute");

        // The very next day is back to normal.
        let next = next_local(gap, Repeat::Daily).unwrap();
        let back = local_to_utc_forgiving(next, Some(berlin)).with_timezone(&berlin);
        assert_eq!(back.format("%H:%M").to_string(), "02:30", "and the series is not dragged along");
    }

    #[test]
    fn the_ambiguous_hour_picks_the_first_one() {
        // When the clocks go back, 02:30 happens twice. The member is
        // awake for the first.
        let berlin: chrono_tz::Tz = "Europe/Berlin".parse().unwrap();
        let dt = local_to_utc_forgiving(naive("2026-10-25T02:30"), Some(berlin));
        assert_eq!(dt.with_timezone(&berlin).format("%H:%M %z").to_string(), "02:30 +0200");
    }

    #[test]
    fn pretty_local_falls_back_to_the_raw_string() {
        assert_eq!(pretty_local("2026-09-10T09:00"), "Thu 10 Sep, 09:00");
        assert_eq!(pretty_local("not a time"), "not a time");
    }

    // ---- fit_text: a script's text is shortened, never cut mid-word ----

    #[test]
    fn text_that_fits_is_left_alone_apart_from_trimming() {
        assert_eq!(fit_text("  water the ferns  ", 40), ("water the ferns".to_string(), false));
        let exact = "a".repeat(MAX_API_TEXT_CHARS);
        assert_eq!(fit_text(&exact, MAX_API_TEXT_CHARS), (exact.clone(), false));
    }

    #[test]
    fn a_long_text_ends_after_the_last_whole_sentence() {
        let text = "The new build is out. It reads faster on long prompts. \
                    Cold prompts are still a little behind the old engine on the test machine";
        let (out, cut) = fit_text(text, 70);
        assert!(cut);
        assert_eq!(out, "The new build is out. It reads faster on long prompts. …");
        assert!(out.chars().count() <= 70);
    }

    #[test]
    fn without_a_sentence_end_it_stops_after_a_whole_word() {
        // The 2026-12-14 shape: comments joined with " | ", no full stop in
        // reach of the limit. The old callers chopped at the limit and the
        // reminder ended in half a word.
        let text = "New comment on #12 by sam (2026-12-08): the fix works on the big machine \
                    | New comment on #12 by alex (2026-12-10): thanks for testing it on the Galaxy";
        let (out, cut) = fit_text(text, 120);
        assert!(cut);
        assert!(out.ends_with('…'), "{out}");
        assert!(out.chars().count() <= 120, "{} chars", out.chars().count());
        let kept = out.trim_end_matches('…');
        assert!(text.starts_with(kept), "the kept part is the start of the text");
        // The character after the kept part is no letter or digit: no word
        // was split (a dangling ":" or "|" before the "…" is dropped).
        assert!(!text[kept.len()..].starts_with(char::is_alphanumeric), "cut inside a word: {out}");
        // No dangling separator in front of the ellipsis.
        assert!(!kept.trim_end().ends_with('|') && !kept.ends_with(' '), "{out}");
    }

    #[test]
    fn a_version_number_is_not_a_sentence_end() {
        // "1.3" must not end the text after "1." — the dot is followed by a
        // digit in the full text, even when the cut lands right after it.
        let text = format!("{} engine 1.3.10 is out and reads faster", "word ".repeat(20));
        let (out, _) = fit_text(&text, 113);
        assert!(!out.ends_with("1. …"), "{out}");
        assert!(!out.contains(" 1.…") && !out.contains(" 1.3…"), "{out}");
    }

    #[test]
    fn one_enormous_word_is_cut_rather_than_dropped() {
        let link = format!("https://example.org/{}", "x".repeat(300));
        let (out, cut) = fit_text(&link, 50);
        assert!(cut);
        assert_eq!(out.chars().count(), 49);
        assert!(out.starts_with("https://example.org/xx") && out.ends_with('…'));
    }

    #[test]
    fn shortening_never_splits_a_character() {
        let text = "Grüße aus Köln — ".repeat(200);
        for max in [10, 37, 100, 599, 600, 601, MAX_API_TEXT_CHARS] {
            let (out, cut) = fit_text(&text, max);
            assert!(cut);
            assert!(out.chars().count() <= max, "max {max}: {} chars", out.chars().count());
        }
    }

    #[test]
    fn a_script_may_send_more_than_a_chat_reminder_holds() {
        let script = "b".repeat(MAX_TEXT_CHARS + 400);
        assert!(check_text(&script).is_err(), "the chat's 600 still holds");
        assert!(check_text_within(&script, MAX_API_TEXT_CHARS).is_ok());
        assert_eq!(
            check_text_within(&"c".repeat(MAX_API_TEXT_CHARS + 1), MAX_API_TEXT_CHARS),
            Err(Rejected::TooLong { len: MAX_API_TEXT_CHARS + 1, max: MAX_API_TEXT_CHARS })
        );
    }
}
