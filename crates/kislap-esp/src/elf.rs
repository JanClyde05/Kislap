//! A program as the linker leaves it: an ELF file for a 32-bit RISC-V, with where each
//! piece goes in the memory, where it begins, and the names of its functions.

use crate::cpu::{Memory, RAM_BASE, RAM_SIZE, ROM_BASE, ROM_SIZE};

/// A program, ready to be put into a chip.
#[derive(Clone, Debug, Default)]
pub struct Image {
    pub entry: u32,
    /// Each piece: where it goes, and its bytes. What it has beyond its bytes is zero.
    pub pieces: Vec<(u32, Vec<u8>)>,
    /// How far the flash and the working memory are filled.
    pub rom_end: u32,
    pub ram_end: u32,
    /// Its functions, by address: (address, size, name).
    pub functions: Vec<(u32, u32, String)>,
    /// Its other names of note, by name.
    pub objects: Vec<(String, u32)>,
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

impl Image {
    /// Reads an ELF file. Says what is wrong with it when it is not a program for this chip.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let short = || "The program file is cut short.".to_owned();
        if bytes.get(..4) != Some(b"\x7fELF") {
            return Err("This is not a compiled program (an ELF file).".to_owned());
        }
        if bytes.get(4) != Some(&1) || bytes.get(5) != Some(&1) || u16_at(bytes, 18) != Some(243) {
            return Err("The program was not compiled for a 32-bit RISC-V chip.".to_owned());
        }
        let entry = u32_at(bytes, 24).ok_or_else(short)?;
        let headers = u32_at(bytes, 28).ok_or_else(short)? as usize;
        let sections = u32_at(bytes, 32).ok_or_else(short)? as usize;
        let header_size = u16_at(bytes, 42).ok_or_else(short)? as usize;
        let header_count = u16_at(bytes, 44).ok_or_else(short)? as usize;
        let section_size = u16_at(bytes, 46).ok_or_else(short)? as usize;
        let section_count = u16_at(bytes, 48).ok_or_else(short)? as usize;
        let mut image = Image {
            entry,
            rom_end: ROM_BASE,
            ram_end: RAM_BASE,
            ..Image::default()
        };
        for index in 0..header_count {
            let at = headers + index * header_size;
            if u32_at(bytes, at).ok_or_else(short)? != 1 {
                continue;
            }
            let offset = u32_at(bytes, at + 4).ok_or_else(short)? as usize;
            let address = u32_at(bytes, at + 8).ok_or_else(short)?;
            let file_size = u32_at(bytes, at + 16).ok_or_else(short)? as usize;
            let memory_size = u32_at(bytes, at + 20).ok_or_else(short)?;
            if memory_size == 0 {
                continue;
            }
            let end = address.checked_add(memory_size).ok_or("A piece of the program runs off the end of the memory.")?;
            if address >= ROM_BASE && end <= ROM_BASE + ROM_SIZE {
                image.rom_end = image.rom_end.max(end);
            } else if address >= RAM_BASE && end <= RAM_BASE + RAM_SIZE {
                image.ram_end = image.ram_end.max(end);
            } else {
                return Err(format!("A piece of the program is at {address:#010x}, where this chip has no memory."));
            }
            let data = bytes.get(offset..offset + file_size).ok_or_else(short)?;
            if !data.is_empty() {
                image.pieces.push((address, data.to_vec()));
            }
        }
        if image.pieces.is_empty() {
            return Err("The program file has nothing to load.".to_owned());
        }
        // The names: the table of symbols, and the table of texts it points into.
        for index in 0..section_count {
            let at = sections + index * section_size;
            if u32_at(bytes, at + 4) != Some(2) {
                continue;
            }
            let (Some(offset), Some(size), Some(link)) = (u32_at(bytes, at + 16), u32_at(bytes, at + 20), u32_at(bytes, at + 24)) else {
                continue;
            };
            let names_at = sections + link as usize * section_size;
            let (Some(names_offset), Some(names_size)) = (u32_at(bytes, names_at + 16), u32_at(bytes, names_at + 20)) else {
                continue;
            };
            let Some(names) = bytes.get(names_offset as usize..(names_offset + names_size) as usize) else {
                continue;
            };
            for symbol in 0..size as usize / 16 {
                let at = offset as usize + symbol * 16;
                let (Some(name), Some(value), Some(size), Some(&info)) = (u32_at(bytes, at), u32_at(bytes, at + 4), u32_at(bytes, at + 8), bytes.get(at + 12)) else {
                    break;
                };
                let kind = info & 15;
                if kind != 1 && kind != 2 {
                    continue;
                }
                let Some(rest) = names.get(name as usize..) else {
                    continue;
                };
                let text = String::from_utf8_lossy(&rest[..rest.iter().position(|byte| *byte == 0).unwrap_or(0)]).into_owned();
                if text.is_empty() {
                    continue;
                }
                if kind == 2 {
                    image.functions.push((value, size, text));
                } else if text.starts_with("kislap_") {
                    image.objects.push((text, value));
                }
            }
        }
        image.functions.sort_by_key(|function| function.0);
        Ok(image)
    }

    /// Puts the program into a memory that is otherwise empty.
    pub fn load(&self, memory: &mut Memory) {
        memory.rom.clear();
        memory.rom.resize(((self.rom_end - ROM_BASE) as usize + 3) & !3, 0);
        memory.ram.fill(0);
        for (address, bytes) in &self.pieces {
            let rom = address.wrapping_sub(ROM_BASE) as usize;
            if let Some(room) = memory.rom.get_mut(rom..rom + bytes.len()) {
                room.copy_from_slice(bytes);
            } else if let Some(room) = memory.slice_mut(*address, bytes.len()) {
                room.copy_from_slice(bytes);
            }
        }
    }

    /// The function an address is in, with how far into it.
    pub fn function_at(&self, address: u32) -> Option<(&str, u32)> {
        let after = self.functions.partition_point(|function| function.0 <= address);
        let (start, size, name) = self.functions.get(after.checked_sub(1)?)?;
        (address - start < (*size).max(2)).then(|| (name.as_str(), address - start))
    }

    /// The address of a function, by its name.
    pub fn function(&self, name: &str) -> Option<u32> {
        self.functions.iter().find(|function| function.2 == name).map(|function| function.0)
    }
}
