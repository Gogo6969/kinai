//! Spell checking for the message box, done by the computer's own spell
//! checker: NSSpellChecker on macOS, the Windows spell-checking service, and
//! the enchant library on Linux (the one the web view itself is built on).
//! Nothing leaves the device and no word list ships with KinAI, so the
//! languages, learned words and names are whatever that computer knows.
//!
//! Two calls, both cheap enough for the UI thread they run on:
//! * [`check`] finds the wrong words of a text (ranges only);
//! * [`suggest`] is asked for one of those words when the writer clicks it.
//!
//! All positions are UTF-16 code units — what a JavaScript string index and
//! a textarea's `selectionStart` count, and what the macOS and Windows
//! checkers report natively.
//!
//! When a platform has no usable checker (enchant or its dictionaries are
//! missing, the Windows service knows none of the user's languages), both
//! calls return nothing and the message box simply shows no underlines.

use serde::Serialize;

/// One wrong word in the checked text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Misspelling {
    /// First UTF-16 code unit of the word.
    pub start: usize,
    /// Length in UTF-16 code units.
    pub len: usize,
    pub word: String,
}

/// Longest text looked at; a longer prompt is checked up to here.
const MAX_UNITS: usize = 20_000;
/// More wrong words than this are not worth underlining one by one.
const MAX_FINDINGS: usize = 60;
const MAX_SUGGESTIONS: usize = 4;

/// The wrong words of `text`, in order.
pub fn check(text: &str) -> Vec<Misspelling> {
    let units: Vec<u16> = text.encode_utf16().take(MAX_UNITS).collect();
    if units.iter().all(|u| *u == b' ' as u16 || *u == b'\n' as u16) {
        return Vec::new();
    }
    let text = String::from_utf16_lossy(&units);
    let mut found = platform::check(&text, &units);
    found.retain(|m| m.len > 0 && m.start + m.len <= units.len() && worth_flagging(&units, m));
    found.sort_by_key(|m| m.start);
    found.dedup_by_key(|m| m.start);
    if !platform::LANGUAGE_AWARE && mostly_wrong(found.len(), words(&units).len()) {
        return Vec::new();
    }
    found.truncate(MAX_FINDINGS);
    found
}

/// Where the checker cannot tell languages apart (Windows, Linux): a text
/// in which most of the words are "wrong" is not badly spelled — it is
/// written in a language this computer has no dictionary for. Underlining
/// all of it would only be noise, so nothing is shown. The bar is high on
/// purpose: a sentence with a slip in every second word is still shown.
fn mostly_wrong(wrong: usize, words: usize) -> bool {
    words >= 5 && wrong * 100 >= words * 60
}

/// Likely correct spellings for the word at `start`..`start+len` of `text`
/// (UTF-16 units), best first. The whole text comes along so the checker
/// can guess in the text's language. Empty when it has no idea — the popup
/// then says so instead of offering nonsense.
pub fn suggest(text: &str, start: usize, len: usize) -> Vec<String> {
    let units: Vec<u16> = text.encode_utf16().take(MAX_UNITS).collect();
    if len == 0 || len > 60 || start.checked_add(len).is_none_or(|end| end > units.len()) {
        return Vec::new();
    }
    let word = String::from_utf16_lossy(&units[start..start + len]);
    if word.trim().is_empty() {
        return Vec::new();
    }
    let text = String::from_utf16_lossy(&units);
    let mut out: Vec<String> = Vec::new();
    for s in platform::suggest(&text, start, len) {
        let s = s.trim().to_string();
        if !s.is_empty() && s != word && !out.contains(&s) {
            out.push(s);
        }
        if out.len() == MAX_SUGGESTIONS {
            break;
        }
    }
    out
}

