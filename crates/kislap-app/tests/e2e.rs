//! Operates the built application as a user would, through the scripts in `tests/e2e`, and
//! checks what happened. Each test opens a window for a few seconds, so they are not part of
//! a plain `cargo test`:
//!
//! ```text
//! cargo test --release -p kislap-app --features club-test --test e2e -- --ignored
//! ```
//!
//! They are built with `club-test`: a Kislap that takes `--member`, so that a test is
//! signed in to the Arcade Club without the club's list being asked, and that asks a list
//! of the test's own when `KISLAP_CLUB_LIST` names one. The Kislap that is handed out has
//! neither. Without that feature there are no tests here.
//!
//! The window of a test is made off the edge of the screen and is not the one in front
//! (`--aside`): whoever works at the computer meanwhile is not in its way, nor it in
//! theirs. A window that came up under somebody's pointer was once made larger by them in
//! the middle of a wire, and the circuit had a wire too many (LEARNED 159).
#![cfg(feature = "club-test")]

use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs a script and returns the folder its `dump` and `shot` commands wrote into.
fn run(script: &str, options: &[&str]) -> PathBuf {
    run_in(script, script, options)
}

/// Runs a script in the named folder under the test's temporary folder, signed in to the
/// Arcade Club: these tests try everything there is.
fn run_in(folder: &str, script: &str, options: &[&str]) -> PathBuf {
    run_as(folder, script, options, true, &[])
}

/// The same, signed in or not, and with these things said in the environment of the run.
fn run_as(folder: &str, script: &str, options: &[&str], member: bool, says: &[(&str, &str)]) -> PathBuf {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(folder);
    std::fs::create_dir_all(&out).unwrap();
    let script_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/e2e")
        .join(format!("{script}.script"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_kislap"));
    command.current_dir(&out).arg("--windowed").arg("--aside").arg("--script").arg(&script_path).args(options).envs(says.iter().copied());
    // A list of somebody's own, left in the environment of this computer, is not asked.
    if !says.iter().any(|(name, _)| *name == "KISLAP_CLUB_LIST") {
        command.env_remove("KISLAP_CLUB_LIST");
    }
    if member {
        command.arg("--member");
    }
    let status = command.status().unwrap();
    assert!(status.success(), "{script}: the application ended with {status}");
    out
}

/// A list of the Arcade Club for one test: a server on this computer that answers as the
/// script of the club's sheet does (`tools/club/Code.gs`), until the test is over. Returns
/// its address, and what it was asked so far.
fn club_list(members: &'static [&'static str]) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a port of this computer");
    let address = format!("http://{}/exec", listener.local_addr().unwrap());
    let asked = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let noted = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else {
                continue;
            };
            let mut bytes = [0u8; 2048];
            let count = stream.read(&mut bytes).unwrap_or(0);
            let request = String::from_utf8_lossy(&bytes[..count]).into_owned();
            let line = request.lines().next().unwrap_or("");
            let id = line.split("id=").nth(1).and_then(|rest| rest.split(' ').next()).unwrap_or("").replace("%40", "@");
            // An entry may carry the name the list has for it: `member@example.com=Maria Clara`.
            let entry = members.iter().find(|entry| entry.split('=').next() == Some(id.as_str()));
            let body = match entry.map(|entry| entry.split_once('=').map(|(_, name)| name)) {
                Some(Some(name)) => format!("{{\"kislap\":1,\"member\":true,\"name\":\"{name}\"}}"),
                Some(None) => "{\"kislap\":1,\"member\":true}".to_owned(),
                None => "{\"kislap\":1,\"member\":false}".to_owned(),
            };
            let _ = stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
            noted.lock().unwrap().push(id);
        }
    });
    (address, asked)
}

fn load(folder: &Path, name: &str) -> Value {
    let text = std::fs::read_to_string(folder.join(name)).unwrap_or_else(|error| {
        panic!("{name} was not written: {error}");
    });
    serde_json::from_str(&text).unwrap()
}

fn part<'a>(state: &'a Value, name: &str) -> &'a Value {
    state["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["name"] == name)
        .unwrap_or_else(|| panic!("no part called {name}"))
}

fn amps(state: &Value, name: &str) -> f64 {
    part(state, name)["amps"][0].as_f64().unwrap()
}

fn count(state: &Value, key: &str) -> usize {
    state[key].as_array().unwrap().len()
}

#[test]
#[ignore = "opens a window"]
fn a_circuit_can_be_built_with_mouse_and_keyboard() {
    let out = run("build_led", &[]);

    // Four parts placed and eight wires drawn: a complete loop that lights the LED.
    let built = load(&out, "built.json");
    assert_eq!(count(&built, "parts"), 4);
    assert_eq!(count(&built, "wires"), 8);
    assert_eq!(count(&built, "issues"), 0, "{}", built["issues"]);
    // (9 V - about 1.8 V) / (1 kΩ + 1.5 Ω inside the battery).
    assert!((amps(&built, "LED1") - 0.0072).abs() < 0.0003, "{}", amps(&built, "LED1"));

    let selected = load(&out, "selected.json");
    assert_eq!(part(&selected, "R1")["selected"], true);

    // Rotating the resistor takes it off its wires; undoing puts it back.
    let rotated = load(&out, "rotated.json");
    assert_eq!(part(&rotated, "R1")["rot"], 1);
    assert_eq!(count(&rotated, "issues"), 2);
    assert!(amps(&rotated, "LED1").abs() < 1e-6);
    let undone = load(&out, "undone.json");
    assert_eq!(part(&undone, "R1")["rot"], 0);
    assert!((amps(&undone, "LED1") - 0.0072).abs() < 0.0003);

    // Dragged, the resistor takes its wires along and the circuit keeps working.
    let moved = load(&out, "moved.json");
    assert_eq!(part(&moved, "R1")["y"], -6);
    assert_eq!(count(&moved, "issues"), 0);
    assert!((amps(&moved, "LED1") - 0.0072).abs() < 0.0003);

    let deleted = load(&out, "deleted.json");
    assert_eq!(count(&deleted, "parts"), 3);
    assert!(amps(&deleted, "LED1").abs() < 1e-6);
}

