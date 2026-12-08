//! The Arcade Club: how a member signs in.
//!
//! What is the club's in Kislap (`edition.rs`) opens for a member who has signed in once on
//! this computer. Signing in is one question: is this e-mail address, or this ID number, on
//! the club's list?
//!
//! **The list is a sheet the club keeps** (a Google Sheet), and it grows as people join.
//! Kislap never reads it. A small script that belongs to the sheet (`tools/club/Code.gs`,
//! which the club puts on its sheet once) is asked, and answers yes or no, and to a member
//! the name in their own row where the club lets it: the list itself stays where it is,
//! and nobody is told about a row that is not theirs. Where that script is to be found is
//! written in `club.json` at the head of the project on GitHub, so that the club can move
//! its list, or give the address of the page where one joins, without a new Kislap.
//!
//! **What goes over the network** is what was typed into the page, to that script, and
//! nothing else; and only when "Sign in" is pressed, or when a pass that is a month old is
//! looked at again. This is the one thing Kislap itself asks the network for.
//!
//! **What is kept** is a pass in the settings of this computer: what was typed, since when,
//! and when the list was last asked. It holds for ninety days without the network, so that a
//! laptop in a room without Wi-Fi still opens. A member who is taken off the list is out the
//! next time the list is asked.
//!
//! There is no password: whoever knows an address that is on the list can sign in with it.
//! That is what was asked for ("a simple one, just to check if they are in this list"), and
//! it keeps honest people honest. It is not a lock for anything that must be kept.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Where it is written down where the club keeps its list.
pub const WHERE: &str = "https://raw.githubusercontent.com/JanClyde05/Kislap/main/club.json";
/// The list, and the page where one joins, for when `WHERE` cannot be read. Empty until the
/// club has them.
const LIST: &str = "";
const JOIN: &str = "";

/// After so long a pass is looked at again when the program starts, s.
const LOOK_AGAIN: u64 = 30 * 86_400;
/// And so long it holds when the list cannot be reached, s.
const HOLDS: u64 = 90 * 86_400;
/// The most letters of a name that are kept and shown.
pub const NAME_LONGEST: usize = 60;

/// What a member keeps on this computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pass {
    /// What was typed: the e-mail address or the ID number that is on the list.
    pub who: String,
    /// When it was first signed in with, and when the list last said yes: seconds since 1970.
    pub since: u64,
    pub checked: u64,
    /// What shows that the three above were written by Kislap and not by hand.
    pub seal: String,
    /// The name the list has for this member, and the given names of it, when the list
    /// tells them: to greet by. They open nothing, and are not under the seal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
}

/// What the list calls a member: the name in their row, and the given names of it where
/// the list can tell them apart. Nothing, where the club keeps the names to itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Called {
    pub name: Option<String>,
    pub first: Option<String>,
}

/// Seconds since 1970, by the clock of the computer.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

/// The day a moment falls on where this computer is, written out: `7 December 2026`. By
/// the clock on the wall there: somebody in Manila who signs in at two in the morning has
/// done so on the day Manila has, which is not yet the day of universal time.
pub fn day_of(seconds: u64) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let (year, month, day) = local_day(seconds).unwrap_or_else(|| universal_day(seconds));
    format!("{day} {} {year}", MONTHS[(month.clamp(1, 12) - 1) as usize])
}

/// The year, the month and the day of a moment, by universal time.
fn universal_day(seconds: u64) -> (i64, u32, u32) {
    // The count of days turned into a year, a month and a day: years are taken to begin in
    // March, so that the day a leap year adds is the last of them.
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 { from_march + 3 } else { from_march - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month as u32, day as u32)
}

/// The same by the time of the place this computer is set to, which Windows knows.
#[cfg(windows)]
fn local_day(seconds: u64) -> Option<(i64, u32, u32)> {
    /// A moment as Windows keeps it in a file: tenths of a microsecond since the year 1601.
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    /// A moment as Windows writes it out.
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn FileTimeToSystemTime(stamp: *const FileTime, written: *mut SystemTime) -> i32;
        fn SystemTimeToTzSpecificLocalTime(zone: *const std::ffi::c_void, universal: *const SystemTime, local: *mut SystemTime) -> i32;
    }
    let ticks = seconds.checked_add(11_644_473_600)?.checked_mul(10_000_000)?;
    let stamp = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut universal = SystemTime::default();
    let mut local = SystemTime::default();
    // Safe to call: each function reads the one structure and writes the other, both are
    // ours and have the shape Windows gives them, and no zone (a null pointer) means the
    // one this computer is set to.
    let done = unsafe { FileTimeToSystemTime(&stamp, &mut universal) != 0 && SystemTimeToTzSpecificLocalTime(std::ptr::null(), &universal, &mut local) != 0 };
    (done && (1..=12).contains(&local.month)).then(|| (i64::from(local.year), u32::from(local.month), u32::from(local.day)))
}

