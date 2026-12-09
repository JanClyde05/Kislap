//! When Kislap itself goes wrong. A fault in the program ends the thread it happens on. On
//! the thread that draws, that is the end of the application, and there is no console
//! behind its window for the fault to be said on: without this it would simply be gone.
//! So a note of it is kept beside the settings, and whoever sits there is told in a
//! window of the system. On the thread that runs the circuit the application goes on, and
//! starts another (`App::mend_sim`).
//!
//! The note stays on this computer and is sent nowhere: `docs/PRIVACY.md` lists it.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The file the note is written to, beside the settings.
pub const NOTE: &str = "last-fault.txt";

/// The graphics in use, once they are known: a fault is often theirs.
static GRAPHICS: OnceLock<String> = OnceLock::new();

/// The graphics card and the interface to it, for the note of a fault to name them.
pub fn graphics_are(graphics: &str) {
    let _ = GRAPHICS.set(graphics.to_owned());
}

/// What a fault said of itself.
fn words_of(payload: &(dyn std::any::Any + Send)) -> &str {
    if let Some(words) = payload.downcast_ref::<&str>() {
        words
    } else if let Some(words) = payload.downcast_ref::<String>() {
        words
    } else {
        "it said nothing"
    }
}

/// What there is to keep of a fault: the version, the thread, the line and the words. No
/// circuit is in it, and nothing of whoever uses the computer.
fn describe(thread: &str, place: &str, words: &str) -> String {
    format!(
        "Kislap {}\nthread: {thread}\nat: {place}\nwhat: {words}\ngraphics: {}\n",
        crate::edition::version(),
        GRAPHICS.get().map_or("not started yet", String::as_str),
    )
}

/// Writes the note into a folder, and says where it is if that could be done.
fn keep_in(folder: &Path, said: &str) -> Option<PathBuf> {
    std::fs::create_dir_all(folder).ok()?;
    let file = folder.join(NOTE);
    std::fs::write(&file, said).ok()?;
    Some(file)
}

/// What a person is told when Kislap has to close.
fn closing(note: Option<&Path>) -> String {
    let kept = match note {
        Some(file) => format!(
            "A note of it is kept on this computer, and sent nowhere:\n{}\n\nTo have it mended, put that note in an issue at github.com/JanClyde05/Kislap/issues.",
            file.display()
        ),
        None => "To have it mended, say what you were doing in an issue at github.com/JanClyde05/Kislap/issues.".to_owned(),
    };
    format!("Kislap has to close. Something went wrong inside it: a fault in Kislap, and nothing you did.\n\n{kept}")
}

/// What was tried before the window was given up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tried {
    /// The graphics card, and then the processor in its place.
    Both,
    /// The way to the graphics that was named from outside (`WGPU_BACKEND`), and no other.
    Named,
    /// The graphics card alone: Kislap could not start itself again to try without it.
    CardOnly,
}

/// What a person is told when the window could not be opened at all, with what the
/// graphics said of it.
pub fn no_window(error: &str, tried: Tried) -> String {
    let how = match tried {
        Tried::Both => "with the graphics card or without it",
        Tried::Named => "in the way that WGPU_BACKEND names, and no other was tried",
        Tried::CardOnly => "and Kislap could not start itself once more to try without the graphics card",
    };
    format!(
        "Kislap could not open its window: the graphics of this computer did not start, {how}.\n\n{error}\n\nA newer driver for the graphics card usually mends this."
    )
}

/// Says something in a window of the system, and waits until it is read.
pub fn tell(text: &str) {
    crate::outside::tell(text);
}

/// From here on a fault is kept, and told. `person` is whether somebody sits in front of
/// this run: one that a script works leaves no note and opens no window that waits for a
/// click. It says what it always said, on the error output, and ends. A fault on the
/// thread that draws closes Kislap, and that is told; one on another thread is only kept.
pub fn watch(person: bool) {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |fault| {
        usual(fault);
        if !person {
            return;
        }
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("without a name");
        let place = fault
            .location()
            .map_or_else(|| "a line that is not known".to_owned(), |at| format!("{}:{}", at.file(), at.line()));
        let said = describe(name, &place, words_of(fault.payload()));
        let beside = crate::settings::data_folder();
        let note = beside.as_deref().and_then(|folder| keep_in(folder, &said));
        if name == "main" {
            // A fault that is told is no start that died without a word: the graphics
            // card is not set aside for it (`kept.rs`).
            if let Some(folder) = &beside {
                crate::kept::start_is_over(folder, std::process::id());
            }
            tell(&closing(note.as_deref()));
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_of_a_fault_says_where_and_what_and_nothing_of_the_user() {
        let said = describe("kislap-sim", "crates/kislap-app/src/live.rs:12", "index out of bounds");
        assert!(said.starts_with(&format!("Kislap {}\n", crate::edition::version())), "{said}");
        for line in ["thread: kislap-sim", "at: crates/kislap-app/src/live.rs:12", "what: index out of bounds", "graphics: "] {
            assert!(said.lines().any(|found| found.starts_with(line)), "no line \"{line}\" in:\n{said}");
        }
        // Five lines, each of them one of the above: there is no room for anything else.
        assert_eq!(said.lines().count(), 5, "{said}");
    }

    #[test]
    fn a_fault_is_read_whether_it_was_said_in_words_or_made_up_as_it_went() {
        let plain: Box<dyn std::any::Any + Send> = Box::new("a slice was too short");
        let made: Box<dyn std::any::Any + Send> = Box::new(format!("part {} is not there", 7));
        let other: Box<dyn std::any::Any + Send> = Box::new(7_u32);
        assert_eq!(words_of(plain.as_ref()), "a slice was too short");
        assert_eq!(words_of(made.as_ref()), "part 7 is not there");
        assert_eq!(words_of(other.as_ref()), "it said nothing");
    }

    #[test]
    fn the_note_is_kept_in_the_folder_it_is_given_and_the_newest_replaces_the_one_before() {
        let folder = std::env::temp_dir().join(format!("kislap-fault-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let first = keep_in(&folder.join("not there yet"), "the first").expect("the folder is made");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "the first");
        let second = keep_in(&folder.join("not there yet"), "the second").expect("it is written again");
        assert_eq!(first, second);
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "the second");
        assert!(first.ends_with(NOTE));
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn whoever_is_told_of_a_fault_is_told_where_the_note_is_and_that_it_goes_nowhere() {
        let with = closing(Some(Path::new("C:/somewhere/last-fault.txt")));
        assert!(with.contains("C:/somewhere/last-fault.txt") && with.contains("sent nowhere"), "{with}");
        let without = closing(None);
        assert!(!without.contains("note"), "{without}");
        let (both, named, card) = (no_window("no adapter", Tried::Both), no_window("no adapter", Tried::Named), no_window("no adapter", Tried::CardOnly));
        assert!(both.contains("or without it") && named.contains("WGPU_BACKEND") && card.contains("could not start itself once more"));
        for text in [with, without, both, named, card] {
            assert!(text.starts_with("Kislap "), "{text}");
            assert!(!text.contains('\u{2014}'), "{text}");
        }
    }
}
