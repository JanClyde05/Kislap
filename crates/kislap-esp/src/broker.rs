//! The broker: where the boards of an air meet when they speak MQTT.
//!
//! A sketch that publishes and subscribes needs a broker to connect to. On a bench that is
//! Mosquitto on a Raspberry Pi, or a server on the internet. Here it is part of the air, at
//! port 1883 of the gateway, and it speaks MQTT 3.1.1 (and the older 3.1) as those do:
//!
//! - a client connects with a name, and may leave a last will, which is published when it
//!   goes without saying goodbye;
//! - what is published on a topic goes to everyone whose filter matches it, `+` standing
//!   for one level and `#` for all that follow;
//! - a retained message is kept, for whoever subscribes later;
//! - the three qualities of service are answered as the standard says;
//! - a client that asks for its session to be kept finds its subscriptions, and what came
//!   for it while it was away, when it comes back;
//! - a client that says nothing for one and a half times its keep-alive is taken for gone.
//!
//! The broker knows nothing of streams. Bytes come in by the number of a line, and what the
//! broker has to say to a line is collected for whoever owns the lines ([`Broker::take_out`],
//! [`Broker::take_closed`]). Time is the time of whoever is on the line, in microseconds.
//!
//! What is not here: passwords are taken as they come (as the Wi-Fi of the place takes any),
//! nothing is encrypted, and MQTT 5 is answered with "unacceptable protocol version", which
//! is how a client is told to try 3.1.1.

use std::collections::{BTreeMap, VecDeque};

/// The port a broker listens on.
pub const PORT: u16 = 1883;
/// The longest packet that is taken: far more than a sketch sends.
const PACKET_MOST: usize = 256 * 1024;
/// How many messages are remembered for whoever shows them, and how much of each.
const SEEN_MOST: usize = 80;
const SHOWN_MOST: usize = 240;
/// How many messages are kept for a client that is away and asked for that.
const KEPT_MOST: usize = 100;
/// How long a line may be open without saying who it is, in microseconds.
const NAMELESS_MOST: u64 = 10_000_000;

/// The kinds of packet: the upper half of the first byte.
mod kind {
    pub const CONNECT: u8 = 1;
    pub const CONNACK: u8 = 2;
    pub const PUBLISH: u8 = 3;
    pub const PUBACK: u8 = 4;
    pub const PUBREC: u8 = 5;
    pub const PUBREL: u8 = 6;
    pub const PUBCOMP: u8 = 7;
    pub const SUBSCRIBE: u8 = 8;
    pub const SUBACK: u8 = 9;
    pub const UNSUBSCRIBE: u8 = 10;
    pub const UNSUBACK: u8 = 11;
    pub const PINGREQ: u8 = 12;
    pub const PINGRESP: u8 = 13;
    pub const DISCONNECT: u8 = 14;
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Message {
    topic: String,
    payload: Vec<u8>,
    qos: u8,
}

struct Client {
    line: u64,
    /// Who is on the line, as its owner says: the name of a board.
    from: String,
    /// The name it gave when it connected. Empty until then.
    name: String,
    /// Bytes that came and are not a whole packet yet.
    pending: Vec<u8>,
    connected: bool,
    /// It asked for nothing to be kept once it is gone.
    clean: bool,
    /// Seconds. 0: it may be silent for ever.
    keep_alive: u16,
    /// When it was last heard, by its own clock.
    heard: u64,
    /// What is published when it goes without saying so, and whether that is retained.
    will: Option<(Message, bool)>,
    filters: Vec<(String, u8)>,
    next_id: u16,
    /// Sent with a quality above 0 and not acknowledged yet.
    unanswered: Vec<(u16, Message)>,
    /// The numbers of messages of quality 2 that came and are not released yet.
    held: Vec<u16>,
}

impl Client {
    fn label(&self) -> String {
        if self.name.is_empty() {
            self.from.clone()
        } else {
            format!("{} (\"{}\")", self.from, self.name)
        }
    }
}

/// What is kept of a client that is away.
struct Kept {
    name: String,
    filters: Vec<(String, u8)>,
    /// What waits for it, each with whether it was sent before and not acknowledged.
    waiting: VecDeque<(Message, bool)>,
}

/// A message that went through the broker, for whoever shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// Which it was, counted from 1.
    pub number: u64,
    /// Who published it: the name a client gave, or of whoever owns the broker.
    pub from: String,
    pub topic: String,
    /// The first of its payload, and how long all of it was.
    pub payload: Vec<u8>,
    pub length: usize,
    pub qos: u8,
    pub retain: bool,
    /// How many clients it was handed to.
    pub heard_by: usize,
    /// It is a last will: the broker published it for a client that went without a
    /// goodbye.
    pub will: bool,
}

/// A client that is connected.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClientView {
    pub name: String,
    /// Who it is, as the owner of its line says.
    pub from: String,
    /// What it subscribed to, each with the quality it asked for.
    pub filters: Vec<(String, u8)>,
    /// The topic of its last will, when it left one.
    pub will: Option<String>,
    pub keep_alive: u16,
}

/// The broker as it stands, for whoever shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrokerView {
    pub clients: Vec<ClientView>,
    /// The topics that have a retained message, each with the first of it.
    pub retained: Vec<(String, Vec<u8>)>,
    /// The last messages, the newest last.
    pub messages: Vec<Seen>,
    /// How many were published so far.
    pub count: u64,
    /// Whether anybody ever connected or published: without, there is nothing to show.
    pub used: bool,
    /// The port of the computer the broker is open on, when whoever owns it has opened it
    /// to the programs of the computer.
    pub open_on: Option<u16>,
}

#[derive(Default)]
pub struct Broker {
    clients: Vec<Client>,
    kept: Vec<Kept>,
    retained: BTreeMap<String, Message>,
    out: Vec<(u64, Vec<u8>)>,
    closed: Vec<u64>,
    seen: VecDeque<Seen>,
    said: Vec<String>,
    lines: u64,
    count: u64,
    nameless: u32,
    used: bool,
}