/// A checker flags plenty that is not a spelling mistake in a chat prompt:
/// commands, links, file names, code, ids. Those stay un-underlined — a
/// message box that is red from end to end teaches people to ignore it.
fn worth_flagging(units: &[u16], m: &Misspelling) -> bool {
    let is_space = |u: u16| char::from_u32(u as u32).is_some_and(char::is_whitespace);
    // The whole whitespace-delimited token the word sits in.
    let mut a = m.start;
    while a > 0 && !is_space(units[a - 1]) {
        a -= 1;
    }
    let mut b = m.start + m.len;
    while b < units.len() && !is_space(units[b]) {
        b += 1;
    }
    let token = String::from_utf16_lossy(&units[a..b]);
    if token.starts_with('/') || token.starts_with('@') || token.starts_with('#') {
        return false; // a KinAI command, a handle, a tag
    }
    if token.contains("://") || token.contains('@') || token.contains('\\') || token.contains('_') {
        return false; // a link, an address, a path, an identifier
    }
    if token.starts_with("www.") || token.contains('`') {
        return false;
    }
    if token.chars().any(|c| c.is_ascii_digit()) {
        return false; // model names, versions, ids
    }
    // A dot or slash INSIDE the token: file names, domains, paths.
    let inner = token.trim_matches(|c: char| !c.is_alphanumeric());
    if inner.contains('.') || inner.contains('/') {
        return false;
    }
    let letters: Vec<char> = m.word.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() < 2 {
        return false;
    }
    // Short all-capitals words are abbreviations.
    if letters.len() <= 5 && letters.iter().all(|c| c.is_uppercase()) {
        return false;
    }
    // camelCase / PascalCase with an inner capital: product and code names.
    if letters.iter().skip(1).any(|c| c.is_uppercase()) && letters.iter().any(|c| c.is_lowercase()) {
        return false;
    }
    true
}

/// Words of a text with their UTF-16 positions: for counting, and for
/// platforms whose checker takes one word at a time. A word is letters, with
/// apostrophes or hyphens allowed inside it.
fn words(units: &[u16]) -> Vec<Misspelling> {
    let mut out = Vec::new();
    let mut pos = 0usize; // UTF-16 position of the current char
    let mut start: Option<usize> = None;
    let mut word = String::new();
    let chars: Vec<char> = char::decode_utf16(units.iter().copied())
        .map(|r| r.unwrap_or('\u{fffd}'))
        .collect();
    for (i, c) in chars.iter().enumerate() {
        let joiner = matches!(c, '\'' | '\u{2019}' | '-')
            && start.is_some()
            && chars.get(i + 1).is_some_and(|n| n.is_alphabetic());
        if c.is_alphabetic() || joiner {
            if start.is_none() {
                start = Some(pos);
            }
            word.push(*c);
        } else if let Some(s) = start.take() {
            out.push(Misspelling { start: s, len: pos - s, word: std::mem::take(&mut word) });
        }
        pos += c.len_utf16();
    }
    if let Some(s) = start {
        out.push(Misspelling { start: s, len: pos - s, word });
    }
    out
}

// ------------------------------------------------------------------ macOS

#[cfg(target_os = "macos")]
mod platform {
    use super::Misspelling;
    use objc2::rc::Retained;
    use objc2_app_kit::NSSpellChecker;
    use objc2_foundation::{NSLocale, NSRange, NSString, NSTextCheckingType};

    /// This platform settles the language of a text itself (see `decide`),
    /// so the "mostly wrong = unknown language" guess is not needed.
    pub const LANGUAGE_AWARE: bool = true;

    type Ranges = Vec<(usize, usize)>;

    /// "en-US" / "pt_BR" → "en" / "pt".
    fn primary(tag: &str) -> String {
        tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase()
    }

    /// The Mac's first spelling language. Not `checker.language()`: that one
    /// follows the text checked last, so after a German prompt a lone
    /// English word would be judged — and corrected — as German.
    fn own_language(checker: &NSSpellChecker) -> Retained<NSString> {
        checker
            .userPreferredLanguages()
            .iter()
            .next()
            .unwrap_or_else(|| checker.language())
    }

