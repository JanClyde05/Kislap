//! What feeds a board, and what happens when that is too little.
//!
//! A board is fed through its USB cable, through its own regulator, or by whatever the
//! circuit joins to its supply pin, and each of those gives way when much is asked of it.
//! The chip then stops, and starts again when its supply is back: the fault every robot
//! meets first, when its motors start on the battery its board runs from.
//!
//! The solver has the parts (`netlist.rs`): the plug as a source, the regulator as a
//! regulator, what the board takes for itself as a resistor, and every pin that is joined
//! to something as two resistors between the rail and ground, so that what a pin gives is
//! taken from the rail and is never more than the rail has. This file looks after them
//! while the circuit runs: the diode after the plug, which lets nothing back into the
//! computer; the heat of the regulator, which shuts it; and the detector in the chip, which
//! holds it for as long as its supply is too low. `docs/RESEARCH.md`, 12, has where the
//! figures are from.

use crate::netlist::{Driver, Feed, PIN_OPEN_OHMS};
use kislap_esp::Chip;
use kislap_sim::{DeviceKind, RegModel, Simulator, Waveform};

/// The plug of a board: the five volts of a port, behind what its cable, the fuse of the
/// port and the track of the board have together, Ω.
pub const USB_VOLTS: f64 = 5.0;
pub const USB_OHMS: f64 = 0.2;
/// What the port of a computer gives before it gives up, A. It is said where a board
/// takes more, and is not held to: a charger gives four times that.
pub const USB_MOST: f64 = 0.5;

/// What the diode after the plug lets back before it shuts, A, and how far under its five
/// volts the rail has to fall before it conducts again, V.
const DIODE_BACK: f64 = 1e-4;
const DIODE_OPENS: f64 = 0.02;

/// What an Arduino Nano takes for itself on five volts with its program running, A: the
/// chip at sixteen million steps a second, its light, and the chip of its plug at rest.
pub const NANO_TAKES: f64 = 0.015;
/// Below this the detector of its chip stops it, V, as the fuses of a Nano set it; and
/// how long the chip waits after its supply is back before it starts, s.
pub const NANO_STOPS: f64 = 2.7;
pub const NANO_STARTS_IN: f64 = 0.065;
/// The regulator of a Nano, as the catalogue has it.
pub const NANO_REGULATOR: &str = "AMS1117-5.0";
/// The most the chip of a Nano stands on its 5 V, and the chip of a board of the ESP32
/// family on its 3.3 V, V; and for how long the rail has to be above that before it is
/// said, s: what a motor sends back as it is switched off lifts it for a moment.
pub const NANO_STANDS: f64 = 5.5;
pub const ESP_STANDS: f64 = 3.6;
const TOO_HIGH_FOR: f64 = 0.02;
/// For how long after its supply last fell too low a board is said to be one whose
/// supply keeps giving way, s.
const RESTLESS_FOR: f64 = 2.0;

/// How far either side of where it stops the detector of a chip changes its mind, V.
const DETECTOR_EITHER_SIDE: f64 = 0.025;
/// How long a circuit is given to bring its supplies up before a board is judged by its
/// own, s: the capacitors on its rail are full within a few ten-thousandths of a second.
const SETTLES: f64 = 1e-3;

/// The capacitors a Nano has on its 5 V, F: they carry it over what lasts millionths of a
/// second, and take up what a motor sends back as it is switched off.
pub const NANO_RAIL_FARADS: f64 = 4.7e-6;
/// The capacitors a board of the ESP32 family has on its 3.3 V, with those of its module,
/// and on its 5 V pin, F.
pub const ESP_RAIL_FARADS: f64 = 22e-6;
pub const ESP_PLUG_FARADS: f64 = 10e-6;

/// What a chip of the ESP32 family waits after its supply is back before its sketch
/// starts, s: its loader, which a sketch never sees.
pub const ESP_STARTS_IN: f64 = 0.05;
/// How long the radio of such a chip takes what it takes when it sends, after it is
/// switched on: it finds its place in the air, and looks for a network, s.
pub const ESP_RADIO_BEGINS: f64 = 0.3;
/// What such a chip takes while it is held in reset, A.
pub const ESP_HELD_TAKES: f64 = 0.002;

/// How a regulator on a board warms: within about a second, as the chips of the
/// catalogue do, so that a mistake shows while one still looks.
const WARMS_IN: f64 = 0.9;

/// What a chip of the ESP32 family takes on 3.3 V, A: running with its radio off, with
/// its radio on and listening, and at the peaks of sending. From the sheet of each.
pub fn esp_takes(chip: Chip) -> (f64, f64, f64) {
    match chip {
        Chip::Esp32 => (0.045, 0.097, 0.240),
        Chip::Esp32S2 => (0.023, 0.063, 0.310),
        Chip::Esp32S3 => (0.066, 0.088, 0.340),
        Chip::Esp32C3 => (0.023, 0.084, 0.335),
        Chip::Esp32C6 => (0.027, 0.078, 0.382),
        // It has no Wi-Fi: what it takes is what its smaller radio takes.
        Chip::Esp32H2 => (0.013, 0.017, 0.140),
    }
}

/// Below this the detector of such a chip stops it, V, as a sketch of the Arduino IDE
/// leaves it set.
pub fn esp_stops(chip: Chip) -> f64 {
    match chip {
        Chip::Esp32 => 2.43,
        Chip::Esp32S2 | Chip::Esp32S3 => 2.44,
        Chip::Esp32C3 | Chip::Esp32C6 | Chip::Esp32H2 => 2.51,
    }
}

