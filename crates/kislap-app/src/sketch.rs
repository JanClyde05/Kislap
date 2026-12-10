//! The side of a board and of a display in the panel on the right, and the window in which a
//! board's program is written, compiled and loaded.
//!
//! Nothing here decides what a program does. The sketch is compiled by the Arduino compiler
//! into the file a real board would be sent, and the chip in `kislap-avr` runs that file.

use crate::app::App;
use crate::doc::{Firmware, PartId, PartKind, BOARD_5V, BOARD_GND, BOARD_PINS, BOARD_RST, BOARD_VIN, PINS_BOARD};
use crate::firmware::{self, SKETCHES};
use crate::icons::{self, Icon};
use crate::inspector::{card, faint, formula, note, section_with};
use crate::live::{BoardView, Command};
use crate::mathfmt::{frac, sub, t};
use crate::sound::Sound;
use crate::theme;
use egui::text::LayoutJob;
use egui::{Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, TextFormat, Ui};
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// How much of the chip's memory a program may take: what the boot loader leaves of 32 KB.
const ROOM: usize = 32_256;

/// Where a sketch stands on its way into the board.
pub enum Compiling {
    Idle,
    /// The compiler is at work, since this moment.
    Busy(Receiver<Result<String, String>>, f64),
    /// What the compiler said was wrong.
    Failed(String),
    /// It is in the board: how many bytes it took.
    Loaded(usize),
}

/// The window in which the program of one board is written.
pub struct Ide {
    pub part: PartId,
    pub name: String,
    pub text: String,
    pub state: Compiling,
    /// The keyboard is in the editor: the keys are letters, not commands of the bench.
    pub focused: bool,
    /// What it is compiled for.
    pub target: firmware::Target,
    /// The other files of the sketch's folder, each with its name: they are compiled with it.
    pub files: Vec<(String, String)>,
}

