//! Kislap's ESP32. A sketch is compiled by the same compiler the Arduino IDE uses for the
//! ESP32-C3, against Kislap's own Arduino core, into a program for a 32-bit RISC-V; this
//! crate runs that program instruction by instruction and is the chip around it: the clock,
//! the pins, the serial port, the timers, the buses.
//!
//! The chips of the family that have another processor (the ESP32 and the ESP32-S3 have an
//! Xtensa) run the same sketch on this one: what a sketch sees of the chip is the same.

pub mod air;
pub mod broker;
mod core_files;
mod library_files;
pub mod cpu;
pub mod elf;
pub mod machine;
pub mod make;
pub mod parts;
pub mod radios;

pub use cpu::{Cpu, Memory, Stop, Trap};
pub use elf::Image;
pub use air::{page_address, Air, MqttView, OnAir, Outside, RadioView};
pub use broker::{Broker, BrokerView, ClientView, Seen};
pub use machine::{BusError, Chip, Drive, I2cBus, I2cRequest, Machine, Nothing, RadioAnswer, RadioRequest, SpiRequest, State, World, TICKS_PER_MICRO, TICKS_PER_SECOND};
