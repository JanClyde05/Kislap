//! The boards of the ESP32 family: which chip each carries, where its pins are and what
//! each is, and where its light is. The chip itself, and the running of a sketch on it, are
//! in the crate `kislap-esp`.
//!
//! The pins of each board are in the order they stand on it, seen from the side of its
//! parts with its USB plug at the top: down the left edge, then down the right edge. Their
//! names are the ones printed on the board.

use crate::doc::{pin, PinDef};
use kislap_esp::Chip;

/// What a pin of a board is, where it is not a pin of the chip: the 5 V of the USB plug,
/// the 3.3 V the board makes of it, ground, and the pin that holds the chip in reset.
pub const P5V: i8 = -1;
pub const P3V3: i8 = -2;
pub const PGND: i8 = -3;
pub const PEN: i8 = -4;

pub struct EspBoard {
    /// Its name in a circuit file.
    pub id: &'static str,
    pub title: &'static str,
    pub chip: Chip,
    pub pins: &'static [PinDef],
    /// What each pin is: the number of its GPIO, or one of the codes above.
    pub gpio: &'static [i8],
    /// Its own plain light: the GPIO it is on, and whether it is lit when the pin is HIGH.
    pub led: Option<(u8, bool)>,
    /// Its light that takes a colour: the GPIO it is on.
    pub pixel: Option<u8>,
    pub about: &'static str,
    /// The outline of its symbol, and of the board itself on the bench.
    pub body: [f32; 4],
    /// Across and along, in millimetres.
    pub size: [f32; 2],
    /// How far from the middle its two rows of pins are, in steps of a tenth of an inch.
    pub row: f32,
    /// What is printed on it.
    pub mark: &'static str,
    /// Its USB plug is at the end of its last pins, not of its first.
    pub plug_low: bool,
    /// The GPIO its BOOT button pulls to ground. The chip looks at this pin when it comes
    /// out of reset: held low, it waits for a program and runs none.
    pub boot: u8,
    /// The pins the board itself holds up, each through a resistor to its 3.3 V: the GPIO
    /// and the ohms. They are on its schematic, and a circuit on such a pin feels them.
    pub pulls: &'static [(u8, f64)],
    /// The regulator that makes its 3.3 V from its 5 V pin, by its number in the
    /// catalogue of `units.rs`.
    pub regulator: &'static str,
}

/// One of the two buttons every board of the family has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Pulls a pin of the chip to ground: a sketch can read it as any button, and the chip
    /// itself reads it once, as it comes out of reset.
    Boot,
    /// Holds the chip in reset while it is down. Its sketch starts again when it is let go.
    Reset,
}

impl Button {
    /// A button and what is done to it, as a script says it: `boot:down`, `rst:up`.
    pub fn of_words(words: &str) -> Option<(Button, bool)> {
        let (name, does) = words.split_once(':')?;
        let button = match name.to_ascii_lowercase().as_str() {
            "boot" => Button::Boot,
            "rst" | "en" | "reset" => Button::Reset,
            _ => return None,
        };
        match does.to_ascii_lowercase().as_str() {
            "down" => Some((button, true)),
            "up" => Some((button, false)),
            _ => None,
        }
    }
}

static PINS_S3_MINI: [PinDef; 18] = [
    pin(-5, -4, "TX"),
    pin(-5, -3, "RX"),
    pin(-5, -2, "IO1"),
    pin(-5, -1, "IO2"),
    pin(-5, 0, "IO3"),
    pin(-5, 1, "IO4"),
    pin(-5, 2, "IO5"),
    pin(-5, 3, "IO6"),
    pin(-5, 4, "IO7"),
    pin(5, -4, "5V"),
    pin(5, -3, "GND"),
    pin(5, -2, "3V3"),
    pin(5, -1, "IO13"),
    pin(5, 0, "IO12"),
    pin(5, 1, "IO11"),
    pin(5, 2, "IO10"),
    pin(5, 3, "IO9"),
    pin(5, 4, "IO8"),
];
static GPIO_S3_MINI: [i8; 18] = [43, 44, 1, 2, 3, 4, 5, 6, 7, P5V, PGND, P3V3, 13, 12, 11, 10, 9, 8];

static PINS_C3_MINI: [PinDef; 16] = [
    pin(-5, -4, "IO5"),
    pin(-5, -3, "IO6"),
    pin(-5, -2, "IO7"),
    pin(-5, -1, "IO8"),
    pin(-5, 0, "IO9"),
    pin(-5, 1, "IO10"),
    pin(-5, 2, "RX"),
    pin(-5, 3, "TX"),
    pin(5, -4, "5V"),
    pin(5, -3, "GND"),
    pin(5, -2, "3V3"),
    pin(5, -1, "IO4"),
    pin(5, 0, "IO3"),
    pin(5, 1, "IO2"),
    pin(5, 2, "IO1"),
    pin(5, 3, "IO0"),
];
static GPIO_C3_MINI: [i8; 16] = [5, 6, 7, 8, 9, 10, 20, 21, P5V, PGND, P3V3, 4, 3, 2, 1, 0];