#[cfg(not(windows))]
fn local_day(_seconds: u64) -> Option<(i64, u32, u32)> {
    None
}

/// A number made of some words, the same for the same words: FNV-1a, begun from `seed`.
fn mix(seed: u64, words: &str) -> u64 {
    let mut value = seed;
    for byte in words.bytes() {
        value ^= u64::from(byte);
        value = value.wrapping_mul(0x0000_0100_0000_01B3);
    }
    value
}

impl Pass {
    pub fn new(who: &str, now: u64) -> Self {
        let mut pass = Self {
            who: who.to_owned(),
            since: now,
            checked: now,
            seal: String::new(),
            name: None,
            first: None,
        };
        pass.seal = pass.sealing();
        pass
    }

    /// The same, called what the list calls this member now. A list that no longer tells
    /// names takes the name away again.
    pub fn called(mut self, called: &Called) -> Self {
        self.name = called.name.clone();
        self.first = called.first.clone();
        self
    }

    /// Who it is, for a line that says who is signed in: the name, where the list gave
    /// one; otherwise what was typed, with most of it left out.
    pub fn shown(&self) -> String {
        self.name.clone().unwrap_or_else(|| self.hidden())
    }

    /// What to greet by: the given names, or the first word of the name.
    pub fn greeted(&self) -> Option<String> {
        self.first
            .clone()
            .or_else(|| self.name.as_ref().and_then(|name| name.split_whitespace().next().map(str::to_owned)))
    }

    fn sealing(&self) -> String {
        let words = format!("{}|{}|{}", self.who, self.since, self.checked);
        format!("{:016x}{:016x}", mix(0xCBF2_9CE4_8422_2325, &words), mix(0x6B69_736C_6170_2031, &words))
    }

    /// The list said yes again.
    pub fn renewed(&self, now: u64) -> Self {
        let mut pass = self.clone();
        pass.checked = now;
        pass.seal = pass.sealing();
        pass
    }

    /// Whether it is as Kislap wrote it.
    pub fn sealed(&self) -> bool {
        self.seal == self.sealing()
    }

    /// Whether it opens what is the club's just now: it is as Kislap wrote it, and the list
    /// was asked not too long ago.
    pub fn holds(&self, now: u64) -> bool {
        self.sealed() && now.saturating_sub(self.checked) <= HOLDS
    }

    /// Whether it is time to ask the list again.
    pub fn stale(&self, now: u64) -> bool {
        now.saturating_sub(self.checked) > LOOK_AGAIN
    }

    /// Who it is, with most of it left out: for a screen that others may see.
    pub fn hidden(&self) -> String {
        hide(&self.who)
    }
}

/// An address or a number with most of it left out: `ja•••@gmail.com`, `21•••45`.
pub fn hide(who: &str) -> String {
    let letters: Vec<char> = who.chars().collect();
    match who.find('@') {
        Some(at) => {
            let name: Vec<char> = who[..at].chars().collect();
            let shown: String = name.iter().take(2).collect();
            format!("{shown}•••{}", &who[at..])
        }
        None if letters.len() > 4 => {
            let first: String = letters[..2].iter().collect();
            let last: String = letters[letters.len() - 2..].iter().collect();
            format!("{first}•••{last}")
        }
        None => "•••".to_owned(),
    }
}

/// What the list answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It is on the list, and this is what the list calls it.
    Member(Called),
    /// It is not.
    Stranger,
    /// The club has not said where its list is yet.
    Closed,
    /// Nobody answered, or not in a way that was understood: why.
    Silent(String),
}

/// What somebody typed, made ready to be asked for: without spaces around it and in small
/// letters. Only what can be on the list is asked for: an e-mail address, or a number of at
/// least five figures (with letters, dashes or spaces in it, as ID numbers have).
pub fn tidy(typed: &str) -> Result<String, &'static str> {
    let who = typed.trim().to_lowercase();
    if who.is_empty() {
        return Err("Type the e-mail address or the ID number you registered with.");
    }
    if who.chars().count() > 120 || who.chars().any(char::is_control) {
        return Err("That is not an e-mail address or an ID number.");
    }
    if let Some((name, place)) = who.split_once('@') {
        let fine = !name.is_empty() && place.contains('.') && !place.starts_with('.') && !place.ends_with('.') && !who.contains(' ') && !place.contains('@');
        return if fine { Ok(who) } else { Err("That e-mail address is not complete.") };
    }
    let figures = who.chars().filter(char::is_ascii_digit).count();
    let plain = who.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ' ' | '/' | '.'));
    if figures >= 5 && plain {
        Ok(who)
    } else {
        Err("Type an e-mail address, or an ID number with at least five figures.")
    }
}

