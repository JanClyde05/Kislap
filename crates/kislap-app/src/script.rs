//! Driving the application from a list of commands instead of a mouse and keyboard.
//!
//! This is how the application is checked end to end without a person: a script clicks,
//! drags and types as a user would, the input goes through the same code paths, and the state
//! is written out to compare with what should have happened. It also takes the pictures of the
//! documentation.
//!
//! One command per line or separated by `;`. Positions are in screen points unless the command
//! starts with `g`, which takes schematic grid coordinates.
//!
//! ```text
//! wait SECONDS            let the application run
//! click X Y               gclick GX GY        left click
//! click @NAME             a named place of the interface, such as `@match`
//! rclick X Y              right click
//! dclick X Y              double click
//! drag X1 Y1 X2 Y2        gdrag GX1 GY1 GX2 GY2
//! move X Y                gmove GX GY
//! click3d NAME            click the named part in the 3D view; `click3d U1:boot` and
//!                         `click3d U1:rst` press a button of a board of the ESP32 family
//! scroll X Y AMOUNT       gscroll GX GY AMOUNT
//! key NAME                a key: R, W, Delete, Space, Escape, Ctrl+Z ...
//! type TEXT               type into whatever has the keyboard, such as the search box
//! pick TITLE              choose a part to place, by its palette name ("Resistor")
//! view schematic|3d|thermal
//! view home|club|about    the home page, the page where a member of the Arcade Club signs
//!                         in, the window that says who made Kislap
//! view response           the window of the frequency response, which sweeps as it opens
//! select NAME             select a part by its name
//! set NAME=VALUE          give a part a value, such as `set R1=47`; for a board of the ESP32
//!                         family `set U1=boot:down`, `set U1=rst:up` hold and let go a button,
//!                         and `set U1=open` opens its servers to this computer; for a motor
//!                         `set M1=load:40` puts 40 per cent of what stalls it on its shaft,
//!                         and `set M1=held:1` holds the shaft still (`held:0` lets it go)
//! redraw                  draw the path on the Smith chart once more
//! detail on|off           show everything on the radio bench, or the short of it
//! bench mode N            set the radio of the bench to its Nth setting, counted from 0
//! bench add KIND          add a part to it: coil, capacitor, coil-to-ground,
//!                         capacitor-to-ground or cable
//! antenna KEY [VALUE]     the window of the board antenna: `open`, `close`, `kind trace`,
//!                         `kind meander`, `kind f`, `mhz 915`, `board 1.6`
//! example ID              open one of the circuits that come with the application
//! camera Z PLACE [S]      in the film that shows the application: go S seconds (one, if not
//!                         said) to where PLACE is Z times as large: `camera 1.5 @scope`,
//!                         `camera 1.4 part:R1 2`, `camera off`
//! kisla ACT [SIDE]        what Kisla does in that film, by the name of one of her films, and
//!                         where she stands: `kisla point left`, `kisla cheer middle`
//! title WORDS             the name of a part of that film, large, for a moment
//! wipe                    a ring closes over the picture and opens again: what is done
//!                         next is done in the dark
//! beat SECONDS            in that film, the hands wait that long before the next thing
//! hold SECONDS            in that film, the step rests that long when its words are over
//! away                    the pointer leaves the window: nothing is pointed at any more
//! tourstep N              go to step N of the lesson being watched and hold it there
//! opening SECONDS         hold the opening at that moment of it, for a picture; `opening
//!                         off` lets it go on
//! closing SECONDS         hold the closing at that moment of it, for a picture; `closing
//!                         off` takes it away again
//! cover on|off            keep the circuit dark, as a practice problem is until it is
//!                         answered, or switch it on
//! practice ID             open a practice problem, by its name
//! shot FILE.png           save a picture of the window
//! dump FILE.json          save the state of the circuit and the simulation
//! save FILE.kislap        save the circuit, as File > Save does but without the dialog
//! open FILE.kislap        open a circuit from a file, as File > Open does once it is chosen
//! leave                   leave as somebody does who presses Exit: the closing plays, and
//!                         the window goes when it is over
//! quit
//! ```

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use std::collections::VecDeque;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Screen(f32, f32),
    Grid(f32, f32),
    /// The named part, in the 3D view.
    Part(String),
    /// A named place of the interface, such as a button: wherever it is on this screen.
    Spot(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Wait(f64),
    Move(Place),
    Click(Place, PointerButton, u32),
    Drag(Place, Place),
    Scroll(Place, f32),
    Key(Key, Modifiers),
    Type(String),
    Pick(String),
    View(String),
    Select(String),
    /// Give a part a value: `R1`, `47`.
    Set(String, String),
    /// Draw the path on the Smith chart once more, part by part.
    Redraw,
    /// Show everything the radio bench has, or only what a first look needs.
    Detail(bool),
    /// Change the radio bench: `mode 2`, `add coil`.
    Bench(String, String),
    /// Work the window of the board antenna: `open`, `kind f`, `mhz 915`.
    Antenna(String, String),
    /// Open one of the circuits that come with the application, by its name.
    Example(String),
    /// The film that shows the application: `camera`, `kisla`, `title`, `wipe`, and what
    /// each is asked for.
    Show(String, String),
    /// Go to a step of the lesson being watched, counted from 1, and hold it there.
    TourStep(usize),
    /// Hold the opening at a moment of it, in seconds from its start; or let it go on.
    Opening(Option<f64>),
    /// Hold the closing at a moment of it; or take it away.
    Closing(Option<f64>),
    /// Keep the circuit dark, or switch it on.
    Cover(bool),
    /// Open a practice problem, by its name.
    Practice(String),
    Shot(PathBuf),
    Dump(PathBuf),
    Save(PathBuf),
    /// Open a circuit from a file, as File > Open does once the file is chosen.
    Open(PathBuf),
    /// The pointer leaves the window.
    Away,
    Leave,
    Quit,
}