/// The lines of its loader that follow when such a chip starts again after its detector
/// has stopped it: which chip it is, and why it started.
pub fn esp_boots_after_low(chip: Chip) -> &'static str {
    match chip {
        Chip::Esp32 => "ets Jun  8 2016 00:22:57\n\nrst:0xc (SW_CPU_RESET),boot:0x13 (SPI_FAST_FLASH_BOOT)\n",
        Chip::Esp32S2 => "ESP-ROM:esp32s2-rc4-20191025\nrst:0x3 (RTC_SW_SYS_RST),boot:0x8 (SPI_FAST_FLASH_BOOT)\n",
        Chip::Esp32S3 => "ESP-ROM:esp32s3-20210327\nrst:0x3 (RTC_SW_SYS_RST),boot:0x8 (SPI_FAST_FLASH_BOOT)\n",
        Chip::Esp32C3 => "ESP-ROM:esp32c3-api1-20210207\nrst:0x3 (RTC_SW_SYS_RST),boot:0xc (SPI_FAST_FLASH_BOOT)\n",
        Chip::Esp32C6 => "ESP-ROM:esp32c6-20220919\nrst:0x3 (LP_SW_HPSYS),boot:0xc (SPI_FAST_FLASH_BOOT)\n",
        Chip::Esp32H2 => "ESP-ROM:esp32h2-20221101\nrst:0x3 (LP_SW_HPSYS),boot:0xc (SPI_FAST_FLASH_BOOT)\n",
    }
}

/// A regulator as a board has it soldered on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soldered {
    pub model: RegModel,
    /// How warm a watt makes it, K/W.
    pub kelvin_per_watt: f64,
    /// The most it stands at its input, V.
    pub stands: f64,
}

/// A regulator of the catalogue, as a board has it soldered on. It is a part like any
/// other: where parts drift as they warm, `room` is how warm the room is, °C, and it holds
/// what the sheet of that part has it hold there, as the same part does when it stands
/// alone (`crate::heat::regulator`).
pub fn regulator(number: &str, room: Option<f64>) -> Soldered {
    let def = crate::units::def(number);
    let mut model = crate::units::regulator_model(&def.model).unwrap_or_else(|| RegModel::fixed(5.0));
    if let Some(celsius) = room {
        model.volts = crate::heat::regulator(number, model.volts, celsius);
    }
    Soldered {
        model,
        kelvin_per_watt: def.thermal().map_or(90.0, |thermal| thermal.kelvin_per_watt),
        stands: match def.model {
            crate::units::Model::Regulator { most, .. } => most,
            _ => 15.0,
        },
    }
}

/// The plug as a source: feeding, or held back by its diode, or with the cable out.
pub fn plug(feeds: bool) -> DeviceKind {
    DeviceKind::VoltageSource {
        wave: Waveform::Dc(if feeds { USB_VOLTS } else { 0.0 }),
        series_ohms: if feeds { USB_OHMS } else { PIN_OPEN_OHMS },
    }
}

/// The two resistors of a pin for `volts` behind `ohms`, where the rail is `full` volts
/// when all is well: the one up to the rail and the one down to ground. Side by side
/// they are `ohms`, and they divide the rail as `volts` is to `full`: with the rail at
/// `full` they are that source exactly, and with the rail lower the pin is lower with it.
pub fn pair_of((volts, ohms): (f64, f64), full: f64) -> (f64, f64) {
    let share = (volts / full).clamp(0.0, 1.0);
    let ohms = ohms.max(1e-3);
    let side = |part: f64| if part > 1e-9 { (ohms / part).min(PIN_OPEN_OHMS) } else { PIN_OPEN_OHMS };
    (side(share), side(1.0 - share))
}

/// Sets what stands for a pin to `volts` behind `ohms`, as the pin would be with the rail
/// at `full`. A pin that is joined to something follows the rail by itself; the source
/// of one that is joined to nothing is set to what the rail is at now.
pub fn drive(sim: &mut Simulator, driver: Driver, (volts, ohms): (f64, f64), full: f64, rail: f64) {
    match driver {
        Driver::Pair(up, down) => {
            let (upper, lower) = pair_of((volts, ohms), full);
            let _ = sim.update_device(up, DeviceKind::Resistor { ohms: upper });
            let _ = sim.update_device(down, DeviceKind::Resistor { ohms: lower });
        }
        Driver::Source(device) => {
            let _ = sim.update_device(
                device,
                DeviceKind::VoltageSource {
                    wave: Waveform::Dc(volts * (rail / full).clamp(0.0, 1.2)),
                    series_ohms: ohms,
                },
            );
        }
        Driver::None => {}
    }
}

/// How a board is fed, as the simulation needs it.
#[derive(Clone, Copy, Debug)]
pub struct SupplySetup {
    pub feed: Feed,
    /// Below this the chip stops, V, and how long after its supply is back it starts, s.
    pub stops: f64,
    pub starts_in: f64,
    /// The most its chip stands on its rail, V, and what the rail is when all is well.
    pub stands: f64,
    pub full: f64,
    /// Its regulator, where it has one that is fed.
    pub regulator: Option<Soldered>,
}

impl SupplySetup {
    /// An Arduino Nano, in a room so warm where parts drift as they warm.
    pub fn nano(feed: Feed, room: Option<f64>) -> Self {
        Self {
            feed,
            stops: NANO_STOPS,
            starts_in: NANO_STARTS_IN,
            stands: NANO_STANDS,
            full: USB_VOLTS,
            regulator: feed.regulator.map(|_| regulator(NANO_REGULATOR, room)),
        }
    }

    /// A board of the ESP32 family, in a room so warm where parts drift as they warm.
    pub fn esp(feed: Feed, board: &crate::esp::EspBoard, room: Option<f64>) -> Self {
        Self {
            feed,
            stops: esp_stops(board.chip),
            starts_in: ESP_STARTS_IN,
            stands: ESP_STANDS,
            full: crate::esplive::FULL,
            regulator: feed.regulator.map(|_| regulator(board.regulator, room)),
        }
    }
}

impl SupplySetup {
    /// A board whose cable is in was fed before the circuit was started: its capacitors
    /// are full as the circuit begins, and its program begins with the circuit. One that
    /// runs on what the circuit gives it begins with them empty, as the circuit does.
    pub fn begin(&self, sim: &mut Simulator) {
        if !self.feed.plugged {
            return;
        }
        if let Some(device) = self.feed.rail_cap {
            sim.set_state(device, self.full);
        }
        if let Some(device) = self.feed.plug_cap {
            sim.set_state(device, USB_VOLTS);
        }
    }
}

