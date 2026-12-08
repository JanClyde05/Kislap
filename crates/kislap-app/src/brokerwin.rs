//! The window of the broker: who is connected to the broker of the circuit, what was said
//! there, and a line to say something oneself.
//!
//! The boards of a circuit that speak MQTT meet at a broker, which in Kislap is part of
//! their Wi-Fi (`kislap_esp::broker`). Nothing of that is seen on a wire or a pin. This
//! window is where it is seen: on the left who is connected and what each listens to, with
//! the messages that are kept for late comers; in the middle every message as it goes
//! through; and on the right a topic and a message to publish, which the boards hear like
//! any other. It is wide and low and opens along the foot of the canvas, so that the boards
//! stay in sight above it.

use crate::app::App;
use crate::chips::press;
use crate::inspector::faint;
use crate::live::Command;
use crate::sound::Sound;
use crate::theme;
use egui::{Color32, Frame, Margin, Pos2, RichText, Stroke, Ui};
use kislap_esp::broker::topic_ok;
use kislap_esp::{BrokerView, Seen};

/// The name by which whoever sits at the bench publishes.
pub(crate) const BENCH: &str = "you";

/// A payload as it is shown: as words where it is words, as bytes where it is not, and
/// with its true length when only the first of it was kept.
pub(crate) fn payload_words(payload: &[u8], length: usize) -> String {
    if length == 0 {
        return "(nothing)".to_owned();
    }
    let cut = length > payload.len();
    match std::str::from_utf8(payload) {
        Ok(text) if !text.chars().any(|c| c.is_control() && c != '\n' && c != '\t') => {
            // One line of it: a message of several lines is shown with its lines joined.
            let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if cut {
                format!("{line}… ({length} bytes)")
            } else {
                line
            }
        }
        _ => {
            let shown: Vec<String> = payload.iter().take(16).map(|byte| format!("{byte:02X}")).collect();
            format!("{}{} ({length} byte{})", shown.join(" "), if length > 16 { " …" } else { "" }, if length == 1 { "" } else { "s" })
        }
    }
}

/// What is said under a message: who published it, how many heard it, and its marks.
pub(crate) fn message_says(seen: &Seen) -> String {
    let heard = match seen.heard_by {
        0 => "heard by nobody".to_owned(),
        count => format!("heard by {count}"),
    };
    // A will is published by the broker, for whoever left it.
    let mut says = if seen.will { format!("the last will of {}, {heard}", seen.from) } else { format!("from {}, {heard}", seen.from) };
    if seen.retain {
        says.push_str(", retained");
    }
    if seen.qos > 0 {
        says.push_str(&format!(", QoS {}", seen.qos));
    }
    says
}

/// What a client listens to, in a sentence.
pub(crate) fn listens_to(filters: &[String]) -> String {
    match filters {
        [] => "It listens to nothing: it only publishes.".to_owned(),
        [one] => format!("It listens to {one}."),
        [first, second] => format!("It listens to {first} and {second}."),
        [first, rest @ ..] => format!("It listens to {first} and {} more.", rest.len()),
    }
}

impl App {
    /// Opens the window of the broker, with a topic to start from: the first that a board
    /// listens to and that can be published on.
    pub(crate) fn open_broker(&mut self) {
        self.broker_open = true;
        if self.broker_topic.is_empty() {
            let listened = self.snap.broker.clients.iter().flat_map(|client| client.filters.iter()).map(|(filter, _)| filter).find(|filter| topic_ok(filter));
            if let Some(topic) = listened {
                self.broker_topic.clone_from(topic);
            }
        }
        self.sound(Sound::Open);
    }

    /// The part a client of the broker is the sketch of: U1.
    fn broker_part(&self, name: &str) -> Option<String> {
        let index = self.snap.esps.iter().position(|esp| esp.radio.mqtt.iter().any(|line| line.name.as_deref() == Some(name)))?;
        let part = self.netlist.esps.get(index)?.part;
        self.doc.part(part).map(|part| part.name.clone())
    }