/// What a command turns into, frame by frame.
#[derive(Clone, Debug)]
pub enum Action {
    /// Input events for one frame.
    Events(Vec<Event>),
    Wait(f64),
    Pick(String),
    View(String),
    Select(String),
    Set(String, String),
    Redraw,
    Detail(bool),
    Bench(String, String),
    Antenna(String, String),
    Example(String),
    Show(String, String),
    TourStep(usize),
    Opening(Option<f64>),
    Closing(Option<f64>),
    Cover(bool),
    Practice(String),
    Shot(PathBuf),
    Dump(PathBuf),
    Save(PathBuf),
    Open(PathBuf),
    Leave,
    Quit,
}

#[derive(Default)]
pub struct Script {
    commands: VecDeque<Command>,
    actions: VecDeque<Action>,
    wait_until: f64,
    /// Files that pictures already asked for are to be saved to, oldest first.
    pub shots: VecDeque<PathBuf>,
}

fn number(words: &[&str], index: usize) -> Result<f32, String> {
    words
        .get(index)
        .and_then(|word| word.parse().ok())
        .ok_or_else(|| format!("`{}` needs a number as argument {index}", words.join(" ")))
}

fn text(words: &[&str], index: usize) -> Result<String, String> {
    if words.len() <= index {
        return Err(format!("`{}` needs an argument", words.join(" ")));
    }
    Ok(words[index..].join(" "))
}

fn parse_key(name: &str) -> Result<(Key, Modifiers), String> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    for piece in name.split('+') {
        match piece.to_ascii_lowercase().as_str() {
            "ctrl" | "cmd" => {
                modifiers.ctrl = true;
                modifiers.command = true;
            }
            "shift" => modifiers.shift = true,
            "alt" => modifiers.alt = true,
            "del" => key = Some(Key::Delete),
            "esc" => key = Some(Key::Escape),
            other => {
                key = Key::from_name(piece).or_else(|| {
                    // `from_name` wants "Delete", not "delete".
                    let mut chars = other.chars();
                    let capitalised: String = chars
                        .next()
                        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
                        .unwrap_or_default();
                    Key::from_name(&capitalised)
                });
                if key.is_none() {
                    return Err(format!("unknown key `{piece}`"));
                }
            }
        }
    }
    key.map(|key| (key, modifiers))
        .ok_or_else(|| format!("no key in `{name}`"))
}