static PINS_DEVKIT: [PinDef; 30] = [
    pin(-5, -7, "EN"),
    pin(-5, -6, "VP"),
    pin(-5, -5, "VN"),
    pin(-5, -4, "D34"),
    pin(-5, -3, "D35"),
    pin(-5, -2, "D32"),
    pin(-5, -1, "D33"),
    pin(-5, 0, "D25"),
    pin(-5, 1, "D26"),
    pin(-5, 2, "D27"),
    pin(-5, 3, "D14"),
    pin(-5, 4, "D12"),
    pin(-5, 5, "D13"),
    pin(-5, 6, "GND"),
    pin(-5, 7, "VIN"),
    pin(5, -7, "D23"),
    pin(5, -6, "D22"),
    pin(5, -5, "TX0"),
    pin(5, -4, "RX0"),
    pin(5, -3, "D21"),
    pin(5, -2, "D19"),
    pin(5, -1, "D18"),
    pin(5, 0, "D5"),
    pin(5, 1, "TX2"),
    pin(5, 2, "RX2"),
    pin(5, 3, "D4"),
    pin(5, 4, "D2"),
    pin(5, 5, "D15"),
    pin(5, 6, "GND"),
    pin(5, 7, "3V3"),
];
static GPIO_DEVKIT: [i8; 30] = [PEN, 36, 39, 34, 35, 32, 33, 25, 26, 27, 14, 12, 13, PGND, P5V, 23, 22, 1, 3, 21, 19, 18, 5, 17, 16, 4, 2, 15, PGND, P3V3];

pub static BOARDS: [EspBoard; 3] = [
    EspBoard {
        id: "ESP32-S3-SuperMini",
        title: "ESP32-S3 SuperMini",
        chip: Chip::Esp32S3,
        pins: &PINS_S3_MINI,
        gpio: &GPIO_S3_MINI,
        led: None,
        pixel: Some(48),
        about: "A whole computer with Wi-Fi and Bluetooth on a board the size of a thumbnail: an ESP32-S3 with two cores, 4 MB for the program, and a light that takes any colour. Its pins are at 3.3 V.",
        body: [-3.6, -5.3, 3.6, 4.7],
        size: [18.0, 23.5],
        row: 3.0,
        mark: "S3",
        plug_low: false,
        boot: 0,
        pulls: &[],
        regulator: "ME6211C33",
    },
    EspBoard {
        id: "ESP32-C3-SuperMini",
        title: "ESP32-C3 SuperMini",
        chip: Chip::Esp32C3,
        pins: &PINS_C3_MINI,
        gpio: &GPIO_C3_MINI,
        led: Some((8, false)),
        pixel: None,
        about: "The smallest of the family: an ESP32-C3 with one RISC-V core, Wi-Fi and Bluetooth, on sixteen pins. Its blue light is on GPIO 8, and is lit when that pin is LOW. Its BOOT button is on GPIO 9. Its pins are at 3.3 V.",
        body: [-3.6, -5.3, 3.6, 3.7],
        size: [18.0, 22.5],
        row: 3.0,
        mark: "C3",
        plug_low: false,
        boot: 9,
        // On its schematic: 10 kΩ from each of the three pins the chip looks at as it
        // starts, to 3.3 V.
        pulls: &[(2, 10_000.0), (8, 10_000.0), (9, 10_000.0)],
        regulator: "ME6211C33",
    },
    EspBoard {
        id: "ESP32-DevKit-V1",
        title: "ESP32 DevKit V1",
        chip: Chip::Esp32,
        pins: &PINS_DEVKIT,
        gpio: &GPIO_DEVKIT,
        led: Some((2, true)),
        pixel: None,
        about: "The board most projects begin with: the first ESP32, two cores with Wi-Fi and Bluetooth under a metal can, on thirty pins. Its blue light is on GPIO 2. Pins 34 to 39 only listen. Its pins are at 3.3 V.",
        body: [-5.6, -10.2, 5.6, 8.2],
        size: [28.0, 51.5],
        row: 5.0,
        mark: "ESP32",
        plug_low: true,
        boot: 0,
        pulls: &[],
        regulator: "AMS1117-3.3",
    },
];

impl std::fmt::Debug for EspBoard {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str(self.id)
    }
}

/// The board of a name, or the first when this version does not know it.
pub fn board(id: &str) -> &'static EspBoard {
    BOARDS.iter().find(|board| board.id.eq_ignore_ascii_case(id)).unwrap_or(&BOARDS[0])
}

impl EspBoard {
    /// Where its light is on its symbol and on the board itself: across and along.
    pub fn light(&self) -> (f32, f32) {
        let [_, y0, _, y1] = self.body;
        if self.plug_low {
            (2.2, y1 - 2.6)
        } else {
            (2.0, y0 + 2.2)
        }
    }

    /// Where its two buttons are on its symbol and on the board itself, across and along:
    /// BOOT, then the one that resets it. On the small boards they stand at the far end
    /// from the plug, BOOT on the left; on the large one beside the plug, BOOT on the right.
    pub fn buttons(&self) -> [(f32, f32); 2] {
        let [_, _, _, y1] = self.body;
        if self.plug_low {
            [(2.35, y1 - 0.9), (-2.35, y1 - 0.9)]
        } else {
            [(-0.95, y1 - 1.3), (0.95, y1 - 1.3)]
        }
    }

