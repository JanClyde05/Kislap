//! What Kislap leaves beside its settings while it runs, so that the next start knows how
//! this one ended: a mark while it starts, and a copy of a circuit that is not saved.
//!
//! A fault that Kislap can tell of is told (`mishap.rs`). One it cannot tell of, because
//! the whole program is gone at once (a graphics driver that breaks, the power, a hand in
//! the task manager), leaves these behind:
//!
//! - `starting-NUMBER.txt` is written before the window is asked for, and taken away
//!   when the first frames have been shown. One that is still there at the next start,
//!   of a Kislap that no longer runs, is a start that never got as far as its window.
//!   From then on Kislap draws without the graphics card (`no-card.txt` says so), until
//!   it is told to try the card again: a start that dies is worse than one that is slow.
//! - `kept-NUMBER.kislap` is the circuit that is open, written a few times a minute
//!   while it has changes that are not saved, and taken away when it is saved, when
//!   another is opened in its place and when Kislap is left. One that is still there at
//!   the next start, of a Kislap that no longer runs, is opened again.
//!
//! NUMBER is the number Windows gives the running program, so that two Kislaps side by
//! side do not take each other's. Everything stays on this computer, and
//! `docs/PRIVACY.md` lists it.

use std::path::{Path, PathBuf};

/// The file that says the graphics card is set aside.
pub const NO_CARD: &str = "no-card.txt";

/// For how long a start may go on before its mark is taken for one that died, in
/// seconds: a start takes a second, and the number of a program that is gone is given
/// to another before long.
const A_START_LASTS: u64 = 120;

/// The seconds since 1970, as the computer has them.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |passed| passed.as_secs())
}

/// Whether a Kislap with this number runs now. A number that is given to another program
/// by now is not one.
#[cfg(windows)]
pub fn runs(number: u32) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, number: u32) -> *mut c_void;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn QueryFullProcessImageNameW(process: *mut c_void, flags: u32, name: *mut u16, length: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    /// The right to ask a program what it is, and nothing more.
    const ASK: u32 = 0x1000;
    const STILL_RUNNING: u32 = 259;
    // Safe to call: the handle is asked for, used for two questions whose answers are
    // written into places of this function's own, of the sizes that are said, and closed.
    unsafe {
        let process = OpenProcess(ASK, 0, number);
        if process.is_null() {
            return false;
        }
        let mut code = 0_u32;
        let alive = GetExitCodeProcess(process, &mut code) != 0 && code == STILL_RUNNING;
        let mut name = [0_u16; 1024];
        let mut length = name.len() as u32;
        let named = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut length) != 0;
        CloseHandle(process);
        if !alive || !named {
            return false;
        }
        let path = String::from_utf16_lossy(&name[..length as usize]);
        let file = path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        file.starts_with("kislap")
    }
}

#[cfg(not(windows))]
pub fn runs(_number: u32) -> bool {
    false
}

/// The number in the name of a file that is called `before`NUMBER`after`.
fn number_in(file: &Path, before: &str, after: &str) -> Option<u32> {
    file.file_name()?.to_str()?.strip_prefix(before)?.strip_suffix(after)?.parse().ok()
}

/// The files of `folder` that are called `before`NUMBER`after`, each with its number.
fn numbered(folder: &Path, before: &str, after: &str) -> Vec<(PathBuf, u32)> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|file| number_in(&file, before, after).map(|number| (file, number)))
        .collect()
}

/// Marks this start, and says how many starts before it left their mark and are gone:
/// starts that never got as far as their window. Their marks are taken away. `runs` says
/// whether a Kislap with a number is running, and `own` is the number of this one.
pub fn mark_start(folder: &Path, at: u64, own: u32, runs: impl Fn(u32) -> bool) -> usize {
    let mut died = 0;
    for (file, number) in numbered(folder, "starting-", ".txt") {
        let began: u64 = std::fs::read_to_string(&file).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0);
        let still_starting = number != own && runs(number) && at.saturating_sub(began) < A_START_LASTS;
        if !still_starting {
            let _ = std::fs::remove_file(&file);
            if number != own {
                died += 1;
            }
        }
    }
    if std::fs::create_dir_all(folder).is_ok() {
        let _ = std::fs::write(folder.join(format!("starting-{own}.txt")), at.to_string());
    }
    died
}

/// The start is over: the window is there, or what went wrong has been told.
pub fn start_is_over(folder: &Path, own: u32) {
    let _ = std::fs::remove_file(folder.join(format!("starting-{own}.txt")));
}

/// Whether the graphics card is set aside: a start with it died.
pub fn card_is_aside(folder: &Path) -> bool {
    folder.join(NO_CARD).exists()
}

/// Sets the graphics card aside, and writes down when and why.
pub fn set_card_aside(folder: &Path, at: u64) {
    let said = format!(
        "A start of Kislap did not get as far as its window ({at} seconds after 1970).\nSince then Kislap draws without the graphics card, which is slower and always works.\nDelete this file, or choose \"Try the graphics card again\" in the File menu of Kislap, to have it try the card once more.\n"
    );
    if std::fs::create_dir_all(folder).is_ok() {
        let _ = std::fs::write(folder.join(NO_CARD), said);
    }
}

/// The graphics card is tried again at the next start.
pub fn try_card_again(folder: &Path) {
    let _ = std::fs::remove_file(folder.join(NO_CARD));
}

/// Keeps the circuit that is open, as the file it would be saved as. Whether it was
/// written. It is written beside its place first and moved there whole: a fault in the
/// middle of the writing leaves the copy before it, not half a file.
pub fn keep(folder: &Path, own: u32, circuit: &str) -> bool {
    if std::fs::create_dir_all(folder).is_err() {
        return false;
    }
    let file = folder.join(format!("kept-{own}.kislap"));
    let fresh = folder.join(format!("kept-{own}.writing"));
    std::fs::write(&fresh, circuit).is_ok() && std::fs::rename(&fresh, &file).is_ok()
}

