//! Making a film of a lesson to watch.
//!
//! A lesson plays in the application; a film is that lesson, picture by picture and sample
//! by sample, for showing where the application is not: on YouTube, in a class, on a phone.
//! The application counts its own time while it films, a thirtieth of a second for every
//! picture, so the film is the same whatever the speed of the computer that makes it. Every
//! picture goes straight to ffmpeg, which packs them; the sound is what the speakers would
//! have been given, written beside it. A card with the name of the lesson comes before it and
//! one with the credit after it.
//!
//! ```text
//! kislap --film FOLDER --tour LESSON --ffmpeg FFMPEG.exe [--film-voice FOLDER] [--film-scale 2]
//! ```
//!
//! writes `picture.mp4`, `sound.wav` and `cues.json` into the folder. `tools/make_films.py`
//! does that for every lesson and joins picture and sound.

use crate::about::CREATOR;
use crate::app::App;
use crate::icons;
use crate::live::Command;
use crate::sound::Sound;
use crate::theme;
use crate::tour::TOURS;
use egui::{Align2, Color32, Pos2};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::time::Instant;

/// Pictures a second, and samples of sound a second.
pub const FPS: f64 = 30.0;
const RATE: usize = 48_000;
/// How long the card before the lesson stays, and the card after it.
const TITLE: f64 = 3.4;
const END: f64 = 4.5;
/// In the presentation: how long after its last word the application has closed (Kisla
/// goes, a breath, the closing), and how long the card after that stays.
const SHOW_CLOSED: f64 = 2.6;
const SHOW_CARD: f64 = 6.0;

pub struct Film {
    folder: PathBuf,
    ffmpeg: PathBuf,
    /// Where the plain recordings of the voice are, if they are to be used.
    pub voice: Option<PathBuf>,
    lesson: usize,
    encoder: Option<Child>,
    /// Pictures asked for so far: the time of the film is this many thirtieths of a second.
    frame: u64,
    sound: Vec<i16>,
    /// The steps of the lesson with the times they began at, for captions and chapters.
    cues: Vec<serde_json::Value>,
    /// The window has settled at the size it will keep: the film starts only then, because
    /// every picture of a film has to be the same size. Until then the size last seen, and
    /// for how many pictures it has stayed.
    ready: bool,
    seen: [usize; 2],
    steady: u32,
    sting: bool,
    began: bool,
    ended_at: Option<f64>,
    done: bool,
    /// How long a picture really takes to make, so that the circuit can be kept in step.
    last: Instant,
    real: f64,
    /// It is the presentation of the whole application: the opening comes before it and
    /// the closing after it, in place of the two cards.
    showcase: bool,
}

impl Film {
    pub fn new(folder: PathBuf, ffmpeg: PathBuf, voice: Option<PathBuf>, lesson: usize) -> Self {
        Self {
            folder,
            ffmpeg,
            voice,
            lesson,
            encoder: None,
            frame: 0,
            sound: Vec::new(),
            cues: Vec::new(),
            ready: false,
            seen: [0, 0],
            steady: 0,
            sting: false,
            began: false,
            ended_at: None,
            done: false,
            last: Instant::now(),
            real: 1.0 / FPS,
            showcase: TOURS.get(lesson).is_some_and(|tour| tour.id == "showcase"),
        }
    }

    /// The time of the film, in seconds.
    pub fn time(&self) -> f64 {
        self.frame as f64 / FPS
    }

