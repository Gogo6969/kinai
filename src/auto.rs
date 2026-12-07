//! `/auto`: which of the two everyday models answers a message — the fast
//! one, or the one that thinks longer ("high", the `balanced` slot).
//!
//! Rules, not a model call: a call that decides would add its own delay to
//! every message, and the point of the fast model is that it starts at
//! once. So the decision reads the message itself. It starts on fast and
//! moves to high when the message looks like it needs working out:
//!
//!   * the person asks for it ("think", "carefully", "step by step"),
//!   * maths or logic,
//!   * a comparison,
//!   * a plan with several steps,
//!   * code,
//!   * a long message, or a document attached to it.
//!
//! Once a conversation has moved to high it stays there for the next
//! [`HOLD_TURNS`] messages. Two reasons: a follow-up ("and the second
//! one?") belongs to the question before it, and every change of model
//! makes the server read the whole conversation again, because the thinking
//! setting sits at the very start of what it is given (measured: about two
//! seconds for a 4,300-token prompt, against a tenth of a second when
//! nothing changed).
//!
//! The words are English, German and Spanish. A wrong pick is cheap in both
//! directions — the fast model still answers, the high model takes under a
//! second longer on an easy question — and it is visible: the badge under
//! every answer names the model that gave it, and `/fast` or `/high` fixes
//! one model for the conversation.
//!
//! Nothing here reaches for the uncensored or the online model. Those are
//! only ever chosen by the person.

/// How many further messages a conversation stays on high after one that
/// needed it.
pub const HOLD_TURNS: usize = 3;

/// From this length on a message counts as long. A pasted e-mail, a
/// contract clause, a log: text someone wants worked through, not a quick
/// question.
const LONG_MESSAGE_CHARS: usize = 600;

/// Phrases that ask for care. Matched anywhere in the lowered message.
const ASKED: &[&str] = &[
    "step by step",
    "step-by-step",
    "carefully",
    "thoroughly",
    "in detail",
    "take your time",
    "reason through",
    "think hard",
    "think about",
    "think through",
    "think it through",
    "schritt für schritt",
    "sorgfältig",
    "gründlich",
    "ausführlich",
    "im detail",
    "denk nach",
    "denke nach",
    "überleg",
    "paso a paso",
    "con cuidado",
    "detalladamente",
    "piénsalo",
    "piensa bien",
];

/// Words that ask for care, matched as whole words only ("think", but not
/// "rethinking the kitchen").
const ASKED_WORDS: &[&str] = &["think", "analyze", "analyse", "analysiere", "analiza"];

const MATHS: &[&str] = &[
    "calculate",
    "compute",
    "equation",
    "probability",
    "percent of",
    "percentage of",
    "derivative",
    "integral",
    "logic puzzle",
    "riddle",
    "how many ways",
    "berechne",
    "ausrechnen",
    "rechne",
    "gleichung",
    "wahrscheinlichkeit",
    "prozent von",
    "wie viel ist",
    "wieviel ist",
    "rätsel",
    "calcula",
    "ecuación",
    "probabilidad",
    "por ciento de",
    "cuánto es",
    "acertijo",
];

const MATHS_WORDS: &[&str] = &["solve", "prove", "löse", "beweise", "resuelve", "demuestra"];

const COMPARE: &[&str] = &[
    "compare",
    "comparison",
    "difference between",
    "differences between",
    "pros and cons",
    "advantages and disadvantages",
    "which is better",
    "which one is better",
    "trade-off",
    "tradeoff",
    "vergleich",
    "unterschied zwischen",
    "unterschiede zwischen",
    "vor- und nachteile",
    "vor und nachteile",
    "was ist besser",
    "welches ist besser",
    "compara",
    "diferencia entre",
    "diferencias entre",
    "ventajas y desventajas",
    "cuál es mejor",
];

const COMPARE_WORDS: &[&str] = &["versus", "vs", "vs."];

