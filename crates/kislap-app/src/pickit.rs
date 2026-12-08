//! The PICkit 3 and the seat it plugs into, as they are used on a bench: MPLAB IPE in
//! small, and the lever socket and the jumpers of the seat.
//!
//! The seat is the board that is sold with the PICkit 3 as its "universal programmer seat".
//! Its own instructions give the settings used here: a chip with 28 or 40 legs sits at the
//! mark at the lever with the cap of J1 on 3; a chip with 8, 14, 18 or 20 legs sits at the
//! second mark with J1 on 2; J2 to J7 stay on 2-3 for all of them. How the board is wired
//! inside is worked out from that, and from where those chips have their programming legs.

use crate::app::App;
use crate::chips::{check, job_box, press};
use crate::doc::{seat_setting, Firmware, PartId, PartKind, PicModel, ProgTool, SEAT_ROW_LARGE, SEAT_ROW_SMALL};
use crate::firmware;
use crate::icons::Icon;
use crate::inspector::{card, faint, note, section_with};
use crate::live::{ChipState, Command, ProgTrouble};
use crate::netlist::ChipKind;
use crate::sound::Sound;
use crate::theme;
use egui::{RichText, Ui};
use kislap_pic::icsp;

/// What was chosen in the card of the program, to be done once the card is drawn.
#[derive(Default)]
pub(crate) struct Choices {
    pub model: Option<PicModel>,
    pub program: Option<Firmware>,
    pub load: bool,
    pub write_code: bool,
}

/// What the mark of the seat for a row is called.
fn mark_name(row: u8) -> &'static str {
    if row == SEAT_ROW_LARGE {
        "28/40P"
    } else {
        "8/14/18/20P"
    }
}

impl App {
    /// The seat a programmer is plugged into, or wired to: the one whose pins are on the
    /// nets of the programmer's own, the first five of them.
    pub(crate) fn seat_of_programmer(&self, programmer: usize) -> Option<PartId> {
        let link = self.netlist.chips.get(programmer)?;
        self.doc
            .parts
            .iter()
            .find(|part| {
                matches!(part.kind, PartKind::Seat { .. })
                    && (0..5).all(|pin| self.netlist.point_net.get(&part.pin_pos(pin)).copied() == Some(link.nets[pin]))
            })
            .map(|part| part.id)
    }

    /// Every seat of the circuit, with its name.
    pub(crate) fn seats(&self) -> Vec<(PartId, String)> {
        self.doc
            .parts
            .iter()
            .filter(|part| matches!(part.kind, PartKind::Seat { .. }))
            .map(|part| (part.id, part.name.clone()))
            .collect()
    }

    /// Puts a chip of the circuit into the socket of a seat, or empties the socket.
    pub(crate) fn seat_put(&mut self, seat: PartId, chip: Option<PartId>) {
        self.checkpoint();
        if self.doc.seat_chip(seat, chip) {
            self.sound(Sound::Place);
            self.rebuild(true);
        }
    }

