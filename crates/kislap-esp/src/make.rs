//! Makes a program of a sketch, as the Arduino IDE does: the sketch is turned into C++, the
//! libraries it names are found, and the compiler that the IDE brings for the ESP32-C3
//! compiles it all, against Kislap's own core, for the processor that Kislap runs.
//!
//! The compiler is the user's own: it comes with the "esp32" boards of the Arduino IDE.
//! Without it the sketches that come with Kislap still run, as they were compiled when
//! Kislap was built.

use crate::core_files::CORE;
use crate::library_files::LIBRARIES;
use crate::machine::Chip;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A file of a sketch: its name and its text. The first of a sketch is its main `.ino`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub text: String,
}

impl Source {
    pub fn new(name: &str, text: &str) -> Self {
        Self {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }
}

/// The compiler for the family, as the Arduino IDE installs it.
#[derive(Clone, Debug)]
pub struct Toolchain {
    pub gxx: PathBuf,
    pub gcc: PathBuf,
}

/// The compiler on this computer: the one named by `KISLAP_ESP_GCC`, or the newest the
/// Arduino IDE has installed with its "esp32" boards.
pub fn toolchain() -> Option<Toolchain> {
    let made = |gxx: PathBuf| {
        let gcc = gxx.with_file_name(gxx.file_name()?.to_str()?.replace("g++", "gcc"));
        (gxx.exists() && gcc.exists()).then_some(Toolchain { gxx, gcc })
    };
    if let Some(named) = std::env::var_os("KISLAP_ESP_GCC") {
        if let Some(found) = made(PathBuf::from(named)) {
            return Some(found);
        }
    }
    let exe = if cfg!(windows) { "riscv32-esp-elf-g++.exe" } else { "riscv32-esp-elf-g++" };
    let mut homes: Vec<PathBuf> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        homes.push(PathBuf::from(local).join("Arduino15"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        homes.push(PathBuf::from(&home).join(".arduino15"));
        homes.push(PathBuf::from(&home).join("Library/Arduino15"));
    }
    for home in homes {
        let tools = home.join("packages").join("esp32").join("tools").join("esp-rv32");
        let Ok(versions) = std::fs::read_dir(&tools) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = versions.flatten().map(|entry| entry.path()).collect();
        versions.sort();
        for version in versions.into_iter().rev() {
            if let Some(found) = made(version.join("bin").join(exe)) {
                return Some(found);
            }
        }
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).find_map(|folder| made(folder.join(exe)))
}

/// Where the libraries of the Arduino IDE are on this computer.
pub fn library_folders() -> Vec<PathBuf> {
    let mut folders = Vec::new();
    if let Some(named) = std::env::var_os("KISLAP_ARDUINO_LIBRARIES") {
        folders.extend(std::env::split_paths(&named));
    }
    for home in ["USERPROFILE", "HOME"] {
        if let Some(home) = std::env::var_os(home) {
            for documents in ["Documents", "OneDrive/Documents"] {
                folders.push(PathBuf::from(&home).join(documents).join("Arduino").join("libraries"));
            }
        }
    }
    folders.retain(|folder| folder.is_dir());
    folders.dedup();
    folders
}

fn hash(parts: &[&[u8]]) -> u64 {
    let mut value: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for byte in *part {
            value ^= u64::from(*byte);
            value = value.wrapping_mul(0x0000_0100_0000_01b3);
        }
        value ^= 0xff;
        value = value.wrapping_mul(0x0000_0100_0000_01b3);
    }
    value
}

/// A text with its comments blanked out, and the insides of its quotes too when `quotes`
/// is set: the same length and the same lines, and what is left is only code.
fn bare(text: &str, quotes: bool) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        if rest.starts_with(b"//") {
            while at < bytes.len() && bytes[at] != b'\n' {
                out[at] = b' ';
                at += 1;
            }
        } else if rest.starts_with(b"/*") {
            while at < bytes.len() && !bytes[at..].starts_with(b"*/") {
                if bytes[at] != b'\n' {
                    out[at] = b' ';
                }
                at += 1;
            }
            for _ in 0..2 {
                if at < bytes.len() {
                    out[at] = b' ';
                    at += 1;
                }
            }
        } else if let Some((inside, end)) = raw_string(bytes, at) {
            // R"mark( ... )mark": all of it is the string, its line breaks, its quotes and
            // its slashes too. A page of a web server is written so, with a script in it.
            if quotes {
                for index in inside..end {
                    if bytes[index] != b'\n' {
                        out[index] = b' ';
                    }
                }
            }
            at = end;
        } else if bytes[at] == b'"' || bytes[at] == b'\'' {
            let quote = bytes[at];
            at += 1;
            while at < bytes.len() && bytes[at] != quote && bytes[at] != b'\n' {
                if bytes[at] == b'\\' && at + 1 < bytes.len() {
                    if quotes {
                        out[at] = b' ';
                    }
                    at += 1;
                }
                if quotes {
                    out[at] = b' ';
                }
                at += 1;
            }
            at += 1;
        } else {
            at += 1;
        }
    }
    out
}

