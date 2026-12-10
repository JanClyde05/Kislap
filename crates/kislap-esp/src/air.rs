//! The air: what the radios of the boards of one circuit share.
//!
//! A sketch reaches its radio through one call of the chip ([`crate::machine::call::RADIO`]),
//! and the chip hands what is asked to the air it is in. The air has:
//!
//! - **the Wi-Fi of the place**. Unless it is given one name, it answers to any name and
//!   any password: a sketch written for the network at home joins here as it is. Every
//!   board that joins gets an address, and the boards reach each other by it;
//! - **the networks boards make themselves** (`WiFi.softAP`), which other boards can join;
//! - **streams and packets** (TCP and UDP) between the boards, with nothing of the
//!   computer's own network in between;
//! - **what stands for the internet when there is none**: a clock that answers as a time
//!   server does, a small web server at the gateway (`http://kislap.test/`), and an MQTT
//!   broker at its port 1883 ([`crate::broker`]), which also answers in place of a broker
//!   outside for as long as the outside is not to be reached;
//! - **ESP-NOW**: frames from board to board by their addresses, with whether they arrived;
//! - **the way outside**, when it is allowed: a stream to a real server is a stream of the
//!   computer, and a board's own server can be opened to the browser of the computer.
//!
//! Nothing here is the radio as silicon: no channels that fade, no frames lost to the
//! distance. What a sketch sees through the Arduino classes is what it would see on a bench
//! where every board is near the router.

use crate::broker::{self, Broker, BrokerView};
use crate::machine::{RadioAnswer, RadioRequest, World};
use std::collections::VecDeque;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// What a sketch can ask of its radio: the same list as `kislap_host.h` of the core.
pub mod ask {
    /// Names the routine of the sketch's own system that is run when there is news.
    pub const ROUTINE: u32 = 1;
    /// The next piece of news: its kind, and its bytes.
    pub const NEWS: u32 = 2;
    /// The hour of the world: eight bytes, microseconds since 1970.
    pub const CLOCK: u32 = 3;
    pub const WIFI_MODE: u32 = 10;
    pub const WIFI_BEGIN: u32 = 11;
    pub const WIFI_STATUS: u32 = 12;
    pub const WIFI_DISCONNECT: u32 = 13;
    pub const WIFI_INFO: u32 = 14;
    pub const WIFI_HOSTNAME: u32 = 15;
    pub const WIFI_SCAN: u32 = 16;
    pub const WIFI_AP_BEGIN: u32 = 17;
    pub const WIFI_AP_END: u32 = 18;
    pub const WIFI_AP_INFO: u32 = 19;
    pub const WIFI_CONFIG: u32 = 20;
    pub const NET_RESOLVE: u32 = 30;
    pub const TCP_CONNECT: u32 = 31;
    pub const TCP_WRITE: u32 = 32;
    pub const TCP_AVAILABLE: u32 = 33;
    pub const TCP_READ: u32 = 34;
    pub const TCP_STATE: u32 = 35;
    pub const TCP_CLOSE: u32 = 36;
    pub const TCP_PEER: u32 = 37;
    pub const TCP_LISTEN: u32 = 38;
    pub const TCP_ACCEPT: u32 = 39;
    pub const UDP_OPEN: u32 = 45;
    pub const UDP_SEND: u32 = 46;
    pub const UDP_NEXT: u32 = 47;
    pub const UDP_READ: u32 = 48;
    pub const UDP_CLOSE: u32 = 49;
    pub const NOW_BEGIN: u32 = 60;
    pub const NOW_END: u32 = 61;
    pub const NOW_SEND: u32 = 62;
}

/// How a board stands with the Wi-Fi it asked for: the numbers of `wl_status_t`.
pub mod status {
    pub const IDLE: u8 = 0;
    pub const NO_SSID: u8 = 1;
    pub const CONNECTED: u8 = 3;
    pub const FAILED: u8 = 4;
    pub const LOST: u8 = 5;
    pub const DISCONNECTED: u8 = 6;
    pub const STOPPED: u8 = 254;
}

/// The news a sketch is told of its Wi-Fi: the numbers of `arduino_event_id_t`.
pub mod event {
    pub const STA_START: u32 = 110;
    pub const STA_STOP: u32 = 111;
    pub const STA_CONNECTED: u32 = 112;
    pub const STA_DISCONNECTED: u32 = 113;
    pub const STA_GOT_IP: u32 = 115;
    pub const STA_LOST_IP: u32 = 117;
    pub const AP_START: u32 = 130;
    pub const AP_STOP: u32 = 131;
    pub const AP_STACONNECTED: u32 = 132;
    pub const AP_STADISCONNECTED: u32 = 133;
    pub const AP_STAIPASSIGNED: u32 = 134;
}

/// The kinds of news: what [`ask::NEWS`] answers with.
pub mod news {
    pub const WIFI: i32 = 1;
    pub const NOW_RECEIVED: i32 = 2;
    pub const NOW_SENT: i32 = 3;
}

/// The gateway of the Wi-Fi of the place, which is also what stands for the internet.
pub const GATEWAY: [u8; 4] = [10, 77, 0, 1];
/// The address a board has on the network it makes itself.
pub const AP_ADDRESS: [u8; 4] = [192, 168, 4, 1];
const MASK: [u8; 4] = [255, 255, 255, 0];
/// The names that mean the gateway. The last two are for what speaks MQTT.
const GATEWAY_NAMES: [&str; 5] = ["kislap.test", "kislap.local", "router.kislap", "broker.kislap.test", "mqtt.kislap.test"];
/// The most that waits to be read on one stream or one socket of packets.
const INBOX_MOST: usize = 256 * 1024;
const PACKETS_MOST: usize = 64;
/// The longest a frame of ESP-NOW may be.
pub const NOW_MOST: usize = 250;
/// Who a client of the broker is said to be when it is a program of the computer and not
/// the sketch of a board.
pub const COMPUTER: &str = "this computer";

const STA: u8 = 1;
const AP: u8 = 2;

/// What of the world outside Kislap a sketch may reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outside {
    /// Servers on the internet.
    pub internet: bool,
    /// The computer itself and the network it is on: other machines in the room.
    pub own_network: bool,
}

impl Outside {
    pub const NONE: Outside = Outside { internet: false, own_network: false };
    pub const ALL: Outside = Outside { internet: true, own_network: true };

    fn any(self) -> bool {
        self.internet || self.own_network
    }

    /// Whether an address may be reached.
    fn allows(self, address: IpAddr) -> bool {
        match address {
            IpAddr::V4(ip) => {
                let o = ip.octets();
                let near = ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || (o[0] == 100 && (64..128).contains(&o[1]));
                if near {
                    self.own_network
                } else {
                    self.internet
                }
            }
            IpAddr::V6(ip) => {
                let first = ip.segments()[0];
                let near = ip.is_loopback() || ip.is_unspecified() || first & 0xfe00 == 0xfc00 || first & 0xffc0 == 0xfe80;
                if near {
                    self.own_network
                } else {
                    self.internet
                }
            }
        }
    }
}

/// The addresses a board has on a network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lease {
    ip: [u8; 4],
    gateway: [u8; 4],
    mask: [u8; 4],
    dns: [u8; 4],
}

/// Which network: the Wi-Fi of the place, or the one a board makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Net {
    Place,
    Board(usize),
}

/// What a board asked to join, and how that goes.
#[derive(Clone, Debug)]
struct Join {
    ssid: String,
    pass: String,
    /// When it is decided, in the board's microseconds, and how.
    done_at: u64,
    result: u8,
    lease: Lease,
    net: Net,
}

/// The network a board makes itself.
#[derive(Clone, Debug)]
struct Hotspot {
    ssid: String,
    pass: String,
    channel: u8,
    hidden: bool,
}

struct Packet {
    from: ([u8; 4], u16),
    data: Vec<u8>,
}

/// What a stream is joined to.
enum Link {
    /// A stream of a board of this air: the board, and its handle there.
    Inner(usize, usize),
    /// A stream of the computer, to the world outside.
    Outer(TcpStream),
    /// Something the air answers itself: what was asked of it so far.
    Gateway(Vec<u8>),
    /// The broker of the air: the number of the line there.
    Broker(u64),
    Closed,
}

/// A line to the broker of the air: whose stream it is, and what its sketch asked for.
struct BrokerLine {
    line: u64,
    board: usize,
    handle: usize,
    asked: String,
    /// The sketch asked for a broker outside Kislap, and this one answers in its place.
    stands_in: bool,
}

struct Stream {
    link: Link,
    inbox: VecDeque<u8>,
    remote: ([u8; 4], u16),
    local: ([u8; 4], u16),
    /// The other end has closed: what is in the inbox can still be read.
    ended: bool,
}

struct Listener {
    port: u16,
    /// Streams that were made for those who came, and wait to be taken.
    waiting: VecDeque<usize>,
    /// The same server opened to the computer itself, and at which address of it.
    outer: Option<(TcpListener, SocketAddr)>,
}

struct Datagram {
    port: u16,
    inbox: VecDeque<Packet>,
    /// The packet being read, and how far.
    current: Option<(Packet, usize)>,
    outer: Option<UdpSocket>,
}

enum Socket {
    Stream(Stream),
    Listener(Listener),
    Datagram(Datagram),
}

/// Something asked of the world outside that has not answered yet.
struct Wait {
    key: u64,
    began: Instant,
    kind: Waiting,
}

enum Waiting {
    Dial(Receiver<Result<(TcpStream, [u8; 4]), String>>),
    Resolve(Receiver<Option<[u8; 4]>>),
    /// Nothing will answer: the call gives up at this time of the chip.
    Nobody(u64),
}

struct Station {
    mac: [u8; 6],
    /// Whether the chip has Wi-Fi at all.
    wifi: bool,
    mode: u8,
    hostname: String,
    join: Option<Join>,
    /// The addresses a sketch has set itself (`WiFi.config`).
    fixed: Option<Lease>,
    hotspot: Option<Hotspot>,
    sockets: Vec<Option<Socket>>,
    /// News not yet told, each with the time of the chip from which it may be.
    news: VecDeque<(u64, i32, Vec<u8>)>,
    now: bool,
    now_sent: u32,
    now_received: u32,
    waits: Vec<Wait>,
    /// The time of the chip when it was last heard of.
    micros: u64,
    sent: u64,
    received: u64,
    /// A sketch asked for something outside while that was not allowed.
    wants_outside: bool,
    next_port: u16,
    /// When its lines to the broker were last looked at, by its own clock.
    lines_checked: u64,
    /// It was opened to the computer: a server it begins later, or begins again after its
    /// chip has started again, is opened as the others were.
    opened: bool,
}

impl Station {
    fn status(&self, micros: u64) -> u8 {
        match &self.join {
            Some(join) if micros >= join.done_at => join.result,
            Some(_) => status::DISCONNECTED,
            None if self.mode & STA != 0 => status::DISCONNECTED,
            None => status::STOPPED,
        }
    }

    fn joined(&self) -> Option<&Join> {
        self.join.as_ref().filter(|join| self.micros >= join.done_at && join.result == status::CONNECTED)
    }

    fn socket(&mut self, handle: u32) -> Option<&mut Socket> {
        self.sockets.get_mut((handle as usize).wrapping_sub(1))?.as_mut()
    }

    fn stream(&mut self, handle: u32) -> Option<&mut Stream> {
        match self.socket(handle) {
            Some(Socket::Stream(stream)) => Some(stream),
            _ => None,
        }
    }

    fn add(&mut self, socket: Socket) -> usize {
        match self.sockets.iter().position(Option::is_none) {
            Some(free) => {
                self.sockets[free] = Some(socket);
                free + 1
            }
            None => {
                self.sockets.push(Some(socket));
                self.sockets.len()
            }
        }
    }

    fn port(&mut self) -> u16 {
        self.next_port = if self.next_port >= 65_000 { 49_152 } else { self.next_port + 1 };
        self.next_port
    }
}

/// What a board's radio is doing, for whoever shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadioView {
    pub mac: [u8; 6],
    /// Whether it is a station, and whether it makes a network of its own.
    pub station: bool,
    pub hotspot: Option<String>,
    /// As `WiFi.status()` says it, the name it asked for, and its address once it has one.
    pub status: u8,
    pub ssid: String,
    pub ip: [u8; 4],
    pub hostname: String,
    /// How many boards have joined the network it makes.
    pub guests: usize,
    /// Its servers: the port, and the address of the computer it is opened at, if it is.
    pub servers: Vec<(u16, Option<SocketAddr>)>,
    /// Streams it has open, and the bytes it has sent and received.
    pub streams: usize,
    pub sent: u64,
    pub received: u64,
    /// Frames of ESP-NOW sent and received, when it has begun.
    pub now: Option<(u32, u32)>,
    /// Its sketch asked for something outside Kislap, and that is not allowed.
    pub wants_outside: bool,
    /// Its lines to the broker of the air, when its sketch speaks MQTT.
    pub mqtt: Vec<MqttView>,
}

/// A line of a board to the broker of the air.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MqttView {
    /// The server its sketch asked for, and whether that is one outside Kislap that the
    /// broker of the air answers in place of.
    pub asked: String,
    pub stands_in: bool,
    /// The name it gave, once it has connected, and what it subscribed to.
    pub name: Option<String>,
    pub filters: Vec<String>,
}

pub struct Air {
    stations: Vec<Station>,
    /// What of the world outside may be reached. Nothing, until whoever owns the air says.
    pub outside: Outside,
    /// The hour of the world as a test wants it, in microseconds since 1970. Without it,
    /// the clock of the computer.
    pub clock: Option<u64>,
    /// The one name and password of the Wi-Fi of the place, when it has them. Without, it
    /// answers to any.
    pub place: Option<(String, String)>,
    log: VecDeque<String>,
    /// Where the boards meet when they speak MQTT, and their lines to it.
    broker: Broker,
    lines: Vec<BrokerLine>,
    /// The broker opened to the computer itself: the door, the port of the computer it is
    /// on, and the streams of the programs that came through it, each with its line.
    door: Option<(TcpListener, u16)>,
    callers: Vec<(u64, TcpStream)>,
    /// The clock those programs are timed by, and when the door was last looked at.
    began: Instant,
    door_looked: Instant,
}

impl Default for Air {
    fn default() -> Self {
        Self::new()
    }
}