    /// Does what was chosen in the card of a programmer's program.
    pub(crate) fn apply_choices(&mut self, id: PartId, model: PicModel, choices: Choices) {
        if let Some(new_model) = choices.model {
            self.checkpoint();
            if let Some(PartKind::Programmer { model, program, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *model = new_model;
                // A program for the other chip does not fit this one.
                let first = firmware::PIC_PROGRAMS.iter().find(|each| each.model == new_model);
                *program = Firmware::built_in(first.map_or("", |each| each.name));
            }
        }
        if let Some(new_program) = choices.program {
            self.checkpoint();
            if let Some(PartKind::Programmer { program, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *program = new_program;
            }
        }
        if choices.load {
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
        if choices.write_code {
            self.open_ide(id);
        }
    }

    /// What is shown for a PIC programmer: which one it is, and the program on the computer
    /// that works it.
    pub(crate) fn programmer_panel(&mut self, ui: &mut Ui, id: PartId, model: PicModel, program: &Firmware, tool: ProgTool, power: bool) {
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Programmer").color(theme::TEXT_DIM));
            for each in ProgTool::ALL {
                if ui.selectable_label(each == tool, RichText::new(each.name()).font(theme::medium(12.5))).clicked() && each != tool {
                    chosen = Some(each);
                }
            }
        });
        ui.add_space(4.0);
        if let Some(new_tool) = chosen {
            self.checkpoint();
            if let Some(PartKind::Programmer { tool, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *tool = new_tool;
            }
            self.rebuild(true);
            return;
        }
        match tool {
            ProgTool::MikroProg => self.mikroprog_panel(ui, id, model, program),
            ProgTool::Pickit3 => self.ipe_panel(ui, id, model, program, power),
        }
    }

    /// MPLAB IPE, in small: the device, the tool, the HEX file, and the five buttons.
    fn ipe_panel(&mut self, ui: &mut Ui, id: PartId, model: PicModel, program: &Firmware, power: bool) {
        let Some(index) = self.chip_index(id) else {
            return;
        };
        let view = self.chip_view(id).cloned();
        let seat = self.seat_of_programmer(index);
        let seat_part = seat.and_then(|seat| self.doc.part(seat)).cloned();
        let hex = firmware::pic_hex_of(program);
        let image = hex.and_then(|hex| kislap_pic::Image::parse(hex, model.kind()).ok());
        let wrong_chip = hex.is_some() && image.is_none();
        let busy = view.as_ref().is_some_and(|view| view.state == ChipState::Programming);

        let mut choices = Choices::default();
        let mut task: Option<icsp::Task> = None;
        let mut set_power = None;

        section_with(ui, Some(Icon::Chip), ProgTool::Pickit3.software());
        card(ui, "Device and tool", |ui| {
            egui::Grid::new("ipe device").num_columns(2).spacing([10.0, 5.0]).show(ui, |ui| {
                ui.label(RichText::new("Device").color(theme::TEXT_DIM));
                egui::ComboBox::from_id_salt("ipe device name").selected_text(model.name()).width(132.0).show_ui(ui, |ui| {
                    for each in PicModel::ALL {
                        if ui.selectable_label(each == model, each.name()).clicked() && each != model {
                            choices.model = Some(each);
                        }
                    }
                });
                ui.end_row();
                ui.label(RichText::new("Tool").color(theme::TEXT_DIM));
                ui.label(RichText::new("PICkit 3").font(theme::medium(12.5)));
                ui.end_row();
            });
            // Whether the PICkit gives the chip its supply. In the real program this is
            // tucked away, and forgetting it is the commonest reason nothing is found.
            let mut on = power;
            let response = ui
                .checkbox(&mut on, RichText::new("Power target circuit from tool, 5.0 V").font(theme::body(12.5)))
                .on_hover_text("A chip in the seat has no other supply: tick this. A circuit with its own 5 V needs it left unticked.");
            self.spot_in(ui, "power", response.rect);
            if on != power {
                set_power = Some(on);
            }
            faint(ui, "In MPLAB IPE: Settings, Advanced Mode (the password is microchip), Power.");
            ui.add_space(2.0);
            ui.add_enabled_ui(self.is_live() && !busy, |ui| {
                let response = press(ui, "Connect", false).on_hover_text("Takes hold of the PICkit, looks for the chip's supply, and asks the chip what it is.");
                self.spot_in(ui, "connect", response.rect);
                if response.clicked() {
                    task = Some(icsp::Task::Detect);
                }
            });
        });

        card(ui, "Hex file", |ui| {
            let rect = program_card(ui, model, program, image.as_ref(), wrong_chip, &mut choices);
            self.spot_in(ui, "write", rect);
        });

        ui.add_enabled_ui(self.is_live() && !busy, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                let response = press(ui, "Program", true).on_hover_text("Erases the chip, writes the HEX file and its configuration bits, and reads them back.");
                self.spot_in(ui, "program", response.rect);
                if response.clicked() {
                    match &image {
                        Some(image) => task = Some(icsp::Task::Write(image.clone())),
                        None => self.toast("There is no HEX file loaded to program.", theme::RED),
                    }
                }
                if press(ui, "Erase", false).on_hover_text("Wipes the chip: every bit back to one.").clicked() {
                    task = Some(icsp::Task::Erase);
                }
                if press(ui, "Read", false).on_hover_text("Reads what is in the chip.").clicked() {
                    task = Some(icsp::Task::Read);
                }
                if press(ui, "Verify", false).on_hover_text("Reads the chip and compares it with the HEX file.").clicked() {
                    if let Some(image) = &image {
                        task = Some(icsp::Task::Verify(image.clone()));
                    }
                }
                if press(ui, "Blank Check", false).on_hover_text("Reads the chip and says whether there is anything in it.").clicked() {
                    task = Some(icsp::Task::BlankCheck);
                }
            });
        });