/// A raw string that begins with the quote at `at`: `R"mark(` and everything up to `)mark"`,
/// where the mark may be nothing. Returns where its insides begin, and where what follows
/// its closing mark begins (the end of the text when it is never closed).
fn raw_string(bytes: &[u8], at: usize) -> Option<(usize, usize)> {
    if bytes.get(at) != Some(&b'"') || at == 0 || bytes[at - 1] != b'R' {
        return None;
    }
    // The R may have a letter for the kind of characters before it (L, u, U, u8), and is
    // not the end of a longer name.
    let mut before = at - 1;
    if before >= 2 && &bytes[before - 2..before] == b"u8" {
        before -= 2;
    } else if before >= 1 && matches!(bytes[before - 1], b'L' | b'u' | b'U') {
        before -= 1;
    }
    if before > 0 && (bytes[before - 1].is_ascii_alphanumeric() || bytes[before - 1] == b'_') {
        return None;
    }
    let open = at + 1;
    let paren = (open..bytes.len().min(open + 17)).find(|&index| matches!(bytes[index], b'(' | b')' | b'\\' | b'"' | b' ' | b'\n'))?;
    if bytes[paren] != b'(' {
        return None;
    }
    let mut closing = Vec::with_capacity(paren - open + 2);
    closing.push(b')');
    closing.extend_from_slice(&bytes[open..paren]);
    closing.push(b'"');
    let inside = paren + 1;
    match bytes[inside..].windows(closing.len()).position(|window| window == closing.as_slice()) {
        Some(found) => Some((inside, inside + found + closing.len())),
        None => Some((inside, bytes.len())),
    }
}

/// The headers a file names: `#include <X>` and `#include "X"`.
fn includes(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        let Some(rest) = line.strip_prefix('#') else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix("include") else {
            continue;
        };
        let rest = rest.trim_start();
        let close = match rest.chars().next() {
            Some('<') => '>',
            Some('"') => '"',
            _ => continue,
        };
        if let Some(end) = rest[1..].find(close) {
            found.push(rest[1..1 + end].to_owned());
        }
    }
    found
}

/// The functions a sketch defines at its top level, as lines that announce them: a sketch
/// may use a function before the place it is written, which C++ itself does not allow.
/// Returns where the first of them is, and the announcements.
fn prototypes(text: &str) -> (usize, String) {
    let code = bare(text, true);
    let plain = bare(text, false);
    let mut depth = 0i32;
    let mut start = 0usize;
    let mut first: Option<usize> = None;
    let mut made = String::new();
    let mut at = 0usize;
    // A line that begins with # is for the preprocessor: it is no part of a statement.
    let mut line_start = true;
    while at < code.len() {
        let byte = code[at];
        if line_start && byte == b'#' {
            while at < code.len() && code[at] != b'\n' {
                // A line that ends with a backslash goes on.
                if code[at] == b'\\' && code.get(at + 1) == Some(&b'\n') {
                    at += 1;
                }
                at += 1;
            }
            start = at;
            continue;
        }
        if byte == b'\n' {
            line_start = true;
        } else if !byte.is_ascii_whitespace() {
            line_start = false;
        }
        match byte {
            b'{' => {
                if depth == 0 {
                    let head = String::from_utf8_lossy(&code[start..at]).into_owned();
                    let flat: String = head.split_whitespace().collect::<Vec<_>>().join(" ");
                    if is_function(&flat) {
                        first.get_or_insert(start + head.len() - head.trim_start().len());
                        // The words as they are written, with only the comments out.
                        let written: String = String::from_utf8_lossy(&plain[start..at]).split_whitespace().collect::<Vec<_>>().join(" ");
                        made.push_str(&written);
                        made.push_str(";\n");
                    }
                }
                depth += 1;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    start = at + 1;
                }
            }
            b';' if depth == 0 => start = at + 1,
            _ => {}
        }
        at += 1;
    }
    (first.unwrap_or(text.len()), made)
}