    /// Hands a picture to ffmpeg, which is started with the first one.
    fn keep(&mut self, picture: &egui::ColorImage) {
        if picture.size != self.seen {
            // A picture of another size would shift every one after it.
            return;
        }
        if self.encoder.is_none() {
            let _ = std::fs::create_dir_all(&self.folder);
            let mut command = std::process::Command::new(&self.ffmpeg);
            command
                .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba"])
                .args(["-s", &format!("{}x{}", picture.width(), picture.height())])
                .args(["-r", &format!("{FPS}"), "-i", "-", "-an"])
                // Sides that divide by two, as the packing needs. A film drawn with more
                // dots than it is to have is made smaller, which is what keeps it sharp.
                .args(["-vf", if picture.height() > 1080 {
                    "scale=-2:1080:flags=lanczos"
                } else {
                    "crop=trunc(iw/2)*2:trunc(ih/2)*2"
                }])
                .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "16", "-pix_fmt", "yuv420p"])
                .arg(self.folder.join("picture.mp4"))
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // No black window beside the film being made.
                command.creation_flags(0x0800_0000);
            }
            match command.spawn() {
                Ok(child) => self.encoder = Some(child),
                Err(error) => {
                    eprintln!("film: could not start {}: {error}", self.ffmpeg.display());
                    self.done = true;
                    return;
                }
            }
        }
        if let Some(pipe) = self.encoder.as_mut().and_then(|child| child.stdin.as_mut()) {
            if let Err(error) = pipe.write_all(picture.as_raw()) {
                eprintln!("film: ffmpeg stopped taking pictures: {error}");
                self.done = true;
            }
        }
    }

    /// Closes the film: the pictures are packed, the sound and the cues are written.
    fn close(&mut self, title: &str) {
        if let Some(mut child) = self.encoder.take() {
            drop(child.stdin.take());
            let _ = child.wait();
        }
        let mut bytes = Vec::with_capacity(44 + 2 * self.sound.len());
        let data = (2 * self.sound.len()) as u32;
        bytes.extend(b"RIFF");
        bytes.extend((36 + data).to_le_bytes());
        bytes.extend(b"WAVEfmt ");
        bytes.extend(16u32.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend((RATE as u32).to_le_bytes());
        bytes.extend((2 * RATE as u32).to_le_bytes());
        bytes.extend(2u16.to_le_bytes());
        bytes.extend(16u16.to_le_bytes());
        bytes.extend(b"data");
        bytes.extend(data.to_le_bytes());
        for sample in &self.sound {
            bytes.extend(sample.to_le_bytes());
        }
        let _ = std::fs::write(self.folder.join("sound.wav"), bytes);
        let cues = serde_json::json!({
            "lesson": TOURS[self.lesson].id,
            "title": title,
            "seconds": self.time(),
            "fps": FPS,
            "size": self.seen,
            "steps": self.cues,
        });
        let _ = std::fs::write(
            self.folder.join("cues.json"),
            serde_json::to_string_pretty(&cues).unwrap_or_default(),
        );
        self.done = true;
    }
}

impl App {
    /// The time of the film being made, if one is.
    pub(crate) fn film_time(&self) -> Option<f64> {
        self.film.as_ref().map(Film::time)
    }

    /// Notes that a step of the lesson has begun, with its words and how long they take.
    pub(crate) fn film_cue(&mut self, step: usize, say: &str, seconds: f64) {
        if let Some(film) = self.film.as_mut() {
            film.cues.push(serde_json::json!({
                "time": film.time(),
                "step": step,
                "say": say,
                "seconds": seconds,
            }));
        }
    }

    /// Before the frame is drawn: the lesson begins when its card has been read, and the
    /// name is keyed in under the card, as in the opening.
    pub(crate) fn film_tick(&mut self) {
        let Some(film) = self.film.as_mut() else {
            return;
        };
        if !film.ready {
            return;
        }
        if film.showcase {
            // The opening of the application is its beginning: the lesson waits for it by
            // itself. When the lesson is over, there is a breath, and then the application
            // closes as it does when it is left.
            if !film.began {
                film.began = true;
                let lesson = film.lesson;
                self.start_tour(lesson);
                return;
            }
            let over = self.tour.is_none() && self.tour_wanted.is_none();
            let breath = film.ended_at.is_some_and(|ended| film.time() - ended >= 0.7);
            if over && breath && !self.outro.showing() {
                self.begin_closing();
            }
            return;
        }
        if !film.sting {
            film.sting = true;
            self.audio.play_in(Sound::Dah, 0.35, 1.0);
            self.audio.play_in(Sound::Dit, 0.35 + 4.0 * crate::sound::MORSE_UNIT, 1.0);
            self.audio.play_in(Sound::Dah, 0.35 + 6.0 * crate::sound::MORSE_UNIT, 1.0);
        }
        if !film.began && film.time() >= TITLE - 0.5 {
            film.began = true;
            let lesson = film.lesson;
            self.start_tour(lesson);
        }
    }