fn text_of(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// Two texts, each ended by a zero.
fn two_texts(bytes: &[u8]) -> (String, String) {
    let first = text_of(bytes);
    let rest = bytes.get(first.len() + 1..).unwrap_or(&[]);
    (first, text_of(rest))
}

fn dotted(ip: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

/// The address of the computer that a board's servers are opened at: the board's own address
/// in its network with 127 for its first number. Every address that begins so is the
/// computer itself and nothing else, so nothing outside it can come; and each board has
/// one to itself, as it has on the real network. 10.77.0.11 is at 127.77.0.11.
pub fn home_of(address: [u8; 4]) -> [u8; 4] {
    [127, address[1], address[2], address[3]]
}

/// The address of a page that a server opened to the computer has, as a browser is given
/// it: `http://127.77.0.11/`, and with the port where it is not the one of the web.
pub fn page_address(door: SocketAddr) -> String {
    match door.port() {
        80 => format!("http://{}/", door.ip()),
        port => format!("http://{}:{port}/", door.ip()),
    }
}

/// The same place in words for the serial port and the panel: an address and a port.
fn door_words(door: SocketAddr) -> String {
    format!("{}, port {}", door.ip(), door.port())
}

fn key_of(request: &RadioRequest) -> u64 {
    let mut value: u64 = 0xcbf2_9ce4_8422_2325;
    let mut take = |byte: u8| {
        value ^= u64::from(byte);
        value = value.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for word in [request.code, request.a, request.b] {
        for byte in word.to_le_bytes() {
            take(byte);
        }
    }
    for byte in request.data {
        take(*byte);
    }
    value
}

/// The date and the hour of a time in seconds since 1970, as text: 2026-12-07T04:15:00Z.
fn iso_of(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let rest = unix % 86_400;
    // From days to a date of the calendar (Howard Hinnant's reckoning).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

impl Air {
    pub fn new() -> Self {
        Self {
            stations: Vec::new(),
            outside: Outside::NONE,
            clock: None,
            place: None,
            log: VecDeque::new(),
            broker: Broker::new(),
            lines: Vec::new(),
            door: None,
            callers: Vec::new(),
            began: Instant::now(),
            door_looked: Instant::now(),
        }
    }

    /// An air to share between the boards of a circuit.
    pub fn shared() -> Arc<Mutex<Air>> {
        Arc::new(Mutex::new(Self::new()))
    }

    /// Puts a board into the air. Returns the number it is known by here.
    pub fn enter(&mut self, mac: [u8; 6], wifi: bool) -> usize {
        self.stations.push(Station {
            mac,
            wifi,
            mode: 0,
            hostname: format!("esp32-{:02X}{:02X}{:02X}", mac[3], mac[4], mac[5]),
            join: None,
            fixed: None,
            hotspot: None,
            sockets: Vec::new(),
            news: VecDeque::new(),
            now: false,
            now_sent: 0,
            now_received: 0,
            waits: Vec::new(),
            micros: 0,
            sent: 0,
            received: 0,
            wants_outside: false,
            next_port: 49_152,
            lines_checked: 0,
            opened: false,
        });
        self.stations.len() - 1
    }

    pub fn boards(&self) -> usize {
        self.stations.len()
    }

    fn say(&mut self, line: String) {
        if self.log.len() >= 200 {
            self.log.pop_front();
        }
        self.log.push_back(line);
    }

    /// What has happened on the air since this was last asked.
    pub fn take_log(&mut self) -> Vec<String> {
        self.log.drain(..).collect()
    }

    /// The hour of the world, in microseconds since 1970.
    pub fn now_micros(&self) -> u64 {
        self.clock.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_micros() as u64))
    }

    // ----- who is where ---------------------------------------------------------------

    /// The networks a board is on, each with the address it has there.
    fn places(&self, index: usize) -> Vec<(Net, [u8; 4])> {
        let mut found = Vec::new();
        let station = &self.stations[index];
        if let Some(join) = station.joined() {
            // A network a board made is gone when that board has taken it down.
            let there = match join.net {
                Net::Place => true,
                Net::Board(owner) => self.stations.get(owner).is_some_and(|owner| owner.hotspot.is_some()),
            };
            if there {
                found.push((join.net, join.lease.ip));
            }
        }
        if station.hotspot.is_some() {
            found.push((Net::Board(index), AP_ADDRESS));
        }
        found
    }

    /// The board that has an address, as seen from another: they must share a network.
    /// Returns it, and the address the asking board has on that network.
    fn route(&self, from: usize, ip: [u8; 4]) -> Option<(usize, [u8; 4])> {
        let mine = self.places(from);
        for other in 0..self.stations.len() {
            for (net, address) in self.places(other) {
                if address != ip {
                    continue;
                }
                if let Some((_, own)) = mine.iter().find(|(shared, _)| *shared == net) {
                    return Some((other, *own));
                }
            }
        }
        None
    }

    /// Whether an address belongs to the networks of this air, which never lead outside.
    fn inside(ip: [u8; 4]) -> bool {
        ip[..3] == GATEWAY[..3] || ip[..3] == AP_ADDRESS[..3]
    }

    /// The address a name means, where the air knows it: a number, the gateway, a board.
    fn known_name(&self, from: usize, name: &str) -> Option<[u8; 4]> {
        if let Ok(ip) = name.parse::<Ipv4Addr>() {
            return Some(ip.octets());
        }
        let lower = name.trim_end_matches('.').to_ascii_lowercase();
        if GATEWAY_NAMES.contains(&lower.as_str()) {
            return Some(GATEWAY);
        }
        // A time server by any of the usual names (pool.ntp.org, time.google.com): the hour
        // is answered here, from the clock of the computer, with or without the internet.
        if lower.starts_with("time.") || lower.split('.').any(|part| part == "ntp" || part.ends_with("ntp")) {
            return Some(GATEWAY);
        }
        let bare = lower.strip_suffix(".local").unwrap_or(&lower);
        let mine = self.places(from);
        for other in 0..self.stations.len() {
            if self.stations[other].hostname.eq_ignore_ascii_case(bare) {
                for (net, address) in self.places(other) {
                    if mine.iter().any(|(shared, _)| *shared == net) {
                        return Some(address);
                    }
                }
            }
        }
        None
    }

    fn told(&mut self, index: usize, due: u64, kind: i32, bytes: Vec<u8>) {
        let station = &mut self.stations[index];
        if station.news.len() < 256 {
            station.news.push_back((due, kind, bytes));
        }
    }

    fn wifi_news(&mut self, index: usize, due: u64, id: u32, more: &[u8]) {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.extend_from_slice(more);
        self.told(index, due, news::WIFI, bytes);
    }

    // ----- Wi-Fi ----------------------------------------------------------------------

    fn set_mode(&mut self, index: usize, mode: u8, micros: u64) {
        let was = self.stations[index].mode;
        let mode = mode & (STA | AP);
        if was == mode {
            return;
        }
        self.stations[index].mode = mode;
        if mode & STA != 0 && was & STA == 0 {
            self.wifi_news(index, micros, event::STA_START, &[]);
        }
        if mode & STA == 0 && was & STA != 0 {
            self.leave(index, micros, false);
            self.wifi_news(index, micros, event::STA_STOP, &[]);
        }
        if mode & AP == 0 && was & AP != 0 {
            self.end_hotspot(index, micros);
        }
    }

    fn begin(&mut self, index: usize, ssid: &str, pass: &str, micros: u64) {
        if self.stations[index].mode & STA == 0 {
            let mode = self.stations[index].mode | STA;
            self.set_mode(index, mode, micros);
        }
        self.leave(index, micros, false);
        // A network one of the other boards makes, by its name; or the Wi-Fi of the place.
        let host = (0..self.stations.len()).find(|other| *other != index && self.stations[*other].hotspot.as_ref().is_some_and(|hotspot| hotspot.ssid == ssid));
        let (net, result) = match host {
            Some(owner) => {
                let wanted = self.stations[owner].hotspot.as_ref().map_or("", |hotspot| hotspot.pass.as_str());
                (Net::Board(owner), if wanted.is_empty() || wanted == pass { status::CONNECTED } else { status::FAILED })
            }
            None => {
                let result = match &self.place {
                    Some((name, word)) if name == ssid => {
                        if word.is_empty() || word == pass {
                            status::CONNECTED
                        } else {
                            status::FAILED
                        }
                    }
                    Some(_) => status::NO_SSID,
                    None if ssid.is_empty() => status::NO_SSID,
                    None => status::CONNECTED,
                };
                (Net::Place, result)
            }
        };
        let number = (index % 200) as u8;
        let lease = match (self.stations[index].fixed, net) {
            (Some(fixed), _) => fixed,
            (None, Net::Place) => Lease {
                ip: [GATEWAY[0], GATEWAY[1], GATEWAY[2], 11 + number],
                gateway: GATEWAY,
                mask: MASK,
                dns: GATEWAY,
            },
            (None, Net::Board(_)) => Lease {
                ip: [AP_ADDRESS[0], AP_ADDRESS[1], AP_ADDRESS[2], 2 + number],
                gateway: AP_ADDRESS,
                mask: MASK,
                dns: AP_ADDRESS,
            },
        };
        // A join takes a second and a half; a name that is not there is looked for longer,
        // and a wrong password is tried longest.
        let took = match result {
            status::CONNECTED => 1_400_000 + u64::from(number % 4) * 120_000,
            status::NO_SSID => 2_600_000,
            _ => 4_000_000,
        };
        let done_at = micros + took;
        match result {
            status::CONNECTED => {
                let mut told = vec![ssid.len().min(32) as u8];
                told.extend_from_slice(&ssid.as_bytes()[..ssid.len().min(32)]);
                self.wifi_news(index, done_at.saturating_sub(250_000), event::STA_CONNECTED, &told);
                let mut addresses = lease.ip.to_vec();
                addresses.extend_from_slice(&lease.mask);
                addresses.extend_from_slice(&lease.gateway);
                self.wifi_news(index, done_at, event::STA_GOT_IP, &addresses);
                if let Net::Board(owner) = net {
                    let mut guest = self.stations[index].mac.to_vec();
                    guest.extend_from_slice(&lease.ip);
                    self.wifi_news(owner, 0, event::AP_STACONNECTED, &guest);
                    self.wifi_news(owner, 0, event::AP_STAIPASSIGNED, &guest);
                }
            }
            // The reasons the chip gives: 201 no such network, 15 the password did not pass.
            status::NO_SSID => self.wifi_news(index, done_at, event::STA_DISCONNECTED, &[201]),
            _ => self.wifi_news(index, done_at, event::STA_DISCONNECTED, &[15]),
        }
        self.say(format!(
            "{} asks to join \"{ssid}\": {}",
            self.stations[index].hostname,
            match result {
                status::CONNECTED => format!("let in, as {}", dotted(lease.ip)),
                status::NO_SSID => "there is no network of that name".to_owned(),
                _ => "the password is wrong".to_owned(),
            }
        ));
        self.stations[index].join = Some(Join {
            ssid: ssid.to_owned(),
            pass: pass.to_owned(),
            done_at,
            result,
            lease,
            net,
        });
    }

    /// The board leaves the network it is on. Its streams over it are over.
    fn leave(&mut self, index: usize, micros: u64, tell: bool) {
        let Some(join) = self.stations[index].join.take() else {
            return;
        };
        let was_on = micros >= join.done_at && join.result == status::CONNECTED;
        if was_on {
            if let Net::Board(owner) = join.net {
                let guest = self.stations[index].mac.to_vec();
                self.wifi_news(owner, 0, event::AP_STADISCONNECTED, &guest);
            }
            if tell {
                // 8: it left of its own accord.
                self.wifi_news(index, micros, event::STA_DISCONNECTED, &[8]);
            }
        }
        // News of a join that will now not happen is not told.
        self.stations[index].news.retain(|(due, kind, _)| !(*kind == news::WIFI && *due > micros));
        if self.stations[index].hotspot.is_none() {
            self.close_all(index, true);
        }
    }

    fn start_hotspot(&mut self, index: usize, ssid: &str, pass: &str, channel: u8, hidden: bool, micros: u64) -> bool {
        if ssid.is_empty() || ssid.len() > 32 || (!pass.is_empty() && pass.len() < 8) {
            return false;
        }
        if self.stations[index].mode & AP == 0 {
            let mode = self.stations[index].mode | AP;
            self.set_mode(index, mode, micros);
        }
        self.stations[index].hotspot = Some(Hotspot {
            ssid: ssid.to_owned(),
            pass: pass.to_owned(),
            channel: channel.clamp(1, 13),
            hidden,
        });
        self.wifi_news(index, micros, event::AP_START, &[]);
        self.say(format!("{} makes a network of its own, \"{ssid}\", at {}", self.stations[index].hostname, dotted(AP_ADDRESS)));
        true
    }

    fn end_hotspot(&mut self, index: usize, micros: u64) {
        if self.stations[index].hotspot.take().is_none() {
            return;
        }
        self.wifi_news(index, micros, event::AP_STOP, &[]);
        // Whoever had joined it has lost it.
        for other in 0..self.stations.len() {
            let lost = self.stations[other].join.as_mut().filter(|join| join.net == Net::Board(index));
            if let Some(join) = lost {
                join.result = status::LOST;
                join.done_at = 0;
                // 200: the beacons of the network stopped coming.
                self.wifi_news(other, 0, event::STA_DISCONNECTED, &[200]);
                self.close_all(other, true);
            }
        }
        if self.stations[index].joined().is_none() {
            self.close_all(index, true);
        }
    }

    /// The networks a board can see: each as the length of its name, its name, how strong,
    /// its channel, whether it wants a password, and the address of what makes it.
    fn scan(&self, index: usize) -> (i32, Vec<u8>) {
        let mut seen: Vec<(String, i8, u8, bool, [u8; 6])> = Vec::new();
        match &self.place {
            Some((name, word)) => seen.push((name.clone(), -47, 6, !word.is_empty(), [0x7C, 0x10, 0xC9, 0x4B, 0x15, 0x01])),
            None => {
                seen.push(("Kislap".to_owned(), -47, 6, false, [0x7C, 0x10, 0xC9, 0x4B, 0x15, 0x01]));
                // The Wi-Fi of the place answers to every name it was asked by.
                for station in &self.stations {
                    if let Some(join) = station.join.as_ref().filter(|join| join.net == Net::Place && join.result == status::CONNECTED) {
                        if !seen.iter().any(|(name, ..)| *name == join.ssid) {
                            seen.push((join.ssid.clone(), -52, 6, !join.pass.is_empty(), [0x7C, 0x10, 0xC9, 0x4B, 0x15, 0x02]));
                        }
                    }
                }
            }
        }
        for (other, station) in self.stations.iter().enumerate() {
            if other == index {
                continue;
            }
            if let Some(hotspot) = station.hotspot.as_ref().filter(|hotspot| !hotspot.hidden) {
                let mut mac = station.mac;
                mac[5] = mac[5].wrapping_add(1);
                seen.push((hotspot.ssid.clone(), -38, hotspot.channel, !hotspot.pass.is_empty(), mac));
            }
        }
        let mut bytes = Vec::new();
        for (name, strength, channel, locked, mac) in &seen {
            bytes.push(name.len().min(32) as u8);
            bytes.extend_from_slice(&name.as_bytes()[..name.len().min(32)]);
            bytes.push(*strength as u8);
            bytes.push(*channel);
            bytes.push(if *locked { 3 } else { 0 });
            bytes.extend_from_slice(mac);
        }
        (seen.len() as i32, bytes)
    }

    // ----- streams ----------------------------------------------------------------------

    /// Closes a socket of a board. What it was joined to is told that it has ended.
    fn close(&mut self, index: usize, handle: usize) {
        let Some(slot) = self.stations[index].sockets.get_mut(handle.wrapping_sub(1)) else {
            return;
        };
        match slot.take() {
            Some(Socket::Stream(stream)) => match stream.link {
                Link::Inner(other, there) => {
                    if let Some(Some(Socket::Stream(peer))) = self.stations.get_mut(other).map(|station| station.sockets.get_mut(there.wrapping_sub(1))).flatten() {
                        peer.ended = true;
                        peer.link = Link::Closed;
                    }
                }
                // The broker sees a line go: if nobody said goodbye on it, a will is published.
                Link::Broker(line) => {
                    self.lines.retain(|each| each.line != line);
                    self.broker.gone(line);
                    self.broker_settle();
                }
                _ => {}
            },
            Some(Socket::Listener(listener)) => {
                for waiting in listener.waiting {
                    self.close(index, waiting);
                }
            }
            _ => {}
        }
    }

    /// Closes everything a board has open; its servers too when `servers` is set.
    fn close_all(&mut self, index: usize, servers: bool) {
        for handle in 1..=self.stations[index].sockets.len() {
            let is_server = matches!(self.stations[index].sockets[handle - 1], Some(Socket::Listener(_)));
            if servers || !is_server {
                self.close(index, handle);
            }
        }
        self.stations[index].waits.clear();
    }

    /// Reads what has come from outside into the inbox of a stream.
    fn pump(stream: &mut Stream) -> usize {
        let mut got = 0;
        if let Link::Outer(outer) = &mut stream.link {
            let mut bytes = [0u8; 4096];
            while stream.inbox.len() < INBOX_MOST {
                match outer.read(&mut bytes) {
                    Ok(0) => {
                        stream.ended = true;
                        stream.link = Link::Closed;
                        break;
                    }
                    Ok(count) => {
                        stream.inbox.extend(&bytes[..count]);
                        got += count;
                    }
                    Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == ErrorKind::Interrupted => {}
                    Err(_) => {
                        stream.ended = true;
                        stream.link = Link::Closed;
                        break;
                    }
                }
            }
        }
        got
    }

    /// Takes those who have come to a server from outside.
    fn pump_listener(&mut self, index: usize, handle: usize) {
        // A board that was opened to the computer stays open to it: a server it begins
        // later, or begins again after its chip has started again, is opened as well.
        if self.stations[index].opened && self.online(index) {
            let wished = match self.stations[index].sockets.get(handle.wrapping_sub(1)) {
                Some(Some(Socket::Listener(listener))) if listener.outer.is_none() => Some(listener.port),
                _ => None,
            };
            if let Some(port) = wished {
                let _ = self.expose(index, port);
            }
        }
        loop {
            let Some(Some(Socket::Listener(listener))) = self.stations[index].sockets.get_mut(handle.wrapping_sub(1)) else {
                return;
            };
            let Some((outer, _)) = &listener.outer else {
                return;
            };
            let port = listener.port;
            match outer.accept() {
                Ok((stream, from)) => {
                    if stream.set_nonblocking(true).is_err() {
                        continue;
                    }
                    let _ = stream.set_nodelay(true);
                    let remote = match from.ip() {
                        IpAddr::V4(ip) => ip.octets(),
                        IpAddr::V6(_) => [127, 0, 0, 1],
                    };
                    let local = self.places(index).first().map_or(AP_ADDRESS, |(_, address)| *address);
                    let made = self.stations[index].add(Socket::Stream(Stream {
                        link: Link::Outer(stream),
                        inbox: VecDeque::new(),
                        remote: (remote, from.port()),
                        local: (local, port),
                        ended: false,
                    }));
                    if let Some(Some(Socket::Listener(listener))) = self.stations[index].sockets.get_mut(handle.wrapping_sub(1)) {
                        listener.waiting.push_back(made);
                    }
                }
                Err(_) => return,
            }
        }
    }

    /// Opens a server of a board to the computer itself, so that its browser can come.
    /// Returns the address of the computer it is at.
    ///
    /// Every board has an address of the computer to itself, made from its address in the
    /// network (see `home_of`), and its servers keep there the ports its sketch gave them.
    /// So a page the board serves reaches the board's other servers as it would on the real
    /// network: at the address the page came from, on their own ports. That is what a page
    /// with a WebSocket beside it does. Where the computer does not give that address and
    /// port, another port is tried, and at the last the address every program knows.
    pub fn expose(&mut self, index: usize, port: u16) -> Result<SocketAddr, String> {
        if index >= self.stations.len() {
            return Err("There is no such board.".to_owned());
        }
        let home = home_of(self.places(index).first().map_or(AP_ADDRESS, |(_, address)| *address));
        let station = &mut self.stations[index];
        let listener = station
            .sockets
            .iter_mut()
            .flatten()
            .find_map(|socket| match socket {
                Socket::Listener(listener) if listener.port == port => Some(listener),
                _ => None,
            })
            .ok_or_else(|| format!("Its sketch has no server on port {port}."))?;
        station.opened = true;
        if let Some((_, on)) = &listener.outer {
            return Ok(*on);
        }
        let near = if port >= 1024 { port } else { 8000 + port };
        let known = [127, 0, 0, 1];
        let tries = [(home, port), (home, near), (known, near), (known, 8080 + index as u16), (known, 18_000 + port % 1000 + index as u16), (known, 0)];
        for (address, candidate) in tries {
            let wanted = SocketAddr::from((address, candidate));
            if let Ok(outer) = TcpListener::bind(wanted) {
                if outer.set_nonblocking(true).is_err() {
                    continue;
                }
                let on = outer.local_addr().unwrap_or(wanted);
                listener.outer = Some((outer, on));
                let line = format!("{}, port {port}, is opened to this computer at {}", station.hostname, door_words(on));
                self.say(line);
                return Ok(on);
            }
        }
        Err("The computer gave no port for it.".to_owned())
    }

    /// What the gateway answers to what was asked of its web server.
    fn gateway_page(&self, asked: &[u8]) -> Option<Vec<u8>> {
        let text = String::from_utf8_lossy(asked);
        let head_end = text.find("\r\n\r\n")?;
        let head = &text[..head_end];
        let mut first = head.lines().next().unwrap_or("").split(' ');
        let method = first.next().unwrap_or("");
        let target = first.next().unwrap_or("/");
        let path = target.split('?').next().unwrap_or("/");
        let length = head
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let body_at = head_end + 4;
        if asked.len() < body_at + length {
            // The rest of what is being sent has still to come.
            return None;
        }
        let body = &asked[body_at..body_at + length];
        let unix = self.now_micros() / 1_000_000;
        let (code, kind, content): (&str, &str, Vec<u8>) = match (method, path) {
            (_, "/echo") => ("200 OK", "text/plain", body.to_vec()),
            ("GET", "/") => (
                "200 OK",
                "text/html",
                format!(
                    "<!doctype html><title>Kislap</title><h1>The Wi-Fi of the place</h1><p>This is the gateway of the network inside Kislap. {} board(s) are in its air.</p><p>Try <a href=\"/time\">/time</a>, <a href=\"/hello\">/hello</a>, <a href=\"/boards\">/boards</a>, or POST to /echo.</p>",
                    self.stations.len()
                )
                .into_bytes(),
            ),
            ("GET", "/hello") => ("200 OK", "text/plain", b"Hello from Kislap".to_vec()),
            ("GET", "/time") => ("200 OK", "application/json", format!("{{\"unix\":{unix},\"iso\":\"{}\"}}", iso_of(unix)).into_bytes()),
            ("GET", "/boards") => {
                let boards: Vec<String> = (0..self.stations.len())
                    .filter_map(|index| {
                        let (_, address) = self.places(index).into_iter().next()?;
                        let station = &self.stations[index];
                        Some(format!("{{\"name\":\"{}\",\"ip\":\"{}\"}}", station.hostname, dotted(address)))
                    })
                    .collect();
                ("200 OK", "application/json", format!("[{}]", boards.join(",")).into_bytes())
            }
            _ => ("404 Not Found", "text/plain", b"There is no such page at the gateway.".to_vec()),
        };
        let mut answer = format!("HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\nServer: Kislap\r\n\r\n", content.len()).into_bytes();
        answer.extend_from_slice(&content);
        Some(answer)
    }

    /// Whether a board is on a network at all: without one, nothing is reached.
    fn online(&self, index: usize) -> bool {
        !self.places(index).is_empty()
    }

    // ----- the broker ---------------------------------------------------------------------

    /// Whether a server that is not of this air is one a sketch may not reach just now.
    fn shut_out(&self, named: &str) -> bool {
        match named.parse::<Ipv4Addr>() {
            Ok(ip) => !Self::inside(ip.octets()) && !self.outside.allows(IpAddr::V4(ip)),
            Err(_) => {
                // A name without a dot, or one that ends as the names of a home network
                // do, is a machine nearby; any other is on the internet.
                let lower = named.trim_end_matches('.').to_ascii_lowercase();
                let near = !lower.contains('.') || [".local", ".lan", ".home", ".internal", ".localdomain"].iter().any(|end| lower.ends_with(end));
                if near {
                    !self.outside.own_network
                } else {
                    !self.outside.internet
                }
            }
        }
    }

    /// Gives a board a stream to the broker of the air.
    fn join_broker(&mut self, index: usize, asked: &str, stands_in: bool, micros: u64) -> RadioAnswer {
        let local = self.places(index).first().map_or([0; 4], |(_, address)| *address);
        let local_port = self.stations[index].port();
        let who = self.stations[index].hostname.clone();
        let line = self.broker.open(&who, micros);
        let handle = self.stations[index].add(Socket::Stream(Stream {
            link: Link::Broker(line),
            inbox: VecDeque::new(),
            remote: (GATEWAY, broker::PORT),
            local: (local, local_port),
            ended: false,
        }));
        self.lines.push(BrokerLine {
            line,
            board: index,
            handle,
            asked: asked.to_owned(),
            stands_in,
        });
        if stands_in {
            self.say(format!("{who} asks for a broker at {asked}, which is outside Kislap: the broker of the air answers in its place"));
        }
        RadioAnswer::Done(handle as i32, Vec::new())
    }

    /// Hands what the broker has to say to the streams of its lines, and ends the streams
    /// of the lines it closed.
    fn broker_settle(&mut self) {
        // A line that goes while it is being written to may leave a will, which is more
        // to hand out: so this goes round until nothing is left.
        loop {
            let out = self.broker.take_out();
            if out.is_empty() {
                break;
            }
            for (line, bytes) in out {
                let Some((board, handle)) = self.lines.iter().find(|each| each.line == line).map(|each| (each.board, each.handle)) else {
                    // A program on the computer: down its stream, whole, or the stream is over.
                    if let Some(at) = self.callers.iter().position(|(each, _)| *each == line) {
                        let stream = &mut self.callers[at].1;
                        let sent = stream.set_nonblocking(false).and_then(|()| stream.set_write_timeout(Some(Duration::from_secs(2)))).and_then(|()| stream.write_all(&bytes));
                        let _ = stream.set_nonblocking(true);
                        if sent.is_err() {
                            self.callers.remove(at);
                            self.broker.gone(line);
                        }
                    }
                    continue;
                };
                let Some(Some(Socket::Stream(stream))) = self.stations.get_mut(board).map(|station| station.sockets.get_mut(handle.wrapping_sub(1))).flatten() else {
                    continue;
                };
                // A packet goes in whole or not at all: half of one is of no use to anybody.
                if stream.inbox.len() + bytes.len() <= INBOX_MOST {
                    stream.inbox.extend(bytes.iter());
                    self.stations[board].received += bytes.len() as u64;
                }
            }
        }
        for line in self.broker.take_closed() {
            let Some(at) = self.lines.iter().position(|each| each.line == line) else {
                // Dropped, the stream of a program on the computer is closed.
                self.callers.retain(|(each, _)| *each != line);
                continue;
            };
            let gone = self.lines.remove(at);
            if let Some(Some(Socket::Stream(stream))) = self.stations.get_mut(gone.board).map(|station| station.sockets.get_mut(gone.handle.wrapping_sub(1))).flatten() {
                stream.ended = true;
                stream.link = Link::Closed;
            }
        }
        for line in self.broker.take_said() {
            self.say(line);
        }
    }

    /// Looks, ten times a second of the board's own time, whether one of its lines to the
    /// broker has been silent for too long.
    fn broker_checks(&mut self, index: usize, micros: u64) {
        if self.lines.is_empty() {
            return;
        }
        let station = &mut self.stations[index];
        if micros.saturating_sub(station.lines_checked) < 100_000 && micros >= station.lines_checked {
            return;
        }
        station.lines_checked = micros;
        let own: Vec<u64> = self.lines.iter().filter(|each| each.board == index).map(|each| each.line).collect();
        if own.is_empty() {
            return;
        }
        for line in own {
            self.broker.check(line, micros);
        }
        self.broker_settle();
    }

    /// Opens the broker to this computer, so that a program on it can connect as the
    /// boards do: MQTT Explorer, `mosquitto_pub`, Node-RED. Returns the port of the computer
    /// it is on: 1883 where that is free. Only this computer reaches it, not its network.
    pub fn open_broker(&mut self) -> Result<u16, String> {
        if let Some((_, on)) = &self.door {
            return Ok(*on);
        }
        for candidate in [broker::PORT, 1884, 18_830, 0] {
            if let Ok(door) = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], candidate))) {
                if door.set_nonblocking(true).is_err() {
                    continue;
                }
                let on = door.local_addr().map_or(candidate, |address| address.port());
                self.door = Some((door, on));
                self.say(format!("The broker is opened to this computer: 127.0.0.1, port {on}"));
                return Ok(on);
            }
        }
        Err("The computer gave no port for the broker.".to_owned())
    }

    /// Looks after the programs of this computer that speak to the broker: takes those who
    /// have come, and what they have sent. The boards do this as they run; whoever owns the
    /// air calls it too, so that a program is answered while the boards stand still.
    pub fn tend(&mut self) {
        let Some((door, _)) = &self.door else {
            return;
        };
        if self.door_looked.elapsed() < Duration::from_millis(1) {
            return;
        }
        self.door_looked = Instant::now();
        let now = self.began.elapsed().as_micros() as u64;
        while let Ok((stream, _)) = door.accept() {
            if stream.set_nonblocking(true).is_err() {
                continue;
            }
            let _ = stream.set_nodelay(true);
            let line = self.broker.open(COMPUTER, now);
            self.callers.push((line, stream));
        }
        let mut gone: Vec<u64> = Vec::new();
        for (line, stream) in &mut self.callers {
            let mut bytes = [0u8; 4096];
            loop {
                match stream.read(&mut bytes) {
                    Ok(0) => {
                        gone.push(*line);
                        break;
                    }
                    Ok(count) => self.broker.receive(*line, &bytes[..count], now),
                    Err(error) if error.kind() == ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == ErrorKind::Interrupted => {}
                    Err(_) => {
                        gone.push(*line);
                        break;
                    }
                }
            }
            self.broker.check(*line, now);
        }
        for line in gone {
            self.callers.retain(|(each, _)| *each != line);
            self.broker.gone(line);
        }
        self.broker_settle();
    }

    /// Publishes at the broker of the air, as whoever sits at the bench: `from` is the
    /// name they are shown by.
    pub fn publish(&mut self, from: &str, topic: &str, payload: &[u8], retain: bool) -> Result<(), String> {
        self.broker.publish(from, topic, payload, 0, retain)?;
        self.broker_settle();
        Ok(())
    }

    /// The broker of the air as it stands: who is connected, what was said, and the port
    /// of the computer it is open on, if it is.
    pub fn broker(&self) -> BrokerView {
        let mut view = self.broker.view();
        view.open_on = self.door.as_ref().map(|(_, on)| *on);
        view
    }

    fn connect(&mut self, index: usize, request: &RadioRequest) -> RadioAnswer {
        let key = key_of(request);
        let port = request.a as u16;
        let fail = RadioAnswer::Done(-1, Vec::new());
        // One that was begun and waits for the outside.
        if let Some(at) = self.stations[index].waits.iter().position(|wait| wait.key == key) {
            let wait = &self.stations[index].waits[at];
            match &wait.kind {
                Waiting::Dial(answer) => match answer.try_recv() {
                    Ok(Ok((stream, remote))) => {
                        self.stations[index].waits.remove(at);
                        if stream.set_nonblocking(true).is_err() {
                            return fail;
                        }
                        let _ = stream.set_nodelay(true);
                        let local = self.places(index).first().map_or([0; 4], |(_, address)| *address);
                        let local_port = self.stations[index].port();
                        let made = self.stations[index].add(Socket::Stream(Stream {
                            link: Link::Outer(stream),
                            inbox: VecDeque::new(),
                            remote: (remote, port),
                            local: (local, local_port),
                            ended: false,
                        }));
                        return RadioAnswer::Done(made as i32, Vec::new());
                    }
                    Ok(Err(why)) => {
                        self.stations[index].waits.remove(at);
                        let line = format!("{}: {why}", self.stations[index].hostname);
                        self.say(line);
                        return fail;
                    }
                    Err(TryRecvError::Empty) if wait.began.elapsed() < Duration::from_secs(20) => return RadioAnswer::Later(2000),
                    Err(_) => {
                        self.stations[index].waits.remove(at);
                        return fail;
                    }
                },
                Waiting::Nobody(until) => {
                    if request.micros >= *until {
                        self.stations[index].waits.remove(at);
                        return fail;
                    }
                    return RadioAnswer::Later((*until - request.micros).min(20_000));
                }
                Waiting::Resolve(_) => {
                    self.stations[index].waits.remove(at);
                    return fail;
                }
            }
        }
        if !self.online(index) {
            return fail;
        }
        // Who is meant: four bytes are an address, anything else is a name.
        let named = if request.data.len() == 4 { dotted([request.data[0], request.data[1], request.data[2], request.data[3]]) } else { text_of(request.data) };
        let timeout = u64::from(request.b).clamp(100, 60_000);
        if let Some(ip) = self.known_name(index, &named) {
            if ip == GATEWAY && self.places(index).iter().any(|(net, _)| *net == Net::Place) {
                if port == broker::PORT {
                    return self.join_broker(index, &named, false, request.micros);
                }
                if port != 80 {
                    return fail;
                }
                let local = self.places(index).first().map_or([0; 4], |(_, address)| *address);
                let local_port = self.stations[index].port();
                let made = self.stations[index].add(Socket::Stream(Stream {
                    link: Link::Gateway(Vec::new()),
                    inbox: VecDeque::new(),
                    remote: (GATEWAY, 80),
                    local: (local, local_port),
                    ended: false,
                }));
                return RadioAnswer::Done(made as i32, Vec::new());
            }
            if let Some((other, own)) = self.route(index, ip) {
                // A server of a board: is it listening there?
                let listening = self.stations[other].sockets.iter().position(|socket| matches!(socket, Some(Socket::Listener(listener)) if listener.port == port));
                let Some(listener) = listening else {
                    return fail;
                };
                let local_port = self.stations[index].port();
                let mine = self.stations[index].add(Socket::Stream(Stream {
                    link: Link::Closed,
                    inbox: VecDeque::new(),
                    remote: (ip, port),
                    local: (own, local_port),
                    ended: false,
                }));
                let theirs = self.stations[other].add(Socket::Stream(Stream {
                    link: Link::Inner(index, mine),
                    inbox: VecDeque::new(),
                    remote: (own, local_port),
                    local: (ip, port),
                    ended: false,
                }));
                if let Some(Socket::Stream(stream)) = self.stations[index].sockets[mine - 1].as_mut() {
                    stream.link = Link::Inner(other, theirs);
                }
                if let Some(Socket::Listener(listener)) = self.stations[other].sockets[listener].as_mut() {
                    listener.waiting.push_back(theirs);
                }
                return RadioAnswer::Done(mine as i32, Vec::new());
            }
            if Self::inside(ip) {
                // An address of these networks that nobody has: nothing answers, and the
                // sketch waits as long as it said it would.
                self.stations[index].waits.push(Wait {
                    key,
                    began: Instant::now(),
                    kind: Waiting::Nobody(request.micros + timeout * 1000),
                });
                return RadioAnswer::Later(timeout.min(20) * 1000);
            }
        }
        // A broker outside Kislap, while that outside is not to be reached: the broker of
        // the air answers in its place, so that a sketch written for the broker at home or
        // for one on the internet runs here as it is.
        if port == broker::PORT && self.places(index).iter().any(|(net, _)| *net == Net::Place) && self.shut_out(&named) {
            return self.join_broker(index, &named, true, request.micros);
        }
        // The world outside.
        let outside = self.outside;
        if !outside.any() {
            self.stations[index].wants_outside = true;
            let line = format!("{} asks for {named}:{port}, which is outside Kislap: that is switched off", self.stations[index].hostname);
            self.say(line);
            return fail;
        }
        let (answer, receiver) = channel();
        let wanted = named.clone();
        let spawned = std::thread::Builder::new().name("kislap-dial".to_owned()).spawn(move || {
            let found: Vec<SocketAddr> = match (wanted.as_str(), port).to_socket_addrs() {
                Ok(found) => found.collect(),
                Err(_) => {
                    let _ = answer.send(Err(format!("no server named {wanted} was found")));
                    return;
                }
            };
            let allowed: Vec<SocketAddr> = found.iter().copied().filter(|address| outside.allows(address.ip())).collect();
            if allowed.is_empty() {
                let _ = answer.send(Err(format!("{wanted} is on this computer's own network, which sketches may not reach")));
                return;
            }
            let mut last = format!("{wanted}:{port} did not answer");
            for address in allowed {
                match TcpStream::connect_timeout(&address, Duration::from_millis(timeout)) {
                    Ok(stream) => {
                        let remote = match address.ip() {
                            IpAddr::V4(ip) => ip.octets(),
                            IpAddr::V6(_) => [0; 4],
                        };
                        let _ = answer.send(Ok((stream, remote)));
                        return;
                    }
                    Err(error) => last = format!("{wanted}:{port}: {error}"),
                }
            }
            let _ = answer.send(Err(last));
        });
        if spawned.is_err() {
            return fail;
        }
        self.stations[index].waits.push(Wait {
            key,
            began: Instant::now(),
            kind: Waiting::Dial(receiver),
        });
        RadioAnswer::Later(2000)
    }

    fn resolve(&mut self, index: usize, request: &RadioRequest) -> RadioAnswer {
        let key = key_of(request);
        let fail = RadioAnswer::Done(-1, Vec::new());
        if let Some(at) = self.stations[index].waits.iter().position(|wait| wait.key == key) {
            let wait = &self.stations[index].waits[at];
            if let Waiting::Resolve(answer) = &wait.kind {
                return match answer.try_recv() {
                    Ok(Some(ip)) => {
                        self.stations[index].waits.remove(at);
                        RadioAnswer::Done(1, ip.to_vec())
                    }
                    Err(TryRecvError::Empty) if wait.began.elapsed() < Duration::from_secs(12) => RadioAnswer::Later(2000),
                    _ => {
                        self.stations[index].waits.remove(at);
                        fail
                    }
                };
            }
        }
        let name = text_of(request.data);
        if let Some(ip) = self.known_name(index, &name) {
            return RadioAnswer::Done(1, ip.to_vec());
        }
        if !self.online(index) {
            return fail;
        }
        let outside = self.outside;
        if !outside.any() {
            self.stations[index].wants_outside = true;
            return fail;
        }
        let (answer, receiver) = channel();
        let spawned = std::thread::Builder::new().name("kislap-names".to_owned()).spawn(move || {
            let found = (name.as_str(), 80).to_socket_addrs().ok().and_then(|found| {
                found.filter(|address| outside.allows(address.ip())).find_map(|address| match address.ip() {
                    IpAddr::V4(ip) => Some(ip.octets()),
                    IpAddr::V6(_) => None,
                })
            });
            let _ = answer.send(found);
        });
        if spawned.is_err() {
            return fail;
        }
        self.stations[index].waits.push(Wait {
            key,
            began: Instant::now(),
            kind: Waiting::Resolve(receiver),
        });
        RadioAnswer::Later(2000)
    }

    fn write(&mut self, index: usize, handle: u32, data: &[u8]) -> i32 {
        let Some(stream) = self.stations[index].stream(handle) else {
            return -1;
        };
        if stream.ended {
            return -1;
        }
        let wrote = match &mut stream.link {
            Link::Closed => return -1,
            Link::Inner(other, there) => {
                let (other, there) = (*other, *there);
                let Some(Some(Socket::Stream(peer))) = self.stations.get_mut(other).map(|station| station.sockets.get_mut(there.wrapping_sub(1))).flatten() else {
                    return -1;
                };
                let room = INBOX_MOST.saturating_sub(peer.inbox.len());
                let count = data.len().min(room);
                peer.inbox.extend(&data[..count]);
                self.stations[other].received += count as u64;
                count
            }
            Link::Outer(outer) => {
                // What is sent goes out whole, or the stream is over.
                let sent = outer.set_nonblocking(false).and_then(|()| outer.set_write_timeout(Some(Duration::from_secs(3)))).and_then(|()| outer.write_all(data));
                let _ = outer.set_nonblocking(true);
                if sent.is_err() {
                    stream.ended = true;
                    stream.link = Link::Closed;
                    return -1;
                }
                data.len()
            }
            Link::Gateway(asked) => {
                if asked.len() + data.len() > 64 * 1024 {
                    return -1;
                }
                asked.extend_from_slice(data);
                let asked = asked.clone();
                if let Some(answer) = self.gateway_page(&asked) {
                    if let Some(stream) = self.stations[index].stream(handle) {
                        stream.inbox.extend(answer.iter());
                        stream.ended = true;
                        stream.link = Link::Closed;
                    }
                    self.stations[index].received += answer.len() as u64;
                }
                data.len()
            }
            Link::Broker(line) => {
                let line = *line;
                let micros = self.stations[index].micros;
                self.broker.receive(line, data, micros);
                self.broker_settle();
                data.len()
            }
        };
        self.stations[index].sent += wrote as u64;
        wrote as i32
    }

    // ----- packets ----------------------------------------------------------------------

    /// What a time server answers to a packet that asks the hour.
    fn hour_packet(&self, asked: &[u8]) -> Vec<u8> {
        let micros = self.now_micros();
        let seconds = (micros / 1_000_000 + 2_208_988_800) as u32;
        let fraction = (((micros % 1_000_000) << 32) / 1_000_000) as u32;
        let mut stamp = seconds.to_be_bytes().to_vec();
        stamp.extend_from_slice(&fraction.to_be_bytes());
        let mut answer = vec![0u8; 48];
        // No warning, version 4, a server; second from the source; "KSLP".
        answer[0] = 0x24;
        answer[1] = 2;
        answer[2] = asked.get(2).copied().unwrap_or(6);
        answer[3] = 0xEC;
        answer[12..16].copy_from_slice(b"KSLP");
        answer[16..24].copy_from_slice(&stamp);
        if asked.len() >= 48 {
            answer[24..32].copy_from_slice(&asked[40..48]);
        }
        answer[32..40].copy_from_slice(&stamp);
        answer[40..48].copy_from_slice(&stamp);
        answer
    }

    fn send_packet(&mut self, index: usize, handle: u32, to: [u8; 4], port: u16, data: &[u8]) -> i32 {
        let Some(Socket::Datagram(socket)) = self.stations[index].socket(handle) else {
            return -1;
        };
        let from_port = socket.port;
        let places = self.places(index);
        if places.is_empty() {
            return -1;
        }
        self.stations[index].sent += data.len() as u64;
        let everyone = to == [255; 4] || (to[3] == 255 && Self::inside(to));
        let mut reached = false;
        for other in 0..self.stations.len() {
            // Where the two share a network: the address the sender has there.
            let theirs = self.places(other);
            let shared = places.iter().find(|(net, _)| theirs.iter().any(|(their_net, address)| their_net == net && (everyone || *address == to)));
            let Some((_, own)) = shared else {
                continue;
            };
            if other == index && everyone {
                continue;
            }
            let own = *own;
            for socket in self.stations[other].sockets.iter_mut().flatten() {
                if let Socket::Datagram(socket) = socket {
                    if socket.port == port && socket.inbox.len() < PACKETS_MOST {
                        socket.inbox.push_back(Packet {
                            from: (own, from_port),
                            data: data.to_vec(),
                        });
                        reached = true;
                    }
                }
            }
            if reached {
                self.stations[other].received += data.len() as u64;
            }
            if !everyone {
                return data.len() as i32;
            }
        }
        if everyone || reached {
            return data.len() as i32;
        }
        // The hour: Kislap answers as a time server does, from the clock of the computer.
        if port == 123 {
            let answer = self.hour_packet(data);
            if let Some(Socket::Datagram(socket)) = self.stations[index].socket(handle) {
                socket.inbox.push_back(Packet { from: (to, 123), data: answer });
            }
            return data.len() as i32;
        }
        if Self::inside(to) {
            // Nobody has that address: the packet is lost, as packets are.
            return data.len() as i32;
        }
        let outside = self.outside;
        if !outside.allows(IpAddr::V4(Ipv4Addr::from(to))) {
            self.stations[index].wants_outside = true;
            return -1;
        }
        let Some(Socket::Datagram(socket)) = self.stations[index].socket(handle) else {
            return -1;
        };
        if socket.outer.is_none() {
            socket.outer = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0))).ok().filter(|outer| outer.set_nonblocking(true).is_ok());
        }
        match &socket.outer {
            Some(outer) => outer.send_to(data, SocketAddr::from((to, port))).map_or(-1, |sent| sent as i32),
            None => -1,
        }
    }

    fn pump_packets(socket: &mut Datagram) {
        let Some(outer) = &socket.outer else {
            return;
        };
        let mut bytes = [0u8; 2048];
        while socket.inbox.len() < PACKETS_MOST {
            match outer.recv_from(&mut bytes) {
                Ok((count, SocketAddr::V4(from))) => socket.inbox.push_back(Packet {
                    from: (from.ip().octets(), from.port()),
                    data: bytes[..count].to_vec(),
                }),
                Ok(_) => {}
                Err(_) => break,
            }
        }
    }

    // ----- ESP-NOW ------------------------------------------------------------------------

    fn now_send(&mut self, index: usize, data: &[u8], micros: u64) -> i32 {
        if !self.stations[index].now || data.len() < 6 || data.len() > 6 + NOW_MOST {
            return -1;
        }
        let to: [u8; 6] = [data[0], data[1], data[2], data[3], data[4], data[5]];
        let payload = &data[6..];
        let from = self.stations[index].mac;
        let everyone = to == [0xFF; 6];
        let mut arrived = false;
        for other in 0..self.stations.len() {
            if other == index || !self.stations[other].now {
                continue;
            }
            // A board is heard by the address of its station, and by that of its own network.
            let theirs = self.stations[other].mac;
            let mut second = theirs;
            second[5] = second[5].wrapping_add(1);
            if !(everyone || to == theirs || to == second) {
                continue;
            }
            let mut frame = from.to_vec();
            frame.extend_from_slice(&to);
            // How strong it came, and the channel.
            frame.push((-41i8) as u8);
            frame.push(1);
            frame.extend_from_slice(payload);
            self.told(other, 0, news::NOW_RECEIVED, frame);
            self.stations[other].now_received += 1;
            arrived = true;
        }
        self.stations[index].now_sent += 1;
        // A frame to everyone is never answered, and counts as sent; one to a board is
        // sent when that board has heard it.
        let mut told = to.to_vec();
        told.push(u8::from(everyone || arrived));
        self.told(index, micros + 1500, news::NOW_SENT, told);
        0
    }

    // ----- what a sketch asks -------------------------------------------------------------

    /// Whether what is asked would, just now, only be a look.
    pub fn looks(&mut self, index: usize, code: u32, a: u32, b: u32, micros: u64) -> bool {
        let Some(station) = self.stations.get_mut(index) else {
            return true;
        };
        match code {
            ask::NEWS => !station.news.iter().any(|(due, ..)| *due <= micros),
            ask::CLOCK | ask::WIFI_STATUS | ask::WIFI_INFO | ask::WIFI_AP_INFO | ask::TCP_STATE | ask::TCP_PEER => true,
            ask::WIFI_MODE => a == 0xff,
            ask::TCP_AVAILABLE => {
                if let Some(stream) = station.stream(a) {
                    Self::pump(stream);
                }
                true
            }
            ask::TCP_READ => match station.stream(a) {
                Some(stream) => {
                    Self::pump(stream);
                    stream.inbox.is_empty()
                }
                None => true,
            },
            ask::TCP_ACCEPT => {
                self.pump_listener(index, a as usize);
                match self.stations[index].socket(a) {
                    Some(Socket::Listener(listener)) => b == 1 || listener.waiting.is_empty(),
                    _ => true,
                }
            }
            ask::UDP_NEXT => match station.socket(a) {
                Some(Socket::Datagram(socket)) => {
                    Self::pump_packets(socket);
                    socket.inbox.is_empty()
                }
                _ => true,
            },
            ask::UDP_READ => match station.socket(a) {
                Some(Socket::Datagram(socket)) => socket.current.as_ref().is_none_or(|(packet, at)| *at >= packet.data.len()),
                _ => true,
            },
            _ => false,
        }
    }

    /// Whether a board has news it has not been told.
    pub fn news(&mut self, index: usize, micros: u64) -> bool {
        let Some(station) = self.stations.get_mut(index) else {
            return false;
        };
        station.micros = micros;
        let any = station.news.iter().any(|(due, ..)| *due <= micros);
        self.broker_checks(index, micros);
        self.tend();
        any
    }

    /// The chip of a board has started again: everything it had open is gone.
    pub fn reset(&mut self, index: usize) {
        if index >= self.stations.len() {
            return;
        }
        self.end_hotspot(index, 0);
        self.leave(index, 0, false);
        self.close_all(index, true);
        let station = &mut self.stations[index];
        station.mode = 0;
        station.join = None;
        station.fixed = None;
        station.news.clear();
        station.now = false;
        station.waits.clear();
        station.micros = 0;
        station.lines_checked = 0;
        station.sockets.clear();
    }

    /// Answers what the sketch of a board asks of its radio.
    pub fn radio(&mut self, index: usize, request: &RadioRequest) -> RadioAnswer {
        let done = |result: i32| RadioAnswer::Done(result, Vec::new());
        if index >= self.stations.len() {
            return done(-1);
        }
        let micros = request.micros;
        self.stations[index].micros = micros;
        self.broker_checks(index, micros);
        self.tend();
        let (a, b) = (request.a, request.b);
        match request.code {
            ask::NEWS => {
                let station = &mut self.stations[index];
                match station.news.iter().position(|(due, ..)| *due <= micros) {
                    Some(at) => {
                        let (_, kind, bytes) = station.news.remove(at).unwrap_or((0, 0, Vec::new()));
                        RadioAnswer::Done(kind, bytes)
                    }
                    None => done(0),
                }
            }
            ask::CLOCK => RadioAnswer::Done(0, self.now_micros().to_le_bytes().to_vec()),
            ask::WIFI_MODE => {
                if !self.stations[index].wifi {
                    return done(-1);
                }
                if a != 0xff {
                    self.set_mode(index, a as u8, micros);
                }
                done(i32::from(self.stations[index].mode))
            }
            ask::WIFI_BEGIN => {
                if !self.stations[index].wifi {
                    return done(-1);
                }
                let (ssid, pass) = two_texts(request.data);
                self.begin(index, &ssid, &pass, micros);
                done(i32::from(self.stations[index].status(micros)))
            }
            ask::WIFI_STATUS => done(i32::from(self.stations[index].status(micros))),
            ask::WIFI_DISCONNECT => {
                self.leave(index, micros, true);
                if a != 0 {
                    let mode = self.stations[index].mode & !STA;
                    self.set_mode(index, mode, micros);
                }
                done(0)
            }
            ask::WIFI_INFO => {
                let station = &self.stations[index];
                let join = station.join.as_ref().filter(|join| micros >= join.done_at && join.result == status::CONNECTED);
                match a {
                    0 => RadioAnswer::Done(0, join.map_or([0; 4], |join| join.lease.ip).to_vec()),
                    1 => RadioAnswer::Done(0, join.map_or([0; 4], |join| join.lease.gateway).to_vec()),
                    2 => RadioAnswer::Done(0, join.map_or([0; 4], |join| join.lease.mask).to_vec()),
                    3 => RadioAnswer::Done(0, join.map_or([0; 4], |join| join.lease.dns).to_vec()),
                    // How strong the network comes in, in dBm: a little less for each board.
                    4 => done(join.map_or(0, |_| -44 - (index as i32 % 5) * 3)),
                    5 => RadioAnswer::Done(0, station.join.as_ref().map_or(Vec::new(), |join| join.ssid.clone().into_bytes())),
                    6 => {
                        let bssid = match join.map(|join| join.net) {
                            Some(Net::Board(owner)) => {
                                let mut mac = self.stations[owner].mac;
                                mac[5] = mac[5].wrapping_add(1);
                                mac
                            }
                            Some(Net::Place) => [0x7C, 0x10, 0xC9, 0x4B, 0x15, 0x01],
                            None => [0; 6],
                        };
                        RadioAnswer::Done(0, bssid.to_vec())
                    }
                    7 => done(match join.map(|join| join.net) {
                        Some(Net::Board(owner)) => self.stations[owner].hotspot.as_ref().map_or(1, |hotspot| i32::from(hotspot.channel)),
                        Some(Net::Place) => 6,
                        None => station.hotspot.as_ref().map_or(1, |hotspot| i32::from(hotspot.channel)),
                    }),
                    8 => RadioAnswer::Done(0, station.join.as_ref().map_or(Vec::new(), |join| join.pass.clone().into_bytes())),
                    9 => RadioAnswer::Done(0, station.hostname.clone().into_bytes()),
                    _ => done(-1),
                }
            }
            ask::WIFI_HOSTNAME => {
                let name = text_of(request.data);
                if name.is_empty() || name.len() > 32 {
                    return done(-1);
                }
                self.stations[index].hostname = name;
                done(0)
            }
            ask::WIFI_SCAN => {
                if !self.stations[index].wifi {
                    return done(-1);
                }
                let (count, bytes) = self.scan(index);
                RadioAnswer::Done(count, bytes)
            }
            ask::WIFI_AP_BEGIN => {
                if !self.stations[index].wifi {
                    return done(-1);
                }
                let (ssid, pass) = two_texts(request.data);
                done(i32::from(self.start_hotspot(index, &ssid, &pass, a as u8, b & 1 != 0, micros)))
            }
            ask::WIFI_AP_END => {
                self.end_hotspot(index, micros);
                if a != 0 {
                    let mode = self.stations[index].mode & !AP;
                    self.set_mode(index, mode, micros);
                }
                done(0)
            }
            ask::WIFI_AP_INFO => {
                let station = &self.stations[index];
                match a {
                    0 => RadioAnswer::Done(0, if station.hotspot.is_some() { AP_ADDRESS } else { [0; 4] }.to_vec()),
                    1 => done(self.stations.iter().filter(|other| other.joined().is_some_and(|join| join.net == Net::Board(index))).count() as i32),
                    2 => RadioAnswer::Done(0, station.hotspot.as_ref().map_or(Vec::new(), |hotspot| hotspot.ssid.clone().into_bytes())),
                    3 => {
                        let mut mac = station.mac;
                        mac[5] = mac[5].wrapping_add(1);
                        RadioAnswer::Done(0, mac.to_vec())
                    }
                    _ => done(-1),
                }
            }
            ask::WIFI_CONFIG => {
                let data = request.data;
                if data.len() < 12 {
                    self.stations[index].fixed = None;
                    return done(0);
                }
                let four = |at: usize| [data[at], data[at + 1], data[at + 2], data[at + 3]];
                let lease = Lease {
                    ip: four(0),
                    gateway: four(4),
                    mask: four(8),
                    dns: if data.len() >= 16 && four(12) != [0; 4] { four(12) } else { four(4) },
                };
                self.stations[index].fixed = if lease.ip == [0; 4] { None } else { Some(lease) };
                if let (Some(fixed), Some(join)) = (self.stations[index].fixed, self.stations[index].join.as_mut()) {
                    join.lease = fixed;
                }
                done(0)
            }
            ask::NET_RESOLVE => self.resolve(index, request),
            ask::TCP_CONNECT => self.connect(index, request),
            ask::TCP_WRITE => done(self.write(index, a, request.data)),
            ask::TCP_AVAILABLE => done(self.stations[index].stream(a).map_or(0, |stream| {
                Self::pump(stream);
                stream.inbox.len() as i32
            })),
            ask::TCP_READ => {
                let Some(stream) = self.stations[index].stream(a) else {
                    return done(-1);
                };
                let got = Self::pump(stream);
                let count = stream.inbox.len().min(request.room);
                let bytes: Vec<u8> = if b == 1 { stream.inbox.iter().take(count).copied().collect() } else { stream.inbox.drain(..count).collect() };
                self.stations[index].received += got as u64;
                RadioAnswer::Done(bytes.len() as i32, bytes)
            }
            ask::TCP_STATE => done(self.stations[index].stream(a).map_or(0, |stream| {
                Self::pump(stream);
                i32::from(!stream.ended || !stream.inbox.is_empty())
            })),
            ask::TCP_CLOSE => {
                self.close(index, a as usize);
                done(0)
            }
            ask::TCP_PEER => match self.stations[index].stream(a) {
                Some(stream) => {
                    let (ip, port) = if b == 1 { stream.local } else { stream.remote };
                    let mut bytes = ip.to_vec();
                    bytes.extend_from_slice(&port.to_le_bytes());
                    RadioAnswer::Done(0, bytes)
                }
                None => done(-1),
            },
            ask::TCP_LISTEN => {
                let port = a as u16;
                let station = &mut self.stations[index];
                let there = station.sockets.iter().position(|socket| matches!(socket, Some(Socket::Listener(listener)) if listener.port == port));
                let handle = match there {
                    Some(at) => at + 1,
                    None => station.add(Socket::Listener(Listener {
                        port,
                        waiting: VecDeque::new(),
                        outer: None,
                    })),
                };
                done(handle as i32)
            }
            ask::TCP_ACCEPT => {
                self.pump_listener(index, a as usize);
                match self.stations[index].socket(a) {
                    Some(Socket::Listener(listener)) => {
                        if b == 1 {
                            done(i32::from(!listener.waiting.is_empty()))
                        } else {
                            done(listener.waiting.pop_front().map_or(0, |handle| handle as i32))
                        }
                    }
                    _ => done(-1),
                }
            }
            ask::UDP_OPEN => {
                let station = &mut self.stations[index];
                let port = if a == 0 { station.port() } else { a as u16 };
                let taken = station.sockets.iter().flatten().any(|socket| matches!(socket, Socket::Datagram(socket) if socket.port == port));
                if taken {
                    return done(-1);
                }
                done(station.add(Socket::Datagram(Datagram {
                    port,
                    inbox: VecDeque::new(),
                    current: None,
                    outer: None,
                })) as i32)
            }
            ask::UDP_SEND => {
                let data = request.data;
                if data.len() < 6 {
                    return done(-1);
                }
                let to = [data[0], data[1], data[2], data[3]];
                let port = u16::from_le_bytes([data[4], data[5]]);
                done(self.send_packet(index, a, to, port, &data[6..]))
            }
            ask::UDP_NEXT => match self.stations[index].socket(a) {
                Some(Socket::Datagram(socket)) => {
                    Self::pump_packets(socket);
                    match socket.inbox.pop_front() {
                        Some(packet) => {
                            let mut from = packet.from.0.to_vec();
                            from.extend_from_slice(&packet.from.1.to_le_bytes());
                            let length = packet.data.len();
                            socket.current = Some((packet, 0));
                            self.stations[index].received += length as u64;
                            RadioAnswer::Done(length as i32, from)
                        }
                        None => {
                            socket.current = None;
                            done(0)
                        }
                    }
                }
                _ => done(-1),
            },
            ask::UDP_READ => match self.stations[index].socket(a) {
                Some(Socket::Datagram(socket)) => match &mut socket.current {
                    Some((packet, at)) => {
                        let count = (packet.data.len() - *at).min(request.room);
                        let bytes = packet.data[*at..*at + count].to_vec();
                        if b != 1 {
                            *at += count;
                        }
                        RadioAnswer::Done(count as i32, bytes)
                    }
                    None => done(0),
                },
                _ => done(-1),
            },
            ask::UDP_CLOSE => {
                self.close(index, a as usize);
                done(0)
            }
            ask::NOW_BEGIN => {
                // The radio must be on: a sketch says so with WiFi.mode() before this.
                if !self.stations[index].wifi || self.stations[index].mode == 0 {
                    return done(-1);
                }
                self.stations[index].now = true;
                done(0)
            }
            ask::NOW_END => {
                self.stations[index].now = false;
                done(0)
            }
            ask::NOW_SEND => done(self.now_send(index, request.data, micros)),
            _ => done(-1),
        }
    }

    /// Whether a board's radio is switched on: as a station, as a network of its own, or
    /// for ESP-NOW. It then takes several times what the chip takes without it.
    pub fn radio_on(&self, index: usize) -> bool {
        self.stations.get(index).is_some_and(|station| station.mode != 0 || station.hotspot.is_some() || station.now)
    }

    /// What a board's radio is doing.
    pub fn view(&self, index: usize) -> RadioView {
        let Some(station) = self.stations.get(index) else {
            return RadioView::default();
        };
        let mut view = RadioView {
            mac: station.mac,
            station: station.mode & STA != 0,
            hotspot: station.hotspot.as_ref().map(|hotspot| hotspot.ssid.clone()),
            status: station.status(station.micros),
            ssid: station.join.as_ref().map_or(String::new(), |join| join.ssid.clone()),
            ip: station.joined().map_or([0; 4], |join| join.lease.ip),
            hostname: station.hostname.clone(),
            guests: self.stations.iter().filter(|other| other.joined().is_some_and(|join| join.net == Net::Board(index))).count(),
            servers: Vec::new(),
            streams: 0,
            sent: station.sent,
            received: station.received,
            now: station.now.then_some((station.now_sent, station.now_received)),
            wants_outside: station.wants_outside,
            mqtt: self
                .lines
                .iter()
                .filter(|each| each.board == index)
                .map(|each| {
                    let client = self.broker.client(each.line);
                    MqttView {
                        asked: each.asked.clone(),
                        stands_in: each.stands_in,
                        filters: client.as_ref().map_or(Vec::new(), |client| client.filters.iter().map(|(filter, _)| filter.clone()).collect()),
                        name: client.map(|client| client.name),
                    }
                })
                .collect(),
        };
        if view.ip == [0; 4] && station.hotspot.is_some() {
            view.ip = AP_ADDRESS;
        }
        for socket in station.sockets.iter().flatten() {
            match socket {
                Socket::Listener(listener) => view.servers.push((listener.port, listener.outer.as_ref().map(|(_, on)| *on))),
                Socket::Stream(_) => view.streams += 1,
                Socket::Datagram(_) => {}
            }
        }
        view
    }
}