/// Whether what stands before an opening brace is the head of a function that can be
/// announced: a type, a name, and what it takes in brackets.
fn is_function(head: &str) -> bool {
    let Some(open) = head.find('(') else {
        return false;
    };
    if !head.ends_with(')') && !head.ends_with("const") && !head.ends_with("noexcept") {
        return false;
    }
    let before = head[..open].trim();
    let words: Vec<&str> = before.split(' ').collect();
    if words.len() < 2 {
        return false;
    }
    let name = words[words.len() - 1].trim_start_matches(['*', '&']);
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || name.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    let skip = ["struct", "class", "enum", "union", "namespace", "typedef", "template", "using", "if", "else", "for", "while", "switch", "do", "return", "operator", "static", "inline", "constexpr", "extern"];
    if words.iter().any(|word| skip.contains(word)) || before.contains('=') || before.contains("::") || before.contains('<') {
        return false;
    }
    // One that gives some of what it takes a value of its own can only be written once.
    !head[open..].contains('=')
}

/// The sketch as one C++ file: its `.ino` files one after another, `Arduino.h` in front,
/// and its functions announced before the first of them.
fn sketch_cpp(files: &[Source]) -> String {
    let mut joined = String::new();
    for file in files.iter().filter(|file| file.name.to_lowercase().ends_with(".ino")) {
        joined.push_str(&format!("#line 1 \"{}\"\n", file.name));
        joined.push_str(&file.text);
        if !file.text.ends_with('\n') {
            joined.push('\n');
        }
    }
    let (first, made) = prototypes(&joined);
    // The line the first function is on, to set the count of lines right again after
    // what is put in before it.
    let mut name = files.first().map_or("sketch.ino", |file| file.name.as_str()).to_owned();
    let mut line = 1usize;
    for text in joined[..first].lines() {
        match text.strip_prefix("#line 1 \"") {
            Some(rest) => {
                name = rest.trim_end_matches('"').to_owned();
                line = 1;
            }
            None => line += 1,
        }
    }
    if !joined[..first].ends_with('\n') && first > 0 {
        line = line.saturating_sub(1);
    }
    let mut out = String::from("#include <Arduino.h>\n");
    out.push_str(&joined[..first]);
    if !joined[..first].ends_with('\n') && first > 0 {
        out.push('\n');
    }
    out.push_str(&made);
    out.push_str(&format!("#line {line} \"{name}\"\n"));
    out.push_str(&joined[first..]);
    out
}

/// A library of the Arduino IDE: the folders its headers are in, and what is compiled.
#[derive(Clone, Debug)]
struct Library {
    name: String,
    folders: Vec<PathBuf>,
    sources: Vec<PathBuf>,
}

fn is_source(path: &Path) -> bool {
    matches!(path.extension().and_then(|extension| extension.to_str()), Some("c" | "cpp" | "cc" | "S"))
}

fn files_of(folder: &Path, deep: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name();
            if deep && !name.to_string_lossy().starts_with('.') {
                files_of(&path, true, out);
            }
        } else {
            out.push(path);
        }
    }
}

/// Reads a library folder: the new layout has its code under `src`, the old one beside its
/// examples with a folder `utility`.
fn library(folder: &Path) -> Option<Library> {
    let name = folder.file_name()?.to_string_lossy().into_owned();
    let properties = std::fs::read_to_string(folder.join("library.properties")).unwrap_or_default();
    // One that says it is for other chips only is not for this one.
    if let Some(line) = properties.lines().find(|line| line.starts_with("architectures=")) {
        let made_for = &line["architectures=".len()..];
        if !made_for.split(',').any(|one| matches!(one.trim(), "*" | "esp32" | "")) {
            return None;
        }
    }
    let mut all = Vec::new();
    let folders = if folder.join("src").is_dir() {
        files_of(&folder.join("src"), true, &mut all);
        vec![folder.join("src")]
    } else {
        files_of(folder, false, &mut all);
        let mut folders = vec![folder.to_path_buf()];
        if folder.join("utility").is_dir() {
            files_of(&folder.join("utility"), false, &mut all);
            folders.push(folder.join("utility"));
        }
        folders
    };
    all.sort();
    Some(Library {
        name,
        folders,
        sources: all.into_iter().filter(|path| is_source(path)).collect(),
    })
}