const PLAN: &[&str] = &[
    "itinerary",
    "roadmap",
    "strategy",
    "schedule for",
    "plan for",
    "make a plan",
    "a plan to",
    "steps to",
    "plan für",
    "einen plan",
    "reiseplan",
    "zeitplan",
    "strategie",
    "anleitung",
    "schritte um",
    "itinerario",
    "estrategia",
    "un plan para",
    "pasos para",
];

const CODE: &[&str] = &[
    "```",
    "stack trace",
    "traceback",
    "source code",
    "quellcode",
    "código fuente",
    "regular expression",
    "regulärer ausdruck",
];

const CODE_WORDS: &[&str] = &[
    "code", "script", "skript", "function", "funktion", "regex", "python", "javascript", "typescript", "sql", "bash",
    "debug", "compile", "kompiliere", "exception", "programming", "programmiere", "programmieren", "código",
];

/// Is `word` in `text` as a word of its own — not inside a longer one?
/// `text` is already lowered.
fn has_word(text: &str, word: &str) -> bool {
    let mut from = 0;
    while let Some(at) = text[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric) {
            return true;
        }
        from = end;
    }
    false
}

/// A sum written out: a number, an operator, a number ("17 * 23",
/// "3.5+2", "12 / 4"). A minus or a slash only counts with spaces around
/// it, so that a date (2031-04-12), a telephone number or a fraction of a
/// page (1/2) is not taken for arithmetic; neither is a time (14:30).
fn has_arithmetic(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let strong = matches!(c, '+' | '*' | '×' | '÷' | '^' | '=');
        let weak = matches!(c, '-' | '/');
        if !strong && !weak {
            continue;
        }
        let spaced = i > 0 && chars[i - 1] == ' ' && chars.get(i + 1) == Some(&' ');
        if weak && !spaced {
            continue;
        }
        let digit_before = chars[..i].iter().rev().find(|ch| **ch != ' ').is_some_and(char::is_ascii_digit);
        let digit_after = chars[i + 1..].iter().find(|ch| **ch != ' ').is_some_and(char::is_ascii_digit);
        if digit_before && digit_after {
            return true;
        }
    }
    false
}

/// Why this message, read by itself, wants the high model — or `None` when
/// the fast one will do. The reason is a fixed word for the log; nothing of
/// the message is ever logged.
pub fn needs_high(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let any = |list: &[&str]| list.iter().any(|p| lower.contains(p));
    let any_word = |list: &[&str]| list.iter().any(|w| has_word(&lower, w));
    if any(ASKED) || any_word(ASKED_WORDS) {
        return Some("asked");
    }
    if any(MATHS) || any_word(MATHS_WORDS) || has_arithmetic(&lower) {
        return Some("maths");
    }
    if any(COMPARE) || any_word(COMPARE_WORDS) {
        return Some("comparison");
    }
    if any(PLAN) {
        return Some("plan");
    }
    if any(CODE) || any_word(CODE_WORDS) {
        return Some("code");
    }
    if text.chars().count() >= LONG_MESSAGE_CHARS {
        return Some("long");
    }
    None
}

