//! A 128 by 64 OLED display with an SSD1306 driver, on the two-wire bus: the small screen
//! of most Arduino projects. It takes the commands and the picture a real one takes, so an
//! unchanged library draws on it.

/// Points across and down.
pub const WIDTH: usize = 128;
pub const HEIGHT: usize = 64;

pub struct Ssd1306 {
    /// Its address on the bus: 0x3C on most modules, 0x3D with the other solder bridge.
    pub address: u8,
    /// The picture memory: eight pages of 128 bytes, a byte being eight points one below
    /// the other, the lowest bit on top.
    ram: [u8; WIDTH * HEIGHT / 8],
    pub on: bool,
    pub inverted: bool,
    all_on: bool,
    pub contrast: u8,
    /// How the write position moves on: 0 along the rows, 1 down the columns, 2 within a page.
    mode: u8,
    column: u8,
    page: u8,
    columns: (u8, u8),
    pages: (u8, u8),
    /// Left and right, top and bottom, as the module is mounted.
    mirrored: bool,
    flipped: bool,
    start_line: u8,
    /// A command that waits for its numbers, and how many are still to come.
    waiting: Option<(u8, u8)>,
    numbers: Vec<u8>,
    /// What the bytes of this message are: nothing said yet, commands, or picture.
    stream: Stream,
    /// Counts every change to the picture, so that whoever shows it knows when to draw again.
    pub version: u64,
    /// Whether it has its supply. Without it, it does not answer on the bus.
    pub powered: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream {
    Control,
    Commands { one: bool },
    Picture { one: bool },
}

impl Default for Ssd1306 {
    fn default() -> Self {
        Self::new(0x3C)
    }
}

impl Ssd1306 {
    pub fn new(address: u8) -> Self {
        Self {
            address,
            ram: [0; WIDTH * HEIGHT / 8],
            on: false,
            inverted: false,
            all_on: false,
            contrast: 0x7F,
            mode: 2,
            column: 0,
            page: 0,
            columns: (0, 127),
            pages: (0, 7),
            mirrored: false,
            flipped: false,
            start_line: 0,
            waiting: None,
            numbers: Vec::new(),
            stream: Stream::Control,
            version: 0,
            powered: true,
        }
    }

    /// As when the power comes on: dark and empty.
    pub fn reset(&mut self) {
        let version = self.version + 1;
        *self = Self::new(self.address);
        self.version = version;
    }

    /// Whether the point `x` across and `y` down is lit, as someone looking at the module
    /// sees it.
    pub fn lit(&self, x: usize, y: usize) -> bool {
        if !self.on || x >= WIDTH || y >= HEIGHT {
            return false;
        }
        if self.all_on {
            return true;
        }
        // The usual set-up mirrors both ways, because of how the glass is bonded.
        let column = if self.mirrored { x } else { WIDTH - 1 - x };
        let row = if self.flipped { y } else { HEIGHT - 1 - y };
        let row = (row + self.start_line as usize) % HEIGHT;
        let bit = self.ram[row / 8 * WIDTH + column] >> (row % 8) & 1 != 0;
        bit != self.inverted
    }

    /// The picture as rows of bits, 16 bytes to a row: for showing it.
    pub fn picture(&self) -> Vec<u8> {
        let mut rows = vec![0u8; WIDTH / 8 * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if self.lit(x, y) {
                    rows[y * (WIDTH / 8) + x / 8] |= 0x80 >> (x % 8);
                }
            }
        }
        rows
    }

    /// A message to this display begins.
    pub fn start(&mut self) {
        self.stream = Stream::Control;
    }

    pub fn stop(&mut self) {
        self.stream = Stream::Control;
    }

    /// One byte of a message.
    pub fn write(&mut self, byte: u8) {
        match self.stream {
            Stream::Control => {
                // The first byte says what follows: commands or picture, one byte or all.
                let one = byte & 0x80 != 0;
                self.stream = if byte & 0x40 != 0 { Stream::Picture { one } } else { Stream::Commands { one } };
            }
            Stream::Commands { one } => {
                self.command(byte);
                if one && self.waiting.is_none() {
                    self.stream = Stream::Control;
                }
            }
            Stream::Picture { one } => {
                self.point(byte);
                if one {
                    self.stream = Stream::Control;
                }
            }
        }
    }

