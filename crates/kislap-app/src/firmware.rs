//! The programs a board can run: the sketches that come with Kislap, each compiled by the
//! Arduino IDE's own compiler into the file a real board would be sent, and sketches written
//! or loaded by the user.
//!
//! The source of each built-in sketch is in `assets/firmware`, with the `.hex` that
//! `tools/make_firmware.py` made of it. Nothing here knows what a sketch does: the chip in
//! `kislap-avr` runs the instructions.

use crate::doc::Firmware;
use std::path::PathBuf;

pub struct Sketch {
    pub name: &'static str,
    pub title: &'static str,
    /// What it does and how to wire it, in a line.
    pub says: &'static str,
    pub source: &'static str,
    pub hex: &'static str,
}

macro_rules! sketch {
    ($name:literal, $title:literal, $says:literal) => {
        Sketch {
            name: $name,
            title: $title,
            says: $says,
            source: include_str!(concat!("../../../assets/firmware/", $name, "/", $name, ".ino")),
            hex: include_str!(concat!("../../../assets/firmware/", $name, "/", $name, ".hex")),
        }
    };
}

pub const SKETCHES: &[Sketch] = &[
    sketch!("blink", "Blink", "The light on pin 13 goes on for a second and off for a second."),
    sketch!("button", "Button", "A button from pin 2 to ground switches the light on pin 13 over."),
    sketch!("fade", "Knob and light", "The voltage on A0 sets how bright the light on pin 9 is."),
    sketch!("oled", "Display", "A name, the time since it was switched on and a moving wave, on a display on A4 and A5."),
    sketch!("voltmeter", "Voltmeter", "The voltage on A0 in large figures and as a bar, on a display on A4 and A5."),
    sketch!("nightlight", "Night light", "A light sensor on A0 fades the light on pin 9 up as it gets dark."),
    sketch!("obstacle", "Obstacle counter", "Counts what passes an infrared sensor on pin 2, on the display."),
    sketch!("isp", "ArduinoISP", "Makes the board a programmer: with it, the board writes sketches into other chips over pins 10 to 13."),
    sketch!("motors", "Two motors", "Two motors on an L298N go forwards, turn on the spot and go backwards: ENA, IN1 and IN2 on pins 9, 8 and 7, ENB, IN3 and IN4 on pins 3, 5 and 4."),
    sketch!("servo-knob", "Knob and servo", "The voltage on A0 sets the angle of a servo on pin 9."),
    sketch!("servo-sweep", "Sweep", "A servo on pin 9 goes from 0 to 180 degrees and back, a degree at a time."),
    sketch!("servo-ends", "End to end", "A servo on pin 9 goes to one end and to the other, a second and a half for each, and the serial port says when the program begins."),
    sketch!("stepper", "Stepper", "A 28BYJ-48 on its ULN2003 board makes one turn, rests, and makes the turn back: IN1 to IN4 on pins 8 to 11."),
    sketch!("esc-throttle", "Throttle", "A speed controller on pin 9 is armed with the throttle at zero for three seconds; after that a knob on A0 is the throttle of its brushless motor."),
    sketch!(
        "nrf-send",
        "Radio: send a knob",
        "Ten times a second the knob on A0 is sent by an nRF24L01+ (CE on pin 9, CSN on 10, SCK on 13, MOSI on 11, MISO on 12, its supply 3.3 V). The light on pin 3 is on while the packets are answered. The library is NRFLite by Dave Parson."
    ),
    sketch!(
        "nrf-receive",
        "Radio: a light that follows",
        "It listens with an nRF24L01+ on the same pins, and makes the light on pin 3 as bright as the knob of the other board says. Half a second without a packet and the light goes out."
    ),
    sketch!(
        "lora-send",
        "LoRa: send a line",
        "Every two seconds a line of text is sent by a Ra-02 on 433 MHz (NSS on pin 10, RST on 9, SCK on 13, MOSI on 11, MISO on 12, its supply 3.3 V). The knob on A0 chooses the spreading factor, 7 to 12. The library is LoRa by Sandeep Mistry."
    ),
    sketch!(
        "lora-receive",
        "LoRa: read a line",
        "It prints every packet a Ra-02 takes, with how strong it was and how far it stood above or below the noise, and lights pin 3 for a moment. The knob on A0 has to choose the spreading factor the other end sends with."
    ),
    sketch!(
        "spi-by-hand",
        "Radio: the bus by hand",
        "Asks an nRF24L01+ for three of its registers and sets its channel with digitalWrite and digitalRead alone: no library, and not the chip's own bus. CE on pin 9, CSN on 10, SCK on 13, MOSI on 11, MISO on 12, as the other radio sketches have them. What it finds, it prints."
    ),
    sketch!(
        "i2c-by-hand",
        "Display: the bus by hand",
        "Finds what answers on the two wires A4 and A5 and lights every point of a display there, making each start, bit, answer and stop pin by pin: no Wire library, and not the chip's own bus."
    ),
];