/// Takes the copy of this Kislap away: its circuit is saved, or was let go on purpose.
pub fn forget(folder: &Path, own: u32) {
    let _ = std::fs::remove_file(folder.join(format!("kept-{own}.kislap")));
    let _ = std::fs::remove_file(folder.join(format!("kept-{own}.writing")));
}

/// The newest circuit that a Kislap kept which no longer runs: its file, and what is in
/// it. The file is left where it is: whoever opens the circuit takes it away.
pub fn left_behind(folder: &Path, own: u32, runs: impl Fn(u32) -> bool) -> Option<(PathBuf, String)> {
    numbered(folder, "kept-", ".kislap")
        .into_iter()
        .filter(|(_, number)| *number != own && !runs(*number))
        .filter_map(|(file, _)| {
            let written = std::fs::metadata(&file).and_then(|about| about.modified()).ok()?;
            Some((written, file))
        })
        .max_by_key(|(written, _)| *written)
        .and_then(|(_, file)| std::fs::read_to_string(&file).ok().map(|circuit| (file, circuit)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the test's own, empty.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kislap-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_start_that_left_its_mark_and_is_gone_is_counted_once_and_one_that_still_runs_is_not() {
        let folder = folder("marks");
        // Nothing there: nothing died, and this start is marked.
        assert_eq!(mark_start(&folder, 1000, 7, |_| false), 0);
        assert!(folder.join("starting-7.txt").exists());
        // Its own mark from a start before, under the same number, is no death.
        assert_eq!(mark_start(&folder, 1001, 7, |_| true), 0);
        // Another Kislap is starting beside it, a moment ago: it is left alone.
        std::fs::write(folder.join("starting-8.txt"), "1000").unwrap();
        assert_eq!(mark_start(&folder, 1002, 7, |number| number == 8), 0);
        assert!(folder.join("starting-8.txt").exists());
        // It is gone, and its mark is still there: it died. Counted once, and taken away.
        assert_eq!(mark_start(&folder, 1003, 7, |_| false), 1);
        assert!(!folder.join("starting-8.txt").exists());
        assert_eq!(mark_start(&folder, 1004, 7, |_| false), 0);
        // A mark as old as no start is, under a number that runs: the number has been
        // given to another program since, and the start it was is gone.
        std::fs::write(folder.join("starting-9.txt"), "1000").unwrap();
        assert_eq!(mark_start(&folder, 1000 + A_START_LASTS, 7, |number| number == 9), 1);
        // When the window is there the mark goes, and the next start finds nothing.
        start_is_over(&folder, 7);
        assert!(!folder.join("starting-7.txt").exists());
        assert_eq!(mark_start(&folder, 2000, 12, |_| false), 0);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_card_stays_aside_until_it_is_asked_for_again() {
        let folder = folder("card");
        assert!(!card_is_aside(&folder));
        set_card_aside(&folder, 1_800_000_000);
        assert!(card_is_aside(&folder));
        let said = std::fs::read_to_string(folder.join(NO_CARD)).unwrap();
        assert!(said.contains("Try the graphics card again") && !said.contains('\u{2014}'), "{said}");
        try_card_again(&folder);
        assert!(!card_is_aside(&folder));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_circuit_that_was_kept_is_found_again_when_its_kislap_is_gone_and_not_while_it_runs() {
        let folder = folder("copies");
        assert!(left_behind(&folder, 7, |_| false).is_none());
        assert!(keep(&folder, 7, "the first"));
        assert!(keep(&folder, 7, "the second"), "written again over the one before");
        assert_eq!(std::fs::read_to_string(folder.join("kept-7.kislap")).unwrap(), "the second");
        assert!(!folder.join("kept-7.writing").exists());
        // Its own copy is not something that was left behind, and neither is the copy
        // of a Kislap that runs beside it.
        assert!(left_behind(&folder, 7, |_| false).is_none());
        assert!(left_behind(&folder, 8, |number| number == 7).is_none());
        // The Kislap that kept it is gone: the next one finds it, and it stays until it
        // is taken.
        let (file, circuit) = left_behind(&folder, 8, |_| false).expect("the copy is found");
        assert_eq!((file.file_name().unwrap().to_str().unwrap(), circuit.as_str()), ("kept-7.kislap", "the second"));
        assert!(file.exists());
        // Saved, or let go on purpose: it is taken away.
        forget(&folder, 7);
        assert!(left_behind(&folder, 8, |_| false).is_none());
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn of_two_circuits_left_behind_the_newest_is_the_one_that_is_found() {
        let folder = folder("newest");
        assert!(keep(&folder, 21, "the older"));
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert!(keep(&folder, 22, "the newer"));
        let (_, circuit) = left_behind(&folder, 7, |_| false).expect("one is found");
        assert_eq!(circuit, "the newer");
        // Other files of the folder are nobody's copy.
        std::fs::write(folder.join("kept-me.kislap"), "no number").unwrap();
        std::fs::write(folder.join("settings.json"), "{}").unwrap();
        assert_eq!(numbered(&folder, "kept-", ".kislap").len(), 2);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn this_program_is_one_that_runs_and_a_number_nobody_has_is_not() {
        // The program of the tests is called kislap-NUMBERS.exe, and runs.
        if cfg!(windows) {
            assert!(runs(std::process::id()));
        }
        assert!(!runs(0xFFFF_FFF0));
        // The system's own first program runs, and is no Kislap.
        assert!(!runs(4));
    }
}
