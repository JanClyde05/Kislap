//! Checking every lesson by playing it.
//!
//! ```text
//! kislap --windowed --audit FOLDER [--tour LESSON]
//! ```
//!
//! plays the lessons one after another, in a hurry and without a voice, and at the end of
//! every step keeps a picture of the window and a line about it: what the step meant to
//! light, what its light was on, and whether anything it had to press could not be found.
//! `FOLDER/audit.json` holds the lines; the pictures are `LESSON-STEP.png`. With `--tour` it
//! is that one lesson only. This is how "every lesson shows what it speaks of" is checked
//! for all of them, and not for the few that happen to be watched.

use crate::app::App;
use crate::tour::TOURS;
use std::path::PathBuf;

pub struct Audit {
    folder: PathBuf,
    /// The lessons still to be played, the next one last.
    left: Vec<usize>,
    lines: Vec<serde_json::Value>,
    /// The step being looked at, when the look began, and whether its picture was asked for.
    held: Option<(usize, usize, f64, bool)>,
}

impl Audit {
    pub fn new(folder: PathBuf, only: Option<&str>) -> Self {
        let mut left: Vec<usize> = (0..TOURS.len())
            .filter(|index| only.is_none_or(|id| TOURS[*index].id == id))
            .collect();
        left.reverse();
        let _ = std::fs::create_dir_all(&folder);
        Self {
            folder,
            left,
            lines: Vec::new(),
            held: None,
        }
    }
}

impl App {
    /// Once a frame while lessons are being checked: starts the next lesson when one is
    /// over, and at the end of every step keeps its picture before the lesson goes on.
    pub(crate) fn audit_tick(&mut self, ctx: &egui::Context) {
        if self.audit.is_none() || self.intro.showing() {
            return;
        }
        ctx.request_repaint();
        // Between lessons: the next one, or the end.
        if self.tour.is_none() && self.tour_wanted.is_none() {
            let next = self.audit.as_mut().and_then(|audit| {
                audit.held = None;
                audit.left.pop()
            });
            match next {
                Some(index) => {
                    // Each begins as the first does: nothing left open from the one before.
                    self.watch_open = false;
                    self.apply_open = false;
                    self.antenna = None;
                    self.leave_radio();
                    self.start_tour(index);
                }
                None => {
                    if let Some(audit) = self.audit.take() {
                        let text = serde_json::to_string_pretty(&audit.lines).unwrap_or_default();
                        if let Err(error) = std::fs::write(audit.folder.join("audit.json"), text) {
                            eprintln!("audit: could not write the report: {error}");
                        }
                    }
                    self.quit_requested = true;
                }
            }
            return;
        }
        let clock = self.clock;
        let Some((tour, step, waiting, facts)) = self.tour_waits_for_picture() else {
            return;
        };
        let Some(audit) = self.audit.as_mut() else {
            return;
        };
        if !waiting {
            return;
        }
        match audit.held {
            Some((held_tour, held_step, since, asked)) if (held_tour, held_step) == (tour, step) => {
                if !asked && clock - since > 0.5 {
                    // The light has arrived and the panel has scrolled: the picture.
                    let id = TOURS[tour].id;
                    let path = audit.folder.join(format!("{id}-{:02}.png", step + 1));
                    let mut line = facts;
                    line["picture"] = serde_json::json!(path.file_name().map(|name| name.to_string_lossy().into_owned()));
                    audit.lines.push(line);
                    audit.held = Some((tour, step, clock, true));
                    self.script.shots.push_back(path);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
                } else if asked && self.script.shots.is_empty() && clock - since > 0.12 {
                    audit.held = None;
                    self.tour_pictured();
                }
            }
            _ => audit.held = Some((tour, step, clock, false)),
        }
    }
}
