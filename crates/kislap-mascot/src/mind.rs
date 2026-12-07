//! What Kisla does in her room: where she goes, what she does there, and what she says.
//!
//! The application tells her what has just happened in it ([`Kisla::notice`]), and she
//! answers as someone would who is watching over a shoulder: she walks to the place in her
//! room that fits, does what fits, and says a word about it. While something is being made
//! she stands at the front and watches. Left alone for a while she finds things to do.
//! Nothing here draws anything: `room.rs` does that.

use crate::{Act, Arm, Body, Eyes, Mouth, Pose};
use std::collections::VecDeque;

/// A kind of part, as far as she tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Resistor,
    Capacitor,
    Coil,
    Diode,
    Led,
    Transistor,
    Chip,
    Board,
    Battery,
    Switch,
    Buzzer,
    Antenna,
    Meter,
    Screen,
    Sensor,
    Crystal,
    Other,
}

/// Something that has just happened in the application.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The application has opened.
    Hello,
    Placed(Part),
    /// A part was clicked, to see what it does.
    Chosen(Part),
    Wired,
    /// A switch was thrown.
    Switched,
    Probed,
    Deleted,
    Undone,
    Redone,
    Saved,
    Opened,
    /// A new, empty circuit.
    Cleared,
    /// A part has burnt out.
    Burnt,
    /// Something could not be done, or the circuit cannot be worked out.
    Mistake,
    Paused,
    Resumed,
    /// A value of a part was changed.
    Changed,
    View3d,
    ViewThermal,
    ViewSchematic,
    /// The radio bench was opened.
    Radio,
    /// A match was found on the Smith chart.
    Matched,
    PracticeOpened,
    /// An answer is being checked.
    Checking,
    Solved,
    NotQuite,
    LessonStarted,
    LessonEnded,
    /// The window where a program is written was opened.
    Coding,
    Compiled,
    Uploading,
    Uploaded,
    UploadFailed,
    SoundOff,
    SoundOn,
    /// She was clicked.
    Poked,
}

/// A place in her room. The numbers are where her feet are: across the room and down it,
/// in its own pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// At the front, on the side the circuit is on: where she watches from.
    Front,
    Middle,
    Rug,
    Bench,
    Scope,
    Desk,
    Board,
    Window,
    Shelf,
}

impl Place {
    pub fn spot(self) -> (f32, f32) {
        match self {
            Place::Front => (38.0, 76.0),
            Place::Middle => (68.0, 74.0),
            Place::Rug => (70.0, 70.0),
            Place::Bench => (112.0, 70.0),
            Place::Scope => (86.0, 69.0),
            Place::Desk => (30.0, 69.0),
            Place::Board => (58.0, 64.0),
            Place::Window => (30.0, 64.0),
            Place::Shelf => (112.0, 66.0),
        }
    }
}

/// What she does at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// One of her films.
    Film(Act),
    /// Her back to the room, busy with what is on the wall before her: the board, the
    /// window, the shelf.
    Busy,
}

/// Something she is to do: where, what, for how long, and what she says while she does it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Task {
    place: Place,
    doing: Doing,
    seconds: f64,
    says: &'static str,
}

const fn task(place: Place, act: Act, seconds: f64, says: &'static str) -> Task {
    Task {
        place,
        doing: Doing::Film(act),
        seconds,
        says,
    }
}