    /// After the frame is drawn: its picture and its sound are kept, and the film is closed
    /// once the lesson and the card after it are over.
    pub(crate) fn film_frame(&mut self, ctx: &egui::Context, pictures: &[std::sync::Arc<egui::ColorImage>]) {
        let speed = self.doc.speed;
        let lesson_over = self.tour.is_none() && self.tour_wanted.is_none();
        let Some(film) = self.film.as_mut() else {
            return;
        };
        if film.done {
            return;
        }
        if !film.ready {
            // The window is still finding its size. Time stands still until it has kept one
            // size for a third of a second.
            for picture in pictures {
                if picture.size == film.seen {
                    film.steady += 1;
                } else {
                    film.seen = picture.size;
                    film.steady = 0;
                }
            }
            film.ready = film.steady >= 10;
            film.last = Instant::now();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            ctx.request_repaint();
            return;
        }
        for picture in pictures {
            film.keep(picture);
        }
        let heard = self.audio.render(RATE / FPS as usize);
        film.sound
            .extend(heard.iter().map(|sample| (sample.clamp(-1.0, 1.0) * 32767.0) as i16));
        // The circuit runs on a clock of its own. It is slowed or hurried by as much as the
        // making of a picture takes longer or shorter than the picture lasts.
        let real = film.last.elapsed().as_secs_f64();
        film.last = Instant::now();
        film.real += (real - film.real) * 0.1;
        if film.frame % 10 == 0 {
            self.sim.send(Command::Speed(speed / (film.real * FPS).max(0.05)));
        }
        if film.began && lesson_over && film.ended_at.is_none() {
            film.ended_at = Some(film.time());
        }
        // The presentation ends with the closing, and the card that comes after it.
        let end = if film.showcase { SHOW_CLOSED + SHOW_CARD } else { END };
        let finished = film.ended_at.is_some_and(|ended| film.time() - ended >= end);
        if finished || film.time() > 15.0 * 60.0 - 10.0 {
            let title = TOURS[film.lesson].title;
            film.close(title);
            self.quit_requested = true;
            return;
        }
        film.frame += 1;
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        ctx.request_repaint();
    }

    /// The card before the lesson, with its name, and the card after it, with the credit.
    pub(crate) fn film_cards(&mut self, ctx: &egui::Context) {
        let Some(film) = self.film.as_ref() else {
            return;
        };
        if film.showcase {
            // The presentation ends with the application closing; when it has, a card
            // says where to get it.
            if let Some(ended) = film.ended_at {
                let since = film.time() - ended - SHOW_CLOSED;
                self.show_end_card(ctx, since);
            }
            return;
        }
        let time = film.time();
        let tour = &TOURS[film.lesson];
        // The first is there from the start and fades away; the last fades in at the end.
        let (shown, last) = match film.ended_at {
            Some(ended) => (theme::ease_out(((time - ended - 0.4) / 0.7) as f32), true),
            None => (1.0 - theme::ease_out(((time - (TITLE - 0.7)) / 0.7) as f32), false),
        };
        if shown <= 0.0 {
            return;
        }
        let screen = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, egui::Id::new("film card")));
        painter.rect_filled(screen, 0.0, theme::with_alpha(theme::CANVAS, shown));
        let middle = screen.center();
        let mark = Pos2::new(middle.x, middle.y - 92.0);
        theme::glow(&painter, mark, 70.0, theme::GOLD, 0.3 * shown);
        icons::logo(
            &painter,
            mark,
            170.0,
            theme::with_alpha(theme::TEXT, shown),
            theme::with_alpha(theme::GOLD, shown),
            if last { 1.0 } else { ((time - 0.35) / 0.66) as f32 },
        );
        let (large, small, foot) = if last {
            (
                "Kislap".to_owned(),
                "A live circuit lab. Free, for students.".to_owned(),
                format!("Created by {CREATOR}  ·  JIECEP - CSU"),
            )
        } else {
            (
                tour.title.to_owned(),
                tour.gist.to_owned(),
                format!("A Kislap lesson  ·  created by {CREATOR}"),
            )
        };
        let rise = if last { 0.0 } else { 10.0 * (1.0 - theme::ease_out(((time - 0.9) / 0.5) as f32)) };
        let words = if last { shown } else { shown * theme::ease_out(((time - 0.9) / 0.5) as f32) };
        painter.text(
            Pos2::new(middle.x, middle.y - 20.0 + rise),
            Align2::CENTER_CENTER,
            large,
            theme::heading_bold(if last { 56.0 } else { 44.0 }),
            theme::with_alpha(Color32::WHITE, words),
        );
        painter.text(
            Pos2::new(middle.x, middle.y + 34.0 + rise),
            Align2::CENTER_CENTER,
            small,
            theme::body(18.0),
            theme::with_alpha(theme::TEXT_DIM, words),
        );
        painter.text(
            Pos2::new(middle.x, screen.bottom() - 64.0),
            Align2::CENTER_CENTER,
            foot,
            theme::body(15.0),
            theme::with_alpha(theme::TEXT_DIM, words),
        );
    }
}