    /// What the Mac itself takes the text for, and what is wrong in THAT
    /// language. This is the call macOS text fields use ("Automatic by
    /// Language"). On its own it is too trusting: it picks among every
    /// spelling language the Mac has (thirty or more), and a short English
    /// sentence with a few slips is easily "recognised" as Norwegian, where
    /// half of the slips happen to be words. `decide` keeps it in check.
    fn detected(checker: &NSSpellChecker, s: &NSString) -> (Ranges, String) {
        checker.setAutomaticallyIdentifiesLanguages(true);
        let mut orthography = None;
        // SAFETY: no options dictionary, and a null word count is allowed.
        let results = unsafe {
            checker.checkString_range_types_options_inSpellDocumentWithTag_orthography_wordCount(
                s,
                NSRange::new(0, s.length()),
                NSTextCheckingType::Spelling.0,
                None,
                0,
                Some(&mut orthography),
                std::ptr::null_mut(),
            )
        };
        let ranges = results
            .iter()
            .map(|r| {
                let x = r.range();
                (x.location, x.length)
            })
            .collect();
        let lang = orthography
            .map(|o| o.dominantLanguage().to_string())
            .unwrap_or_else(|| "und".to_string());
        (ranges, lang)
    }

    /// What is wrong when the text is read as `language`, word by word.
    fn wrong_in(checker: &NSSpellChecker, s: &NSString, language: &NSString) -> Ranges {
        let total = s.length();
        let mut out = Vec::new();
        let mut at = 0usize;
        while at < total && out.len() < super::MAX_FINDINGS * 4 {
            // SAFETY: a null word count is allowed.
            let r: NSRange = unsafe {
                checker.checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                    s,
                    at as isize,
                    Some(language),
                    false,
                    0,
                    std::ptr::null_mut(),
                )
            };
            if r.length == 0 || r.location < at || r.location + r.length > total {
                break;
            }
            out.push((r.location, r.length));
            at = r.location + r.length;
        }
        out
    }

    /// The wrong ranges of the text and the language to guess corrections in.
    ///
    /// * The Mac's guess is believed when it names a language this Mac is
    ///   set to (System Settings → Language & Region).
    /// * Any other guess is believed only for a longer text that is nearly
    ///   clean in that language and mostly wrong in the Mac's own — a real
    ///   text in a foreign language, which is then checked in it.
    /// * Everything else is read in the Mac's own first language.
    fn decide(checker: &NSSpellChecker, s: &NSString, units: &[u16]) -> (Ranges, Retained<NSString>) {
        let own = own_language(checker);
        let (theirs, lang) = detected(checker, s);
        let lang_tag = primary(&lang);
        if lang_tag != "und" {
            let mut mine: Vec<String> = vec![primary(&own.to_string())];
            mine.extend(NSLocale::preferredLanguages().iter().map(|l| primary(&l.to_string())));
            if mine.contains(&lang_tag) {
                return (theirs, NSString::from_str(&lang));
            }
        }
        let ours = wrong_in(checker, s, &own);
        let words = super::words(units).len();
        if lang_tag != "und" && foreign_text(words, theirs.len(), ours.len()) {
            return (theirs, NSString::from_str(&lang));
        }
        (ours, own)
    }

    /// A text of `words` words with `theirs` wrong in the guessed language
    /// and `ours` wrong in the Mac's own: is it really in the guessed one?
    pub(super) fn foreign_text(words: usize, theirs: usize, ours: usize) -> bool {
        words >= 6 && theirs * 100 <= words * 20 && ours * 100 >= words * 50
    }

    pub fn check(text: &str, units: &[u16]) -> Vec<Misspelling> {
        let checker = NSSpellChecker::sharedSpellChecker();
        let s = NSString::from_str(text);
        let total = units.len();
        let (ranges, _) = decide(&checker, &s, units);
        ranges
            .into_iter()
            .filter(|(start, len)| *len > 0 && start + len <= total)
            .map(|(start, len)| Misspelling {
                start,
                len,
                word: String::from_utf16_lossy(&units[start..start + len]),
            })
            .collect()
    }

    pub fn suggest(text: &str, start: usize, len: usize) -> Vec<String> {
        let checker = NSSpellChecker::sharedSpellChecker();
        let s = NSString::from_str(text);
        if len == 0 || start + len > s.length() {
            return Vec::new();
        }
        // Guess in the language the text was checked in.
        let units: Vec<u16> = text.encode_utf16().collect();
        let (_, lang) = decide(&checker, &s, &units);
        match checker.guessesForWordRange_inString_language_inSpellDocumentWithTag(
            NSRange::new(start, len),
            &s,
            Some(&lang),
            0,
        ) {
            Some(list) => list.iter().map(|g| g.to_string()).collect(),
            None => Vec::new(),
        }
    }
}