    pub(crate) fn broker_ui(&mut self, ctx: &egui::Context) {
        // A circuit without a board of the family has no broker to look at.
        if !self.broker_open || self.netlist.esps.is_empty() {
            self.broker_open = false;
            self.broker_typing = false;
            return;
        }
        let live = self.sim_live();
        let view: BrokerView = if live { self.snap.broker.clone() } else { BrokerView::default() };
        let parts: Vec<Option<String>> = view.clients.iter().map(|client| self.broker_part(&client.name)).collect();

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
        // Wide and low, along the foot of the canvas: the boards above it stay in sight, and
        // it is their lights one watches while publishing.
        let screen = ctx.screen_rect();
        let size = egui::vec2((screen.width() - 560.0).clamp(470.0, 760.0), (screen.height() * 0.36).clamp(230.0, 300.0));
        let mut open = true;
        let mut publish = false;
        let mut typing = false;
        let mut to_computer = false;
        // It has a heading of its own in place of the bar of a window, which would take a
        // quarter of its height; and it is set by its lower left corner, just above the
        // line at the foot.
        let window = egui::Window::new("The broker of this circuit")
            .id(egui::Id::new("broker window"))
            .title_bar(false)
            .frame(frame)
            .collapsible(false)
            .resizable(false)
            .fixed_size(size)
            .pivot(egui::Align2::LEFT_BOTTOM)
            .default_pos(Pos2::new(screen.left() + 224.0, screen.bottom() - 40.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("The broker of this circuit").font(theme::heading(15.0)).color(Color32::WHITE));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let response = ui.add(egui::Button::new(RichText::new("Close").font(theme::medium(12.0))).min_size(egui::vec2(0.0, 22.0)));
                        self.spot("broker-close", response.rect);
                        if response.clicked() {
                            open = false;
                        }
                        // The broker for the programs of this computer too.
                        match view.open_on {
                            Some(port) => {
                                ui.label(RichText::new(format!("127.0.0.1:{port}")).font(theme::mono_medium(11.5)).color(theme::GREEN)).on_hover_text(
                                    "The broker is open to this computer at this address: a program here connects to it as the boards do. MQTT Explorer, mosquitto_pub, Node-RED, a script of your own. Only this computer reaches it, not the network it is on.",
                                );
                                ui.label(RichText::new("Open to this computer at").font(theme::body(11.5)).color(theme::TEXT_DIM));
                            }
                            None if live => {
                                let response = ui
                                    .add(egui::Button::new(RichText::new("Open it to this computer").font(theme::medium(12.0))).min_size(egui::vec2(0.0, 22.0)))
                                    .on_hover_text("Lets the programs of this computer connect to the broker as the boards do: MQTT Explorer, mosquitto_pub, Node-RED, a script of your own. Only this computer reaches it, not the network it is on.");
                                self.spot("broker-open", response.rect);
                                to_computer = response.clicked();
                            }
                            None => {}
                        }
                    });
                });
                faint(ui, "Where the boards meet when they speak MQTT. What one publishes on a topic is handed to everyone who subscribed to it.");
                let tall = ui.available_height();
                let wide = ui.available_width();
                // Three columns: who is there, what was said, and something to say.
                let narrow = wide < 600.0;
                let left = (wide * if narrow { 0.29 } else { 0.27 }).floor();
                let right = (wide * if narrow { 0.33 } else { 0.29 }).floor();
                let middle = wide - left - right - 24.0;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.vertical(|ui| {
                        ui.set_width(left);
                        people(ui, &view, &parts, live, tall, self.clock);
                    });
                    ui.vertical(|ui| {
                        ui.set_width(middle);
                        said(ui, &view, live, tall, self.clock);
                    });
                    ui.vertical(|ui| {
                        ui.set_width(right);
                        ui.spacing_mut().item_spacing.y = 5.0;
                        heading(ui, "Publish");
                        let topic = ui.add(
                            egui::TextEdit::singleline(&mut self.broker_topic)
                                .id(egui::Id::new("broker topic"))
                                .desired_width(right - 8.0)
                                .font(theme::mono(12.0))
                                .hint_text("topic"),
                        );
                        let message = ui.add(
                            egui::TextEdit::singleline(&mut self.broker_message)
                                .id(egui::Id::new("broker message"))
                                .desired_width(right - 8.0)
                                .font(theme::mono(12.0))
                                .hint_text("message"),
                        );
                        self.spot("broker-topic", topic.rect);
                        self.spot("broker-message", message.rect);
                        typing = topic.has_focus() || message.has_focus();
                        if (topic.lost_focus() || message.lost_focus()) && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                            publish = true;
                            message.request_focus();
                        }
                        if topic.changed() {
                            self.broker_wrong = false;
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.checkbox(&mut self.broker_retain, RichText::new("Retain").font(theme::body(12.0)))
                                .on_hover_text("The broker keeps a retained message, and hands it to everyone who subscribes to its topic later. A retained message with nothing in it takes away the one that was kept.");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_enabled_ui(live, |ui| {
                                    let response = press(ui, "Publish", true).on_hover_text("Publishes the message on the topic, as a board would. Enter does the same.");
                                    self.spot("publish", response.rect);
                                    publish |= response.clicked();
                                });
                            });
                        });
                        // One line that is always there, so that nothing under it moves.
                        let (words, colour) = if self.broker_wrong { ("A topic names one thing: no + and no #.", theme::RED) } else { ("Topics the boards listen to:", theme::TEXT_FAINT) };
                        ui.label(RichText::new(words).font(theme::body(11.0)).color(colour));
                        // A press puts one into the field.
                        let mut offered: Vec<&String> = view.clients.iter().flat_map(|client| client.filters.iter()).map(|(filter, _)| filter).filter(|filter| topic_ok(filter)).collect();
                        offered.sort();
                        offered.dedup();
                        egui::ScrollArea::vertical().id_salt("broker topics").max_height(ui.available_height()).auto_shrink([false, false]).show(ui, |ui| {
                            crate::scroll::inside(ui);
                            ui.spacing_mut().item_spacing.y = 4.0;
                            if offered.is_empty() {
                                ui.label(RichText::new("None yet.").font(theme::body(11.0)).color(theme::TEXT_FAINT));
                            }
                            for topic in offered {
                                let label = RichText::new(topic).font(theme::mono(10.5));
                                if ui.add(egui::Button::new(label).min_size(egui::vec2(0.0, 20.0)).truncate()).on_hover_text("Put this topic into the field above.").clicked() {
                                    self.broker_topic.clone_from(topic);
                                    self.broker_wrong = false;
                                }
                            }
                        });
                    });
                });
            });
        if let Some(window) = &window {
            self.spot("broker-window", window.response.rect);
        }
        self.broker_typing = typing;
        if to_computer {
            self.sim.send(Command::BrokerOpen);
            self.sound(Sound::Tick);
        }
        if publish && live {
            let topic = self.broker_topic.trim().to_owned();
            if topic_ok(&topic) {
                self.broker_wrong = false;
                self.sim.send(Command::Publish {
                    topic,
                    payload: self.broker_message.as_bytes().to_vec(),
                    retain: self.broker_retain,
                });
                self.sound(Sound::Tick);
            } else {
                self.broker_wrong = true;
                self.sound(Sound::Error);
            }
        }
        if !open {
            self.broker_open = false;
            self.broker_typing = false;
        }
    }
}

