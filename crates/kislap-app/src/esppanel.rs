//! The side of a board of the ESP32 family in the panel on the right: its sketch, what every
//! pin is doing, what it says on its serial port, and a line to answer it with.

use crate::app::App;
use crate::doc::{Firmware, PartId, PartKind};
use crate::esp::{EspBoard, BOARDS, P3V3, P5V, PEN, PGND};
use crate::esplive::{EspState, EspView};
use crate::firmware::{self, ESP_SKETCHES};
use crate::icons::Icon;
use crate::inspector::{card, faint, formula, note, section_with};
use crate::live::Command;
use crate::mathfmt::{frac, sub, t};
use crate::sound::Sound;
use crate::theme;
use egui::{Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui};

impl App {
    /// Which board of the family a part is in the simulation.
    pub(crate) fn esp_index(&self, id: PartId) -> Option<usize> {
        self.netlist.esps.iter().position(|link| link.part == id)
    }

    /// What such a board is doing right now.
    pub(crate) fn esp_view(&self, id: PartId) -> Option<&EspView> {
        if !self.sim_live() {
            return None;
        }
        self.snap.esps.get(self.esp_index(id)?)
    }

    /// Sends a line to the sketch of a board, as its serial monitor does.
    pub(crate) fn esp_say(&mut self, id: PartId, text: &str) {
        if let Some(index) = self.esp_index(id) {
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(b'\n');
            self.sim.send(Command::EspSend { board: index, bytes });
        }
    }

    /// One of the two buttons of a board goes down, or is let go. It does something only
    /// while the circuit runs.
    pub(crate) fn esp_press(&mut self, id: PartId, button: crate::esp::Button, down: bool) {
        // A button is not pressed on a circuit that stands still; one that is down is
        // let go whatever the circuit does.
        if down && !self.sim_live() {
            return;
        }
        if let Some(index) = self.esp_index(id) {
            self.sim.send(Command::EspButton { board: index, button, down });
            if down {
                self.sound(Sound::Tick);
            }
        }
    }

