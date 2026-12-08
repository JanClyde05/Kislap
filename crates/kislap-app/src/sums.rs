//! The sums of Kislap, worked again by the machine.
//!
//! A sheet of working says `I = {3.9 V|220 Ω} = 17.7 mA`. Whoever wrote that line worked it
//! out once and typed the result, and a slip of a finger there is taught to everybody who
//! watches the lesson. This reads such a line as the board draws it (`mathfmt`: a fraction
//! in braces, a root, a power), works out every side of an `=` that is all numbers, and
//! says where two sides do not agree.
//!
//! It is held against every line of working there is: the sheets of the worked problems,
//! the workings and the formulas of the lessons, the solutions of the practice problems
//! and the sums of the applications. A side with a letter in it (`I = {V|R}`) is a formula
//! and is left alone; so is a line that is words. What it cannot read it does not judge,
//! and the test at the foot says how many lines it read and how many sums it worked, so
//! that a check that has quietly stopped checking is seen.
//!
//! A result is held to what was written: `17.7 mA` is right for anything from 17.6 to
//! 17.8, since a sum made of rounded figures may come out one step of the last digit away.

/// A figure of a line: how much it is in the unit without a prefix, how much stands
/// written, the unit it is in, and how fine it was written.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Amount {
    /// The value, in the unit without its prefix: `17.7 mA` is 0.0177.
    pub si: f64,
    /// The number as it stands: 17.7.
    pub written: f64,
    /// One step of its last digit, in the unit without its prefix; and as it stands.
    pub step: f64,
    pub step_written: f64,
    /// The unit without its prefix, where it is a single figure and has one.
    pub unit: Option<&'static str>,
    /// A single figure, as against something that was worked out.
    pub plain: bool,
    /// Whether any of its figures carries a unit.
    pub units: bool,
}

/// The units a figure may stand in, with how much one of each is. A prefix goes before
/// those that take one: `mA`, `kΩ`, `µF`.
const UNITS: &[(&str, f64, &str, bool)] = &[
    ("V", 1.0, "V", true),
    ("A", 1.0, "A", true),
    ("Ω", 1.0, "Ω", true),
    ("W", 1.0, "W", true),
    ("Hz", 1.0, "Hz", true),
    ("F", 1.0, "F", true),
    ("H", 1.0, "H", true),
    ("s", 1.0, "s", true),
    ("m", 1.0, "m", true),
    ("g", 1.0, "g", true),
    ("J", 1.0, "J", true),
    ("S", 1.0, "S", true),
    ("Wh", 1.0, "Wh", true),
    ("Ah", 1.0, "Ah", true),
    ("bit", 1.0, "bit", true),
    ("bit/s", 1.0, "bit/s", true),
    ("B", 1.0, "B", true),
    ("K", 1.0, "K", false),
    ("°C", 1.0, "°C", false),
    ("°", 1.0, "°", false),
    ("%", 0.01, "%", false),
    ("dB", 1.0, "dB", false),
    ("dBm", 1.0, "dBm", false),
    ("dBW", 1.0, "dBW", false),
    ("dBi", 1.0, "dBi", false),
    ("dBd", 1.0, "dBd", false),
    // Hours stay hours: a battery of so many ampere-hours lasts so many hours.
    ("min", 1.0, "min", false),
    ("h", 1.0, "h", false),
    ("cm", 0.01, "m", false),
    ("m/s", 1.0, "m/s", false),
    ("km/s", 1000.0, "m/s", false),
    ("km/h", 1.0 / 3.6, "m/s", false),
    ("knots", 0.514_444, "m/s", false),
    ("NM", 1852.0, "m", false),
    ("ft", 0.3048, "m", false),
    ("rpm", 1.0, "rpm", false),
    ("lux", 1.0, "lux", false),
    ("turns", 1.0, "turns", false),
    ("V/m", 1.0, "V/m", true),
    ("W/m²", 1.0, "W/m²", true),
    ("m²", 1.0, "m²", false),
    ("V/µs", 1e6, "V/s", false),
    ("mV/°C", 1e-3, "V/°C", false),
    ("°C/W", 1.0, "°C/W", false),
];