/// The regulator of a board, as the interface shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Regulated {
    /// What it is fed with, and what it holds when it can, V.
    pub fed: f32,
    pub holds: f32,
    /// What it needs above that to hold it, V.
    pub headroom: f32,
    /// What it passes, A, and the most it passes.
    pub passes: f32,
    pub most: f32,
    /// How warm it is, °C, the heat that has it there, W, taken over the last moments,
    /// and whether its heat has shut it.
    pub celsius: f32,
    pub heat: f32,
    pub shut: bool,
    /// The most it stands at its input, V.
    pub stands: f32,
}

/// How a board is fed just now, as the interface shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupplyView {
    /// The rail its chip runs on, V against the board's ground.
    pub rail: f32,
    /// Whether the chip has what it needs to run, and below what it stops, V.
    pub powered: bool,
    pub stops: f32,
    /// How often its supply has fallen too low since the circuit was started, and how
    /// low it was the last time.
    pub falls: u32,
    pub lowest: f32,
    /// Whether its cable is in, what its plug gives, A, and whether the diode after the
    /// plug holds it back because something else holds the rail higher.
    pub plugged: bool,
    pub plug: f32,
    pub held_back: bool,
    /// Its regulator, where it has one that is fed.
    pub regulator: Option<Regulated>,
    /// What the board takes for itself, A.
    pub own: f32,
    /// The rail has been above what the chip stands for longer than a moment: how high
    /// the chip stands, V.
    pub too_high: Option<f32>,
    /// Its supply has fallen too low within the last moments: a board that starts again
    /// several times a second is said to do that, and is not said to run and to stand
    /// still by turns.
    pub restless: bool,
}

impl Default for SupplyView {
    fn default() -> Self {
        Self {
            rail: USB_VOLTS as f32,
            powered: true,
            stops: NANO_STOPS as f32,
            falls: 0,
            lowest: 0.0,
            plugged: true,
            plug: 0.0,
            held_back: false,
            regulator: None,
            own: 0.0,
            too_high: None,
            restless: false,
        }
    }
}

/// What the detector of a chip has to say at a look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// The supply is there, as it was.
    On,
    /// It is too low, as it was.
    Off,
    /// It has just fallen too low: the chip stops. `true` where it had been there before,
    /// which is a brown-out; `false` where it never was.
    Fell(bool),
    /// It is back, and has been for long enough: the chip starts.
    Back,
}

/// The supply of a board while the circuit runs.
#[derive(Clone, Debug)]
pub struct Supply {
    pub setup: SupplySetup,
    /// Whether the diode after the plug conducts.
    feeding: bool,
    /// The regulator: how warm it is, whether its heat has shut it, the heat it had
    /// given off when it was last looked at, and when that was.
    celsius: f64,
    shut: bool,
    energy: f64,
    looked: f64,
    /// Whether the chip has what it needs, whether it has ever been seen to have it,
    /// and since when the supply has been back.
    powered: bool,
    seen: bool,
    back_since: Option<f64>,
    /// The lowest the rail was seen at between two looks of the board, where that was
    /// too low: a dip that is over by the next look is still one the detector felt.
    dipped: Option<f64>,
    falls: u32,
    lowest: f64,
    /// What the resistor that stands for what the board takes was last set to, Ω.
    own_ohms: f64,
    /// Since when the rail has been above what the chip stands, and when it last fell
    /// too low.
    high_since: Option<f64>,
    fell_at: f64,
    view: SupplyView,
}

impl Supply {
    pub fn new(setup: SupplySetup) -> Self {
        Self {
            setup,
            feeding: setup.feed.plugged,
            celsius: crate::doc::AMBIENT_C,
            shut: false,
            energy: 0.0,
            looked: 0.0,
            // A board with its cable in is taken to have its supply as the circuit
            // begins: its program starts with the circuit, as it always has, and the
            // first look says whether that was so. One with its cable out starts when
            // its supply has been seen, and has been there for as long as its chip waits.
            powered: setup.feed.plugged,
            seen: false,
            back_since: None,
            dipped: None,
            falls: 0,
            lowest: 0.0,
            own_ohms: 0.0,
            high_since: None,
            fell_at: 0.0,
            view: SupplyView {
                plugged: setup.feed.plugged,
                stops: setup.stops as f32,
                ..SupplyView::default()
            },
        }
    }

    /// The voltage of the rail against the board's ground, as the solver has it now.
    pub fn rail(&self, sim: &Simulator) -> f64 {
        sim.node_voltage(self.setup.feed.rail) - sim.node_voltage(self.setup.feed.ground)
    }

    pub fn powered(&self) -> bool {
        self.powered
    }

    /// Looks at the rail after a step of the solver, as the detector of a chip does all
    /// the time, and keeps what it saw for the next look of the board.
    pub fn watch(&mut self, sim: &Simulator) {
        if !self.powered || sim.time() < SETTLES {
            return;
        }
        let rail = self.rail(sim);
        if rail < self.setup.stops - DETECTOR_EITHER_SIDE {
            self.dipped = Some(self.dipped.map_or(rail, |low| low.min(rail)));
        }
    }

