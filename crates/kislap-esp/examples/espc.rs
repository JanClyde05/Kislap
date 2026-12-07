//! Compiles a sketch for Kislap's ESP32 with the compiler of the Arduino IDE:
//! `cargo run --release -p kislap-esp --example espc -- sketch-folder chip out.elf`.
//! The chip is one of esp32, esp32s2, esp32s3, esp32c3, esp32c6, esp32h2.

use kislap_esp::make::{compile, library_folders, Source};
use kislap_esp::Chip;
use std::path::Path;

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let folder = Path::new(arguments.get(1).expect("the folder of a sketch"));
    let chip = match arguments.get(2).map(String::as_str) {
        Some("esp32") => Chip::Esp32,
        Some("esp32s2") => Chip::Esp32S2,
        Some("esp32c3") => Chip::Esp32C3,
        Some("esp32c6") => Chip::Esp32C6,
        Some("esp32h2") => Chip::Esp32H2,
        _ => Chip::Esp32S3,
    };
    let out = arguments.get(3).expect("where the program goes");
    // The main file has the name of the folder, and comes first.
    let main = format!("{}.ino", folder.file_name().expect("a folder").to_string_lossy());
    let mut files: Vec<Source> = Vec::new();
    let mut names: Vec<String> = std::fs::read_dir(folder).expect("the folder").flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort_by_key(|name| (*name != main, name.clone()));
    for name in names {
        let lower = name.to_lowercase();
        if [".ino", ".h", ".hpp", ".cpp", ".c"].iter().any(|ending| lower.ends_with(ending)) {
            let text = String::from_utf8_lossy(&std::fs::read(folder.join(&name)).expect("a file")).into_owned();
            files.push(Source::new(&name, &text));
        }
    }
    let began = std::time::Instant::now();
    match compile(&files, chip, &library_folders()) {
        Ok(elf) => {
            std::fs::write(out, &elf).expect("the program written");
            eprintln!("{} bytes in {:.1} s", elf.len(), began.elapsed().as_secs_f64());
        }
        Err(said) => {
            eprintln!("{said}");
            std::process::exit(1);
        }
    }
}