// ---------------------------------------------------------------- Windows

#[cfg(target_os = "windows")]
mod platform {
    use super::Misspelling;
    use std::mem::ManuallyDrop;
    use std::sync::{mpsc, OnceLock};
    use std::time::Duration;
    use windows::core::{HSTRING, PCWSTR, PWSTR};
    use windows::Win32::Globalization::{
        ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory, CORRECTIVE_ACTION_NONE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };

    /// No language detection here: see `mostly_wrong`.
    pub const LANGUAGE_AWARE: bool = false;

    /// Work for the spelling thread.
    type Job = Box<dyn FnOnce(&[ISpellChecker]) + Send>;

    /// The way to the one thread that talks to Windows' spell checker.
    /// `None` when that thread could not be started.
    ///
    /// Everything goes through this single thread, which never ends and
    /// never gives its checkers back. The first version kept checkers on
    /// whichever thread asked, and the Windows test run (every test a
    /// thread of its own) died with an access violation. Windows' checker
    /// is not made to be used from many threads at once, nor to be let go
    /// of while a thread is ending; one lasting thread rules out both.
    static WORKER: OnceLock<Option<mpsc::Sender<Job>>> = OnceLock::new();

    /// How long a caller waits for the spelling thread before it goes on
    /// without underlines. The caller can be the window's own thread.
    #[cfg(not(test))]
    const PATIENCE: Duration = Duration::from_secs(3);
    /// In a test run several hundred tests share a small, busy machine, and
    /// the checker's first answer can take longer than a person would wait;
    /// a test must not mistake "slow" for "no suggestion".
    #[cfg(test)]
    const PATIENCE: Duration = Duration::from_secs(120);