/// A small heading inside the window.
fn heading(ui: &mut Ui, words: &str) {
    ui.label(RichText::new(words).font(theme::medium(12.0)).color(theme::TEXT_DIM));
}

/// The left of the window: who is connected, and what is kept for late comers.
fn people(ui: &mut Ui, view: &BrokerView, parts: &[Option<String>], live: bool, tall: f32, clock: f64) {
    heading(ui, "Connected");
    let room = (tall - 22.0).max(60.0);
    let list = egui::ScrollArea::vertical().id_salt("broker people").max_height(room).min_scrolled_height(room).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        if !live {
            faint(ui, "The circuit is not running.");
            return;
        }
        if view.clients.is_empty() {
            ui.label(RichText::new("Nobody yet. A sketch connects with mqtt.connect().").font(theme::body(11.5)).color(theme::TEXT_FAINT));
        }
        for (index, (client, part)) in view.clients.iter().zip(parts).enumerate() {
            if index > 0 {
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(RichText::new(&client.name).font(theme::mono_medium(12.0)).color(theme::GREEN));
                // Which part it is the sketch of, or that it is a program of the computer.
                let who = part.as_deref().unwrap_or(if client.from == kislap_esp::air::COMPUTER { kislap_esp::air::COMPUTER } else { "" });
                if !who.is_empty() {
                    ui.label(RichText::new(who).font(theme::body(11.5)).color(theme::TEXT_DIM));
                }
            });
            let filters: Vec<String> = client.filters.iter().map(|(filter, _)| filter.clone()).collect();
            ui.label(RichText::new(listens_to(&filters)).font(theme::body(11.5)).color(theme::TEXT_DIM));
            if let Some(will) = &client.will {
                ui.label(RichText::new(format!("Its last will is on {will}.")).font(theme::body(11.5)).color(theme::TEXT_FAINT))
                    .on_hover_text("What the broker publishes for it if it goes without saying goodbye: when its board is reset, or says nothing for too long.");
            }
        }
        ui.add_space(10.0);
        heading(ui, "Kept for late comers");
        if view.retained.is_empty() {
            ui.label(RichText::new("Nothing. A message published as retained is kept here.").font(theme::body(11.5)).color(theme::TEXT_FAINT));
        }
        for (topic, payload) in &view.retained {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                ui.label(RichText::new(topic).font(theme::mono(11.0)).color(theme::TEXT));
                ui.label(RichText::new(payload_words(payload, payload.len())).font(theme::mono(11.0)).color(theme::GOLD));
            });
        }
    });
    crate::scroll::more(ui, &list, theme::PANEL, clock);
}