/// What she finds to do when she is left alone, one after another: most of her films
/// have their turn, each in the part of her room it belongs to.
const WHIMS: &[Task] = &[
    task(Place::Middle, Act::Stretch, 2.6, ""),
    task(Place::Rug, Act::Read, 9.0, ""),
    task(Place::Bench, Act::Solder, 8.0, ""),
    Task { place: Place::Window, doing: Doing::Busy, seconds: 7.0, says: "" },
    task(Place::Middle, Act::Hum, 5.0, ""),
    task(Place::Bench, Act::Measure, 7.0, ""),
    task(Place::Rug, Act::MilkTea, 7.0, ""),
    Task { place: Place::Board, doing: Doing::Busy, seconds: 7.0, says: "" },
    task(Place::Board, Act::Explain, 4.0, ""),
    task(Place::Middle, Act::Tinikling, 5.0, ""),
    task(Place::Rug, Act::Code, 9.0, ""),
    task(Place::Scope, Act::Point, 5.0, ""),
    task(Place::Middle, Act::LookAround, 5.0, ""),
    Task { place: Place::Shelf, doing: Doing::Busy, seconds: 5.0, says: "" },
    task(Place::Shelf, Act::Compare, 6.0, ""),
    task(Place::Rug, Act::SitSwing, 6.0, ""),
    task(Place::Bench, Act::Breadboard, 7.0, ""),
    task(Place::Middle, Act::Snack, 6.0, ""),
    task(Place::Window, Act::Antenna, 6.0, ""),
    task(Place::Middle, Act::Dance, 5.0, ""),
    task(Place::Rug, Act::Nap, 12.0, ""),
    task(Place::Bench, Act::Fix, 6.0, ""),
    task(Place::Middle, Act::Yawn, 2.6, ""),
    task(Place::Desk, Act::Message, 5.0, ""),
    task(Place::Middle, Act::Selfie, 4.0, ""),
    task(Place::Rug, Act::Daydream, 8.0, ""),
    task(Place::Middle, Act::Whistle, 4.0, ""),
    task(Place::Bench, Act::Capacitor, 5.0, ""),
    task(Place::Window, Act::Radio, 8.0, ""),
    task(Place::Middle, Act::Twirl, 3.0, ""),
    task(Place::Board, Act::Present, 6.0, ""),
    task(Place::Bench, Act::Chip, 5.0, ""),
    task(Place::Middle, Act::Sway, 5.0, ""),
    task(Place::Shelf, Act::Search, 6.0, ""),
    task(Place::Rug, Act::Plan, 7.0, ""),
    task(Place::Bench, Act::Morse, 6.0, ""),
    task(Place::Middle, Act::TapFoot, 4.0, ""),
    task(Place::Window, Act::Hot, 6.0, ""),
    task(Place::Board, Act::Signal, 6.0, ""),
    task(Place::Middle, Act::Bounce, 3.0, ""),
    task(Place::Bench, Act::Transistor, 5.0, ""),
    task(Place::Rug, Act::Write, 7.0, ""),
    task(Place::Middle, Act::FlagWave, 4.0, ""),
    task(Place::Scope, Act::Listen, 4.0, ""),
    task(Place::Bench, Act::Coil, 5.0, ""),
    task(Place::Middle, Act::Rock, 5.0, ""),
    task(Place::Desk, Act::Calculate, 6.0, ""),
    task(Place::Board, Act::Smith, 6.0, ""),
    task(Place::Middle, Act::CheckTime, 4.0, ""),
    task(Place::Bench, Act::Crystal, 5.0, ""),
    task(Place::Rug, Act::Bored, 6.0, ""),
    task(Place::Middle, Act::Run, 3.0, ""),
    task(Place::Shelf, Act::Battery, 5.0, ""),
    task(Place::Bench, Act::Remote, 5.0, ""),
    task(Place::Middle, Act::HairGlint, 4.0, ""),
    task(Place::Window, Act::Sneeze, 2.8, ""),
    task(Place::Bench, Act::Screen, 5.0, ""),
    task(Place::Middle, Act::Doze, 8.0, ""),
    task(Place::Board, Act::Count, 6.0, ""),
    task(Place::Bench, Act::PlugIn, 5.0, ""),
    task(Place::Middle, Act::Hiccup, 3.0, ""),
    task(Place::Rug, Act::Checklist, 7.0, ""),
    task(Place::Bench, Act::Blow, 4.0, ""),
    task(Place::Middle, Act::Ponder, 6.0, ""),
    task(Place::Bench, Act::Charge, 6.0, ""),
    task(Place::Middle, Act::WalkAbout, 6.0, ""),
    task(Place::Board, Act::Quiz, 5.0, ""),
    task(Place::Bench, Act::Diode, 5.0, ""),
    task(Place::Middle, Act::Shiver, 2.4, ""),
    task(Place::Shelf, Act::Ohm, 4.0, ""),
];