    fn worker() -> Option<&'static mpsc::Sender<Job>> {
        WORKER
            .get_or_init(|| {
                let (tx, rx) = mpsc::channel::<Job>();
                std::thread::Builder::new()
                    .name("kinai-spell".into())
                    .spawn(move || {
                        // One checker per language of the user; empty when
                        // the spell-checking service knows none of them.
                        // Never dropped: see WORKER.
                        let checkers = ManuallyDrop::new(make_checkers());
                        for job in rx {
                            job(&checkers);
                        }
                    })
                    .ok()
                    .map(|_| tx)
            })
            .as_ref()
    }

    /// Run `f` on the spelling thread and wait for its answer; `default`
    /// when the thread is gone or too slow.
    fn with_checkers<T: Send + 'static>(
        default: T,
        f: impl FnOnce(&[ISpellChecker]) -> T + Send + 'static,
    ) -> T {
        let Some(tx) = worker() else { return default };
        let (back, answer) = mpsc::channel::<T>();
        let job: Job = Box::new(move |checkers| {
            let _ = back.send(f(checkers));
        });
        if tx.send(job).is_err() {
            return default;
        }
        answer.recv_timeout(PATIENCE).unwrap_or(default)
    }

    /// The languages to accept: the user's own language list, then the
    /// system locale, then US English — whichever the service supports.
    fn wanted_languages() -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Ok(list) = windows::System::UserProfile::GlobalizationPreferences::Languages() {
            for tag in &list {
                out.push(tag.to_string());
            }
        }
        let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
        // SAFETY: the buffer is valid for its whole length.
        let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) };
        if n > 1 {
            out.push(String::from_utf16_lossy(&buf[..(n as usize - 1)]));
        }
        out.push("en-US".to_string());
        let mut seen: Vec<String> = Vec::new();
        out.retain(|l| {
            let key = l.to_ascii_lowercase();
            if seen.contains(&key) {
                false
            } else {
                seen.push(key);
                true
            }
        });
        out
    }

    fn make_checkers() -> Vec<ISpellChecker> {
        // SAFETY: plain COM setup on the spelling thread, which belongs to
        // this module alone and waits on a channel — so it joins the
        // multithreaded apartment, which needs no message loop.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let factory: ISpellCheckerFactory =
                match CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) {
                    Ok(f) => f,
                    Err(_) => return Vec::new(),
                };
            let mut out = Vec::new();
            for lang in wanted_languages() {
                let tag = HSTRING::from(lang.as_str());
                let supported = factory
                    .IsSupported(PCWSTR(tag.as_ptr()))
                    .map(|b| b.as_bool())
                    .unwrap_or(false);
                if !supported {
                    continue;
                }
                if let Ok(c) = factory.CreateSpellChecker(PCWSTR(tag.as_ptr())) {
                    out.push(c);
                }
                if out.len() == 3 {
                    break;
                }
            }
            out
        }
    }

    /// What one checker calls wrong: (start, length) in UTF-16 units.
    fn errors_of(checker: &ISpellChecker, text: &HSTRING) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        // SAFETY: COM calls on interfaces we own; every out value is checked.
        unsafe {
            let Ok(errors) = checker.Check(PCWSTR(text.as_ptr())) else {
                return out;
            };
            loop {
                let mut item = None;
                if errors.Next(&mut item).is_err() {
                    break;
                }
                let Some(e) = item else { break };
                let action = e.CorrectiveAction().unwrap_or(CORRECTIVE_ACTION_NONE);
                if action == CORRECTIVE_ACTION_NONE {
                    continue;
                }
                if let (Ok(start), Ok(len)) = (e.StartIndex(), e.Length()) {
                    out.push((start as usize, len as usize));
                }
                if out.len() > super::MAX_FINDINGS * 4 {
                    break;
                }
            }
        }
        out
    }

    pub fn check(text: &str, units: &[u16]) -> Vec<Misspelling> {
        let h = HSTRING::from(text);
        let wrong = with_checkers(Vec::new(), move |checkers| {
            let Some((first, rest)) = checkers.split_first() else {
                return Vec::new();
            };
            let mut wrong = errors_of(first, &h);
            // Wrong only when every language of the user calls it wrong.
            for other in rest {
                let theirs = errors_of(other, &h);
                wrong.retain(|w| theirs.contains(w));
            }
            wrong
        });
        wrong
            .into_iter()
            .filter(|(s, l)| *l > 0 && s + l <= units.len())
            .map(|(s, l)| Misspelling {
                start: s,
                len: l,
                word: String::from_utf16_lossy(&units[s..s + l]),
            })
            .collect()
    }

    pub fn suggest(text: &str, start: usize, len: usize) -> Vec<String> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let word = String::from_utf16_lossy(&units[start..start + len]);
        let h = HSTRING::from(word.as_str());
        with_checkers(Vec::new(), move |checkers| {
            let mut out = Vec::new();
            for checker in checkers {
                // SAFETY: COM calls on interfaces we own; each returned
                // string is copied and then freed exactly once.
                unsafe {
                    let Ok(list) = checker.Suggest(PCWSTR(h.as_ptr())) else {
                        continue;
                    };
                    for _ in 0..super::MAX_SUGGESTIONS {
                        let mut one = [PWSTR::null()];
                        let mut got = 0u32;
                        let _ = list.Next(&mut one, Some(&mut got));
                        if got == 0 || one[0].is_null() {
                            break;
                        }
                        if let Ok(s) = one[0].to_string() {
                            out.push(s);
                        }
                        CoTaskMemFree(Some(one[0].0 as *const _));
                    }
                }
            }
            out
        })
    }
}

// ------------------------------------------------------------------ Linux

#[cfg(target_os = "linux")]
mod platform {
    use super::Misspelling;
    use std::cell::RefCell;
    use std::ffi::{c_char, c_int, c_void, CStr, CString};