pub fn parse(source: &str) -> Result<Vec<Command>, String> {
    let mut commands = Vec::new();
    // A comment runs to the end of its line, whatever it contains; only then are the
    // commands of the line told apart.
    let lines = source
        .lines()
        .map(|line| line.split('#').next().unwrap_or(""))
        .flat_map(|line| line.split(';'));
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let screen = |index: usize| -> Result<Place, String> {
            // `@name` is a place of the interface that knows where it is.
            if let Some(name) = words.get(index).and_then(|word| word.strip_prefix('@')) {
                return Ok(Place::Spot(name.to_owned()));
            }
            Ok(Place::Screen(number(&words, index)?, number(&words, index + 1)?))
        };
        let grid = |index: usize| -> Result<Place, String> {
            Ok(Place::Grid(number(&words, index)?, number(&words, index + 1)?))
        };
        let command = match words[0] {
            "wait" => Command::Wait(number(&words, 1)? as f64),
            "move" => Command::Move(screen(1)?),
            "gmove" => Command::Move(grid(1)?),
            "click" => Command::Click(screen(1)?, PointerButton::Primary, 1),
            "gclick" => Command::Click(grid(1)?, PointerButton::Primary, 1),
            "rclick" => Command::Click(screen(1)?, PointerButton::Secondary, 1),
            "dclick" => Command::Click(screen(1)?, PointerButton::Primary, 2),
            "click3d" => Command::Click(Place::Part(text(&words, 1)?), PointerButton::Primary, 1),
            "drag" => Command::Drag(screen(1)?, screen(3)?),
            "gdrag" => Command::Drag(grid(1)?, grid(3)?),
            "scroll" => Command::Scroll(screen(1)?, number(&words, 3)?),
            "gscroll" => Command::Scroll(grid(1)?, number(&words, 3)?),
            "key" => {
                let (key, modifiers) = parse_key(&text(&words, 1)?)?;
                Command::Key(key, modifiers)
            }
            "type" => Command::Type(text(&words, 1)?),
            "pick" => Command::Pick(text(&words, 1)?),
            "view" => Command::View(text(&words, 1)?),
            "select" => Command::Select(text(&words, 1)?),
            "set" => {
                let pair = text(&words, 1)?;
                let (name, value) = pair
                    .split_once('=')
                    .ok_or_else(|| format!("`{line}` needs NAME=VALUE"))?;
                Command::Set(name.trim().to_owned(), value.trim().to_owned())
            }
            "redraw" => Command::Redraw,
            "detail" => Command::Detail(words.get(1) != Some(&"off")),
            "bench" => Command::Bench(text(&words[..2.min(words.len())], 1)?, text(&words, 2)?),
            "example" => Command::Example(text(&words, 1)?),
            "camera" | "kisla" | "title" | "hold" | "beat" => Command::Show(words[0].to_owned(), text(&words, 1)?),
            "away" => Command::Away,
            "wipe" => Command::Show("wipe".to_owned(), String::new()),
            "antenna" => Command::Antenna(
                text(&words[..2.min(words.len())], 1)?,
                words.get(2..).map(|rest| rest.join(" ")).unwrap_or_default(),
            ),
            "tourstep" => Command::TourStep(number(&words, 1)? as usize),
            "opening" if words.get(1) == Some(&"off") => Command::Opening(None),
            "opening" => Command::Opening(Some(f64::from(number(&words, 1)?))),
            "closing" if words.get(1) == Some(&"off") => Command::Closing(None),
            "closing" => Command::Closing(Some(f64::from(number(&words, 1)?))),
            "cover" => Command::Cover(words.get(1) != Some(&"off")),
            "practice" => Command::Practice(text(&words, 1)?),
            "shot" => Command::Shot(PathBuf::from(text(&words, 1)?)),
            "dump" => Command::Dump(PathBuf::from(text(&words, 1)?)),
            "save" => Command::Save(PathBuf::from(text(&words, 1)?)),
            "open" => Command::Open(PathBuf::from(text(&words, 1)?)),
            "leave" => Command::Leave,
            "quit" => Command::Quit,
            other => return Err(format!("unknown command `{other}`")),
        };
        commands.push(command);
    }
    Ok(commands)
}