/// Words made safe to stand in an address after `?id=`.
fn in_address(words: &str) -> String {
    let mut out = String::new();
    for byte in words.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Reads what is at an address of the web, with the encryption of the computer itself.
fn read(address: &str) -> Result<String, String> {
    // A run that keeps to itself asks nobody but the computer it is on.
    if !address.starts_with("http://127.0.0.1") && !crate::outside::may_reach() {
        return Err("this run keeps to itself".to_owned());
    }
    let connector = native_tls::TlsConnector::new().map_err(|error| error.to_string())?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(connector))
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .redirects(8)
        .user_agent(concat!("Kislap/", env!("CARGO_PKG_VERSION")))
        .build();
    // Why it failed is said in a few plain words: what the network itself says of it is
    // long, and of no use to whoever reads the page.
    match agent.get(address).call() {
        Ok(answer) => answer.into_string().map_err(|_| "its answer broke off".to_owned()),
        Err(ureq::Error::Status(code, _)) => Err(format!("it answered with the error {code}")),
        Err(ureq::Error::Transport(_)) => Err("it could not be reached".to_owned()),
    }
}

/// Where the club keeps its list and where one joins, as `club.json` says it:
/// `{"list": "https://...", "join": "https://..."}`. What is missing is empty.
pub fn places(text: &str) -> (String, String) {
    let value: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    let word = |key: &str| value.get(key).and_then(serde_json::Value::as_str).unwrap_or("").trim().to_owned();
    (word("list"), word("join"))
}

/// What the script of the list answered, as it says it: `{"kislap": 1, "member": true}`.
pub fn answer_of(text: &str) -> Answer {
    let value: serde_json::Value = match serde_json::from_str(text.trim()) {
        Ok(value) => value,
        Err(_) => return Answer::Silent("The list answered in a way Kislap does not understand.".to_owned()),
    };
    match (value.get("kislap").is_some(), value.get("member").and_then(serde_json::Value::as_bool)) {
        (true, Some(true)) => Answer::Member(Called {
            name: name_from(value.get("name")),
            first: name_from(value.get("first")),
        }),
        (true, Some(false)) => Answer::Stranger,
        _ => Answer::Silent("The list answered in a way Kislap does not understand.".to_owned()),
    }
}

/// A name as the list gave it, made fit to be shown: on one line, with nothing in it
/// that is not written, and no longer than a name is. Nothing, where no letter is left.
fn name_from(value: Option<&serde_json::Value>) -> Option<String> {
    let given = value?.as_str()?;
    let one_line = given.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = one_line.chars().filter(|letter| !letter.is_control()).take(NAME_LONGEST).collect();
    let name = name.trim().to_owned();
    name.chars().any(char::is_alphabetic).then_some(name)
}

/// Asks the list at `list` whether `who` is on it.
pub fn ask_at(list: &str, who: &str) -> Answer {
    let mark = if list.contains('?') { '&' } else { '?' };
    match read(&format!("{list}{mark}id={}", in_address(who))) {
        Ok(text) => answer_of(&text),
        Err(why) => Answer::Silent(format!("The club's list did not answer ({why}). Is this computer on the internet?")),
    }
}