const PREFIXES: &[(char, f64)] = &[('p', 1e-12), ('n', 1e-9), ('µ', 1e-6), ('u', 1e-6), ('m', 1e-3), ('k', 1e3), ('M', 1e6), ('G', 1e9), ('T', 1e12)];

/// What a unit is worth, and what it is without its prefix.
fn unit(name: &str) -> Option<(f64, &'static str)> {
    if let Some((_, worth, base, _)) = UNITS.iter().find(|(known, ..)| *known == name) {
        return Some((*worth, base));
    }
    let mut letters = name.chars();
    let first = letters.next()?;
    let rest = letters.as_str();
    let (_, times) = PREFIXES.iter().find(|(prefix, _)| *prefix == first)?;
    let (_, worth, base, _) = UNITS.iter().find(|(known, _, _, prefixed)| *known == rest && *prefixed)?;
    Some((times * worth, base))
}

/// Reads one side of a sum.
struct Reader {
    letters: Vec<char>,
    at: usize,
    /// Whether a figure with a unit has been read.
    units: bool,
}

impl Reader {
    fn new(text: &str) -> Self {
        Self {
            letters: text.trim().chars().collect(),
            at: 0,
            units: false,
        }
    }

    fn peek(&self) -> Option<char> {
        self.letters.get(self.at).copied()
    }

    fn spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn done(&mut self) -> bool {
        self.spaces();
        self.at == self.letters.len()
    }

