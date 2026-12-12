//! Copying parts of a circuit and putting them down again.
//!
//! Ctrl+C takes the parts that are selected, with the wires that are selected and the wires
//! that run from one of those parts to another. Ctrl+X takes them away as well. Ctrl+V puts
//! them down a little to the right and below where they were, selected, so that one drag
//! takes them to where they belong. Ctrl+D does both at once: another of the same.
//!
//! What is copied is also put on the clipboard of the computer, as words. So it can be
//! pasted into another Kislap, kept in a note, or sent to somebody who pastes it into
//! theirs. Words on the clipboard that are not parts of Kislap are left alone.

use crate::app::{App, Tool};
use crate::doc::{Doc, Part, PartId, Wire, P};
use crate::sound::Sound;
use crate::theme;
use serde::{Deserialize, Serialize};

/// How far what is pasted is put from where it was copied, in steps of the grid, each way.
const ASIDE: i32 = 2;

/// Parts and wires that were copied.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// What tells these words from any others that may be on the clipboard.
    #[serde(rename = "kislap-clip")]
    pub mark: u32,
    pub parts: Vec<Part>,
    pub wires: Vec<Wire>,
}

impl Clip {
    /// The parts of a circuit with these numbers, the wires at these places in its list,
    /// and every other wire that runs from one of those parts to another.
    pub fn of(doc: &Doc, parts: &[PartId], wires: &[usize]) -> Self {
        let taken: Vec<Part> = doc.parts.iter().filter(|part| parts.contains(&part.id)).cloned().collect();
        let pins: Vec<P> = taken.iter().flat_map(Part::pin_positions).collect();
        let between = |wire: &Wire| pins.contains(&wire.a) && pins.contains(&wire.b);
        let wires = doc
            .wires
            .iter()
            .enumerate()
            .filter(|(index, wire)| wires.contains(index) || between(wire))
            .map(|(_, wire)| *wire)
            .collect();
        Self {
            mark: 1,
            parts: taken,
            wires,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty() && self.wires.is_empty()
    }

    /// As words, for the clipboard of the computer.
    pub fn written(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// From words, if they are a clip of Kislap with something in it.
    pub fn read(words: &str) -> Option<Self> {
        let words = words.trim();
        if !words.starts_with('{') || !words.contains("\"kislap-clip\"") {
            return None;
        }
        let clip: Self = serde_json::from_str(words).ok()?;
        (clip.mark >= 1 && !clip.is_empty()).then_some(clip)
    }
}

impl App {
    /// Copies what is selected. Says whether there was anything to copy.
    pub(crate) fn copy_selection(&mut self, ctx: &egui::Context) -> bool {
        let clip = Clip::of(&self.doc, &self.editor.sel_parts, &self.editor.sel_wires);
        if clip.is_empty() {
            return false;
        }
        ctx.copy_text(clip.written());
        self.clip = Some(clip);
        self.clip_pasted = 0;
        self.sound(Sound::Tick);
        true
    }

    /// Copies what is selected, and takes it away.
    pub(crate) fn cut_selection(&mut self, ctx: &egui::Context) {
        if self.copy_selection(ctx) {
            // It is put back where it was taken from, not beside it.
            self.clip_pasted = -1;
            self.delete_selection();
        }
    }

    /// Puts down another of what is selected, beside it, and selects that.
    pub(crate) fn duplicate_selection(&mut self) {
        let clip = Clip::of(&self.doc, &self.editor.sel_parts, &self.editor.sel_wires);
        if !clip.is_empty() {
            self.put_down(&clip, ASIDE);
        }
    }

    /// Puts down what was copied last, each time a little further aside.
    pub(crate) fn paste_clip(&mut self) {
        if let Some(clip) = self.clip.clone() {
            self.clip_pasted += 1;
            self.put_down(&clip, ASIDE * self.clip_pasted);
        }
    }

    /// Puts down what the clipboard of the computer holds, if it is parts of Kislap.
    pub(crate) fn paste_words(&mut self, words: &str) {
        match Clip::read(words) {
            Some(clip) => {
                // The same as was copied here goes on aside; anything else begins anew.
                if self.clip.as_ref() != Some(&clip) {
                    self.clip = Some(clip);
                    self.clip_pasted = 0;
                }
                self.paste_clip();
            }
            None => self.toast("What is on the clipboard is not parts of Kislap. Select parts and press Ctrl+C first.", theme::ORANGE),
        }
    }

    /// Adds the parts and wires of a clip to the circuit, so many steps of the grid to the
    /// right and below where they were copied, and selects them. A part of the Arcade
    /// Club is not put down for somebody who is not signed in.
    fn put_down(&mut self, clip: &Clip, aside: i32) {
        let by = |at: P| P::new(at.x + aside, at.y + aside);
        let (open, club): (Vec<&Part>, Vec<&Part>) = clip.parts.iter().partition(|part| crate::edition::has_part(&part.kind));
        if open.is_empty() && clip.wires.is_empty() {
            self.toast("These parts are for the members of the Arcade Club. Sign in to put them down.", theme::ORANGE);
            return;
        }
        self.checkpoint();
        let mut parts = Vec::new();
        for source in open {
            let id = self.doc.add_part(source.kind.clone(), by(source.pos), source.rot, source.flip);
            if let Some(part) = self.doc.part_mut(id) {
                part.chip = source.chip;
            }
            self.editor.fresh_parts.push((id, self.clock));
            parts.push(id);
        }
        let first = self.doc.wires.len();
        for wire in &clip.wires {
            self.doc.wires.push(Wire {
                a: by(wire.a),
                b: by(wire.b),
            });
        }
        self.editor.tool = Tool::Select;
        self.editor.wire_from = None;
        self.editor.sel_parts = parts;
        self.editor.sel_wires = (first..self.doc.wires.len()).collect();
        self.rebuild(true);
        self.sound(Sound::Place);
        if !club.is_empty() {
            self.toast("The parts of the Arcade Club among them were left out. Sign in to put those down too.", theme::ORANGE);
        }
    }

    /// The keys of copying, among those of the canvas. The window hands copy, cut and
    /// paste over as events of their own, with what is on the clipboard; a script that
    /// works the application sends the keys themselves.
    pub(crate) fn clip_keys(&mut self, ctx: &egui::Context) {
        let command = |key: egui::Key| ctx.input(|input| input.key_pressed(key) && input.modifiers.command && !input.modifiers.shift);
        let (mut copy, mut cut, mut paste) = (command(egui::Key::C), command(egui::Key::X), command(egui::Key::V));
        let mut words: Option<String> = None;
        ctx.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::Copy => copy = true,
                    egui::Event::Cut => cut = true,
                    egui::Event::Paste(given) => words = Some(given.clone()),
                    _ => {}
                }
            }
        });
        if cut {
            self.cut_selection(ctx);
        } else if copy {
            self.copy_selection(ctx);
        }
        if let Some(words) = words {
            self.paste_words(&words);
            paste = false;
        }
        if paste {
            self.paste_clip();
        }
        if command(egui::Key::D) {
            self.duplicate_selection();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::looks::Stage;
    use crate::app::Args;
    use crate::script::Command;
    use egui::{Key, Modifiers};

    fn led() -> Stage {
        let mut stage = Stage::new(
            Args {
                example: Some("led".to_owned()),
                ..Args::default()
            },
            egui::vec2(1280.0, 700.0),
        );
        stage.watch(0.3);
        stage
    }

    /// Does a row of things in the application as a script does them, and lets it settle.
    ///
    /// The row is done when the script has nothing left to do, and not when so much time
    /// has passed on the wall. It was watched for half a second once. On a busy computer
    /// that is fewer frames than a row of four has things to do: the last key was not
    /// pressed yet when the test looked, and the test failed twice running one evening,
    /// after it had passed in every check before (`docs/LEARNED.md`, 184).
    fn does(stage: &mut Stage, commands: Vec<Command>) {
        stage.app.script.push(commands);
        let mut frames = 0;
        while stage.app.script.is_active() {
            stage.watch(0.016);
            frames += 1;
            assert!(frames < 4000, "the script does not come to the end of its row");
        }
        // Three frames more, for what the last of the row set going.
        for _ in 0..3 {
            stage.watch(0.016);
        }
    }

    fn key(key: Key) -> Command {
        Command::Key(key, Modifiers::COMMAND)
    }

    #[test]
    fn what_is_copied_is_the_parts_and_the_wires_between_them() {
        let doc = (crate::examples::find_any("led").unwrap().build)();
        let ids: Vec<PartId> = doc.parts.iter().map(|part| part.id).collect();
        // Everything: every part, and every wire that runs from one part to another.
        let all = Clip::of(&doc, &ids, &[]);
        assert_eq!(all.parts.len(), doc.parts.len());
        assert!(!all.wires.is_empty() && all.wires.len() <= doc.wires.len());
        // One part alone takes no wire with it; a wire that is selected is taken.
        let one = Clip::of(&doc, &ids[..1], &[]);
        assert_eq!((one.parts.len(), one.wires.len()), (1, 0));
        assert_eq!(Clip::of(&doc, &[], &[0]).wires, vec![doc.wires[0]]);
        assert!(Clip::of(&doc, &[], &[]).is_empty());
        // As words and back, it is the same; other words are not a clip.
        assert_eq!(Clip::read(&all.written()), Some(all));
        for other in ["", "hello", "{}", "{\"parts\":[]}", "{\"kislap-clip\":1,\"parts\":[],\"wires\":[]}"] {
            assert_eq!(Clip::read(other), None, "{other}");
        }
    }

    #[test]
    fn a_part_is_copied_pasted_and_made_again_with_the_keys() {
        let mut stage = led();
        let before = stage.app.doc.clone();
        let resistor = before.parts.iter().find(|part| part.name == "R1").unwrap().clone();
        // Another of it: beside it, with the next name, the same value, and selected.
        does(&mut stage, vec![Command::Select("R1".to_owned()), key(Key::D)]);
        assert_eq!(stage.app.doc.parts.len(), before.parts.len() + 1);
        let second = stage.app.doc.parts.last().unwrap().clone();
        assert_eq!((second.name.as_str(), &second.kind, second.rot), ("R2", &resistor.kind, resistor.rot));
        assert_eq!(second.pos, P::new(resistor.pos.x + ASIDE, resistor.pos.y + ASIDE));
        assert_eq!(stage.app.editor.sel_parts, vec![second.id]);
        // Copied once and pasted twice: two more, each further aside than the last.
        does(&mut stage, vec![Command::Select("R1".to_owned()), key(Key::C), key(Key::V), key(Key::V)]);
        let names: Vec<&str> = stage.app.doc.parts.iter().map(|part| part.name.as_str()).collect();
        assert!(names.contains(&"R3") && names.contains(&"R4"), "{names:?}");
        let fourth = stage.app.doc.parts.iter().find(|part| part.name == "R4").unwrap();
        assert_eq!(fourth.pos, P::new(resistor.pos.x + 2 * ASIDE, resistor.pos.y + 2 * ASIDE));
        // One step back takes one of them away again.
        does(&mut stage, vec![Command::Key(Key::Z, Modifiers::COMMAND)]);
        assert_eq!(stage.app.doc.parts.len(), before.parts.len() + 2);
        // Cut takes it away, and paste puts it back where it was.
        does(&mut stage, vec![Command::Select("R1".to_owned()), key(Key::X)]);
        assert!(stage.app.doc.parts.iter().all(|part| part.name != "R1"));
        does(&mut stage, vec![key(Key::V)]);
        let back = stage.app.doc.parts.last().unwrap();
        assert_eq!((back.pos, &back.kind), (resistor.pos, &resistor.kind));
        // What the clipboard of the computer holds is pasted when it is parts of Kislap,
        // and left alone when it is not.
        let count = stage.app.doc.parts.len();
        let words = Clip::of(&before, &[resistor.id], &[]).written();
        stage.app.paste_words(&words);
        assert_eq!(stage.app.doc.parts.len(), count + 1);
        stage.app.paste_words("some other words");
        assert_eq!(stage.app.doc.parts.len(), count + 1);
    }
}
