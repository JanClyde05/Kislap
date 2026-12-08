//! What reaches outside the application: the windows of Windows in which a file is chosen,
//! the compilers of other people, the network.
//!
//! Each of them goes through here, and for one reason. A test presses everything there is
//! to press (`looks.rs`), with nobody at the screen. A window of Windows that asks where to
//! save would stand there for ever, since nobody answers it; a compiler would be started a
//! hundred times; the list of the Arcade Club would be asked about nobody. So a test is
//! never given a window of Windows, and a run that says it keeps its hands to itself is
//! given neither a compiler nor the network, and counts how often it was asked.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static HANDS_OFF: AtomicBool = AtomicBool::new(false);
static REFUSED: AtomicUsize = AtomicUsize::new(0);

/// From here on, this run starts no other program and does not go on the network. It is
/// said once, by a test that has the whole run to itself, and is not taken back.
#[cfg(test)]
pub(crate) fn keep_hands_off() {
    HANDS_OFF.store(true, Ordering::SeqCst);
}

/// How often something outside was asked for and refused.
#[cfg(test)]
pub(crate) fn refused() -> usize {
    REFUSED.load(Ordering::SeqCst)
}

/// Whether the person at the screen may be asked something in a window of Windows. A
/// test has nobody at the screen.
fn may_ask() -> bool {
    if cfg!(test) || HANDS_OFF.load(Ordering::SeqCst) {
        REFUSED.fetch_add(1, Ordering::SeqCst);
        return false;
    }
    true
}

/// Whether another program may be started, or the network gone on.
pub(crate) fn may_reach() -> bool {
    if HANDS_OFF.load(Ordering::SeqCst) {
        REFUSED.fetch_add(1, Ordering::SeqCst);
        return false;
    }
    true
}

/// What is said in place of what a compiler or the network would have answered.
pub(crate) const KEPT_IN: &str = "This run keeps to itself: nothing outside Kislap is started or asked.";

/// The file the person chooses to open, in the window of Windows that `dialog` describes.
pub(crate) fn pick_file(dialog: rfd::FileDialog) -> Option<PathBuf> {
    if !may_ask() {
        return None;
    }
    dialog.pick_file()
}

/// The file the person chooses to save to.
pub(crate) fn save_file(dialog: rfd::FileDialog) -> Option<PathBuf> {
    if !may_ask() {
        return None;
    }
    dialog.save_file()
}

/// The folder the person chooses.
pub(crate) fn pick_folder(dialog: rfd::FileDialog) -> Option<PathBuf> {
    if !may_ask() {
        return None;
    }
    dialog.pick_folder()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing goes round this door. A window of Windows is asked for here and nowhere
    /// else; another program is started only where a compiler is run or a film is made,
    /// and the first of those asks here; the network is gone on only where the list of the
    /// club is asked, which asks here too.
    #[test]
    fn nothing_reaches_outside_by_another_way() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        let mut folders = vec![folder.clone()];
        while let Some(next) = folders.pop() {
            for entry in std::fs::read_dir(&next).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    files.push(path);
                }
            }
        }
        assert!(files.len() > 50, "only {} files were read", files.len());
        // What is looked for, and the files it may be written in.
        let doors: [(&[&str], &[&str]); 3] = [
            (&[".pick_file()", ".save_file()", ".pick_folder()", ".pick_files()"], &["outside.rs"]),
            (&["Command::new("], &["firmware.rs", "film.rs", "outside.rs"]),
            (&["ureq::", "TcpStream::connect("], &["club.rs", "esplive.rs", "outside.rs"]),
        ];
        let mut round = Vec::new();
        for path in &files {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(path).unwrap();
            for (words, allowed) in doors {
                for word in words {
                    if text.contains(word) && !allowed.contains(&name.as_str()) {
                        round.push(format!("{name} has `{word}`"));
                    }
                }
            }
        }
        assert!(round.is_empty(), "these reach outside the application without asking `outside.rs`:\n{}", round.join("\n"));
        // And those that may, ask.
        for (name, word) in [("firmware.rs", "outside::may_reach()"), ("club.rs", "outside::may_reach()")] {
            let text = std::fs::read_to_string(folder.join(name)).unwrap();
            assert!(text.contains(word), "{name} no longer asks whether it may");
        }
    }

    /// No test is ever given a window of Windows: it would wait for an answer for ever.
    #[test]
    fn a_test_is_never_asked_where_to_save() {
        let before = refused();
        assert_eq!(pick_file(rfd::FileDialog::new()), None);
        assert_eq!(save_file(rfd::FileDialog::new()), None);
        assert_eq!(pick_folder(rfd::FileDialog::new()), None);
        assert!(refused() >= before + 3);
    }
}