/// The folders of the libraries in a place where libraries are kept, in the order of their
/// names.
fn library_folders_in(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect();
    folders.sort();
    folders
}

/// The headers a library offers at its top: what a sketch can name.
fn headers_of(folder: &Path) -> Vec<String> {
    let top = if folder.join("src").is_dir() { folder.join("src") } else { folder.to_path_buf() };
    let Ok(entries) = std::fs::read_dir(&top) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| name.ends_with(".h") || name.ends_with(".hpp")).collect();
    names.sort();
    names
}

/// A name as it is compared: small letters, and no difference between a space, a hyphen
/// and an underscore.
fn plain_name(name: &str) -> String {
    name.to_lowercase().replace(['-', ' '], "_")
}

/// The headers a library is known by: those that have its name, or the beginning of it
/// (`Adafruit_GFX.h` of `Adafruit_GFX_Library`). All of them, where none has.
fn main_headers(folder: &Path) -> Vec<String> {
    let folder_name = folder.file_name().map(|name| plain_name(&name.to_string_lossy())).unwrap_or_default();
    let all = headers_of(folder);
    let named: Vec<String> = all
        .iter()
        .filter(|name| {
            let stem = plain_name(name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem));
            stem.len() >= 4 && folder_name.starts_with(&stem)
        })
        .cloned()
        .collect();
    if named.is_empty() {
        all
    } else {
        named
    }
}

/// The libraries a sketch needs: those that have a header the sketch names, and those
/// that these name in turn. `own` is where the libraries that come with Kislap are: one
/// of them stands back when the Arduino IDE has that library itself (`roots`), since that
/// is the one the real board will be given.
fn libraries_for(files: &[Source], own: Option<&Path>, roots: &[PathBuf]) -> Vec<Library> {
    let theirs: Vec<PathBuf> = roots.iter().flat_map(|root| library_folders_in(root)).collect();
    let their_headers: BTreeSet<String> = theirs.iter().flat_map(|folder| headers_of(folder)).collect();
    let ours: Vec<PathBuf> = own
        .map(library_folders_in)
        .unwrap_or_default()
        .into_iter()
        .filter(|folder| !main_headers(folder).iter().any(|header| their_headers.contains(header)))
        .collect();
    // Every header a library offers at its top, to the folder of the library. A library
    // whose folder has the name of the header is the one meant when several offer it.
    let mut offers: BTreeMap<String, PathBuf> = BTreeMap::new();
    for folder in ours.iter().chain(&theirs) {
        let folder_name = folder.file_name().map(|name| plain_name(&name.to_string_lossy())).unwrap_or_default();
        for name in headers_of(folder) {
            let stem = plain_name(name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem));
            if !offers.contains_key(&name) || stem == folder_name {
                offers.insert(name, folder.clone());
            }
        }
    }
    let own_files: BTreeSet<&str> = files.iter().map(|file| file.name.as_str()).chain(CORE.iter().map(|(name, _)| *name)).collect();
    let mut wanted: VecDeque<String> = files.iter().flat_map(|file| includes(&file.text)).collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut taken: Vec<Library> = Vec::new();
    while let Some(header) = wanted.pop_front() {
        if !seen.insert(header.clone()) || own_files.contains(header.as_str()) {
            continue;
        }
        let Some(folder) = offers.get(&header) else {
            continue;
        };
        if taken.iter().any(|library| library.folders[0].starts_with(folder)) {
            continue;
        }
        let Some(found) = library(folder) else {
            continue;
        };
        let mut texts = Vec::new();
        for folder in &found.folders {
            files_of(folder, folder.ends_with("src"), &mut texts);
        }
        // What a file of the library names and the library has itself is not looked for
        // elsewhere: another library may have a file of the same name.
        let has: BTreeSet<String> = texts.iter().filter_map(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned()).collect();
        for path in texts {
            if let Ok(text) = std::fs::read_to_string(&path) {
                wanted.extend(includes(&text).into_iter().filter(|name| !has.contains(name)));
            }
        }
        taken.push(found);
    }
    taken
}