/// How long after the last thing that happened she goes on watching before she finds
/// something of her own to do, in seconds.
const PATIENCE: f64 = 26.0;

/// Kisla in her room.
pub struct Kisla {
    /// Where her feet are.
    pub x: f32,
    pub y: f32,
    /// Whether she is walking, and which way she faces as she does: -1 left, 1 right, 0
    /// towards whoever looks or away.
    walking: Option<(i8, bool)>,
    now: Task,
    /// Seconds she has been at what she is doing, once she has got to its place.
    spent: f64,
    arrived: bool,
    next: VecDeque<Task>,
    /// What she is saying, and for how many more seconds.
    said: Option<(&'static str, f64)>,
    /// Seconds since anything happened in the application.
    quiet: f64,
    /// Seconds she has lived, and how many steps she has walked.
    clock: f64,
    stride: f64,
    whim: usize,
    /// Which of the ways of saying a thing she takes next.
    turn: usize,
    /// A lesson is being watched, and whether its voice is speaking: she gives it, at her
    /// board, and what else happens can wait.
    lesson: Option<bool>,
}

impl Default for Kisla {
    fn default() -> Self {
        Self::new()
    }
}

impl Kisla {
    pub fn new() -> Self {
        let (x, y) = Place::Middle.spot();
        Self {
            x: x - 78.0,
            y,
            walking: None,
            now: WATCH,
            spent: 0.0,
            arrived: false,
            next: VecDeque::new(),
            said: None,
            quiet: 0.0,
            clock: 0.0,
            stride: 0.0,
            whim: 0,
            turn: 0,
            lesson: None,
        }
    }

    /// What she is saying, and how much of it is there, from 0 to 1: her words come and go.
    pub fn saying(&self) -> Option<(&'static str, f32)> {
        let (words, left) = self.said?;
        Some((words, (left / 0.35).min(1.0) as f32))
    }

    /// Where she is, and what she is doing there.
    pub fn at(&self) -> (Place, Doing) {
        (self.now.place, self.now.doing)
    }

    /// Whether she has got to where she does what she is doing.
    pub fn there(&self) -> bool {
        self.arrived
    }