/// A packet: its first byte, the length of the rest (seven bits to a byte, the least
/// first), and the rest.
fn packet(first: u8, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 5);
    out.push(first);
    let mut length = body.len();
    loop {
        let mut byte = (length % 128) as u8;
        length /= 128;
        if length > 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if length == 0 {
            break;
        }
    }
    out.extend_from_slice(body);
    out
}

/// The two bytes of a number, the upper first.
fn number(body: &[u8], at: &mut usize) -> Option<u16> {
    let bytes = body.get(*at..*at + 2)?;
    *at += 2;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// Bytes with their length before them.
fn bytes(body: &[u8], at: &mut usize) -> Option<Vec<u8>> {
    let length = usize::from(number(body, at)?);
    let found = body.get(*at..*at + length)?;
    *at += length;
    Some(found.to_vec())
}

/// A text with its length before it. It must be UTF-8, with no zero in it.
fn text(body: &[u8], at: &mut usize) -> Option<String> {
    String::from_utf8(bytes(body, at)?).ok().filter(|text| !text.contains('\0'))
}

/// Whether a filter is written as filters are: `#` only as the last level, and `+` and `#`
/// alone in their level.
pub fn filter_ok(filter: &str) -> bool {
    if filter.is_empty() || filter.len() > 65_535 || filter.contains('\0') {
        return false;
    }
    let levels: Vec<&str> = filter.split('/').collect();
    levels.iter().enumerate().all(|(index, level)| match *level {
        "#" => index + 1 == levels.len(),
        "+" => true,
        other => !other.contains(['#', '+']),
    })
}

/// Whether a topic may be published on: it names one thing, so it has no `+` and no `#`.
pub fn topic_ok(topic: &str) -> bool {
    !topic.is_empty() && topic.len() <= 65_535 && !topic.contains(['+', '#', '\0'])
}

/// Whether a filter takes a topic. A topic that begins with `$` is the broker's own, and
/// is not taken by a filter that begins with `#` or `+`.
pub fn matches(filter: &str, topic: &str) -> bool {
    if topic.starts_with('$') && (filter.starts_with('#') || filter.starts_with('+')) {
        return false;
    }
    let mut wanted = filter.split('/');
    let mut given = topic.split('/');
    loop {
        match (wanted.next(), given.next()) {
            (Some("#"), _) => return true,
            (Some("+"), Some(_)) => {}
            (Some(level), Some(part)) if level == part => {}
            (None, None) => return true,
            _ => return false,
        }
    }
}

impl Broker {
    pub fn new() -> Self {
        Self::default()
    }

    fn at(&self, line: u64) -> Option<usize> {
        self.clients.iter().position(|client| client.line == line)
    }

    /// Somebody has come: `from` is who, for whoever shows it, and `now` their clock.
    /// Returns the number of their line.
    pub fn open(&mut self, from: &str, now: u64) -> u64 {
        self.lines += 1;
        self.used = true;
        self.clients.push(Client {
            line: self.lines,
            from: from.to_owned(),
            name: String::new(),
            pending: Vec::new(),
            connected: false,
            clean: true,
            keep_alive: 0,
            heard: now,
            will: None,
            filters: Vec::new(),
            next_id: 0,
            unanswered: Vec::new(),
            held: Vec::new(),
        });
        self.lines
    }

    /// What the broker has to say, each with the line it is for.
    pub fn take_out(&mut self) -> Vec<(u64, Vec<u8>)> {
        std::mem::take(&mut self.out)
    }

    /// The lines the broker has closed from its side.
    pub fn take_closed(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.closed)
    }

    /// What happened, in sentences, since this was last asked.
    pub fn take_said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.said)
    }

    /// Bytes from a line. They need not be whole packets: what is not whole waits.
    pub fn receive(&mut self, line: u64, data: &[u8], now: u64) {
        let Some(at) = self.at(line) else {
            return;
        };
        self.clients[at].pending.extend_from_slice(data);
        self.clients[at].heard = now;
        loop {
            let Some(at) = self.at(line) else {
                return;
            };
            let pending = &self.clients[at].pending;
            if pending.len() < 2 {
                return;
            }
            let mut length = 0usize;
            let mut used = 0;
            let mut whole = false;
            for (index, byte) in pending.iter().skip(1).take(4).enumerate() {
                length |= usize::from(byte & 0x7f) << (7 * index);
                used = index + 1;
                if byte & 0x80 == 0 {
                    whole = true;
                    break;
                }
            }
            if !whole {
                if used == 4 {
                    self.put_out(line, true, "sent a packet whose length cannot be read");
                }
                return;
            }
            if length > PACKET_MOST {
                self.put_out(line, true, "sent a packet that is too long");
                return;
            }
            let end = 1 + used + length;
            if pending.len() < end {
                return;
            }
            let first = pending[0];
            let body: Vec<u8> = pending[1 + used..end].to_vec();
            self.clients[at].pending.drain(..end);
            self.packet(line, first, &body);
        }
    }

    /// The line is gone, and nobody said goodbye on it: the stream was closed, or the
    /// board started again.
    pub fn gone(&mut self, line: u64) {
        self.put_out(line, true, "");
        self.closed.retain(|closed| *closed != line);
    }

    /// Looks whether a line has been silent for too long, by its own clock.
    pub fn check(&mut self, line: u64, now: u64) {
        let Some(at) = self.at(line) else {
            return;
        };
        let client = &self.clients[at];
        let silent = now.saturating_sub(client.heard);
        if !client.connected {
            if silent > NAMELESS_MOST {
                self.put_out(line, false, "did not say who it is");
            }
        } else if client.keep_alive > 0 && silent > u64::from(client.keep_alive) * 1_500_000 {
            let why = format!("said nothing for {:.0} s, and its keep-alive is {} s", silent as f64 * 1e-6, client.keep_alive);
            self.put_out(line, true, &why);
        }
    }

    /// Publishes as whoever owns the broker: what is typed at the bench.
    pub fn publish(&mut self, from: &str, topic: &str, payload: &[u8], qos: u8, retain: bool) -> Result<(), String> {
        if !topic_ok(topic) {
            return Err("A topic names one thing: it may not be empty, and has no + and no #.".to_owned());
        }
        if payload.len() > PACKET_MOST {
            return Err("That is more than a message carries here.".to_owned());
        }
        self.used = true;
        self.route(
            from,
            Message {
                topic: topic.to_owned(),
                payload: payload.to_vec(),
                qos: qos.min(2),
            },
            retain,
            false,
        );
        Ok(())
    }

    /// The name a line gave and what it subscribed to, once it has connected.
    pub fn client(&self, line: u64) -> Option<ClientView> {
        let client = &self.clients[self.at(line)?];
        client.connected.then(|| ClientView {
            name: client.name.clone(),
            from: client.from.clone(),
            filters: client.filters.clone(),
            will: client.will.as_ref().map(|(message, _)| message.topic.clone()),
            keep_alive: client.keep_alive,
        })
    }

    pub fn view(&self) -> BrokerView {
        BrokerView {
            clients: self.clients.iter().filter_map(|client| self.client(client.line)).collect(),
            retained: self.retained.values().map(|message| (message.topic.clone(), message.payload[..message.payload.len().min(SHOWN_MOST)].to_vec())).collect(),
            messages: self.seen.iter().cloned().collect(),
            count: self.count,
            used: self.used,
            open_on: None,
        }
    }

    // ----- what a client sends ----------------------------------------------------------

    fn packet(&mut self, line: u64, first: u8, body: &[u8]) {
        let Some(at) = self.at(line) else {
            return;
        };
        let connected = self.clients[at].connected;
        let (kind, flags) = (first >> 4, first & 0x0f);
        match (kind, flags) {
            (kind::CONNECT, 0) if !connected => self.connect(line, body),
            _ if !connected => self.put_out(line, false, "spoke before it said who it is"),
            (kind::PUBLISH, _) => self.published(line, flags, body),
            (kind::PUBACK | kind::PUBCOMP, 0) => {
                if let Some(id) = number(body, &mut 0) {
                    self.clients[at].unanswered.retain(|(each, _)| *each != id);
                }
            }
            (kind::PUBREC, 0) => {
                if let Some(id) = number(body, &mut 0) {
                    self.clients[at].unanswered.retain(|(each, _)| *each != id);
                    self.out.push((line, packet(kind::PUBREL << 4 | 2, &id.to_be_bytes())));
                }
            }
            (kind::PUBREL, 2) => {
                if let Some(id) = number(body, &mut 0) {
                    self.clients[at].held.retain(|each| *each != id);
                    self.out.push((line, packet(kind::PUBCOMP << 4, &id.to_be_bytes())));
                }
            }
            (kind::SUBSCRIBE, 2) => self.subscribe(line, body),
            (kind::UNSUBSCRIBE, 2) => self.unsubscribe(line, body),
            (kind::PINGREQ, 0) => self.out.push((line, packet(kind::PINGRESP << 4, &[]))),
            (kind::DISCONNECT, 0) => {
                // It said goodbye: its will is not published.
                self.clients[at].will = None;
                let who = self.clients[at].label();
                self.said.push(format!("{who} left the broker."));
                self.put_out(line, false, "");
            }
            _ => self.put_out(line, true, "sent what a client may not send"),
        }
    }

    fn connect(&mut self, line: u64, body: &[u8]) {
        let refuse = |broker: &mut Broker, code: u8, why: &str| {
            broker.out.push((line, packet(kind::CONNACK << 4, &[0, code])));
            broker.put_out(line, false, why);
        };
        let mut read = 0;
        let Some(protocol) = text(body, &mut read) else {
            return self.put_out(line, false, "did not speak MQTT");
        };
        if protocol != "MQTT" && protocol != "MQIsdp" {
            return self.put_out(line, false, "did not speak MQTT");
        }
        let (Some(&level), Some(&flags)) = (body.get(read), body.get(read + 1)) else {
            return self.put_out(line, false, "sent a greeting that is cut short");
        };
        read += 2;
        let Some(keep_alive) = number(body, &mut read) else {
            return self.put_out(line, false, "sent a greeting that is cut short");
        };
        if !matches!((protocol.as_str(), level), ("MQTT", 4) | ("MQIsdp", 3)) {
            return refuse(self, 1, &format!("speaks version {level} of MQTT, and the broker speaks 3.1.1 and 3.1"));
        }
        let clean = flags & 0x02 != 0;
        let has_will = flags & 0x04 != 0;
        let will_qos = (flags >> 3) & 3;
        let will_retain = flags & 0x20 != 0;
        if flags & 0x01 != 0 || will_qos == 3 || (!has_will && (will_qos != 0 || will_retain)) || (flags & 0x40 != 0 && flags & 0x80 == 0) {
            return self.put_out(line, false, "sent a greeting that is not as the standard has it");
        }
        let Some(mut name) = text(body, &mut read) else {
            return self.put_out(line, false, "sent a greeting that is cut short");
        };
        let mut will = None;
        if has_will {
            let (Some(topic), Some(payload)) = (text(body, &mut read), bytes(body, &mut read)) else {
                return self.put_out(line, false, "sent a greeting that is cut short");
            };
            if !topic_ok(&topic) {
                return self.put_out(line, false, "left a will on a topic that cannot be published on");
            }
            will = Some((
                Message {
                    topic,
                    payload,
                    qos: will_qos,
                },
                will_retain,
            ));
        }
        // A name and a password are taken as they come.
        if flags & 0x80 != 0 && text(body, &mut read).is_none() {
            return self.put_out(line, false, "sent a greeting that is cut short");
        }
        if flags & 0x40 != 0 && bytes(body, &mut read).is_none() {
            return self.put_out(line, false, "sent a greeting that is cut short");
        }
        if name.is_empty() {
            if !clean {
                return refuse(self, 2, "gave no name, and asked for its session to be kept");
            }
            self.nameless += 1;
            name = format!("kislap-{}", self.nameless);
        }
        // Two clients cannot have one name: the one who was there is put out.
        if let Some(other) = self.clients.iter().find(|client| client.connected && client.name == name).map(|client| client.line) {
            self.put_out(other, true, "was put out by another client that connected with its name");
        }
        // What was kept for this name: taken up again, or thrown away.
        let before = self.kept.iter().position(|kept| kept.name == name).map(|at| self.kept.remove(at));
        let Some(at) = self.at(line) else {
            return;
        };
        let client = &mut self.clients[at];
        client.name = name;
        client.connected = true;
        client.clean = clean;
        client.keep_alive = keep_alive;
        client.will = will;
        let mut waiting = VecDeque::new();
        let mut present = false;
        if let Some(kept) = before.filter(|_| !clean) {
            client.filters = kept.filters;
            waiting = kept.waiting;
            present = true;
        }
        let who = client.label();
        self.out.push((line, packet(kind::CONNACK << 4, &[u8::from(present), 0])));
        self.said.push(format!("{who} connected to the broker."));
        for (message, again) in waiting {
            self.send(at, &message, message.qos, false, again);
        }
    }

    fn published(&mut self, line: u64, flags: u8, body: &[u8]) {
        let qos = (flags >> 1) & 3;
        let retain = flags & 1 != 0;
        let mut read = 0;
        let topic = text(body, &mut read).filter(|topic| topic_ok(topic));
        let id = if qos > 0 { number(body, &mut read) } else { Some(0) };
        let (Some(topic), Some(id), true) = (topic, id, qos < 3) else {
            return self.put_out(line, true, "published what cannot be published");
        };
        let Some(at) = self.at(line) else {
            return;
        };
        let from = self.clients[at].name.clone();
        match qos {
            1 => self.out.push((line, packet(kind::PUBACK << 4, &id.to_be_bytes()))),
            2 => {
                self.out.push((line, packet(kind::PUBREC << 4, &id.to_be_bytes())));
                // The same message sent again, because the answer was not heard: it has
                // gone on already.
                if self.clients[at].held.contains(&id) {
                    return;
                }
                self.clients[at].held.push(id);
            }
            _ => {}
        }
        self.route(
            &from,
            Message {
                topic,
                payload: body[read..].to_vec(),
                qos,
            },
            retain,
            false,
        );
    }

    fn subscribe(&mut self, line: u64, body: &[u8]) {
        let mut read = 0;
        let Some(id) = number(body, &mut read) else {
            return self.put_out(line, true, "subscribed to nothing");
        };
        let mut asked: Vec<(String, u8)> = Vec::new();
        while read < body.len() {
            let (Some(filter), Some(&qos)) = (text(body, &mut read), body.get(read)) else {
                return self.put_out(line, true, "sent a subscription that is cut short");
            };
            read += 1;
            if qos > 2 {
                return self.put_out(line, true, "asked for a quality of service there is not");
            }
            asked.push((filter, qos));
        }
        let Some(at) = self.at(line) else {
            return;
        };
        if asked.is_empty() {
            return self.put_out(line, true, "subscribed to nothing");
        }
        let mut answer = id.to_be_bytes().to_vec();
        let mut taken: Vec<(String, u8)> = Vec::new();
        for (filter, qos) in asked {
            if !filter_ok(&filter) {
                // 0x80: this one was not taken.
                answer.push(0x80);
                let who = self.clients[at].label();
                self.said.push(format!("{who} asked for \"{filter}\", which is not written as a filter is."));
                continue;
            }
            answer.push(qos);
            let filters = &mut self.clients[at].filters;
            filters.retain(|(each, _)| *each != filter);
            filters.push((filter.clone(), qos));
            taken.push((filter, qos));
        }
        self.out.push((line, packet(kind::SUBACK << 4, &answer)));
        // What was retained on the topics it now listens to: handed over at once, marked
        // as retained.
        for (filter, qos) in taken {
            let kept: Vec<Message> = self.retained.values().filter(|message| matches(&filter, &message.topic)).cloned().collect();
            for message in kept {
                self.send(at, &message, message.qos.min(qos), true, false);
            }
        }
    }

    fn unsubscribe(&mut self, line: u64, body: &[u8]) {
        let mut read = 0;
        let (Some(id), Some(at)) = (number(body, &mut read), self.at(line)) else {
            return self.put_out(line, true, "sent a packet that is cut short");
        };
        let mut any = false;
        while read < body.len() {
            let Some(filter) = text(body, &mut read) else {
                return self.put_out(line, true, "sent a packet that is cut short");
            };
            self.clients[at].filters.retain(|(each, _)| *each != filter);
            any = true;
        }
        if !any {
            return self.put_out(line, true, "unsubscribed from nothing");
        }
        self.out.push((line, packet(kind::UNSUBACK << 4, &id.to_be_bytes())));
    }

    // ----- what the broker does -----------------------------------------------------------

    /// Takes a client off, and closes its line. Its session is kept if it asked for that,
    /// and its will is published when `with_will` is set.
    fn put_out(&mut self, line: u64, with_will: bool, why: &str) {
        let Some(at) = self.at(line) else {
            return;
        };
        let client = self.clients.remove(at);
        self.closed.push(line);
        if !why.is_empty() {
            self.said.push(format!("The broker closed the line of {}: it {why}.", client.label()));
        }
        if !client.connected {
            return;
        }
        if !client.clean {
            self.kept.retain(|kept| kept.name != client.name);
            self.kept.push(Kept {
                name: client.name.clone(),
                filters: client.filters,
                waiting: client.unanswered.into_iter().map(|(_, message)| (message, true)).collect(),
            });
        }
        if let Some((message, retain)) = client.will.filter(|_| with_will) {
            self.said.push(format!("\"{}\" is gone without a goodbye: its will is published on {}.", client.name, message.topic));
            self.route(&client.name, message, retain, true);
        }
    }

    /// Hands a message to everyone whose filter takes its topic. `will` says that it is
    /// the last will of `from`, published for it.
    fn route(&mut self, from: &str, message: Message, retain: bool, will: bool) {
        if retain {
            // An empty message that is to be retained takes away what was.
            if message.payload.is_empty() {
                self.retained.remove(&message.topic);
            } else {
                self.retained.insert(message.topic.clone(), message.clone());
            }
        }
        let best = |filters: &[(String, u8)]| filters.iter().filter(|(filter, _)| matches(filter, &message.topic)).map(|(_, qos)| *qos).max();
        let mut heard_by = 0;
        for at in 0..self.clients.len() {
            if !self.clients[at].connected {
                continue;
            }
            if let Some(asked) = best(&self.clients[at].filters) {
                heard_by += 1;
                self.send(at, &message, message.qos.min(asked), false, false);
            }
        }
        // Those who are away and asked to be kept for: only what is to arrive for certain.
        for kept in &mut self.kept {
            if let Some(asked) = best(&kept.filters) {
                let qos = message.qos.min(asked);
                if qos > 0 && kept.waiting.len() < KEPT_MOST {
                    kept.waiting.push_back((Message { qos, ..message.clone() }, false));
                }
            }
        }
        self.count += 1;
        if self.seen.len() >= SEEN_MOST {
            self.seen.pop_front();
        }
        self.seen.push_back(Seen {
            number: self.count,
            from: from.to_owned(),
            length: message.payload.len(),
            payload: message.payload[..message.payload.len().min(SHOWN_MOST)].to_vec(),
            topic: message.topic,
            qos: message.qos,
            retain,
            heard_by,
            will,
        });
    }

    /// Sends a message down the line of a client.
    fn send(&mut self, at: usize, message: &Message, qos: u8, retain: bool, again: bool) {
        let client = &mut self.clients[at];
        let mut body = Vec::with_capacity(message.topic.len() + message.payload.len() + 4);
        body.extend_from_slice(&(message.topic.len() as u16).to_be_bytes());
        body.extend_from_slice(message.topic.as_bytes());
        if qos > 0 {
            client.next_id = if client.next_id == u16::MAX { 1 } else { client.next_id + 1 };
            body.extend_from_slice(&client.next_id.to_be_bytes());
            if client.unanswered.len() < KEPT_MOST {
                client.unanswered.push((client.next_id, Message { qos, ..message.clone() }));
            }
        }
        body.extend_from_slice(&message.payload);
        let first = kind::PUBLISH << 4 | u8::from(again) << 3 | qos << 1 | u8::from(retain);
        let line = client.line;
        self.out.push((line, packet(first, &body)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_length(text: &[u8]) -> Vec<u8> {
        let mut out = (text.len() as u16).to_be_bytes().to_vec();
        out.extend_from_slice(text);
        out
    }

    /// The greeting of a client: its name, whether it wants a clean session, its
    /// keep-alive, and its will as (topic, message, quality, retained).
    fn greeting(name: &str, clean: bool, keep_alive: u16, will: Option<(&str, &str, u8, bool)>) -> Vec<u8> {
        let mut body = with_length(b"MQTT");
        let mut flags = u8::from(clean) << 1;
        if let Some((_, _, qos, retain)) = will {
            flags |= 0x04 | qos << 3 | u8::from(retain) << 5;
        }
        body.extend_from_slice(&[4, flags]);
        body.extend_from_slice(&keep_alive.to_be_bytes());
        body.extend_from_slice(&with_length(name.as_bytes()));
        if let Some((topic, message, ..)) = will {
            body.extend_from_slice(&with_length(topic.as_bytes()));
            body.extend_from_slice(&with_length(message.as_bytes()));
        }
        packet(kind::CONNECT << 4, &body)
    }

    fn publishing(topic: &str, payload: &str, qos: u8, retain: bool, id: u16) -> Vec<u8> {
        let mut body = with_length(topic.as_bytes());
        if qos > 0 {
            body.extend_from_slice(&id.to_be_bytes());
        }
        body.extend_from_slice(payload.as_bytes());
        packet(kind::PUBLISH << 4 | qos << 1 | u8::from(retain), &body)
    }

    fn subscribing(id: u16, filters: &[(&str, u8)]) -> Vec<u8> {
        let mut body = id.to_be_bytes().to_vec();
        for (filter, qos) in filters {
            body.extend_from_slice(&with_length(filter.as_bytes()));
            body.push(*qos);
        }
        packet(kind::SUBSCRIBE << 4 | 2, &body)
    }

    /// A client of the tests: what the broker sent down its line so far.
    struct Guest {
        line: u64,
        heard: Vec<u8>,
        open: bool,
    }

    fn settle(broker: &mut Broker, guests: &mut [&mut Guest]) {
        for (line, data) in broker.take_out() {
            if let Some(guest) = guests.iter_mut().find(|guest| guest.line == line) {
                guest.heard.extend_from_slice(&data);
            }
        }
        for line in broker.take_closed() {
            if let Some(guest) = guests.iter_mut().find(|guest| guest.line == line) {
                guest.open = false;
            }
        }
    }

    fn join(broker: &mut Broker, name: &str) -> Guest {
        let mut guest = Guest {
            line: broker.open(&format!("board-{name}"), 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(guest.line, &greeting(name, true, 15, None), 0);
        settle(broker, &mut [&mut guest]);
        assert_eq!(std::mem::take(&mut guest.heard), [0x20, 2, 0, 0], "{name} is greeted");
        guest
    }

    #[test]
    fn filters_take_topics_as_the_standard_says() {
        for (filter, topic, takes) in [
            ("sport/tennis/player1/#", "sport/tennis/player1", true),
            ("sport/tennis/player1/#", "sport/tennis/player1/ranking", true),
            ("sport/tennis/player1/#", "sport/tennis/player1/score/wimbledon", true),
            ("sport/#", "sport", true),
            ("#", "anything/at/all", true),
            ("sport/tennis/+", "sport/tennis/player1", true),
            ("sport/tennis/+", "sport/tennis/player1/ranking", false),
            ("sport/+", "sport", false),
            ("sport/+", "sport/", true),
            ("+/+", "/finance", true),
            ("/+", "/finance", true),
            ("+", "/finance", false),
            ("#", "$SYS/broker/clients", false),
            ("+/monitor/Clients", "$SYS/monitor/Clients", false),
            ("$SYS/#", "$SYS/broker/clients", true),
            ("kislap/lamp", "kislap/lamp", true),
            ("kislap/lamp", "kislap/Lamp", false),
            ("kislap/lamp", "kislap/lamp/state", false),
        ] {
            assert_eq!(matches(filter, topic), takes, "{filter} and {topic}");
        }
        for (filter, good) in [("a/#", true), ("#", true), ("a/+/b", true), ("+", true), ("a/#/b", false), ("a#", false), ("a/b+", false), ("", false)] {
            assert_eq!(filter_ok(filter), good, "{filter}");
        }
        assert!(topic_ok("a/b") && !topic_ok("a/+") && !topic_ok("a/#") && !topic_ok(""));
    }

    #[test]
    fn what_is_published_goes_to_those_who_asked_for_it_and_to_no_others() {
        let mut broker = Broker::new();
        let mut lamp = join(&mut broker, "lamp");
        let mut wall = join(&mut broker, "wall");
        let mut deaf = join(&mut broker, "deaf");
        broker.receive(lamp.line, &subscribing(1, &[("house/+/lamp", 0)]), 0);
        broker.receive(wall.line, &subscribing(7, &[("house/#", 1), ("nothing", 0)]), 0);
        settle(&mut broker, &mut [&mut lamp, &mut wall, &mut deaf]);
        assert_eq!(std::mem::take(&mut lamp.heard), [0x90, 3, 0, 1, 0]);
        assert_eq!(std::mem::take(&mut wall.heard), [0x90, 4, 0, 7, 1, 0]);

        broker.receive(deaf.line, &publishing("house/kitchen/lamp", "on", 0, false, 0), 0);
        broker.receive(deaf.line, &publishing("house/kitchen/door", "open", 0, false, 0), 0);
        settle(&mut broker, &mut [&mut lamp, &mut wall, &mut deaf]);
        assert_eq!(lamp.heard, publishing("house/kitchen/lamp", "on", 0, false, 0));
        let mut both = publishing("house/kitchen/lamp", "on", 0, false, 0);
        both.extend_from_slice(&publishing("house/kitchen/door", "open", 0, false, 0));
        assert_eq!(wall.heard, both);
        assert!(deaf.heard.is_empty(), "who published and did not subscribe hears nothing");

        let view = broker.view();
        assert_eq!(view.count, 2);
        assert_eq!((view.messages[0].from.as_str(), view.messages[0].topic.as_str(), view.messages[0].heard_by), ("deaf", "house/kitchen/lamp", 2));
        assert_eq!(view.messages[1].heard_by, 1);
        assert_eq!(view.clients.len(), 3);
        assert_eq!(view.clients[1].filters, [("house/#".to_owned(), 1), ("nothing".to_owned(), 0)]);
        assert_eq!(view.clients[1].from, "board-wall");
    }

    #[test]
    fn a_retained_message_waits_for_whoever_subscribes_and_an_empty_one_takes_it_away() {
        let mut broker = Broker::new();
        let mut sensor = join(&mut broker, "sensor");
        broker.receive(sensor.line, &publishing("room/light", "71", 0, true, 0), 0);
        broker.receive(sensor.line, &publishing("room/light", "64", 0, true, 0), 0);
        let mut late = join(&mut broker, "late");
        broker.receive(late.line, &subscribing(2, &[("room/#", 0)]), 0);
        settle(&mut broker, &mut [&mut sensor, &mut late]);
        let mut wanted = vec![0x90, 3, 0, 2, 0];
        // The last that was retained, with the mark that says it is an old one.
        wanted.extend_from_slice(&publishing("room/light", "64", 0, true, 0));
        assert_eq!(std::mem::take(&mut late.heard), wanted);
        assert_eq!(broker.view().retained, [("room/light".to_owned(), b"64".to_vec())]);

        // As it happens, it arrives without the mark.
        broker.receive(sensor.line, &publishing("room/light", "58", 0, true, 0), 0);
        settle(&mut broker, &mut [&mut sensor, &mut late]);
        assert_eq!(std::mem::take(&mut late.heard), publishing("room/light", "58", 0, false, 0));

        broker.receive(sensor.line, &publishing("room/light", "", 0, true, 0), 0);
        assert!(broker.view().retained.is_empty());
        let mut later = join(&mut broker, "later");
        broker.receive(later.line, &subscribing(3, &[("room/#", 0)]), 0);
        settle(&mut broker, &mut [&mut later]);
        assert_eq!(later.heard, [0x90, 3, 0, 3, 0]);
    }

    #[test]
    fn each_quality_of_service_is_answered_and_the_lower_of_the_two_is_delivered() {
        let mut broker = Broker::new();
        let mut speaker = join(&mut broker, "speaker");
        let mut once = join(&mut broker, "once");
        let mut surely = join(&mut broker, "surely");
        broker.receive(once.line, &subscribing(1, &[("t", 0)]), 0);
        broker.receive(surely.line, &subscribing(1, &[("t", 2)]), 0);
        settle(&mut broker, &mut [&mut speaker, &mut once, &mut surely]);
        once.heard.clear();
        surely.heard.clear();

        broker.receive(speaker.line, &publishing("t", "a", 1, false, 10), 0);
        settle(&mut broker, &mut [&mut speaker, &mut once, &mut surely]);
        assert_eq!(std::mem::take(&mut speaker.heard), [0x40, 2, 0, 10], "quality 1 is acknowledged");
        assert_eq!(std::mem::take(&mut once.heard), publishing("t", "a", 0, false, 0));
        assert_eq!(std::mem::take(&mut surely.heard), publishing("t", "a", 1, false, 1));
        broker.receive(surely.line, &[0x40, 2, 0, 1], 0);

        // Quality 2: received, released, complete. Sent twice, it goes on once.
        broker.receive(speaker.line, &publishing("t", "b", 2, false, 11), 0);
        broker.receive(speaker.line, &publishing("t", "b", 2, false, 11), 0);
        settle(&mut broker, &mut [&mut speaker, &mut once, &mut surely]);
        assert_eq!(std::mem::take(&mut speaker.heard), [0x50, 2, 0, 11, 0x50, 2, 0, 11]);
        assert_eq!(std::mem::take(&mut once.heard), publishing("t", "b", 0, false, 0));
        assert_eq!(std::mem::take(&mut surely.heard), publishing("t", "b", 2, false, 2));
        broker.receive(speaker.line, &[0x62, 2, 0, 11], 0);
        broker.receive(surely.line, &[0x50, 2, 0, 2], 0);
        settle(&mut broker, &mut [&mut speaker, &mut once, &mut surely]);
        assert_eq!(speaker.heard, [0x70, 2, 0, 11]);
        assert_eq!(surely.heard, [0x62, 2, 0, 2]);
        assert_eq!(broker.view().count, 2);
    }

    #[test]
    fn a_will_is_published_when_a_client_goes_without_a_goodbye_and_not_when_it_says_one() {
        let mut broker = Broker::new();
        let mut watch = join(&mut broker, "watch");
        broker.receive(watch.line, &subscribing(1, &[("status/#", 0)]), 0);
        settle(&mut broker, &mut [&mut watch]);
        watch.heard.clear();

        let rude = broker.open("board-rude", 0);
        broker.receive(rude, &greeting("rude", true, 15, Some(("status/rude", "gone", 0, true))), 0);
        let polite = broker.open("board-polite", 0);
        broker.receive(polite, &greeting("polite", true, 15, Some(("status/polite", "gone", 0, false))), 0);
        assert_eq!(broker.view().clients[1].will.as_deref(), Some("status/rude"));
        broker.receive(polite, &[0xE0, 0], 0);
        broker.gone(rude);
        settle(&mut broker, &mut [&mut watch]);
        assert_eq!(watch.heard, publishing("status/rude", "gone", 0, false, 0));
        assert_eq!(broker.view().retained.len(), 1, "the will was to be retained");
        let last = broker.view().messages.last().cloned().unwrap();
        assert_eq!((last.from.as_str(), last.will, last.heard_by), ("rude", true, 1));
        assert_eq!(broker.view().clients.len(), 1);
        // The broker closed the line of the one who said goodbye; the other was gone already.
        assert!(broker.take_closed().is_empty());
    }

    #[test]
    fn a_client_that_is_silent_for_too_long_is_taken_for_gone() {
        let mut broker = Broker::new();
        let mut watch = join(&mut broker, "watch");
        broker.receive(watch.line, &subscribing(1, &[("status", 0)]), 0);
        settle(&mut broker, &mut [&mut watch]);
        watch.heard.clear();
        let mut quiet = Guest {
            line: broker.open("board-quiet", 1_000_000),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(quiet.line, &greeting("quiet", true, 10, Some(("status", "quiet is gone", 0, false))), 1_000_000);
        // A ping within the time keeps it.
        broker.check(quiet.line, 15_000_000);
        broker.receive(quiet.line, &[0xC0, 0], 15_000_000);
        broker.check(quiet.line, 29_000_000);
        settle(&mut broker, &mut [&mut watch, &mut quiet]);
        assert!(quiet.open);
        assert_eq!(quiet.heard, [0x20, 2, 0, 0, 0xD0, 0]);
        assert!(watch.heard.is_empty());
        // One and a half times ten seconds after it was last heard, it is put out.
        broker.check(quiet.line, 30_100_000);
        settle(&mut broker, &mut [&mut watch, &mut quiet]);
        assert!(!quiet.open);
        assert_eq!(watch.heard, publishing("status", "quiet is gone", 0, false, 0));
        assert!(broker.take_said().iter().any(|line| line.contains("said nothing for 15 s")));

        // One that never says who it is: put out after ten seconds.
        let mut nobody = Guest {
            line: broker.open("board-nobody", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.check(nobody.line, 9_000_000);
        broker.check(nobody.line, 10_000_001);
        settle(&mut broker, &mut [&mut nobody]);
        assert!(!nobody.open);
    }

    #[test]
    fn a_session_that_was_to_be_kept_has_its_filters_and_what_came_meanwhile() {
        let mut broker = Broker::new();
        let mut speaker = join(&mut broker, "speaker");
        let first = broker.open("board-keeper", 0);
        broker.receive(first, &greeting("keeper", false, 15, None), 0);
        broker.receive(first, &subscribing(1, &[("news", 1), ("chatter", 0)]), 0);
        // One that is sent to it and that it never acknowledges, and then it is gone.
        broker.receive(speaker.line, &publishing("news", "fog", 1, false, 4), 0);
        broker.gone(first);
        broker.take_out();
        // While it is away: one that must arrive, and two that need not.
        broker.receive(speaker.line, &publishing("news", "rain", 1, false, 5), 0);
        broker.receive(speaker.line, &publishing("chatter", "hm", 0, false, 0), 0);
        broker.receive(speaker.line, &publishing("news", "sun", 0, false, 0), 0);

        let mut back = Guest {
            line: broker.open("board-keeper", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(back.line, &greeting("keeper", false, 15, None), 0);
        settle(&mut broker, &mut [&mut speaker, &mut back]);
        // "Your session was kept"; then what it had not acknowledged, marked as sent
        // again; then what came while it was away.
        let mut wanted = vec![0x20, 2, 1, 0];
        let mut again = publishing("news", "fog", 1, false, 1);
        again[0] |= 0x08;
        wanted.extend_from_slice(&again);
        wanted.extend_from_slice(&publishing("news", "rain", 1, false, 2));
        assert_eq!(std::mem::take(&mut back.heard), wanted);
        // Its filters are still there.
        broker.receive(speaker.line, &publishing("chatter", "well", 0, false, 0), 0);
        settle(&mut broker, &mut [&mut speaker, &mut back]);
        assert_eq!(back.heard, publishing("chatter", "well", 0, false, 0));

        // A clean session throws away what was kept.
        broker.gone(back.line);
        let mut fresh = Guest {
            line: broker.open("board-keeper", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(fresh.line, &greeting("keeper", true, 15, None), 0);
        broker.receive(speaker.line, &publishing("news", "wind", 1, false, 6), 0);
        settle(&mut broker, &mut [&mut speaker, &mut fresh]);
        assert_eq!(fresh.heard, [0x20, 2, 0, 0]);
    }

    #[test]
    fn packets_may_come_in_pieces_and_several_at_once() {
        let mut broker = Broker::new();
        let mut guest = Guest {
            line: broker.open("board", 0),
            heard: Vec::new(),
            open: true,
        };
        let mut all = greeting("pieces", true, 15, None);
        all.extend_from_slice(&subscribing(1, &[("echo", 0)]));
        // A payload long enough for its length to need two bytes.
        let long = "x".repeat(300);
        all.extend_from_slice(&publishing("echo", &long, 0, false, 0));
        for byte in &all {
            broker.receive(guest.line, &[*byte], 0);
        }
        broker.receive(guest.line, &[publishing("echo", "one", 0, false, 0), publishing("echo", "two", 0, false, 0)].concat(), 0);
        settle(&mut broker, &mut [&mut guest]);
        let mut wanted = vec![0x20, 2, 0, 0, 0x90, 3, 0, 1, 0];
        wanted.extend_from_slice(&publishing("echo", &long, 0, false, 0));
        wanted.extend_from_slice(&publishing("echo", "one", 0, false, 0));
        wanted.extend_from_slice(&publishing("echo", "two", 0, false, 0));
        assert_eq!(guest.heard, wanted);
        // The long one is shown cut short, with its true length.
        let view = broker.view();
        assert_eq!((view.messages[0].payload.len(), view.messages[0].length), (SHOWN_MOST, 300));
    }

    #[test]
    fn what_is_not_as_the_standard_has_it_closes_the_line() {
        let mut broker = Broker::new();
        // Speaking before the greeting.
        let mut early = Guest {
            line: broker.open("board-early", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(early.line, &publishing("a", "b", 0, false, 0), 0);
        settle(&mut broker, &mut [&mut early]);
        // A topic with a wildcard in it.
        let mut wild = join(&mut broker, "wild");
        broker.receive(wild.line, &publishing("a/+", "b", 0, false, 0), 0);
        settle(&mut broker, &mut [&mut wild]);
        // MQTT 5: told that this version is not spoken here.
        let mut newer = Guest {
            line: broker.open("board-newer", 0),
            heard: Vec::new(),
            open: true,
        };
        let mut five = greeting("newer", true, 15, None);
        five[8] = 5;
        broker.receive(newer.line, &five, 0);
        // No name, and a session to be kept: the name is refused.
        let mut nameless = Guest {
            line: broker.open("board-nameless", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(nameless.line, &greeting("", false, 15, None), 0);
        // No name and a clean session: it is given one.
        let mut given = Guest {
            line: broker.open("board-given", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(given.line, &greeting("", true, 15, None), 0);
        settle(&mut broker, &mut [&mut newer, &mut nameless, &mut given]);
        // A filter that is not one is refused by itself, and the line stays.
        let mut odd = join(&mut broker, "odd");
        broker.receive(odd.line, &subscribing(4, &[("a/#/b", 0), ("a/#", 1)]), 0);
        settle(&mut broker, &mut [&mut odd]);
        assert!(!early.open && early.heard.is_empty());
        assert!(!wild.open);
        assert!(!newer.open);
        assert_eq!(newer.heard, [0x20, 2, 0, 1]);
        assert!(!nameless.open);
        assert_eq!(nameless.heard, [0x20, 2, 0, 2]);
        assert!(given.open);
        assert_eq!(given.heard, [0x20, 2, 0, 0]);
        assert!(odd.open);
        assert_eq!(odd.heard, [0x90, 4, 0, 4, 0x80, 1]);
        let names: Vec<String> = broker.view().clients.iter().map(|client| client.name.clone()).collect();
        assert_eq!(names, ["kislap-1", "odd"]);
    }

    #[test]
    fn a_second_client_with_the_same_name_puts_the_first_out() {
        let mut broker = Broker::new();
        let mut watch = join(&mut broker, "watch");
        broker.receive(watch.line, &subscribing(1, &[("status", 0)]), 0);
        let mut first = Guest {
            line: broker.open("board-a", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(first.line, &greeting("twin", true, 15, Some(("status", "twin is gone", 0, false))), 0);
        let mut second = Guest {
            line: broker.open("board-b", 0),
            heard: Vec::new(),
            open: true,
        };
        broker.receive(second.line, &greeting("twin", true, 15, None), 0);
        settle(&mut broker, &mut [&mut watch, &mut first, &mut second]);
        assert!(!first.open && second.open);
        assert_eq!(second.heard, [0x20, 2, 0, 0]);
        assert!(watch.heard.ends_with(&publishing("status", "twin is gone", 0, false, 0)));
        let view = broker.view();
        assert_eq!(view.clients.iter().filter(|client| client.name == "twin").count(), 1);
        assert_eq!(view.clients.iter().find(|client| client.name == "twin").map(|client| client.from.as_str()), Some("board-b"));
    }

    #[test]
    fn what_is_typed_at_the_bench_is_published_like_any_other() {
        let mut broker = Broker::new();
        assert!(!broker.view().used);
        let mut lamp = join(&mut broker, "lamp");
        broker.receive(lamp.line, &subscribing(1, &[("kislap/lamp", 0)]), 0);
        settle(&mut broker, &mut [&mut lamp]);
        lamp.heard.clear();
        assert!(broker.publish("the bench", "kislap/lamp", b"on", 0, false).is_ok());
        assert!(broker.publish("the bench", "kislap/+", b"on", 0, false).is_err());
        assert!(broker.publish("the bench", "", b"on", 0, false).is_err());
        settle(&mut broker, &mut [&mut lamp]);
        assert_eq!(lamp.heard, publishing("kislap/lamp", "on", 0, false, 0));
        let view = broker.view();
        assert!(view.used);
        assert_eq!((view.messages[0].from.as_str(), view.messages[0].payload.as_slice()), ("the bench", b"on".as_slice()));
    }
}