    /// Looks at the rail, and says what the detector of the chip makes of it.
    pub fn listen(&mut self, sim: &Simulator) -> Power {
        let now = sim.time();
        // Before the circuit has had its moment to bring its supplies up there is
        // nothing to judge a board by.
        if now < SETTLES {
            return if self.powered { Power::On } else { Power::Off };
        }
        let feed = self.setup.feed;
        let ground = sim.node_voltage(feed.ground);
        let rail = sim.node_voltage(feed.rail) - ground;
        self.view.rail = rail as f32;
        self.view.plug = match feed.plug {
            Some((device, _)) if feed.plugged && self.feeding => (-sim.pin_current(device, 0)).max(0.0) as f32,
            _ => 0.0,
        };
        self.view.held_back = feed.plugged && !self.feeding;
        self.view.own = feed.own.map_or(0.0, |device| sim.pin_current(device, 0) as f32);
        self.view.regulator = match (feed.regulator, self.setup.regulator) {
            (Some((device, node)), Some(soldered)) => Some(Regulated {
                fed: (sim.node_voltage(node) - ground) as f32,
                holds: soldered.model.volts as f32,
                headroom: soldered.model.dropout as f32,
                passes: (-sim.pin_current(device, 1)).max(0.0) as f32,
                most: soldered.model.limit as f32,
                celsius: self.celsius as f32,
                heat: ((self.celsius - crate::doc::AMBIENT_C) / soldered.kelvin_per_watt).max(0.0) as f32,
                shut: self.shut,
                stands: soldered.stands as f32,
            }),
            _ => None,
        };

        // More than the chip stands, for longer than a kick lasts.
        if rail > self.setup.stands {
            let since = *self.high_since.get_or_insert(now);
            self.view.too_high = (now - since >= TOO_HIGH_FOR).then_some(self.setup.stands as f32);
        } else {
            self.high_since = None;
            self.view.too_high = None;
        }

        // What the detector felt since the last look counts as much as what is there now.
        let low = self.dipped.take().map_or(rail, |low| low.min(rail));
        let power = if self.powered {
            if low < self.setup.stops - DETECTOR_EITHER_SIDE {
                self.powered = false;
                self.back_since = None;
                let was_there = self.seen;
                if was_there {
                    self.falls += 1;
                    self.lowest = low;
                    self.fell_at = now;
                }
                Power::Fell(was_there)
            } else {
                self.seen = true;
                Power::On
            }
        } else {
            if self.falls > 0 && self.back_since.is_none() {
                self.lowest = self.lowest.min(rail);
            }
            if rail > self.setup.stops + DETECTOR_EITHER_SIDE {
                let since = *self.back_since.get_or_insert(now);
                if now - since >= self.setup.starts_in {
                    self.powered = true;
                    self.seen = true;
                    self.back_since = None;
                    Power::Back
                } else {
                    Power::Off
                }
            } else {
                self.back_since = None;
                Power::Off
            }
        };
        self.view.powered = self.powered;
        self.view.falls = self.falls;
        self.view.lowest = self.lowest as f32;
        self.view.restless = self.falls > 0 && now - self.fell_at < RESTLESS_FOR;
        power
    }

    /// Does what the parts of the supply do by themselves: the diode after the plug
    /// shuts or opens, and the regulator warms, and shuts when it is too hot.
    pub fn tend(&mut self, sim: &mut Simulator) {
        let now = sim.time();
        if now < SETTLES {
            return;
        }
        let feed = self.setup.feed;
        let ground = sim.node_voltage(feed.ground);
        if let (Some((device, node)), true) = (feed.plug, feed.plugged) {
            if self.feeding {
                if sim.pin_current(device, 0) > DIODE_BACK {
                    self.feeding = false;
                    let _ = sim.update_device(device, plug(false));
                }
            } else if sim.node_voltage(node) - ground < USB_VOLTS - DIODE_OPENS {
                self.feeding = true;
                let _ = sim.update_device(device, plug(true));
            }
        }
        if let (Some((device, _)), Some(soldered)) = (feed.regulator, self.setup.regulator) {
            let model = soldered.model;
            let passed = now - self.looked;
            if passed > 0.0 {
                let energy = sim.heat_energy(device);
                let watts = ((energy - self.energy) / passed).max(0.0);
                let aim = crate::doc::AMBIENT_C + watts * soldered.kelvin_per_watt;
                self.celsius += (aim - self.celsius) * (1.0 - (-passed / WARMS_IN).exp());
                self.energy = energy;
                self.looked = now;
            }
            let hot = self.celsius > f64::from(crate::app::SHUTS_AT);
            let cool = self.celsius < f64::from(crate::app::STARTS_AGAIN_AT);
            if (hot && !self.shut) || (cool && self.shut) {
                self.shut = hot;
                let limit = if self.shut { 1e-4 } else { model.limit };
                let _ = sim.update_device(device, DeviceKind::Regulator(RegModel { limit, ..model }));
            }
        }
    }

    /// Sets what the board takes for itself, A at `full` volts on its rail: a chip whose
    /// radio comes on takes more.
    pub fn takes(&mut self, sim: &mut Simulator, amps: f64, full: f64) {
        let Some(device) = self.setup.feed.own else {
            return;
        };
        let ohms = full / amps.max(1e-6);
        if (ohms - self.own_ohms).abs() > 1e-9 * ohms {
            self.own_ohms = ohms;
            let _ = sim.update_device(device, DeviceKind::Resistor { ohms });
        }
    }

    pub fn view(&self) -> SupplyView {
        self.view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Doc, PartId, PartKind, Wire, BOARD_5V, BOARD_GND, BOARD_VIN, P};
    use crate::esplive::EspState;
    use crate::live::Bench;

    #[test]
    fn the_two_resistors_of_a_pin_are_the_source_they_stand_for() {
        // Side by side they are the resistance, and they divide the rail as asked.
        for (volts, ohms) in [(5.0, 25.0), (0.0, 25.0), (5.0, 35_000.0), (1.25, 100.0), (0.0, 1e8)] {
            let (up, down) = pair_of((volts, ohms), 5.0);
            let together = 1.0 / (1.0 / up + 1.0 / down);
            assert!((together - ohms).abs() < 1e-3 * ohms + 12.0 * ohms * ohms / PIN_OPEN_OHMS, "{volts} V behind {ohms} Ω: {up} and {down} are {together}");
            let divides = 5.0 * down / (up + down);
            assert!((divides - volts).abs() < 1e-3 + 6.0 * ohms / PIN_OPEN_OHMS, "{volts} V behind {ohms} Ω: {up} and {down} give {divides} V");
        }
        // High is the rail behind 25 Ω and nothing to ground worth the name.
        assert_eq!(pair_of((5.0, 25.0), 5.0), (25.0, PIN_OPEN_OHMS));
        assert_eq!(pair_of((0.0, 25.0), 5.0), (PIN_OPEN_OHMS, 25.0));
    }

    #[test]
    fn every_chip_of_the_family_has_its_figures() {
        for chip in [Chip::Esp32, Chip::Esp32S2, Chip::Esp32S3, Chip::Esp32C3, Chip::Esp32C6, Chip::Esp32H2] {
            let (quiet, listens, sends) = esp_takes(chip);
            assert!(quiet > 0.005 && quiet < listens && listens < sends && sends < 0.5, "{chip:?}");
            assert!((2.3..2.8).contains(&esp_stops(chip)), "{chip:?}");
            assert!(esp_boots_after_low(chip).contains("rst:0x"), "{chip:?}");
        }
        let soldered = regulator(NANO_REGULATOR, None);
        assert!((soldered.model.volts - 5.0).abs() < 1e-9 && soldered.model.dropout > 1.0 && soldered.kelvin_per_watt > 50.0 && soldered.stands > 12.0);
    }