/// A world that is only the air: for a chip with nothing on its pins. Whoever has more to
/// give a chip (sensors on its buses) hands the radio on to the air in the same way.
pub struct OnAir<'a> {
    pub air: &'a Mutex<Air>,
    pub board: usize,
}

impl World for OnAir<'_> {
    fn i2c(&mut self, _request: &crate::machine::I2cRequest) -> Result<Vec<u8>, crate::machine::BusError> {
        Err(crate::machine::BusError::NoAnswer)
    }

    fn radio(&mut self, request: &RadioRequest) -> RadioAnswer {
        match self.air.lock() {
            Ok(mut air) => air.radio(self.board, request),
            Err(_) => RadioAnswer::Done(-1, Vec::new()),
        }
    }

    fn radio_looks(&mut self, code: u32, a: u32, b: u32, micros: u64) -> bool {
        self.air.lock().is_ok_and(|mut air| air.looks(self.board, code, a, b, micros))
    }

    fn radio_news(&mut self, micros: u64) -> bool {
        self.air.lock().is_ok_and(|mut air| air.news(self.board, micros))
    }

    fn radio_reset(&mut self) {
        if let Ok(mut air) = self.air.lock() {
            air.reset(self.board);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask_air(air: &mut Air, board: usize, code: u32, a: u32, b: u32, data: &[u8], micros: u64) -> (i32, Vec<u8>) {
        let request = RadioRequest { code, a, b, data, room: 4096, micros };
        loop {
            match air.radio(board, &request) {
                RadioAnswer::Done(result, bytes) => return (result, bytes),
                RadioAnswer::Later(_) => std::thread::sleep(Duration::from_millis(1)),
            }
        }
    }

    fn two_boards() -> (Air, usize, usize) {
        let mut air = Air::new();
        air.clock = Some(1_796_000_000_000_000);
        let first = air.enter([0x34, 0x85, 0x18, 0, 0, 0x10], true);
        let second = air.enter([0x34, 0x85, 0x18, 0, 0, 0x20], true);
        (air, first, second)
    }

    #[test]
    fn a_board_joins_the_wifi_of_the_place_after_a_moment_and_gets_an_address() {
        let (mut air, board, _) = two_boards();
        assert_eq!(ask_air(&mut air, board, ask::WIFI_STATUS, 0, 0, &[], 0).0, i32::from(status::STOPPED));
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"HomeWiFi\0secret12\0", 1000);
        assert_eq!(ask_air(&mut air, board, ask::WIFI_STATUS, 0, 0, &[], 500_000).0, i32::from(status::DISCONNECTED));
        assert_eq!(ask_air(&mut air, board, ask::WIFI_STATUS, 0, 0, &[], 2_000_000).0, i32::from(status::CONNECTED));
        assert_eq!(ask_air(&mut air, board, ask::WIFI_INFO, 0, 0, &[], 2_000_000).1, [10, 77, 0, 11]);
        assert_eq!(ask_air(&mut air, board, ask::WIFI_INFO, 1, 0, &[], 2_000_000).1, GATEWAY);
        // It is told: started, connected, has an address.
        let mut told = Vec::new();
        loop {
            let (kind, bytes) = ask_air(&mut air, board, ask::NEWS, 0, 0, &[], 2_000_000);
            if kind == 0 {
                break;
            }
            told.push(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
        }
        assert_eq!(told, [event::STA_START, event::STA_CONNECTED, event::STA_GOT_IP]);
    }

    #[test]
    fn a_place_with_one_name_turns_away_another_name_and_a_wrong_password() {
        let (mut air, board, other) = two_boards();
        air.place = Some(("Lab".to_owned(), "12345678".to_owned()));
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Home\0x\0", 0);
        assert_eq!(ask_air(&mut air, board, ask::WIFI_STATUS, 0, 0, &[], 5_000_000).0, i32::from(status::NO_SSID));
        ask_air(&mut air, other, ask::WIFI_BEGIN, 0, 0, b"Lab\0wrong\0", 0);
        assert_eq!(ask_air(&mut air, other, ask::WIFI_STATUS, 0, 0, &[], 5_000_000).0, i32::from(status::FAILED));
        ask_air(&mut air, other, ask::WIFI_BEGIN, 0, 0, b"Lab\012345678\0", 6_000_000);
        assert_eq!(ask_air(&mut air, other, ask::WIFI_STATUS, 0, 0, &[], 9_000_000).0, i32::from(status::CONNECTED));
    }

    #[test]
    fn two_boards_on_the_same_wifi_reach_each_other_by_a_stream() {
        let (mut air, server, client) = two_boards();
        for board in [server, client] {
            ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        }
        let later = 3_000_000;
        air.news(server, later);
        air.news(client, later);
        let listener = ask_air(&mut air, server, ask::TCP_LISTEN, 80, 0, &[], later).0;
        assert!(listener > 0);
        // Nobody has come: asking is only a look.
        assert!(air.looks(server, ask::TCP_ACCEPT, listener as u32, 0, later));
        let stream = ask_air(&mut air, client, ask::TCP_CONNECT, 80, 3000, &[10, 77, 0, 11], later).0;
        assert!(stream > 0, "the server is at 10.77.0.11");
        assert!(!air.looks(server, ask::TCP_ACCEPT, listener as u32, 0, later));
        let taken = ask_air(&mut air, server, ask::TCP_ACCEPT, listener as u32, 0, &[], later).0;
        assert!(taken > 0);
        assert_eq!(ask_air(&mut air, client, ask::TCP_WRITE, stream as u32, 0, b"hello", later).0, 5);
        assert_eq!(ask_air(&mut air, server, ask::TCP_AVAILABLE, taken as u32, 0, &[], later).0, 5);
        assert_eq!(ask_air(&mut air, server, ask::TCP_READ, taken as u32, 0, &[], later).1, b"hello");
        // Who is at the other end.
        assert_eq!(ask_air(&mut air, server, ask::TCP_PEER, taken as u32, 0, &[], later).1[..4], [10, 77, 0, 12]);
        // The answer, and then the server hangs up: what it said can still be read.
        ask_air(&mut air, server, ask::TCP_WRITE, taken as u32, 0, b"world", later);
        ask_air(&mut air, server, ask::TCP_CLOSE, taken as u32, 0, &[], later);
        assert_eq!(ask_air(&mut air, client, ask::TCP_STATE, stream as u32, 0, &[], later).0, 1);
        assert_eq!(ask_air(&mut air, client, ask::TCP_READ, stream as u32, 0, &[], later).1, b"world");
        assert_eq!(ask_air(&mut air, client, ask::TCP_STATE, stream as u32, 0, &[], later).0, 0);
        // A port nobody listens on refuses at once.
        assert_eq!(ask_air(&mut air, client, ask::TCP_CONNECT, 81, 3000, &[10, 77, 0, 11], later).0, -1);
    }

    #[test]
    fn a_board_that_is_not_on_a_network_reaches_nothing() {
        let (mut air, server, client) = two_boards();
        ask_air(&mut air, server, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(server, 3_000_000);
        ask_air(&mut air, server, ask::TCP_LISTEN, 80, 0, &[], 3_000_000);
        assert_eq!(ask_air(&mut air, client, ask::TCP_CONNECT, 80, 3000, &[10, 77, 0, 11], 3_000_000).0, -1);
    }

    #[test]
    fn a_board_makes_a_network_and_another_joins_it() {
        let (mut air, host, guest) = two_boards();
        assert_eq!(ask_air(&mut air, host, ask::WIFI_AP_BEGIN, 1, 0, b"Kislap-Board\0password\0", 0).0, 1);
        assert_eq!(ask_air(&mut air, host, ask::WIFI_AP_INFO, 0, 0, &[], 0).1, AP_ADDRESS);
        // It is seen by the other, with a password wanted.
        let (count, seen) = ask_air(&mut air, guest, ask::WIFI_SCAN, 0, 0, &[], 0);
        assert_eq!(count, 2);
        assert!(seen.windows(12).any(|window| window == b"Kislap-Board"));
        ask_air(&mut air, guest, ask::WIFI_BEGIN, 0, 0, b"Kislap-Board\0nope\0", 0);
        assert_eq!(ask_air(&mut air, guest, ask::WIFI_STATUS, 0, 0, &[], 5_000_000).0, i32::from(status::FAILED));
        ask_air(&mut air, guest, ask::WIFI_BEGIN, 0, 0, b"Kislap-Board\0password\0", 5_000_000);
        assert_eq!(ask_air(&mut air, guest, ask::WIFI_STATUS, 0, 0, &[], 8_000_000).0, i32::from(status::CONNECTED));
        assert_eq!(ask_air(&mut air, guest, ask::WIFI_INFO, 1, 0, &[], 8_000_000).1, AP_ADDRESS);
        air.news(guest, 8_000_000);
        assert_eq!(ask_air(&mut air, host, ask::WIFI_AP_INFO, 1, 0, &[], 8_000_000).0, 1);
        // The guest reaches a server of the host at 192.168.4.1.
        let listener = ask_air(&mut air, host, ask::TCP_LISTEN, 80, 0, &[], 8_000_000).0;
        assert!(ask_air(&mut air, guest, ask::TCP_CONNECT, 80, 3000, &AP_ADDRESS, 8_000_000).0 > 0);
        assert!(ask_air(&mut air, host, ask::TCP_ACCEPT, listener as u32, 0, &[], 8_000_000).0 > 0);
        // The host takes its network down: the guest has lost it.
        ask_air(&mut air, host, ask::WIFI_AP_END, 1, 0, &[], 9_000_000);
        assert_eq!(ask_air(&mut air, guest, ask::WIFI_STATUS, 0, 0, &[], 9_000_000).0, i32::from(status::LOST));
    }

    #[test]
    fn the_gateway_answers_as_a_web_server_and_tells_the_hour() {
        let (mut air, board, _) = two_boards();
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(board, 3_000_000);
        assert_eq!(ask_air(&mut air, board, ask::NET_RESOLVE, 0, 0, b"kislap.test\0", 3_000_000).1, GATEWAY);
        let stream = ask_air(&mut air, board, ask::TCP_CONNECT, 80, 3000, b"kislap.test\0", 3_000_000).0;
        assert!(stream > 0);
        ask_air(&mut air, board, ask::TCP_WRITE, stream as u32, 0, b"GET /time HTTP/1.1\r\nHost: kislap.test\r\n\r\n", 3_000_000);
        let answer = String::from_utf8(ask_air(&mut air, board, ask::TCP_READ, stream as u32, 0, &[], 3_000_000).1).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200 OK\r\n"), "{answer}");
        assert!(answer.ends_with("{\"unix\":1796000000,\"iso\":\"2026-11-30T00:53:20Z\"}"), "{answer}");
        // What is posted to /echo comes back, also when it comes in two pieces.
        let stream = ask_air(&mut air, board, ask::TCP_CONNECT, 80, 3000, b"kislap.test\0", 3_000_000).0 as u32;
        ask_air(&mut air, board, ask::TCP_WRITE, stream, 0, b"POST /echo HTTP/1.1\r\nContent-Length: 9\r\n\r\ntemp", 3_000_000);
        assert_eq!(ask_air(&mut air, board, ask::TCP_AVAILABLE, stream, 0, &[], 3_000_000).0, 0);
        ask_air(&mut air, board, ask::TCP_WRITE, stream, 0, b"=25.5", 3_000_000);
        let answer = String::from_utf8(ask_air(&mut air, board, ask::TCP_READ, stream, 0, &[], 3_000_000).1).unwrap();
        assert!(answer.ends_with("\r\n\r\ntemp=25.5"), "{answer}");
    }

    #[test]
    fn the_hour_is_answered_as_a_time_server_answers_it() {
        let (mut air, board, _) = two_boards();
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(board, 3_000_000);
        let socket = ask_air(&mut air, board, ask::UDP_OPEN, 2390, 0, &[], 3_000_000).0 as u32;
        let mut packet = vec![129, 200, 15, 152, 123, 0];
        let mut asked = vec![0u8; 48];
        asked[0] = 0x1B;
        asked[40..48].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        packet.extend_from_slice(&asked);
        assert_eq!(ask_air(&mut air, board, ask::UDP_SEND, socket, 0, &packet, 3_000_000).0, 48);
        let (length, from) = ask_air(&mut air, board, ask::UDP_NEXT, socket, 0, &[], 3_000_000);
        assert_eq!((length, &from[..4], u16::from_le_bytes([from[4], from[5]])), (48, &[129, 200, 15, 152][..], 123));
        let answer = ask_air(&mut air, board, ask::UDP_READ, socket, 0, &[], 3_000_000).1;
        assert_eq!(answer[0] & 7, 4, "it is a server that answers");
        assert_eq!(answer[24..32], [1, 2, 3, 4, 5, 6, 7, 8], "what the board sent comes back as where it came from");
        let seconds = u32::from_be_bytes([answer[40], answer[41], answer[42], answer[43]]);
        assert_eq!(u64::from(seconds) - 2_208_988_800, 1_796_000_000);
    }

    #[test]
    fn packets_go_from_board_to_board_and_to_everyone() {
        let (mut air, first, second) = two_boards();
        for board in [first, second] {
            ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
            air.news(board, 3_000_000);
        }
        let later = 3_000_000;
        let here = ask_air(&mut air, first, ask::UDP_OPEN, 4210, 0, &[], later).0 as u32;
        let there = ask_air(&mut air, second, ask::UDP_OPEN, 4210, 0, &[], later).0 as u32;
        let mut packet = vec![10, 77, 0, 12];
        packet.extend_from_slice(&4210u16.to_le_bytes());
        packet.extend_from_slice(b"ping");
        assert_eq!(ask_air(&mut air, first, ask::UDP_SEND, here, 0, &packet, later).0, 4);
        let (length, from) = ask_air(&mut air, second, ask::UDP_NEXT, there, 0, &[], later);
        assert_eq!((length, &from[..4]), (4, &[10, 77, 0, 11][..]));
        assert_eq!(ask_air(&mut air, second, ask::UDP_READ, there, 0, &[], later).1, b"ping");
        // To everyone: the sender does not hear itself.
        let mut packet = vec![255, 255, 255, 255];
        packet.extend_from_slice(&4210u16.to_le_bytes());
        packet.extend_from_slice(b"all");
        ask_air(&mut air, second, ask::UDP_SEND, there, 0, &packet, later);
        assert_eq!(ask_air(&mut air, first, ask::UDP_NEXT, here, 0, &[], later).0, 3);
        assert_eq!(ask_air(&mut air, second, ask::UDP_NEXT, there, 0, &[], later).0, 0);
    }

    #[test]
    fn frames_of_esp_now_arrive_with_who_sent_them_and_the_sender_is_told() {
        let (mut air, first, second) = two_boards();
        // The radio must be on first.
        assert_eq!(ask_air(&mut air, first, ask::NOW_BEGIN, 0, 0, &[], 0).0, -1);
        for board in [first, second] {
            ask_air(&mut air, board, ask::WIFI_MODE, 1, 0, &[], 0);
            assert_eq!(ask_air(&mut air, board, ask::NOW_BEGIN, 0, 0, &[], 0).0, 0);
            while ask_air(&mut air, board, ask::NEWS, 0, 0, &[], 0).0 != 0 {}
        }
        let mut frame = vec![0x34, 0x85, 0x18, 0, 0, 0x20];
        frame.extend_from_slice(b"hi");
        assert_eq!(ask_air(&mut air, first, ask::NOW_SEND, 0, 0, &frame, 1000).0, 0);
        assert!(air.news(second, 0));
        let (kind, bytes) = ask_air(&mut air, second, ask::NEWS, 0, 0, &[], 0);
        assert_eq!(kind, news::NOW_RECEIVED);
        assert_eq!(bytes[..6], [0x34, 0x85, 0x18, 0, 0, 0x10]);
        assert_eq!(&bytes[14..], b"hi");
        // The sender hears a moment later that it arrived.
        assert!(!air.news(first, 1000));
        assert!(air.news(first, 3000));
        let (kind, bytes) = ask_air(&mut air, first, ask::NEWS, 0, 0, &[], 3000);
        assert_eq!((kind, bytes[6]), (news::NOW_SENT, 1));
        // To an address nobody has: it is told that it did not arrive.
        let mut frame = vec![1, 2, 3, 4, 5, 6];
        frame.extend_from_slice(b"hi");
        ask_air(&mut air, first, ask::NOW_SEND, 0, 0, &frame, 4000);
        let (kind, bytes) = ask_air(&mut air, first, ask::NEWS, 0, 0, &[], 9000);
        assert_eq!((kind, bytes[6]), (news::NOW_SENT, 0));
        // A frame that is too long is not sent at all.
        assert_eq!(ask_air(&mut air, first, ask::NOW_SEND, 0, 0, &[0xFF; 300], 9000).0, -1);
    }

    #[test]
    fn outside_is_not_reached_until_it_is_allowed_and_the_board_says_it_asked() {
        let (mut air, board, _) = two_boards();
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(board, 3_000_000);
        assert_eq!(ask_air(&mut air, board, ask::TCP_CONNECT, 80, 3000, b"example.com\0", 3_000_000).0, -1);
        assert!(air.view(board).wants_outside);
        assert!(!Outside { internet: true, own_network: false }.allows(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1))));
        assert!(!Outside { internet: true, own_network: false }.allows(IpAddr::V4(Ipv4Addr::LOCALHOST)));
        assert!(Outside { internet: true, own_network: false }.allows(IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34))));
        assert!(Outside::ALL.allows(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    }

    #[test]
    fn a_server_opened_to_the_computer_is_reached_by_a_real_stream() {
        let (mut air, board, _) = two_boards();
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(board, 3_000_000);
        let listener = ask_air(&mut air, board, ask::TCP_LISTEN, 80, 0, &[], 3_000_000).0 as u32;
        assert!(air.expose(board, 81).is_err(), "there is no server on port 81");
        let door = air.expose(board, 80).expect("a place on the computer");
        assert_eq!(air.expose(board, 80), Ok(door), "asked again, it is the same one");
        // The board is 10.77.0.11 in its network: on the computer it is at 127.77.0.11
        // where that is free, and at an address of the computer in any case.
        assert!(door.ip().is_loopback(), "{door}");
        let mut browser = TcpStream::connect(door).expect("the server of the board");
        browser.write_all(b"GET / HTTP/1.0\r\n\r\n").unwrap();
        // The board takes who came, reads what was asked and answers.
        let mut taken = 0;
        for _ in 0..500 {
            taken = ask_air(&mut air, board, ask::TCP_ACCEPT, listener, 0, &[], 3_000_000).0;
            if taken > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(taken > 0);
        let mut asked = Vec::new();
        for _ in 0..500 {
            asked.extend(ask_air(&mut air, board, ask::TCP_READ, taken as u32, 0, &[], 3_000_000).1);
            if asked.ends_with(b"\r\n\r\n") {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(asked, b"GET / HTTP/1.0\r\n\r\n");
        ask_air(&mut air, board, ask::TCP_WRITE, taken as u32, 0, b"HTTP/1.0 200 OK\r\n\r\nfrom the board", 3_000_000);
        ask_air(&mut air, board, ask::TCP_CLOSE, taken as u32, 0, &[], 3_000_000);
        let mut answer = String::new();
        browser.read_to_string(&mut answer).unwrap();
        assert!(answer.ends_with("from the board"), "{answer}");
        assert_eq!(air.view(board).servers, [(80, Some(door))]);
        // A server begun later is opened without being asked for: the board is open to
        // the computer, and where the computer gives it, at the same address.
        let second = ask_air(&mut air, board, ask::TCP_LISTEN, 81, 0, &[], 3_000_000).0 as u32;
        assert_eq!(ask_air(&mut air, board, ask::TCP_ACCEPT, second, 0, &[], 3_000_000).0, 0, "nobody has come yet");
        let servers = air.view(board).servers;
        let other = servers.iter().find(|(port, _)| *port == 81).and_then(|(_, door)| *door).expect("the second server is open too");
        assert!(other.ip().is_loopback() && other != door, "{other}");
        TcpStream::connect(other).expect("the second server of the board");
        // Its chip starts again and its sketch begins the server again: open as before.
        air.reset(board);
        assert!(air.view(board).servers.is_empty());
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        air.news(board, 3_000_000);
        let again = ask_air(&mut air, board, ask::TCP_LISTEN, 80, 0, &[], 3_000_000).0 as u32;
        ask_air(&mut air, board, ask::TCP_ACCEPT, again, 0, &[], 3_000_000);
        assert!(air.view(board).servers.iter().any(|(port, door)| *port == 80 && door.is_some()));
    }

    #[test]
    fn every_board_has_an_address_of_the_computer_to_itself() {
        assert_eq!(home_of([10, 77, 0, 11]), [127, 77, 0, 11]);
        assert_eq!(home_of(AP_ADDRESS), [127, 168, 4, 1]);
        assert_eq!(page_address(SocketAddr::from(([127, 77, 0, 11], 80))), "http://127.77.0.11/");
        assert_eq!(page_address(SocketAddr::from(([127, 0, 0, 1], 8080))), "http://127.0.0.1:8080/");
        assert_eq!(door_words(SocketAddr::from(([127, 77, 0, 12], 81))), "127.77.0.12, port 81");
    }

    #[test]
    fn a_chip_that_starts_again_has_nothing_open_and_its_guests_are_told() {
        let (mut air, server, client) = two_boards();
        for board in [server, client] {
            ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
            air.news(board, 3_000_000);
        }
        let later = 3_000_000;
        ask_air(&mut air, server, ask::TCP_LISTEN, 80, 0, &[], later);
        let stream = ask_air(&mut air, client, ask::TCP_CONNECT, 80, 3000, &[10, 77, 0, 11], later).0 as u32;
        air.reset(server);
        assert_eq!(ask_air(&mut air, client, ask::TCP_STATE, stream, 0, &[], later).0, 0);
        assert_eq!(ask_air(&mut air, client, ask::TCP_WRITE, stream, 0, b"x", later).0, -1);
        assert_eq!(air.view(server).status, status::STOPPED);
        assert!(air.view(server).servers.is_empty());
    }

    #[test]
    fn dates_are_written_as_the_calendar_has_them() {
        assert_eq!(iso_of(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_of(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_of(1_796_000_000), "2026-11-30T00:53:20Z");
    }

    /// A packet of MQTT: its first byte, and the parts of the rest.
    fn mqtt(first: u8, parts: &[&[u8]]) -> Vec<u8> {
        let body: Vec<u8> = parts.concat();
        assert!(body.len() < 128);
        let mut out = vec![first, body.len() as u8];
        out.extend_from_slice(&body);
        out
    }

    /// A text as MQTT writes it: its length in two bytes, and the text.
    fn worded(text: &str) -> Vec<u8> {
        let mut out = (text.len() as u16).to_be_bytes().to_vec();
        out.extend_from_slice(text.as_bytes());
        out
    }

    #[test]
    fn two_boards_meet_at_the_broker_of_the_air() {
        let (mut air, lamp, switch) = two_boards();
        for board in [lamp, switch] {
            ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        }
        let later = 3_000_000;
        air.news(lamp, later);
        air.news(switch, later);
        // By its name, and by the address of the gateway.
        assert_eq!(ask_air(&mut air, lamp, ask::NET_RESOLVE, 0, 0, b"broker.kislap.test\0", later).1, GATEWAY);
        let to_lamp = ask_air(&mut air, lamp, ask::TCP_CONNECT, 1883, 3000, b"broker.kislap.test\0", later).0 as u32;
        let to_switch = ask_air(&mut air, switch, ask::TCP_CONNECT, 1883, 3000, &GATEWAY, later).0 as u32;
        assert!(to_lamp > 0 && to_switch > 0);
        // Nothing has come yet: asking is only a look.
        assert!(air.looks(lamp, ask::TCP_READ, to_lamp, 0, later));
        // The lamp says who it is, leaves a will that is to be retained, and listens.
        let hello = mqtt(0x10, &[&worded("MQTT"), &[4, 0x26, 0, 15], &worded("lamp"), &worded("lamp/there"), &worded("no")]);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &hello, later).0, hello.len() as i32);
        assert!(!air.looks(lamp, ask::TCP_READ, to_lamp, 0, later));
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, [0x20, 2, 0, 0]);
        ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &mqtt(0x82, &[&[0, 1], &worded("lamp/set"), &[0]]), later);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, [0x90, 3, 0, 1, 0]);
        // The switch says who it is, listens for the will of the lamp, and publishes.
        ask_air(&mut air, switch, ask::TCP_WRITE, to_switch, 0, &mqtt(0x10, &[&worded("MQTT"), &[4, 0x02, 0, 15], &worded("switch")]), later);
        ask_air(&mut air, switch, ask::TCP_WRITE, to_switch, 0, &mqtt(0x82, &[&[0, 1], &worded("lamp/there"), &[0]]), later);
        assert_eq!(ask_air(&mut air, switch, ask::TCP_READ, to_switch, 0, &[], later).1, [0x20, 2, 0, 0, 0x90, 3, 0, 1, 0]);
        let said = mqtt(0x30, &[&worded("lamp/set"), b"on"]);
        ask_air(&mut air, switch, ask::TCP_WRITE, to_switch, 0, &said, later);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, said);
        // What the panel of a board shows, and the window of the broker.
        let view = air.view(lamp);
        assert_eq!(view.mqtt.len(), 1);
        assert_eq!((view.mqtt[0].asked.as_str(), view.mqtt[0].stands_in, view.mqtt[0].name.as_deref()), ("broker.kislap.test", false, Some("lamp")));
        assert_eq!(view.mqtt[0].filters, ["lamp/set"]);
        let seen = air.broker();
        assert_eq!(seen.clients.len(), 2);
        assert_eq!(seen.clients[0].from, "esp32-000010");
        let first = &seen.messages[0];
        assert_eq!((first.from.as_str(), first.topic.as_str(), first.payload.as_slice(), first.heard_by), ("switch", "lamp/set", b"on".as_slice(), 1));
        // Whoever sits at the bench publishes too.
        air.publish("you", "lamp/set", b"off", false).unwrap();
        assert!(air.publish("you", "lamp/#", b"off", false).is_err());
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, mqtt(0x30, &[&worded("lamp/set"), b"off"]));
        // The chip of the lamp starts again. Nobody said goodbye, so its will is
        // published: the switch hears it, and it is kept for whoever comes later.
        air.reset(lamp);
        assert_eq!(ask_air(&mut air, switch, ask::TCP_READ, to_switch, 0, &[], later).1, mqtt(0x30, &[&worded("lamp/there"), b"no"]));
        assert_eq!(air.broker().clients.len(), 1);
        assert_eq!(air.broker().retained, [("lamp/there".to_owned(), b"no".to_vec())]);
        assert!(air.view(lamp).mqtt.is_empty());
        // The switch says goodbye and closes: nothing is left.
        ask_air(&mut air, switch, ask::TCP_WRITE, to_switch, 0, &[0xE0, 0], later);
        assert_eq!(ask_air(&mut air, switch, ask::TCP_STATE, to_switch, 0, &[], later).0, 0);
        ask_air(&mut air, switch, ask::TCP_CLOSE, to_switch, 0, &[], later);
        assert!(air.broker().clients.is_empty());
        assert_eq!(air.broker().count, 3);
    }

    #[test]
    fn a_broker_outside_is_answered_by_the_one_of_the_air_while_the_outside_is_shut() {
        let (mut air, board, _) = two_boards();
        ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        let later = 3_000_000;
        air.news(board, later);
        // A broker on the internet by its name, and one at home by its address.
        let far = ask_air(&mut air, board, ask::TCP_CONNECT, 1883, 3000, b"broker.hivemq.com\0", later).0 as u32;
        let near = ask_air(&mut air, board, ask::TCP_CONNECT, 1883, 3000, &[192, 168, 1, 100], later).0 as u32;
        assert!(far > 0 && near > 0);
        ask_air(&mut air, board, ask::TCP_WRITE, far, 0, &mqtt(0x10, &[&worded("MQTT"), &[4, 0x02, 0, 15], &worded("far")]), later);
        assert_eq!(ask_air(&mut air, board, ask::TCP_READ, far, 0, &[], later).1, [0x20, 2, 0, 0]);
        let view = air.view(board);
        assert_eq!(view.mqtt.len(), 2);
        assert!(view.mqtt[0].stands_in && view.mqtt[1].stands_in);
        assert_eq!((view.mqtt[0].asked.as_str(), view.mqtt[1].asked.as_str()), ("broker.hivemq.com", "192.168.1.100"));
        assert_eq!((view.mqtt[0].name.as_deref(), view.mqtt[1].name.as_deref()), (Some("far"), None));
        // It was answered, so it has not asked for the outside in vain.
        assert!(!view.wants_outside);
        assert!(air.take_log().iter().any(|line| line.contains("broker.hivemq.com") && line.contains("in its place")));
        // Another port of the same server is the outside, and that is shut.
        assert_eq!(ask_air(&mut air, board, ask::TCP_CONNECT, 8883, 3000, b"broker.hivemq.com\0", later).0, -1);
        assert!(air.view(board).wants_outside);
        // A board that is on no network has no broker either.
        let (mut air, board, _) = two_boards();
        assert_eq!(ask_air(&mut air, board, ask::TCP_CONNECT, 1883, 3000, b"broker.kislap.test\0", 0).0, -1);
    }

    #[test]
    fn which_servers_are_shut_out_follows_what_is_allowed() {
        let mut air = Air::new();
        for name in ["broker.hivemq.com", "192.168.1.100", "raspberrypi.local", "raspberrypi", "127.0.0.1", "8.8.8.8"] {
            assert!(air.shut_out(name), "{name}");
        }
        // The addresses of the air itself are never outside.
        assert!(!air.shut_out("10.77.0.99") && !air.shut_out("192.168.4.2"));
        air.outside = Outside { internet: true, own_network: false };
        assert!(!air.shut_out("broker.hivemq.com") && !air.shut_out("8.8.8.8"));
        assert!(air.shut_out("192.168.1.100") && air.shut_out("raspberrypi.local") && air.shut_out("127.0.0.1"));
        air.outside = Outside { internet: false, own_network: true };
        assert!(air.shut_out("broker.hivemq.com") && air.shut_out("8.8.8.8"));
        assert!(!air.shut_out("192.168.1.100") && !air.shut_out("raspberrypi.local") && !air.shut_out("raspberrypi"));
    }

    /// Reads what has come down a stream of this computer, giving it a moment to arrive.
    fn heard(air: &mut Air, stream: &mut TcpStream, wanted: usize) -> Vec<u8> {
        stream.set_read_timeout(Some(Duration::from_millis(5))).unwrap();
        let began = Instant::now();
        let mut all = Vec::new();
        while all.len() < wanted && began.elapsed() < Duration::from_secs(5) {
            air.tend();
            let mut some = [0u8; 512];
            if let Ok(count) = stream.read(&mut some) {
                all.extend_from_slice(&some[..count]);
            }
        }
        all
    }

    #[test]
    fn a_program_on_this_computer_speaks_to_the_boards_through_the_broker() {
        let (mut air, lamp, _) = two_boards();
        ask_air(&mut air, lamp, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        let later = 3_000_000;
        air.news(lamp, later);
        let to_lamp = ask_air(&mut air, lamp, ask::TCP_CONNECT, 1883, 3000, &GATEWAY, later).0 as u32;
        ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &mqtt(0x10, &[&worded("MQTT"), &[4, 0x02, 0, 0], &worded("lamp")]), later);
        ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &mqtt(0x82, &[&[0, 1], &worded("lamp/set"), &[0]]), later);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, [0x20, 2, 0, 0, 0x90, 3, 0, 1, 0]);
        // Shut, nothing of the computer reaches it. Opened, it is on a port of this
        // computer alone, and asking twice gives the same.
        assert_eq!(air.broker().open_on, None);
        let port = air.open_broker().expect("a port of the computer");
        assert_eq!(air.open_broker(), Ok(port));
        assert_eq!(air.broker().open_on, Some(port));

        // A program connects as a board would, with a will, listens, and publishes.
        let mut program = TcpStream::connect(("127.0.0.1", port)).expect("the door of the broker");
        program.write_all(&mqtt(0x10, &[&worded("MQTT"), &[4, 0x06, 0, 0], &worded("explorer"), &worded("explorer/there"), &worded("no")])).unwrap();
        program.write_all(&mqtt(0x82, &[&[0, 9], &worded("lamp/#"), &[0]])).unwrap();
        assert_eq!(heard(&mut air, &mut program, 9), [0x20, 2, 0, 0, 0x90, 3, 0, 9, 0]);
        let names: Vec<String> = air.broker().clients.iter().map(|client| format!("{} of {}", client.name, client.from)).collect();
        assert_eq!(names, ["lamp of esp32-000010", "explorer of this computer"]);
        let said = mqtt(0x30, &[&worded("lamp/set"), b"on"]);
        program.write_all(&said).unwrap();
        // The board hears it, and the program hears itself, as it subscribed to lamp/#.
        assert_eq!(heard(&mut air, &mut program, said.len()), said);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, said);
        // What the board publishes reaches the program.
        ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &mqtt(0x82, &[&[0, 2], &worded("explorer/#"), &[0]]), later);
        assert_eq!(ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1, [0x90, 3, 0, 2, 0]);
        let state = mqtt(0x30, &[&worded("lamp/state"), b"on"]);
        ask_air(&mut air, lamp, ask::TCP_WRITE, to_lamp, 0, &state, later);
        assert_eq!(heard(&mut air, &mut program, state.len()), state);
        // The program is closed without a goodbye: its will reaches the board.
        drop(program);
        let began = Instant::now();
        let mut will = Vec::new();
        while will.is_empty() && began.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(2));
            air.tend();
            will = ask_air(&mut air, lamp, ask::TCP_READ, to_lamp, 0, &[], later).1;
        }
        assert_eq!(will, mqtt(0x30, &[&worded("explorer/there"), b"no"]));
        assert_eq!(air.broker().clients.len(), 1);
    }

    #[test]
    fn a_board_that_falls_silent_is_put_out_by_the_broker_and_its_will_is_heard() {
        let (mut air, quiet, watch) = two_boards();
        for board in [quiet, watch] {
            ask_air(&mut air, board, ask::WIFI_BEGIN, 0, 0, b"Net\0\0", 0);
        }
        let later = 3_000_000;
        air.news(quiet, later);
        air.news(watch, later);
        let to_quiet = ask_air(&mut air, quiet, ask::TCP_CONNECT, 1883, 3000, &GATEWAY, later).0 as u32;
        let to_watch = ask_air(&mut air, watch, ask::TCP_CONNECT, 1883, 3000, &GATEWAY, later).0 as u32;
        // A keep-alive of ten seconds, and a will.
        ask_air(&mut air, quiet, ask::TCP_WRITE, to_quiet, 0, &mqtt(0x10, &[&worded("MQTT"), &[4, 0x06, 0, 10], &worded("quiet"), &worded("quiet/there"), &worded("no")]), later);
        ask_air(&mut air, watch, ask::TCP_WRITE, to_watch, 0, &mqtt(0x10, &[&worded("MQTT"), &[4, 0x02, 0, 0], &worded("watch")]), later);
        ask_air(&mut air, watch, ask::TCP_WRITE, to_watch, 0, &mqtt(0x82, &[&[0, 1], &worded("quiet/#"), &[0]]), later);
        assert_eq!(ask_air(&mut air, quiet, ask::TCP_READ, to_quiet, 0, &[], later).1, [0x20, 2, 0, 0]);
        assert_eq!(ask_air(&mut air, watch, ask::TCP_READ, to_watch, 0, &[], later).1, [0x20, 2, 0, 0, 0x90, 3, 0, 1, 0]);
        // The clock of the quiet board goes on, and its sketch says nothing.
        air.news(quiet, later + 14_900_000);
        assert_eq!(air.broker().clients.len(), 2);
        assert_eq!(ask_air(&mut air, quiet, ask::TCP_STATE, to_quiet, 0, &[], later + 14_900_000).0, 1);
        air.news(quiet, later + 15_200_000);
        assert_eq!(air.broker().clients.len(), 1);
        assert_eq!(ask_air(&mut air, quiet, ask::TCP_STATE, to_quiet, 0, &[], later + 15_200_000).0, 0);
        assert_eq!(ask_air(&mut air, watch, ask::TCP_READ, to_watch, 0, &[], later).1, mqtt(0x30, &[&worded("quiet/there"), b"no"]));
        // The one that asked for no keep-alive may be silent for ever.
        air.news(watch, later + 3_600_000_000);
        assert_eq!(air.broker().clients.len(), 1);
    }
}