    fn take(&mut self, letter: char) -> bool {
        self.spaces();
        if self.peek() == Some(letter) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn word(&mut self, word: &str) -> bool {
        self.spaces();
        let letters: Vec<char> = word.chars().collect();
        let ends = self.at + letters.len();
        // A word ends where it ends: "log" is not the beginning of "logic".
        if self.letters.get(self.at..ends) == Some(&letters[..]) && !self.letters.get(ends).is_some_and(|next| next.is_alphabetic()) {
            self.at = ends;
            true
        } else {
            false
        }
    }

    /// A number as it is written: its value, and how many figures stand after the point.
    /// Thousands may be set apart by a space: `10 000`.
    fn number(&mut self) -> Option<(f64, usize)> {
        self.spaces();
        let from = self.at;
        let mut text = String::new();
        let mut after_point = None;
        while let Some(letter) = self.peek() {
            if letter.is_ascii_digit() {
                text.push(letter);
                if let Some(count) = after_point.as_mut() {
                    *count += 1;
                }
            } else if letter == '.' && after_point.is_none() && self.letters.get(self.at + 1).is_some_and(char::is_ascii_digit) {
                text.push(letter);
                after_point = Some(0);
            } else if letter == ' ' && after_point.is_none() && !text.is_empty() && self.group_follows() {
                // The space before three more figures: it is the same number.
            } else {
                break;
            }
            self.at += 1;
        }
        if text.is_empty() {
            self.at = from;
            return None;
        }
        Some((text.parse().ok()?, after_point.unwrap_or(0)))
    }

    /// Whether a space is followed by exactly three figures and then by no fourth.
    fn group_follows(&self) -> bool {
        let digit = |offset: usize| self.letters.get(self.at + offset).is_some_and(char::is_ascii_digit);
        digit(1) && digit(2) && digit(3) && !digit(4) && self.letters.get(self.at + 4) != Some(&'.')
    }

    /// The unit that follows a number, if one does: how much one of it is, and what it
    /// is without its prefix. A word that is no unit is no figure at all.
    fn unit(&mut self) -> Result<Option<(f64, &'static str)>, ()> {
        let from = self.at;
        if self.peek() == Some(' ') {
            self.at += 1;
        }
        let begins = |letter: char| letter.is_alphabetic() || matches!(letter, '°' | '%' | 'Ω' | 'µ');
        if !self.peek().is_some_and(begins) || self.peek() == Some('π') {
            self.at = from;
            return Ok(None);
        }
        let mut name = String::new();
        while let Some(letter) = self.peek().filter(|letter| letter.is_alphanumeric() || matches!(letter, '°' | '%' | 'Ω' | 'µ' | '/' | '²')) {
            name.push(letter);
            self.at += 1;
        }
        // A stroke at the end belongs to what follows: "12 V / 2200 Ω" is never written so,
        // but "9 V/" would be half a unit.
        match unit(&name) {
            Some(found) => {
                self.units = true;
                Ok(Some(found))
            }
            // Functions follow a number without a sign between: "10 log(50)".
            None if matches!(name.as_str(), "log" | "ln" | "exp" | "sin" | "cos" | "tan") => {
                self.at = from;
                Ok(None)
            }
            None => Err(()),
        }
    }

    /// Things added and taken away.
    fn sum(&mut self) -> Option<f64> {
        let mut total = self.product()?;
        loop {
            if self.take('+') {
                total += self.product()?;
            } else if self.take('−') || self.take('-') {
                total -= self.product()?;
            } else {
                return Some(total);
            }
        }
    }

    /// Things multiplied, divided, and put side by side as two resistors are.
    fn product(&mut self) -> Option<f64> {
        let mut total = self.signed()?;
        loop {
            if self.take('×') || self.take('·') {
                total *= self.signed()?;
            } else if self.take('/') || self.take('÷') {
                total /= self.signed()?;
            } else if self.take('∥') {
                let other = self.signed()?;
                total = total * other / (total + other);
            } else {
                return Some(total);
            }
        }
    }

    fn signed(&mut self) -> Option<f64> {
        if self.take('−') || self.take('-') {
            return Some(-self.signed()?);
        }
        if self.take('+') {
            return self.signed();
        }
        self.power()
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.single()?;
        if self.take('^') {
            let power = if self.take('{') {
                let inner = self.sum()?;
                if !self.take('}') {
                    return None;
                }
                inner
            } else if self.take('−') || self.take('-') {
                -self.number()?.0
            } else {
                self.number()?.0
            };
            return Some(base.powf(power));
        }
        if self.take('²') {
            return Some(base * base);
        }
        Some(base)
    }

    /// One thing: a figure, something in brackets, a fraction, a root, a function of
    /// something.
    fn single(&mut self) -> Option<f64> {
        self.spaces();
        if self.take('(') {
            let inner = self.sum()?;
            if !self.take(')') {
                return None;
            }
            return Some(inner);
        }
        if self.take('{') {
            let above = self.sum()?;
            if self.take('}') {
                // Braces with no line in them only hold things together.
                return Some(above);
            }
            if !self.take('|') {
                return None;
            }
            let below = self.sum()?;
            if !self.take('}') {
                return None;
            }
            return Some(above / below);
        }
        if self.take('√') {
            return Some(self.single()?.sqrt());
        }
        if self.take('π') {
            return Some(std::f64::consts::PI);
        }
        for (name, function) in [("log", f64::log10 as fn(f64) -> f64), ("ln", f64::ln), ("exp", f64::exp)] {
            if self.word(name) {
                return Some(function(self.single()?));
            }
        }
        for (name, function) in [("sin", f64::sin as fn(f64) -> f64), ("cos", f64::cos), ("tan", f64::tan)] {
            if self.word(name) {
                // An angle is in degrees, as it is written on a sheet.
                return Some(function(self.single()?.to_radians()));
            }
        }
        let (mut value, _) = self.number()?;
        match self.unit() {
            Ok(Some((worth, _))) => value *= worth,
            Ok(None) => {}
            Err(()) => return None,
        }
        // What follows a number without a sign between is multiplied by it: 2π, 10 log(4).
        self.spaces();
        let Some(follows) = self.peek() else {
            return Some(value);
        };
        let function = ["log", "ln", "exp", "sin", "cos", "tan"].iter().any(|name| {
            let letters: Vec<char> = name.chars().collect();
            self.letters.get(self.at..self.at + letters.len()) == Some(&letters[..])
        });
        if matches!(follows, 'π' | '√') || function {
            return Some(value * self.power()?);
        }
        Some(value)
    }
}

/// One side of a sum, when all of it is numbers: a single figure, or something to work
/// out. Nothing when it has a letter in it, or words.
pub(crate) fn amount(text: &str) -> Option<Amount> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    // A single figure first: a sign, a number, a unit.
    let mut reader = Reader::new(text);
    let negative = reader.take('−') || reader.take('-');
    if let Some((written, decimals)) = reader.number() {
        if let Ok(found) = reader.unit() {
            if reader.done() {
                let (worth, unit) = found.map_or((1.0, None), |(worth, unit)| (worth, Some(unit)));
                let written = if negative { -written } else { written };
                let mut step_written = 10f64.powi(-(decimals as i32));
                // A whole number that ends in noughts was most likely rounded to them: 160 mW
                // for 158. Its last figure that counts is the one before the noughts, as
                // long as a step of that figure is a small share of the number.
                if decimals == 0 && written != 0.0 {
                    let mut step = 1.0;
                    while (written / (10.0 * step)).fract() == 0.0 && 10.0 * step <= 0.07 * written.abs() {
                        step *= 10.0;
                    }
                    // Rounded to a nought, it is within half a step and a little.
                    if step > 1.0 {
                        step_written = 0.6 * step;
                    }
                }
                return Some(Amount {
                    si: written * worth,
                    written,
                    step: step_written * worth,
                    step_written,
                    unit,
                    plain: true,
                    units: unit.is_some(),
                });
            }
        }
    }
    let mut reader = Reader::new(text);
    let si = reader.sum()?;
    if !reader.done() || !si.is_finite() {
        return None;
    }
    Some(Amount {
        si,
        written: si,
        step: 0.0,
        step_written: 0.0,
        unit: None,
        plain: false,
        units: reader.units,
    })
}