    /// Where one of its buttons is.
    pub fn button_at(&self, button: Button) -> (f32, f32) {
        self.buttons()[usize::from(button == Button::Reset)]
    }

    /// What is printed beside a button.
    pub fn button_name(&self, button: Button) -> &'static str {
        match button {
            Button::Boot => "BOOT",
            Button::Reset if self.special(PEN).is_some() => "EN",
            Button::Reset => "RST",
        }
    }

    /// The resistor with which the board itself holds a pin up, when it has one there, Ω.
    pub fn pull_up(&self, gpio: u8) -> Option<f64> {
        self.pulls.iter().find(|(pin, _)| *pin == gpio).map(|(_, ohms)| *ohms)
    }

    /// The colour of its light when it is a plain one.
    pub fn light_colour(&self) -> [f32; 3] {
        [0.25, 0.5, 1.0]
    }

    /// Which of its pins a GPIO is on.
    pub fn pin_of(&self, gpio: u8) -> Option<usize> {
        self.gpio.iter().position(|number| *number == gpio as i8)
    }

    /// The first of its pins that is a thing other than a GPIO: `P5V`, `P3V3`, `PGND`.
    pub fn special(&self, code: i8) -> Option<usize> {
        self.gpio.iter().position(|number| *number == code)
    }

    /// What a pin is, in words for the table of the panel.
    pub fn pin_says(&self, index: usize) -> String {
        match self.gpio.get(index).copied() {
            Some(P5V) => "5 V: out of the USB plug, or into the board from a battery".to_owned(),
            Some(P3V3) => "3.3 V, made on the board from its 5 V".to_owned(),
            Some(PGND) => "ground".to_owned(),
            Some(PEN) => "held low, the chip is in reset".to_owned(),
            Some(gpio) if gpio >= 0 => {
                let mut says = format!("GPIO {gpio}");
                if self.chip.measures(gpio as u8) {
                    says.push_str(", can measure a voltage");
                }
                if self.chip.input_only(gpio as u8) {
                    says.push_str(", only listens");
                }
                if let Some(ohms) = self.pull_up(gpio as u8) {
                    says.push_str(&format!(", held up through {} on the board", kislap_sim::format_si(ohms, "Ω")));
                }
                if gpio as u8 == self.boot {
                    says.push_str(", the BOOT button pulls it down");
                }
                says
            }
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_board_has_a_number_for_every_pin_and_its_supply_pins() {
        for board in &BOARDS {
            assert_eq!(board.pins.len(), board.gpio.len(), "{}", board.id);
            for code in [P5V, P3V3, PGND] {
                assert!(board.special(code).is_some(), "{} has no pin {code}", board.id);
            }
            for (index, gpio) in board.gpio.iter().enumerate() {
                if *gpio >= 0 {
                    assert!(board.chip.has_pin(*gpio as u8), "{}: GPIO {gpio} is not a pin of its chip", board.id);
                    assert_eq!(board.pin_of(*gpio as u8), Some(index), "{}: GPIO {gpio} is on two pins", board.id);
                }
            }
            // No two pins in one place, and every pin outside the body.
            for (index, pin) in board.pins.iter().enumerate() {
                assert!(!board.pins[..index].iter().any(|other| other.x == pin.x && other.y == pin.y), "{}", board.id);
                assert!((pin.x as f32) < board.body[0] || (pin.x as f32) > board.body[2] || board.row >= 5.0, "{}", board.id);
            }
            if let Some((gpio, _)) = board.led {
                assert!(board.chip.has_pin(gpio), "{}", board.id);
            }
            // Its buttons are on the board, apart from each other and from its light, and
            // the pins they and its resistors are on are pins of its chip.
            let [boot, reset] = board.buttons();
            for (x, y) in [boot, reset] {
                assert!(x > board.body[0] + 0.5 && x < board.body[2] - 0.5, "{}", board.id);
                assert!(y > board.body[1] + 0.5 && y < board.body[3] - 0.5, "{}", board.id);
            }
            assert!((boot.0 - reset.0).abs() > 1.5, "{}", board.id);
            assert_eq!(board.button_at(Button::Boot), boot);
            assert_eq!(board.button_at(Button::Reset), reset);
            assert!(board.chip.has_pin(board.boot), "{}", board.id);
            for (gpio, ohms) in board.pulls {
                assert!(board.pin_of(*gpio).is_some() && *ohms > 100.0, "{}", board.id);
            }
            assert_eq!(super::board(board.id).id, board.id);
            // Its regulator is one of the catalogue, and makes 3.3 V.
            let regulator = crate::units::find(board.regulator).unwrap_or_else(|| panic!("{}: no regulator called {}", board.id, board.regulator));
            assert!(matches!(regulator.model, crate::units::Model::Regulator { volts, .. } if (volts - 3.3).abs() < 1e-9), "{}", board.id);
        }
        assert_eq!(super::board("a board of a later version").id, BOARDS[0].id);
    }
}