        // What the program printed, and under it, when it failed, why, in plain words.
        let said = ui
            .scope(|ui| {
                if let Some(job) = view.as_ref().and_then(|view| view.job.as_ref()) {
                    ui.add_space(4.0);
                    job_box(ui, job, "ipe");
                }
                if let Some(words) = view.as_ref().and_then(|view| view.trouble).and_then(|trouble| self.explain_trouble(trouble, index, seat_part.as_ref(), model)) {
                    ui.add_space(2.0);
                    ui.label(RichText::new(words).font(theme::body(12.5)).color(theme::ORANGE));
                }
            })
            .response
            .rect;
        if said.height() > 8.0 {
            self.spot_in(ui, "log", said);
        }
        if let Some(read) = view.as_ref().and_then(|view| view.read.as_ref()) {
            if press(ui, "Export what was read as a HEX file", false).clicked() {
                if let Some(path) = crate::outside::save_file(rfd::FileDialog::new().set_file_name("read.hex").add_filter("HEX", &["hex"])) {
                    if let Err(error) = std::fs::write(&path, read.as_str()) {
                        self.toast(&format!("Could not save the file: {error}."), theme::RED);
                    }
                }
            }
        }

        // What must be so before Program can work.
        match &seat_part {
            Some(seat_part) => {
                let PartKind::Seat { chip, row, j1, straps } = seat_part.kind else {
                    return;
                };
                card(ui, "Before you press Program", |ui| {
                    check(ui, true, &format!("The PICkit 3 is plugged into {}", seat_part.name));
                    match chip {
                        Some((chip, in_socket)) => {
                            let name = self.doc.part(chip).map_or(String::new(), |part| part.name.clone());
                            let (want_row, want_j1) = seat_setting(in_socket.kind().legs().len());
                            check(ui, true, &format!("{name}, a {}, is in the socket", in_socket.name()));
                            check(ui, row == want_row, &format!("Its leg 1 at the {} mark", mark_name(want_row)));
                            check(ui, j1 == want_j1, &format!("The cap of J1 on {want_j1}"));
                            check(ui, straps == 0, "J2 to J7 on 2-3");
                            check(ui, in_socket == model, &format!("Device set to {}", in_socket.name()));
                        }
                        None => check(ui, false, "A chip in the socket"),
                    }
                    check(ui, power, "Power target circuit from tool");
                });
            }
            None => {
                let target = self.programmed_chip(index).and_then(|chip| self.netlist.chips.get(chip)).cloned();
                let programmer = self.netlist.chips.get(index).cloned();
                card(ui, "The five wires", |ui| match (&programmer, &target) {
                    (Some(programmer), Some(chip)) => {
                        let ChipKind::Pic(on_bench) = chip.kind else {
                            return;
                        };
                        let chip_name = self.doc.part(chip.part).map_or(String::new(), |part| part.name.clone());
                        faint(ui, format!("To {chip_name}, a {}, where it sits:", on_bench.name()));
                        for (place, (wire, legs)) in on_bench.programming_legs().into_iter().enumerate() {
                            let node = programmer.nodes[place];
                            let reaches = legs.iter().any(|leg| chip.nodes[*leg as usize - 1] == node) && programmer.wired[place];
                            let to: Vec<String> = legs.iter().map(|leg| leg.to_string()).collect();
                            let what = match wire {
                                "VPP" => "MCLR",
                                "VDD" => "the supply",
                                "GND" => "ground",
                                "PGD" => "RB7, the data",
                                _ => "RB6, the clock",
                            };
                            check(ui, reaches, &format!("Pin {} ({wire}) to leg {} ({what})", place + 1, to.join(" or ")));
                        }
                        check(ui, on_bench == model, &format!("Device set to {}", on_bench.name()));
                        let supplied = self.snap.nodes.get(programmer.nodes[1]).copied().unwrap_or(0.0)
                            - self.snap.nodes.get(programmer.nodes[crate::doc::PROG_GND]).copied().unwrap_or(0.0)
                            > 4.0;
                        check(ui, supplied, "5 V on the chip: its own, or from the tool");
                    }
                    _ => {
                        faint(ui, "Plug the PICkit 3 into a programming seat, or wire its pins to a PIC where it sits:");
                        for (place, (wire, legs)) in model.programming_legs().into_iter().enumerate() {
                            let to: Vec<String> = legs.iter().map(|leg| leg.to_string()).collect();
                            faint(ui, format!("pin {} ({wire})  →  leg {}", place + 1, to.join(" and ")));
                        }
                    }
                });
            }
        }