    /// One of several ways of saying a thing: she does not say the same words every time.
    fn one_of(&mut self, ways: &[&'static str]) -> &'static str {
        self.turn = self.turn.wrapping_add(1);
        ways[self.turn % ways.len()]
    }

    /// Tells her what has just happened in the application.
    pub fn notice(&mut self, event: Event) {
        use Act as A;
        use Place as P;
        self.quiet = 0.0;
        let tasks: Vec<Task> = match event {
            Event::Hello => vec![
                task(P::Middle, A::Wave, 3.0, "Hi! I am Kisla. Build something, and I will watch."),
            ],
            Event::Placed(part) | Event::Chosen(part) => {
                let chosen = matches!(event, Event::Chosen(_));
                let (act, placed, about) = match part {
                    Part::Resistor => (A::Resistor, "A resistor. It holds the current back.", "A resistor: read its bands, or just click it."),
                    Part::Capacitor => (A::Capacitor, "A capacitor: it fills up, then gives it back.", "A capacitor stores charge. Watch it fill."),
                    Part::Coil => (A::Coil, "A coil. It does not like the current to change.", "A coil stores energy in its field."),
                    Part::Diode => (A::Diode, "A diode: one way only.", "One way only. Check which way it points."),
                    Part::Led => (A::Led, "An LED! Give it a resistor, or it burns.", "An LED lights one way round, and needs a resistor."),
                    Part::Transistor => (A::Transistor, "A transistor: a small current steers a large one.", "A small current here steers a large one there."),
                    Part::Chip => (A::Chip, "A chip. Mind which leg is number one.", "Every leg of a chip has its own job."),
                    Part::Board => (A::Upload, "A board that runs a program. Shall we write one?", "It does what its program says."),
                    Part::Battery => (A::Battery, "Power! Mind the plus and the minus.", "This is where the push comes from."),
                    Part::Switch => (A::Switch, "A switch. Click it and see.", "Click it: open, closed."),
                    Part::Buzzer => (A::Buzzer, "A buzzer. This one I can hear!", "It turns current into sound."),
                    Part::Antenna => (A::Antenna, "An antenna. Now we can reach far.", "Its length decides what it hears."),
                    Part::Meter => (A::Measure, "A meter. Now we can know, not guess.", "Read it, do not guess."),
                    Part::Screen => (A::Screen, "A screen! What shall it say?", "It shows what the program tells it."),
                    Part::Sensor => (A::Search, "A sensor: it feels the world for the chip.", "It turns the world into a voltage."),
                    Part::Crystal => (A::Crystal, "A crystal keeps the time for a chip.", "It ticks, very evenly."),
                    Part::Other => (A::Nod, "Good. What comes next?", "Click a part and I will tell you about it."),
                };
                vec![task(P::Front, act, 4.5, if chosen { about } else { placed })]
            }
            Event::Wired => {
                let says = self.one_of(&["Connected.", "Ayos! That is joined.", "One more wire.", "Good. Keep going."]);
                vec![task(P::Front, A::Wire, 2.6, says)]
            }
            Event::Switched => vec![task(P::Front, A::Switch, 2.4, self.one_of(&["Click!", "Open, closed. That is all a switch does."]))],
            Event::Probed => vec![task(P::Scope, A::Point, 5.0, "Look at my oscilloscope: it shows your signal.")],
            Event::Deleted => vec![task(P::Front, A::Delete, 2.6, self.one_of(&["Away it goes.", "Gone. Ctrl+Z brings it back."]))],
            Event::Undone => vec![task(P::Front, A::Undo, 1.6, "Taken back.")],
            Event::Redone => vec![task(P::Front, A::Redo, 1.6, "And again.")],
            Event::Saved => vec![task(P::Front, A::Saved, 3.0, self.one_of(&["Saved. Your work is safe.", "Saved! Galing."]))],
            Event::Opened => vec![task(P::Front, A::OpenFile, 3.0, "Let us see what this one does.")],
            Event::Cleared => vec![task(P::Front, A::Ready, 3.0, "An empty canvas. What shall we build?")],
            Event::Burnt => vec![
                task(P::Front, A::Zap, 1.3, "Naku! That was too much for it."),
                task(P::Front, A::Singed, 3.6, "Something burnt. It says why beside the circuit: read it first."),
            ],
            Event::Mistake => vec![task(P::Front, A::Oops, 3.0, self.one_of(&["Hmm, that did not work.", "Not that way. Try again."]))],
            Event::Paused => vec![task(P::Front, A::Shush, 2.4, "Paused. Everything holds still.")],
            Event::Resumed => vec![task(P::Front, A::PowerOn, 2.4, "And it runs again.")],
            Event::Changed => vec![task(P::Front, A::Calculate, 3.4, self.one_of(&["A new value. Let me work that out.", "Change one thing, and see what follows."]))],
            Event::View3d => vec![task(P::Middle, A::ThreeD, 4.0, "The same circuit, as real parts on a board.")],
            Event::ViewThermal => vec![task(P::Middle, A::Thermal, 4.0, "Now we see where it gets hot.")],
            Event::ViewSchematic => vec![task(P::Front, A::Plan, 3.0, "Back to the drawing.")],
            Event::Radio => vec![task(P::Window, A::Antenna, 5.0, "The radio bench! Let us match an antenna.")],
            Event::Matched => vec![task(P::Middle, A::Smith, 4.0, "Matched: right in the middle of the chart.")],
            Event::PracticeOpened => vec![task(P::Front, A::Ready, 3.0, "A problem to solve. Work it out by hand first.")],
            Event::Checking => vec![task(P::Front, A::Wow, 2.0, "Let us see...")],
            Event::Solved => {
                let says = self.one_of(&["Galing! That is right.", "Tama! You worked it out.", "Right! I knew you could."]);
                vec![task(P::Middle, A::Cheer, 2.4, says), task(P::Middle, A::Prize, 2.6, "")]
            }
            Event::NotQuite => vec![task(P::Front, A::Think, 4.0, self.one_of(&["Not quite. Look at the steps and try again.", "Close. Check the units."]))],
            Event::LessonStarted => vec![task(P::Board, A::Teach, 5.0, "A lesson. Watch, and stop me with Space.")],
            Event::LessonEnded => vec![task(P::Middle, A::Clap, 2.6, "That is the lesson. Now it is yours to try.")],
            Event::Coding => vec![task(P::Rug, A::Code, 8.0, "Let us write a program for it.")],
            Event::Compiled => vec![task(P::Front, A::ThumbsUp, 2.6, "It compiles.")],
            Event::Uploading => vec![task(P::Front, A::Upload, 5.0, "Sending the program to the chip...")],
            Event::Uploaded => vec![task(P::Middle, A::Success, 3.0, "The chip has its program. Watch it run.")],
            Event::UploadFailed => vec![task(P::Front, A::Fail, 3.4, "It did not arrive. Read what the log says.")],
            Event::SoundOff => vec![task(P::Front, A::Mute, 2.4, "Quiet, then.")],
            Event::SoundOn => vec![task(P::Front, A::SoundOn, 2.4, "I can hear it again.")],
            Event::Poked => {
                let (act, says) = [
                    (A::Giggle, "Hee! That tickles."),
                    (A::Peace, "Kisla here. Need a hand? Click any part."),
                    (A::Wave, "Hello! I am watching what you build."),
                    (A::Wink, "Try the lessons under Watch: I give them."),
                    (A::Thanks, "Salamat for building with me."),
                ][self.turn % 5];
                self.turn += 1;
                vec![task(self.now.place, act, 3.0, says)]
            }
        };
        // What has just happened comes before what was waiting; a burn or a prize is not
        // cut short by a wire.
        let urgent = !matches!(event, Event::Wired | Event::Changed | Event::Chosen(_));
        if urgent {
            self.next.clear();
        } else if self.next.len() > 1 {
            return;
        }
        self.next.extend(tasks);
        if urgent || self.now == WATCH || self.now == TEACH || WHIMS.contains(&self.now) {
            self.begin();
        }
    }

    /// Tells her that a lesson is being watched, and whether its voice is speaking now; or
    /// that none is.
    pub fn teaching(&mut self, lesson: Option<bool>) {
        let changed = lesson.is_some() != self.lesson.is_some();
        self.lesson = lesson;
        // A lesson is not a time in which nothing happens: when it is over she watches for
        // a while before she finds something of her own to do.
        if changed || lesson.is_some() {
            self.quiet = 0.0;
        }
        if changed && (self.now == WATCH || self.now == TEACH) {
            self.begin();
        }
    }

    /// Takes up the next thing she is to do; with nothing left, she watches, or goes on
    /// with the lesson.
    fn begin(&mut self) {
        let rest = if self.lesson.is_some() { TEACH } else { WATCH };
        self.now = self.next.pop_front().unwrap_or(rest);
        self.spent = 0.0;
        self.arrived = false;
        if !self.now.says.is_empty() {
            self.said = Some((self.now.says, self.now.seconds.max(3.2) + 1.0));
        }
    }

    /// Lets `seconds` pass.
    pub fn tick(&mut self, seconds: f64) {
        let seconds = seconds.clamp(0.0, 0.25);
        self.clock += seconds;
        self.quiet += seconds;
        if let Some((_, left)) = &mut self.said {
            *left -= seconds;
            if *left <= 0.0 {
                self.said = None;
            }
        }
        // She walks to where she does it: across the room faster than down it, as a
        // room seen from the front is deeper than it looks.
        let (to_x, to_y) = self.now.place.spot();
        let (dx, dy) = (to_x - self.x, to_y - self.y);
        if dx.abs() > 0.6 || dy.abs() > 0.6 {
            let step_x = (34.0 * seconds as f32).min(dx.abs()) * dx.signum();
            let step_y = (15.0 * seconds as f32).min(dy.abs()) * dy.signum();
            self.x += step_x;
            self.y += step_y;
            self.stride += seconds;
            self.walking = Some(if dx.abs() > 1.5 {
                (dx.signum() as i8, false)
            } else {
                (0, dy < 0.0)
            });
            return;
        }
        self.walking = None;
        self.arrived = true;
        self.spent += seconds;
        if self.now == TEACH {
            // The lesson goes on.
        } else if self.now == WATCH {
            // Nothing has happened for a while: she finds something of her own to do.
            if self.quiet > PATIENCE {
                self.next.push_back(WHIMS[self.whim % WHIMS.len()]);
                self.whim += 1;
                self.begin();
            }
        } else if self.spent >= self.now.seconds {
            if self.next.is_empty() && self.quiet > PATIENCE {
                self.next.push_back(WHIMS[self.whim % WHIMS.len()]);
                self.whim += 1;
            }
            self.begin();
        }
    }

    /// How she stands now. `gaze` is where whoever uses the application is pointing, as
    /// seen from her: to the left or right of her, above or below, each from -1 to 1. She
    /// looks there while she watches.
    pub fn pose(&self, gaze: Option<(f32, f32)>) -> Pose {
        if let Some((way, away)) = self.walking {
            let stepping = (self.stride * 6.0) as u32 % 2 == 0;
            return match way {
                0 if away => Pose::new().body(Body::Back).hop(i32::from(stepping)),
                0 => Pose::new().body(if stepping { Body::Step } else { Body::Stand }),
                _ => Pose::new()
                    .body(if stepping { Body::Stride } else { Body::Side })
                    .turned(way < 0),
            };
        }
        match self.now.doing {
            Doing::Busy => {
                // Her back to the room: an arm goes up to the wall and comes down.
                let up = (self.spent * 1.6) as u32 % 3 != 2;
                Pose::new().body(Body::Back).right(if up { Arm::Up } else { Arm::Down })
            }
            Doing::Film(_) if self.now == TEACH => {
                // She speaks while the voice of the lesson does, and waits while it waits.
                if self.lesson == Some(true) {
                    Act::Explain.pose(self.spent)
                } else {
                    Act::Idle.pose(self.spent)
                }
            }
            Doing::Film(act) => {
                let mut pose = act.pose(self.spent);
                if self.now == WATCH {
                    if let Some((across, down)) = gaze {
                        pose.lean = 0;
                        pose.eyes = match pose.eyes {
                            Eyes::Closed => Eyes::Closed,
                            _ if down < -0.45 && across.abs() < 0.6 => Eyes::Up,
                            _ if across < -0.2 => Eyes::Left,
                            _ if across > 0.2 => Eyes::Right,
                            _ => Eyes::Open,
                        };
                        pose.mouth = Mouth::Smile;
                    }
                }
                pose
            }
        }
    }
}

/// What she does when nothing else is asked of her: she stands at the front and watches.
const WATCH: Task = task(Place::Front, Act::Watching, f64::INFINITY, "");
/// And while a lesson is watched: she is at her board, giving it.
const TEACH: Task = task(Place::Board, Act::Explain, f64::INFINITY, "");

#[cfg(test)]
mod tests {
    use super::*;

    fn settle(kisla: &mut Kisla, seconds: f64) {
        for _ in 0..(seconds / 0.05) as usize {
            kisla.tick(0.05);
        }
    }

    #[test]
    fn she_comes_in_says_hello_and_then_watches() {
        let mut kisla = Kisla::new();
        kisla.notice(Event::Hello);
        assert!(kisla.saying().is_some_and(|(words, _)| words.contains("Kisla")));
        settle(&mut kisla, 9.0);
        assert_eq!(kisla.at(), (Place::Front, Doing::Film(Act::Watching)));
        assert!(kisla.there() && kisla.saying().is_none());
        // She looks where the work is.
        assert_eq!(kisla.pose(Some((-0.9, 0.0))).eyes, Eyes::Left);
    }

    #[test]
    fn what_happens_is_answered_and_a_burn_is_not_cut_short_by_a_wire() {
        let mut kisla = Kisla::new();
        settle(&mut kisla, 6.0);
        kisla.notice(Event::Placed(Part::Led));
        assert_eq!(kisla.at().1, Doing::Film(Act::Led));
        kisla.notice(Event::Burnt);
        assert_eq!(kisla.at().1, Doing::Film(Act::Zap));
        kisla.notice(Event::Wired);
        assert_eq!(kisla.at().1, Doing::Film(Act::Zap));
        settle(&mut kisla, 2.0);
        assert_eq!(kisla.at().1, Doing::Film(Act::Singed));
        settle(&mut kisla, 8.0);
        assert_eq!(kisla.at().1, Doing::Film(Act::Watching));
    }

    #[test]
    fn left_alone_she_finds_things_to_do_all_over_her_room() {
        let mut kisla = Kisla::new();
        let mut places = std::collections::HashSet::new();
        let mut walked = false;
        for _ in 0..(600.0 / 0.05) as usize {
            kisla.tick(0.05);
            places.insert(kisla.at().0);
            walked |= kisla.pose(None).body.side();
            assert!((0.0..=136.0).contains(&kisla.x) || kisla.clock < 4.0);
            assert!((60.0..=78.0).contains(&kisla.y));
        }
        assert!(places.len() >= 7, "{places:?}");
        assert!(walked);
    }

    #[test]
    fn she_gives_a_lesson_at_her_board_and_speaks_while_its_voice_does() {
        let mut kisla = Kisla::new();
        settle(&mut kisla, 6.0);
        kisla.teaching(Some(true));
        settle(&mut kisla, 4.0);
        assert_eq!(kisla.at().0, Place::Board);
        assert_ne!(kisla.pose(None), {
            kisla.teaching(Some(false));
            kisla.pose(None)
        });
        // However long the lesson is she stays with it; when it is over she watches again.
        kisla.teaching(Some(true));
        settle(&mut kisla, 120.0);
        assert_eq!(kisla.at().0, Place::Board);
        kisla.teaching(None);
        settle(&mut kisla, 6.0);
        assert_eq!(kisla.at(), (Place::Front, Doing::Film(Act::Watching)));
    }

    #[test]
    fn most_of_her_films_have_their_turn_in_her_room() {
        let shown: std::collections::HashSet<Act> = WHIMS
            .iter()
            .filter_map(|whim| match whim.doing {
                Doing::Film(act) => Some(act),
                Doing::Busy => None,
            })
            .collect();
        assert!(shown.len() >= 60, "{}", shown.len());
    }

    #[test]
    fn every_whim_and_every_answer_is_a_film_that_can_be_shown() {
        let mut kisla = Kisla::new();
        for part in [Part::Resistor, Part::Led, Part::Chip, Part::Antenna, Part::Other] {
            kisla.notice(Event::Placed(part));
            assert!(kisla.saying().is_some());
            let _ = crate::Sprite::of(&kisla.pose(None));
        }
        for event in [
            Event::Wired, Event::Switched, Event::Probed, Event::Deleted, Event::Undone, Event::Redone,
            Event::Saved, Event::Opened, Event::Cleared, Event::Burnt, Event::Mistake, Event::Paused,
            Event::Resumed, Event::Changed, Event::View3d, Event::ViewThermal, Event::ViewSchematic,
            Event::Radio, Event::Matched, Event::PracticeOpened, Event::Checking, Event::Solved,
            Event::NotQuite, Event::LessonStarted, Event::LessonEnded, Event::Coding, Event::Compiled,
            Event::Uploading, Event::Uploaded, Event::UploadFailed, Event::SoundOff, Event::SoundOn,
            Event::Poked,
        ] {
            kisla.notice(event);
            settle(&mut kisla, 0.2);
            let _ = crate::Sprite::of(&kisla.pose(None));
        }
    }
}