    fn command(&mut self, byte: u8) {
        if let Some((command, left)) = self.waiting {
            self.numbers.push(byte);
            if left > 1 {
                self.waiting = Some((command, left - 1));
                return;
            }
            self.waiting = None;
            let numbers = std::mem::take(&mut self.numbers);
            match command {
                0x81 => self.contrast = numbers[0],
                0x20 => self.mode = numbers[0] & 3,
                0x21 => {
                    self.columns = (numbers[0] & 127, numbers[1] & 127);
                    self.column = self.columns.0;
                }
                0x22 => {
                    self.pages = (numbers[0] & 7, numbers[1] & 7);
                    self.page = self.pages.0;
                }
                _ => {}
            }
            self.version += 1;
            return;
        }
        let takes = match byte {
            0x81 | 0x20 | 0x8D | 0xA8 | 0xD3 | 0xD5 | 0xD9 | 0xDA | 0xDB => 1,
            0x21 | 0x22 | 0xA3 => 2,
            0x29 | 0x2A => 5,
            0x26 | 0x27 => 6,
            _ => 0,
        };
        if takes > 0 {
            self.waiting = Some((byte, takes));
            return;
        }
        match byte {
            0x00..=0x0F => self.column = self.column & 0xF0 | byte,
            0x10..=0x1F => self.column = (self.column & 0x0F | (byte & 0x0F) << 4) & 127,
            0x40..=0x7F => self.start_line = byte & 0x3F,
            0xA0 | 0xA1 => self.mirrored = byte & 1 != 0,
            0xA4 | 0xA5 => self.all_on = byte & 1 != 0,
            0xA6 | 0xA7 => self.inverted = byte & 1 != 0,
            0xAE | 0xAF => self.on = byte & 1 != 0,
            0xB0..=0xB7 => self.page = byte & 7,
            0xC0 | 0xC8 => self.flipped = byte & 8 != 0,
            _ => {}
        }
        self.version += 1;
    }

    /// One byte of picture, written where the position is; the position then moves on.
    fn point(&mut self, byte: u8) {
        let at = self.page as usize * WIDTH + self.column as usize;
        if self.ram[at] != byte {
            self.ram[at] = byte;
            self.version += 1;
        }
        match self.mode {
            0 => {
                if self.column >= self.columns.1 {
                    self.column = self.columns.0;
                    self.page = if self.page >= self.pages.1 { self.pages.0 } else { self.page + 1 };
                } else {
                    self.column += 1;
                }
            }
            1 => {
                if self.page >= self.pages.1 {
                    self.page = self.pages.0;
                    self.column = if self.column >= self.columns.1 { self.columns.0 } else { self.column + 1 };
                } else {
                    self.page += 1;
                }
            }
            _ => {
                if self.column < 127 {
                    self.column += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_shows_what_a_library_sends_it() {
        let mut display = Ssd1306::new(0x3C);
        // Commands: on, mirrored both ways as libraries set it, along the rows, the whole glass.
        display.start();
        for byte in [0x00, 0xAF, 0xA1, 0xC8, 0x20, 0x00, 0x21, 0, 127, 0x22, 0, 7] {
            display.write(byte);
        }
        display.stop();
        assert!(display.on);
        // Picture: the first byte is the top left corner, its lowest bit the top point.
        display.start();
        for byte in [0x40, 0x01, 0x80] {
            display.write(byte);
        }
        display.stop();
        assert!(display.lit(0, 0));
        assert!(!display.lit(0, 1));
        assert!(display.lit(1, 7));
        assert!(!display.lit(2, 0));
        let picture = display.picture();
        assert_eq!(picture[0], 0x80);
        assert_eq!(picture[7 * 16], 0x40);
        // Inverted, every point is the other way; switched off, none is lit.
        display.start();
        display.write(0x80);
        display.write(0xA7);
        display.stop();
        assert!(!display.lit(0, 0) && display.lit(2, 0));
        display.start();
        display.write(0x80);
        display.write(0xAE);
        assert!(!display.lit(2, 0));
    }
}
