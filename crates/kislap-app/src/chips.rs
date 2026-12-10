//! The side of the panel on the right for a chip that comes empty and is filled by a
//! programmer: the ATtiny85, which an Arduino programs over the wires of its serial
//! peripheral interface, and the PIC, which a PICkit 3 or a mikroProg programs over three
//! wires. The PICkit 3 and its seat are in `pickit.rs`.
//!
//! What these panels do is what the Arduino IDE, MPLAB IPE and mikroProg Suite do: they say
//! what is to be written and press the button. The writing itself goes through the wires of
//! the circuit, a bit at a time. A wire on the wrong leg, and it fails as it fails on a bench.

use crate::app::App;
use crate::doc::{Firmware, PartId, PartKind, PicModel, BOARD_5V, BOARD_GND, BOARD_PINS, BOARD_RST, PINS_TINY, TINY_GND, TINY_VCC};
use crate::firmware;
use crate::icons::{self, Icon};
use crate::inspector::{card, faint, formula, note, section_with};
use crate::live::{ChipState, ChipView, Command, JobView};
use crate::mathfmt::{frac, sub, t};
use crate::netlist::ChipKind;
use crate::sound::Sound;
use crate::theme;
use egui::{Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui};
use kislap_avr::stk500;
use kislap_pic::icsp;

/// A button of the panel.
pub(crate) fn press(ui: &mut Ui, words: &str, strong: bool) -> egui::Response {
    let text = RichText::new(words).font(theme::medium(12.5));
    let button = if strong {
        egui::Button::new(text.color(theme::CANVAS)).fill(theme::TEXT)
    } else {
        egui::Button::new(text)
    };
    ui.add(button.min_size(egui::vec2(0.0, 28.0)))
}

/// A line of a list of things that must be so, with a tick or a ring in front of it.
pub(crate) fn check(ui: &mut Ui, done: bool, words: &str) {
    let (row, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 15.0), Sense::hover());
    let mark = Rect::from_center_size(Pos2::new(row.left() + 6.0, row.center().y), egui::vec2(11.0, 11.0));
    if done {
        icons::paint(ui.painter(), mark, Icon::Check, theme::GREEN);
    } else {
        ui.painter().circle_stroke(mark.center(), 3.6, Stroke::new(1.3, theme::ORANGE));
    }
    ui.painter().text(
        Pos2::new(row.left() + 18.0, row.center().y),
        Align2::LEFT_CENTER,
        words,
        theme::body(11.5),
        if done { theme::TEXT } else { theme::ORANGE },
    );
}

/// What a programmer has printed, under a bar that shows how far it is.
pub(crate) fn job_box(ui: &mut Ui, job: &JobView, salt: &str) {
    let (bar, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), Sense::hover());
    ui.painter().rect_filled(bar, 3.0, theme::PANEL_RAISED);
    let color = match job.done {
        Some(true) => theme::GREEN,
        Some(false) => theme::RED,
        None => theme::GOLD,
    };
    let mut done = bar;
    done.set_width(bar.width() * job.progress.clamp(0.0, 1.0));
    ui.painter().rect_filled(done, 3.0, color);
    ui.add_space(2.0);
    let state = match job.done {
        Some(true) => "Done".to_owned(),
        Some(false) => "It did not work".to_owned(),
        None => format!("{}…  {:.0} %", job.phase, 100.0 * job.progress),
    };
    ui.label(RichText::new(state).font(theme::medium(12.0)).color(color));
    Frame::new()
        .fill(theme::CANVAS)
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical().id_salt(salt).max_height(190.0).stick_to_bottom(true).show(ui, |ui| {
                crate::scroll::inside(ui);
                ui.set_width(ui.available_width());
                let color = if job.done == Some(false) { Color32::from_rgb(255, 170, 160) } else { theme::GREEN };
                ui.label(RichText::new(job.log.trim_end()).font(theme::mono(10.5)).color(color));
            });
        });
}

/// Why a chip does what it does, said to someone who has it on the bench.
fn state_words(view: Option<&ChipView>, what: &str) -> (String, Color32) {
    let Some(view) = view else {
        return ("The circuit is not running.".to_owned(), theme::TEXT_DIM);
    };
    if let Some(fault) = &view.fault {
        return (fault.clone(), theme::RED);
    }
    match view.state {
        ChipState::Running => (
            format!("Running its program, at {}.", kislap_sim::format_si(view.hertz, "Hz")),
            theme::GREEN,
        ),
        ChipState::Blank => (format!("It has power and nothing to run: a new {what} is empty. It needs a programmer."), theme::GOLD),
        ChipState::Reset => ("Held in reset: its reset leg is low.".to_owned(), theme::ORANGE),
        ChipState::Programming => ("In the programmer's hands: it has stopped, and listens.".to_owned(), theme::BLUE),
        ChipState::NoSupply => ("It has no supply: nothing between its supply leg and its ground leg.".to_owned(), theme::ORANGE),
        ChipState::NoClock => ("It has no clock.".to_owned(), theme::ORANGE),
    }
}