/// Sketches for an ATtiny85, compiled for its own clock at 8 MHz.
pub const TINY_SKETCHES: &[Sketch] = &[
    sketch!("tiny-blink", "Blink", "The light on pin 3, the chip's leg 2, goes on for a second and off for a second."),
    sketch!("tiny-button", "Button", "A button from pin 4 (leg 3) to ground switches the light on pin 3 (leg 2) over."),
    sketch!("tiny-breathe", "Breathing light", "The light on pin 4 (leg 3) fades up and down."),
];

pub fn sketch(name: &str) -> Option<&'static Sketch> {
    SKETCHES.iter().chain(TINY_SKETCHES).find(|sketch| sketch.name == name)
}

/// A program for a PIC, as mikroC PRO for PIC compiled it.
pub struct PicProgram {
    pub name: &'static str,
    pub says: &'static str,
    pub model: crate::doc::PicModel,
    /// The clock the project was set to, in MHz: its delays are right at that clock.
    pub megahertz: u32,
    pub source: Option<&'static str>,
    pub hex: &'static str,
}

macro_rules! pic {
    ($name:literal, $model:ident, $megahertz:literal, $says:literal, source) => {
        PicProgram {
            name: $name,
            says: $says,
            model: crate::doc::PicModel::$model,
            megahertz: $megahertz,
            source: Some(include_str!(concat!("../../../assets/pic/", $name, ".c"))),
            hex: include_str!(concat!("../../../assets/pic/", $name, ".hex")),
        }
    };
    ($name:literal, $model:ident, $megahertz:literal, $says:literal) => {
        PicProgram {
            name: $name,
            says: $says,
            model: crate::doc::PicModel::$model,
            megahertz: $megahertz,
            source: None,
            hex: include_str!(concat!("../../../assets/pic/", $name, ".hex")),
        }
    };
}

/// The programs for the PICs that come with Kislap: small ones written for it, each showing
/// one thing, as mikroC PRO for PIC compiled them (`tools/make_pic.py` makes them again).
pub const PIC_PROGRAMS: &[PicProgram] = &[
    pic!("Blink", P16F877A, 20, "All eight pins of port B on for a second and off for a second.", source),
    pic!("Count", P16F877A, 20, "A count on port B, each number for a moment and then dark.", source),
    pic!("Button", P16F877A, 20, "A count on port B every half second. A button from RA0 to ground stops it and starts it.", source),
    pic!("Blink8", P16F877A, 8, "Blink in a project that was told 8 MHz: with a crystal of 20 MHz it runs two and a half times too fast.", source),
    pic!("Count84A", P16F84A, 20, "A count on port B of the small chip, each number for a moment and then dark.", source),
    pic!("TwoWire", P16F877A, 20, "Asks a motion sensor on RC3 and RC4 who it is, over a two-wire bus it makes pin by pin, and shows the answer on port B.", source),
    pic!("FourWire", P16F877A, 20, "Sets the channel of a 2.4 GHz radio over a four-wire bus it makes pin by pin on RC2, RC3, RC5 and RB0, asks it back, and shows the answer on port D.", source),
];

/// A sketch for a board of the ESP32 family, with the program the compiler made of it for
/// the chip of the circuit it comes with.
pub struct EspSketch {
    pub name: &'static str,
    pub title: &'static str,
    pub says: &'static str,
    /// Its files, each with its name: the first is the sketch itself.
    pub files: &'static [(&'static str, &'static str)],
    /// The program for each chip it was compiled for, as an ELF file.
    pub images: &'static [(kislap_esp::Chip, &'static [u8])],
}

macro_rules! esp_file {
    ($folder:literal, $file:literal) => {
        ($file, include_str!(concat!("../../../assets/esp/sketches/", $folder, "/", $file)))
    };
}

macro_rules! esp_image {
    ($folder:literal, $chip:ident, $word:literal) => {
        (kislap_esp::Chip::$chip, include_bytes!(concat!("../../../assets/esp/sketches/", $folder, "/", $folder, ".", $word, ".elf")).as_slice())
    };
}