/// The side of a sum that stands before its `=`, where words come before it: "Two diodes
/// drop 2 × 0.7 V". The longest end of it that is all numbers, beginning after a word.
fn after_words(text: &str) -> Option<Amount> {
    if let Some(found) = amount(text) {
        return Some(found);
    }
    let words: Vec<&str> = text.split(' ').collect();
    let wordy = |word: &str| word.chars().all(|letter| letter.is_alphabetic()) && word.chars().count() >= 2 && unit(word).is_none();
    (1..words.len()).filter(|from| wordy(words[from - 1])).find_map(|from| amount(&words[from..].join(" ")))
}

/// The side that stands after an `=`, where words follow it: "12 mA through". The longest
/// beginning of it that is all numbers, ending before a word.
fn before_words(text: &str) -> Option<Amount> {
    if let Some(found) = amount(text) {
        return Some(found);
    }
    let words: Vec<&str> = text.trim().split(' ').collect();
    let wordy = |word: &str| word.chars().all(|letter| letter.is_alphabetic()) && word.chars().count() >= 2 && unit(word).is_none();
    (1..words.len()).rev().filter(|to| wordy(words[*to])).find_map(|to| amount(&words[..to].join(" ")))
}

/// How two sides of a sum stand to each other.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Verdict {
    Agree,
    /// Two single figures in units that are not the same thing: a temperature in kelvins
    /// and in degrees, a code and what it stands for. Nothing was worked out.
    Unlike,
    Differ(String),
}

/// One unit turned into another, where the two are the same thing said in two ways.
fn turned(from: &Amount, to: &'static str) -> Option<f64> {
    match (from.unit?, to) {
        ("K", "°C") => Some(from.si - 273.15),
        ("°C", "K") => Some(from.si + 273.15),
        ("dBm", "W") => Some(1e-3 * 10f64.powf(from.si / 10.0)),
        ("W", "dBm") => Some(10.0 * (from.si / 1e-3).log10()),
        ("dBW", "W") => Some(10f64.powf(from.si / 10.0)),
        ("W", "dBW") => Some(10.0 * from.si.log10()),
        _ => None,
    }
}