        self.apply_choices(id, model, choices);
        if let Some(on) = set_power {
            self.checkpoint();
            if let Some(PartKind::Programmer { power, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *power = on;
            }
            self.sound(Sound::Tick);
            self.rebuild(true);
        }
        if let Some(task) = task {
            self.sim.send(Command::Program {
                chip: index,
                task: (model.kind(), task),
            });
            self.sound(Sound::Tick);
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "Its six pins", |ui| {
            for (number, name, says) in [
                (1, "MCLR / VPP", "13 V while it programs: at the arrow"),
                (2, "VDD", "the chip's supply"),
                (3, "VSS", "ground"),
                (4, "PGD", "the data, to RB7"),
                (5, "PGC", "the clock, to RB6"),
                (6, "PGM", "not used: leave it free"),
            ] {
                // What a pin is for goes on to the next line where the card is too
                // narrow for it, as it is on a screen set to 125 per cent.
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{number}")).font(theme::mono_medium(11.5)).color(theme::GOLD));
                    ui.label(RichText::new(name).font(theme::medium(11.5)));
                    ui.label(RichText::new(says).font(theme::body(11.5)).color(theme::TEXT_DIM));
                });
            }
        });
        card(ui, "Three wires do the writing", |ui| {
            note(
                ui,
                "The PICkit raises MCLR to 13 V. At that the chip stops and listens on RB6 and RB7: RB6 is a clock, RB7 the data. Six bits say what is to be done, sixteen more carry a word in or out. After \"begin programming\" the chip needs 4 ms to write a word.",
            );
        });
        card(ui, "From the code to the chip", |ui| {
            note(
                ui,
                "mikroC PRO for PIC turns the program into a HEX file: the words of the program, and one word of configuration bits that says how the chip is to run. MPLAB IPE sends that file to the PICkit, and the PICkit writes it. Then it reads everything back and compares.",
            );
        });
    }

    /// Why a task of the PICkit failed, said to someone who has the thing on the bench.
    fn explain_trouble(&self, trouble: ProgTrouble, programmer: usize, seat: Option<&crate::doc::Part>, model: PicModel) -> Option<String> {
        let seated = seat.and_then(|seat| match seat.kind {
            PartKind::Seat { chip, row, j1, straps } => Some((seat.name.clone(), chip, row, j1, straps)),
            _ => None,
        });
        Some(match (trouble, seated) {
            (ProgTrouble::NoSupply, Some(_)) => {
                "The chip has no supply. In the seat only the PICkit can give it one: tick Power target circuit from tool.".to_owned()
            }
            (ProgTrouble::NoSupply, None) => {
                "The PICkit found no supply on its second pin. Give the circuit its 5 V, or tick Power target circuit from tool.".to_owned()
            }
            (ProgTrouble::NoAnswer, Some((name, None, ..))) => {
                format!("Nothing answered: the socket of {name} is empty. Select the chip, and put it in the socket.")
            }
            (ProgTrouble::NoAnswer, Some((name, Some((_, in_socket)), row, j1, straps))) => {
                let legs = in_socket.kind().legs().len();
                let (want_row, want_j1) = seat_setting(legs);
                if straps != 0 {
                    format!("Nothing answered. One of J2 to J7 on {name} is not on 2-3: the board is set for one of the odd chips. Put them all back on 2-3.")
                } else if row != want_row {
                    format!(
                        "Nothing answered. A chip with {legs} legs goes to the {} mark of the socket, and this one sits at the {} mark: the wires of the seat miss its legs.",
                        mark_name(want_row),
                        mark_name(row)
                    )
                } else if j1 != want_j1 {
                    format!(
                        "Nothing answered. The cap of J1 is on {j1}, which sends the 13 V to another pin of the socket. For a chip with {legs} legs it belongs on {want_j1}."
                    )
                } else {
                    "Nothing answered. Is the PICkit plugged into the seat the right way round, its arrow at VPP?".to_owned()
                }
            }
            (ProgTrouble::NoAnswer, None) => {
                let _ = programmer;
                "Nothing answered. One of the five wires does not reach its leg: the list below shows which.".to_owned()
            }
            (ProgTrouble::OtherChip(kind), _) => format!(
                "A chip answered, and it is a {}. The device above is set to {}: set it to the chip that is there.",
                kind.name(),
                model.name()
            ),
            (ProgTrouble::Mismatch, _) => {
                "What was read back is not what was written. A wire that is loose, or a chip that has lost its supply on the way, does this.".to_owned()
            }
        })
    }

    /// What is shown for the seat: its socket, its jumpers, and the table printed on it.
    pub(crate) fn seat_panel(&mut self, ui: &mut Ui, id: PartId, chip: Option<(PartId, PicModel)>, row: u8, j1: u8, straps: u8) {
        let name = self.doc.part(id).map_or(String::new(), |part| part.name.clone());
        let pics: Vec<(PartId, String, PicModel)> = self
            .doc
            .parts
            .iter()
            .filter_map(|part| match part.kind {
                PartKind::Pic { model, .. } => Some((part.id, part.name.clone(), model)),
                _ => None,
            })
            .collect();
        let mut put: Option<Option<PartId>> = None;
        let mut new_row = None;
        let mut new_j1 = None;
        let mut new_straps = None;

        section_with(ui, Some(Icon::Chip), "The socket");
        card(ui, if chip.is_some() { "A chip is in it" } else { "It is empty" }, |ui| {
            match chip {
                Some((held, model)) => {
                    let held_name = pics.iter().find(|(other, ..)| *other == held).map_or(String::new(), |(_, name, _)| name.clone());
                    note(ui, format!("{held_name}, a {} with {} legs, out of its circuit while it is here.", model.name(), model.kind().legs().len()));
                    let response = press(ui, "Take it out, back to its circuit", false);
                    self.spot_in(ui, "seat", response.rect);
                    if response.clicked() {
                        put = Some(None);
                    }
                }
                None if pics.is_empty() => note(ui, "There is no PIC on the canvas to put in. Place one first: it is under Boards and modules."),
                None => {
                    note(ui, "Lift the lever, drop the chip in with its notch towards the lever, and press the lever down.");
                    ui.horizontal_wrapped(|ui| {
                        for (index, (pic, pic_name, model)) in pics.iter().enumerate() {
                            let response = press(ui, &format!("Put {pic_name} in ({})", model.name()), index == 0);
                            if index == 0 {
                                self.spot_in(ui, "seat", response.rect);
                            }
                            if response.clicked() {
                                put = Some(Some(*pic));
                            }
                        }
                    });
                }
            }
            ui.add_space(4.0);
            ui.label(RichText::new("Where its leg 1 sits").color(theme::TEXT_DIM));
            ui.horizontal_wrapped(|ui| {
                for (mark, words) in [(SEAT_ROW_LARGE, "28/40P mark"), (SEAT_ROW_SMALL, "8/14/18/20P mark")] {
                    let response = ui.selectable_label(row == mark, RichText::new(words).font(theme::medium(12.0)));
                    if mark == SEAT_ROW_SMALL {
                        self.spot_in(ui, "mark", response.rect);
                    }
                    if response.clicked() && row != mark {
                        new_row = Some(mark);
                    }
                }
            });
        });

        section_with(ui, Some(Icon::Sliders), "The jumpers");
        card(ui, "J1: where the 13 V goes", |ui| {
            ui.horizontal(|ui| {
                for place in [1u8, 2, 3] {
                    let response = ui.selectable_label(j1 == place, RichText::new(format!("  {place}  ")).font(theme::mono_medium(13.0)));
                    if place == 2 {
                        self.spot_in(ui, "j1", response.rect);
                    }
                    if response.clicked() && j1 != place {
                        new_j1 = Some(place);
                    }
                }
            });
            faint(ui, "3 for a chip with 28 or 40 legs. 2 for one with 8, 14, 18 or 20 legs. 1 is for a PIC10F.");
        });
        card(ui, "J2 to J7", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for bit in 0..6u8 {
                    let moved = straps & (1 << bit) != 0;
                    let words = format!("J{} {}", bit + 2, if moved { "1-2" } else { "2-3" });
                    if ui.selectable_label(moved, RichText::new(words).font(theme::mono(11.0))).clicked() {
                        new_straps = Some(straps ^ (1 << bit));
                    }
                }
            });
            faint(ui, "All on 2-3 for every usual chip. They are only moved for a PIC10F, a PIC16F57 or a PIC16F59.");
        });

        if let Some((_, model)) = chip {
            let legs = model.kind().legs().len();
            let (want_row, want_j1) = seat_setting(legs);
            card(ui, &format!("For this chip: {legs} legs"), |ui| {
                check(ui, row == want_row, &format!("Leg 1 at the {} mark", mark_name(want_row)));
                check(ui, j1 == want_j1, &format!("The cap of J1 on {want_j1}"));
                check(ui, straps == 0, "J2 to J7 on 2-3");
            });
        }

        card(ui, "The table on the board", |ui| {
            egui::Grid::new("seat table").num_columns(3).spacing([12.0, 3.0]).show(ui, |ui| {
                for (legs, first, rest, usual) in [
                    ("28 or 40 legs", "J1: 3", "J2 to J7: 2-3", true),
                    ("8, 14, 18 or 20 legs", "J1: 2", "J2 to J7: 2-3", true),
                    ("PIC10F", "J1: 1", "J3: 1-2", false),
                    ("PIC16F57", "J1: 3", "J2: 1-2", false),
                    ("PIC16F59", "J1: 2", "J4 to J7: 1-2", false),
                ] {
                    let color = if usual { theme::TEXT } else { theme::TEXT_FAINT };
                    ui.label(RichText::new(legs).font(theme::body(11.5)).color(color));
                    ui.label(RichText::new(first).font(theme::mono(11.0)).color(color));
                    ui.label(RichText::new(rest).font(theme::mono(11.0)).color(color));
                    ui.end_row();
                }
            });
        });

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "It is only wiring", |ui| {
            note(
                ui,
                "The seat has no chip of its own. It leads the PICkit's five wires to the pins of the socket where each family of PICs has its MCLR, its supply, its ground, its data and its clock. Those are different legs on chips with different numbers of legs, which is why the chip must sit at the right mark.",
            );
        });
        card(ui, "Why J1 must be moved", |ui| {
            note(
                ui,
                "The supply, ground, data and clock go to several pins of the socket at once, and do no harm where a chip has other legs. The 13 V of VPP would. So it goes to one pin only, and the cap of J1 says which: the first pin for the large chips, the fourteenth for the small.",
            );
        });

        if let Some(chip) = put {
            self.seat_put(id, chip);
        }
        if new_row.is_some() || new_j1.is_some() || new_straps.is_some() {
            self.checkpoint();
            if let Some(PartKind::Seat { row, j1, straps, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
                *row = new_row.unwrap_or(*row);
                *j1 = new_j1.unwrap_or(*j1);
                *straps = new_straps.unwrap_or(*straps);
            }
            self.sound(Sound::Tick);
            self.rebuild(true);
        }
        let _ = name;
    }
}

/// The card of the program a programmer is to write: the HEX files that come with Kislap
/// for the chip, what the chosen one is, and the ways to another. Returns where the button
/// that opens the editor is.
pub(crate) fn program_card(
    ui: &mut Ui,
    model: PicModel,
    program: &Firmware,
    image: Option<&kislap_pic::Image>,
    wrong_chip: bool,
    choices: &mut Choices,
) -> egui::Rect {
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
                        choices.program = Some(Firmware::built_in(each.name));
                    }
                }
            });
    });
    match (built_in, image) {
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
    if let Some(image) = image {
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
    let mut rect = egui::Rect::NOTHING;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        choices.load = press(ui, "Browse", false).on_hover_text("A HEX file compiled by mikroC, MPLAB or anything else for this chip.").clicked();
        let response = press(ui, "Write code", false).on_hover_text("Write a program in mikroC and build it here.");
        rect = response.rect;
        choices.write_code = response.clicked();
    });
    rect
}
