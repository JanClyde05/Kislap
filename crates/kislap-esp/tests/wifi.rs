//! The radio of the chip, tried with sketches as the compiler made them: boards that join
//! the Wi-Fi of the place, ask the gateway, serve and ask each other, make a network of
//! their own, call each other by ESP-NOW, ask the hour, keep things through a restart, and
//! speak MQTT through the broker of the air with the library most sketches use.
//! Nothing here reaches the network of the computer, but for one stream to itself.

use kislap_esp::{Air, Chip, Drive, Image, Machine, OnAir, State, TICKS_PER_SECOND};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

const ASK: &[u8] = include_bytes!("sketches/net-ask/net-ask.esp32c3.elf");
const HOST: &[u8] = include_bytes!("sketches/net-host/net-host.esp32c3.elf");
const GUEST: &[u8] = include_bytes!("sketches/net-guest/net-guest.esp32c3.elf");
const KEEP: &[u8] = include_bytes!("sketches/keep/keep.esp32c3.elf");
const WEB: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-web/esp-web.esp32c3.elf");
const MIRROR: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-mirror/esp-mirror.esp32c3.elf");
const PING: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-now-ping/esp-now-ping.esp32c3.elf");
const TIME: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-time/esp-time.esp32s3.elf");
const MQTT_ASK: &[u8] = include_bytes!("sketches/mqtt-ask/mqtt-ask.esp32c3.elf");
const MQTT_HEAR: &[u8] = include_bytes!("sketches/mqtt-hear/mqtt-hear.esp32c3.elf");
const LAMP: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-mqtt-lamp/esp-mqtt-lamp.esp32c3.elf");
const SWITCH: &[u8] = include_bytes!("../../../assets/esp/sketches/esp-mqtt-switch/esp-mqtt-switch.esp32c3.elf");

/// The hour of the world in these tests: 30 November 2026, 00:53:20 in Greenwich.
const HOUR: u64 = 1_796_000_000;

/// Boards in one air, with nothing on their pins.
struct Boards {
    air: Arc<Mutex<Air>>,
    machines: Vec<Machine>,
    said: Vec<String>,
}

impl Boards {
    fn new() -> Self {
        let air = Air::shared();
        air.lock().unwrap().clock = Some(HOUR * 1_000_000);
        Self {
            air,
            machines: Vec::new(),
            said: Vec::new(),
        }
    }

    fn add(&mut self, chip: Chip, elf: &[u8]) -> usize {
        let mut machine = Machine::new(chip, Arc::new(Image::parse(elf).expect("a program")));
        // Every board has an address of its own, as from the factory.
        machine.mac[5] = machine.mac[5].wrapping_add(4 * self.machines.len() as u8);
        let board = self.air.lock().unwrap().enter(machine.mac, true);
        assert_eq!(board, self.machines.len());
        self.machines.push(machine);
        self.said.push(String::new());
        board
    }

    /// Runs every board for so many seconds, half a millisecond at a time in turns.
    fn run(&mut self, seconds: f64) {
        let slices = (seconds * 2000.0).round() as u64;
        for _ in 0..slices {
            for (board, machine) in self.machines.iter_mut().enumerate() {
                let until = machine.ticks() + TICKS_PER_SECOND / 2000;
                let mut world = OnAir { air: &self.air, board };
                while machine.ticks() < until {
                    machine.run(until, &mut world);
                }
                self.said[board].push_str(&String::from_utf8_lossy(&machine.take_serial(0)));
            }
        }
    }

    fn take(&mut self, board: usize) -> String {
        std::mem::take(&mut self.said[board])
    }
}

/// The line of what was said that begins so.
fn line<'a>(said: &'a str, begins: &str) -> &'a str {
    said.lines().find(|line| line.starts_with(begins)).unwrap_or_else(|| panic!("no line that begins \"{begins}\" in:\n{said}"))
}