/// Whether two sides agree. `about` is for sides joined by ≈.
pub(crate) fn compare(left: &Amount, right: &Amount, about: bool) -> Verdict {
    // The least a rounded sum is allowed to be off by, as a share: four parts in a
    // thousand, or a twentieth where the line itself says "about".
    let share = if about { 0.05 } else { 0.004 };
    let close = |value: f64, target: f64, step: f64| (value - target).abs() <= (1.05 * step).max(share * target.abs()) + 1e-12 * target.abs();
    match (left.plain, right.plain) {
        (true, true) => {
            if left.unit == right.unit {
                let step = left.step.max(right.step);
                if close(left.si, right.si, step) {
                    return Verdict::Agree;
                }
                return Verdict::Differ(format!("{} is not {}", left.si, right.si));
            }
            let Some(unit) = right.unit else {
                return Verdict::Unlike;
            };
            match turned(left, unit) {
                Some(value) if close(value, right.si, right.step.max(share * right.si.abs())) => Verdict::Agree,
                // In decibels a step of the last digit is a share of the power.
                Some(value) if matches!(left.unit, Some("dBm" | "dBW")) && (10.0 * (value / right.si).log10()).abs() <= 1.05 * left.step => Verdict::Agree,
                Some(value) => Verdict::Differ(format!("it makes {value}, and {} is written", right.si)),
                None => Verdict::Unlike,
            }
        }
        (false, false) => {
            if close(left.si, right.si, 0.0) {
                Verdict::Agree
            } else {
                Verdict::Differ(format!("{} is not {}", left.si, right.si))
            }
        }
        _ => {
            let (worked, figure) = if left.plain { (right, left) } else { (left, right) };
            if close(worked.si, figure.si, figure.step) {
                return Verdict::Agree;
            }
            // A formula of numbers alone gives its answer in the unit the formula is for:
            // 4.12 × (1.22 + 1.22) is ten, and they are kilometres because 4.12 makes them so.
            if !worked.units && close(worked.si, figure.written, figure.step_written) {
                return Verdict::Agree;
            }
            Verdict::Differ(format!("it makes {}, and {} is written", worked.si, figure.si))
        }
    }
}

/// The sides of the sums of a line, each with the sign that stands before it. A colon, a
/// comma or a semicolon ends a sum and begins the next, and so does a wide gap.
fn sides(line: &str) -> Vec<Vec<(char, String)>> {
    let mut clauses = vec![vec![(' ', String::new())]];
    let mut depth = 0i32;
    let letters: Vec<char> = line.chars().collect();
    let mut at = 0;
    while at < letters.len() {
        let letter = letters[at];
        match letter {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ => {}
        }
        let wide_gap = letter == ' ' && letters.get(at + 1) == Some(&' ') && letters.get(at + 2) == Some(&' ');
        // A point between two figures is part of a number, and a colon between two is a ratio.
        let between_figures = at > 0 && letters[at - 1].is_ascii_digit() && letters.get(at + 1).is_some_and(char::is_ascii_digit);
        if depth == 0 && (matches!(letter, ';') || (matches!(letter, ':' | ',') && !between_figures) || wide_gap) {
            clauses.push(vec![(' ', String::new())]);
        } else if depth == 0 && matches!(letter, '=' | '≈' | '≥' | '≤' | '<' | '>' | '≠' | '→') {
            clauses.last_mut().unwrap().push((letter, String::new()));
        } else {
            clauses.last_mut().unwrap().last_mut().unwrap().1.push(letter);
        }
        at += 1;
    }
    clauses
}

/// What was found in a list of lines: how many sums were worked, and those that are wrong.
#[derive(Debug, Default)]
pub(crate) struct Worked {
    pub lines: usize,
    pub sums: usize,
    pub wrong: Vec<String>,
    /// For each line, whether a sum of it was worked.
    pub marks: Vec<bool>,
}

impl Worked {
    pub(crate) fn add(&mut self, other: Worked) {
        self.lines += other.lines;
        self.sums += other.sums;
        self.wrong.extend(other.wrong);
        self.marks.extend(other.marks);
    }
}