fn button(position: Pos2, which: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: position,
        button: which,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

impl Script {
    pub fn new(commands: Vec<Command>) -> Self {
        Self {
            commands: commands.into(),
            ..Self::default()
        }
    }

    /// Adds commands to the end of what there is to do.
    pub fn push(&mut self, commands: impl IntoIterator<Item = Command>) {
        self.commands.extend(commands);
    }

    pub fn is_active(&self) -> bool {
        !self.commands.is_empty() || !self.actions.is_empty() || !self.shots.is_empty()
    }

    /// The next thing to do at time `now`, if it is time for one. `resolve` turns a place of
    /// the script into a screen position; it fails while the place is not on screen yet, and
    /// the command is then tried again on the next frame.
    pub fn next(&mut self, now: f64, resolve: impl Fn(&Place) -> Option<Pos2>) -> Option<Action> {
        if now < self.wait_until {
            return None;
        }
        if self.actions.is_empty() {
            let command = self.commands.front()?.clone();
            let actions = Self::expand(&command, &resolve)?;
            self.commands.pop_front();
            self.actions = actions.into();
        }
        let action = self.actions.pop_front()?;
        if let Action::Wait(seconds) = action {
            self.wait_until = now + seconds;
            return None;
        }
        Some(action)
    }

    fn expand(command: &Command, resolve: &impl Fn(&Place) -> Option<Pos2>) -> Option<Vec<Action>> {
        let events = |events: Vec<Event>| Action::Events(events);
        Some(match command {
            Command::Wait(seconds) => vec![Action::Wait(*seconds)],
            Command::Move(place) => vec![events(vec![Event::PointerMoved(resolve(place)?)])],
            Command::Click(place, which, times) => {
                let position = resolve(place)?;
                let mut actions = vec![
                    events(vec![Event::PointerMoved(position)]),
                    // A frame for the application to see what the pointer is on.
                    events(vec![Event::PointerMoved(position)]),
                ];
                for _ in 0..*times {
                    actions.push(events(vec![button(position, *which, true)]));
                    actions.push(events(vec![button(position, *which, false)]));
                }
                actions.push(Action::Wait(0.05));
                actions
            }
            Command::Drag(from, to) => {
                let (start, end) = (resolve(from)?, resolve(to)?);
                let mut actions = vec![
                    events(vec![Event::PointerMoved(start)]),
                    events(vec![Event::PointerMoved(start)]),
                    events(vec![button(start, PointerButton::Primary, true)]),
                ];
                let steps = 12;
                for step in 1..=steps {
                    let position = start + (end - start) * (step as f32 / steps as f32);
                    actions.push(events(vec![Event::PointerMoved(position)]));
                }
                actions.push(events(vec![Event::PointerMoved(end)]));
                actions.push(events(vec![button(end, PointerButton::Primary, false)]));
                actions.push(Action::Wait(0.05));
                actions
            }
            Command::Scroll(place, amount) => {
                let position = resolve(place)?;
                vec![
                    events(vec![Event::PointerMoved(position)]),
                    events(vec![Event::PointerMoved(position)]),
                    events(vec![Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, *amount),
                        modifiers: Modifiers::NONE,
                    }]),
                    Action::Wait(0.25),
                ]
            }
            Command::Key(key, modifiers) => {
                let press = |pressed: bool| Event::Key {
                    key: *key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: *modifiers,
                };
                vec![events(vec![press(true)]), events(vec![press(false)])]
            }
            Command::Type(typed) => vec![
                events(vec![Event::Text(typed.clone())]),
                Action::Wait(0.05),
            ],
            Command::Pick(title) => vec![Action::Pick(title.clone())],
            Command::View(name) => vec![Action::View(name.clone())],
            Command::Select(name) => vec![Action::Select(name.clone())],
            Command::Set(name, value) => vec![Action::Set(name.clone(), value.clone())],
            Command::Redraw => vec![Action::Redraw],
            Command::Detail(on) => vec![Action::Detail(*on)],
            Command::Bench(key, value) => vec![Action::Bench(key.clone(), value.clone())],
            Command::Antenna(key, value) => vec![Action::Antenna(key.clone(), value.clone())],
            Command::Example(id) => vec![Action::Example(id.clone())],
            Command::Show(key, value) => vec![Action::Show(key.clone(), value.clone())],
            Command::TourStep(step) => vec![Action::TourStep(*step)],
            Command::Opening(moment) => vec![Action::Opening(*moment)],
            Command::Closing(moment) => vec![Action::Closing(*moment)],
            Command::Cover(on) => vec![Action::Cover(*on)],
            Command::Practice(id) => vec![Action::Practice(id.clone())],
            Command::Shot(path) => vec![Action::Shot(path.clone()), Action::Wait(0.15)],
            Command::Dump(path) => vec![Action::Dump(path.clone())],
            Command::Save(path) => vec![Action::Save(path.clone())],
            Command::Open(path) => vec![Action::Open(path.clone())],
            Command::Away => vec![events(vec![Event::PointerGone])],
            Command::Leave => vec![Action::Leave],
            Command::Quit => vec![Action::Quit],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_is_read_line_by_line() {
        let commands = parse(
            "wait 0.5; gclick 4 -2   # throw the switch\nkey Ctrl+Z\npick Electrolytic capacitor\nshot a b.png\nquit",
        )
        .unwrap();
        assert_eq!(
            commands,
            vec![
                Command::Wait(0.5),
                Command::Click(Place::Grid(4.0, -2.0), PointerButton::Primary, 1),
                Command::Key(
                    Key::Z,
                    Modifiers {
                        ctrl: true,
                        command: true,
                        ..Modifiers::NONE
                    }
                ),
                Command::Pick("Electrolytic capacitor".to_owned()),
                Command::Shot(PathBuf::from("a b.png")),
                Command::Quit,
            ]
        );
        // A comment may contain anything, a semicolon included.
        assert_eq!(parse("# first; second\nquit # done; really").unwrap(), vec![Command::Quit]);
        assert!(parse("jump 3").is_err());
        assert!(parse("click 3").is_err());
        assert_eq!(parse_key("delete").unwrap().0, Key::Delete);
        assert_eq!(parse_key("R").unwrap().0, Key::R);
    }

    #[test]
    fn a_click_becomes_a_press_and_a_release_on_later_frames() {
        let mut script = Script::new(parse("click 10 20; quit").unwrap());
        let resolve = |place: &Place| match place {
            Place::Screen(x, y) => Some(Pos2::new(*x, *y)),
            _ => None,
        };
        let mut pressed = Vec::new();
        let mut now = 0.0;
        let mut quit = false;
        for _ in 0..40 {
            now += 0.016;
            match script.next(now, resolve) {
                Some(Action::Events(events)) => {
                    for event in events {
                        if let Event::PointerButton { pressed: down, pos, .. } = event {
                            assert_eq!(pos, Pos2::new(10.0, 20.0));
                            pressed.push(down);
                        }
                    }
                }
                Some(Action::Quit) => quit = true,
                _ => {}
            }
        }
        assert_eq!(pressed, vec![true, false]);
        assert!(quit);
        assert!(!script.is_active());
    }
}