fn run(command: &mut Command) -> Result<(), String> {
    #[cfg(windows)]
    {
        // No console window flashes up behind the application.
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let done = command.output().map_err(|error| format!("The compiler could not be started: {error}"))?;
    if done.status.success() {
        Ok(())
    } else {
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        Err(if said.trim().is_empty() { String::from_utf8_lossy(&done.stdout).into_owned() } else { said })
    }
}

/// What every file is compiled with.
fn flags(chip: Chip) -> Vec<String> {
    let number = Chip::ALL.iter().position(|one| *one == chip).unwrap_or(2);
    // The order of `sdkconfig.h`: the ESP32, S2, S3, C3, C6, H2.
    [
        "-march=rv32imafc_zicsr_zifencei",
        "-mabi=ilp32f",
        "-O2",
        "-ffunction-sections",
        "-fdata-sections",
        "-fno-common",
        "-w",
        // What the Arduino IDE says of itself to every file, before any header is read:
        // libraries ask for these to know which headers to take.
        "-DARDUINO=10812",
        "-DARDUINO_ARCH_ESP32",
        "-DESP32=ESP32",
        "-DARDUINO_USB_CDC_ON_BOOT=1",
        "-DARDUINO_USB_MODE=1",
        "-DARDUINO_RUNNING_CORE=0",
        "-DARDUINO_EVENT_RUNNING_CORE=0",
    ]
    .iter()
    .map(|flag| (*flag).to_owned())
    .chain([format!("-DKISLAP_CHIP={number}")])
    .collect()
}

/// Compiles one file to an object, unless the same file was compiled the same way before.
/// Returns where the object is.
fn object(tools: &Toolchain, source: &Path, text: &[u8], arguments: &[String], cache: &Path, uses: &[u8]) -> Result<PathBuf, String> {
    let joined = arguments.join("\u{1}");
    let key = hash(&[source.to_string_lossy().as_bytes(), text, joined.as_bytes(), uses]);
    let out = cache.join(format!("{key:016x}.o"));
    if out.exists() {
        return Ok(out);
    }
    let cpp = !matches!(source.extension().and_then(|extension| extension.to_str()), Some("c" | "S"));
    let mut command = Command::new(if cpp { &tools.gxx } else { &tools.gcc });
    command.args(arguments);
    if cpp {
        command.args(["-std=gnu++2b", "-fno-exceptions", "-fno-rtti", "-fno-threadsafe-statics"]);
    } else if source.extension().is_some_and(|extension| extension == "c") {
        command.arg("-std=gnu17");
    }
    let partial = cache.join(format!("{key:016x}.part.o"));
    command.arg("-c").arg(source).arg("-o").arg(&partial);
    run(&mut command)?;
    std::fs::rename(&partial, &out).map_err(|error| error.to_string())?;
    Ok(out)
}

/// Puts Kislap's core where the compiler can read it. Returns its folder, and a number
/// that changes when the core does.
fn core_folder(work: &Path) -> Result<(PathBuf, u64), String> {
    let parts: Vec<&[u8]> = CORE.iter().flat_map(|(name, text)| [name.as_bytes(), text.as_bytes()]).collect();
    let version = hash(&parts);
    let folder = work.join(format!("core-{version:016x}"));
    let done = folder.join("complete");
    if !done.exists() {
        for (name, text) in CORE {
            let path = folder.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            std::fs::write(&path, text).map_err(|error| error.to_string())?;
        }
        std::fs::write(&done, "").map_err(|error| error.to_string())?;
    }
    Ok((folder, version))
}

/// Puts the libraries that come with Kislap where the compiler can read them, each in a
/// folder of its own as the Arduino IDE keeps them. Returns the folder they are in.
fn own_libraries(work: &Path) -> Result<PathBuf, String> {
    let parts: Vec<&[u8]> = LIBRARIES.iter().flat_map(|(name, text)| [name.as_bytes(), text.as_bytes()]).collect();
    let folder = work.join(format!("libraries-{:016x}", hash(&parts)));
    let done = folder.join("complete");
    if !done.exists() {
        for (name, text) in LIBRARIES {
            let path = folder.join(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            std::fs::write(&path, text).map_err(|error| error.to_string())?;
        }
        std::fs::write(&done, "").map_err(|error| error.to_string())?;
    }
    Ok(folder)
}

/// The libraries that come with Kislap, by the names of their folders.
pub fn own_library_names() -> Vec<&'static str> {
    let mut names: Vec<&str> = LIBRARIES.iter().filter_map(|(name, _)| name.split('/').next()).collect();
    names.dedup();
    names
}

/// Compiles many files at once, a few at a time. Returns the objects in the order given.
fn objects(tools: &Toolchain, sources: &[(PathBuf, Vec<String>)], cache: &Path, uses: &[u8]) -> Result<Vec<PathBuf>, String> {
    let workers = std::thread::available_parallelism().map_or(2, |count| count.get().clamp(1, 6));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<Result<PathBuf, String>>>> = sources.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..workers.min(sources.len().max(1)) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((path, arguments)) = sources.get(index) else {
                    break;
                };
                let made = match std::fs::read(path) {
                    Ok(text) => object(tools, path, &text, arguments, cache, uses),
                    Err(error) => Err(format!("{}: {error}", path.display())),
                };
                if let Ok(mut slot) = results[index].lock() {
                    *slot = Some(made);
                }
            });
        }
    });
    results.into_iter().map(|slot| slot.into_inner().ok().flatten().unwrap_or_else(|| Err("A file was not compiled.".to_owned()))).collect()
}