    /// No language detection here: see `mostly_wrong`.
    pub const LANGUAGE_AWARE: bool = false;

    /// libenchant-2, loaded at run time. The web view (WebKitGTK) depends on
    /// it, so it is there wherever KinAI runs; whether it has a dictionary
    /// for the user's language is up to that computer.
    struct Enchant {
        _lib: libloading::Library,
        dicts: Vec<*mut c_void>,
        check: unsafe extern "C" fn(*mut c_void, *const c_char, isize) -> c_int,
        suggest: unsafe extern "C" fn(*mut c_void, *const c_char, isize, *mut usize) -> *mut *mut c_char,
        free_list: unsafe extern "C" fn(*mut c_void, *mut *mut c_char),
    }

    thread_local! {
        static ENCHANT: RefCell<Option<Option<Enchant>>> = const { RefCell::new(None) };
    }

    /// Languages to accept: the session's own (LANGUAGE, LC_ALL,
    /// LC_MESSAGES, LANG), then US English.
    fn wanted_languages() -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(var) {
                for part in v.split(':') {
                    let tag = part.split('.').next().unwrap_or("").split('@').next().unwrap_or("");
                    if tag.len() >= 2 && tag != "C" && tag != "POSIX" {
                        out.push(tag.to_string());
                    }
                }
            }
        }
        out.push("en_US".to_string());
        let mut seen: Vec<String> = Vec::new();
        out.retain(|l| {
            if seen.contains(l) {
                false
            } else {
                seen.push(l.clone());
                true
            }
        });
        out
    }

    fn load() -> Option<Enchant> {
        // SAFETY: the functions are looked up by their documented names and
        // called with their documented C signatures (enchant.h, version 2).
        unsafe {
            let lib = ["libenchant-2.so.2", "libenchant-2.so"]
                .iter()
                .find_map(|n| libloading::Library::new(n).ok())?;
            let broker_init: libloading::Symbol<unsafe extern "C" fn() -> *mut c_void> =
                lib.get(b"enchant_broker_init\0").ok()?;
            let dict_exists: libloading::Symbol<unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int> =
                lib.get(b"enchant_broker_dict_exists\0").ok()?;
            let request: libloading::Symbol<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void> =
                lib.get(b"enchant_broker_request_dict\0").ok()?;
            let check = *lib
                .get::<unsafe extern "C" fn(*mut c_void, *const c_char, isize) -> c_int>(b"enchant_dict_check\0")
                .ok()?;
            let suggest = *lib
                .get::<unsafe extern "C" fn(*mut c_void, *const c_char, isize, *mut usize) -> *mut *mut c_char>(
                    b"enchant_dict_suggest\0",
                )
                .ok()?;
            let free_list = *lib
                .get::<unsafe extern "C" fn(*mut c_void, *mut *mut c_char)>(b"enchant_dict_free_string_list\0")
                .ok()?;
            // The broker lives as long as the process; it is never freed.
            let broker = broker_init();
            if broker.is_null() {
                return None;
            }
            let mut dicts = Vec::new();
            for lang in wanted_languages() {
                let Ok(tag) = CString::new(lang) else { continue };
                if dict_exists(broker, tag.as_ptr()) == 0 {
                    continue;
                }
                let d = request(broker, tag.as_ptr());
                if !d.is_null() {
                    dicts.push(d);
                }
                if dicts.len() == 3 {
                    break;
                }
            }
            if dicts.is_empty() {
                return None;
            }
            Some(Enchant { _lib: lib, dicts, check, suggest, free_list })
        }
    }

    fn with_enchant<T>(default: T, f: impl FnOnce(&Enchant) -> T) -> T {
        ENCHANT.with(|cell| {
            let mut slot = cell.borrow_mut();
            match slot.get_or_insert_with(load) {
                Some(e) => f(e),
                None => default,
            }
        })
    }

    pub fn check(_text: &str, units: &[u16]) -> Vec<Misspelling> {
        with_enchant(Vec::new(), |e| {
            super::words(units)
                .into_iter()
                .filter(|w| {
                    let Ok(c) = CString::new(w.word.as_str()) else { return false };
                    let n = c.as_bytes().len() as isize;
                    // Wrong only when every dictionary calls it wrong (0 =
                    // correct, >0 = wrong, <0 = the dictionary failed).
                    // SAFETY: valid dictionary, valid NUL-terminated word.
                    e.dicts.iter().all(|d| unsafe { (e.check)(*d, c.as_ptr(), n) } > 0)
                })
                .collect()
        })
    }

    pub fn suggest(text: &str, start: usize, len: usize) -> Vec<String> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let word = String::from_utf16_lossy(&units[start..start + len]);
        with_enchant(Vec::new(), |e| {
            let Ok(c) = CString::new(word) else { return Vec::new() };
            let n = c.as_bytes().len() as isize;
            let mut out = Vec::new();
            for d in &e.dicts {
                let mut count = 0usize;
                // SAFETY: valid dictionary and word; the returned list holds
                // `count` C strings and is freed with its own function.
                unsafe {
                    let list = (e.suggest)(*d, c.as_ptr(), n, &mut count);
                    if list.is_null() {
                        continue;
                    }
                    for i in 0..count.min(super::MAX_SUGGESTIONS) {
                        let p = *list.add(i);
                        if !p.is_null() {
                            out.push(CStr::from_ptr(p).to_string_lossy().into_owned());
                        }
                    }
                    (e.free_list)(*d, list);
                }
            }
            out
        })
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod platform {
    use super::Misspelling;
    pub const LANGUAGE_AWARE: bool = false;
    pub fn check(_text: &str, _units: &[u16]) -> Vec<Misspelling> {
        Vec::new()
    }
    pub fn suggest(_text: &str, _start: usize, _len: usize) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str, word: &str) -> (Vec<u16>, Misspelling) {
        let units: Vec<u16> = text.encode_utf16().collect();
        let byte = text.find(word).expect("word in text");
        let start = text[..byte].encode_utf16().count();
        let len = word.encode_utf16().count();
        (units, Misspelling { start, len, word: word.to_string() })
    }

    #[test]
    fn ordinary_wrong_words_are_flagged() {
        let (u, w) = m("the wether is nice", "wether");
        assert!(worth_flagging(&u, &w));
    }

    #[test]
    fn commands_links_names_and_ids_are_left_alone() {
        for (text, word) in [
            ("/picHQ a castle", "picHQ"),
            ("see https://exampel.test/pagee now", "exampel"),
            ("mail me at somone@exampel.test", "somone"),
            ("open confg.toml please", "confg"),
            ("use qwen3 for this", "qwen"),
            ("the snake_caze name", "caze"),
            ("ask the LLM", "LLM"),
            ("try TensorFold today", "TensorFold"),
            ("run `cargoo` now", "cargoo"),
            ("the path src/telegrm/mod", "telegrm"),
        ] {
            let (u, w) = m(text, word);
            assert!(!worth_flagging(&u, &w), "{word:?} in {text:?} must not be flagged");
        }
    }

    #[test]
    fn words_are_cut_with_utf16_positions() {
        // The emoji is two UTF-16 units; the umlaut word is one unit per letter.
        let units: Vec<u16> = "Hi 😀 schöne don't well-known x".encode_utf16().collect();
        let got: Vec<(usize, usize, String)> =
            words(&units).into_iter().map(|w| (w.start, w.len, w.word)).collect();
        assert_eq!(
            got,
            vec![
                (0, 2, "Hi".to_string()),
                (6, 6, "schöne".to_string()),
                (13, 5, "don't".to_string()),
                (19, 10, "well-known".to_string()),
                (30, 1, "x".to_string()),
            ]
        );
    }

    #[test]
    fn a_text_in_an_unknown_language_gets_no_underlines() {
        assert!(mostly_wrong(6, 8));
        assert!(mostly_wrong(3, 5));
        assert!(!mostly_wrong(3, 6), "a slip in every second word is still shown");
        assert!(!mostly_wrong(4, 4), "too short to judge");
        assert!(!mostly_wrong(3, 12));
    }

    #[test]
    fn empty_and_blank_text_is_never_sent_to_the_checker() {
        assert!(check("").is_empty());
        assert!(check("  \n ").is_empty());
        assert!(suggest("  ", 0, 2).is_empty());
        assert!(suggest("word", 2, 9).is_empty(), "a range outside the text");
    }

    /// The real checker of the machine running the tests. On macOS it is
    /// always there. Windows needs an English speller installed and Linux
    /// libenchant-2 plus an English dictionary; where that is missing the
    /// test says so and passes — set KINAI_SPELL_REQUIRED=1 to make a
    /// missing checker a failure instead.
    #[test]
    fn the_computers_own_checker_finds_a_wrong_word_and_offers_the_right_one() {
        let text = "I did not recieve the letter 😀 but the rest of this is fine.";
        let found = check(text);
        if found.is_empty() && cfg!(not(target_os = "macos")) && std::env::var("KINAI_SPELL_REQUIRED").is_err() {
            eprintln!("SPELL TEST SKIPPED: no spell checker for English on this machine");
            return;
        }
        eprintln!("SPELL TEST RAN against this machine's checker");
        assert_eq!(found.len(), 1, "exactly the one wrong word: {found:?}");
        assert_eq!(found[0].word, "recieve");
        assert_eq!((found[0].start, found[0].len), (10, 7));
        let ideas = suggest(text, 10, 7);
        assert!(ideas.iter().any(|s| s == "receive"), "suggestions: {ideas:?}");

        // A position AFTER the emoji must still be right (UTF-16 counting).
        let found = check("Fine 😀 then there is a mistaek in this one.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].word, "mistaek");
        assert_eq!(found[0].start, 24);

        // A single wrong word, too short to tell its language.
        let found = check("definately");
        assert_eq!(found.len(), 1, "{found:?}");
        let ideas = suggest("definately", 0, 10);
        assert!(ideas.iter().any(|s| s == "definitely"), "suggestions: {ideas:?}");

        // A correct sentence stays clean.
        assert!(check("The weather is nice today and we are going for a walk.").is_empty());
    }

    /// A short English sentence with several slips used to be "recognised"
    /// as Norwegian, where two of the three slips are words — one underline
    /// instead of three.
    #[cfg(target_os = "macos")]
    #[test]
    fn several_slips_in_a_short_sentence_are_all_found() {
        let words = |t: &str| check(t).into_iter().map(|m| m.word).collect::<Vec<_>>();
        assert_eq!(words("Goodbye mye deare friende"), ["mye", "deare", "friende"]);
        assert_eq!(words("Thiss is wronng and alsso strange"), ["Thiss", "wronng", "alsso"]);
        assert_eq!(words("I like mye house"), ["mye"]);
        let ideas = suggest("Goodbye mye deare friende", 18, 7);
        assert!(ideas.iter().any(|s| s == "friend"), "suggestions: {ideas:?}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn only_a_longer_clean_text_counts_as_a_foreign_language() {
        use super::platform::foreign_text;
        assert!(foreign_text(9, 0, 6), "a clean sentence, mostly wrong in the own language");
        assert!(foreign_text(9, 1, 6), "one slip in it is fine");
        assert!(!foreign_text(4, 1, 3), "too short to be sure");
        assert!(!foreign_text(9, 3, 6), "not clean in the guessed language either");
        assert!(!foreign_text(9, 0, 2), "mostly fine in the own language: it IS the own language");
    }

    /// A longer German sentence on an English Mac is checked as German.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_german_sentence_is_checked_as_german_on_a_mac() {
        assert!(check("Heute ist das Wetter schön und wir gehen spazieren.").is_empty());
        let found = check("Das ist ein schöner Satz mit einem Fehlr darin.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].word, "Fehlr");
        let ideas = suggest("Das ist ein schöner Satz mit einem Fehlr darin.", found[0].start, found[0].len);
        assert!(ideas.iter().any(|s| s == "Fehler"), "suggestions: {ideas:?}");
    }
}