    /// A circuit of parts tied pin to pin by wires that run straight between them, the
    /// parts far enough apart, and on a curve, so that no wire passes over a pin by chance.
    struct Rig {
        doc: Doc,
    }

    impl Rig {
        fn new() -> Self {
            let mut doc = Doc::default();
            doc.timebase = 2e-3;
            Self { doc }
        }

        fn put(&mut self, kind: PartKind) -> (PartId, Vec<P>) {
            let count = self.doc.parts.len() as i32;
            let at = P::new(53 * count * count + 7 * count, 40 * count);
            let id = self.doc.add_part(kind, at, 0, false);
            (id, self.doc.part(id).unwrap().pin_positions())
        }

        fn tie(&mut self, points: &[P]) {
            for point in &points[1..] {
                self.doc.wires.push(Wire { a: points[0], b: *point });
            }
        }

        /// A ground, tied to these points.
        fn ground(&mut self, points: &[P]) {
            let (_, ground) = self.put(PartKind::Ground);
            let mut all = vec![ground[0]];
            all.extend_from_slice(points);
            self.tie(&all);
        }

        fn resistor(&mut self, ohms: f64) -> Vec<P> {
            self.put(PartKind::Resistor { ohms, watts: 0.25, make: Default::default() }).1
        }

        /// An Arduino with one of the sketches that come with Kislap, its cable in or out.
        fn board(&mut self, sketch: &str, usb: bool) -> (PartId, Vec<P>) {
            self.put(PartKind::Board {
                firmware: crate::doc::Firmware::built_in(sketch),
                usb,
            })
        }

        /// A board of the ESP32 family: the part, and its pins for 5 V, 3.3 V and ground.
        fn esp(&mut self, board: &str, sketch: &str, usb: bool) -> (PartId, P, P, P) {
            let (id, pins) = self.put(PartKind::Esp {
                board: board.to_owned(),
                firmware: crate::doc::Firmware::built_in(sketch),
                usb,
            });
            let of = |code: i8| pins[crate::esp::board(board).special(code).expect("a pin of that kind")];
            (id, of(crate::esp::P5V), of(crate::esp::P3V3), of(crate::esp::PGND))
        }

        fn bench(&self) -> Bench {
            Bench::new(&self.doc)
        }
    }

    /// The pin of an Arduino board with this number: D13 is the first of its pins.
    fn digital(pins: &[P], number: usize) -> P {
        pins[13 - number]
    }