#[test]
fn a_board_joins_asks_the_gateway_and_the_time_server() {
    let mut boards = Boards::new();
    let board = boards.add(Chip::Esp32C3, ASK);
    boards.run(6.0);
    let said = boards.take(board);
    assert!(said.contains("status before: 254"), "{said}");
    assert!(said.contains("event: got 10.77.0.11"), "{said}");
    let joined = line(&said, "joined after ");
    let took: u32 = joined["joined after ".len()..].split(' ').next().unwrap().parse().unwrap();
    assert!((1300..=1900).contains(&took), "{joined}");
    assert!(joined.ends_with("ms as 10.77.0.11, gateway 10.77.0.1, mask 255.255.255.0, rssi -44, ssid Any Name, channel 6"), "{joined}");
    assert_eq!(line(&said, "mac "), "mac 34:85:18:4B:15:1A hostname esp32-4B151A");
    assert_eq!(line(&said, "GET /time"), "GET /time: 200 size 48 body {\"unix\":1796000000,\"iso\":\"2026-11-30T00:53:20Z\"}");
    assert_eq!(line(&said, "POST /echo"), "POST /echo: 200 body temperature=25.5");
    assert_eq!(line(&said, "GET /nothing-here"), "GET /nothing-here: 404");
    // An address nobody has: the sketch waits as long as it said it would, and no longer.
    let nobody = line(&said, "GET from nobody");
    assert!(nobody.starts_with("GET from nobody: -1 (connection refused) after "), "{nobody}");
    let waited: u32 = nobody.rsplit("after ").next().unwrap().trim_end_matches(" ms").parse().unwrap();
    assert!((380..=460).contains(&waited), "{nobody}");
    assert!(said.contains("Kislap: its ESP32 cannot do https yet."), "{said}");
    assert_eq!(line(&said, "https begins"), "https begins: 0");
    assert_eq!(line(&said, "NTP: "), "NTP: 48 bytes from 10.77.0.1:123, unix 1796000000");
    // Manila is eight hours ahead.
    assert!(line(&said, "local time ").starts_with("local time 2026-11-30 08:53:2"), "{said}");
    assert!(said.contains("done"), "{said}");
    assert_eq!(boards.machines[board].state, State::Running);
    assert_eq!(boards.machines[board].crashes, 0);
    // What the panel of the board will show.
    let view = boards.air.lock().unwrap().view(board);
    assert_eq!((view.status, view.ip, view.ssid.as_str()), (3, [10, 77, 0, 11], "Any Name"));
    assert!(!view.wants_outside);
}

#[test]
fn a_board_makes_a_network_and_another_finds_it_joins_it_and_talks_to_its_server() {
    let mut boards = Boards::new();
    let host = boards.add(Chip::Esp32C3, HOST);
    let guest = boards.add(Chip::Esp32C3, GUEST);
    boards.run(14.0);
    let said = boards.take(guest);
    assert!(said.contains("found 2"), "{said}");
    assert!(said.contains("network Kislap rssi -47 channel 6 open"), "{said}");
    assert!(said.contains("network Board-Net rssi -38 channel 1 locked"), "{said}");
    assert!(said.contains("wrong password: 4"), "{said}");
    assert!(said.contains("right password: 3"), "{said}");
    assert!(said.contains("i am 192.168.4.3, gateway 192.168.4.1"), "{said}");
    assert!(said.contains("answer: you said: hello"), "{said}");
    assert!(said.contains("answer: you said: bye"), "{said}");
    assert!(said.contains("still connected: 0"), "{said}");
    assert!(said.contains("done"), "{said}");
    let said = boards.take(host);
    assert!(said.contains("softAP 1 at 192.168.4.1, named Board-Net"), "{said}");
    assert!(said.contains("event: a guest joined"), "{said}");
    assert!(said.contains("came from 192.168.4.3"), "{said}");
    assert!(said.contains("heard: hello") && said.contains("heard: bye"), "{said}");
    assert!(said.contains("guests: 1"), "{said}");
    for machine in &boards.machines {
        assert_eq!(machine.crashes, 0);
    }
}