impl App {
    /// The board a chip's programming wires go to, by the net its clock pin is on; failing
    /// that, the first board there is.
    fn programmer_board(&self, chip: usize) -> Option<usize> {
        let link = self.netlist.chips.get(chip)?;
        let clock = link.nodes[6];
        let place = BOARD_PINS.iter().position(|pin| *pin == Some(13))?;
        self.netlist
            .boards
            .iter()
            .position(|board| board.nodes[place] == clock)
            .or(if self.netlist.boards.is_empty() { None } else { Some(0) })
    }

    /// Whether a capacitor of a microfarad or more sits between two nodes of the circuit.
    fn capacitor_between(&self, a: usize, b: usize) -> bool {
        self.doc.parts.iter().any(|part| {
            let PartKind::Capacitor { farads, .. } = part.kind else {
                return false;
            };
            let nodes: Vec<Option<usize>> = part
                .pin_positions()
                .iter()
                .map(|pin| self.netlist.point_net.get(pin).and_then(|net| self.netlist.net_node.get(*net)).copied())
                .collect();
            farads >= 0.9e-6 && (nodes == [Some(a), Some(b)] || nodes == [Some(b), Some(a)])
        })
    }

    /// What is shown for an ATtiny85: what it is doing, the sketch that waits for it, and
    /// the Arduino IDE's way of getting that sketch into it.
    pub(crate) fn tiny_panel(&mut self, ui: &mut Ui, id: PartId, sketch: &Firmware, fuses: [u8; 3]) {
        let view = self.chip_view(id).cloned();
        let chip = self.chip_index(id);
        let (words, color) = state_words(view.as_ref(), "ATtiny85");
        ui.label(RichText::new(words).font(theme::medium(12.5)).color(color));
        if view.as_ref().is_some_and(|view| view.state == ChipState::Running && view.hertz < 2e6) {
            faint(
                ui,
                "1 MHz is how it comes from the shop. A sketch made for 8 MHz runs eight times too slowly until Burn Bootloader has set its fuses.",
            );
        }

        // As the Tools menu of the Arduino IDE has it: what is sent, through what, and the
        // two things there are to press.
        section_with(ui, Some(Icon::Link), "Upload");
        let known = firmware::sketch(&sketch.name).filter(|_| sketch.hex.is_none());
        let board = chip.and_then(|chip| self.programmer_board(chip));
        let board_name = board
            .and_then(|board| self.netlist.boards.get(board))
            .and_then(|link| self.doc.part(link.part))
            .map(|part| part.name.clone());
        let runs_isp = board
            .and_then(|board| self.netlist.boards.get(board))
            .and_then(|link| self.doc.part(link.part))
            .is_some_and(|part| matches!(&part.kind, PartKind::Board { firmware, .. } if firmware.name == "isp" && firmware.hex.is_none()));
        let mut wired = Vec::new();
        let mut guarded = false;
        if let (Some(chip), Some(board)) = (chip.and_then(|chip| self.netlist.chips.get(chip)), board.and_then(|board| self.netlist.boards.get(board))) {
            let pin = |number: u8| BOARD_PINS.iter().position(|pin| *pin == Some(number)).map(|place| board.nodes[place]);
            for (words, from, to) in [
                ("Pin 10 to leg 1, its reset", pin(10), chip.nodes[0]),
                ("Pin 11 to leg 5: data to the chip (MOSI)", pin(11), chip.nodes[4]),
                ("Pin 12 to leg 6: data from the chip (MISO)", pin(12), chip.nodes[5]),
                ("Pin 13 to leg 7: the clock (SCK)", pin(13), chip.nodes[6]),
                ("5V to leg 8", Some(board.nodes[BOARD_5V]), chip.nodes[TINY_VCC]),
                ("GND to leg 4", Some(board.nodes[BOARD_GND]), chip.nodes[TINY_GND]),
            ] {
                wired.push((words, from == Some(to)));
            }
            guarded = self.capacitor_between(board.nodes[BOARD_RST], board.nodes[BOARD_GND]);
        }
        let mut chosen = None;
        let mut write = false;
        let mut burn = false;
        let mut upload = false;
        card(ui, "Through an Arduino as ISP", |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(RichText::new("Sketch").color(theme::TEXT_DIM));
                egui::ComboBox::from_id_salt("tiny sketch")
                    .selected_text(known.map_or(sketch.name.as_str(), |sketch| sketch.title))
                    .width(104.0)
                    .show_ui(ui, |ui| {
                        for each in firmware::TINY_SKETCHES {
                            let current = known.is_some_and(|known| known.name == each.name);
                            if ui.selectable_label(current, each.title).on_hover_text(each.says).clicked() && !current {
                                chosen = Some(Firmware::built_in(each.name));
                            }
                        }
                    });
                let response = press(ui, "Write one", false).on_hover_text("Open the sketch, change it, and compile it for this chip.");
                self.spot_in(ui, "write", response.rect);
                write = response.clicked();
            });
            faint(ui, known.map_or("A sketch written here and compiled for the ATtiny85.", |sketch| sketch.says));
            ui.add_space(2.0);
            match &board_name {
                None => faint(ui, "Put an Arduino Nano on the canvas and give it the ArduinoISP sketch: it is the programmer."),
                Some(name) => {
                    check(ui, runs_isp, &format!("{name} runs the ArduinoISP sketch"));
                    for (words, done) in &wired {
                        check(ui, *done, words);
                    }
                    check(ui, guarded, &format!("10 µF from RST of {name} to ground"));
                }
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                ui.add_enabled_ui(board.is_some() && self.is_live(), |ui| {
                    let response = press(ui, "Upload", true).on_hover_text(
                        "Sketch > Upload Using Programmer: the sketch goes to the board over its serial port, and from the board into the chip, a bit at a time.",
                    );
                    self.spot_in(ui, "upload", response.rect);
                    upload = response.clicked();
                    let response = press(ui, "Burn bootloader", false).on_hover_text(
                        "Tools > Burn Bootloader. An ATtiny85 has no boot loader: this only sets its fuses, so that it runs at 8 MHz. Once for every new chip.",
                    );
                    self.spot_in(ui, "burn", response.rect);
                    burn = response.clicked();
                });
            });
            faint(
                ui,
                format!(
                    "Board: ATtiny85. Clock: internal 8 MHz. Fuses now: 0x{:02X}, 0x{:02X}, 0x{:02X}.",
                    fuses[0], fuses[1], fuses[2]
                ),
            );
        });
        if let Some(firmware) = chosen {
            self.checkpoint();
            if let Some(PartKind::Tiny { sketch, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *sketch = firmware;
            }
        }
        if write {
            self.open_ide(id);
        }
        if let Some(board) = board {
            if burn {
                self.sim.send(Command::Upload {
                    board,
                    job: stk500::Job::Fuses([0xE2, 0xDF, 0xFF]),
                });
                self.sound(Sound::Tick);
            }
            if upload {
                match firmware::hex_of(sketch).ok_or_else(|| "There is no sketch to send.".to_owned()).and_then(stk500::image_of) {
                    Ok(image) => {
                        self.sim.send(Command::Upload {
                            board,
                            job: stk500::Job::Program(image),
                        });
                        self.sound(Sound::Tick);
                    }
                    Err(error) => self.toast(&error, theme::RED),
                }
            }
            if let Some(job) = self.snap.boards.get(board).and_then(|view| view.upload.as_ref()).filter(|_| self.sim_live()).cloned() {
                ui.add_space(4.0);
                let said = ui.scope(|ui| job_box(ui, &job, "avrdude")).response.rect;
                self.spot_in(ui, "log", said);
            }
        }

        if let Some(view) = &view {
            section_with(ui, Some(Icon::Pulse), "Its legs");
            let Some(link) = chip.and_then(|chip| self.netlist.chips.get(chip)) else {
                return;
            };
            let ground = self.snap.nodes.get(link.nodes[TINY_GND]).copied().unwrap_or(0.0);
            let rows: Vec<(String, u8, f64)> = PINS_TINY
                .iter()
                .enumerate()
                .map(|(place, pin)| {
                    let volts = self.snap.nodes.get(link.nodes[place]).copied().unwrap_or(0.0) - ground;
                    (format!("{}  {}", place + 1, pin.name), view.drives.get(place).copied().unwrap_or(0), volts)
                })
                .collect();
            leg_table(ui, &rows, 4);
            faint(ui, "To a sketch, PB0 to PB4 are pins 0 to 4. Leg 1 is its reset.");
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "Six wires and a capacitor", |ui| {
            note(
                ui,
                "With its reset leg held low, an ATtiny85 stops and three of its legs become a serial port: a clock, data in and data out. Whatever holds the other end can read and write its memory. An Arduino that runs the ArduinoISP sketch is such a thing.",
            );
            faint(ui, "The capacitor is on the Arduino, not on the chip: it keeps the Arduino from being reset when the upload opens its port.");
        });
        card(ui, "Fuses: why a new chip is slow", |ui| {
            formula(ui, vec![t("f ="), frac(vec![t("8 MHz")], vec![t("8")]), t("= 1 MHz")]);
            note(
                ui,
                "Three bytes that no sketch can change say where the clock comes from. As it is sold, the chip divides its own 8 MHz by eight. Burn Bootloader writes the low fuse as 0xE2, and the division is gone.",
            );
        });
        card(ui, "Eight legs, five for you", |ui| {
            note(
                ui,
                "Two legs are the supply and one is reset. The other five do everything: on and off, a voltage measured on legs 2, 3 and 7, pulses for dimming on legs 5, 6 and 3. It needs no crystal and runs from 2.7 V to 5.5 V: a coin cell will do.",
            );
        });
    }

    /// What is shown for a PIC: what it is doing, what is in it, and its legs.
    pub(crate) fn pic_panel(&mut self, ui: &mut Ui, id: PartId, model: PicModel, flash: Option<&str>) {
        let view = self.chip_view(id).cloned();
        let chip = self.chip_index(id);
        let link = chip.and_then(|chip| self.netlist.chips.get(chip)).cloned();
        let (mut words, color) = state_words(view.as_ref(), model.name());
        let image = flash.and_then(|hex| kislap_pic::Image::parse(hex, model.kind()).ok());
        let config = image.as_ref().and_then(|image| image.config).unwrap_or(kislap_pic::BLANK);
        if view.as_ref().is_some_and(|view| view.state == ChipState::NoClock) {
            let (first, second) = match model {
                PicModel::P16F877A => (13, 14),
                PicModel::P16F84A => (16, 15),
            };
            words = if config & 3 == 3 {
                "It is set to make its clock with a resistor and a capacitor, which Kislap does not do. Set the oscillator to HS or XT and give it a crystal.".to_owned()
            } else {
                format!("It has no clock: it is set to run from a crystal, and there is none between legs {first} and {second}.")
            };
        }
        if view.as_ref().is_some_and(|view| view.state == ChipState::Reset) {
            words = "Held in reset: MCLR is not held high. It needs a resistor of 10 kΩ from MCLR to the supply.".to_owned();
        }
        // A chip is programmed in the socket of a seat, out of its circuit, and then put back.
        let seat = self.doc.seat_of(id).map(|(seat, ..)| (seat.id, seat.name.clone()));
        let seats = self.seats();
        let mut color = color;
        if let Some((_, seat_name)) = &seat {
            if !view.as_ref().is_some_and(|view| view.state == ChipState::Programming) {
                words = format!("In the socket of {seat_name}, out of its circuit. When the programmer has written to it, put it back.");
                color = theme::BLUE;
            }
        }
        let mut put: Option<(PartId, Option<PartId>)> = None;
        card(ui, "Right now", |ui| {
            ui.label(RichText::new(words).font(theme::body(12.5)).color(color));
            match (&seat, seats.first()) {
                (Some((seat_id, _)), _) => {
                    ui.add_space(4.0);
                    let response = press(ui, "Put it back in its circuit", true);
                    self.spot_in(ui, "socket", response.rect);
                    if response.clicked() {
                        put = Some((*seat_id, None));
                    }
                }
                (None, Some(_)) => {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (index, (seat_id, seat_name)) in seats.iter().enumerate() {
                            let response = press(ui, &format!("Put it in the socket of {seat_name}"), index == 0 && flash.is_none());
                            if index == 0 {
                                self.spot_in(ui, "socket", response.rect);
                            }
                            if response.clicked() {
                                put = Some((*seat_id, Some(id)));
                            }
                        }
                    });
                }
                (None, None) => {}
            }
        });
        if let Some((seat_id, chip)) = put {
            self.seat_put(seat_id, chip);
        }

        section_with(ui, Some(Icon::Chip), "What is in it");
        card(ui, if image.is_some() { "A program" } else { "Nothing yet" }, |ui| match &image {
            Some(image) => {
                note(
                    ui,
                    format!(
                        "{} of its {} words of program memory are used. Configuration word 0x{config:04X}:",
                        image.program.len(),
                        model.kind().words()
                    ),
                );
                egui::Grid::new("config").num_columns(2).spacing([10.0, 2.0]).show(ui, |ui| {
                    for (label, value) in kislap_pic::describe_config(config, model.kind()) {
                        ui.label(RichText::new(label).font(theme::body(11.5)).color(theme::TEXT_DIM));
                        // What a bit is set to can be a sentence, "RC: a resistor and a
                        // capacitor": it goes on to a second line inside the panel.
                        ui.add(egui::Label::new(RichText::new(value).font(theme::body(11.5)).color(theme::TEXT)).wrap());
                        ui.end_row();
                    }
                });
            }
            None => {
                note(
                    ui,
                    "A new chip holds nothing. A programmer writes a program into it: in the socket of a programming seat with a PICkit 3 plugged into it, or where it sits, over five wires.",
                );
            }
        });

        if let (Some(view), Some(link)) = (&view, &link) {
            section_with(ui, Some(Icon::Pulse), "Its legs");
            let legs = model.kind().legs();
            let ground_place = legs.iter().position(|(leg, _)| *leg == kislap_pic::Leg::Ground).unwrap_or(0);
            let ground = self.snap.nodes.get(link.nodes[ground_place]).copied().unwrap_or(0.0);
            let rows: Vec<(String, u8, f64)> = legs
                .iter()
                .enumerate()
                .map(|(place, (_, name))| {
                    let volts = self.snap.nodes.get(link.nodes[place]).copied().unwrap_or(0.0) - ground;
                    // A leg with nothing on it has no voltage of its own to show.
                    let volts = if link.wired[place] { volts } else { f64::NAN };
                    (format!("{:>2}  {name}", place + 1), view.drives.get(place).copied().unwrap_or(0), volts)
                })
                .collect();
            leg_table(ui, &rows, legs.len() / 2);
            if !view.serial.is_empty() {
                section_with(ui, Some(Icon::Chart), "What it says");
                // A window of one height that stays at the newest line: written out in
                // full, it would grow down the panel for as long as the program prints.
                Frame::new()
                    .fill(theme::CANVAS)
                    .corner_radius(8.0)
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .id_salt("what the chip says")
                            .max_height(118.0)
                            .auto_shrink([false, false])
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                crate::scroll::inside(ui);
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(view.serial.trim_end()).font(theme::mono(11.5)).color(theme::GREEN));
                            });
                    });
            }
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "What it needs before it runs", |ui| {
            note(
                ui,
                "Four things, and it does nothing until it has all of them: 5 V on its supply legs and ground on its ground legs; MCLR held high through 10 kΩ; a crystal between its two clock legs, with 22 pF from each of them to ground; and a program.",
            );
        });
        card(ui, "A port and its direction", |ui| {
            formula(ui, vec![t("TRISB = 0x00;   PORTB = 0xFF;")]);
            note(
                ui,
                "Every port has two registers. TRIS says which way each pin goes: a 0 makes it an Output, a 1 an Input. PORT is what the outputs are set to, and what the inputs read. Port A of the large chip measures voltages unless ADCON1 = 0x06 makes it digital.",
            );
        });
        card(ui, "Time, from the crystal", |ui| {
            formula(ui, vec![sub("t", "instruction"), t("="), frac(vec![t("4")], vec![sub("f", "crystal")])]);
            let hertz = link.as_ref().and_then(|link| link.home_crystal);
            note(
                ui,
                match hertz {
                    Some(hertz) => format!(
                        "An instruction takes four beats of the crystal: with {} that is {}. Delay_ms counts instructions, so a program built for one crystal keeps wrong time on another.",
                        kislap_sim::format_si(hertz, "Hz"),
                        kislap_sim::format_si(4.0 / hertz, "s")
                    ),
                    None => "An instruction takes four beats of the crystal: 0.2 µs at 20 MHz. Delay_ms counts instructions, so a program built for one crystal keeps wrong time on another.".to_owned(),
                },
            );
        });
        let legs = model.programming_legs();
        card(ui, "Where the programmer goes", |ui| {
            for (wire, to) in legs {
                let to: Vec<String> = to.iter().map(|leg| leg.to_string()).collect();
                faint(ui, format!("{wire}  →  leg {}", to.join(" and ")));
            }
            note(ui, "These are different legs on a chip with a different number of legs: look them up for the chip in hand.");
        });
    }

    /// The PIC that a programmer's wires reach: the one its high-voltage wire is on, or
    /// failing that the first there is.
    pub(crate) fn programmed_chip(&self, programmer: usize) -> Option<usize> {
        let link = self.netlist.chips.get(programmer)?;
        let high = link.nodes[0];
        let pics = || self.netlist.chips.iter().enumerate().filter(|(_, chip)| matches!(chip.kind, ChipKind::Pic(_)));
        pics()
            .find(|(_, chip)| {
                let ChipKind::Pic(model) = chip.kind else {
                    return false;
                };
                model.programming_legs()[0].1.iter().any(|leg| chip.nodes[*leg as usize - 1] == high)
            })
            .or_else(|| pics().next())
            .map(|(index, _)| index)
    }

    /// What is shown for a mikroProg: mikroProg Suite, in small.
    pub(crate) fn mikroprog_panel(&mut self, ui: &mut Ui, id: PartId, model: PicModel, program: &Firmware) {
        let Some(index) = self.chip_index(id) else {
            return;
        };
        let view = self.chip_view(id).cloned();
        let target = self.programmed_chip(index);
        let target_link = target.and_then(|chip| self.netlist.chips.get(chip)).cloned();
        let target_model = target_link.as_ref().and_then(|link| match link.kind {
            ChipKind::Pic(model) => Some(model),
            _ => None,
        });
        let hex = firmware::pic_hex_of(program);
        let image = hex.and_then(|hex| kislap_pic::Image::parse(hex, model.kind()).ok());
        let wrong_chip = hex.is_some() && image.is_none();

        let mut chosen_model = None;
        let mut chosen_program = None;
        let mut task: Option<icsp::Task> = None;
        let mut write_code = false;
        let mut load = false;
        section_with(ui, Some(Icon::Chip), crate::doc::ProgTool::MikroProg.software());
        card(ui, "The chip", |ui| {
            egui::Grid::new("mcu").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                ui.label(RichText::new("MCU family").color(theme::TEXT_DIM));
                ui.label(RichText::new("PIC16F").font(theme::medium(12.5)));
                ui.end_row();
                ui.label(RichText::new("MCU").color(theme::TEXT_DIM));
                egui::ComboBox::from_id_salt("mcu name").selected_text(model.name()).width(132.0).show_ui(ui, |ui| {
                    for each in PicModel::ALL {
                        if ui.selectable_label(each == model, each.name()).clicked() && each != model {
                            chosen_model = Some(each);
                        }
                    }
                });
                ui.end_row();
            });
            ui.add_space(2.0);
            ui.add_enabled_ui(self.is_live(), |ui| {
                if press(ui, "Detect MCU", false)
                    .on_hover_text("Asks the chip for the number it carries. The PIC16F877A has one; a chip as old as the PIC16F84A must be chosen by hand.")
                    .clicked()
                {
                    task = Some(icsp::Task::Detect);
                }
            });
            if let Some((found, _)) = view.as_ref().and_then(|view| view.found) {
                let known = PicModel::ALL.into_iter().find(|each| each.kind().device_id() == found & 0x3FE0);
                match known {
                    Some(known) if known != model => faint(
                        ui,
                        format!("The chip on the wires says it is a {}. Set the MCU to that.", known.name()),
                    ),
                    Some(known) => faint(ui, format!("The chip on the wires says it is a {}.", known.name())),
                    None => {}
                }
            }
        });

        card(ui, "The program", |ui| {
            let built_in = firmware::pic_program(&program.name).filter(|_| program.hex.is_none());
            ui.horizontal(|ui| {
                ui.label(RichText::new("HEX file").color(theme::TEXT_DIM));
                egui::ComboBox::from_id_salt("hex")
                    .selected_text(if program.name.is_empty() { "none" } else { program.name.as_str() })
                    .width(140.0)
                    .show_ui(ui, |ui| {
                        for each in firmware::PIC_PROGRAMS.iter().filter(|each| each.model == model) {
                            let current = built_in.is_some_and(|built_in| built_in.name == each.name);
                            if ui.selectable_label(current, each.name).on_hover_text(each.says).clicked() && !current {
                                chosen_program = Some(Firmware::built_in(each.name));
                            }
                        }
                    });
            });
            match (built_in, &image) {
                (Some(built_in), _) => note(ui, format!("{} Made for a crystal of {} MHz.", built_in.says, built_in.megahertz)),
                (None, Some(_)) => note(ui, "A program built here, or loaded from a file."),
                (None, None) if wrong_chip => {
                    ui.label(
                        RichText::new(format!("This HEX file is not for a {}: it does not fit.", model.name()))
                            .font(theme::body(12.5))
                            .color(theme::RED),
                    );
                }
                (None, None) => note(ui, "Nothing is loaded. Choose one of the programs, load a HEX file, or write one."),
            }
            if let Some(image) = &image {
                let config = image.config.unwrap_or(kislap_pic::BLANK);
                let bits: Vec<String> = kislap_pic::describe_config(config, model.kind())
                    .into_iter()
                    .map(|(label, value)| format!("{label}: {value}"))
                    .collect();
                ui.label(
                    RichText::new(format!("{} words. Configuration bits 0x{config:04X}.", image.program.len()))
                        .font(theme::body(12.0))
                        .color(theme::TEXT_DIM),
                )
                .on_hover_text(bits.join("\n"));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                load = press(ui, "Load HEX", false).on_hover_text("A program compiled by mikroC, MPLAB or anything else for this chip.").clicked();
                let response = press(ui, "Write code", false).on_hover_text("Write a program in mikroC and build it here.");
                self.spot_in(ui, "write", response.rect);
                write_code = response.clicked();
            });
        });

        ui.add_enabled_ui(self.is_live() && view.as_ref().is_none_or(|view| view.state != ChipState::Programming), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                let response = press(ui, "Write", true).on_hover_text("Erases the chip, writes the program and its configuration bits, and reads them back.");
                self.spot_in(ui, "program", response.rect);
                if response.clicked() {
                    match &image {
                        Some(image) => task = Some(icsp::Task::Write(image.clone())),
                        None => self.toast("There is no program loaded to write.", theme::RED),
                    }
                }
                if press(ui, "Verify", false).on_hover_text("Reads the chip and compares it with the program loaded here.").clicked() {
                    if let Some(image) = &image {
                        task = Some(icsp::Task::Verify(image.clone()));
                    }
                }
                if press(ui, "Read", false).on_hover_text("Reads what is in the chip.").clicked() {
                    task = Some(icsp::Task::Read);
                }
                if press(ui, "Erase", false).on_hover_text("Wipes the chip: every bit back to one.").clicked() {
                    task = Some(icsp::Task::Erase);
                }
            });
        });
        if let Some(job) = view.as_ref().and_then(|view| view.job.as_ref()) {
            ui.add_space(4.0);
            let said = ui.scope(|ui| job_box(ui, job, "mikroprog")).response.rect;
            self.spot_in(ui, "log", said);
        }
        if let Some(read) = view.as_ref().and_then(|view| view.read.as_ref()) {
            if press(ui, "Save what was read as a HEX file", false).clicked() {
                if let Some(path) = crate::outside::save_file(rfd::FileDialog::new().set_file_name("read.hex").add_filter("HEX", &["hex"])) {
                    if let Err(error) = std::fs::write(&path, read.as_str()) {
                        self.toast(&format!("Could not save the file: {error}."), theme::RED);
                    }
                }
            }
        }

        // The five wires: where each must go on this chip, and whether it does.
        let programmer = self.netlist.chips.get(index).cloned();
        let mut all_wired = false;
        card(ui, "The five wires", |ui| {
            match (&programmer, &target_link, target_model) {
                (Some(programmer), Some(chip), Some(on_bench)) => {
                    let chip_name = self.doc.part(chip.part).map_or(String::new(), |part| part.name.clone());
                    faint(ui, format!("To {chip_name}, a {}:", on_bench.name()));
                    all_wired = true;
                    for (place, (wire, legs)) in on_bench.programming_legs().into_iter().enumerate() {
                        // The wires of the programmer are in the order VPP, VDD, GND, PGD, PGC.
                        let node = programmer.nodes[place];
                        let reaches = legs.iter().any(|leg| chip.nodes[*leg as usize - 1] == node) && programmer.wired[place];
                        all_wired &= reaches;
                        let to: Vec<String> = legs.iter().map(|leg| leg.to_string()).collect();
                        let what = match wire {
                            "VPP" => "MCLR",
                            "VDD" => "the supply",
                            "GND" => "ground",
                            "PGD" => "RB7, the data",
                            _ => "RB6, the clock",
                        };
                        check(ui, reaches, &format!("{wire} to leg {} ({what})", to.join(" or ")));
                    }
                    if on_bench != model {
                        ui.label(
                            RichText::new(format!("The MCU above is set to {}, and this is a {}.", model.name(), on_bench.name()))
                                .font(theme::body(12.0))
                                .color(theme::ORANGE),
                        );
                    }
                }
                _ => {
                    faint(ui, format!("There is no PIC on the canvas yet. On a {} the wires go:", model.name()));
                    for (wire, legs) in model.programming_legs() {
                        let to: Vec<String> = legs.iter().map(|leg| leg.to_string()).collect();
                        faint(ui, format!("{wire}  →  leg {}", to.join(" and ")));
                    }
                }
            }
        });
        let _ = all_wired;

        if let Some(new_model) = chosen_model {
            self.checkpoint();
            if let Some(PartKind::Programmer { model, program, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *model = new_model;
                // A program for the other chip does not fit this one.
                let first = firmware::PIC_PROGRAMS.iter().find(|each| each.model == new_model);
                *program = Firmware::built_in(first.map_or("", |each| each.name));
            }
        }
        if let Some(new_program) = chosen_program {
            self.checkpoint();
            if let Some(PartKind::Programmer { program, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *program = new_program;
            }
        }
        if load {
            if let Some(path) = crate::outside::pick_file(rfd::FileDialog::new().set_title("A HEX file for the chip").add_filter("HEX", &["hex"])) {
                match std::fs::read_to_string(&path).map_err(|error| error.to_string()).and_then(|hex| {
                    kislap_pic::Image::parse(&hex, model.kind())?;
                    Ok(hex)
                }) {
                    Ok(hex) => {
                        self.checkpoint();
                        let name = path.file_stem().map_or_else(|| "program".to_owned(), |stem| stem.to_string_lossy().into_owned());
                        if let Some(PartKind::Programmer { program, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                            *program = Firmware {
                                name,
                                hex: Some(hex),
                                source: None,
                                files: Vec::new(),
                            };
                        }
                    }
                    Err(error) => self.toast(&format!("That file cannot be used: {error}."), theme::RED),
                }
            }
        }
        if write_code {
            self.open_ide(id);
        }
        if let Some(task) = task {
            self.sim.send(Command::Program {
                chip: index,
                task: (model.kind(), task),
            });
            self.sound(Sound::Tick);
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "Three wires do the writing", |ui| {
            note(
                ui,
                "The programmer raises MCLR to 13 V. At that the chip stops and listens on RB6 and RB7: RB6 is a clock, RB7 the data. Six bits say what is to be done, sixteen more carry a word in or out. After \"begin programming\" the chip needs 4 ms to write a word.",
            );
        });
        card(ui, "From the code to the chip", |ui| {
            note(
                ui,
                "mikroC PRO for PIC turns the program into a HEX file: the words of the program, and one word of configuration bits that says how the chip is to run. mikroProg Suite sends that file to the programmer, and the programmer writes it. Then it reads everything back and compares.",
            );
        });
    }
}

/// The legs of a chip in two columns, as they are on its two sides: what each does, and the
/// voltage on it.
fn leg_table(ui: &mut Ui, rows: &[(String, u8, f64)], per_side: usize) {
    let row_height = 16.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), per_side as f32 * row_height + 4.0), Sense::hover());
    let painter = ui.painter();
    let half = 0.5 * rect.width();
    for (index, (name, drive, volts)) in rows.iter().enumerate() {
        // Down the left, and up the right: as the legs are numbered round the case.
        let (column, row) = if index < per_side { (0.0, index) } else { (half, rows.len() - 1 - index) };
        let cell = Rect::from_min_size(Pos2::new(rect.left() + column, rect.top() + row as f32 * row_height), egui::vec2(half - 4.0, row_height));
        painter.text(Pos2::new(cell.left(), cell.center().y), Align2::LEFT_CENTER, name, theme::mono_medium(11.0), theme::TEXT);
        let dot = Pos2::new(cell.left() + 64.0, cell.center().y);
        let (color, does) = match drive {
            3 => (theme::GOLD, "drives high"),
            2 => (Color32::from_rgb(110, 140, 190), "drives low"),
            1 => (theme::BLUE, "listens, pulled up"),
            _ => (theme::TEXT_FAINT, "listens"),
        };
        if *drive >= 2 {
            painter.circle_filled(dot, 3.4, color);
        } else {
            painter.circle_stroke(dot, 3.2, Stroke::new(1.2, color));
            if *drive == 1 {
                painter.circle_filled(dot, 1.4, color);
            }
        }
        if volts.is_finite() {
            let shown = if volts.abs() < 0.005 { 0.0 } else { *volts };
            painter.text(
                Pos2::new(cell.left() + 74.0, cell.center().y),
                Align2::LEFT_CENTER,
                format!("{shown:.2} V"),
                theme::mono(11.0),
                if *drive >= 2 { Color32::WHITE } else { theme::TEXT_DIM },
            );
        }
        ui.interact(cell, ui.id().with(("leg", index)), Sense::hover())
            .on_hover_text(format!("Leg {} {does}.", name.trim()));
    }
}