/// What the compiler said, with the folders Kislap works in taken out: the user knows the
/// files by their names.
fn tidy(said: &str, folders: &[&Path]) -> String {
    let mut text = said.replace("\r\n", "\n");
    for folder in folders {
        let name = folder.display().to_string();
        for form in [format!("{name}\\"), format!("{name}/"), format!("{}/", name.replace('\\', "/"))] {
            text = text.replace(&form, "");
        }
    }
    let lines: Vec<&str> = text.lines().filter(|line| !line.contains("collect2") && !line.trim().is_empty()).collect();
    lines.join("\n")
}

/// Compiles a sketch for a chip of the family. Returns the program, as an ELF file, or
/// what the compiler said was wrong. It takes some seconds, and the first time a minute:
/// call it from a thread of its own.
pub fn compile(files: &[Source], chip: Chip, library_roots: &[PathBuf]) -> Result<Vec<u8>, String> {
    let tools = toolchain().ok_or(
        "The compiler for the ESP32 was not found on this computer. It comes with the Arduino IDE (which is free): \
         in its Boards Manager, install \"esp32 by Espressif Systems\". Until then, use one of the sketches that come with Kislap.",
    )?;
    if !files.iter().any(|file| file.name.to_lowercase().ends_with(".ino")) {
        return Err("The sketch has no .ino file.".to_owned());
    }
    let work = std::env::temp_dir().join("kislap-esp");
    let cache = work.join("objects");
    let sketch = work.join("sketch");
    let _ = std::fs::remove_dir_all(&sketch);
    std::fs::create_dir_all(&cache).map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&sketch).map_err(|error| error.to_string())?;
    let (core, version) = core_folder(&work)?;
    let uses = version.to_le_bytes();

    // The files of the sketch, as they are, and the one made of its .ino files.
    let mut own_sources: Vec<PathBuf> = Vec::new();
    for file in files {
        let safe: String = file.name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' }).collect();
        let path = sketch.join(&safe);
        std::fs::write(&path, &file.text).map_err(|error| error.to_string())?;
        if is_source(&path) {
            own_sources.push(path);
        }
    }
    let main = sketch.join("sketch.ino.cpp");
    std::fs::write(&main, sketch_cpp(files)).map_err(|error| error.to_string())?;
    own_sources.insert(0, main);

    // The libraries that come with Kislap, and those of the Arduino IDE: where it has one
    // of them itself, that one is taken.
    let own = own_libraries(&work)?;
    let libraries = libraries_for(files, Some(&own), library_roots);
    let mut common = flags(chip);
    common.push(format!("-I{}", core.display()));
    common.push(format!("-I{}", sketch.display()));
    for library in &libraries {
        for folder in &library.folders {
            common.push(format!("-I{}", folder.display()));
        }
    }

    // The core is the same for every sketch: it is compiled once and kept.
    let core_arguments: Vec<String> = flags(Chip::Esp32S3).into_iter().chain([format!("-I{}", core.display())]).collect();
    let mut jobs: Vec<(PathBuf, Vec<String>)> = CORE
        .iter()
        .map(|(name, _)| core.join(name))
        .filter(|path| is_source(path))
        .map(|path| (path, core_arguments.clone()))
        .collect();
    let core_count = jobs.len();
    for library in &libraries {
        jobs.extend(library.sources.iter().map(|path| (path.clone(), common.clone())));
    }
    let library_end = jobs.len();
    jobs.extend(own_sources.iter().map(|path| (path.clone(), common.clone())));
    let folders: Vec<&Path> = vec![&sketch, &core, &own];
    let made = objects(&tools, &jobs, &cache, &uses).map_err(|said| tidy(&said, &folders))?;
    let _ = (core_count, library_end);

    let out = sketch.join("sketch.elf");
    let mut link = Command::new(&tools.gxx);
    link.args(["-march=rv32imafc_zicsr_zifencei", "-mabi=ilp32f", "-nostartfiles", "-Wl,--gc-sections", "-Wl,--strip-debug", "-Wl,--no-warn-rwx-segments"]);
    link.arg(format!("-Wl,-T,{}", core.join("kislap.ld").display()));
    link.args(&made);
    link.args(["-lm", "-o"]).arg(&out);
    run(&mut link).map_err(|said| {
        let said = tidy(&said, &folders);
        if said.contains("undefined reference") {
            let missing: BTreeSet<&str> = said.lines().filter_map(|line| line.split("undefined reference to `").nth(1)).filter_map(|rest| rest.split('\'').next()).collect();
            let names: Vec<&str> = missing.into_iter().take(12).collect();
            format!(
                "The sketch uses something that Kislap's ESP32 does not have yet, or a library that was not found:\n  {}\n\n{}",
                names.join("\n  "),
                libraries.iter().map(|library| format!("library used: {}", library.name)).collect::<Vec<_>>().join("\n")
            )
        } else {
            said
        }
    })?;
    std::fs::read(&out).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_functions_of_a_sketch_are_announced_before_the_first() {
        let text = "#include <Wire.h>\nconst int led = 2;\n// void notThis() {\nvoid setup() {\n  blink(3);\n}\nstruct Pair { int a; };\nint blink(int times) {\n  return times;\n}\nstatic void hidden() {}\nvoid loop() { if (led) { } }\nbool late(const char *text = \"x\") { return text; }\n";
        let (first, made) = prototypes(text);
        assert_eq!(&text[first..first + 12], "void setup()");
        assert_eq!(made, "void setup();\nint blink(int times);\nvoid loop();\n");
        let cpp = sketch_cpp(&[Source::new("a.ino", text)]);
        assert!(cpp.starts_with("#include <Arduino.h>\n#line 1 \"a.ino\"\n#include <Wire.h>"), "{cpp}");
        assert!(cpp.contains("void loop();\n#line 4 \"a.ino\"\nvoid setup() {"), "{cpp}");
    }

    #[test]
    fn what_is_inside_a_raw_string_is_no_code_of_the_sketch() {
        // A page with a script in it: its functions are JavaScript, its slashes an address,
        // and a line of it may begin as a line for the preprocessor does.
        let text = "const char PAGE[] = R\"PAGE(<script>\n  function show(id) { return id; }\n  // a remark\n  var at = 'ws://' + location.hostname;\n#line\n</script>)PAGE\";\nconst char *plain = u8R\"(a \"quoted\" word)\";\nvoid setup() {\n  helper();\n}\nvoid helper() {}\nvoid loop() {}\n";
        let (first, made) = prototypes(text);
        assert_eq!(&text[first..first + 12], "void setup()");
        assert_eq!(made, "void setup();\nvoid helper();\nvoid loop();\n");
        // The page is as it was written, to the letter, and nothing was put into it.
        let cpp = sketch_cpp(&[Source::new("a.ino", text)]);
        assert!(cpp.contains("R\"PAGE(<script>\n  function show(id) { return id; }\n  // a remark\n  var at = 'ws://' + location.hostname;\n#line\n</script>)PAGE\";"), "{cpp}");
        assert!(cpp.contains("void loop();\n#line 8 \"a.ino\"\nvoid setup() {"), "{cpp}");
        // Where one begins and ends; a name that ends in R is not the beginning of one,
        // and one that is never closed runs to the end.
        assert_eq!(raw_string(b"R\"(x)\"", 1), Some((3, 6)));
        assert_eq!(raw_string(b"R\"ab(x)ab\" y", 1), Some((5, 10)));
        assert_eq!(raw_string(b"FOOR\"(x)\"", 4), None);
        assert_eq!(raw_string(b"\"(x)\"", 0), None);
        assert_eq!(raw_string(b"R\"(x", 1), Some((3, 4)));
    }

    #[test]
    fn a_library_that_comes_with_kislap_is_found_and_one_of_the_arduino_ide_goes_before_it() {
        assert_eq!(own_library_names(), ["Adafruit_BusIO", "Adafruit_GFX_Library", "Adafruit_SSD1306", "LoRa", "NRFLite", "PubSubClient", "WebSockets"]);
        let work = std::env::temp_dir().join(format!("kislap-esp-test-{}", std::process::id()));
        let own = own_libraries(&work).expect("the libraries written out");
        let sketch = [Source::new("a.ino", "#include <WiFi.h>\n#include <PubSubClient.h>\nvoid setup() {}\nvoid loop() {}\n")];
        let found = libraries_for(&sketch, Some(&own), &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "PubSubClient");
        assert!(found[0].folders[0].starts_with(&own));
        assert_eq!(found[0].sources.len(), 1);
        // The licence it comes under is written out with it.
        assert!(std::fs::read_to_string(own.join("PubSubClient").join("LICENSE.txt")).is_ok_and(|text| text.contains("Nicholas O'Leary")));
        // The Arduino IDE has one of the same name: that one is taken, as it is the one
        // that will be on the real board.
        let theirs = work.join("arduino");
        std::fs::create_dir_all(theirs.join("PubSubClient").join("src")).unwrap();
        std::fs::write(theirs.join("PubSubClient").join("src").join("PubSubClient.h"), "// theirs\n").unwrap();
        let found = libraries_for(&sketch, Some(&own), &[theirs.clone()]);
        assert_eq!(found.len(), 1);
        assert!(found[0].folders[0].starts_with(&theirs));

        // The display: three libraries, each found through the one before. One of them
        // is known by the beginning of its name, one has a file that others have too.
        let sketch = [Source::new("b.ino", "#include <Adafruit_GFX.h>\n#include <Adafruit_SSD1306.h>\nvoid setup() {}\nvoid loop() {}\n")];
        let names = |found: &[Library]| {
            let mut names: Vec<String> = found.iter().map(|library| library.name.clone()).collect();
            names.sort();
            names
        };
        let found = libraries_for(&sketch, Some(&own), &[]);
        assert_eq!(names(&found), ["Adafruit_BusIO", "Adafruit_GFX_Library", "Adafruit_SSD1306"]);
        assert!(found.iter().all(|library| library.folders[0].starts_with(&own)));
        // The Arduino IDE has the display's own library, in a folder named otherwise and
        // with a file that the one of Kislap has too: its one is taken whole, and the
        // one of Kislap not at all.
        let display = theirs.join("Adafruit SSD1306");
        std::fs::create_dir_all(&display).unwrap();
        std::fs::write(display.join("Adafruit_SSD1306.h"), "#include \"splash.h\"\n#include <Adafruit_GFX.h>\n").unwrap();
        std::fs::write(display.join("Adafruit_SSD1306.cpp"), "#include \"Adafruit_SSD1306.h\"\n").unwrap();
        std::fs::write(display.join("splash.h"), "// theirs\n").unwrap();
        let found = libraries_for(&sketch, Some(&own), &[theirs.clone()]);
        assert_eq!(names(&found), ["Adafruit SSD1306", "Adafruit_BusIO", "Adafruit_GFX_Library"]);
        let of = |name: &str| found.iter().find(|library| library.name == name).map(|library| library.folders[0].clone()).unwrap();
        assert!(of("Adafruit SSD1306").starts_with(&theirs));
        assert!(of("Adafruit_GFX_Library").starts_with(&own) && of("Adafruit_BusIO").starts_with(&own));

        // The two libraries for the radios on the four-wire bus, each with its licence.
        let sketch = [Source::new("c.ino", "#include <SPI.h>\n#include <LoRa.h>\n#include <NRFLite.h>\nvoid setup() {}\nvoid loop() {}\n")];
        let found = libraries_for(&sketch, Some(&own), &[]);
        assert_eq!(names(&found), ["LoRa", "NRFLite"]);
        assert!(std::fs::read_to_string(own.join("LoRa").join("LICENSE")).is_ok_and(|text| text.contains("Sandeep Mistry")));
        assert!(std::fs::read_to_string(own.join("NRFLite").join("LICENSE.md")).is_ok_and(|text| text.contains("Dave Parson")));
        let _ = std::fs::remove_dir_all(&work);
    }

    #[test]
    fn the_headers_a_file_names_are_found() {
        assert_eq!(includes("#include <Wire.h>\n  # include \"board.h\" // mine\nint include;\n"), ["Wire.h", "board.h"]);
    }
}