/// The sketches for the ESP32 family that come with Kislap: short ones, each written to
/// show one thing.
pub const ESP_SKETCHES: &[EspSketch] = &[
    EspSketch {
        name: "esp-blink",
        title: "Blink",
        says: "The light of the board goes on for half a second and off for half a second, and the board says so on its serial port.",
        files: &[esp_file!("esp-blink", "esp-blink.ino")],
        images: &[esp_image!("esp-blink", Esp32S3, "esp32s3"), esp_image!("esp-blink", Esp32C3, "esp32c3"), esp_image!("esp-blink", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-button",
        title: "The two buttons of the board",
        says: "BOOT is a button a sketch can read: each press turns the light of the board over. The other button starts the sketch again. Hold BOOT while the other is tapped, and the chip waits for a program instead: hold them with the mouse, on the board or under \"Its buttons\", below.",
        files: &[esp_file!("esp-button", "esp-button.ino")],
        images: &[esp_image!("esp-button", Esp32S3, "esp32s3"), esp_image!("esp-button", Esp32C3, "esp32c3"), esp_image!("esp-button", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-web",
        title: "Web page and a light",
        says: "The board joins the Wi-Fi and serves a page with two buttons: each switches the LED on GPIO 4. Press \"Open its page\" under its radio, below, and the page opens in the browser of this computer.",
        files: &[esp_file!("esp-web", "esp-web.ino")],
        images: &[esp_image!("esp-web", Esp32S3, "esp32s3"), esp_image!("esp-web", Esp32C3, "esp32c3"), esp_image!("esp-web", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-socket",
        title: "A page on a WebSocket",
        says: "The board serves a page (port 80) and keeps a WebSocket open to it (port 81): the slider of the page dims the LED on GPIO 7, and the knob on GPIO 3 and the BOOT button move the page, as they happen. Press \"Open its page\" under its radio, below. The library is WebSockets by Markus Sattler, which comes with Kislap.",
        files: &[esp_file!("esp-socket", "esp-socket.ino")],
        images: &[esp_image!("esp-socket", Esp32S3, "esp32s3"), esp_image!("esp-socket", Esp32C3, "esp32c3"), esp_image!("esp-socket", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-servo",
        title: "A page that turns a servo",
        says: "The board serves a page with a slider, and sends a servo on GPIO 4 to the angle the slider is at: fifty pulses a second, made by the chip itself with ledcAttach and ledcWrite, with no library. Press \"Open its page\" under its radio, below.",
        files: &[esp_file!("esp-servo", "esp-servo.ino")],
        images: &[esp_image!("esp-servo", Esp32S3, "esp32s3"), esp_image!("esp-servo", Esp32C3, "esp32c3"), esp_image!("esp-servo", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-lora-send",
        title: "LoRa: send a line",
        says: "Every two seconds a line of text is sent by a Ra-02 on 433 MHz, and the board says how long it was in the air. The knob on GPIO 0 chooses the spreading factor, 7 to 12. On an ESP32-C3 SuperMini the radio is on GPIO 4 (SCK), 5 (MISO), 6 (MOSI), 7 (NSS), 10 (RST) and 3 (DIO0). The library is LoRa by Sandeep Mistry, which comes with Kislap.",
        files: &[esp_file!("esp-lora-send", "esp-lora-send.ino")],
        images: &[esp_image!("esp-lora-send", Esp32S3, "esp32s3"), esp_image!("esp-lora-send", Esp32C3, "esp32c3"), esp_image!("esp-lora-send", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-lora-receive",
        title: "LoRa: read a line",
        says: "It prints every packet its Ra-02 takes, with how strong it was and how far it stood above or below the noise, and lights the blue light of the board for a moment. The knob on GPIO 0 has to choose the spreading factor the other end sends with.",
        files: &[esp_file!("esp-lora-receive", "esp-lora-receive.ino")],
        images: &[esp_image!("esp-lora-receive", Esp32S3, "esp32s3"), esp_image!("esp-lora-receive", Esp32C3, "esp32c3"), esp_image!("esp-lora-receive", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-mirror",
        title: "Follow the other light",
        says: "A second board for the web page that switches a light: twice a second it asks the first board, over the Wi-Fi, what its light is, and switches its own LED on GPIO 4 to match.",
        files: &[esp_file!("esp-mirror", "esp-mirror.ino")],
        images: &[esp_image!("esp-mirror", Esp32S3, "esp32s3"), esp_image!("esp-mirror", Esp32C3, "esp32c3"), esp_image!("esp-mirror", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-now-ping",
        title: "ESP-NOW call and answer",
        says: "The same sketch on two boards or more: each calls out once a second with no network at all, whoever hears a call answers the caller alone, and the LED on GPIO 4 blinks for every answer.",
        files: &[esp_file!("esp-now-ping", "esp-now-ping.ino")],
        images: &[esp_image!("esp-now-ping", Esp32S3, "esp32s3"), esp_image!("esp-now-ping", Esp32C3, "esp32c3"), esp_image!("esp-now-ping", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-time",
        title: "The hour by Wi-Fi",
        says: "The board joins the Wi-Fi, asks a time server for the hour and prints the date and the time of Manila every second. In Kislap the hour comes from the clock of this computer.",
        files: &[esp_file!("esp-time", "esp-time.ino")],
        images: &[esp_image!("esp-time", Esp32S3, "esp32s3"), esp_image!("esp-time", Esp32C3, "esp32c3"), esp_image!("esp-time", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-oled",
        title: "A clock on a display",
        says: "An SSD1306 display on two pins of the board (GPIO 7 its data, GPIO 6 its clock) and its supply on 3V3. The board joins the Wi-Fi, asks the hour and writes the time of Manila in large figures: select the display to see it.",
        files: &[esp_file!("esp-oled", "esp-oled.ino")],
        images: &[esp_image!("esp-oled", Esp32S3, "esp32s3"), esp_image!("esp-oled", Esp32C3, "esp32c3"), esp_image!("esp-oled", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-mqtt-lamp",
        title: "MQTT: a lamp that listens",
        says: "The board connects to a broker and subscribes to kislap/lamp/set: \"on\", \"off\" or \"toggle\" switches the LED on GPIO 4, and it publishes what the lamp is. Press \"See the broker\" under its radio, below, to read every message and publish your own.",
        files: &[esp_file!("esp-mqtt-lamp", "esp-mqtt-lamp.ino")],
        images: &[esp_image!("esp-mqtt-lamp", Esp32S3, "esp32s3"), esp_image!("esp-mqtt-lamp", Esp32C3, "esp32c3"), esp_image!("esp-mqtt-lamp", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-mqtt-switch",
        title: "MQTT: a button that publishes",
        says: "A second board for the lamp that listens: a button on GPIO 5 publishes \"toggle\" on kislap/lamp/set, and the LED on GPIO 4 follows what the lamp says it is. The two boards never speak to each other, only to the broker.",
        files: &[esp_file!("esp-mqtt-switch", "esp-mqtt-switch.ino")],
        images: &[esp_image!("esp-mqtt-switch", Esp32S3, "esp32s3"), esp_image!("esp-mqtt-switch", Esp32C3, "esp32c3"), esp_image!("esp-mqtt-switch", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-motion",
        title: "A motion sensor",
        says: "An MPU-6050 on two pins of the board (GPIO 7 its data, GPIO 6 its clock), asked with nothing but Wire. It prints the pull of the earth along its three axes and which side is up, and lights the LED on GPIO 4 when it is tilted past 30 degrees.",
        files: &[esp_file!("esp-motion", "esp-motion.ino")],
        images: &[esp_image!("esp-motion", Esp32S3, "esp32s3"), esp_image!("esp-motion", Esp32C3, "esp32c3"), esp_image!("esp-motion", Esp32, "esp32")],
    },
    EspSketch {
        name: "esp-sine",
        title: "A sine wave made of pulses",
        says: "GPIO 5 is pulsed 20 000 times a second, each pulse a little longer or shorter than the last, so that its average follows a sine wave. Type a number into the serial monitor: so many waves a second.",
        files: &[esp_file!("esp-sine", "esp-sine.ino")],
        images: &[esp_image!("esp-sine", Esp32S3, "esp32s3"), esp_image!("esp-sine", Esp32C3, "esp32c3"), esp_image!("esp-sine", Esp32, "esp32")],
    },
];

pub fn esp_sketch(name: &str) -> Option<&'static EspSketch> {
    ESP_SKETCHES.iter().find(|sketch| sketch.name == name)
}

/// The letters a program is written in when it has to be text: six bits to a letter.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// A program as text, to keep in a circuit file.
pub fn to_text(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = u32::from(chunk[0]) << 16 | u32::from(chunk.get(1).copied().unwrap_or(0)) << 8 | u32::from(chunk.get(2).copied().unwrap_or(0));
        for place in 0..4 {
            if place <= chunk.len() {
                text.push(LETTERS[(word >> (18 - 6 * place)) as usize & 63] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}

/// The program such a text is. Nothing if it is not one.
pub fn from_text(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let mut word = 0u32;
    let mut count = 0;
    for letter in text.bytes() {
        if letter == b'=' || letter.is_ascii_whitespace() {
            continue;
        }
        let value = LETTERS.iter().position(|each| *each == letter)? as u32;
        word = word << 6 | value;
        count += 1;
        if count == 4 {
            bytes.extend_from_slice(&[(word >> 16) as u8, (word >> 8) as u8, word as u8]);
            word = 0;
            count = 0;
        }
    }
    match count {
        2 => bytes.push((word >> 4) as u8),
        3 => bytes.extend_from_slice(&[(word >> 10) as u8, (word >> 2) as u8]),
        _ => {}
    }
    Some(bytes)
}

/// The program a board of the ESP32 family runs, for its chip: its own, or that of the
/// sketch of its name that comes with Kislap. Says why when there is none.
pub fn esp_image_of(firmware: &Firmware, chip: kislap_esp::Chip) -> Result<std::sync::Arc<kislap_esp::Image>, String> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    // A program is read once and then kept: the same one runs in every circuit that has it.
    static KEPT: OnceLock<Mutex<HashMap<u64, Arc<kislap_esp::Image>>>> = OnceLock::new();
    let kept = KEPT.get_or_init(|| Mutex::new(HashMap::new()));
    let parse = |bytes: &[u8]| -> Result<Arc<kislap_esp::Image>, String> {
        let mut key: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in bytes.iter().step_by(7).chain(&(bytes.len() as u64).to_le_bytes()) {
            key = (key ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        if let Some(found) = kept.lock().ok().and_then(|kept| kept.get(&key).cloned()) {
            return Ok(found);
        }
        let image = Arc::new(kislap_esp::Image::parse(bytes)?);
        if let Ok(mut kept) = kept.lock() {
            if kept.len() > 64 {
                kept.clear();
            }
            kept.insert(key, image.clone());
        }
        Ok(image)
    };
    if let Some(text) = &firmware.hex {
        let bytes = from_text(text).ok_or("The program kept with this board cannot be read.")?;
        return parse(&bytes);
    }
    let sketch = esp_sketch(&firmware.name).ok_or_else(|| format!("This version of Kislap has no sketch named {}.", firmware.name))?;
    match sketch.images.iter().find(|(made_for, _)| *made_for == chip) {
        Some((_, bytes)) => parse(bytes),
        None => Err(format!(
            "The sketch \"{}\" comes compiled for the {}. For an {} it has to be compiled again: open it with \"Write a sketch\" and press Compile and load.",
            sketch.title,
            sketch.images.iter().map(|(made_for, _)| made_for.name()).collect::<Vec<_>>().join(" and the "),
            chip.name()
        )),
    }
}

/// The files of the sketch a board of the family runs, where they are known: the sketch
/// itself first.
pub fn esp_files_of(firmware: &Firmware) -> Option<Vec<(String, String)>> {
    if let Some(source) = &firmware.source {
        let mut files = vec![(format!("{}.ino", firmware.name), source.clone())];
        files.extend(firmware.files.iter().cloned());
        return Some(files);
    }
    esp_sketch(&firmware.name).map(|sketch| sketch.files.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect())
}

pub fn pic_program(name: &str) -> Option<&'static PicProgram> {
    PIC_PROGRAMS.iter().find(|program| program.name == name)
}

/// The program a PIC programmer has loaded, as Intel HEX.
pub fn pic_hex_of(firmware: &Firmware) -> Option<&str> {
    firmware.hex.as_deref().or_else(|| pic_program(&firmware.name).map(|program| program.hex))
}

pub fn pic_source_of(firmware: &Firmware) -> Option<&str> {
    firmware.source.as_deref().or_else(|| pic_program(&firmware.name).and_then(|program| program.source))
}

/// The firmware of a board as Intel HEX: its own, or the built-in one of its name.
pub fn hex_of(firmware: &Firmware) -> Option<&str> {
    firmware.hex.as_deref().or_else(|| sketch(&firmware.name).map(|sketch| sketch.hex))
}

/// The sketch a board's firmware was made from, where that is known.
pub fn source_of(firmware: &Firmware) -> Option<&str> {
    firmware.source.as_deref().or_else(|| sketch(&firmware.name).map(|sketch| sketch.source))
}

/// The Arduino compiler on this computer: the one the Arduino IDE 2 brings, or one on the
/// path.
pub fn compiler() -> Option<PathBuf> {
    let mut places: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files\Arduino IDE\resources\app\lib\backend\resources\arduino-cli.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Arduino IDE\resources\app\lib\backend\resources\arduino-cli.exe"),
    ];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        places.push(PathBuf::from(local).join(r"Programs\Arduino IDE\resources\app\lib\backend\resources\arduino-cli.exe"));
    }
    if let Some(found) = places.into_iter().find(|place| place.exists()) {
        return Some(found);
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .flat_map(|folder| [folder.join("arduino-cli.exe"), folder.join("arduino-cli")])
        .find(|place| place.exists())
}

/// What a program is compiled for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    /// An Uno or a Nano.
    Board,
    /// An ATtiny85 on its own clock at 8 MHz.
    Tiny,
    /// A PIC, with the clock its delays are worked out for, in MHz.
    Pic(crate::doc::PicModel, u32),
    /// A board of the ESP32 family, by its chip.
    Esp(kislap_esp::Chip),
}

/// Where mikroC PRO for PIC is on this computer. It has no usual place, so besides the
/// likely ones this looks at what it left behind: every project it has built has a log that
/// names the folder its own files are in.
pub fn mikroc() -> Option<PathBuf> {
    let exe = "mikroCPIC1618.exe";
    let mut places: Vec<PathBuf> = Vec::new();
    if let Some(named) = std::env::var_os("KISLAP_MIKROC") {
        places.push(PathBuf::from(named));
    }
    for drive in ["C:", "D:", "E:"] {
        places.push(PathBuf::from(format!(r"{drive}\mikroC PRO for PIC")));
        places.push(PathBuf::from(format!(r"{drive}\Program Files (x86)\mikroC PRO for PIC")));
        places.push(PathBuf::from(format!(r"{drive}\Program Files (x86)\mikroElektronika\mikroC PRO for PIC")));
        places.push(PathBuf::from(format!(r"{drive}\Program Files\mikroC PRO for PIC")));
    }
    if let Some(found) = places.iter().find(|place| place.join(exe).exists()) {
        return Some(found.clone());
    }
    let projects = PathBuf::from(r"C:\Users\Public\Documents\Mikroelektronika\mikroC PRO for PIC");
    let mut folders = vec![projects.clone(), projects.join("Examples")];
    let mut looked = 0;
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|extension| extension == "log") && looked < 40 {
                looked += 1;
                let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap_or_default()).into_owned();
                if let Some(end) = text.find(r#"\Defs\""#) {
                    if let Some(start) = text[..end].rfind(r#"-SP""#) {
                        let folder = PathBuf::from(&text[start + 4..end]);
                        if folder.join(exe).exists() {
                            return Some(folder);
                        }
                    }
                }
            }
        }
    }
    None
}

/// The configuration word a new project has for each chip: a fast crystal, no watchdog.
pub fn pic_config(model: crate::doc::PicModel) -> u16 {
    match model {
        crate::doc::PicModel::P16F877A => 0x2F4A,
        crate::doc::PicModel::P16F84A => 0x3FF2,
    }
}

/// Compiles a program for a PIC with mikroC PRO for PIC, as its own window does when Build
/// is pressed: the same command line, a project file and a file of configuration bits.
pub fn compile_pic(source: &str, model: crate::doc::PicModel, megahertz: u32) -> Result<String, String> {
    let home = mikroc().ok_or(
        "mikroC PRO for PIC was not found on this computer. Load a .hex file that was compiled elsewhere, \
         or use one of the programs that come with Kislap.",
    )?;
    let folder = std::env::temp_dir().join("kislap-pic");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let device = model.name().replace("PIC", "P");
    let write = |name: &str, text: String| std::fs::write(folder.join(name), text.replace('\n', "\r\n")).map_err(|error| error.to_string());
    write("program.c", source.to_owned())?;
    write(
        "program.mcppi",
        format!(
            "[DEVICE]\nName={device}\nClock={}\n[MEMORY_MODEL]\nValue=0\n[BUILD_TYPE]\nValue=0\n[ACTIVE_TAB]\nValue=program.c\n[USE_EEPROM]\nValue=0\n[USE_HEAP]\nValue=0\n[HEAP_SIZE]\nValue=0\n[EEPROM_DEFINITION]\nValue=\n[FILES]\nFile0=program.c\nCount=1\n[BINARIES]\nCount=0\n[IMAGES]\nCount=0\nActiveImageIndex=-1\n[OPENED_FILES]\nFile0=program.c\nCount=1\n[EEPROM]\nCount=0\n[ACTIVE_COMMENTS_FILES]\nCount=0\n[OTHER_FILES]\nCount=0\n[SEARCH_PATH]\nCount=0\n[HEADER_PATH]\nCount=0\n[HEADERS]\nCount=0\n[PLDS]\nCount=0\n[Useses]\nCount=0\n[EXPANDED_NODES]\nCount=0\n[LIB_EXPANDED_NODES]\nCount=0\n[PROGRAMMER_TYPE]\nValue=mikroE mikroProg\n",
            megahertz * 1_000_000
        ),
    )?;
    write(
        "program.cfg",
        format!(
            "<?xml version=\"1.0\"?>\n<MCU_DEVICE_FLAGS>\n  <DEVICE>\n    <DEVICE_NAME>{device}</DEVICE_NAME>\n    <VALUE>\n      <COUNT>1</COUNT>\n      <VALUE0>\n        <VAL>$002007:${:04X}</VAL>\n      </VALUE0>\n    </VALUE>\n  </DEVICE>\n</MCU_DEVICE_FLAGS>\n",
            pic_config(model)
        ),
    )?;
    let home_text = home.display().to_string();
    let folder_text = folder.display().to_string();
    let mut command = std::process::Command::new(home.join("mikroCPIC1618.exe"));
    command.current_dir(&folder);
    #[cfg(windows)]
    {
        // The compiler reads its command line its own way: it is given exactly what its
        // own window gives it.
        use std::os::windows::process::CommandExt;
        command.raw_arg(format!(
            r#"-MSF -DBG -p{device} -DL -O11111114 -fo{megahertz} -N"{folder_text}\program.mcppi" -SP"{home_text}\Defs\" -SP"{home_text}\Uses\P16\" -SP"{folder_text}\" -IP"{home_text}\Uses\P16\" "program.c" "__Lib_Math.mcl" "__Lib_MathDouble.mcl" "__Lib_System.mcl" "__Lib_Delays.mcl""#
        ));
        command.creation_flags(0x0800_0000);
    }
    let done = command.output().map_err(|error| error.to_string())?;
    match std::fs::read_to_string(folder.join("program.hex")) {
        Ok(hex) => Ok(hex),
        Err(_) => {
            // What it said, a message to a line, with the numbers it puts in front taken off.
            let said = String::from_utf8_lossy(&done.stdout).into_owned();
            let lines: Vec<String> = said
                .split(['\n', '\u{FFFD}', '\u{FF}'])
                .filter_map(|line| {
                    let fields: Vec<&str> = line.trim().split('\t').collect();
                    (fields.len() >= 4 && !fields[3].trim().is_empty()).then(|| {
                        let place = if fields[1].trim() == "0" { String::new() } else { format!("line {}: ", fields[1].trim()) };
                        format!("{place}{}", fields[3].trim())
                    })
                })
                .filter(|line| !line.contains("Available RAM") && !line.contains("Compilation Started"))
                .collect();
            Err(if lines.is_empty() { "mikroC did not make a program, and did not say why.".to_owned() } else { lines.join("\n") })
        }
    }
}

/// Compiles a program for what it is meant for.
pub fn compile_for(target: Target, source: &str) -> Result<String, String> {
    if !crate::outside::may_reach() {
        return Err(crate::outside::KEPT_IN.to_owned());
    }
    match target {
        Target::Board => compile_with(source, "arduino:avr:uno"),
        Target::Tiny => compile_with(source, "attiny:avr:ATtinyX5:cpu=attiny85,clock=internal8").map_err(|said| {
            if said.contains("not found") || said.contains("not installed") {
                format!("{said}\n\nThe ATtiny85 needs the \"attiny\" boards in the Arduino IDE: Boards Manager, after adding https://raw.githubusercontent.com/damellis/attiny/ide-1.6.x-boards-manager/package_damellis_attiny_index.json in Preferences.")
            } else {
                said
            }
        }),
        Target::Pic(model, megahertz) => compile_pic(source, model, megahertz),
        Target::Esp(chip) => compile_esp(&[("sketch.ino".to_owned(), source.to_owned())], chip),
    }
}

/// Compiles a sketch for a chip of the ESP32 family, with the compiler the Arduino IDE
/// brings for it and the libraries of the Arduino IDE, against Kislap's own core. Returns
/// the program as text.
pub fn compile_esp(files: &[(String, String)], chip: kislap_esp::Chip) -> Result<String, String> {
    if !crate::outside::may_reach() {
        return Err(crate::outside::KEPT_IN.to_owned());
    }
    let sources: Vec<kislap_esp::make::Source> = files.iter().map(|(name, text)| kislap_esp::make::Source::new(name, text)).collect();
    let elf = kislap_esp::make::compile(&sources, chip, &kislap_esp::make::library_folders())?;
    // What does not load is said now, and not when the circuit starts.
    kislap_esp::Image::parse(&elf)?;
    Ok(to_text(&elf))
}

/// Compiles a sketch with the Arduino compiler, for a board the compiler knows by `board`.
/// Returns the firmware as Intel HEX, or what the compiler said was wrong. It takes some
/// seconds: call it from a thread of its own.
fn compile_with(source: &str, board: &str) -> Result<String, String> {
    let cli = compiler().ok_or(
        "The Arduino compiler was not found on this computer. Install the Arduino IDE (it is free), \
         or load a .hex file that was compiled elsewhere.",
    )?;
    let folder = std::env::temp_dir().join("kislap-sketch");
    let out = folder.join("out");
    std::fs::create_dir_all(&out).map_err(|error| error.to_string())?;
    std::fs::write(folder.join("kislap-sketch.ino"), source).map_err(|error| error.to_string())?;
    let mut command = std::process::Command::new(cli);
    command
        .args(["compile", "--fqbn", board, "--output-dir"])
        .arg(&out)
        .arg(&folder);
    #[cfg(windows)]
    {
        // No console window flashes up behind the application.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let done = command.output().map_err(|error| error.to_string())?;
    if !done.status.success() {
        let said = String::from_utf8_lossy(&done.stderr);
        // The compiler names the file by its whole path: the user knows it as the sketch.
        let said = said.replace(&folder.join("kislap-sketch.ino").display().to_string(), "sketch");
        return Err(said.trim().to_owned());
    }
    std::fs::read_to_string(out.join("kislap-sketch.ino.hex")).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_sketch_loads_into_the_chip() {
        for sketch in SKETCHES {
            let mut chip = kislap_avr::Avr::new();
            let size = chip.load_hex(sketch.hex).unwrap_or_else(|error| panic!("{}: {error}", sketch.name));
            assert!(size > 400, "{} is only {size} bytes", sketch.name);
            assert!(sketch.source.contains("void setup(") && sketch.source.contains("void loop("), "{}", sketch.name);
            chip.run(16_000_000 / 5);
            assert_eq!(chip.fault(), None, "{}", sketch.name);
        }
    }

    #[test]
    fn the_sketches_for_the_small_chip_and_the_programs_for_the_pic_load_into_theirs() {
        for small in TINY_SKETCHES {
            let mut chip = kislap_avr::Tiny85::new();
            chip.fuses[0] = 0xE2;
            let size = chip.load_hex(small.hex).unwrap_or_else(|error| panic!("{}: {error}", small.name));
            assert!(size > 400 && size < 8192, "{} is {size} bytes", small.name);
            chip.run(8_000_000 / 5);
            assert_eq!(chip.fault(), None, "{}", small.name);
            assert!(sketch(small.name).is_some());
        }
        for program in PIC_PROGRAMS {
            let mut chip = kislap_pic::Pic::new(program.model.kind());
            let words = chip.load_hex(program.hex).unwrap_or_else(|error| panic!("{}: {error}", program.name));
            assert!(words > 20, "{} is only {words} words", program.name);
            assert_eq!(chip.config(), pic_config(program.model), "{}", program.name);
            chip.run(2_000_000);
            assert_eq!(chip.fault(), None, "{}", program.name);
            assert!(pic_program(program.name).is_some());
        }
    }

    #[test]
    fn a_program_survives_being_written_as_text() {
        for length in [0usize, 1, 2, 3, 4, 5, 250, 251, 252] {
            let bytes: Vec<u8> = (0..length).map(|index| (index * 37 + 11) as u8).collect();
            let text = to_text(&bytes);
            assert!(text.len() % 4 == 0 && text.is_ascii(), "{text}");
            assert_eq!(from_text(&text).as_deref(), Some(bytes.as_slice()), "{length} bytes");
        }
        assert_eq!(to_text(b"Kislap"), "S2lzbGFw");
        assert_eq!(from_text("not a program!"), None);
    }

    #[test]
    fn every_sketch_for_the_esp32_family_loads_and_starts() {
        for sketch in ESP_SKETCHES {
            assert!(sketch.files[0].0.ends_with(".ino") && sketch.files[0].1.contains("void setup("), "{}", sketch.name);
            assert!(!sketch.images.is_empty(), "{}", sketch.name);
            for (chip, _) in sketch.images {
                let image = esp_image_of(&Firmware::built_in(sketch.name), *chip).unwrap_or_else(|said| panic!("{}: {said}", sketch.name));
                let mut machine = kislap_esp::Machine::new(*chip, image);
                machine.run(kislap_esp::TICKS_PER_SECOND / 5, &mut kislap_esp::Nothing);
                assert_eq!(machine.crashes, 0, "{} on the {}", sketch.name, chip.name());
                assert_eq!(machine.state, kislap_esp::State::Running, "{}", sketch.name);
            }
            assert!(esp_sketch(sketch.name).is_some());
            assert!(esp_files_of(&Firmware::built_in(sketch.name)).is_some_and(|files| files.len() == sketch.files.len()));
        }
        // A sketch that was not compiled for a chip says so, and what to do.
        let said = esp_image_of(&Firmware::built_in("esp-blink"), kislap_esp::Chip::Esp32C6).unwrap_err();
        assert!(said.contains("Compile and load"), "{said}");
    }

    #[test]
    fn mikroc_is_found_by_what_it_left_behind_and_compiles_as_its_window_does() {
        // Only where it is installed: elsewhere there is nothing to try.
        if mikroc().is_none() {
            return;
        }
        let hex = compile_pic("void main() {\n  TRISB = 0;\n  while (1) {\n    PORTB = 0x55;\n    Delay_ms(100);\n    PORTB = 0xAA;\n    Delay_ms(100);\n  }\n}\n", crate::doc::PicModel::P16F877A, 20)
            .unwrap();
        let mut chip = kislap_pic::Pic::new(kislap_pic::Kind::P16F877A);
        assert!(chip.load_hex(&hex).unwrap() > 20);
        assert_eq!(chip.config(), 0x2F4A);
        let said = compile_pic("void main() {\n  PORTB = ;\n}\n", crate::doc::PicModel::P16F84A, 20).unwrap_err();
        assert!(said.contains("line 2"), "{said}");
    }
}