/// Asks the club's list whether `who` is on it: first where the list is, then the list.
/// Returns the answer, and the page where one joins when the club has given it. It takes
/// as long as the network takes: call it from a thread of its own.
pub fn ask(who: &str) -> (Answer, String) {
    // The tests have a list of their own, on the computer they run on.
    #[cfg(feature = "club-test")]
    if let Ok(list) = std::env::var("KISLAP_CLUB_LIST") {
        return (ask_at(&list, who), String::new());
    }
    let (list, join) = match read(WHERE) {
        Ok(text) => places(&text),
        Err(_) if !LIST.is_empty() => (LIST.to_owned(), JOIN.to_owned()),
        Err(why) => return (Answer::Silent(format!("Kislap could not find out where the club keeps its list ({why}). Is this computer on the internet?")), JOIN.to_owned()),
    };
    let list = if list.is_empty() { LIST.to_owned() } else { list };
    let join = if join.is_empty() { JOIN.to_owned() } else { join };
    if list.is_empty() {
        return (Answer::Closed, join);
    }
    (ask_at(&list, who), join)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn a_pass_holds_for_a_season_and_not_when_it_was_written_by_hand() {
        let day = 86_400;
        let pass = Pass::new("someone@example.com", 1_000_000);
        assert!(pass.holds(1_000_000) && pass.holds(1_000_000 + 89 * day) && !pass.holds(1_000_000 + 91 * day));
        assert!(!pass.stale(1_000_000 + 29 * day) && pass.stale(1_000_000 + 31 * day));
        // Asked again and still on the list: it holds from then.
        let renewed = pass.renewed(1_000_000 + 60 * day);
        assert!(renewed.holds(1_000_000 + 140 * day) && renewed.since == pass.since);
        // Another name, or a later day, written into the settings by hand: the seal no
        // longer fits.
        let mut forged = pass.clone();
        forged.who = "another@example.com".to_owned();
        assert!(!forged.holds(1_000_000));
        let mut forged = pass.clone();
        forged.checked += 400 * day;
        assert!(!forged.holds(1_000_000 + 400 * day));
        // It survives being written to the settings and read again.
        let text = serde_json::to_string(&pass).unwrap();
        assert_eq!(serde_json::from_str::<Pass>(&text).unwrap(), pass);
    }

    #[test]
    fn only_what_can_be_on_the_list_is_asked_for() {
        assert_eq!(tidy("  Someone@Example.COM "), Ok("someone@example.com".to_owned()));
        assert_eq!(tidy("21-00123"), Ok("21-00123".to_owned()));
        assert_eq!(tidy("2021 00123"), Ok("2021 00123".to_owned()));
        for wrong in ["", "   ", "someone@", "@example.com", "someone@example", "a b@example.com", "Juan", "1234", "x@y@z.com", "drop table; 12345"] {
            assert!(tidy(wrong).is_err(), "{wrong:?} was taken");
        }
        assert_eq!(universal_day(0), (1970, 1, 1));
        assert_eq!(universal_day(1_796_601_600 + 86_399), (2026, 12, 7));
        assert_eq!(universal_day(1_709_164_800), (2024, 2, 29));
        assert_eq!(universal_day(951_868_800), (2000, 3, 1));
        assert_eq!(universal_day(946_598_400), (1999, 12, 31));
        // Wherever this is run, noon of universal time on the 7th is the 7th there, or
        // already the 8th far to the east: the day is written by the clock on the wall.
        let noon = 1_796_601_600 + 43_200;
        let written = day_of(noon);
        assert!(written == "7 December 2026" || written == "8 December 2026", "{written}");
        // One second before the day ends in Manila (15:59:59 universal time) and one
        // second after: where the clock is Manila's, those are two days.
        if std::env::var("TZ").is_err() && local_day(noon + 4 * 3_600 - 1) == Some((2026, 12, 7)) && local_day(noon + 4 * 3_600) == Some((2026, 12, 8)) {
            assert_eq!(day_of(noon + 4 * 3_600), "8 December 2026");
        }
        assert_eq!(hide("someone@example.com"), "so•••@example.com");
        assert_eq!(hide("21-00123"), "21•••23");
        assert_eq!(in_address("a b+c@d.e"), "a%20b%2Bc%40d.e");
    }

    #[test]
    fn what_the_club_says_is_read_as_it_is_written() {
        assert_eq!(places(r#"{"list": " https://script.google.com/macros/s/abc/exec ", "join": "https://example.org/join"}"#), ("https://script.google.com/macros/s/abc/exec".to_owned(), "https://example.org/join".to_owned()));
        assert_eq!(places(r#"{"list": ""}"#), (String::new(), String::new()));
        assert_eq!(places("not a file of the club"), (String::new(), String::new()));
        assert_eq!(answer_of(r#"{"kislap":1,"member":true}"#), Answer::Member(Called::default()));
        assert_eq!(answer_of(" {\"kislap\":1,\"member\":false}\n"), Answer::Stranger);
        // The name a member is called by, where the list tells it: on one line, and no
        // longer than a name is. What is not a name is not taken for one.
        let named = |name: &str, first: Option<&str>| {
            Answer::Member(Called {
                name: Some(name.to_owned()),
                first: first.map(str::to_owned),
            })
        };
        assert_eq!(answer_of(r#"{"kislap":1,"member":true,"name":"Juan dela Cruz"}"#), named("Juan dela Cruz", None));
        assert_eq!(answer_of(r#"{"kislap":1,"member":true,"name":"  Juan  Miguel\n Dela Cruz ","first":"Juan Miguel"}"#), named("Juan Miguel Dela Cruz", Some("Juan Miguel")));
        for no_name in [r#"{"kislap":1,"member":true,"name":""}"#, r#"{"kislap":1,"member":true,"name":"   "}"#, r#"{"kislap":1,"member":true,"name":12345}"#, r#"{"kislap":1,"member":true,"name":"---"}"#] {
            assert_eq!(answer_of(no_name), Answer::Member(Called::default()), "{no_name}");
        }
        let long = format!(r#"{{"kislap":1,"member":true,"name":"{}"}}"#, "Maria ".repeat(40));
        let Answer::Member(called) = answer_of(&long) else {
            panic!("a member with a long name is a member");
        };
        assert!(called.name.is_some_and(|name| name.chars().count() <= NAME_LONGEST && !name.ends_with(' ')));
        // A stranger is told no name, whatever the answer holds.
        assert_eq!(answer_of(r#"{"kislap":1,"member":false,"name":"Juan"}"#), Answer::Stranger);
        // The pass keeps the name, shows it, and greets by the given names.
        let pass = Pass::new("ju@example.com", 1_000_000);
        assert_eq!((pass.shown(), pass.greeted()), ("ju\u{2022}\u{2022}\u{2022}@example.com".to_owned(), None));
        let Answer::Member(called) = named("Juan Miguel Dela Cruz", Some("Juan Miguel")) else {
            unreachable!()
        };
        let known = pass.clone().called(&called);
        assert!(known.sealed() && known.holds(1_000_000));
        assert_eq!((known.shown(), known.greeted()), ("Juan Miguel Dela Cruz".to_owned(), Some("Juan Miguel".to_owned())));
        let Answer::Member(only) = named("Maria Clara", None) else {
            unreachable!()
        };
        assert_eq!(pass.clone().called(&only).greeted(), Some("Maria".to_owned()));
        // A list that stops telling names takes the name away.
        assert_eq!(known.called(&Called::default()).shown(), "ju\u{2022}\u{2022}\u{2022}@example.com");
        // A page that is not the script (a sign-in page of Google, an error) is no answer.
        for other in ["<html>Sign in</html>", r#"{"member":true}"#, r#"{"kislap":1}"#, ""] {
            assert!(matches!(answer_of(other), Answer::Silent(_)), "{other:?}");
        }
    }

    /// A list for one test: a server on this computer that answers as the script of the
    /// club does. Returns its address and what it was asked.
    fn stand_in(members: &'static [&'static str], asks: usize) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a port of this computer");
        let address = format!("http://{}/exec", listener.local_addr().unwrap());
        let serving = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for _ in 0..asks {
                let (mut stream, _) = listener.accept().expect("somebody asks");
                let mut bytes = [0u8; 2048];
                let count = stream.read(&mut bytes).unwrap_or(0);
                let request = String::from_utf8_lossy(&bytes[..count]).into_owned();
                let line = request.lines().next().unwrap_or("").to_owned();
                let id = line.split("id=").nth(1).and_then(|rest| rest.split(' ').next()).unwrap_or("").replace("%40", "@");
                // An entry may carry the name the list has for it: `21-00123=Maria Clara`.
                let entry = members.iter().find(|entry| entry.split('=').next() == Some(id.as_str()));
                let body = match entry.map(|entry| entry.split_once('=').map(|(_, name)| name)) {
                    Some(Some(name)) => format!("{{\"kislap\":1,\"member\":true,\"name\":\"{name}\"}}"),
                    Some(None) => "{\"kislap\":1,\"member\":true}".to_owned(),
                    None => "{\"kislap\":1,\"member\":false}".to_owned(),
                };
                let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
                asked.push(line);
            }
            asked
        });
        (address, serving)
    }

    #[test]
    fn the_list_is_asked_one_question_and_answers_yes_or_no() {
        let (list, serving) = stand_in(&["member@example.com", "21-00123=Maria Clara"], 3);
        assert_eq!(ask_at(&list, "member@example.com"), Answer::Member(Called::default()));
        assert_eq!(
            ask_at(&list, "21-00123"),
            Answer::Member(Called {
                name: Some("Maria Clara".to_owned()),
                first: None,
            })
        );
        assert_eq!(ask_at(&list, "stranger@example.com"), Answer::Stranger);
        let asked = serving.join().unwrap();
        // What is sent is what was typed, and nothing else.
        assert_eq!(asked[0], "GET /exec?id=member%40example.com HTTP/1.1");
        assert_eq!(asked[2], "GET /exec?id=stranger%40example.com HTTP/1.1");
        // A list that is not there says so, and nobody is let in.
        let gone = ask_at("http://127.0.0.1:9/exec", "member@example.com");
        assert_eq!(gone, Answer::Silent("The club's list did not answer (it could not be reached). Is this computer on the internet?".to_owned()));
    }
}