#[test]
#[ignore = "opens a window"]
fn switches_probes_and_views_respond() {
    let out = run("interact", &["--example", "led"]);

    let on = load(&out, "on.json");
    assert!((amps(&on, "LED1") - 0.0151).abs() < 0.0005);
    // A click on the switch in the schematic opens it.
    let off = load(&out, "off.json");
    assert!(amps(&off, "LED1").abs() < 1e-6);
    assert_eq!(part(&off, "SW1")["selected"], true);
    // A click on it in the 3D view closes it again.
    let on_again = load(&out, "on_again.json");
    assert_eq!(on_again["view"], "Bench");
    assert!((amps(&on_again, "LED1") - 0.0151).abs() < 0.0005);
    assert!(on_again["frame_ms"].as_f64().unwrap() < 40.0, "the 3D view is slow: {}", on_again["frame_ms"]);

    // A rectangle dragged over the whole circuit selects all five parts and eight wires.
    let marquee = load(&out, "marquee.json");
    let selected = marquee["parts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|part| part["selected"] == true)
        .count();
    assert_eq!(selected, 5);
    assert_eq!(count(&marquee, "selected_wires"), 8);

    // The wheel over empty canvas zooms in.
    let zoomed = load(&out, "zoomed.json");
    assert!(
        zoomed["zoom"].as_f64().unwrap() > on["zoom"].as_f64().unwrap() * 1.3,
        "zoom went from {} to {}",
        on["zoom"],
        zoomed["zoom"]
    );

    // A second scope probe, put on and taken off again.
    assert_eq!(count(&load(&out, "probed.json"), "probes"), 2);
    assert_eq!(count(&load(&out, "unprobed.json"), "probes"), 1);
    for picture in ["orbit.png", "thermal.png", "halfway.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn an_led_without_a_resistor_burns_out() {
    let out = run("burn", &["--example", "heat"]);

    let before = load(&out, "before.json");
    assert_eq!(part(&before, "LED1")["burnt"], false);
    // The quarter-watt resistor is overloaded: hot, but it survives.
    let watts = part(&before, "R1")["watts"].as_f64().unwrap();
    assert!((watts - 0.529).abs() < 0.01, "{watts}");

    let after = load(&out, "after.json");
    assert_eq!(part(&after, "LED1")["burnt"], true);
    assert!(amps(&after, "LED1").abs() < 1e-6);
    assert_eq!(part(&after, "R1")["burnt"], false);
    assert!(part(&after, "R1")["temp"].as_f64().unwrap() > 150.0);
}

#[test]
#[ignore = "opens a window"]
fn the_wheel_turns_a_potentiometer() {
    let out = run("turn", &["--example", "divider"]);

    let before = load(&out, "pot_before.json");
    let after = load(&out, "pot_after.json");
    let meter = |state: &Value| part(state, "VM1")["meter"].as_f64().unwrap();
    assert!((meter(&before) - 5.85).abs() < 0.02, "{}", meter(&before));
    // Turned towards the grounded end: the output falls, and the view does not zoom.
    assert!(meter(&after) < meter(&before) - 0.5, "{}", meter(&after));
    assert_eq!(before["zoom"], after["zoom"]);
}

#[test]
#[ignore = "opens a window"]
fn a_saved_circuit_opens_again_and_runs() {
    let out = run_in("files", "save", &["--example", "blinker"]);
    let file = out.join("blinker.kislap");
    assert!(file.exists(), "the circuit was not saved");

    run_in("files", "load", &[file.to_str().unwrap()]);
    let loaded = load(&out, "loaded.json");
    assert_eq!(loaded["title"], "Two-transistor blinker");
    assert_eq!(count(&loaded, "parts"), 12);
    assert_eq!(count(&loaded, "probes"), 2);
    assert_eq!(count(&loaded, "issues"), 0);
    assert_eq!(loaded["live"], true);
    // One of the two LEDs is lit at any moment after the first seconds.
    let lit = amps(&loaded, "LED1").max(amps(&loaded, "LED2"));
    assert!(lit > 0.005, "neither LED is lit: {lit}");
}

#[test]
#[ignore = "opens a window"]
fn the_about_window_names_the_creator() {
    let out = run("about", &["--example", "led", "--select", "R1"]);

    let before = load(&out, "before.json");
    assert_eq!(before["about_open"], false);
    assert_eq!(before["creator"], "Jan Clyde Talosig");

    // A click on the name in the top bar opens the window.
    let open = load(&out, "open.json");
    assert_eq!(open["about_open"], true);

    // Escape closes it and nothing else: the resistor behind it is still selected.
    let closed = load(&out, "closed.json");
    assert_eq!(closed["about_open"], false);
    assert_eq!(part(&closed, "R1")["selected"], true);
    assert_eq!(closed["tool"], "select");

    for picture in ["about.png", "welcome.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn unsaved_work_is_asked_about_before_it_is_replaced() {
    let out = run("keep", &["--example", "led", "--ask"]);

    let clean = load(&out, "clean.json");
    assert_eq!(clean["dirty"], false);
    let parts = count(&clean, "parts");

    let changed = load(&out, "changed.json");
    assert_eq!(changed["dirty"], true);
    assert_eq!(count(&changed, "parts"), parts + 1);

    // Ctrl+N with unsaved changes asks, and the circuit is still there.
    let asked = load(&out, "asked.json");
    assert_eq!(asked["pending"], "New");
    assert_eq!(count(&asked, "parts"), parts + 1);

    // Escape cancels: nothing is replaced, nothing is lost.
    let cancelled = load(&out, "cancelled.json");
    assert!(cancelled["pending"].is_null());
    assert_eq!(cancelled["dirty"], true);
    assert_eq!(count(&cancelled, "parts"), parts + 1);

    // "Don't save" lets the new, empty circuit come.
    let discarded = load(&out, "discarded.json");
    assert!(discarded["pending"].is_null());
    assert_eq!(count(&discarded, "parts"), 0);
    assert_eq!(discarded["dirty"], false);

    // Saved, the circuit has a file and no unsaved changes.
    let saved = load(&out, "saved.json");
    assert_eq!(saved["dirty"], false);
    assert!(saved["path"].as_str().unwrap().ends_with("kept.kislap"));
    assert!(out.join("kept.kislap").exists());
}

#[test]
#[ignore = "opens a window"]
fn a_practice_problem_is_predicted_and_then_checked_by_the_circuit() {
    let out = run("practice", &["--practice", "diode-series"]);

    // While the question is open the circuit is kept dark.
    let asking = load(&out, "asking.json");
    assert_eq!(asking["covered"], true);
    assert_eq!(asking["practice"]["problem"], "diode-series");
    assert_eq!(asking["practice"]["stage"], "asking");

    // Words are not an answer: the question stays open, with a remark.
    let unreadable = load(&out, "unreadable.json");
    assert_eq!(unreadable["practice"]["stage"], "asking");
    assert!(unreadable["practice"]["remark"].as_str().unwrap().contains("number"));

    // A number is; the circuit is switched on and read once it has settled.
    let checking = load(&out, "checking.json");
    assert_eq!(checking["practice"]["stage"], "checking");
    assert_eq!(checking["covered"], false);

    let done = load(&out, "done.json");
    assert_eq!(done["practice"]["stage"], "done");
    assert_eq!(done["practice"]["right"], true);
    // (12 V - about 0.63 V) / 2.2 kΩ.
    let truth = done["practice"]["truth"].as_f64().unwrap();
    assert!((truth - 0.00517).abs() < 0.0001, "{truth}");
    assert!((amps(&done, "R1").abs() - truth).abs() < 1e-5);
    assert_eq!(done["solved"][0], "diode-series");
}

#[test]
#[ignore = "opens a window"]
fn a_wrong_answer_is_told_so() {
    let out = run("practice_wrong", &["--practice", "ohm-current"]);
    let wrong = load(&out, "wrong.json");
    assert_eq!(wrong["practice"]["stage"], "done");
    assert_eq!(wrong["practice"]["right"], false);
    // 12 V / 2.2 kΩ.
    let truth = wrong["practice"]["truth"].as_f64().unwrap();
    assert!((truth - 0.005455).abs() < 0.00002, "{truth}");
    assert_eq!(count(&wrong, "solved"), 0);
}

#[test]
#[ignore = "opens a window"]
fn an_antenna_is_matched_on_the_radio_bench() {
    let out = run("radio", &["--radio", "chip", "--detail"]);
    let bench = |name: &str| load(&out, name)["radio"].clone();
    let size = |state: &Value, index: usize| state["elements"][index]["size"].as_f64().unwrap();
    let number = |state: &Value, key: &str| state[key].as_f64().unwrap();
    let near = |value: f64, target: f64, share: f64| (value - target).abs() <= share * target.abs();

    // The lesson as it opens: the antenna alone, 28 − j22 Ω on a radio that wants 35 Ω.
    let before = bench("before.json");
    assert_eq!(load(&out, "before.json")["workspace"], "radio");
    assert_eq!(before["lesson"], "chip");
    assert_eq!(count(&before, "elements"), 0);
    assert!(near(before["z"][0].as_f64().unwrap(), 28.0, 1e-9));
    assert!(near(before["z"][1].as_f64().unwrap(), -22.0, 1e-9));
    assert!(near(number(&before, "swr"), 2.06, 0.01), "{}", before["swr"]);

    // Matched: a capacitor to ground and an inductor in series, of the sizes the formulas
    // give, and nothing comes back.
    let matched = bench("matched.json");
    assert_eq!(count(&matched, "elements"), 2);
    assert_eq!(matched["elements"][0]["kind"], "Capacitor to ground");
    assert_eq!(matched["elements"][1]["kind"], "Inductor in series");
    assert!(near(size(&matched, 0), 0.928e-12, 0.01), "{}", size(&matched, 0));
    assert!(near(size(&matched, 1), 2.339e-9, 0.01), "{}", size(&matched, 1));
    assert!(number(&matched, "swr") < 1.001);
    assert!(number(&matched, "delivered") > 0.9999);
    assert!(number(&matched, "reach") > number(&before, "reach"));

    // Rounded: 0.91 pF and 2.4 nH are sold, and still match well.
    let rounded = bench("rounded.json");
    assert!(near(size(&rounded, 0), 0.91e-12, 1e-9));
    assert!(near(size(&rounded, 1), 2.4e-9, 1e-9));
    assert!(number(&rounded, "swr") < 1.1, "{}", rounded["swr"]);

    // Dragged, the inductor is another size and the capacitor is not.
    let dragged = bench("dragged.json");
    assert!(!near(size(&dragged, 1), 2.4e-9, 0.03), "{}", size(&dragged, 1));
    assert!(near(size(&dragged, 0), 0.91e-12, 1e-9));
    assert!(number(&dragged, "swr") > number(&rounded, "swr"));
    // The dot is where the pointer let go of it, as near as the part can bring it.
    let dot = &dragged["dots"][1];
    let off = (dot[0].as_f64().unwrap() - 713.0).hypot(dot[1].as_f64().unwrap() - 265.0);
    assert!(off < 2.0, "the dot is {off} points from the pointer");

    // Undone, it is the rounded match again.
    let undone = bench("undone.json");
    assert!(near(size(&undone, 1), 2.4e-9, 1e-9));
    assert!(near(number(&undone, "swr"), number(&rounded, "swr"), 1e-9));

    // The circuit was there all the while, and the bench is kept as it was left.
    let back = load(&out, "back.json");
    assert_eq!(back["workspace"], "circuit");
    assert_eq!(back["live"], true);
    let again = load(&out, "again.json");
    assert_eq!(again["workspace"], "radio");
    assert_eq!(count(&again["radio"], "elements"), 2);
    for picture in ["bench.png", "matched.png", "dragged.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn a_lesson_to_watch_builds_a_circuit_by_itself() {
    let out = run("tour", &["--tour", "first"]);

    let playing = load(&out, "playing.json");
    assert_eq!(playing["tour"]["id"], "first");
    assert_eq!(playing["tour"]["paused"], false);

    // The lesson is over, and what it built is a circuit that works: four parts, eight
    // wires, nothing to check, and the resistor changed to 330 Ω on the way.
    let done = load(&out, "done.json");
    assert!(done["tour"].is_null(), "the lesson is still at {}", done["tour"]);
    assert_eq!(count(&done, "parts"), 4);
    assert_eq!(count(&done, "wires"), 8);
    assert_eq!(count(&done, "issues"), 0, "{}", done["issues"]);
    assert_eq!(part(&done, "R1")["value"], "330 Ω");
    // (9 V - about 1.9 V) / 330 Ω.
    assert!((amps(&done, "LED1") - 0.0214).abs() < 0.0008, "{}", amps(&done, "LED1"));
    assert_eq!(done["view"], "Schematic");
    assert_eq!(done["tool"], "select");
}

#[test]
#[ignore = "opens a window"]
fn the_lessons_end_where_their_words_say() {
    // "And it burns out."
    let out = run("tour_led", &["--tour", "led"]);
    let done = load(&out, "done.json");
    assert!(done["tour"].is_null());
    assert_eq!(part(&done, "R1")["value"], "47 Ω");
    assert_eq!(part(&done, "LED1")["burnt"], true);

    // "So we round to parts that are sold: 2.4 nH and 0.91 pF."
    let out = run("tour_smith", &["--tour", "smith"]);
    let done = load(&out, "done.json");
    assert!(done["tour"].is_null());
    assert_eq!(done["workspace"], "radio");
    let bench = &done["radio"];
    assert_eq!(count(bench, "elements"), 2);
    let size = |index: usize| bench["elements"][index]["size"].as_f64().unwrap();
    assert!((size(0) / 0.91e-12 - 1.0).abs() < 1e-9, "{}", size(0));
    assert!((size(1) / 2.4e-9 - 1.0).abs() < 1e-9, "{}", size(1));
    assert!(bench["swr"].as_f64().unwrap() < 1.1);
}

#[test]
#[ignore = "opens a window"]
fn a_practice_problem_has_a_lesson_that_works_one_like_it() {
    let out = run("tour_solve", &["--tour", "solve-diode-series"]);

    // While the working is written the circuit is dark, as the problem will be. And it is
    // not the problem's own circuit: 9 V and 1 kΩ, where the problem has 12 V and 2.2 kΩ.
    let playing = load(&out, "playing.json");
    assert_eq!(playing["tour"]["id"], "solve-diode-series");
    assert_eq!(playing["covered"], true);
    assert!(playing["practice"].is_null());
    assert_eq!(part(&playing, "R1")["value"], "1 kΩ");

    // It ends by opening the problem itself, unanswered, with its own numbers.
    let done = load(&out, "done.json");
    assert!(done["tour"].is_null(), "the lesson is still at {}", done["tour"]);
    assert_eq!(done["practice"]["problem"], "diode-series");
    assert_eq!(done["practice"]["stage"], "asking");
    assert_eq!(done["covered"], true);
    assert_eq!(part(&done, "R1")["value"], "2.2 kΩ");
}

#[test]
#[ignore = "opens a window"]
fn the_watch_page_plays_the_lesson_that_is_clicked() {
    let out = run("watch", &["--example", "led"]);
    let open = load(&out, "open.json");
    assert_eq!(open["watch"], true);
    assert!(open["tour"].is_null());

    let playing = load(&out, "playing.json");
    assert_eq!(playing["watch"], false);
    assert_eq!(playing["tour"]["id"], "screen");
}

#[test]
#[ignore = "opens a window"]
fn the_radio_bench_is_matched_by_hand_and_seen_in_space() {
    let out = run("radio_hand", &["--radio", "chip"]);

    // The coil alone puts the dot on the circle from which a part to ground finishes.
    let circle = load(&out, "circle.json");
    assert_eq!(circle["radio"]["hand"], true);
    assert_eq!(circle["radio"]["coach"], "On the g = 1 circle");

    // The capacitor finishes: 2.4 nH and 1 pF, both sizes that are sold.
    let matched = load(&out, "matched.json");
    assert_eq!(matched["radio"]["coach"], "Matched");
    assert!(matched["radio"]["swr"].as_f64().unwrap() < 1.1);
    assert_eq!(matched["radio"]["elements"].as_array().unwrap().len(), 2);

    // With only sizes that are sold, 2.3 nH becomes the 2.2 or the 2.4 that there is.
    let real = load(&out, "real.json");
    assert_eq!(real["radio"]["real"], true);
    let coil = real["radio"]["elements"][1]["size"].as_f64().unwrap();
    assert!((coil - 2.2e-9).abs() < 1e-12 || (coil - 2.4e-9).abs() < 1e-12, "{coil}");

    // The same set-up as things, and back to the chart.
    assert_eq!(load(&out, "space.json")["radio"]["view"], "3d");
    assert!(out.join("space.png").exists() && out.join("yagi.png").exists());
    let chart = load(&out, "chart.json");
    assert_eq!(chart["radio"]["view"], "chart");
    assert_eq!(chart["radio"]["antenna"], "Yagi-Uda, 5 elements");
}

#[test]
#[ignore = "opens a window"]
fn a_light_sensor_switches_an_led_and_a_chip_runs_hotter() {
    let out = run("sensor_smd", &["--example", "night"]);

    // In a bright room the sensor holds the base down, and the LED is off.
    let bright = load(&out, "bright.json");
    assert!(amps(&bright, "LED1").abs() < 1e-5, "{}", amps(&bright, "LED1"));
    assert_eq!(part(&bright, "LDR1")["kind"], "Light sensor (LDR)");

    // In the dark it lets go, and the LED has its 12 mA.
    let dark = load(&out, "dark.json");
    assert!((amps(&dark, "LED1") - 0.0125).abs() < 0.0015, "{}", amps(&dark, "LED1"));
    let cool = part(&dark, "R2")["temp"].as_f64().unwrap();

    // The same resistor as an 0402 is rated for a sixteenth of a watt, and runs far hotter.
    let chip = load(&out, "chip.json");
    assert_eq!(part(&chip, "R2")["chip"], "0402");
    let hot = part(&chip, "R2")["temp"].as_f64().unwrap();
    assert!(hot > cool + 25.0, "{cool} °C with leads, {hot} °C as a chip");
    assert_eq!(part(&chip, "R2")["burnt"], false);
    assert!(out.join("chip.png").exists());

    let leads = load(&out, "leads.json");
    assert!(part(&leads, "R2")["chip"].is_null());
}

#[test]
#[ignore = "opens a window"]
fn a_press_on_the_top_bar_leaves_the_watch_page() {
    let out = run("watch_leaves", &["--example", "led"]);
    assert_eq!(load(&out, "open.json")["watch"], true);
    assert_eq!(load(&out, "after.json")["watch"], false);
}

#[test]
#[ignore = "opens a window"]
fn the_board_antenna_is_worked_out_and_saved_for_kicad() {
    let out = run("antenna", &[]);
    for picture in ["inverted_f.png", "meander.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
    // What was saved is what was chosen at the time.
    let meander = std::fs::read_to_string(out.join("meander.kicad_mod")).unwrap();
    assert!(meander.starts_with("(footprint \"Kislap_Antenna_Meander_915MHz\""), "{}", &meander[..60]);
    assert_eq!(meander.matches("(pad ").count(), 1);
    let inverted = std::fs::read_to_string(out.join("inverted_f.kicad_mod")).unwrap();
    assert!(inverted.starts_with("(footprint \"Kislap_Antenna_InvertedF_2440MHz\""));
    assert_eq!(inverted.matches("(pad ").count(), 2);
    assert_eq!(inverted.matches('(').count(), inverted.matches(')').count());
    // Its Close button closes it.
    assert!(load(&out, "closed.json")["antenna"].is_null());
}

#[test]
#[ignore = "opens a window"]
fn leaving_plays_the_closing_and_then_the_window_goes() {
    // The script waits a minute after asking to leave: the closing ends the run long
    // before that.
    let began = std::time::Instant::now();
    run("leave", &[]);
    let took = began.elapsed().as_secs_f64();
    assert!(took < 25.0, "the window was still there after {took:.0} s");
}

#[test]
#[ignore = "opens a window"]
fn the_examples_menu_scrolls_and_a_part_taken_is_introduced_every_time() {
    let out = run("menus", &[]);
    assert!(out.join("examples.png").exists());
    // The last example of the menu was out of sight, was scrolled to, and opened.
    let radio = load(&out, "radio.json");
    assert_eq!(radio["title"], "AM radio receiver");
    // A resistor is put down and stays chosen. The next part taken from the list lets
    // go of it, so that the panel introduces the new one; and Kisla offers its lesson.
    let resistor = load(&out, "resistor.json");
    assert_eq!(part(&resistor, "R1")["selected"], true);
    let picked = load(&out, "picked.json");
    assert_eq!(part(&picked, "R1")["selected"], false);
    assert_eq!(picked["tool"], "place Active buzzer");
    assert_eq!(picked["offer"], "buzzer-kinds");
    let placed = load(&out, "placed.json");
    assert_eq!(part(&placed, "BZ1")["selected"], true);
}

#[test]
#[ignore = "opens a window"]
fn the_page_of_applications_opens_an_application_and_the_books() {
    let out = run("apply", &[]);
    assert_eq!(load(&out, "open.json")["apply"], "All");
    // The last application is below the foot of the page: it is scrolled to and opened.
    assert_eq!(load(&out, "one.json")["apply"], "One(9, 0)");
    assert_eq!(load(&out, "books.json")["apply"], "Books(0)");
    assert!(load(&out, "closed.json")["apply"].is_null());
    for picture in ["applications.png", "one.png", "books.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn boards_meet_at_a_broker_and_a_display_shows_the_hour() {
    let out = run("esp_iot", &["--example", "esp-mqtt"]);

    // Both boards are connected, both lights are off, and the window is shut.
    let before = load(&out, "before.json");
    assert_eq!(before["broker"]["clients"], serde_json::json!(["lamp", "switch"]));
    assert_eq!(before["broker_open"], false);
    assert!(amps(&before, "LED1").abs() < 1e-5 && amps(&before, "LED2").abs() < 1e-5);
    // A click on the button: the lamp of the other board lights, and the light of this
    // one follows what the lamp says. (3.3 V - 1.9 V) / 220 Ω is 6 mA.
    let pressed = load(&out, "pressed.json");
    assert!((0.004..0.009).contains(&amps(&pressed, "LED1")), "{}", amps(&pressed, "LED1"));
    assert!((0.004..0.009).contains(&amps(&pressed, "LED2")), "{}", amps(&pressed, "LED2"));
    assert_eq!(pressed["broker"]["last"]["topic"], "kislap/lamp/state");
    assert_eq!(pressed["broker"]["last"]["payload"], "on");

    // "off", typed into the window of the broker: the lamp obeys, and says so.
    let told = load(&out, "told.json");
    assert_eq!(told["broker_open"], true);
    assert!(amps(&told, "LED1").abs() < 1e-5 && amps(&told, "LED2").abs() < 1e-5);
    assert_eq!(told["broker"]["last"]["from"], "lamp");
    assert_eq!(told["broker"]["last"]["payload"], "off");
    let count = told["broker"]["count"].as_u64().unwrap();
    assert!(out.join("broker.png").exists());
    // A topic with a + in it is not one to publish on: nothing is sent.
    let wrong = load(&out, "wrong.json");
    assert_eq!(wrong["broker"]["count"].as_u64().unwrap(), count);

    // Opened to this computer it has a port of it; and the window closes.
    let open = load(&out, "open.json");
    assert!(open["broker"]["open_on"].as_u64().is_some_and(|port| port >= 1024), "{}", open["broker"]["open_on"]);
    assert_eq!(load(&out, "closed.json")["broker_open"], false);

    // The other circuit: its display is lit, with the hour on it.
    let screen = load(&out, "screen.json");
    assert_eq!(screen["title"], "ESP32: a clock on a display");
    assert_eq!(screen["screens"][0]["name"], "DS1");
    assert_eq!(screen["screens"][0]["on"], true);
    let points = screen["screens"][0]["points"].as_u64().unwrap();
    assert!((600..2000).contains(&points), "{points} points are lit");
    assert!(out.join("screen.png").exists());
}

#[test]
#[ignore = "opens a window"]
fn the_parts_of_several_devices_work_in_the_application() {
    let out = run("units", &[]);
    let shown = |state: &Value, name: &str, which: usize| part(state, name)["unit"][which].as_f64().unwrap();

    // The relay: at rest, pulled in while its button is held, and at rest again.
    let rest = load(&out, "rest.json");
    assert_eq!(shown(&rest, "K1", 0), 0.0);
    assert!(amps(&rest, "LA1").abs() < 1e-4);
    let pulled = load(&out, "pulled.json");
    assert_eq!(shown(&pulled, "K1", 0), 1.0);
    assert!((shown(&pulled, "K1", 1) - 0.070).abs() < 0.003, "{} A in its coil", shown(&pulled, "K1", 1));
    // A lamp of 12 V and 5 W, on a battery with an ohm and a half inside it.
    assert!((amps(&pulled, "LA1").abs() - 0.41).abs() < 0.03, "{} A in the lamp", amps(&pulled, "LA1"));
    assert!(shown(&pulled, "LA1", 0) > 0.6, "the lamp glows");
    let released = load(&out, "released.json");
    assert_eq!(shown(&released, "K1", 0), 0.0);
    assert!(amps(&released, "LA1").abs() < 1e-3);

    // The regulator: 5 V, then 9 V as a 7809, then shut down or close to it with half an
    // ampere through it.
    let out_volts = |state: &Value| part(state, "U1")["volts"][1].as_f64().unwrap();
    let five = load(&out, "five.json");
    assert_eq!(part(&five, "U1")["value"], "7805");
    assert!((out_volts(&five) - 5.0).abs() < 0.05, "{} V", out_volts(&five));
    let nine = load(&out, "nine.json");
    assert_eq!(part(&nine, "U1")["value"], "7809");
    assert!((out_volts(&nine) - 9.0).abs() < 0.08, "{} V", out_volts(&nine));
    let hot = load(&out, "hot.json");
    let temp = part(&hot, "U1")["temp"].as_f64().unwrap();
    assert!(temp > 100.0, "the regulator is at {temp} °C");
    assert_eq!(part(&hot, "U1")["burnt"], false);
    // It is passing its half ampere, or has shut itself down: nothing in between.
    assert!(
        out_volts(&hot) < 0.5 || (out_volts(&hot) - 5.0).abs() < 0.1,
        "{} V at its output",
        out_volts(&hot)
    );

    // What was put down, on an empty sheet, from the list and by its number.
    let placed = load(&out, "placed.json");
    assert_eq!(count(&placed, "parts"), 2);
    assert_eq!(part(&placed, "U1")["kind"], "555 timer");
    assert_eq!(part(&placed, "U2")["value"], "LM317T");

    // The 555 of the examples: its output changes within half a second.
    let (early, later) = (load(&out, "early.json"), load(&out, "later.json"));
    assert_eq!(count(&early, "issues"), 0, "{}", early["issues"]);
    assert_eq!(shown(&early, "U1", 2), 1.0, "it has its supply");
    assert_ne!(shown(&early, "U1", 0), shown(&later, "U1", 0), "its output changed");
}

#[test]
#[ignore = "opens a window"]
fn a_wire_by_its_name_joins_and_a_radio_is_carried_while_the_circuit_runs() {
    let out = run("radios", &[]);

    // Two labels off their tile have each a name of its own: nothing is joined yet, each
    // is told of, and the LED is dark.
    let apart = load(&out, "apart.json");
    assert_eq!(count(&apart, "parts"), 6);
    assert_eq!((part(&apart, "NET1")["value"].as_str(), part(&apart, "NET2")["value"].as_str()), (Some("NET1"), Some("NET2")));
    assert_eq!(count(&apart, "issues"), 2, "{}", apart["issues"]);
    assert!(amps(&apart, "LED1").abs() < 1e-6, "{} A through the LED", amps(&apart, "LED1"));
    // With one name they are one wire: the LED is lit as by a wire drawn through, and
    // nothing is left to tell of.
    let joined = load(&out, "joined.json");
    assert_eq!(part(&joined, "NET2")["value"], "NET1");
    assert_eq!(count(&joined, "issues"), 0, "{}", joined["issues"]);
    assert!((amps(&joined, "LED1") - 0.0072).abs() < 0.0003, "{} A through the LED", amps(&joined, "LED1"));

    // The two radios: what each shows is what it does, where in the band, how many
    // packets it sent, sent again and gave up, and how many it took.
    let shown = |state: &Value, name: &str, which: usize| part(state, name)["unit"][which].as_f64().unwrap();
    let said = |state: &Value| state["boards"][0]["serial"].as_str().unwrap().to_owned();
    let (sent, again, lost, taken) = (2, 3, 4, 5);
    let near = load(&out, "near.json");
    assert_eq!(count(&near, "issues"), 0, "{}", near["issues"]);
    assert_eq!((shown(&near, "RF1", 1), shown(&near, "RF2", 1)), (2476.0, 2476.0));
    assert!(shown(&near, "RF1", sent) >= 10.0 && shown(&near, "RF1", lost) == 0.0, "{}", part(&near, "RF1")["unit"]);
    assert!((shown(&near, "RF2", taken) - shown(&near, "RF1", sent)).abs() <= 1.0, "{} {}", part(&near, "RF1")["unit"], part(&near, "RF2")["unit"]);
    assert!(!said(&near).contains("no answer"), "{}", said(&near));
    // Carried sixty metres off, it is out of reach: every packet is sent again fifteen
    // times and given up. The circuit was not begun again for it: its time went on, and
    // what the board had said is still there.
    let far = load(&out, "far.json");
    assert!(far["time"].as_f64().unwrap() > near["time"].as_f64().unwrap() + 1.0, "{} s, after {} s", far["time"], near["time"]);
    assert!(said(&far).starts_with(said(&near).trim_end()), "{}", said(&far));
    let (given_up, once_more) = (shown(&far, "RF1", lost), shown(&far, "RF1", again));
    assert!(given_up >= 5.0 && once_more >= 15.0 * given_up && once_more < 15.0 * (given_up + 1.0), "{}", part(&far, "RF1")["unit"]);
    assert!(said(&far).trim_end().ends_with("no answer"), "{}", said(&far));
    // At thirty metres it is heard again.
    let back = load(&out, "back.json");
    assert!(shown(&back, "RF2", taken) > shown(&far, "RF2", taken) + 5.0, "{} {}", part(&far, "RF2")["unit"], part(&back, "RF2")["unit"]);
    assert!(said(&back).trim_end().ends_with("answered"), "{}", said(&back));
    for picture in ["apart.png", "joined.png", "back.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn the_two_buttons_of_a_board_are_pressed_with_the_mouse() {
    let out = run("esp_buttons", &["--example", "esp-button"]);
    let board = |state: &Value| state["esps"][0].clone();
    let serial = |state: &Value| board(state)["serial"].as_str().unwrap().to_owned();

    let start = load(&out, "start.json");
    assert_eq!(board(&start)["state"], "Running");
    assert!(serial(&start).contains("Started. BOOT is on GPIO 9: press it."), "{}", serial(&start));
    assert!(!serial(&start).contains("press 1"));

    // Held on the schematic, BOOT is one press: the light of the board is on.
    let pressed = load(&out, "pressed.json");
    assert!(serial(&pressed).contains("press 1: the light is on") && !serial(&pressed).contains("press 2"), "{}", serial(&pressed));
    assert!(board(&pressed)["lit"].as_f64().unwrap() > 0.9);
    assert_eq!(board(&pressed)["buttons"], serde_json::json!([false, false]));
    // The board was not picked up by the press.
    assert_eq!((part(&pressed, "U1")["x"].as_i64(), part(&pressed, "U1")["y"].as_i64()), (Some(0), Some(0)));
    assert_eq!(part(&pressed, "U1")["selected"], true);

    // The other button: the sketch has started again, and its count is at nothing.
    let reset = load(&out, "reset.json");
    assert_eq!(board(&reset)["state"], "Running");
    assert!(serial(&reset).contains("Started.") && !serial(&reset).contains("press 1"), "{}", serial(&reset));
    assert!(board(&reset)["seconds"].as_f64().unwrap() < 1.5);

    // BOOT held while it is reset: it waits for a program, in the words of its ROM.
    let waiting = load(&out, "waiting.json");
    assert_eq!(board(&waiting)["state"], "Download");
    assert!(serial(&waiting).ends_with("waiting for download\n"), "{}", serial(&waiting));
    let again = load(&out, "again.json");
    assert_eq!(board(&again)["state"], "Running");
    let panel = load(&out, "panel.json");
    assert!(serial(&panel).contains("press 1: the light is on"), "{}", serial(&panel));

    // In 3D: a second press puts the light out, and the other button starts it again.
    let bench = load(&out, "bench.json");
    assert_eq!(bench["view"], "Bench");
    assert!(serial(&bench).contains("press 2: the light is off"), "{}", serial(&bench));
    let bench_reset = load(&out, "bench_reset.json");
    assert!(serial(&bench_reset).contains("Started.") && !serial(&bench_reset).contains("press 1"), "{}", serial(&bench_reset));
    for picture in ["pressed.png", "waiting.png", "bench.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

/// The files of a folder whose names begin and end so.
fn files_like(folder: &Path, begins: &str, ends: &str) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|file| file.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(begins) && name.ends_with(ends)))
        .collect()
}

#[test]
#[ignore = "opens a window"]
fn a_kislap_that_is_stopped_from_outside_has_its_circuit_again_at_the_next_start() {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("kept");
    let beside = out.join("beside");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&beside).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/e2e/kept-change.script");
    let mut kislap = Command::new(env!("CARGO_BIN_EXE_kislap"))
        .current_dir(&out)
        .args(["--windowed", "--member", "--example", "led", "--keep-in"])
        .arg(&beside)
        .arg("--script")
        .arg(&script)
        .env_remove("KISLAP_CLUB_LIST")
        .spawn()
        .unwrap();
    // The copy is looked to every quarter of a minute: within a minute it is there.
    let copy = beside.join(format!("kept-{}.kislap", kislap.id()));
    let began = std::time::Instant::now();
    while !copy.exists() && began.elapsed().as_secs() < 60 {
        assert!(kislap.try_wait().unwrap().is_none(), "Kislap left by itself before it was stopped");
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    assert!(copy.exists(), "no copy of the circuit was kept within a minute");
    // The mark of its start went when its window was there.
    assert!(files_like(&beside, "starting-", ".txt").is_empty(), "the mark of a start that is long over is still there");
    let changed = load(&out, "changed.json");
    assert_eq!(changed["dirty"], true);
    let parts = count(&changed, "parts");
    // Stopped as the task manager stops a program: nothing is asked and nothing put away.
    kislap.kill().unwrap();
    kislap.wait().unwrap();
    assert!(copy.exists(), "the copy went with the Kislap that was stopped");

    // The next start, with nothing asked for, has the circuit again: on the bench and not
    // behind the home page, with its change, and still not saved anywhere.
    let back = run_as("kept", "kept-back", &["--home", "--keep-in", beside.to_str().unwrap()], true, &[]);
    let state = load(&back, "back.json");
    assert_eq!(count(&state, "parts"), parts, "the circuit that came back is not the one that was open");
    assert_eq!((state["dirty"].as_bool(), state["home"].as_bool()), (Some(true), Some(false)));
    assert!(state["path"].is_null(), "it has the name of a file, and was never saved: {}", state["path"]);
    assert_eq!(state["card_aside"], false, "a Kislap that was stopped after its window was there is no start that died");
    // The copy was taken, and a Kislap that is left in the ordinary way leaves nothing.
    assert!(files_like(&beside, "kept-", "").is_empty(), "{:?}", files_like(&beside, "kept-", ""));
    assert!(files_like(&beside, "starting-", ".txt").is_empty());
    assert!(!beside.join("no-card.txt").exists());

    // And nothing comes back a second time.
    let again = run_as("kept-again", "kept-back", &["--keep-in", beside.to_str().unwrap()], true, &[]);
    let state = load(&again, "back.json");
    assert_eq!(state["dirty"], false);
}

#[test]
#[ignore = "opens a window"]
fn a_start_that_died_before_its_window_sets_the_graphics_card_aside() {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("card");
    let beside = out.join("beside");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&beside).unwrap();
    let keep_in = ["--example", "led", "--keep-in", beside.to_str().unwrap()];

    // An ordinary start leaves the card alone, and leaves nothing behind.
    let first = load(&run_as("card", "kept-card", &keep_in, true, &[]), "card.json");
    assert_eq!(first["card_aside"], false);
    assert!(std::fs::read_dir(&beside).unwrap().next().is_none(), "an ordinary run left something beside the settings");

    // The mark of a start that never took it away, under a number no Kislap has: that
    // start died. This one draws without the card, and writes down why.
    std::fs::write(beside.join("starting-4.txt"), "1").unwrap();
    let after = load(&run_as("card", "kept-card", &keep_in, true, &[]), "card.json");
    assert_eq!((after["card_aside"].as_bool(), after["software"].as_bool()), (Some(true), Some(true)), "drawn by {}", after["graphics"]);
    let note = std::fs::read_to_string(beside.join("no-card.txt")).expect("the note that says the card is set aside");
    assert!(note.contains("Try the graphics card again"), "{note}");
    assert!(files_like(&beside, "starting-", ".txt").is_empty(), "the mark that was found is still there");

    // It stays so, start after start, until the note is gone: which is what "Try the
    // graphics card again" in the File menu does (`looks.rs` presses it).
    let still = load(&run_as("card", "kept-card", &keep_in, true, &[]), "card.json");
    assert_eq!((still["card_aside"].as_bool(), still["software"].as_bool()), (Some(true), Some(true)));
    std::fs::remove_file(beside.join("no-card.txt")).unwrap();
    let tried = load(&run_as("card", "kept-card", &keep_in, true, &[]), "card.json");
    assert_eq!(tried["card_aside"], false);
    assert_eq!(tried["software"], first["software"], "the card is not what it was before it was set aside");
}

fn names(state: &Value, key: &str) -> Vec<String> {
    state[key].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect()
}

#[test]
#[ignore = "opens a window"]
fn somebody_who_is_not_signed_in_has_what_the_first_kislap_had() {
    // A circuit of a member, saved where the run of the guest will look for it.
    let out = run_in("guest", "member_file", &[]);
    assert!(out.join("member.kislap").exists(), "the member's circuit was not saved");
    let out = run_as("guest", "guest", &[], false, &[]);
    let start = load(&out, "start.json");
    assert_eq!((start["version"].as_str(), start["club"].as_bool()), (Some("0.1.19"), Some(false)));
    // A run that a script works opens on the bench, with the first circuit there ever was.
    assert_eq!((start["home"].as_bool(), start["title"].as_str()), (Some(false), Some("LED with a series resistor")));
    // The 25 circuits of the first Kislap, and two of 0.1.17 that are made of nothing but
    // its parts: the touch switch and the water alarm.
    assert_eq!(count(&start, "examples"), 27);
    assert!(["touch", "water"].iter().all(|id| names(&start, "examples").iter().any(|open| open == id)));
    assert_eq!(count(&start, "tiles"), 45);
    assert!(!names(&start, "examples").iter().any(|id| id.starts_with("esp-")), "{:?}", names(&start, "examples"));
    for locked in ["ESP32-C3 SuperMini", "555 timer", "Relay", "5 V regulator", "Motion sensor"] {
        assert!(!names(&start, "tiles").iter().any(|name| name == locked), "{locked} is a tile of the club");
    }
    for open in ["Arduino Nano", "OLED display", "PICkit 3", "Op-amp", "Push button"] {
        assert!(names(&start, "tiles").iter().any(|name| name == open), "{open} was in the first Kislap");
    }
    // A circuit of the club is not opened: what was on the bench stays, and the page where
    // a member signs in says why it opened.
    let asked = load(&out, "asked.json");
    assert_eq!(asked["title"], "LED with a series resistor");
    assert_eq!(asked["club_page"]["open"], true);
    assert!(asked["club_page"]["says"].as_str().unwrap().contains("ESP32: a first sketch"), "{}", asked["club_page"]);
    let has = load(&out, "has.json");
    assert_eq!((has["title"].as_str(), has["club_page"]["open"].as_bool()), (Some("Blink: a first program"), Some(false)));
    // A part of the club is found when it is searched for, with a lock on it: a press on
    // it puts nothing in the hand, and opens that page.
    let locked = load(&out, "locked.json");
    assert_eq!((locked["tool"].as_str(), locked["club_page"]["open"].as_bool()), (Some("select"), Some(true)));
    assert!(locked["club_page"]["says"].as_str().unwrap().contains("NE555"), "{}", locked["club_page"]);
    assert_eq!(load(&out, "closed.json")["club_page"]["open"], false);
    // A file with a part of the club in it is not opened either.
    let file = load(&out, "file.json");
    assert_eq!((file["title"].as_str(), file["club_page"]["open"].as_bool()), (Some("Blink: a first program"), Some(true)));
    assert!(file["club_page"]["says"].as_str().unwrap().contains("has a part that is for the members"), "{}", file["club_page"]);
    for picture in ["asked.png", "search.png", "examples.png", "about.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn a_member_signs_in_once_and_everything_opens() {
    let (list, asked) = club_list(&["member@example.com=Maria Clara Santos", "21-00123"]);
    let out = run_as("sign_in", "sign_in", &[], false, &[("KISLAP_CLUB_LIST", &list)]);
    // Nothing typed: nothing is asked, and the page says what to type.
    let empty = load(&out, "empty.json");
    assert_eq!((empty["club"].as_bool(), empty["club_page"]["tone"].as_str()), (Some(false), Some("wrong")));
    assert!(empty["club_page"]["says"].as_str().unwrap().starts_with("Type the e-mail address"), "{}", empty["club_page"]);
    // Somebody who is not on the list stays outside.
    let stranger = load(&out, "stranger.json");
    assert_eq!((stranger["club"].as_bool(), stranger["club_page"]["tone"].as_str()), (Some(false), Some("wrong")));
    assert!(stranger["club_page"]["says"].as_str().unwrap().starts_with("That is not on the club's list"), "{}", stranger["club_page"]);
    assert_eq!(count(&stranger, "tiles"), 45);
    // A member is in, and everything is open: every tile and every circuit.
    let member = load(&out, "member.json");
    assert_eq!((member["club"].as_bool(), member["club_page"]["tone"].as_str()), (Some(true), Some("good")));
    // She is called by the name the list has for her, and welcomed by it.
    assert_eq!(member["club_page"]["member"], "Maria Clara Santos");
    assert!(member["club_page"]["says"].as_str().unwrap().starts_with("Welcome to the Arcade Club, Maria."), "{}", member["club_page"]);
    assert_eq!((count(&member, "tiles"), count(&member, "examples")), (103, 68));
    assert_eq!(load(&out, "opened.json")["title"], "ESP32: a first sketch");
    // Signed out, it is closed again; the circuit that was open stays.
    let left = load(&out, "out.json");
    assert_eq!((left["club"].as_bool(), left["title"].as_str()), (Some(false), Some("ESP32: a first sketch")));
    assert_eq!(count(&left, "tiles"), 45);
    // The list was asked twice, for what was typed, in small letters, and nothing else.
    assert_eq!(*asked.lock().unwrap(), ["stranger@example.com", "member@example.com"]);
    for picture in ["page.png", "member.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}

#[test]
#[ignore = "opens a window"]
fn kislap_opens_on_its_home_page_and_every_way_in_is_there() {
    let out = run("home", &["--home"]);
    // The page lies over the bench, which has the first circuit on it.
    let home = load(&out, "home.json");
    assert_eq!((home["home"].as_bool(), home["title"].as_str()), (Some(true), Some("LED with a series resistor")));
    // The line that says who made it is the way to the window that says more.
    assert_eq!(load(&out, "about.json")["about_open"], true);
    // A circuit that already works is a press away, and the page gives way to it.
    let circuit = load(&out, "circuit.json");
    assert_eq!((circuit["home"].as_bool(), circuit["title"].as_str()), (Some(false), Some("Voltage divider with a potentiometer")));
    // The house in the bar brings the page back, and Escape puts it away.
    assert_eq!(load(&out, "back.json")["home"], true);
    let away = load(&out, "away.json");
    assert_eq!((away["home"].as_bool(), away["title"].as_str()), (Some(false), Some("Voltage divider with a potentiometer")));
    // A new circuit: the bench, with nothing on it.
    let new = load(&out, "new.json");
    assert_eq!((new["home"].as_bool(), count(&new, "parts")), (Some(false), 0));
    // The lessons lie over the page; one of them takes it away.
    assert_eq!(load(&out, "lessons.json")["watch"], true);
    // The way to the Arcade Club.
    assert_eq!(load(&out, "club.json")["club_page"]["open"], true);
    for picture in ["home.png", "back.png"] {
        assert!(out.join(picture).exists(), "{picture} was not saved");
    }
}