/// The decision for one message of a conversation on auto. `earlier` holds
/// the person's messages before this one, newest first; only the first
/// [`HOLD_TURNS`] are looked at. `Some(reason)` means high.
pub fn pick(current: &str, earlier: &[String], has_document: bool) -> Option<&'static str> {
    if has_document {
        return Some("document");
    }
    if let Some(why) = needs_high(current) {
        return Some(why);
    }
    let held = earlier
        .iter()
        // A command is not a question (`/pic a robot writing code`); a
        // message that started with `/auto` is one.
        .filter(|m| {
            let t = m.trim_start();
            !t.starts_with('/') || t.to_ascii_lowercase().starts_with("/auto")
        })
        .take(HOLD_TURNS)
        .any(|m| needs_high(m).is_some());
    held.then_some("held")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyday_questions_stay_on_fast() {
        for q in [
            "What's the weather tomorrow?",
            "hi",
            "Wie spät ist es in Tokio?",
            "Remind me at 6 to call the dentist",
            "Who wrote Faust?",
            "What is the capital of Peru?",
            "Translate 'good morning' into Italian",
            "¿Qué tiempo hace hoy?",
            "Call me back on 555-0100 after 14:30",
            "The appointment is on 2031-04-12, page 1/2",
            "What's the discount for members?",
            "I'm rethinking the kitchen colours",
        ] {
            assert_eq!(needs_high(q), None, "{q}");
        }
    }

    #[test]
    fn a_message_that_needs_working_out_goes_to_high() {
        for (q, why) in [
            ("Think about whether we should lease or buy", "asked"),
            ("Explain it step by step please", "asked"),
            ("Bitte gründlich prüfen", "asked"),
            ("Explícalo paso a paso", "asked"),
            ("What is 17 * 23?", "maths"),
            ("3.5+2", "maths"),
            ("how much is 120 - 45", "maths"),
            ("Solve x^2 = 49", "maths"),
            ("Berechne die Fläche eines Kreises mit Radius 4", "maths"),
            ("Compare a heat pump with a gas boiler", "comparison"),
            ("Was ist der Unterschied zwischen Miete und Leasing?", "comparison"),
            ("OLED vs LCD for a bright room", "comparison"),
            ("Make a plan for a three-day trip to Lisbon", "plan"),
            ("Ich brauche einen Zeitplan für den Umzug", "plan"),
            ("Why does this Python script print nothing?", "code"),
            ("```\nlet x = 1;\n```", "code"),
            ("Write a regex for postcodes", "code"),
        ] {
            assert_eq!(needs_high(q), Some(why), "{q}");
        }
    }

    #[test]
    fn short_words_only_count_as_whole_words() {
        assert_eq!(needs_high("What is the postcode of the town hall?"), None);
        assert_eq!(needs_high("He drives a trusty old van"), None);
        assert_eq!(needs_high("Is the canvas big enough?"), None, "vs inside a word");
        assert_eq!(needs_high("Is there a bug in my code?"), Some("code"));
    }

    #[test]
    fn a_long_message_goes_to_high() {
        let long = "word ".repeat(130);
        assert_eq!(needs_high(&long), Some("long"));
        assert_eq!(needs_high(&"word ".repeat(100)), None);
    }

    #[test]
    fn a_document_goes_to_high_whatever_the_text_says() {
        assert_eq!(pick("what does it say?", &[], true), Some("document"));
    }

    #[test]
    fn a_conversation_stays_on_high_for_the_next_three_messages_and_then_returns() {
        let hard = "Compare a heat pump with a gas boiler".to_string();
        let easy = |n: usize| -> Vec<String> { (0..n).map(|i| format!("and number {i}?")).collect() };
        // The messages before the current one, newest first.
        let mut earlier = vec![hard.clone()];
        assert_eq!(pick("and in winter?", &earlier, false), Some("held"), "1st follow-up");
        earlier = [easy(1), vec![hard.clone()]].concat();
        assert_eq!(pick("and in summer?", &earlier, false), Some("held"), "2nd follow-up");
        earlier = [easy(2), vec![hard.clone()]].concat();
        assert_eq!(pick("ok", &earlier, false), Some("held"), "3rd follow-up");
        earlier = [easy(3), vec![hard]].concat();
        assert_eq!(pick("thanks", &earlier, false), None, "4th follow-up is back on fast");
    }

    #[test]
    fn a_command_in_between_neither_holds_nor_uses_up_a_turn() {
        let earlier = vec![
            "/pic a robot writing code".to_string(),
            "what's for dinner?".to_string(),
        ];
        assert_eq!(pick("and tomorrow?", &earlier, false), None, "a picture command is not a question");
        let earlier = vec!["/auto compare a kettle with a pan".to_string()];
        assert_eq!(pick("which is cheaper?", &earlier, false), Some("held"), "a question sent with /auto counts");
    }
}