/// Paints a display's picture into a rectangle: 16 bytes to a row, 64 rows.
pub fn paint_picture(painter: &egui::Painter, rect: Rect, picture: &[u8], color: Color32) {
    if picture.len() < 1024 {
        return;
    }
    let (step_x, step_y) = (rect.width() / 128.0, rect.height() / 64.0);
    let mut mesh = egui::Mesh::default();
    for row in 0..64usize {
        let bits = &picture[row * 16..row * 16 + 16];
        let lit = |x: usize| bits[x / 8] & (0x80 >> (x % 8)) != 0;
        let mut x = 0;
        while x < 128 {
            if !lit(x) {
                x += 1;
                continue;
            }
            let start = x;
            while x < 128 && lit(x) {
                x += 1;
            }
            mesh.add_colored_rect(
                Rect::from_min_max(
                    Pos2::new(rect.left() + start as f32 * step_x, rect.top() + row as f32 * step_y),
                    Pos2::new(rect.left() + x as f32 * step_x, rect.top() + (row + 1) as f32 * step_y),
                ),
                color,
            );
        }
    }
    if !mesh.vertices.is_empty() {
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// The colours of a sketch as it is read: what is a remark, what is a word of the language,
/// what is a number, what is said in quotes.
fn coloured(source: &str, width: f32) -> LayoutJob {
    const WORDS: &[&str] = &[
        "void", "int", "long", "unsigned", "char", "bool", "boolean", "byte", "float", "double", "const", "static",
        "if", "else", "for", "while", "do", "return", "break", "continue", "switch", "case", "default", "true",
        "false", "HIGH", "LOW", "INPUT", "OUTPUT", "INPUT_PULLUP", "uint8_t", "uint16_t", "uint32_t", "int8_t",
        "int16_t", "int32_t", "struct", "class", "volatile", "sizeof", "String", "define", "include", "short", "sbit",
        "TRISA", "TRISB", "TRISC", "TRISD", "TRISE", "PORTA", "PORTB", "PORTC", "PORTD", "PORTE", "ADCON1", "trisa",
        "trisb", "trisc", "trisd", "porta", "portb", "portc", "portd",
    ];
    const CALLS: &[&str] = &[
        "setup", "loop", "pinMode", "digitalWrite", "digitalRead", "analogRead", "analogWrite", "delay",
        "delayMicroseconds", "millis", "micros", "map", "constrain", "min", "max", "abs", "tone", "noTone", "Serial",
        "begin", "print", "println", "attachInterrupt", "random", "display", "main", "Delay_ms", "delay_ms", "Delay_us",
        "ADC_Read", "PWM1_Init", "PWM1_Start", "PWM1_Set_Duty", "UART1_Init", "UART1_Write_Text",
    ];
    let font = theme::mono(12.5);
    let plain = TextFormat::simple(font.clone(), theme::TEXT);
    let remark = TextFormat::simple(font.clone(), Color32::from_rgb(110, 130, 118));
    let word = TextFormat::simple(font.clone(), theme::BLUE);
    let call = TextFormat::simple(font.clone(), theme::GOLD);
    let number = TextFormat::simple(font.clone(), Color32::from_rgb(196, 160, 255));
    let quoted = TextFormat::simple(font, Color32::from_rgb(134, 210, 160));
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let bytes = source.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &source[at..];
        let (length, format) = if rest.starts_with("//") {
            (rest.find('\n').unwrap_or(rest.len()), &remark)
        } else if rest.starts_with("/*") {
            (rest.find("*/").map_or(rest.len(), |end| end + 2), &remark)
        } else if bytes[at] == b'"' {
            let mut end = 1;
            while end < rest.len() && rest.as_bytes()[end] != b'"' && rest.as_bytes()[end] != b'\n' {
                end += if rest.as_bytes()[end] == b'\\' { 2 } else { 1 };
            }
            ((end + 1).min(rest.len()), &quoted)
        } else if bytes[at].is_ascii_digit() {
            let end = rest
                .find(|character: char| !(character.is_ascii_alphanumeric() || character == '.'))
                .unwrap_or(rest.len());
            (end, &number)
        } else if bytes[at].is_ascii_alphabetic() || bytes[at] == b'_' {
            let end = rest
                .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
                .unwrap_or(rest.len());
            let name = &rest[..end];
            let format = if WORDS.contains(&name) {
                &word
            } else if CALLS.contains(&name) {
                &call
            } else {
                &plain
            };
            (end, format)
        } else {
            // Up to the next thing that might begin something. What is skipped first is
            // one whole character, however many bytes it takes: a degree sign takes two.
            let first = rest.chars().next().map_or(1, char::len_utf8);
            let end = rest[first..]
                .find(|character: char| character.is_ascii_alphanumeric() || matches!(character, '_' | '"' | '/'))
                .map_or(rest.len(), |end| end + first);
            (end, &plain)
        };
        // Never cut a character in two.
        let mut length = length.clamp(1, rest.len());
        while !rest.is_char_boundary(length) {
            length += 1;
        }
        job.append(&rest[..length], 0.0, format.clone());
        at += length;
    }
    job
}

/// A button of the panel: words, wide enough to press.
fn press(ui: &mut Ui, words: &str, strong: bool) -> egui::Response {
    let text = RichText::new(words).font(theme::medium(12.5));
    let button = if strong {
        egui::Button::new(text.color(theme::CANVAS)).fill(theme::TEXT)
    } else {
        egui::Button::new(text)
    };
    ui.add(button.min_size(egui::vec2(0.0, 28.0)))
}

impl App {
    /// Gives a board another program, and starts the circuit again with it.
    pub(crate) fn set_firmware(&mut self, id: PartId, firmware: Firmware) {
        self.checkpoint();
        if let Some(PartKind::Board { firmware: held, .. } | PartKind::Esp { firmware: held, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
            *held = firmware;
        }
        self.rebuild(true);
        self.sound(Sound::Place);
    }

    /// Opens the window in which the program of a board, of an ATtiny85 or of a PIC is
    /// written, with the program it has now, where that is known.
    pub(crate) fn open_ide(&mut self, id: PartId) {
        if let Some(PartKind::Esp { board, firmware, .. }) = self.doc.part(id).map(|part| &part.kind) {
            // The sketch it runs, with the other files of its folder; or one to begin with.
            let chip = crate::esp::board(board).chip;
            let (name, text, files) = match firmware::esp_files_of(firmware) {
                Some(mut files) => {
                    let (_, text) = files.remove(0);
                    (firmware.name.clone(), text, files)
                }
                None => (
                    "my sketch".to_owned(),
                    "// This board runs a program that was loaded without its sketch.\n// Write one here and it takes its place.\n\nvoid setup() {\n  Serial.begin(115200);\n  pinMode(LED_BUILTIN, OUTPUT);\n}\n\nvoid loop() {\n  digitalWrite(LED_BUILTIN, HIGH);\n  delay(500);\n  digitalWrite(LED_BUILTIN, LOW);\n  delay(500);\n}\n"
                        .to_owned(),
                    Vec::new(),
                ),
            };
            self.ide = Some(Ide {
                part: id,
                name,
                text,
                state: Compiling::Idle,
                focused: false,
                target: firmware::Target::Esp(chip),
                files,
            });
            self.sound(Sound::Open);
            return;
        }
        let (firmware, target) = match self.doc.part(id).map(|part| &part.kind) {
            Some(PartKind::Board { firmware, .. }) => (firmware, firmware::Target::Board),
            Some(PartKind::Tiny { sketch, .. }) => (sketch, firmware::Target::Tiny),
            Some(PartKind::Programmer { model, program, .. }) => {
                // Its delays are worked out for the crystal of the chip its wires reach.
                let megahertz = self
                    .netlist
                    .chips
                    .iter()
                    .find_map(|chip| chip.home_crystal)
                    .map_or(20, |hertz| (hertz / 1e6).round().max(1.0) as u32);
                (program, firmware::Target::Pic(*model, megahertz))
            }
            _ => return,
        };
        if let firmware::Target::Pic(model, _) = target {
            let text = firmware::pic_source_of(firmware).map_or_else(
                || {
                    format!(
                        "// A program for the {}, in mikroC.\nvoid main() {{\n  TRISB = 0x00;      // port B: all outputs\n\n  while (1) {{\n    PORTB = 0xFF;    // all eight on\n    Delay_ms(500);\n    PORTB = 0x00;    // all eight off\n    Delay_ms(500);\n  }}\n}}\n",
                        model.name()
                    )
                },
                str::to_owned,
            );
            self.ide = Some(Ide {
                part: id,
                name: if firmware.source.is_some() { firmware.name.clone() } else { "my program".to_owned() },
                text,
                state: Compiling::Idle,
                focused: false,
                target,
                files: Vec::new(),
            });
            self.sound(Sound::Open);
            return;
        }
        let text = firmware::source_of(firmware).map_or_else(
            || {
                "// This board runs a program that was loaded as a .hex file, so there is no\n\
                 // sketch to show. Write one here and it takes its place.\n\n\
                 void setup() {\n  pinMode(13, OUTPUT);\n}\n\n\
                 void loop() {\n  digitalWrite(13, HIGH);\n  delay(500);\n  digitalWrite(13, LOW);\n  delay(500);\n}\n"
                    .to_owned()
            },
            str::to_owned,
        );
        let name = if firmware.source.is_some() {
            firmware.name.clone()
        } else {
            "my sketch".to_owned()
        };
        self.ide = Some(Ide {
            part: id,
            name,
            text,
            state: Compiling::Idle,
            focused: false,
            target,
            files: Vec::new(),
        });
        self.sound(Sound::Open);
    }

    /// Whether the keys belong to the sketch that is being written.
    pub(crate) fn writing(&self) -> bool {
        self.ide.as_ref().is_some_and(|ide| ide.focused) || self.esp_typing || self.broker_typing
    }

    /// What is shown for a board: its program, what every pin is doing, and what the program
    /// has said.
    pub(crate) fn board_panel(&mut self, ui: &mut Ui, id: PartId, firmware: &Firmware, usb: bool) {
        let view: Option<BoardView> = self.board_view(id).cloned();
        let index = self.board_index(id);

        section_with(ui, Some(Icon::Chip), "Its program");
        let known = firmware::sketch(&firmware.name).filter(|_| firmware.hex.is_none());
        let mut chosen: Option<Firmware> = None;
        let mut write = false;
        let mut reset = false;
        let mut load = false;
        card(ui, known.map_or(firmware.name.as_str(), |sketch| sketch.title), |ui| {
            match known {
                Some(sketch) => note(ui, sketch.says),
                None if firmware.source.is_some() => note(ui, "A sketch written here, compiled and loaded."),
                None => note(ui, "Loaded from a .hex file: the same file a real board is sent."),
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sketch").color(theme::TEXT_DIM));
                egui::ComboBox::from_id_salt("sketch")
                    .selected_text(known.map_or(firmware.name.as_str(), |sketch| sketch.title))
                    .width(150.0)
                    .height(260.0)
                    .show_ui(ui, |ui| {
                        for sketch in SKETCHES {
                            let current = known.is_some_and(|known| known.name == sketch.name);
                            if ui.selectable_label(current, sketch.title).on_hover_text(sketch.says).clicked() && !current {
                                chosen = Some(Firmware::built_in(sketch.name));
                            }
                        }
                    });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                let response = press(ui, "Write a sketch", true)
                    .on_hover_text("Open the sketch, change it, and send it to the board.");
                self.spot_in(ui, "write", response.rect);
                write = response.clicked();
                let response = press(ui, "Reset", false).on_hover_text("As the button on the board: the program starts from its beginning.");
                self.spot_in(ui, "reset", response.rect);
                reset = response.clicked();
                load = press(ui, "Load a .hex", false)
                    .on_hover_text("A program compiled elsewhere for an Uno or a Nano: in the Arduino IDE, Sketch > Export Compiled Binary.")
                    .clicked();
            });
        });
        if let Some(firmware) = chosen {
            self.set_firmware(id, firmware);
        }
        if write {
            self.open_ide(id);
        }
        if reset {
            if let Some(index) = index {
                self.sim.send(Command::ResetBoard(index));
                self.sound(Sound::Tick);
            }
        }
        if load {
            self.load_hex(id);
        }

        self.supply_card(ui, id, usb, view.as_ref().map(|view| &view.supply), &crate::feedpanel::Fed::nano());

        if let (Some(view), Some(index)) = (&view, index) {
            section_with(ui, Some(Icon::Pulse), "Right now");
            if let Some(fault) = &view.fault {
                card(ui, "The program stopped", |ui| {
                    ui.label(RichText::new(fault).font(theme::body(12.5)).color(theme::RED));
                });
            } else if view.supply.restless {
                faint(ui, "It begins again and again: its supply keeps giving way.");
            } else if !view.supply.powered {
                faint(ui, "Not running: its chip has too little to run on.");
            } else if view.held {
                faint(ui, "Held in reset: its RST pin is low.");
            } else {
                faint(ui, format!("Running for {:.1} s since it last started.", view.seconds));
            }
            self.pin_table(ui, index, view);

            section_with(ui, Some(Icon::Chart), "What it says");
            Frame::new()
                .fill(theme::CANVAS)
                .corner_radius(8.0)
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Of one height whatever has been said: a window that grew with
                    // every line would push what is under it down as often as the
                    // program prints.
                    egui::ScrollArea::vertical()
                        .id_salt("serial")
                        .max_height(118.0)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            crate::scroll::inside(ui);
                            ui.set_width(ui.available_width());
                            if view.serial.is_empty() {
                                ui.label(
                                    RichText::new("Nothing yet. Serial.println() in a sketch writes here.")
                                        .font(theme::body(12.0))
                                        .color(theme::TEXT_FAINT),
                                );
                            } else {
                                ui.label(RichText::new(view.serial.trim_end()).font(theme::mono(11.5)).color(theme::GREEN));
                            }
                        });
                });
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "A computer on one chip", |ui| {
            note(
                ui,
                "An ATmega328P: 16 million steps a second, 32 KB for the program and 2 KB of memory. It runs \
                 the very file a real board is sent, instruction by instruction. Nothing here is acted out.",
            );
        });
        // What it measures against: its own supply, whatever that is at just now.
        let supply = view.as_ref().map_or(5.0, |view| f64::from(view.supply.rail)).max(0.5);
        card(ui, "A pin as an output", |ui| {
            formula(
                ui,
                vec![t("I ="), frac(vec![t("5 V −"), sub("V", "LED")], vec![t("R")])],
            );
            note(
                ui,
                "HIGH is the 5 V of the board and LOW is 0 V, each behind about 25 Ω. One pin gives 20 mA safely \
                 and 40 mA at the very most, so an LED needs its resistor: 220 Ω for a red one gives 14 mA. What \
                 a pin gives comes out of the board's supply, and is no higher than that is.",
            );
        });
        card(ui, "A pin as an input", |ui| {
            note(
                ui,
                "It reads HIGH above 3 V and LOW below 1.5 V; between the two it keeps what it had. An input \
                 with nothing on it floats and reads anything: INPUT_PULLUP ties it to 5 V through 35 kΩ \
                 inside the chip, and a button then pulls it to ground.",
            );
        });
        let a0 = view.as_ref().and(index).and_then(|index| {
            let link = self.netlist.boards.get(index)?;
            let pin = BOARD_PINS.iter().position(|number| *number == Some(14))?;
            let ground = self.snap.nodes.get(link.nodes[BOARD_GND])?;
            Some(self.snap.nodes.get(link.nodes[pin])? - ground)
        });
        card(ui, "analogRead: a voltage as a number", |ui| {
            formula(
                ui,
                vec![t("reading ="), frac(vec![t("V")], vec![t("5 V")]), t("× 1023")],
            );
            match a0 {
                // On five volts, as nearly always: the sum as it is taught.
                Some(volts) if (supply - 5.0).abs() < 0.05 => note(
                    ui,
                    format!(
                        "A0 is at {volts:.2} V now: {volts:.2} ÷ 5 × 1023 = {:.0}. One step is 4.9 mV.",
                        (volts / supply * 1023.0).clamp(0.0, 1023.0)
                    ),
                ),
                // On less, the same voltage reads as more: it is measured against the supply.
                Some(volts) => note(
                    ui,
                    format!(
                        "A0 is at {volts:.2} V now, and the board's supply at {supply:.2} V, which is what it measures against: {volts:.2} ÷ {supply:.2} × 1023 = {:.0}.",
                        (volts / supply * 1023.0).clamp(0.0, 1023.0)
                    ),
                ),
                None => note(ui, "Pins A0 to A5 measure from 0 to 5 V in 1024 steps of 4.9 mV."),
            }
        });
        card(ui, "analogWrite: a voltage from a switch", |ui| {
            formula(
                ui,
                vec![sub("V", "average"), t("="), frac(vec![t("value")], vec![t("255")]), t("× 5 V")],
            );
            note(
                ui,
                "The pin cannot give half a voltage. It switches between 0 and 5 V 490 times a second \
                 (980 on pins 5 and 6) and stays on for a share of each time: the eye, a motor or a \
                 capacitor takes the average. Only pins 3, 5, 6, 9, 10 and 11 do it. Put a probe on one.",
            );
        });
    }

    /// Every pin of a board: what the program does with it, and the voltage on it.
    fn pin_table(&self, ui: &mut Ui, index: usize, view: &BoardView) {
        let Some(link) = self.netlist.boards.get(index) else {
            return;
        };
        let node = |pin: usize| self.snap.nodes.get(link.nodes[pin]).copied().unwrap_or(0.0);
        let ground = node(BOARD_GND);
        let row_height = 17.0;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 12.0 * row_height + 4.0), Sense::hover());
        let painter = ui.painter();
        let half = 0.5 * rect.width();
        for (pin, def) in PINS_BOARD.iter().enumerate() {
            // The digital pins down the left, the supply and the analogue ones down the right.
            let (column, row) = if pin < 12 { (0.0, pin) } else { (half, pin - 12) };
            let top = rect.top() + row as f32 * row_height;
            let cell = Rect::from_min_size(Pos2::new(rect.left() + column, top), egui::vec2(half - 4.0, row_height));
            let volts = node(pin) - ground;
            // A pin at ground is at 0 V, not at minus nothing.
            let volts = if volts.abs() < 0.005 { 0.0 } else { volts };
            let number = BOARD_PINS[pin];
            let drive = number.map_or(0, |number| view.drives[number as usize]);
            let dot = Pos2::new(cell.left() + 38.0, cell.center().y);
            painter.text(
                Pos2::new(cell.left(), cell.center().y),
                Align2::LEFT_CENTER,
                def.name,
                theme::mono_medium(11.5),
                theme::TEXT,
            );
            let (does, color) = match (number, drive) {
                (None, _) if pin == BOARD_5V => ("the supply", theme::GREEN),
                (None, _) if pin == BOARD_RST => ("its reset pin, held up by the board", theme::TEXT_DIM),
                (None, _) if pin == BOARD_VIN => ("what feeds its regulator", theme::TEXT_DIM),
                (None, _) => ("ground", theme::TEXT_DIM),
                (_, 3) => ("drives HIGH", theme::GOLD),
                (_, 2) => ("drives LOW", Color32::from_rgb(110, 140, 190)),
                (_, 1) => ("listens, pulled up", theme::BLUE),
                _ => ("listens", theme::TEXT_FAINT),
            };
            match drive {
                _ if number.is_none() => {
                    painter.circle_filled(dot, 3.6, color);
                }
                3 | 2 => {
                    painter.circle_filled(dot, 3.6, color);
                }
                _ => {
                    painter.circle_stroke(dot, 3.4, Stroke::new(1.2, color));
                    if drive == 1 {
                        painter.circle_filled(dot, 1.5, color);
                    }
                }
            }
            painter.text(
                Pos2::new(cell.left() + 50.0, cell.center().y),
                Align2::LEFT_CENTER,
                format!("{volts:.2} V"),
                theme::mono(11.5),
                if drive >= 2 || number.is_none() { Color32::WHITE } else { theme::TEXT_DIM },
            );
            let mut tip = format!("{} {does}: {volts:.2} V.", def.name);
            if let Some(number) = number.filter(|number| *number >= 14) {
                tip.push_str(&format!(
                    " analogRead(A{}) gives {:.0}.",
                    number - 14,
                    (volts / f64::from(view.supply.rail).max(0.5) * 1023.0).clamp(0.0, 1023.0)
                ));
            }
            ui.interact(cell, ui.id().with(("pin", pin)), Sense::hover()).on_hover_text(tip);
        }
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            faint(ui, "Full dot: the program drives the pin. Ring: it listens. Point over a pin for more.");
        });
    }

    /// Asks for a `.hex` file and gives it to the board, if the chip can take it.
    fn load_hex(&mut self, id: PartId) {
        let Some(path) = crate::outside::pick_file(rfd::FileDialog::new().set_title("A program for the board").add_filter("Compiled program", &["hex"])) else {
            return;
        };
        let name = path.file_stem().map_or_else(|| "program".to_owned(), |stem| stem.to_string_lossy().into_owned());
        // The Arduino IDE names it `blink.ino.hex`: the sketch's own name is enough.
        let name = name.trim_end_matches(".ino").trim_end_matches(".with_bootloader").to_owned();
        match std::fs::read_to_string(&path) {
            Ok(hex) => match kislap_avr::Avr::new().load_hex(&hex) {
                Ok(_) => self.set_firmware(
                    id,
                    Firmware {
                        name,
                        hex: Some(hex),
                        source: None,
                        files: Vec::new(),
                    },
                ),
                Err(error) => self.toast(&format!("That file is not a program for this chip: {error}."), theme::RED),
            },
            Err(error) => self.toast(&format!("Could not read the file: {error}."), theme::RED),
        }
    }

    /// What is shown for a display: its picture, large, and how it is spoken to.
    pub(crate) fn oled_panel(&mut self, ui: &mut Ui, id: PartId) {
        let link = self.netlist.displays.iter().find(|display| display.part == id).cloned();
        let live = self.is_live();
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 0.5 * width + 12.0), Sense::hover());
        ui.painter().rect_filled(rect, 8.0, Color32::from_rgb(3, 4, 6));
        let glass = rect.shrink(6.0);
        let picture = self.display_picture(id).filter(|_| live);
        match picture {
            Some(picture) => paint_picture(ui.painter(), glass, picture, crate::symbols::SCREEN_LIT),
            None => {
                ui.painter().text(
                    glass.center(),
                    Align2::CENTER_CENTER,
                    "dark",
                    theme::body(12.0),
                    theme::TEXT_FAINT,
                );
            }
        }
        ui.add_space(4.0);
        let supply = link.as_ref().filter(|_| self.sim_live()).map(|link| {
            let node = |pin: usize| self.snap.nodes.get(link.nodes[pin]).copied().unwrap_or(0.0);
            node(1) - node(0)
        });
        let board = link
            .as_ref()
            .and_then(|link| link.board)
            .and_then(|(board, _)| self.netlist.boards.get(board))
            .and_then(|board| self.doc.part(board.part))
            .map(|part| part.name.clone());
        let esp = self.display_esp(id);
        match (&board, supply) {
            // On two pins of a board of the ESP32 family, which finds it by its wires.
            (None, Some(volts)) if esp.is_some() && volts < 2.7 => card(ui, "No supply", |ui| {
                note(
                    ui,
                    format!("There is {volts:.2} V between VCC and GND. It needs 3.3 V to 5 V, and then it answers. On a board of the ESP32 family, take the 3V3 pin."),
                );
            }),
            (None, _) if esp.is_some() => {
                if let Some((name, clock, data)) = &esp {
                    faint(
                        ui,
                        format!("On the two-wire bus of {name}, at address 0x3C: its clock is on GPIO {clock} and its data on GPIO {data}. A sketch says so with Wire.begin({data}, {clock})."),
                    );
                }
            }
            (None, _) => card(ui, "Not spoken to yet", |ui| {
                note(
                    ui,
                    "Wire SCL to A5 and SDA to A4 of an Arduino, VCC to its 5 V and GND to its ground, and give \
                     the board the Display sketch. On a board of the ESP32 family any two pins will do: its \
                     sketch names them with Wire.begin(SDA, SCL), and VCC takes the 3V3 pin.",
                );
            }),
            (Some(_), Some(volts)) if volts < 2.7 => card(ui, "No supply", |ui| {
                note(
                    ui,
                    format!("There is {volts:.2} V between VCC and GND. It needs 3.3 V to 5 V, and then it answers."),
                );
            }),
            (Some(board), _) => {
                faint(ui, format!("On the two-wire bus of {board}, at address 0x3C."));
            }
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "8 192 lights", |ui| {
            note(
                ui,
                "128 points across and 64 down, each a tiny LED of its own. A point that is off gives no \
                 light at all, which is why the black is so black. One bit says whether a point is lit: \
                 the whole picture is 1 024 bytes.",
            );
        });
        card(ui, "Two wires for everything", |ui| {
            formula(
                ui,
                vec![t("t ="), frac(vec![t("bits")], vec![t("bits per second")])],
            );
            note(
                ui,
                "SCL beats time and SDA carries the bits; that is the I²C bus. Every part on it has an \
                 address, this one 0x3C, and answers each byte with one bit. A whole picture is about \
                 9 300 bits: at 400 000 a second, 23 ms. Both wires need a resistor up to the supply; \
                 the module has them on its board.",
            );
        });
        card(ui, "In the sketch", |ui| {
            ui.label(
                RichText::new("display.begin(SSD1306_SWITCHCAPVCC, 0x3C);\ndisplay.clearDisplay();\ndisplay.print(\"Kislap\");\ndisplay.display();")
                    .font(theme::mono(11.0))
                    .color(theme::TEXT),
            );
            note(
                ui,
                "Drawing changes a picture kept in the board's memory. Only display() sends it over the wires.",
            );
        });
    }

    /// The window in which a sketch is written. It stays open over the bench, so that what
    /// the board does with the sketch is seen behind it.
    pub(crate) fn ide_ui(&mut self, ctx: &egui::Context) {
        let Some(mut ide) = self.ide.take() else {
            return;
        };
        // The board may have been deleted while its window was open.
        let Some(board) = self
            .doc
            .part(ide.part)
            .filter(|part| matches!(part.kind, PartKind::Board { .. } | PartKind::Esp { .. } | PartKind::Tiny { .. } | PartKind::Programmer { .. }))
            .map(|part| part.name.clone())
        else {
            return;
        };

        // The compiler has finished: into the board with it, or say what was wrong.
        let mut finished = None;
        if let Compiling::Busy(receiver, _) = &ide.state {
            match receiver.try_recv() {
                Ok(result) => finished = Some(result),
                Err(TryRecvError::Disconnected) => finished = Some(Err("The compiler stopped without an answer.".to_owned())),
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        match finished {
            Some(Ok(hex)) => {
                // How much of its chip it takes, if its chip can take it at all.
                let size = match ide.target {
                    firmware::Target::Board => kislap_avr::Avr::new().load_hex(&hex),
                    firmware::Target::Tiny => kislap_avr::Tiny85::new().load_hex(&hex),
                    firmware::Target::Pic(model, _) => kislap_pic::Pic::new(model.kind()).load_hex(&hex),
                    // How much of the flash it fills: its code and what it never changes.
                    firmware::Target::Esp(_) => firmware::from_text(&hex)
                        .ok_or_else(|| "The compiler made something that cannot be read.".to_owned())
                        .and_then(|bytes| kislap_esp::Image::parse(&bytes))
                        .map(|image| (image.rom_end - kislap_esp::cpu::ROM_BASE) as usize),
                };
                match size {
                    Ok(size) => {
                        ide.state = Compiling::Loaded(size);
                        let name = if ide.name.trim().is_empty() { "my sketch".to_owned() } else { ide.name.trim().to_owned() };
                        let made = Firmware {
                            name,
                            hex: Some(hex),
                            source: Some(ide.text.clone()),
                            files: ide.files.clone(),
                        };
                        match ide.target {
                            // A board is sent its sketch at once, as over its own cable.
                            firmware::Target::Board | firmware::Target::Esp(_) => self.set_firmware(ide.part, made),
                            // The others wait for their programmer: the program is ready
                            // to be sent, and no more.
                            _ => {
                                self.checkpoint();
                                match self.doc.part_mut(ide.part).map(|part| &mut part.kind) {
                                    Some(PartKind::Tiny { sketch, .. }) => *sketch = made,
                                    Some(PartKind::Programmer { program, .. }) => *program = made,
                                    _ => {}
                                }
                            }
                        }
                        self.sound(Sound::Solved);
                    }
                    Err(error) => ide.state = Compiling::Failed(error),
                }
            }
            Some(Err(said)) => {
                ide.state = Compiling::Failed(said);
                self.sound(Sound::Error);
            }
            None => {}
        }

        let mut open = true;
        let mut compile = false;
        let mut start_from: Option<&'static firmware::Sketch> = None;
        let mut start_pic: Option<(&'static str, &'static str)> = None;
        let mut start_esp: Option<&'static firmware::EspSketch> = None;
        let frame = Frame::new()
            .fill(theme::PANEL)
            .corner_radius(12.0)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .inner_margin(Margin::symmetric(14, 12))
            .shadow(egui::epaint::Shadow {
                offset: [0, 10],
                blur: 30,
                spread: 0,
                color: Color32::from_black_alpha(150),
            });
        let screen = ctx.screen_rect();
        let size = egui::vec2((screen.width() - 420.0).clamp(480.0, 700.0), (screen.height() - 190.0).clamp(330.0, 560.0));
        let title = match ide.target {
            firmware::Target::Pic(model, megahertz) => format!("Program for a {} at {megahertz} MHz", model.name()),
            _ => format!("Sketch for {board}"),
        };
        let is_pic = matches!(ide.target, firmware::Target::Pic(..));
        let target = ide.target;
        let window = egui::Window::new(title)
            .id(egui::Id::new("sketch window"))
            .open(&mut open)
            .frame(frame)
            .collapsible(false)
            .resizable(false)
            .fixed_size(size)
            .default_pos(Pos2::new(screen.left() + 216.0, screen.top() + 64.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let busy = matches!(ide.state, Compiling::Busy(..));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new("Name").color(theme::TEXT_DIM));
                    ui.add(egui::TextEdit::singleline(&mut ide.name).desired_width(120.0).font(theme::body(12.5)));
                    egui::ComboBox::from_id_salt("start from")
                        .selected_text("Start from…")
                        .width(118.0)
                        .height(260.0)
                        .show_ui(ui, |ui| match target {
                            firmware::Target::Esp(_) => {
                                for sketch in firmware::ESP_SKETCHES {
                                    if ui.selectable_label(false, sketch.title).on_hover_text(sketch.says).clicked() {
                                        start_esp = Some(sketch);
                                    }
                                }
                            }
                            firmware::Target::Pic(..) => {
                                for program in firmware::PIC_PROGRAMS {
                                    let Some(source) = program.source else {
                                        continue;
                                    };
                                    if ui.selectable_label(false, program.name).on_hover_text(program.says).clicked() {
                                        start_pic = Some((program.name, source));
                                    }
                                }
                            }
                            _ => {
                                let sketches = if target == firmware::Target::Tiny { firmware::TINY_SKETCHES } else { SKETCHES };
                                for sketch in sketches {
                                    if ui.selectable_label(false, sketch.title).on_hover_text(sketch.says).clicked() {
                                        start_from = Some(sketch);
                                    }
                                }
                            }
                        });
                    if press(ui, "Open", false).on_hover_text("Open a sketch: an .ino file.").clicked() {
                        if let Some(path) = crate::outside::pick_file(rfd::FileDialog::new().add_filter("Sketch", &["ino", "cpp", "c", "txt"])) {
                            match std::fs::read_to_string(&path) {
                                Ok(text) => {
                                    ide.text = text;
                                    ide.name = path.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
                                    ide.state = Compiling::Idle;
                                    // A sketch for the ESP32 family is a folder: its
                                    // headers and other files come with it.
                                    ide.files.clear();
                                    if let (firmware::Target::Esp(_), Some(folder)) = (target, path.parent()) {
                                        let mut others: Vec<std::path::PathBuf> = std::fs::read_dir(folder)
                                            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
                                            .unwrap_or_default();
                                        others.sort();
                                        for other in others {
                                            let ending = other.extension().and_then(|ending| ending.to_str()).unwrap_or("").to_lowercase();
                                            if other != path && ["ino", "h", "hpp", "cpp", "c"].contains(&ending.as_str()) {
                                                if let (Ok(text), Some(name)) = (std::fs::read_to_string(&other), other.file_name()) {
                                                    ide.files.push((name.to_string_lossy().into_owned(), text));
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(error) => ide.state = Compiling::Failed(format!("Could not read the file: {error}")),
                            }
                        }
                    }
                    if press(ui, "Save", false).on_hover_text("Save the sketch as an .ino file, to open in the Arduino IDE.").clicked() {
                        let name = format!("{}.ino", ide.name.trim().replace(' ', "_"));
                        if let Some(path) = crate::outside::save_file(rfd::FileDialog::new().set_file_name(name).add_filter("Sketch", &["ino"])) {
                            if let Err(error) = std::fs::write(&path, &ide.text) {
                                ide.state = Compiling::Failed(format!("Could not save the file: {error}"));
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            let words = match (busy, target) {
                                (true, _) => "Compiling…",
                                (false, firmware::Target::Board | firmware::Target::Esp(_)) => "Compile and load",
                                (false, firmware::Target::Tiny) => "Compile",
                                (false, firmware::Target::Pic(..)) => "Build",
                            };
                            let tip = match target {
                                firmware::Target::Board => "The Arduino compiler turns the sketch into the file a board is sent, and the board here starts again with it.",
                                firmware::Target::Tiny => "The Arduino compiler turns the sketch into the file for an ATtiny85. It is then sent through the programmer with Upload.",
                                firmware::Target::Pic(..) => "mikroC PRO for PIC turns the program into a HEX file. The programmer then writes it into the chip with Write.",
                                firmware::Target::Esp(_) => "The compiler the Arduino IDE brings for the ESP32 turns the sketch into a program, with the libraries of the Arduino IDE, and the board here starts again with it.",
                            };
                            let response = press(ui, words, true).on_hover_text(tip);
                            compile = response.clicked();
                            self.spot("compile", response.rect);
                        });
                    });
                });

                // What became of the last try, under the sketch.
                let below = match &ide.state {
                    Compiling::Failed(said) => (said.lines().count().clamp(2, 7) as f32) * 15.0 + 30.0,
                    _ => 26.0,
                };
                let room = (ui.available_height() - below - 8.0).max(120.0);
                Frame::new()
                    .fill(theme::CANVAS)
                    .corner_radius(8.0)
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("sketch text")
                            .max_height(room - 12.0)
                            .min_scrolled_height(room - 12.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                crate::scroll::inside(ui);
                                let mut layouter = |ui: &Ui, text: &str, width: f32| {
                                    ui.fonts(|fonts| fonts.layout_job(coloured(text, width)))
                                };
                                let response = ui.add(
                                    egui::TextEdit::multiline(&mut ide.text)
                                        .id(egui::Id::new("sketch editor"))
                                        .frame(false)
                                        .code_editor()
                                        .lock_focus(true)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(18)
                                        .layouter(&mut layouter),
                                );
                                ide.focused = response.has_focus();
                                if response.changed() && !matches!(ide.state, Compiling::Busy(..)) {
                                    ide.state = Compiling::Idle;
                                }
                            });
                    });

                match &ide.state {
                    Compiling::Idle => {
                        let words = match target {
                            firmware::Target::Pic(..) if firmware::mikroc().is_some() => {
                                "Built by mikroC PRO for PIC on this computer, with the command its own window uses."
                            }
                            firmware::Target::Pic(..) => {
                                "mikroC PRO for PIC was not found on this computer. The programs that come with Kislap and .hex files work without it."
                            }
                            firmware::Target::Esp(chip) if kislap_esp::make::toolchain().is_some() => {
                                if ide.files.is_empty() {
                                    match chip {
                                        kislap_esp::Chip::Esp32 => "Compiled by the compiler the Arduino IDE brings for the ESP32 family, for an ESP32, with the libraries of the Arduino IDE.",
                                        kislap_esp::Chip::Esp32S3 => "Compiled by the compiler the Arduino IDE brings for the ESP32 family, for an ESP32-S3, with the libraries of the Arduino IDE.",
                                        kislap_esp::Chip::Esp32C3 => "Compiled by the compiler the Arduino IDE brings for the ESP32 family, for an ESP32-C3, with the libraries of the Arduino IDE.",
                                        _ => "Compiled by the compiler the Arduino IDE brings for the ESP32 family, with the libraries of the Arduino IDE.",
                                    }
                                } else {
                                    "Compiled with the other files of its folder (its headers), by the compiler the Arduino IDE brings for the ESP32 family."
                                }
                            }
                            firmware::Target::Esp(_) => {
                                "The compiler for the ESP32 was not found on this computer. It comes with the Arduino IDE: in its Boards Manager, install \"esp32 by Espressif Systems\". The sketches that come with Kislap work without it."
                            }
                            _ if firmware::compiler().is_none() => {
                                "The Arduino IDE was not found on this computer. It is free at arduino.cc and brings the compiler; the sketches that come with Kislap and .hex files work without it."
                            }
                            firmware::Target::Tiny => "Compiled by the Arduino IDE's own compiler, for an ATtiny85 on its own clock at 8 MHz.",
                            _ => "Compiled by the Arduino IDE's own compiler, for the ATmega328P of an Uno or a Nano.",
                        };
                        faint(ui, words);
                    }
                    Compiling::Busy(_, since) => {
                        ui.horizontal(|ui| {
                            ui.add(egui::Spinner::new().size(14.0).color(theme::GOLD));
                            faint(ui, format!("Compiling… {:.0} s. The first time takes longest.", self.clock - since));
                        });
                    }
                    Compiling::Loaded(size) => {
                        ui.horizontal(|ui| {
                            let (mark, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
                            icons::paint(ui.painter(), mark, Icon::Check, theme::GREEN);
                            let words = match target {
                                firmware::Target::Board => format!(
                                    "In the board and running: {size} of the chip's {ROOM} bytes, {:.0} %. Drag this window aside to watch.",
                                    100.0 * *size as f64 / ROOM as f64
                                ),
                                firmware::Target::Tiny => format!(
                                    "Compiled: {size} of the chip's 8192 bytes. It is not in the chip yet: close this and press Upload."
                                ),
                                firmware::Target::Pic(model, _) => format!(
                                    "Built: {size} of the chip's {} words. It is loaded into the programmer: close this and press Write.",
                                    model.kind().words()
                                ),
                                firmware::Target::Esp(_) => format!(
                                    "In the board and running: {size} bytes of the 1 310 720 a sketch may take, {:.0} %. Drag this window aside to watch.",
                                    100.0 * *size as f64 / 1_310_720.0
                                ),
                            };
                            ui.label(RichText::new(words).font(theme::body(12.0)).color(theme::GREEN));
                        });
                    }
                    Compiling::Failed(said) => {
                        Frame::new()
                            .fill(Color32::from_rgb(44, 18, 18))
                            .corner_radius(8.0)
                            .inner_margin(Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                egui::ScrollArea::vertical().id_salt("compiler said").max_height(105.0).show(ui, |ui| {
                                    crate::scroll::inside(ui);
                                    ui.label(RichText::new(said).font(theme::mono(11.0)).color(Color32::from_rgb(255, 170, 160)));
                                });
                            });
                    }
                }
            });
        if let Some(window) = &window {
            self.spot("sketch", window.response.rect);
        }
        if let Some(sketch) = start_from {
            ide.text = sketch.source.to_owned();
            ide.name = sketch.name.to_owned();
            ide.state = Compiling::Idle;
        }
        if let Some((name, source)) = start_pic {
            ide.text = source.to_owned();
            ide.name = name.to_owned();
            ide.state = Compiling::Idle;
        }
        if let Some(sketch) = start_esp {
            ide.text = sketch.files[0].1.to_owned();
            ide.name = sketch.name.to_owned();
            ide.files = sketch.files[1..].iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect();
            ide.state = Compiling::Idle;
        }
        let _ = is_pic;
        if compile {
            let (sender, receiver) = mpsc::channel();
            let source = ide.text.clone();
            let context = ctx.clone();
            let target = ide.target;
            // A sketch for the ESP32 family goes to the compiler with the rest of its folder.
            let name = if ide.name.trim().is_empty() { "sketch".to_owned() } else { ide.name.trim().replace(' ', "_") };
            let mut files = vec![(format!("{name}.ino"), source.clone())];
            files.extend(ide.files.iter().cloned());
            std::thread::spawn(move || {
                let made = match target {
                    firmware::Target::Esp(chip) => firmware::compile_esp(&files, chip),
                    _ => firmware::compile_for(target, &source),
                };
                let _ = sender.send(made);
                context.request_repaint();
            });
            ide.state = Compiling::Busy(receiver, self.clock);
            self.sound(Sound::Tick);
        }
        if open {
            self.ide = Some(ide);
        } else {
            self.sound(Sound::Tick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sketch_keeps_every_character_when_it_is_coloured() {
        for sketch in SKETCHES {
            let job = coloured(sketch.source, 600.0);
            assert_eq!(job.text, sketch.source, "{}", sketch.name);
            assert!(job.sections.len() > 20, "{}", sketch.name);
        }
        // Text that ends in the middle of things, and letters that are more than a byte.
        for odd in ["\"never closed", "/* never closed", "x = 'é' // ñ", "", "°", "a\\"] {
            assert_eq!(coloured(odd, 100.0).text, odd);
        }
    }

    #[test]
    fn a_picture_is_painted_only_where_it_is_lit() {
        let mut picture = vec![0u8; 1024];
        picture[0] = 0b1110_0000;
        picture[16 * 63 + 15] = 0b0000_0001;
        let context = egui::Context::default();
        let mut shapes = 0;
        let _ = context.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let before = ui.painter().add(egui::Shape::Noop);
                paint_picture(ui.painter(), Rect::from_min_size(Pos2::ZERO, egui::vec2(256.0, 128.0)), &picture, Color32::WHITE);
                let after = ui.painter().add(egui::Shape::Noop);
                shapes = after.0 - before.0 - 1;
            });
        });
        // One mesh, whatever the number of lit points.
        assert_eq!(shapes, 1);
    }
}