/// Asks a server on this computer for a page, as a browser would. The answer is read from
/// the stream once the board has had time to give it.
fn browse(door: std::net::SocketAddr, path: &str) -> std::net::TcpStream {
    let mut stream = std::net::TcpStream::connect(door).expect("the server of the board");
    stream.set_read_timeout(Some(std::time::Duration::from_millis(20))).unwrap();
    stream.write_all(format!("GET {path} HTTP/1.1\r\nHost: {}\r\n\r\n", door.ip()).as_bytes()).unwrap();
    stream
}

/// The whole of what a board answers to a "browser". What the browser sent reaches the
/// board through this computer's own network, a moment later by the clock on the wall,
/// while the boards count their own time, and faster: so they are run a little at a time
/// until the answer has come and the board has closed.
fn answer_of(boards: &mut Boards, stream: &mut std::net::TcpStream) -> String {
    let began = std::time::Instant::now();
    let mut all = Vec::new();
    loop {
        boards.run(0.05);
        let mut some = [0u8; 2048];
        match stream.read(&mut some) {
            Ok(0) => break,
            Ok(count) => all.extend_from_slice(&some[..count]),
            Err(error) if matches!(error.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(error) => panic!("the answer of the board could not be read: {error}"),
        }
        assert!(began.elapsed() < std::time::Duration::from_secs(20), "the board did not answer: {}", String::from_utf8_lossy(&all));
    }
    String::from_utf8_lossy(&all).into_owned()
}

#[test]
fn a_page_switches_the_light_of_one_board_and_a_second_board_follows_it() {
    let mut boards = Boards::new();
    let server = boards.add(Chip::Esp32C3, WEB);
    let mirror = boards.add(Chip::Esp32C3, MIRROR);
    boards.run(4.0);
    let said = boards.take(server);
    assert!(said.contains("On the network as 10.77.0.11"), "{said}");
    assert!(said.contains("The web server is up: http://10.77.0.11/"), "{said}");
    let said = boards.take(mirror);
    assert!(said.contains("The other board says its light is off: mine follows"), "{said}");
    assert_eq!(boards.machines[server].drive(4), Drive::Low);
    assert_eq!(boards.machines[mirror].drive(4), Drive::Low);

    // The page is opened to this computer, and a "browser" presses "Switch it on".
    let door = boards.air.lock().unwrap().expose(server, 80).expect("a place on the computer");
    let mut stream = browse(door, "/on");
    let answer = answer_of(&mut boards, &mut stream);
    assert!(answer.starts_with("HTTP/1.1 303 See Other\r\n"), "{answer}");
    assert!(answer.contains("Location: /\r\n"), "{answer}");
    assert_eq!(boards.machines[server].drive(4), Drive::High);
    assert!(boards.take(server).contains("A browser asked for /on: the light is on"));
    // The page itself says so.
    let mut stream = browse(door, "/");
    let page = answer_of(&mut boards, &mut stream);
    assert!(page.starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n"), "{page}");
    assert!(page.contains("<h1>The light is on</h1>"), "{page}");
    // And within a second the other board has asked, and has followed.
    boards.run(1.0);
    assert_eq!(boards.machines[mirror].drive(4), Drive::High);
    assert!(boards.take(mirror).contains("The other board says its light is on: mine follows"));
    // A page it does not have.
    let mut stream = browse(door, "/nothing");
    let missing = answer_of(&mut boards, &mut stream);
    assert!(missing.starts_with("HTTP/1.1 404 Not Found\r\n") && missing.ends_with("This board has no such page."), "{missing}");

    let view = boards.air.lock().unwrap().view(server);
    assert_eq!(view.servers, [(80, Some(door))]);
    for machine in &boards.machines {
        assert_eq!(machine.crashes, 0);
    }
}

#[test]
fn two_boards_call_and_answer_each_other_by_esp_now_and_one_alone_says_nobody_answers() {
    let mut boards = Boards::new();
    let first = boards.add(Chip::Esp32C3, PING);
    let second = boards.add(Chip::Esp32C3, PING);
    boards.run(3.6);
    let said = boards.take(first);
    assert!(said.contains("This board is 34:85:18:4B:15:1A"), "{said}");
    assert!(said.contains("Call 1 heard from 34:85:18:4B:15:1E: answered"), "{said}");
    assert!(said.contains("Answer to call 1 from 34:85:18:4B:15:1E"), "{said}");
    assert!(said.contains("Answer to call 3 from 34:85:18:4B:15:1E"), "{said}");
    assert!(!said.contains("was not delivered"), "{said}");
    let said = boards.take(second);
    assert!(said.contains("This board is 34:85:18:4B:15:1E"), "{said}");
    assert!(said.contains("Answer to call 2 from 34:85:18:4B:15:1A"), "{said}");
    let view = boards.air.lock().unwrap().view(first);
    let (sent, received) = view.now.expect("it has begun ESP-NOW");
    assert!(sent >= 6 && received >= 6, "{sent} sent, {received} received");

    // One board by itself: its calls go out, and nothing comes back.
    let mut alone = Boards::new();
    let board = alone.add(Chip::Esp32C3, PING);
    alone.run(6.2);
    let said = alone.take(board);
    assert!(said.contains("Nobody answers. Is the other board there?"), "{said}");
    assert!(!said.contains("Answer to call"), "{said}");
    assert_eq!(alone.machines[board].crashes, 0);
}

#[test]
fn a_board_asks_the_hour_and_has_it_in_its_own_zone() {
    let mut boards = Boards::new();
    let board = boards.add(Chip::Esp32S3, TIME);
    boards.run(4.6);
    let said = boards.take(board);
    assert!(said.contains("The hour has come: Monday, 30 November 2026, 08:53:2"), "{said}");
    // Its clock goes on from there: a second later, a second more.
    let stamps: Vec<&str> = said.lines().filter(|line| line.len() == 8 && line.as_bytes()[2] == b':').collect();
    assert!(stamps.len() >= 2, "{said}");
    let seconds = |stamp: &str| stamp[6..8].parse::<i32>().unwrap();
    assert_eq!(seconds(stamps[1]) - seconds(stamps[0]), 1, "{stamps:?}");
}

#[test]
fn what_a_sketch_keeps_is_there_after_a_restart() {
    let mut boards = Boards::new();
    let board = boards.add(Chip::Esp32C3, KEEP);
    boards.run(0.4);
    let said = boards.take(board);
    assert!(said.contains("boots 1 name nobody level -1.00 has-name 1 has-other 0"), "{said}");
    assert!(said.contains("eeprom first 255 stored -1"), "{said}");
    boards.machines[board].restart();
    boards.run(0.4);
    let said = boards.take(board);
    assert!(said.contains("boots 2 name Kisla level 3.25 has-name 1 has-other 0"), "{said}");
    assert!(said.contains("eeprom first 1 stored 12345"), "{said}");
}

#[test]
fn a_server_that_waits_for_browsers_costs_almost_nothing_to_run() {
    // The loop of the web server only asks whether somebody has come. Such turns are
    // passed over: an hour of waiting must not be an hour of work.
    let mut boards = Boards::new();
    let server = boards.add(Chip::Esp32C3, WEB);
    boards.run(3.0);
    let turns = boards.machines[server].turns;
    let began = std::time::Instant::now();
    boards.run(20.0);
    let took = began.elapsed().as_secs_f64();
    let ran = boards.machines[server].turns - turns;
    eprintln!("20 s of a waiting web server in {took:.2} s: {ran} turns of its loop run for real");
    // On the chip the loop would turn a few hundred thousand times a second.
    assert!(ran < 400_000, "{ran} turns were run for real");
}

#[test]
fn two_boards_speak_mqtt_through_the_broker_with_the_library_most_sketches_use() {
    let mut boards = Boards::new();
    let ask = boards.add(Chip::Esp32C3, MQTT_ASK);
    let hear = boards.add(Chip::Esp32C3, MQTT_HEAR);
    boards.run(17.0);
    let said = boards.take(ask);
    assert_eq!(line(&said, "state before"), "state before: -1");
    // Nobody at that address: the library gives up when its stream does, after 3 s.
    let nobody = line(&said, "nobody there");
    assert!(nobody.starts_with("nobody there: 0 state -2 after "), "{nobody}");
    let waited: u32 = nobody.rsplit("after ").next().unwrap().trim_end_matches(" ms").parse().unwrap();
    assert!((2900..=3100).contains(&waited), "{nobody}");
    assert_eq!(line(&said, "connect"), "connect: 1 state 0 connected 1");
    assert_eq!(line(&said, "subscribe"), "subscribe: 1 1");
    assert_eq!(line(&said, "publish"), "publish: 1");
    // In the order they came: what was retained, its own hello, the answer of the other
    // board; nothing after it unsubscribed; and the long one, whole.
    let heard: Vec<&str> = said.lines().filter(|line| line.starts_with("heard ")).collect();
    assert_eq!(heard, ["heard ask/there: yes", "heard ask/hello: world", "heard answer/hear/pong: pong", "heard so far: 3", "heard ask/long: 500 bytes, from a to f"], "{said}");
    assert_eq!(line(&said, "buffer"), "buffer: 256, larger: 1");
    assert_eq!(line(&said, "long sent"), "long sent: 1");
    // The pings of the library keep it connected; without them the broker puts it out.
    assert_eq!(line(&said, "after pings"), "after pings: connected 1 state 0");
    assert_eq!(line(&said, "after silence"), "after silence: connected 0 state -3");
    assert_eq!(line(&said, "again"), "again: 1 state 0");
    assert_eq!(line(&said, "goodbye"), "goodbye: connected 0 state -1");
    assert!(said.contains("done"), "{said}");

    // The other board heard all of it, and at the end the will of the first.
    let said = boards.take(hear);
    assert!(said.contains("connect: 1") && said.contains("subscribe: 1"), "{said}");
    let heard: Vec<&str> = said.lines().filter(|line| line.starts_with("heard ")).collect();
    assert_eq!(heard, ["heard ask/there: yes", "heard ask/hello: world", "heard ask/unheard: nobody", "heard ask/long: 500 bytes", "heard ask/there: no"], "{said}");
    for machine in &boards.machines {
        assert_eq!(machine.crashes, 0);
        assert_eq!(machine.state, State::Running);
    }

    // What the window of the broker shows at the end.
    let air = boards.air.lock().unwrap();
    let broker = air.broker();
    let names: Vec<&str> = broker.clients.iter().map(|client| client.name.as_str()).collect();
    assert_eq!(names, ["hear"]);
    assert_eq!(broker.clients[0].filters, [("ask/#".to_owned(), 1)]);
    assert_eq!(broker.retained, [("ask/there".to_owned(), b"no".to_vec())]);
    assert_eq!(broker.count, 6);
    // The board that named a broker on the internet was answered by the one of the air.
    let view = air.view(hear);
    assert_eq!((view.mqtt[0].asked.as_str(), view.mqtt[0].stands_in, view.mqtt[0].name.as_deref()), ("test.mosquitto.org", true, Some("hear")));
    assert!(!view.wants_outside);
    assert!(air.view(ask).mqtt.is_empty());
}

#[test]
fn a_button_on_one_board_switches_the_lamp_of_another_through_the_broker() {
    let mut boards = Boards::new();
    let lamp = boards.add(Chip::Esp32C3, LAMP);
    let switch = boards.add(Chip::Esp32C3, SWITCH);
    // The button of the switch is up: its pin is held high.
    boards.machines[switch].input(5, true, 3.3, 0);
    boards.run(3.0);
    let said = boards.take(lamp);
    assert!(said.contains("Connected to the broker as \"lamp\""), "{said}");
    assert!(said.contains("The lamp is off"), "{said}");
    let said = boards.take(switch);
    assert!(said.contains("Connected to the broker as \"switch\""), "{said}");
    assert!(said.contains("The lamp says it is off"), "{said}");
    assert_eq!(boards.machines[lamp].drive(4), Drive::Low);

    // The button goes down for a tenth of a second.
    let press = |boards: &mut Boards| {
        for (level, volts, seconds) in [(false, 0.0, 0.1), (true, 3.3, 0.2)] {
            let at = boards.machines[switch].ticks();
            boards.machines[switch].input(5, level, volts, at);
            boards.run(seconds);
        }
    };
    press(&mut boards);
    assert_eq!(boards.machines[lamp].drive(4), Drive::High);
    assert_eq!(boards.machines[switch].drive(4), Drive::High, "the light of the switch follows what the lamp says");
    assert!(boards.take(switch).contains("Pressed: \"toggle\" published on kislap/lamp/set"));
    let said = boards.take(lamp);
    assert!(said.contains("kislap/lamp/set says \"toggle\"") && said.contains("The lamp is on"), "{said}");
    // Once more, and it is off again: one press, one message.
    press(&mut boards);
    assert_eq!(boards.machines[lamp].drive(4), Drive::Low);
    assert_eq!(boards.machines[switch].drive(4), Drive::Low);
    assert_eq!(boards.take(switch).matches("Pressed").count(), 1);

    // Whoever sits at the bench publishes too, and is heard like any other.
    boards.air.lock().unwrap().publish("you", "kislap/lamp/set", b"on", false).unwrap();
    boards.run(0.1);
    assert_eq!(boards.machines[lamp].drive(4), Drive::High);
    assert_eq!(boards.machines[switch].drive(4), Drive::High);
    boards.air.lock().unwrap().publish("you", "kislap/lamp/set", b"dim", false).unwrap();
    boards.run(0.1);
    assert!(boards.take(lamp).contains("That is not on, off or toggle"));
    {
        let air = boards.air.lock().unwrap();
        let broker = air.broker();
        let mut names: Vec<&str> = broker.clients.iter().map(|client| client.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["lamp", "switch"]);
        let lamp_there = broker.clients.iter().find(|client| client.name == "lamp").unwrap();
        assert_eq!(lamp_there.will.as_deref(), Some("kislap/lamp/online"));
        assert_eq!(lamp_there.filters, [("kislap/lamp/set".to_owned(), 0)]);
        assert_eq!(broker.retained, [("kislap/lamp/online".to_owned(), b"yes".to_vec()), ("kislap/lamp/state".to_owned(), b"on".to_vec())]);
        assert_eq!(air.view(lamp).mqtt[0].asked, "broker.kislap.test");
    }

    // The lamp starts again and says no goodbye: the broker publishes its will. When it
    // is back it says so, and that its light is off.
    boards.machines[lamp].restart();
    boards.run(0.02);
    assert_eq!(boards.air.lock().unwrap().broker().retained[0], ("kislap/lamp/online".to_owned(), b"no".to_vec()));
    boards.run(3.0);
    let retained = boards.air.lock().unwrap().broker().retained;
    assert_eq!(retained, [("kislap/lamp/online".to_owned(), b"yes".to_vec()), ("kislap/lamp/state".to_owned(), b"off".to_vec())]);
    assert_eq!(boards.machines[switch].drive(4), Drive::Low);
    for machine in &boards.machines {
        assert_eq!(machine.crashes, 0);
    }
}

#[test]
fn a_board_that_waits_for_messages_costs_almost_nothing_to_run() {
    // The loop of a sketch that speaks MQTT asks whether it is still connected and whether
    // something has come. Such turns are passed over, as those of a web server are.
    let mut boards = Boards::new();
    let lamp = boards.add(Chip::Esp32C3, LAMP);
    boards.run(3.0);
    let turns = boards.machines[lamp].turns;
    let began = std::time::Instant::now();
    boards.run(40.0);
    let took = began.elapsed().as_secs_f64();
    let ran = boards.machines[lamp].turns - turns;
    eprintln!("40 s of a lamp that waits for messages in {took:.2} s: {ran} turns of its loop run for real");
    assert!(ran < 800_000, "{ran} turns were run for real");
    // It pinged the broker all the while, and is still there.
    assert_eq!(boards.air.lock().unwrap().broker().clients.len(), 1);
    assert!(!boards.take(lamp).contains("No broker yet"));
}