    #[test]
    fn a_board_on_its_cable_takes_from_its_plug_what_it_takes_and_what_its_pins_give() {
        // Blink, with 250 Ω from pin 13 to ground: while the pin is high it gives
        // 5 V over 275 Ω, and that comes in at the plug with the 15 mA of the board.
        let mut rig = Rig::new();
        let (board, pins) = rig.board("blink", true);
        let load = rig.resistor(250.0);
        rig.tie(&[digital(&pins, 13), load[0]]);
        rig.ground(&[pins[BOARD_GND], load[1]]);
        let mut bench = rig.bench();
        bench.run(0.5);
        let supply = bench.board(board).supply;
        let gives = 5.0 / 275.0;
        assert!(supply.powered && supply.falls == 0 && supply.plugged && !supply.held_back, "{supply:?}");
        assert!((f64::from(supply.own) - NANO_TAKES).abs() < 2e-4, "the board takes {} A", supply.own);
        assert!((f64::from(supply.plug) - NANO_TAKES - gives).abs() < 4e-4, "the plug gives {} A", supply.plug);
        let rail = USB_VOLTS - USB_OHMS * (NANO_TAKES + gives);
        assert!((f64::from(supply.rail) - rail).abs() < 1e-3, "its 5 V is at {} V", supply.rail);
        assert!((bench.volts(digital(&pins, 13)) - rail * 250.0 / 275.0).abs() < 2e-3, "pin 13 is at {} V", bench.volts(digital(&pins, 13)));
        // And with the pin low, the board alone.
        bench.run(1.0);
        let supply = bench.board(board).supply;
        assert!((f64::from(supply.plug) - NANO_TAKES).abs() < 2e-4, "the plug gives {} A", supply.plug);
        assert!(bench.volts(digital(&pins, 13)).abs() < 1e-3);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_board_with_its_cable_out_runs_on_what_the_circuit_gives_it_or_not_at_all() {
        // Nothing feeds it: its chip does not run, nothing is driven, and that is no
        // brown-out, for it never had a supply.
        let mut rig = Rig::new();
        let (board, pins) = rig.board("blink", false);
        let load = rig.resistor(250.0);
        rig.tie(&[digital(&pins, 13), load[0]]);
        rig.ground(&[pins[BOARD_GND], load[1]]);
        let mut bench = rig.bench();
        bench.run(0.5);
        let view = bench.board(board);
        assert!(!view.supply.powered && view.supply.falls == 0 && !view.supply.plugged, "{:?}", view.supply);
        assert!(view.supply.rail.abs() < 0.01 && view.drives.iter().all(|drive| *drive == 0), "{:?}", view.drives);
        assert!(bench.volts(digital(&pins, 13)).abs() < 1e-3);

        // Five volts at its 5V pin: it runs as on its cable, and the battery gives
        // what the plug gave.
        let (battery, plus_minus) = rig.put(PartKind::Battery { volts: 5.0, ohms: 0.1 });
        rig.tie(&[plus_minus[0], pins[BOARD_5V]]);
        rig.tie(&[plus_minus[1], pins[BOARD_GND]]);
        let mut bench = rig.bench();
        bench.run(0.5);
        let view = bench.board(board);
        assert!(view.supply.powered && view.supply.falls == 0 && view.drives[13] == 3, "{:?}", view.supply);
        let gives = NANO_TAKES + 5.0 / 275.0;
        assert!((-bench.amps(battery, 0) - gives).abs() < 4e-4, "the battery gives {} A", -bench.amps(battery, 0));
        assert!((f64::from(view.supply.rail) - (5.0 - 0.1 * gives)).abs() < 1e-3);
        assert_eq!(bench.unsettled(), 0);
    }

    /// An Arduino with its cable out, fed at VIN by a battery of so many volts with so
    /// many ohms inside, and with these ohms from its 5V pin to ground when there are any.
    fn on_vin(sketch: &str, volts: f64, inside: f64, load: Option<f64>) -> (Rig, PartId, Vec<P>) {
        let mut rig = Rig::new();
        let (board, pins) = rig.board(sketch, false);
        let (_, battery) = rig.put(PartKind::Battery { volts, ohms: inside });
        rig.tie(&[battery[0], pins[BOARD_VIN]]);
        let mut grounds = vec![pins[BOARD_GND], battery[1]];
        if let Some(ohms) = load {
            let load = rig.resistor(ohms);
            rig.tie(&[pins[BOARD_5V], load[0]]);
            grounds.push(load[1]);
        }
        rig.ground(&grounds);
        (rig, board, pins)
    }

    /// The regulator of a board is a part like any other: where parts drift as they warm
    /// it is as warm as the room, and holds what the sheet of that part has it hold there.
    #[test]
    fn the_regulator_of_a_board_drifts_with_the_room_as_its_sheet_says() {
        // What an Arduino fed with 9 V at VIN has on its rail after a while, and what its
        // regulator is said to hold: in a room so warm, or with parts that do not drift.
        let rail = |room: Option<f64>| {
            let (mut rig, board, _) = on_vin("blink", 9.0, 1.5, None);
            if let Some(celsius) = room {
                rig.doc.heat = true;
                rig.doc.room = celsius;
            }
            let mut bench = rig.bench();
            bench.run(0.3);
            assert_eq!(bench.unsettled(), 0);
            let supply = bench.board(board).supply;
            (f64::from(supply.rail), f64::from(supply.regulator.expect("a regulator that is fed").holds))
        };
        let (stated, holds) = rail(None);
        assert_eq!(holds, 5.0);
        // At 25 °C it is what its sheet states, whether parts drift or not.
        assert_eq!(rail(Some(25.0)), (stated, holds));
        // Its sheet has the AMS1117 move by half a hundredth between -40 °C and 125 °C,
        // and not which way: it is taken as a bow that is highest in the middle of
        // that, at 42.5 °C, and half a hundredth lower at either end, 82.5 K away.
        let bow = |celsius: f64| 1.0 - 0.005 * ((celsius - 42.5) / 82.5f64).powi(2);
        for celsius in [85.0, -20.0] {
            let (warm, holds) = rail(Some(celsius));
            let share = bow(celsius) / bow(25.0);
            assert!((holds / 5.0 - share).abs() < 1e-6, "at {celsius} °C it is said to hold {holds} V, and its sheet has {} V", 5.0 * share);
            assert!((warm / stated - share).abs() < 2e-5, "at {celsius} °C the rail is {warm} V, and its sheet has {} V", stated * share);
        }
        // At 85 °C that is 5.5 mV less than at 25 °C.
        assert!((5.0 * (1.0 - bow(85.0) / bow(25.0)) - 5.5e-3).abs() < 0.05e-3);
    }

    #[test]
    fn the_regulator_of_a_board_makes_its_5_v_from_vin_and_needs_its_headroom() {
        // Nine volts at VIN: five on the rail, and the regulator passes what the board takes.
        let (rig, board, pins) = on_vin("blink", 9.0, 1.5, None);
        let mut bench = rig.bench();
        bench.run(0.3);
        let supply = bench.board(board).supply;
        let regulator = supply.regulator.expect("a regulator that is fed");
        assert!(supply.powered && (supply.rail - 5.0).abs() < 0.03, "{supply:?}");
        assert!((regulator.fed - 8.97).abs() < 0.02 && (f64::from(regulator.passes) - NANO_TAKES).abs() < 5e-4, "{regulator:?}");
        assert!((bench.volts(pins[BOARD_5V]) - bench.volts(pins[BOARD_GND]) - f64::from(supply.rail)).abs() < 1e-6);

        // Six volts, as from four cells: what is left of them after its 1.1 V.
        let (rig, board, _) = on_vin("blink", 6.0, 0.6, None);
        let mut bench = rig.bench();
        bench.run(0.3);
        let supply = bench.board(board).supply;
        assert!(supply.powered && (4.8..4.92).contains(&supply.rail), "{supply:?}");

        // 3.3 V there leave 2.2 V: the chip does not start.
        let (rig, board, _) = on_vin("blink", 3.3, 0.1, None);
        let mut bench = rig.bench();
        bench.run(0.3);
        let supply = bench.board(board).supply;
        assert!(!supply.powered && supply.falls == 0 && (2.1..2.3).contains(&supply.rail), "{supply:?}");
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_supply_that_gives_way_stops_the_chip_and_it_begins_its_program_again() {
        // A block with 200 Ω inside, which is one that is done: with the board alone
        // its VIN is at about 5.4 V and its rail at 4.3 V, on which it runs. Blink
        // sets pin 13 high as it begins, 100 Ω hang on that pin, and the 34 mA more
        // pull the rail under what the chip needs. It stops, lets go of the pin, the
        // rail comes back, and after 65 ms it begins again: fifteen times a second.
        let mut rig = Rig::new();
        let (board, pins) = rig.board("blink", false);
        let (_, battery) = rig.put(PartKind::Battery { volts: 9.0, ohms: 200.0 });
        let load = rig.resistor(100.0);
        rig.tie(&[battery[0], pins[BOARD_VIN]]);
        rig.tie(&[digital(&pins, 13), load[0]]);
        rig.ground(&[pins[BOARD_GND], battery[1], load[1]]);
        let mut bench = rig.bench();
        let mut lit = 0usize;
        let mut looks = 0usize;
        bench.watch(1.0, 500, |bench| {
            looks += 1;
            lit += usize::from(bench.volts(digital(&pins, 13)) > 1.0);
        });
        let view = bench.board(board);
        assert!((12..=16).contains(&view.supply.falls), "it began again {} times: {:?}", view.supply.falls, view.supply);
        assert!(view.supply.lowest < 2.7 && view.supply.lowest > 1.5, "{:?}", view.supply);
        // The pin is high for a moment of each round and no more: its light flickers.
        assert!(lit > 0 && lit < looks / 5, "pin 13 was seen high at {lit} of {looks} looks");
        // It never gets through its first second.
        assert!(view.seconds < 0.1, "{}", view.seconds);
        assert_eq!(bench.unsettled(), 0);

        // The same board on a block that is new takes no notice.
        if let Some(PartKind::Battery { ohms, .. }) = rig.doc.parts.iter_mut().map(|part| &mut part.kind).find(|kind| matches!(kind, PartKind::Battery { .. })) {
            *ohms = 1.5;
        }
        let mut bench = rig.bench();
        bench.run(0.9);
        let view = bench.board(board);
        assert!(view.supply.powered && view.supply.falls == 0 && view.drives[13] == 3, "{:?}", view.supply);
        assert!((view.supply.rail - 5.0).abs() < 0.03 && (bench.volts(digital(&pins, 13)) - 4.0).abs() < 0.03);
    }

    #[test]
    fn the_regulator_of_a_board_shuts_when_it_is_too_hot_and_starts_again_when_it_has_cooled() {
        // Twelve volts at VIN, and 14 Ω on the 5V pin: 0.37 A through a regulator that
        // takes 7 V away is 2.6 W, and its small case is at 150 °C within a second.
        let (rig, board, _) = on_vin("blink", 12.0, 0.2, Some(14.0));
        let mut bench = rig.bench();
        bench.run(0.3);
        let supply = bench.board(board).supply;
        let regulator = supply.regulator.expect("a regulator that is fed");
        assert!(supply.powered && !regulator.shut && (0.36..0.39).contains(&regulator.passes), "{supply:?}");
        assert!((40.0..150.0).contains(&regulator.celsius), "{regulator:?}");
        // It shuts, the board goes down with it, it cools and starts again: round and round.
        let (mut shut, mut open) = (0usize, 0usize);
        let mut hottest = 0.0f32;
        for _ in 0..150 {
            bench.run(0.02);
            let regulator = bench.board(board).supply.regulator.expect("a regulator that is fed");
            shut += usize::from(regulator.shut);
            open += usize::from(!regulator.shut);
            hottest = hottest.max(regulator.celsius);
        }
        let supply = bench.board(board).supply;
        assert!(shut > 20 && open > 20, "shut at {shut} looks and open at {open}");
        // It shuts at 150 °C, and is looked at here a moment after it has.
        assert!((140.0..158.0).contains(&hottest), "the hottest it was: {hottest} °C");
        assert!(supply.falls >= 3, "{supply:?}");
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn the_diode_after_the_plug_lets_nothing_back() {
        // The cable is in, and four new cells are on the 5V pin as well, which is a
        // mistake: the cells hold the rail above what the plug gives, and nothing
        // flows back into the computer.
        let mut rig = Rig::new();
        let (board, pins) = rig.board("blink", true);
        let (battery, cells) = rig.put(PartKind::Battery { volts: 6.0, ohms: 0.6 });
        rig.tie(&[cells[0], pins[BOARD_5V]]);
        rig.ground(&[pins[BOARD_GND], cells[1]]);
        let mut bench = rig.bench();
        bench.run(0.2);
        let supply = bench.board(board).supply;
        assert!(supply.plugged && supply.held_back && supply.plug == 0.0, "{supply:?}");
        assert!((5.95..6.0).contains(&supply.rail), "{supply:?}");
        // And six volts are more than the chip stands: that is said.
        assert_eq!(supply.too_high, Some(5.5));
        assert!((-bench.amps(battery, 0) - 6.0 / (USB_VOLTS / NANO_TAKES)).abs() < 5e-4, "the cells give {} A", -bench.amps(battery, 0));

        // Cells that are lower than the plug are fed by it, as anything on the pin is.
        if let Some(PartKind::Battery { volts, .. }) = rig.doc.part_mut(battery).map(|part| &mut part.kind) {
            *volts = 4.5;
        }
        let mut bench = rig.bench();
        bench.run(0.2);
        let supply = bench.board(board).supply;
        assert!(!supply.held_back && supply.plug > 0.5, "{supply:?}");
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_pin_is_no_higher_than_the_supply_of_its_board_and_measures_against_it() {
        // Four volts on the 5V pin, and two volts on A0. The sketch gives pin 9 pulses
        // as wide as A0 reads: two of four volts is half, where two of five would be
        // four tenths.
        let mut rig = Rig::new();
        let (board, pins) = rig.board("fade", false);
        let (_, battery) = rig.put(PartKind::Battery { volts: 4.0, ohms: 0.05 });
        let (_, half) = rig.put(PartKind::Battery { volts: 2.0, ohms: 0.05 });
        let load = rig.resistor(10_000.0);
        // A0 is the fifteenth of its pins, after the two of the supply.
        let a0 = pins[14];
        rig.tie(&[battery[0], pins[BOARD_5V]]);
        rig.tie(&[half[0], a0]);
        rig.tie(&[digital(&pins, 9), load[0]]);
        rig.ground(&[pins[BOARD_GND], battery[1], half[1], load[1]]);
        let mut bench = rig.bench();
        bench.run(0.5);
        let (mut high, mut looks, mut top) = (0usize, 0usize, 0.0f64);
        bench.watch(0.2, 2000, |bench| {
            let volts = bench.volts(digital(&pins, 9));
            looks += 1;
            high += usize::from(volts > 2.0);
            top = top.max(volts);
        });
        let share = high as f64 / looks as f64;
        assert!((share - 0.5).abs() < 0.02, "pin 9 is high {share} of the time");
        assert!((top - 3.99).abs() < 0.02, "and at {top} V when it is");
        assert!((bench.board(board).supply.rail - 4.0).abs() < 0.01);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_board_of_the_family_runs_on_its_cable_on_its_5_v_pin_or_not_at_all() {
        // On its cable: 3.3 V of its regulator, and what the chip takes comes in at
        // the plug with what the regulator takes for itself.
        let mut rig = Rig::new();
        let (board, _, _, ground) = rig.esp("ESP32-C3-SuperMini", "esp-blink", true);
        rig.ground(&[ground]);
        let mut bench = rig.bench();
        bench.run(0.4);
        let view = bench.esp(board);
        let (rests, _, _) = esp_takes(Chip::Esp32C3);
        assert_eq!(view.state, EspState::Running);
        assert!(view.serial.contains("Blink on an ESP32-C3"), "{}", view.serial);
        assert!((view.supply.rail - 3.3).abs() < 0.02 && view.supply.falls == 0, "{:?}", view.supply);
        assert!((f64::from(view.supply.own) - rests).abs() < 1e-3 && (f64::from(view.supply.plug) - rests).abs() < 2e-3, "{:?}", view.supply);
        let regulator = view.supply.regulator.expect("the regulator of the board");
        assert!((regulator.fed - 5.0).abs() < 0.02 && (regulator.holds - 3.3).abs() < 1e-6, "{regulator:?}");

        // With its cable out and nothing on its pins it does not run, and says nothing.
        let mut rig = Rig::new();
        let (board, five, _, ground) = rig.esp("ESP32-C3-SuperMini", "esp-blink", false);
        rig.ground(&[ground]);
        let mut bench = rig.bench();
        bench.run(0.4);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::NoSupply);
        assert!(view.serial.is_empty() && view.supply.falls == 0 && view.supply.rail.abs() < 0.01, "{:?} {:?}", view.supply, view.serial);

        // Five volts at its 5V pin: it runs as on its cable.
        let (battery, cells) = rig.put(PartKind::Battery { volts: 5.0, ohms: 0.1 });
        rig.tie(&[cells[0], five]);
        rig.tie(&[cells[1], ground]);
        let mut bench = rig.bench();
        bench.run(0.4);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Running);
        assert!(view.serial.contains("Blink on an ESP32-C3") && (view.supply.rail - 3.3).abs() < 0.02, "{:?} {}", view.supply, view.serial);
        assert!((-bench.amps(battery, 0) - rests).abs() < 2e-3, "the battery gives {} A", -bench.amps(battery, 0));
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn a_radio_on_a_coin_cell_stops_its_chip_and_the_chip_says_so() {
        // A coin cell on the 3.3 V pin of the small board: 3 V with 15 Ω inside. The
        // chip alone takes 23 mA, which leaves it 2.65 V, and it runs. Then its sketch
        // switches the radio on, which asks for a third of an ampere: the cell falls
        // to a volt, the chip says what happened and stops, the cell comes back, and
        // the chip starts again, for as long as the cell lasts.
        let mut rig = Rig::new();
        let (board, _, three, ground) = rig.esp("ESP32-C3-SuperMini", "esp-web", false);
        let (_, cell) = rig.put(PartKind::Battery { volts: 3.0, ohms: 15.0 });
        rig.tie(&[cell[0], three]);
        rig.ground(&[ground, cell[1]]);
        let mut bench = rig.bench();
        bench.run(2.0);
        let view = bench.esp(board);
        let said = view.serial.matches("Brownout detector was triggered").count();
        assert!(said >= 3 && said as u32 == view.supply.falls, "it said so {said} times and fell {} times:\n{}", view.supply.falls, view.serial);
        assert!(view.serial.contains("rst:0x3 (RTC_SW_SYS_RST)"), "{}", view.serial);
        assert!(view.supply.lowest < 2.0, "{:?}", view.supply);
        assert!(!view.serial.contains("The web server is up"), "{}", view.serial);
        assert_eq!(view.crashes, 0);

        // The same sketch on the same board with its cable in joins the network.
        let mut rig = Rig::new();
        let (board, _, _, ground) = rig.esp("ESP32-C3-SuperMini", "esp-web", true);
        rig.ground(&[ground]);
        let mut bench = rig.bench();
        bench.run(2.5);
        let view = bench.esp(board);
        let (_, listens, _) = esp_takes(Chip::Esp32C3);
        assert!(view.serial.contains("The web server is up") && view.supply.falls == 0, "{}", view.serial);
        assert!((f64::from(view.supply.own) - listens).abs() < 2e-3, "with its radio on it takes {} A", view.supply.own);
        assert_eq!(bench.unsettled(), 0);
    }

    #[test]
    fn what_asks_more_of_the_3_3_v_of_a_small_board_than_its_regulator_passes_stops_it() {
        // Four ohms from 3.3 V to ground ask for 0.8 A. The regulator of the small board
        // passes half an ampere: its output is at two volts, and the chip does not start.
        let mut rig = Rig::new();
        let (board, _, three, ground) = rig.esp("ESP32-C3-SuperMini", "esp-blink", true);
        let load = rig.resistor(4.0);
        rig.tie(&[three, load[0]]);
        rig.ground(&[ground, load[1]]);
        let mut bench = rig.bench();
        bench.run(0.05);
        let view = bench.esp(board);
        let regulator = view.supply.regulator.expect("the regulator of the board");
        assert_eq!(view.state, EspState::NoSupply);
        assert!((0.48..0.52).contains(&regulator.passes) && (1.9..2.1).contains(&view.supply.rail), "{:?}", view.supply);
        assert!(!regulator.shut && regulator.celsius < 60.0, "{regulator:?}");
        // The three volts it takes away at half an ampere are a watt and a half in a
        // case the size of a grain of rice: within the second it has shut itself down.
        bench.run(1.0);
        let regulator = bench.esp(board).supply.regulator.expect("the regulator of the board");
        assert!(regulator.shut && regulator.passes < 1e-3, "{regulator:?}");
        // Forty ohms ask for 83 mA, which it gives, and the chip runs.
        let mut rig = Rig::new();
        let (board, _, three, ground) = rig.esp("ESP32-C3-SuperMini", "esp-blink", true);
        let load = rig.resistor(40.0);
        rig.tie(&[three, load[0]]);
        rig.ground(&[ground, load[1]]);
        let mut bench = rig.bench();
        bench.run(0.4);
        let view = bench.esp(board);
        assert_eq!(view.state, EspState::Running);
        assert!((view.supply.rail - 3.3).abs() < 0.03, "{:?}", view.supply);
        assert_eq!(bench.unsettled(), 0);
    }
}
