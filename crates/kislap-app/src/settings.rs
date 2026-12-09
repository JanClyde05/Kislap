//! What the application remembers from one run to the next: where the user keeps circuits,
//! the files opened last, and a few choices. It is one small file in the user's own
//! application-data folder; nothing is written anywhere else until the user saves a circuit,
//! but for the note of a fault that closed Kislap, which goes beside it (`mishap.rs`).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// How many files the "recent" list holds.
const RECENT: usize = 8;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The folder the user keeps circuits in. Until one is chosen it is `Kislap` in Documents.
    pub folder: Option<PathBuf>,
    /// The files opened or saved last, the newest first.
    pub recent: Vec<PathBuf>,
    /// Sound effects.
    pub sound: bool,
    /// The opening, played when the application starts.
    pub opening: bool,
    /// Start filling the whole screen.
    pub full_screen: bool,
    /// The practice problems that have been solved, by their names.
    pub solved: Vec<String>,
    /// The radio bench as it was left.
    pub radio: Option<crate::radio::Setup>,
    /// The lessons that have been watched to the end, by their names.
    pub watched: Vec<String>,
    /// A lesson stops after every step until it is told to go on.
    pub wait_for_me: bool,
    /// Kisla's room, at the foot of the panel on the right, is folded away.
    pub lab_folded: bool,
    /// The stages of the applications that have been ticked as done: the name of the
    /// application, a colon, and the number of the stage counted from 0.
    pub applied: Vec<String>,
    /// The sketches of ESP32 boards may reach servers on the internet. Off until the user
    /// says so: a circuit from somebody else carries a program too.
    pub esp_internet: bool,
    /// And they may reach this computer and the network it is on.
    pub esp_own_network: bool,
    /// The pass of a member of the Arcade Club who signed in here. See `club.rs`.
    pub club: Option<crate::club::Pass>,
    /// Where this is kept. `None` in a run that must leave no trace, such as a test.
    #[serde(skip)]
    file: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            folder: None,
            recent: Vec::new(),
            sound: true,
            opening: true,
            full_screen: true,
            solved: Vec::new(),
            radio: None,
            watched: Vec::new(),
            wait_for_me: false,
            lab_folded: false,
            applied: Vec::new(),
            esp_internet: false,
            esp_own_network: false,
            club: None,
            file: None,
        }
    }
}

/// The user's own folder for the settings of applications.
pub(crate) fn data_folder() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(folder).join("Kislap"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config").join("kislap"))
}

impl Settings {
    /// The settings of this user, or the usual ones if there are none yet.
    pub fn load() -> Self {
        match data_folder() {
            Some(folder) => Self::load_from(folder.join("settings.json")),
            None => Self::default(),
        }
    }

    pub fn load_from(file: PathBuf) -> Self {
        let mut settings: Settings = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        settings.file = Some(file);
        settings
    }

    /// Settings that are neither read from a file nor written to one.
    pub fn in_memory() -> Self {
        Self::default()
    }

    pub fn save(&self) {
        let Some(file) = &self.file else {
            return;
        };
        if let Some(folder) = file.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(file, text);
        }
    }

    /// Where circuits are kept: the folder the user chose, or `Kislap` in Documents.
    pub fn folder(&self) -> PathBuf {
        if let Some(folder) = &self.folder {
            return folder.clone();
        }
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        home.join("Documents").join("Kislap")
    }

    /// Puts a file at the top of the recent list.
    pub fn remember(&mut self, path: &Path) {
        self.recent.retain(|other| other != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(RECENT);
        self.save();
    }

    /// Takes a file off the recent list: it could not be opened.
    pub fn forget(&mut self, path: &Path) {
        self.recent.retain(|other| other != path);
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_kept_and_the_recent_list_stays_short() {
        let folder = std::env::temp_dir().join(format!("kislap-settings-{}", std::process::id()));
        let file = folder.join("settings.json");
        let _ = std::fs::remove_dir_all(&folder);

        // Nothing there yet: the usual settings.
        let mut settings = Settings::load_from(file.clone());
        assert!(settings.sound && settings.opening && settings.full_screen);
        assert!(settings.folder().ends_with("Kislap"));

        settings.folder = Some(PathBuf::from("D:/circuits"));
        settings.sound = false;
        settings.club = Some(crate::club::Pass::new("someone@example.com", 1_800_000_000));
        for number in 0..12 {
            settings.remember(Path::new(&format!("circuit {number}.kislap")));
        }
        // The same file again goes to the top and is not listed twice.
        settings.remember(Path::new("circuit 5.kislap"));
        assert_eq!(settings.recent.len(), RECENT);
        assert_eq!(settings.recent[0], PathBuf::from("circuit 5.kislap"));
        assert_eq!(settings.recent.iter().filter(|path| path.ends_with("circuit 5.kislap")).count(), 1);

        let again = Settings::load_from(file);
        assert_eq!(again.folder(), PathBuf::from("D:/circuits"));
        assert!(!again.sound);
        assert_eq!(again.recent, settings.recent);
        // The pass of a member of the Arcade Club is kept as it was written.
        assert!(again.club.as_ref().is_some_and(|pass| pass.who == "someone@example.com" && pass.holds(1_800_000_000)));
        let _ = std::fs::remove_dir_all(&folder);

        // Settings in memory are never written.
        let mut quiet = Settings::in_memory();
        quiet.remember(Path::new("x.kislap"));
        assert_eq!(quiet.recent.len(), 1);
    }
}