/// Works every sum of a sheet again. `of` says which sheet it is, for the report.
pub(crate) fn work(of: &str, lines: &[&str]) -> Worked {
    let mut worked = Worked {
        lines: lines.len(),
        marks: vec![false; lines.len()],
        ..Worked::default()
    };
    // What the line before left to be said: a name, and what it comes to.
    let mut open: Option<(String, Amount)> = None;
    for (index, line) in lines.iter().enumerate() {
        let clauses = sides(line);
        for clause in &clauses {
            for (place, pair) in clause.windows(2).enumerate() {
                let ((_, before), (sign, after)) = (&pair[0], &pair[1]);
                if !matches!(sign, '=' | '≈') {
                    continue;
                }
                // Words may stand before the first side of a sum and after its last.
                let left = if place == 0 { after_words(before) } else { amount(before) };
                let right = if place + 2 == clause.len() { before_words(after) } else { amount(after) };
                let (Some(left), Some(right)) = (left, right) else {
                    continue;
                };
                match compare(&left, &right, *sign == '≈') {
                    Verdict::Unlike => {}
                    verdict => {
                        worked.sums += 1;
                        worked.marks[index] = true;
                        if let Verdict::Differ(why) = verdict {
                            worked.wrong.push(format!("{of}: \"{line}\": {} {sign} {}: {why}", before.trim(), after.trim()));
                        }
                    }
                }
            }
        }
        // "V_out = 12 V × {10 kΩ|37 kΩ}" on one line and "V_out = 3.24 V" on the next: a
        // name, what it comes to, and on the next line the same name and a figure.
        let first = &clauses[0];
        let name = first[0].1.trim().to_owned();
        let named = first.len() >= 2 && first[1..].iter().all(|(sign, _)| *sign == '=') && !name.is_empty() && amount(&name).is_none();
        let mut carried = None;
        if named {
            // The same name again, and what it is: a figure, or the sum worked a step on.
            let value = &first[1].1;
            let next = if first.len() == 2 { before_words(value) } else { amount(value) };
            {
                if let (Some(found), Some((before, sum))) = (next, open.take().filter(|(before, _)| *before == name)) {
                    match compare(&sum, &found, false) {
                        Verdict::Unlike => {}
                        verdict => {
                            worked.sums += 1;
                            worked.marks[index] = true;
                            worked.marks[index - 1] = true;
                            if let Verdict::Differ(why) = verdict {
                                worked.wrong.push(format!("{of}: \"{line}\", after the line before it: {before} = {}: {why}", value.trim()));
                            }
                        }
                    }
                }
            }
            // What this line leaves open: its last side, when that is a sum and the line
            // says no more.
            if clauses.len() == 1 {
                if let Some(found) = first.last().and_then(|(_, last)| amount(last)).filter(|found| !found.plain) {
                    carried = Some((name, found));
                }
            }
        }
        open = carried;
    }
    worked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figures::Figure;

    /// Lines that are right and that the reading above cannot follow, each with why: they
    /// were worked by hand, and are held to that here so that a change to one of them is
    /// worked by hand again.
    const BY_HAND: &[(&str, &str)] = &[
        (
            "λ = {c|f} = {299 792|2440 MHz} = 122.9 mm",
            "kilometres a second over megahertz are millimetres: 299 792 over 2440 is 122.9",
        ),
        ("λ = {299 792|2440 MHz} = 122.9 mm", "the same line, in the application of the board antenna"),
    ];

    /// Every line of working there is in Kislap, by where it stands.
    fn every_sheet() -> Vec<(String, Vec<&'static str>)> {
        let mut sheets: Vec<(String, Vec<&'static str>)> = Vec::new();
        let mut seen: Vec<*const &'static str> = Vec::new();
        let mut take = |of: String, lines: &'static [&'static str]| {
            // A sheet is shown by several steps: it is worked once.
            if !seen.contains(&lines.as_ptr()) {
                seen.push(lines.as_ptr());
                sheets.push((of, lines.to_vec()));
            }
        };
        for tour in crate::tour::TOURS {
            let shown = tour.steps.iter().filter_map(|step| step.show).map(|(figure, _)| figure).chain([tour.cover.0]);
            for figure in shown {
                match figure {
                    Figure::Sheet(lines) | Figure::Working(lines) => take(format!("the lesson {}", tour.id), lines),
                    Figure::Formula(formula) => take(format!("the lesson {}, the formula {}", tour.id, formula.name), formula.with),
                    _ => {}
                }
            }
        }
        for problem in crate::practice::PROBLEMS {
            take(format!("the solution of the problem {}", problem.id), problem.solution);
        }
        for application in crate::apply::APPLICATIONS {
            for stage in application.stages {
                take(format!("the application {}, \"{}\"", application.id, stage.title), stage.sums);
            }
        }
        sheets
    }

    /// Every sum that is written anywhere in Kislap is worked again, and comes out as it
    /// is written. With `KISLAP_SUMS=1` every line is listed with what was made of it.
    #[test]
    fn every_sum_that_is_written_is_right() {
        let sheets = every_sheet();
        let mut all = Worked::default();
        let mut silent = Vec::new();
        for (of, lines) in &sheets {
            let lines: Vec<&str> = lines.iter().copied().filter(|line| !BY_HAND.iter().any(|(known, _)| known == line)).collect();
            let worked = work(of, &lines);
            if std::env::var_os("KISLAP_SUMS").is_some() {
                println!("{of}: {} sums in {} lines", worked.sums, worked.lines);
                for (line, mark) in lines.iter().zip(&worked.marks) {
                    println!("    {} {line}", if *mark { "worked " } else { "       " });
                }
            }
            if worked.sums == 0 && lines.iter().any(|line| line.contains('=') && line.chars().any(|letter| letter.is_ascii_digit())) {
                silent.push(of.clone());
            }
            all.add(worked);
        }
        println!("{} sums worked again, in {} lines of {} sheets; {} sheets with figures and no sum that could be worked", all.sums, all.lines, sheets.len(), silent.len());
        assert!(all.wrong.is_empty(), "{} sums do not come out as they are written:\n{}", all.wrong.len(), all.wrong.join("\n"));
        // It has not quietly stopped reading: most of what is written is still worked.
        assert!(all.sums >= 150, "only {} sums were worked", all.sums);
        // Every line that is taken on trust is still there, as it was when it was worked by hand.
        for (line, why) in BY_HAND {
            assert!(sheets.iter().any(|(_, lines)| lines.contains(line)), "\"{line}\" is no longer written anywhere ({why})");
        }
    }

    fn close(text: &str, expected: f64) {
        let found = amount(text).unwrap_or_else(|| panic!("cannot read {text:?}"));
        assert!((found.si - expected).abs() <= 1e-9 * expected.abs().max(1e-12), "{text}: {} and not {expected}", found.si);
    }

    #[test]
    fn a_side_of_numbers_is_worked_out() {
        close("17.7 mA", 0.0177);
        close("{3.9 V|220 Ω}", 3.9 / 220.0);
        close("12 V − 2.09 mA × 2.2 kΩ", 12.0 - 2.09e-3 * 2200.0);
        close("{(12 V)^2|1000 Ω}", 0.144);
        close("−{4.7 kΩ|1 kΩ}", -4.7);
        close("√({35|28} − 1)", 0.5);
        close("{36|2π × 2.45 GHz}", 36.0 / (std::f64::consts::TAU * 2.45e9));
        close("47 kΩ ∥ 10 kΩ ∥ (200 × 420 Ω)", 1.0 / (1.0 / 47e3 + 1.0 / 10e3 + 1.0 / 84e3));
        close("10 000 Ω", 10_000.0);
        close("{299 792|2440}", 299_792.0 / 2440.0);
        close("10 log(50)", 16.989_700_043);
        close("20 log {100|1}", 40.0);
        close("2^10", 1024.0);
        close("1.6 × 10^{−19}", 1.6e-19);
        close("12 V / 2200 Ω", 12.0 / 2200.0);
        close("84 %", 0.84);
        close("16.5 cm", 0.165);
        close("sin 30°", 0.5);
        close("10 kΩ × exp(−0.635)", 10_000.0 * (-0.635f64).exp());
        close("{300 000 km/s × 133 µs|2}", 19_950.0);
        close("{0.5 V/µs|2π × 5 V}", 0.5e6 / (std::f64::consts::TAU * 5.0));
        close("3 × 1.85 V", 5.55);
        close("0.5 × 100 µF × (12 V)²", 0.5 * 100e-6 * 144.0);
        // What has a letter in it, or words, is not numbers.
        for words in ["{V|R}", "β × I_B", "5 squares × 200 µs", "100, then 2 noughts", "2 × t", "I × R", "0.045 × λ", "", "use 470 Ω"] {
            assert!(amount(words).is_none(), "{words:?} was read as {:?}", amount(words));
        }
        let figure = amount("17.7 mA").unwrap();
        assert!(figure.plain && figure.unit == Some("A") && (figure.step - 1e-4).abs() < 1e-12);
        assert!(!amount("{3.9 V|220 Ω}").unwrap().plain);
        assert!(!amount("4.12 × (1.22 + 1.22)").unwrap().units);
    }

    #[test]
    fn a_sum_that_is_right_passes_and_one_that_is_wrong_is_caught() {
        let right = [
            "I = {3.9 V|220 Ω} = 17.7 mA",
            "R = 1.5 kΩ = 1500 Ω",
            "f = {1|T} = {1|0.94 ms} = 1.07 kHz",
            "use 470 Ω:  I = {5.8 V|470 Ω} = 12 mA",
            "R = {8.1 V − 5.1 V|50 mA + 10 mA} = 50 Ω, so 47 Ω",
            "V_in ≥ 5 V + 2 V = 7 V, at the bottom of the ripple",
            "both at 1.5 m: 4.12 × (1.22 + 1.22) = 10 km",
            "T = 323 K = 50 °C",
            "P = 20 dBm = 100 mW",
            "R = 47 Ω + 0.025 Ω ≈ 47 Ω",
            "103 = 10 000 Ω = 10 kΩ",
            "I_C = β × I_B = 200 × 25.2 µA = 5.03 mA",
        ];
        let worked = work("the right ones", &right);
        assert!(worked.wrong.is_empty(), "{:#?}", worked.wrong);
        assert!(worked.sums >= 12, "{} sums", worked.sums);
        // A slip of a finger in each: a digit, a prefix, a sign, the wrong resistor.
        for wrong in [
            "I = {3.9 V|220 Ω} = 17.1 mA",
            "I = {3.9 V|220 Ω} = 17.7 µA",
            "R = 1.5 kΩ = 150 Ω",
            "V_out = −4.7 × 1 V = 4.7 V",
            "I = {9 V|3 kΩ} = 3.3 mA",
            "T = 323 K = 60 °C",
            "P = 20 dBm = 10 mW",
        ] {
            let worked = work("a wrong one", &[wrong]);
            assert_eq!(worked.wrong.len(), 1, "{wrong:?} passed");
        }
        // A sum finished on the next line.
        let over_two = work("two lines", &["V_out = 12 V × {10 kΩ|27 kΩ + 10 kΩ}", "V_out = 3.24 V"]);
        assert_eq!((over_two.sums, over_two.wrong.len()), (1, 0));
        let over_two = work("two lines", &["V_out = 12 V × {10 kΩ|27 kΩ + 10 kΩ}", "V_out = 3.42 V"]);
        assert_eq!(over_two.wrong.len(), 1);
        let over_two = work("two lines", &["IC = β × IB = 200 × 24.0 µA", "IC = 4.81 mA"]);
        assert_eq!((over_two.sums, over_two.wrong.len()), (1, 0));
        let over_two = work("two lines", &["R = {100 Ω × 220 Ω|100 Ω + 220 Ω}", "R = {22 000|320} = 68.8 Ω"]);
        assert_eq!((over_two.sums, over_two.wrong.len()), (2, 0));
        let over_two = work("two lines", &["R = {100 Ω × 220 Ω|100 Ω + 220 Ω}", "R = {22 000|330} = 66.7 Ω"]);
        assert_eq!(over_two.wrong.len(), 1);
        let over_two = work("two lines", &["P = (20 mA)^2 × 470 Ω", "P = 0.19 W: too much for ¼ W"]);
        assert_eq!((over_two.sums, over_two.wrong.len()), (1, 0));
        // Words before a sum and after its result; and a number rounded to a nought.
        let wordy = work("words", &[
            "Two conducting diodes drop 2 × 0.7 V = 1.4 V",
            "R1 lets at most 12 V / 1 kΩ = 12 mA through: the transistor is saturated",
            "it hears down to −117 − 7.5 = −124.5 dBm",
            "P_Z = 5.1 V × 31 mA = 160 mW",
        ]);
        assert_eq!((wordy.sums, wordy.wrong.len()), (4, 0), "{:?}", wordy.wrong);
        // What only looks like a sum is left alone: five squares are no 200 µs.
        let none = work("words", &["one wave = 5 squares × 200 µs = 1 ms", "471 = 470 Ω      4R7 = 4.7 Ω", "bright, 900 Ω:  V = 0.41 V, reads 84"]);
        assert_eq!((none.sums, none.wrong.len()), (0, 0), "{:?}", none.wrong);
        assert_eq!(work("a wrong one", &["Two conducting diodes drop 2 × 0.7 V = 1.6 V"]).wrong.len(), 1);
    }
}