    /// The two buttons of a board, in its panel: each is held while the mouse button is,
    /// as on the board itself, and one press does what two hands do on the real board.
    fn esp_buttons(&mut self, ui: &mut Ui, id: PartId, board: &EspBoard, view: &EspView) {
        use crate::esp::Button;
        section_with(ui, Some(Icon::Target), "Its buttons");
        let mut held: Option<Button> = None;
        let mut both = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for (which, button) in [Button::Boot, Button::Reset].into_iter().enumerate() {
                let says = match button {
                    Button::Boot => format!("Hold it down: it pulls GPIO {} to ground, and a sketch can read it as any button.", board.boot),
                    Button::Reset => "Hold it down: the chip stops. Let it go: its sketch starts from its beginning.".to_owned(),
                };
                let response = crate::chips::press(ui, board.button_name(button), view.buttons[which]).on_hover_text(says);
                self.spot_in(ui, if button == Button::Boot { "boot" } else { "rst" }, response.rect);
                if response.is_pointer_button_down_on() {
                    held = Some(button);
                }
            }
            let response = crate::chips::press(ui, &format!("BOOT + {}", board.button_name(Button::Reset)), false)
                .on_hover_text("As two fingers do on the real board: BOOT is held while the other button is tapped. The chip then waits for a program instead of running its sketch.");
            self.spot_in(ui, "boot-rst", response.rect);
            both = response.clicked();
        });
        if let (Some(button), None) = (held, self.editor.pressed_board) {
            self.board_button_down(id, button, false);
        }
        if both {
            for (button, down) in [(Button::Boot, true), (Button::Reset, true), (Button::Reset, false), (Button::Boot, false)] {
                self.esp_press(id, button, down);
            }
        }
        faint(
            ui,
            format!(
                "They can be held on the board itself too, in both views. BOOT is on GPIO {}. The chip looks at that pin once, as it comes out of reset: held low, it waits for a program to be sent. That is how an upload that will not start is forced on the real board.",
                board.boot
            ),
        );
    }

    /// The button of a board that is under a point of the grid, when one is.
    pub(crate) fn esp_button_at(&self, x: f32, y: f32) -> Option<(PartId, crate::esp::Button)> {
        self.doc.parts.iter().rev().find_map(|part| {
            let PartKind::Esp { board, .. } = &part.kind else {
                return None;
            };
            let board = crate::esp::board(board);
            [crate::esp::Button::Boot, crate::esp::Button::Reset].into_iter().find_map(|button| {
                let (bx, by) = board.button_at(button);
                let (wx, wy) = part.place(bx, by);
                ((x - wx).abs() <= 0.55 && (y - wy).abs() <= 0.55).then_some((part.id, button))
            })
        })
    }

    /// What of the world outside Kislap the sketches of these boards may reach, as the user
    /// has set it.
    pub(crate) fn esp_outside(&self) -> kislap_esp::Outside {
        kislap_esp::Outside {
            internet: self.settings.esp_internet,
            own_network: self.settings.esp_own_network,
        }
    }

    /// Its radio: the network the board is on or makes, its servers with a way to open
    /// their pages, its frames of ESP-NOW, and what it may reach outside Kislap.
    fn esp_radio(&mut self, ui: &mut Ui, index: usize, board: &EspBoard, view: &EspView) {
        let radio = &view.radio;
        section_with(ui, Some(Icon::Antenna), "Its radio");
        if !board.chip.radios().0 {
            faint(ui, "This chip has no Wi-Fi. Its radios are Bluetooth and the one of Zigbee and Thread, which Kislap does not have yet.");
            return;
        }
        let address = |ip: [u8; 4]| format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
        let quiet = !radio.station && radio.hotspot.is_none() && radio.now.is_none();
        if quiet {
            faint(ui, "Off. A sketch switches it on: WiFi.begin() joins a network, WiFi.softAP() makes one, and ESP-NOW needs neither.");
        }
        if radio.station {
            // As WiFi.status() numbers them: 3 on the network, 1 no such name, 4 wrong
            // password, 5 lost.
            match radio.status {
                3 => card(ui, "On the Wi-Fi", |ui| {
                    ui.label(RichText::new(format!("\"{}\"   {}", radio.ssid, address(radio.ip))).font(theme::mono_medium(12.0)).color(theme::GREEN));
                    note(
                        ui,
                        format!(
                            "The other boards of this circuit find it at that address, and by the name {}.local. In Kislap the Wi-Fi of the place lets any name and any password in.",
                            radio.hostname
                        ),
                    );
                }),
                1 => faint(ui, format!("There is no network named \"{}\" here.", radio.ssid)),
                4 => faint(ui, format!("The password for \"{}\" is wrong.", radio.ssid)),
                5 => faint(ui, format!("It lost \"{}\": the board that made that network took it down.", radio.ssid)),
                _ if !radio.ssid.is_empty() => faint(ui, format!("Joining \"{}\": that takes a second or two, as it does on the bench.", radio.ssid)),
                _ => faint(ui, "Its radio is on, and it has not asked to join a network."),
            }
        }
        if let Some(name) = &radio.hotspot {
            card(ui, "It makes a network of its own", |ui| {
                ui.label(RichText::new(format!("\"{name}\"   192.168.4.1")).font(theme::mono_medium(12.0)).color(theme::GOLD));
                note(
                    ui,
                    match radio.guests {
                        0 => "No board has joined it yet. Another board joins with WiFi.begin() and this name.".to_owned(),
                        1 => "One board has joined it.".to_owned(),
                        count => format!("{count} boards have joined it."),
                    },
                );
            });
        }
        // Its servers, with a way to see its page in the browser of this computer. The
        // page is the server on port 80 where there is one, and the lowest port where not;
        // the others (a WebSocket beside the page) are opened with it, at the same address.
        let now = ui.input(|input| input.time);
        let mut expose: Option<u16> = None;
        if !radio.servers.is_empty() {
            let mut ports: Vec<u16> = radio.servers.iter().map(|(port, _)| *port).collect();
            ports.sort_unstable();
            let page = if ports.contains(&80) { 80 } else { ports[0] };
            let title = match ports.as_slice() {
                [one] => format!("A server on port {one}"),
                many => format!("Servers on ports {}", many.iter().map(u16::to_string).collect::<Vec<_>>().join(", ")),
            };
            card(ui, &title, |ui| {
                let open: Vec<(u16, std::net::SocketAddr)> = radio.servers.iter().filter_map(|(port, door)| door.map(|door| (*port, door))).collect();
                if open.is_empty() {
                    note(ui, "The boards of this circuit reach it. Opened, the browser of this computer reaches it too.");
                } else {
                    for (port, door) in &open {
                        if *port == page {
                            let address = kislap_esp::page_address(*door);
                            ui.hyperlink_to(RichText::new(&address).font(theme::mono(12.0)), &address);
                        } else {
                            ui.label(RichText::new(format!("port {port} at {}:{}", door.ip(), door.port())).font(theme::mono(12.0)).color(theme::TEXT_DIM));
                        }
                    }
                    note(ui, "Open to this computer only, at an address of the computer that this board has to itself: the browser reaches the board there for as long as the circuit runs.");
                    // A page finds the board's other servers at the address it came from,
                    // on their own ports. Where the computer gave another, it will not.
                    if let Some((port, door)) = open.iter().find(|(port, door)| *port != door.port() && *port != page) {
                        note(ui, format!("This computer did not give port {port}: another program has it. A page that looks for the board on that port will not find it at {}.", door.port()));
                    }
                }
                let response = crate::chips::press(ui, "Open its page", true).on_hover_text("Opens the page the board serves in the browser of this computer.");
                self.spot_in(ui, "page", response.rect);
                if response.clicked() {
                    expose = Some(page);
                }
            });
        }
        if let Some(port) = expose {
            self.sim.send(Command::EspExpose { board: index, port });
            self.esp_opening = Some((index, port, now));
            self.sound(Sound::Tick);
        }
        // A page that was asked for is shown as soon as its server is open.
        if let Some((opening, port, since)) = self.esp_opening {
            if opening == index {
                match radio.servers.iter().find(|(each, _)| *each == port) {
                    Some((_, Some(door))) => {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(kislap_esp::page_address(*door)));
                        self.esp_opening = None;
                    }
                    _ if now - since > 3.0 => {
                        self.toast("The computer gave no port for the page of the board.", theme::RED);
                        self.esp_opening = None;
                    }
                    _ => {}
                }
            }
        }
        // What it has with a broker, and the way to the window where all of that is seen.
        let mut see_broker = false;
        for line in &radio.mqtt {
            card(ui, "It speaks MQTT", |ui| {
                match &line.name {
                    Some(name) => {
                        ui.label(RichText::new(format!("\"{name}\"   {}", line.asked)).font(theme::mono_medium(12.0)).color(theme::GREEN));
                        note(ui, format!("Connected to a broker under that name. {}", crate::brokerwin::listens_to(&line.filters)));
                    }
                    None => note(ui, format!("It has a line to a broker at {}, and has not said who it is yet.", line.asked)),
                }
                if line.stands_in {
                    note(
                        ui,
                        format!(
                            "{} is outside Kislap, and that is switched off: the broker of this circuit answers in its place. To reach the real one, allow it below and press Reset.",
                            line.asked
                        ),
                    );
                }
                let response = crate::chips::press(ui, "See the broker", true).on_hover_text("Who is connected to the broker of this circuit, every message that goes through it, and a line to publish your own.");
                self.spot_in(ui, "broker", response.rect);
                see_broker |= response.clicked();
            });
        }
        if see_broker {
            self.open_broker();
        }
        if let Some((sent, received)) = radio.now {
            faint(ui, format!("ESP-NOW: {} frame{} sent, {} received.", group_thousands(u64::from(sent)), if sent == 1 { "" } else { "s" }, group_thousands(u64::from(received))));
        }
        if radio.sent + radio.received > 0 {
            faint(ui, format!("Over the network so far: {} bytes sent, {} received.", group_thousands(radio.sent), group_thousands(radio.received)));
        }
        // What may be reached outside Kislap is the user's to say, and is remembered.
        let mut outside = self.esp_outside();
        let wanted = radio.wants_outside && !outside.internet;
        if wanted {
            card(ui, "Its sketch asked for the internet", |ui| {
                note(
                    ui,
                    "It asked for a server outside Kislap, and that is switched off: a circuit from somebody else carries a program too, and a program on the internet is your computer on the internet. Switch it on below if you trust this sketch, then press Reset.",
                );
            });
        }
        if !quiet || wanted {
            ui.add_space(2.0);
            let was = outside;
            ui.checkbox(&mut outside.internet, RichText::new("Sketches may reach the internet").font(theme::body(12.5)))
                .on_hover_text("Real servers: a time server, an MQTT broker, a web page. Off, a sketch reaches only the boards of its circuit and what Kislap answers itself.");
            ui.checkbox(&mut outside.own_network, RichText::new("and this computer and its own network").font(theme::body(12.5)))
                .on_hover_text("Programs on this computer and machines in the same room: a broker you run yourself. Leave it off for a circuit you were given.");
            if outside != was {
                self.settings.esp_internet = outside.internet;
                self.settings.esp_own_network = outside.own_network;
                self.settings.save();
                self.sim.send(Command::EspOutside(outside));
                self.sound(Sound::Tick);
            }
        }
    }

    /// Gives a part another board of the family, with the sketch it has.
    fn set_esp_board(&mut self, id: PartId, wanted: &'static EspBoard) {
        self.checkpoint();
        if let Some(PartKind::Esp { board, .. }) = self.doc.part_mut(id).map(|part| &mut part.kind) {
            *board = wanted.id.to_owned();
        }
        self.rebuild(false);
        self.sound(Sound::Place);
    }

    pub(crate) fn esp_panel(&mut self, ui: &mut Ui, id: PartId, board_id: &str, firmware: &Firmware, usb: bool) {
        let board = crate::esp::board(board_id);
        let view: Option<EspView> = self.esp_view(id).cloned();
        let index = self.esp_index(id);

        section_with(ui, Some(Icon::Chip), "The board");
        let mut wanted: Option<&'static EspBoard> = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Which one").color(theme::TEXT_DIM));
            egui::ComboBox::from_id_salt("esp board").selected_text(board.title).width(160.0).show_ui(ui, |ui| {
                for each in &BOARDS {
                    if ui.selectable_label(each.id == board.id, each.title).on_hover_text(each.about).clicked() && each.id != board.id {
                        wanted = Some(each);
                    }
                }
            });
        });
        let (wifi, bluetooth, zigbee) = board.chip.radios();
        let radios: Vec<&str> = [(wifi, "Wi-Fi"), (bluetooth, "Bluetooth"), (zigbee, "Zigbee and Thread")].iter().filter(|(has, _)| *has).map(|(_, name)| *name).collect();
        faint(
            ui,
            format!(
                "{}: {} core{} at {} MHz, {}. {} by {} mm.",
                board.chip.name(),
                board.chip.cores(),
                if board.chip.cores() == 1 { "" } else { "s" },
                board.chip.megahertz(),
                radios.join(", "),
                board.size[0],
                board.size[1]
            ),
        );
        if let Some(wanted) = wanted {
            self.set_esp_board(id, wanted);
            return;
        }

        section_with(ui, Some(Icon::Formula), "Its sketch");
        let known = firmware::esp_sketch(&firmware.name).filter(|_| firmware.hex.is_none());
        let mut chosen: Option<Firmware> = None;
        let (mut write, mut reset) = (false, false);
        card(ui, known.map_or(firmware.name.as_str(), |sketch| sketch.title), |ui| {
            match known {
                Some(sketch) => note(ui, sketch.says),
                None if firmware.files.is_empty() => note(ui, "A sketch written here, compiled and loaded."),
                None => note(ui, format!("A sketch compiled here with {} other file{} of its folder.", firmware.files.len(), if firmware.files.len() == 1 { "" } else { "s" })),
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // The list of sketches has the whole width of the card, under the heading
                // that says what it is: the names of those that come with Kislap are then
                // written out. One that is longer still is cut short, and the card does
                // not grow past the panel.
                egui::ComboBox::from_id_salt("esp sketch")
                    .selected_text(known.map_or(firmware.name.as_str(), |sketch| sketch.title))
                    .width(ui.available_width())
                    .truncate()
                    .height(260.0)
                    .show_ui(ui, |ui| {
                        for sketch in ESP_SKETCHES {
                            let current = known.is_some_and(|known| known.name == sketch.name);
                            let ready = sketch.images.iter().any(|(chip, _)| *chip == board.chip);
                            let label = if ready { sketch.title.to_owned() } else { format!("{} (to compile)", sketch.title) };
                            if ui.selectable_label(current, label).on_hover_text(sketch.says).clicked() && !current {
                                chosen = Some(Firmware::built_in(sketch.name));
                            }
                        }
                    });
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                let response = crate::chips::press(ui, "Write a sketch", true).on_hover_text("Open the sketch, change it, and send it to the board.");
                self.spot_in(ui, "write", response.rect);
                write = response.clicked();
                let response = crate::chips::press(ui, "Reset", false).on_hover_text("As the button on the board: the sketch starts from its beginning.");
                self.spot_in(ui, "reset", response.rect);
                reset = response.clicked();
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
                self.sim.send(Command::ResetEsp(index));
                self.sound(Sound::Tick);
            }
        }

        self.supply_card(ui, id, usb, view.as_ref().map(|view| &view.supply), &crate::feedpanel::Fed::esp(board));

        if let (Some(view), Some(index)) = (&view, index) {
            section_with(ui, Some(Icon::Pulse), "Right now");
            match &view.state {
                _ if view.supply.restless => faint(ui, "It starts again and again: its supply keeps giving way."),
                EspState::NoSupply => faint(ui, "Not running: its chip has too little to run on."),
                EspState::NoProgram(why) => {
                    card(ui, "It has no program to run", |ui| {
                        ui.label(RichText::new(why).font(theme::body(12.5)).color(theme::RED));
                    });
                }
                EspState::Held => faint(ui, if view.buttons[1] { "Held in reset: its button is down." } else { "Held in reset: its EN pin is low." }),
                EspState::Download => {
                    card(ui, "It waits for a program", |ui| {
                        note(ui, "It came out of reset with its BOOT pin low, so it runs no sketch: it listens on its USB plug for one to be sent. The real board does the same. Reset it with BOOT let go, and its sketch runs again.");
                    });
                }
                EspState::Restarting => faint(ui, "Its sketch crashed. It is starting again, as the real chip does."),
                EspState::Running => faint(
                    ui,
                    format!("Running for {:.1} s since it started; {} turns of loop().", view.seconds, group_thousands(view.turns)),
                ),
            }
            if let Some(crash) = view.last_crash.as_ref().filter(|_| view.crashes > 0) {
                card(ui, if view.crashes == 1 { "The sketch crashed once" } else { "The sketch keeps crashing" }, |ui| {
                    ui.label(RichText::new(crash).font(theme::body(12.5)).color(theme::RED));
                    note(ui, format!("{} time{} so far. Each time the chip prints what happened on its serial port and starts again.", view.crashes, if view.crashes == 1 { "" } else { "s" }));
                });
            }
            self.esp_buttons(ui, id, board, view);
            self.esp_pin_table(ui, index, board, view);
            self.esp_radio(ui, index, board, view);

            section_with(ui, Some(Icon::Chart), "What it says");
            // As wide as the panel and no wider, however long a line the sketch prints: a
            // long line is scrolled to.
            let width = ui.available_width() - 20.0;
            Frame::new().fill(theme::CANVAS).corner_radius(8.0).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
                ui.set_width(width);
                let monitor = egui::ScrollArea::both().id_salt("esp serial").max_height(170.0).max_width(width).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                    if view.serial.is_empty() {
                        ui.label(RichText::new("Nothing yet. Serial.println() in a sketch writes here.").font(theme::body(12.0)).color(theme::TEXT_FAINT));
                    } else {
                        // The last of it: a long history is not laid out again every frame.
                        let text = view.serial.trim_end();
                        let from = text.len().saturating_sub(6000);
                        let from = (from..text.len()).find(|at| text.is_char_boundary(*at)).unwrap_or(0);
                        let from = text[from..].find('\n').map_or(from, |line| if from == 0 { 0 } else { from + line + 1 });
                        ui.add(egui::Label::new(RichText::new(&text[from..]).font(theme::mono(11.0)).color(theme::GREEN)).extend());
                    }
                });
                crate::scroll::sideways(ui.ctx(), monitor.inner_rect);
                crate::scroll::upright(ui.ctx(), monitor.inner_rect);
            });
            // The line that is sent to the sketch, as from the serial monitor.
            let mut send = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let width = (ui.available_width() - 58.0).max(80.0);
                let field = ui.add(
                    egui::TextEdit::singleline(&mut self.esp_line)
                        .id(egui::Id::new("esp line"))
                        .desired_width(width)
                        .font(theme::mono(12.0))
                        .hint_text("type to the sketch"),
                );
                self.esp_typing = field.has_focus();
                if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    send = true;
                    field.request_focus();
                }
                let response = crate::chips::press(ui, "Send", false).on_hover_text("Sends the line to the sketch, with a new line after it: what Serial.read() reads.");
                self.spot_in(ui, "send", response.rect);
                send |= response.clicked();
            });
            if send {
                let line = std::mem::take(&mut self.esp_line);
                self.esp_say(id, &line);
                self.sound(Sound::Tick);
            }
        } else {
            self.esp_typing = false;
        }

        section_with(ui, Some(Icon::Formula), "How it works");
        card(ui, "A computer with a radio", |ui| {
            note(
                ui,
                format!(
                    "An {} runs the sketch as the compiler of the Arduino IDE made it, instruction by instruction: nothing here is acted out. In Kislap every chip of the family runs on the same 32-bit RISC-V processor, 80 million instructions a second, which is what the ESP32-C3 has; the ESP32 and the ESP32-S3 have another processor in silicon, and a sketch does not see the difference.",
                    board.chip.name()
                ),
            );
        });
        card(ui, "Its pins are at 3.3 V", |ui| {
            formula(ui, vec![t("I ="), frac(vec![t("3.3 V −"), sub("V", "LED")], vec![t("R")])]);
            note(
                ui,
                "HIGH is 3.3 V and LOW is 0 V, each behind about 30 Ω. A pin gives 20 mA at the most, and it does not stand 5 V: a sensor that answers with 5 V needs a divider or a level shifter before it. A red LED with 220 Ω takes (3.3 − 1.9) / 220 = 6 mA.",
            );
        });
        card(ui, "A pin as an input", |ui| {
            note(
                ui,
                "It reads HIGH above 2.5 V and LOW below 0.8 V. INPUT_PULLUP ties it to 3.3 V through 45 kΩ inside the chip, INPUT_PULLDOWN to ground. attachInterrupt() has a routine run at the very moment a pin changes.",
            );
        });
        let full = board.chip.full_scale();
        card(ui, "analogRead: a voltage as a number", |ui| {
            formula(ui, vec![t("reading ="), frac(vec![t("V")], vec![t(format!("{full:.1} V"))]), t("× 4095")]);
            note(
                ui,
                format!(
                    "Twelve bits: 0 to 4095. On this chip the most it measures is about {full:.1} V, not all of 3.3 V, and analogReadMilliVolts() gives the voltage itself. Only some pins can measure: point at a pin above to see."
                ),
            );
        });
        card(ui, "ledcAttach and ledcWrite: pulses", |ui| {
            formula(ui, vec![sub("V", "average"), t("="), frac(vec![t("duty")], vec![sub("2", "bits")]), t("× 3.3 V")]);
            note(
                ui,
                "Any pin can be pulsed, at a frequency and to a fineness you choose: ledcAttach(pin, 5000, 12) pulses 5000 times a second in 4096 steps. The faster, the fewer steps the chip's 80 MHz clock leaves: 20 kHz allows 11 bits. analogWrite(pin, value) is the same at 1 kHz and 8 bits.",
            );
        });
        card(ui, "Wire: two wires for many chips", |ui| {
            note(
                ui,
                "Wire.begin(sda, scl) puts the I2C bus on any two pins, and this chip has a second bus, Wire1. Both wires rest high through resistors; whoever speaks pulls them low. Every chip on a bus has an address, and two with the same address cannot share one.",
            );
        });
    }

    /// Every pin of a board of the family: what the sketch does with it, and the voltage on it.
    fn esp_pin_table(&self, ui: &mut Ui, index: usize, board: &EspBoard, view: &EspView) {
        let Some(link) = self.netlist.esps.get(index) else {
            return;
        };
        let node = |pin: usize| self.snap.nodes.get(link.nodes[pin]).copied().unwrap_or(0.0);
        let ground = board.special(PGND).map_or(0.0, node);
        let row_height = 17.0;
        let per_side = board.pins.len().div_ceil(2);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), per_side as f32 * row_height + 4.0), Sense::hover());
        let painter = ui.painter();
        let half = 0.5 * rect.width();
        for (pin, def) in board.pins.iter().enumerate() {
            // The pins of the left edge down the left, those of the right edge down the right.
            let (column, row) = if pin < per_side { (0.0, pin) } else { (half, pin - per_side) };
            let top = rect.top() + row as f32 * row_height;
            let cell = Rect::from_min_size(Pos2::new(rect.left() + column, top), egui::vec2(half - 4.0, row_height));
            let volts = node(pin) - ground;
            let volts = if volts.abs() < 0.005 { 0.0 } else { volts };
            let gpio = board.gpio[pin];
            let drive = view.drives.get(pin).copied().unwrap_or(0);
            let dot = Pos2::new(cell.left() + 38.0, cell.center().y);
            painter.text(Pos2::new(cell.left(), cell.center().y), Align2::LEFT_CENTER, def.name, theme::mono_medium(11.5), theme::TEXT);
            let (does, color) = match (gpio, drive) {
                (P5V | P3V3, _) => ("the supply", theme::GREEN),
                (PGND, _) => ("ground", theme::TEXT_DIM),
                (PEN, _) => ("holds the chip in reset when low", theme::TEXT_DIM),
                (_, 3) => ("drives HIGH", theme::GOLD),
                (_, 2) => ("drives LOW", Color32::from_rgb(110, 140, 190)),
                (_, 5) => ("is pulsed", theme::GOLD),
                (_, 1) => ("listens, pulled up", theme::BLUE),
                (_, 4) => ("listens, pulled down", theme::BLUE),
                _ => ("listens", theme::TEXT_FAINT),
            };
            match drive {
                _ if gpio < 0 => {
                    painter.circle_filled(dot, 3.6, color);
                }
                3 | 2 => {
                    painter.circle_filled(dot, 3.6, color);
                }
                5 => {
                    painter.circle_filled(dot, 3.6, Color32::from_rgb(64, 84, 120));
                    painter.circle_filled(dot, 2.0, color);
                }
                _ => {
                    painter.circle_stroke(dot, 3.4, Stroke::new(1.2, color));
                    if drive == 1 || drive == 4 {
                        painter.circle_filled(dot, 1.5, color);
                    }
                }
            }
            // More than the chip stands on a pin is said in red.
            let too_much = gpio >= 0 && volts > 3.9;
            painter.text(
                Pos2::new(cell.left() + 50.0, cell.center().y),
                Align2::LEFT_CENTER,
                format!("{volts:.2} V"),
                theme::mono(11.5),
                if too_much {
                    theme::RED
                } else if drive >= 2 || gpio < 0 {
                    Color32::WHITE
                } else {
                    theme::TEXT_DIM
                },
            );
            let mut tip = format!("{} {does}: {volts:.2} V. {}.", def.name, board.pin_says(pin));
            if let Some((share, hertz)) = view.pulsed.get(pin).copied().flatten() {
                tip.push_str(&format!(" Pulsed {hertz} times a second, high {:.1} % of the time: {:.2} V on average.", 100.0 * share, 3.3 * share));
            }
            if too_much {
                tip.push_str(" That is more than the 3.6 V a pin of this chip stands: on a real board it would be damaged.");
            }
            ui.interact(cell, ui.id().with(("esp pin", pin)), Sense::hover()).on_hover_text(tip);
        }
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            faint(ui, "Full dot: the sketch drives the pin. Ring: it listens. Point over a pin for more.");
        });
    }
}

/// A count with its thousands apart: 12 345 678. What stands between them is a space
/// that a line does not break at, and that the faces of the application have: the narrow
/// one they do not have, and it was drawn as an empty box.
fn group_thousands(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push('\u{a0}');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_is_written_with_its_thousands_apart() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1000), "1\u{a0}000");
        assert_eq!(group_thousands(12_345_678), "12\u{a0}345\u{a0}678");
    }
}