/// The middle of the window: every message that went through, the newest at the foot.
fn said(ui: &mut Ui, view: &BrokerView, live: bool, tall: f32, clock: f64) {
    heading(ui, &match view.count {
        0 => "What was said".to_owned(),
        1 => "What was said: one message".to_owned(),
        count => format!("What was said: {count} messages"),
    });
    let room = (tall - 22.0).max(60.0);
    Frame::new().fill(theme::CANVAS).corner_radius(8.0).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let list = egui::ScrollArea::vertical().id_salt("broker said").max_height(room - 16.0).min_scrolled_height(room - 16.0).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            if view.messages.is_empty() {
                let words = if live { "Nothing yet. A sketch publishes with mqtt.publish(), and so can you, below." } else { "The circuit is not running." };
                ui.label(RichText::new(words).font(theme::body(12.0)).color(theme::TEXT_FAINT));
            }
            for seen in &view.messages {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 0.0);
                    ui.label(RichText::new(&seen.topic).font(theme::mono_medium(11.5)).color(theme::TEXT));
                    ui.label(RichText::new(payload_words(&seen.payload, seen.length)).font(theme::mono(11.5)).color(theme::GREEN));
                });
                ui.label(RichText::new(message_says(seen)).font(theme::body(10.5)).color(theme::TEXT_FAINT));
                ui.add_space(5.0);
            }
        });
        crate::scroll::more(ui, &list, theme::CANVAS, clock);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payload_is_shown_as_words_or_as_bytes() {
        assert_eq!(payload_words(b"on", 2), "on");
        assert_eq!(payload_words(b"", 0), "(nothing)");
        let several = b"{\"t\": 25.5,\n \"h\": 61}";
        assert_eq!(payload_words(several, several.len()), "{\"t\": 25.5, \"h\": 61}");
        assert_eq!(payload_words(&[0, 1, 0xfe], 3), "00 01 FE (3 bytes)");
        assert_eq!(payload_words(&[7], 1), "07 (1 byte)");
        assert_eq!(payload_words(b"abc", 500), "abc… (500 bytes)");
        let long: Vec<u8> = (0..40).map(|byte| 0x80 | byte).collect();
        assert!(payload_words(&long, 40).ends_with("8F … (40 bytes)"));
    }

    #[test]
    fn what_is_said_under_a_message_names_who_and_how_many() {
        let mut seen = Seen {
            number: 1,
            from: "lamp".to_owned(),
            topic: "kislap/lamp/state".to_owned(),
            payload: b"on".to_vec(),
            length: 2,
            qos: 0,
            retain: true,
            heard_by: 1,
            will: false,
        };
        assert_eq!(message_says(&seen), "from lamp, heard by 1, retained");
        seen.will = true;
        assert_eq!(message_says(&seen), "the last will of lamp, heard by 1, retained");
        seen.will = false;
        seen.retain = false;
        seen.heard_by = 0;
        seen.qos = 1;
        seen.from = BENCH.to_owned();
        assert_eq!(message_says(&seen), "from you, heard by nobody, QoS 1");
    }

    #[test]
    fn what_a_client_listens_to_is_a_sentence() {
        let filters = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<String>>();
        assert_eq!(listens_to(&filters(&[])), "It listens to nothing: it only publishes.");
        assert_eq!(listens_to(&filters(&["a/b"])), "It listens to a/b.");
        assert_eq!(listens_to(&filters(&["a/b", "c/#"])), "It listens to a/b and c/#.");
        assert_eq!(listens_to(&filters(&["a/b", "c/#", "d", "e"])), "It listens to a/b and 3 more.");
    }
}
