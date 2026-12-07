//! Everything Kisla does: more than a hundred short films of her.
//!
//! A film is a number of pictures and how many of them a second are shown; each picture is
//! a [`Pose`], made from the number of the picture by a few lines here. Most go round and
//! round; a few are played once and stay on their last picture. They are told in groups:
//! what she does while she waits, how she greets, how she teaches, how she thinks, what she
//! does at the bench, what she feels, and what goes with the business of the application.
//!
//! `cargo run -p kislap-mascot --example sheet` writes all of them to pictures.

use crate::Arm as A;
use crate::Body as B;
use crate::Eyes as E;
use crate::Mouth as M;
use crate::Thing as T;
use crate::Wear as W;
use crate::{Pose, FLOOR, MIDDLE};

/// A film of her.
#[derive(Clone, Copy)]
pub struct Film {
    /// What it is called: in a script, and under its picture.
    pub name: &'static str,
    /// How many pictures it has, and how many of them a second are shown.
    pub frames: u32,
    pub fps: f64,
    /// Played once, it stays on its last picture; the others go round and round.
    pub once: bool,
    draw: fn(u32) -> Pose,
}

impl Film {
    /// One of its pictures.
    pub fn frame(&self, index: u32) -> Pose {
        (self.draw)(index.min(self.frames - 1))
    }

    /// How long it takes to play through.
    pub fn seconds(&self) -> f64 {
        f64::from(self.frames) / self.fps
    }
}

macro_rules! films {
    ($( $variant:ident, $name:literal, $frames:literal, $fps:literal, $kind:ident, $draw:expr; )*) => {
        /// What she does: each of these is a film of her.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Act {
            $( $variant, )*
        }

        impl Act {
            /// All of them, in the order they are told in.
            pub const ALL: &'static [Act] = &[ $( Act::$variant, )* ];

            /// The film of this.
            pub fn film(self) -> Film {
                match self {
                    $( Act::$variant => Film {
                        name: $name,
                        frames: $frames,
                        fps: $fps,
                        once: films!(@ $kind),
                        draw: $draw,
                    }, )*
                }
            }
        }
    };
    (@ once) => { true };
    (@ round) => { false };
}

impl Default for Act {
    fn default() -> Self {
        Act::Idle
    }
}

impl Act {
    /// What it is called.
    pub fn name(self) -> &'static str {
        self.film().name
    }

    /// The one that is called this.
    pub fn named(name: &str) -> Option<Act> {
        Act::ALL.iter().copied().find(|act| act.name() == name)
    }

    /// Whether, `time` seconds in, this has been played through. One that goes round and
    /// round has when it has gone round once.
    pub fn over(self, time: f64) -> bool {
        time >= self.film().seconds()
    }

    /// How she stands `time` seconds into this. Whatever she does she blinks, and the sun
    /// in her hair glints.
    pub fn pose(self, time: f64) -> Pose {
        let film = self.film();
        let at = (time.max(0.0) * film.fps).floor() as u32;
        let index = if film.once { at.min(film.frames - 1) } else { at % film.frames };
        let mut pose = (film.draw)(index);
        let wink = time.rem_euclid(3.7);
        let twice = ((time / 3.7).floor() as i64).rem_euclid(3) == 0 && (0.3..0.4).contains(&wink);
        if !pose.stare && pose.eyes.blink() && (wink < 0.12 || twice) {
            pose.eyes = E::Closed;
        }
        let bare = matches!(pose.wear, W::Nothing | W::Goggles | W::Glasses | W::Headphones);
        if bare && !pose.body.side() && time.rem_euclid(2.9) < 0.16 {
            pose.glint = true;
        }
        pose
    }
}

fn me() -> Pose {
    Pose::new()
}

/// One of a row of things, taken in turn.
fn pick<V: Copy>(i: u32, of: &[V]) -> V {
    of[i as usize % of.len()]
}

/// One of a row of things, each held for `hold` pictures.
fn held<V: Copy>(i: u32, hold: u32, of: &[V]) -> V {
    of[(i / hold) as usize % of.len()]
}

/// Her mouth while she speaks: it opens and closes as mouths do, not evenly.
fn speaking(i: u32) -> M {
    pick(i, &[M::Open, M::Wide, M::Open, M::Smile, M::Wide, M::Open, M::Wide, M::Smile])
}

/// Bits of coloured paper, falling.
fn confetti(mut pose: Pose, i: u32) -> Pose {
    const COLOURS: [u8; 6] = [b'R', b'Y', b'C', b'E', b'I', b'V'];
    for piece in 0..14u32 {
        let x = (piece * 37 + 5) % 40 + 2;
        let y = (piece * 11 + i * 3) % 30 + 2;
        pose = pose.dot(x as i32, y as i32, COLOURS[(piece % 6) as usize]);
    }
    pose
}

/// Rings going out from a point, as from an antenna or a speaker: the `step`th of them.
fn rings(mut pose: Pose, x: i32, y: i32, step: u32, key: u8) -> Pose {
    let out = 2 + (step % 4) as i32 * 2;
    for (dx, dy) in [(out, 0), (out - 1, -out + 1), (out - 1, out - 1), (-out, 0), (-out + 1, -out + 1), (-out + 1, out - 1)] {
        pose = pose.dot(x + dx, y + dy, key);
    }
    pose
}

films! {
    // ---------------------------------------------------------------- while she waits
    Idle, "idle", 12, 4.0, round, |i| me().nod(i32::from(i >= 9));
    LookAround, "look around", 16, 4.0, round, |i| me().eyes(match i {
        2..=5 => E::Left,
        8..=11 => E::Right,
        13..=14 => E::Up,
        _ => E::Open,
    });
    Sway, "sway", 8, 5.0, round, |i| me()
        .face(E::Happy, M::Smile)
        .arms(A::Back, A::Back)
        .lean(pick(i, &[-1, -1, 0, 1, 1, 1, 0, -1]));
    TapFoot, "tap her foot", 8, 6.0, round, |i| me()
        .body(pick(i, &[B::Stand, B::Tap]))
        .arms(A::Hip, A::Hip)
        .face(held(i, 4, &[E::Up, E::Right]), M::Line);
    Stretch, "stretch", 12, 5.0, round, |i| match i {
        0..=1 => me().arms(A::Up, A::Up),
        2..=8 => me().arms(A::High, A::High).face(E::Squint, M::Open).nod(-1),
        _ => me().arms(A::Out, A::Out).face(E::Happy, M::Grin),
    };
    Yawn, "yawn", 12, 5.0, round, |i| match i {
        0..=1 => me().eyes(E::Squint),
        2..=8 => me().right(A::Mouth).face(E::Squint, M::Wide).nod(-1),
        _ => me().face(E::Closed, M::Smile).with(T::Drop, 16, 22),
    };
    Doze, "doze off", 16, 4.0, round, |i| {
        let nod = [0, 0, 1, 1, 2, 2, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0][i as usize];
        match i {
            10..=11 => me().face(E::Wide, M::Open).with(T::Bang, 30, 12).stare(),
            12..=15 => me().face(E::Open, M::Shy),
            _ => me().face(E::Squint, M::Line).nod(nod).with_if(i > 3, T::Zed, 30, 14 - (i as i32 % 3)),
        }
    };
    Nap, "nap", 12, 3.0, round, |i| me()
        .body(B::Sit)
        .face(E::Squint, M::Smile)
        .nod(1)
        .arms(A::Low, A::Low)
        .with(T::Zed, 29 + (i as i32 % 4), 18 - (i as i32 % 4) * 2);
    Hum, "hum a tune", 12, 5.0, round, |i| me()
        .face(E::Happy, M::Whistle)
        .lean(pick(i, &[-1, 0, 1, 0]))
        .with(T::Note, if i % 6 < 3 { 30 } else { 9 }, 12 - (i as i32 % 3));
    Whistle, "whistle", 10, 5.0, round, |i| me()
        .face(E::Up, M::Whistle)
        .arms(A::Back, A::Back)
        .with(T::Note, 30, 20 - i as i32);
    Bounce, "bounce", 6, 9.0, round, |i| me().face(E::Happy, M::Grin).hop(pick(i, &[0, 1, 2, 2, 1, 0]));
    Rock, "rock on her heels", 8, 4.0, round, |i| me()
        .arms(A::Back, A::Back)
        .lean(pick(i, &[-1, 0, 1, 0]))
        .face(pick(i, &[E::Up, E::Left, E::Up, E::Right]), M::Smirk);
    CheckTime, "check the time", 12, 4.0, round, |i| match i {
        0..=5 => me().left(A::Chest).face(E::Left, M::Line).nod(1),
        _ => me().body(pick(i, &[B::Stand, B::Tap])).arms(A::Hip, A::Hip).face(E::Up, M::Pout).with(T::Dots, 29, 16),
    };
    Twirl, "twirl", 8, 7.0, round, |i| me()
        .body(pick(i, &[B::Stand, B::Side, B::Back, B::Side]))
        .turned(matches!(i % 4, 3))
        .arms(A::Out, A::Out)
        .face(E::Happy, M::Grin)
        .hop(i32::from(i % 2 == 1));
    HairGlint, "her hair glints", 8, 6.0, round, |i| me()
        .right(A::Ear)
        .face(E::Right, M::Smile)
        .glint(i % 2 == 0)
        .with(pick(i, &[T::Star, T::Spark]), 29, 16);
    Peek, "peek in", 14, 6.0, round, |i| me()
        .across([-24, -24, -17, -15, -15, -15, -17, -24, -24, -15, -10, -5, 0, 0][i as usize])
        .face(E::Right, if i > 11 { M::Grin } else { M::Smile })
        .stare();
    SitSwing, "sit and swing her feet", 8, 4.0, round, |i| me()
        .body(pick(i, &[B::Sit, B::SitSwing]))
        .arms(A::Low, A::Low)
        .face(E::Happy, M::Smile);
    Daydream, "daydream", 12, 4.0, round, |i| me()
        .right(A::Chin)
        .face(E::Up, M::Smile)
        .dot(29, 18, b'L')
        .dot(31, 15, b'L')
        .with(held(i, 3, &[T::Star, T::Heart, T::BulbOn, T::Note]), 32, 8);
    Sneeze, "sneeze", 10, 7.0, round, |i| match i {
        0..=3 => me().face(E::Squint, M::Open).nod(-1).right(A::Mouth),
        4..=6 => me().face(E::Closed, M::Wide).nod(2).dot(30, 27, b'C').dot(33, 26, b'C').dot(32, 29, b'C').stare(),
        _ => me().face(E::Wide, M::Shy).stare(),
    };
    Shiver, "shiver", 6, 10.0, round, |i| me()
        .across(pick(i, &[-1, 1]))
        .arms(A::Cross, A::Cross)
        .face(E::Squint, M::Frown)
        .dot(10, 8 + (i as i32 * 3) % 20, b'F')
        .dot(33, 4 + (i as i32 * 5) % 22, b'F')
        .dot(6, 20 + (i as i32 * 2) % 12, b'F');
    Hot, "it is hot", 10, 5.0, round, |i| me()
        .wearing(W::Salakot)
        .right(pick(i, &[A::Up, A::Wave]))
        .holding(T::Fan)
        .face(E::Squint, M::Open)
        .with(T::Drop, 14, 22 + (i as i32 % 3));
    Hiccup, "hiccup", 8, 6.0, round, |i| if i % 4 == 0 {
        me().hop(1).face(E::Wide, M::Open).with(T::Bang, 30, 14).stare()
    } else {
        me().face(E::Open, M::Line)
    };
    WalkAbout, "walk about", 16, 6.0, round, |i| {
        let there = i < 8;
        let step = if there { i as i32 } else { 15 - i as i32 };
        me().body(pick(i, &[B::Stride, B::Side])).across(-8 + step * 2).turned(!there)
    };
    Run, "run on the spot", 6, 10.0, round, |i| me()
        .body(pick(i, &[B::Step, B::Stand]))
        .arms(pick(i, &[A::Low, A::Up]), pick(i, &[A::Up, A::Low]))
        .hop(pick(i, &[1, 0]))
        .mouth(M::Open)
        .dot(12 - (i as i32 % 3), FLOOR, b'L');
    Watching, "watch you work", 12, 4.0, round, |i| me()
        .arms(A::Back, A::Back)
        .lean(-1)
        .face(if i % 6 == 5 { E::Open } else { E::Left }, M::Smile)
        .nod(i32::from(i == 8));
    Bored, "nothing to do", 10, 3.0, round, |i| me()
        .body(B::Sit)
        .arms(A::Low, A::Chin)
        .face(held(i, 5, &[E::Squint, E::Up]), M::Line)
        .with(T::Dots, 29, 20);

    // ---------------------------------------------------------------- how she greets
    Wave, "wave", 8, 6.0, round, |i| me().face(E::Happy, M::Grin).right(pick(i, &[A::Up, A::Wave]));
    BigWave, "wave with both arms", 8, 6.0, round, |i| me()
        .face(E::Happy, M::Wide)
        .arms(pick(i, &[A::Up, A::Wave]), pick(i, &[A::Wave, A::Up]))
        .hop(pick(i, &[0, 1]));
    ShyHello, "a shy hello", 8, 5.0, round, |i| me()
        .face(E::Left, M::Shy)
        .arms(A::Back, pick(i, &[A::Low, A::Out]));
    Bow, "bow", 10, 6.0, round, |i| {
        let nod = [0, 1, 3, 4, 4, 4, 3, 1, 0, 0][i as usize];
        me().arms(A::Front, A::Front).nod(nod).face(if nod > 1 { E::Closed } else { E::Open }, M::Smile)
    };
    Mano, "mano po", 10, 5.0, round, |i| match i {
        2..=6 => me().right(A::Brow).nod(2).face(E::Closed, M::Smile),
        _ => me().face(E::Happy, M::Smile).arms(A::Front, A::Front),
    };
    Salute, "salute", 8, 5.0, round, |i| me()
        .right(A::Brow)
        .hop(i32::from(i == 0))
        .mouth(if i < 4 { M::Line } else { M::Grin });
    Peace, "peace", 8, 5.0, round, |i| me()
        .right(A::Peace)
        .face(if i % 4 < 2 { E::Wink } else { E::Happy }, M::Grin)
        .with_if(i % 4 < 2, T::Star, 31, 20);
    ThumbsUp, "thumbs up", 8, 5.0, round, |i| me()
        .right(A::Thumb)
        .face(E::Happy, M::Grin)
        .with_if(i % 3 == 0, T::Star, 30, 24);
    Clap, "clap", 6, 9.0, round, |i| {
        let together = i % 2 == 1;
        let arm = if together { A::Clap } else { A::Front };
        let pose = me().arms(arm, arm).face(E::Happy, M::Grin);
        if together { pose.dot(21, 30, b'Y').dot(22, 29, b'Y').dot(20, 29, b'Y') } else { pose }
    };
    HeartHands, "send a heart", 10, 5.0, round, |i| me()
        .arms(A::Chest, A::Chest)
        .face(E::Heart, M::Grin)
        .with(T::Heart, 20, 10 - (i as i32 % 5))
        .with_if(i % 5 > 2, T::Heart, 28, 14)
        .stare();
    Wink, "wink", 8, 5.0, round, |i| me()
        .face(if (2..5).contains(&i) { E::Wink } else { E::Open }, M::Smirk)
        .with_if((2..5).contains(&i), T::Star, 28, 20)
        .stare();
    Welcome, "welcome", 10, 5.0, round, |i| {
        let arm = held(i, 2, &[A::Low, A::Out, A::Up, A::Up, A::Out]);
        me().arms(arm, arm).face(E::Happy, M::Wide).with_if(i % 5 > 2, T::Spark, 8, 18).with_if(i % 5 > 2, T::Spark, 33, 18)
    };
    Arrive, "arrive", 14, 9.0, once, |i| match i {
        0..=8 => me().body(pick(i, &[B::Stride, B::Side])).across(-27 + i as i32 * 3),
        9 => me().across(-1),
        _ => me().face(E::Happy, M::Grin).right(pick(i, &[A::Up, A::Wave])),
    };
    Leave, "leave", 14, 9.0, once, |i| match i {
        0..=3 => me().face(E::Happy, M::Grin).right(pick(i, &[A::Up, A::Wave])),
        _ => me().body(pick(i, &[B::Stride, B::Side])).across((i as i32 - 4) * 3),
    };
    FlagWave, "wave the flag", 8, 6.0, round, |i| me()
        .right(pick(i, &[A::Up, A::Wave]))
        .holding(T::Flag)
        .face(E::Happy, M::Grin);
    HighFive, "high five", 8, 7.0, round, |i| {
        let up = (2..5).contains(&(i % 8));
        me().right(if up { A::High } else { A::Up }).face(E::Happy, M::Wide).with_if(up, T::Spark, 26, 21)
    };
    Thanks, "salamat", 8, 5.0, round, |i| me()
        .arms(A::Chest, A::Chest)
        .face(E::Happy, M::Smile)
        .nod(pick(i, &[0, 1, 1, 0]))
        .with_if(i % 4 > 1, T::Heart, 30, 16);

    // ---------------------------------------------------------------- how she teaches
    Talk, "talk", 8, 9.0, round, |i| me().mouth(speaking(i));
    Explain, "explain", 12, 5.0, round, |i| {
        let (left, right) = held(i, 3, &[(A::Down, A::Low), (A::Low, A::Low), (A::Low, A::Out), (A::Down, A::Down)]);
        me().arms(left, right).mouth(speaking(i))
    };
    Point, "point", 8, 5.0, round, |i| me().right(A::Point).face(E::Right, speaking(i));
    PointUp, "point up", 8, 5.0, round, |i| me()
        .right(A::High)
        .face(E::Up, speaking(i))
        .with_if(i % 4 < 2, T::Star, 26, 14);
    Present, "show Ohm's law", 10, 4.0, round, |i| me()
        .carrying(T::Formula)
        .mouth(speaking(i))
        .hop(i32::from(i == 0));
    Read, "read", 10, 4.0, round, |i| me()
        .carrying(T::Book)
        .nod(1)
        .face(held(i, 3, &[E::Left, E::Right]), M::Smile);
    Write, "write notes", 10, 6.0, round, |i| me()
        .left(A::Front)
        .holding_left(T::Clipboard)
        .right(pick(i, &[A::Chest, A::Front]))
        .holding(T::Pencil)
        .face(E::Left, M::Line)
        .nod(1);
    Listen, "listen", 8, 4.0, round, |i| me()
        .right(A::Ear)
        .lean(1)
        .face(E::Right, M::Smile)
        .dot(36 - (i as i32 % 4) * 2, 22, b'C')
        .dot(38 - (i as i32 % 4) * 2, 20, b'C');
    Nod, "nod", 8, 8.0, round, |i| me().face(E::Happy, M::Smile).nod(pick(i, &[0, 1, 2, 1]));
    ShakeHead, "shake her head", 8, 8.0, round, |i| me().face(E::Closed, M::Line).lean(pick(i, &[-1, 0, 1, 0]));
    Shrug, "shrug", 8, 5.0, round, |i| if (2..7).contains(&i) {
        me().arms(A::Shrug, A::Shrug).face(E::Up, M::Line).with(T::Question, 30, 12)
    } else {
        me().face(E::Open, M::Line)
    };
    Shush, "shush", 8, 4.0, round, |i| me()
        .right(A::Mouth)
        .eyes(if i % 8 > 4 { E::Wink } else { E::Open })
        .stare();
    Tip, "a tip", 10, 5.0, round, |i| me()
        .right(A::High)
        .face(E::Happy, M::Grin)
        .with(if i == 0 || i == 2 { T::BulbOff } else { T::BulbOn }, 20, 8);
    Count, "count", 12, 4.0, round, |i| {
        let mut pose = me().right(A::Up).mouth(speaking(i));
        for finger in 0..=(i / 4) as i32 {
            pose = pose.dot(28 + finger * 2, 23, b'Y').dot(28 + finger * 2, 22, b'Y');
        }
        pose
    };
    Chalk, "write on the board", 14, 5.0, round, |i| match i {
        0..=8 => me()
            .body(B::Back)
            .across(-6)
            .right(A::Up)
            .with(T::Chalkboard, 30, 16)
            .line(32, 19, (i as i32 + 1).min(7), b'W')
            .line(32, 21, (i as i32 - 3).clamp(0, 5), b'W'),
        _ => me()
            .across(-6)
            .right(A::Point)
            .face(E::Right, speaking(i))
            .with(T::Chalkboard, 30, 16)
            .line(32, 19, 7, b'W')
            .line(32, 21, 5, b'W'),
    };
    Quiz, "ask a question", 8, 5.0, round, |i| me()
        .carrying(T::Card)
        .face(E::Open, M::Smirk)
        .lean(pick(i, &[0, 0, 1, 1, 0, 0, -1, -1]));
    Teach, "teach from the book", 10, 5.0, round, |i| me()
        .left(A::Front)
        .holding_left(T::Book)
        .right(held(i, 3, &[A::High, A::Out]))
        .mouth(speaking(i));

    // ---------------------------------------------------------------- how she thinks
    Think, "think", 10, 4.0, round, |i| me()
        .right(A::Chin)
        .face(E::Up, M::Smirk)
        .with(T::Question, 30, 12 + i32::from(i % 4 < 2));
    Idea, "an idea", 10, 6.0, round, |i| if i < 4 {
        me().right(A::Chin).face(E::Up, M::Smirk).with(T::BulbOff, 20, 8)
    } else {
        me().right(A::High)
            .face(if i < 6 { E::Wide } else { E::Star }, M::Wide)
            .hop(i32::from(i == 4))
            .with(T::BulbOn, 20, 8)
            .with_if(i % 2 == 0, T::Spark, 14, 8)
            .with_if(i % 2 == 1, T::Spark, 27, 6)
            .stare()
    };
    Confused, "confused", 8, 5.0, round, |i| {
        let left = i % 4 < 2;
        me().face(if left { E::Left } else { E::Right }, M::Frown)
            .lean(if left { -1 } else { 1 })
            .with(T::Question, if left { 10 } else { 31 }, 12)
    };
    Calculate, "calculate", 10, 6.0, round, |i| me()
        .left(A::Front)
        .holding_left(T::Calculator)
        .right(pick(i, &[A::Chest, A::Front]))
        .face(E::Squint, M::Line)
        .dot(30 + (i as i32 % 3) * 2, 16, b'E')
        .dot(31 + (i as i32 % 2) * 2, 18, b'E');
    Search, "search", 10, 5.0, round, |i| me()
        .right(held(i, 2, &[A::Out, A::Point, A::Out, A::Low, A::Low]))
        .holding(T::Magnifier)
        .face(E::Right, M::Line)
        .nod(1);
    Doubt, "not so sure", 8, 4.0, round, |i| me()
        .arms(A::Cross, A::Cross)
        .face(E::Squint, M::Smirk)
        .lean(pick(i, &[0, 0, 1, 1]))
        .with(T::Dots, 29, 16);
    Focus, "set her mind to it", 8, 5.0, round, |i| me()
        .arms(A::Hip, A::Hip)
        .face(E::Fierce, M::Line)
        .with_if(i % 4 < 2, T::Spark, 28, 20);
    Eureka, "eureka", 8, 9.0, round, |i| me()
        .arms(A::High, A::High)
        .face(E::Star, M::Wide)
        .hop(pick(i, &[0, 2, 4, 4, 2, 0, 0, 0]))
        .with(T::BulbOn, 31, 6)
        .with_if(i % 2 == 0, T::Spark, 8, 10)
        .stare();
    Compare, "compare two parts", 10, 4.0, round, |i| me()
        .arms(A::Up, A::Up)
        .holding_left(T::Resistor)
        .holding(T::LedOff)
        .face(if i < 5 { E::Left } else { E::Right }, M::Line);
    Ponder, "walk up and down in thought", 16, 6.0, round, |i| {
        let there = i < 8;
        let step = if there { i as i32 } else { 15 - i as i32 };
        let across = -7 + step * 2;
        me().body(pick(i, &[B::Stride, B::Side]))
            .right(A::Back)
            .across(across)
            .turned(!there)
            .with(T::Question, MIDDLE + if there { across + 6 } else { -across - 9 }, 9)
    };
    Plan, "read a plan", 10, 4.0, round, |i| me()
        .carrying(T::Scroll)
        .nod(1)
        .face(held(i, 3, &[E::Left, E::Right, E::Up]), if i > 6 { M::Smile } else { M::Line });

    // ---------------------------------------------------------------- at the bench
    Solder, "solder", 10, 7.0, round, |i| me()
        .wearing(W::Goggles)
        .left(A::Front)
        .holding_left(T::Board)
        .right(pick(i, &[A::Low, A::Low, A::Chest]))
        .holding(T::Iron)
        .mouth(M::Line)
        .with(T::Smoke, 22 + (i as i32 % 2), 24 - (i as i32 % 5) * 2)
        .dot(22, 31, if i % 2 == 0 { b'Y' } else { b'F' });
    Measure, "measure with the meter", 10, 5.0, round, |i| me()
        .carrying(T::Meter)
        .face(held(i, 3, &[E::Left, E::Right]), M::Line)
        .nod(1)
        .dot(21 + (i as i32 % 3), 28, b'k')
        .line(26, 33, 4, b'R')
        .dot(30, 34, b'R')
        .line(14, 33, 4, b'A')
        .dot(13, 34, b'A');
    Scope, "watch the oscilloscope", 8, 8.0, round, |i| me()
        .across(-6)
        .right(A::Point)
        .face(E::Right, speaking(i / 2))
        .with(pick(i, &[T::ScopeOne, T::ScopeTwo]), 31, 26);
    Resistor, "hold a resistor", 8, 4.0, round, |i| me()
        .right(A::Up)
        .holding(T::Resistor)
        .face(E::Right, if i % 4 < 2 { M::Smile } else { M::Open })
        .glint(i % 4 == 0);
    Led, "light an LED", 10, 5.0, round, |i| {
        let lit = i % 5 > 1;
        let pose = me().right(A::Up).holding(if lit { T::LedOn } else { T::LedOff });
        if lit {
            pose.face(E::Star, M::Wide).dot(27, 21, b'I').dot(31, 21, b'I').dot(29, 19, b'I').dot(27, 25, b'I').dot(31, 25, b'I').stare()
        } else {
            pose.face(E::Right, M::Smile)
        }
    };
    Battery, "hold a battery", 8, 5.0, round, |i| me()
        .right(A::Up)
        .holding(T::Battery)
        .face(E::Happy, M::Grin)
        .with_if(i % 4 < 2, T::Bolt, 33, 16);
    Capacitor, "charge a capacitor", 10, 5.0, round, |i| {
        let full = i >= 7;
        let mut pose = me().right(A::Up).holding(T::Capacitor).face(if full { E::Wide } else { E::Right }, if full { M::Open } else { M::Line });
        for charge in 0..(i as i32).min(6) {
            pose = pose.dot(33, 26 - charge, b'Y');
        }
        pose.with_if(full, T::Spark, 32, 16)
    };
    Chip, "hold a chip", 8, 5.0, round, |i| me()
        .carrying(T::Chip)
        .face(E::Wide, M::Smile)
        .dot(18 + (i as i32 * 3) % 9, 12 - (i as i32 % 4), b'E')
        .dot(20 + (i as i32 * 5) % 7, 9 - (i as i32 % 3), b'E')
        .dot(24 - (i as i32 * 2) % 6, 6 + (i as i32 % 2), b'E');
    Diode, "one way only", 10, 6.0, round, |i| {
        let pose = me().carrying(T::Diode).face(E::Right, M::Smirk);
        if i < 5 {
            // What goes the right way gets through.
            pose.dot(12 + i as i32 * 4, 29, b'Y').dot(13 + i as i32 * 4, 29, b'Y')
        } else {
            // What comes the other way is stopped.
            let at = (36 - (i as i32 - 5) * 3).max(27);
            pose.dot(at, 29, b'R').dot(at + 1, 29, b'R').with_if(i > 7, T::Cross, 28, 23)
        }
    };
    Transistor, "hold a transistor", 8, 5.0, round, |i| me()
        .right(A::Up)
        .holding(T::Transistor)
        .left(A::Low)
        .face(E::Right, speaking(i));
    Coil, "hold a coil", 8, 5.0, round, |i| rings(
        me().right(A::Up).holding(T::Coil).face(E::Right, M::Smile),
        29,
        25,
        i / 2,
        b'V',
    );
    Crystal, "a crystal ticks", 8, 8.0, round, |i| me()
        .right(A::Up)
        .holding(T::Crystal)
        .face(E::Right, M::Smile)
        .nod(pick(i, &[0, 1]))
        .dot(if i % 2 == 0 { 26 } else { 32 }, 22, b'C')
        .dot(if i % 2 == 0 { 25 } else { 33 }, 21, b'C');
    Switch, "throw a switch", 8, 5.0, round, |i| {
        let on = i >= 4;
        me().right(if on { A::Low } else { A::Reach })
            .face(if on { E::Happy } else { E::Right }, if on { M::Grin } else { M::Line })
            .with(if on { T::SwitchOn } else { T::SwitchOff }, 30, 37)
            .with(if on { T::LedOn } else { T::LedOff }, 38, 36)
            .with_if(on && i % 2 == 0, T::Star, 37, 31)
    };
    Wire, "draw a wire", 10, 6.0, round, |i| me()
        .across(-6)
        .right(held(i, 3, &[A::Out, A::Point, A::Point]))
        .face(E::Right, M::Line)
        .dot(28, 31, b'L')
        .dot(41, 31, b'L')
        .line(29, 31, (i as i32 * 2).min(12), b'Y')
        .with_if(i > 6, T::Spark, 39, 27);
    Breadboard, "build on a breadboard", 10, 5.0, round, |i| {
        let mut pose = me().carrying(T::Breadboard).face(if i > 6 { E::Happy } else { E::Left }, if i > 6 { M::Grin } else { M::Line });
        for (step, (x, key)) in [(19, b'R'), (21, b'E'), (23, b'Y'), (25, b'Z')].into_iter().enumerate() {
            if i as usize > step * 2 {
                pose = pose.dot(x, 28, key).dot(x, 27, key);
            }
        }
        pose
    };
    Code, "write a program", 10, 7.0, round, |i| me()
        .body(B::Sit)
        .arms(pick(i, &[A::Front, A::Clap]), pick(i, &[A::Clap, A::Front]))
        .face(if i > 7 { E::Happy } else { E::Squint }, if i > 7 { M::Grin } else { M::Line })
        .with(pick(i, &[T::Laptop, T::LaptopBusy]), MIDDLE - 5, FLOOR - 5);
    Upload, "upload a program", 12, 6.0, round, |i| {
        let done = i >= 9;
        let mut pose = me()
            .face(if done { E::Happy } else if i < 4 { E::Left } else { E::Right }, if done { M::Grin } else { M::Open })
            .with(T::Laptop, 1, FLOOR - 5)
            .with(T::Board, 36, FLOOR - 4);
        if !done {
            let at = 11 + i as i32 * 3;
            pose = pose.dot(at, FLOOR - 8, b'C').dot(at + 1, FLOOR - 8, b'C').dot(at - 3, FLOOR - 8, b'Z');
        }
        pose.with_if(done, T::Check, 36, FLOOR - 10)
    };
    Antenna, "hold up an antenna", 8, 6.0, round, |i| rings(
        me().right(A::Up).holding(T::Antenna).face(E::Up, M::Smile),
        29,
        18,
        i / 2,
        b'C',
    );
    Radio, "listen to the radio", 10, 5.0, round, |i| me()
        .wearing(W::Headphones)
        .right(A::Reach)
        .lean(pick(i, &[0, 1, 0, -1]))
        .face(E::Happy, M::Smile)
        .with(T::Knob, 30, 36)
        .with(T::Note, if i % 4 < 2 { 31 } else { 8 }, 12 - (i as i32 % 3));
    Morse, "send the letter K", 12, 7.0, round, |i| {
        let down = matches!(i, 0..=2 | 4 | 6..=8);
        me().right(if down { A::Reach } else { A::Low })
            .face(E::Right, M::Line)
            .with(T::Key, 30, 38)
            .line(14, 8, if i >= 1 { 5 } else { 0 }, b'W')
            .line(21, 8, if i >= 4 { 2 } else { 0 }, b'Y')
            .line(25, 8, if i >= 7 { 5 } else { 0 }, b'W')
            .with_if(i >= 10, T::Star, 32, 6)
    };
    Smith, "draw a Smith chart", 14, 6.0, round, |i| {
        // A circle, a point at a time, and then the point in its middle: matched.
        const CIRCLE: [(i32, i32); 12] = [
            (5, 0), (4, -3), (2, -5), (0, -5), (-3, -4), (-5, -2), (-5, 0), (-4, 3), (-2, 5), (0, 5), (3, 4), (5, 2),
        ];
        let mut pose = me().across(-7).right(A::Point).face(E::Right, M::Line);
        for (dx, dy) in CIRCLE.iter().take(i as usize + 1) {
            pose = pose.dot(36 + dx, 24 + dy, b'C');
        }
        if i >= 11 {
            pose = pose.line(31, 24, 11, b'A').dot(36, 24, b'Y').dot(37, 24, b'Y').mouth(M::Grin);
        }
        pose
    };
    Thermal, "take the temperature", 10, 5.0, round, |i| {
        let hot = i >= 5;
        me().right(A::Up)
            .holding(if hot { T::ThermometerHot } else { T::Thermometer })
            .face(if hot { E::Wide } else { E::Right }, if hot { M::Open } else { M::Line })
            .with_if(hot, T::Drop, 14, 22 + (i as i32 % 2))
            .with_if(hot && i % 2 == 0, T::Puff, 31, 14)
    };
    ThreeD, "look at it in 3D", 8, 5.0, round, |i| me()
        .wearing(W::Glasses)
        .carrying(T::Board)
        .mouth(M::Wide)
        .lean(pick(i, &[-1, -1, 0, 1, 1, 0]))
        .with_if(i % 4 < 2, T::Star, 30, 16);
    Buzzer, "a buzzer sounds", 8, 8.0, round, |i| me()
        .arms(A::Ear, A::Ear)
        .face(E::Squint, pick(i, &[M::Frown, M::Teeth]))
        .with(T::Buzzer, 33, 37)
        .with(T::Note, 33 + (i as i32 % 2) * 3, 26 - (i as i32 % 4) * 2);
    Remote, "use the remote", 10, 6.0, round, |i| {
        let there = i >= 6;
        let mut pose = me().across(-7).right(A::Point).holding(T::Remote).face(E::Right, M::Smile).with(T::Eye, 40, 28);
        if !there {
            pose = pose.dot(29 + i as i32 * 2, 30, b'I').dot(27 + i as i32 * 2, 30, b'I');
        }
        pose.with_if(there, T::Star, 39, 23)
    };
    Screen, "a little screen says hello", 8, 4.0, round, |i| me()
        .carrying(if i % 4 == 3 { T::ScreenBlink } else { T::ScreenSmile })
        .face(E::Happy, M::Grin);
    Fix, "fix it", 8, 7.0, round, |i| me()
        .left(A::Front)
        .holding_left(T::Board)
        .right(pick(i, &[A::Low, A::Chest]))
        .holding(T::Screwdriver)
        .face(E::Squint, M::Line)
        .dot(21, 31, if i % 2 == 0 { b'Y' } else { b'.' });
    PlugIn, "plug it in", 8, 5.0, round, |i| {
        let plugged = i >= 4;
        me().across(-6)
            .right(if plugged { A::Point } else { A::Out })
            .holding(T::Plug)
            .face(E::Right, if plugged { M::Grin } else { M::Line })
            .with(T::Board, 34, 28)
            .with_if(plugged && i % 2 == 0, T::Star, 36, 23)
            .dot(37, 30, if plugged { b'E' } else { b'A' })
    };
    PowerOn, "the light comes on", 8, 6.0, round, |i| {
        let on = i >= 3;
        let arm = if on { A::High } else { A::Down };
        let mut pose = me().arms(arm, arm).face(if on { E::Star } else { E::Up }, if on { M::Wide } else { M::Line }).with(if on { T::BulbOn } else { T::BulbOff }, 20, 6);
        if on && i % 2 == 0 {
            pose = pose.dot(18, 8, b'Y').dot(25, 8, b'Y').dot(19, 5, b'Y').dot(24, 5, b'Y').dot(22, 4, b'Y');
        }
        pose.stare()
    };
    Signal, "draw a wave in the air", 12, 7.0, round, |i| {
        const WAVE: [i32; 12] = [0, -2, -3, -2, 0, 2, 3, 2, 0, -2, -3, -2];
        let mut pose = me().across(-7).right(pick(i, &[A::Out, A::Up, A::Up, A::Out, A::Low, A::Low])).face(E::Right, M::Smile);
        for (step, rise) in WAVE.iter().take(i as usize + 1).enumerate() {
            pose = pose.dot(30 + step as i32, 26 + rise, b'E');
        }
        pose
    };
    Ohm, "the sign of the ohm", 8, 4.0, round, |i| me()
        .carrying(T::Omega)
        .face(E::Happy, M::Grin)
        .hop(i32::from(i % 4 == 0));
    Blow, "blow the smoke away", 8, 6.0, round, |i| me()
        .across(-6)
        .lean(1)
        .face(E::Squint, M::Whistle)
        .with(T::Board, 32, FLOOR - 4)
        .with(T::Smoke, 33 + i as i32, FLOOR - 9 - (i as i32 % 3));
    Charge, "wait for it to charge", 10, 4.0, round, |i| {
        let full = i >= 8;
        me().body(if full { B::Stand } else { pick(i, &[B::Stand, B::Tap]) })
            .arms(A::Hip, A::Hip)
            .face(if full { E::Happy } else { E::Right }, if full { M::Grin } else { M::Line })
            .with(T::Battery, 32, 30)
            .line(33, 28, ((i as i32 + 1) / 2).min(4), b'E')
            .with_if(full, T::Star, 34, 23)
    };

    // ---------------------------------------------------------------- what she feels
    Cheer, "cheer", 6, 11.0, round, |i| me()
        .arms(A::High, A::High)
        .face(E::Star, M::Wide)
        .hop(pick(i, &[0, 1, 2, 2, 1, 0]))
        .with(if i < 3 { T::Spark } else { T::Star }, 8, 12)
        .with(if i < 3 { T::Star } else { T::Spark }, 33, 9)
        .with_if(i % 2 == 0, T::Spark, 34, 22)
        .stare();
    Jump, "jump for joy", 8, 10.0, round, |i| {
        let hop = pick(i, &[0, 2, 4, 5, 5, 4, 2, 0]);
        let arm = if hop > 1 { A::High } else { A::Out };
        me().arms(arm, arm).face(E::Happy, M::Wide).hop(hop).body(if hop == 0 { B::Crouch } else { B::Step })
    };
    Dance, "dance", 8, 6.0, round, |i| me()
        .body(pick(i, &[B::Step, B::Stand]))
        .arms(held(i, 2, &[A::Up, A::Hip]), held(i, 2, &[A::Hip, A::Up]))
        .lean(held(i, 2, &[-1, 1]))
        .face(E::Happy, M::Grin)
        .with(T::Note, if i % 4 < 2 { 32 } else { 7 }, 12);
    Tinikling, "tinikling", 8, 7.0, round, |i| {
        // Two bamboo poles are clapped together and apart; she is in the air when they close.
        let closed = i % 4 >= 2;
        let pose = me().arms(A::Hip, A::Hip).face(E::Happy, M::Grin);
        if closed {
            pose.hop(4).body(B::Step).with(T::Pole, 9, FLOOR - 1).with(T::Pole, 9, FLOOR)
        } else {
            pose.body(pick(i, &[B::Stand, B::Step])).with(T::Pole, 9, FLOOR - 5).with(T::Pole, 9, FLOOR)
        }
    };
    Proud, "proud", 8, 4.0, round, |i| me()
        .arms(A::Hip, A::Hip)
        .face(E::Squint, M::Smirk)
        .with_if(i % 4 < 2, T::Star, 29, 17);
    Laugh, "laugh", 6, 9.0, round, |i| me()
        .arms(A::Hip, A::Hip)
        .face(E::Happy, pick(i, &[M::Wide, M::Teeth]))
        .nod(pick(i, &[0, 1]));
    Giggle, "giggle", 8, 7.0, round, |i| me()
        .right(A::Mouth)
        .face(E::Happy, M::Shy)
        .hop(i32::from(i % 4 == 2));
    Wow, "wow", 8, 5.0, round, |i| me()
        .arms(A::Out, A::Out)
        .face(E::Wide, M::Open)
        .hop(i32::from(i == 0))
        .with_if(i % 2 == 0, T::Bang, 31, 12)
        .stare();
    Amazed, "amazed", 8, 5.0, round, |i| me()
        .arms(A::Chin, A::Chin)
        .face(E::Star, M::Wide)
        .with(if i % 2 == 0 { T::Spark } else { T::Star }, 9, 14)
        .with(if i % 2 == 0 { T::Star } else { T::Spark }, 32, 12)
        .stare();
    Love, "love it", 10, 5.0, round, |i| me()
        .arms(A::Chest, A::Chest)
        .face(E::Heart, M::Grin)
        .with(T::Heart, 9, 20 - i as i32)
        .with(T::Heart, 32, 24 - i as i32)
        .with_if(i > 4, T::Heart, 20, 12 - (i as i32 - 5))
        .stare();
    Shy, "shy", 8, 4.0, round, |i| me()
        .arms(A::Back, A::Back)
        .face(E::Left, M::Shy)
        .lean(pick(i, &[0, -1, -1, 0]));
    Oops, "oops", 8, 5.0, round, |i| me()
        .right(A::Ear)
        .face(E::Wide, M::Line)
        .with(T::Drop, 14, 20 + (i as i32 % 4))
        .stare();
    Worry, "worry", 8, 5.0, round, |i| me()
        .left(A::Chest)
        .mouth(M::Frown)
        .with_if(i % 2 == 0, T::Bolt, 31, 14);
    Zap, "a shock", 8, 12.0, round, |i| me()
        .wearing(W::Frizz)
        .across(pick(i, &[-1, 1]))
        .arms(A::Out, A::Out)
        .face(pick(i, &[E::Dizzy, E::DizzyToo]), M::Wide)
        .with_if(i % 2 == 0, T::Bolt, 6, 14)
        .with_if(i % 2 == 1, T::Bolt, 34, 18)
        .with_if(i % 2 == 0, T::Bolt, 35, 30)
        .stare();
    Singed, "singed", 10, 4.0, round, |i| me()
        .wearing(W::Frizz)
        .face(if i % 5 == 4 { E::Closed } else { E::Wide }, M::Soot)
        .with(T::Smoke, 20 + (i as i32 % 2), 10 - (i as i32 % 5))
        .with(T::Smoke, 25 - (i as i32 % 2), 8 - (i as i32 % 4))
        .stare();
    Sad, "sad", 8, 4.0, round, |i| me()
        .face(E::Closed, M::Frown)
        .nod(1)
        .dot(18, 27 + (i as i32 % 4) * 2, b'C')
        .stare();
    Cry, "cry", 6, 8.0, round, |i| me()
        .arms(A::Chin, A::Chin)
        .face(E::Squint, M::Cry)
        .dot(15, 28 + (i as i32 % 3) * 3, b'C')
        .dot(28, 29 + ((i as i32 + 1) % 3) * 3, b'C');
    Pout, "pout", 8, 4.0, round, |i| me()
        .arms(A::Cross, A::Cross)
        .face(if i < 4 { E::Left } else { E::Closed }, M::Pout)
        .lean(if i < 4 { 0 } else { -1 })
        .stare();
    Angry, "cross", 6, 8.0, round, |i| me()
        .body(pick(i, &[B::Stand, B::Tap]))
        .arms(A::Hip, A::Hip)
        .face(E::Fierce, M::Frown)
        .with_if(i % 2 == 0, T::Puff, 10, 15)
        .with_if(i % 2 == 1, T::Puff, 30, 15);
    Facepalm, "oh no", 8, 5.0, round, |i| me()
        .right(A::Brow)
        .face(E::Closed, M::Line)
        .nod(1)
        .with_if(i > 2, T::Drop, 14, 21)
        .stare();
    Relief, "phew", 8, 5.0, round, |i| if i < 4 {
        me().right(A::Brow).face(E::Closed, M::Open).with(T::Drop, 30 + i as i32, 19 - i as i32).stare()
    } else {
        me().face(E::Happy, M::Smile)
    };
    Dizzy, "dizzy", 8, 7.0, round, |i| {
        let (x, y) = pick(i, &[(14, 10), (20, 7), (27, 10), (20, 12)]);
        let (x2, y2) = pick(i + 2, &[(14, 10), (20, 7), (27, 10), (20, 12)]);
        me().face(pick(i, &[E::Dizzy, E::DizzyToo]), M::Frown)
            .lean(pick(i, &[-1, 0, 1, 0]))
            .with(T::Star, x, y)
            .with(T::Star, x2, y2)
            .stare()
    };
    Scared, "scared", 6, 10.0, round, |i| me()
        .body(B::Crouch)
        .across(pick(i, &[-1, 1]))
        .arms(A::Chest, A::Chest)
        .face(E::Wide, M::Wide)
        .stare();
    Success, "it works", 8, 5.0, round, |i| me()
        .across(-5)
        .right(A::Thumb)
        .face(E::Happy, M::Grin)
        .with(T::Check, 31, 14 - i32::from(i % 4 < 2))
        .with_if(i % 4 < 2, T::Star, 37, 9);
    Fail, "it does not work", 8, 5.0, round, |i| me()
        .across(-5)
        .arms(A::Shrug, A::Shrug)
        .face(E::Up, M::Frown)
        .with(T::Cross, 32, 13 + i32::from(i % 4 < 2));
    Prize, "a prize", 8, 5.0, round, |i| me()
        .right(A::Up)
        .holding(T::Trophy)
        .face(E::Star, M::Wide)
        .hop(i32::from(i % 4 == 0))
        .with_if(i % 2 == 0, T::Spark, 33, 14)
        .stare();
    Graduate, "graduate", 10, 5.0, round, |i| confetti(
        me().wearing(W::Mortarboard)
            .left(A::Up)
            .holding_left(T::Scroll)
            .right(pick(i, &[A::Up, A::Wave]))
            .face(E::Happy, M::Wide),
        i,
    );
    Confetti, "confetti", 8, 8.0, round, |i| confetti(
        me().arms(A::High, A::High).face(E::Happy, M::Wide).hop(pick(i, &[0, 1, 1, 0])),
        i,
    );
    Crowned, "queen of the lab", 8, 4.0, round, |i| me()
        .wearing(W::Crown)
        .arms(A::Hip, A::Hip)
        .face(E::Squint, M::Smirk)
        .with_if(i % 4 < 2, T::Spark, 29, 13);

    // ---------------------------------------------------------------- the application's business
    Loading, "wait for it", 8, 8.0, round, |i| me()
        .across(-5)
        .body(held(i, 2, &[B::Stand, B::Tap]))
        .face(E::Right, M::Line)
        .with(pick(i, &[T::GearOne, T::GearTwo]), 31, 20)
        .with(pick(i, &[T::GearTwo, T::GearOne]), 36, 24);
    Saving, "save", 8, 6.0, round, |i| me()
        .right(held(i, 2, &[A::Low, A::Out, A::Up, A::Up]))
        .holding(T::Disk)
        .face(E::Right, M::Smile)
        .with_if(i > 5, T::Star, 33, 16);
    Saved, "saved", 8, 5.0, round, |i| me()
        .across(-5)
        .right(A::Thumb)
        .face(E::Happy, M::Grin)
        .with(T::Disk, 31, 20)
        .with(T::Check, 32, 13 - i32::from(i % 4 < 2));
    OpenFile, "open a file", 8, 6.0, round, |i| me()
        .carrying(T::Folder)
        .face(E::Up, M::Grin)
        .dot(20, 22 - i as i32 * 2, b'W')
        .dot(21, 22 - i as i32 * 2, b'W')
        .dot(24, 24 - i as i32 * 2, b'W')
        .dot(25, 24 - i as i32 * 2, b'W');
    Delete, "throw it away", 10, 6.0, round, |i| {
        let pose = me().across(-5).with(T::Bin, 33, FLOOR - 4);
        match i {
            0..=2 => pose.right(A::Up).holding(T::Resistor).face(E::Right, M::Line),
            3..=4 => pose.right(A::Out).holding(T::Resistor).face(E::Right, M::Line),
            5..=6 => pose.right(A::Out).face(E::Right, M::Open).line(32, FLOOR - 8 + (i as i32 - 5) * 2, 6, b'd'),
            _ => pose.right(pick(i, &[A::Up, A::Wave])).face(E::Happy, M::Smirk),
        }
    };
    Undo, "take it back", 8, 7.0, round, |i| me()
        .across(pick(i, &[0, 1, 2, 3, 3, 2, 1, 0]))
        .face(E::Left, M::Open)
        .with(T::ArrowLeft, 8 - (i as i32 % 4), 20);
    Redo, "do it again", 8, 7.0, round, |i| me()
        .across(pick(i, &[0, -1, -2, -3, -3, -2, -1, 0]))
        .face(E::Right, M::Open)
        .with(T::ArrowRight, 31 + (i as i32 % 4), 20);
    Mute, "sound off", 8, 4.0, round, |i| me()
        .across(-5)
        .right(A::Mouth)
        .eyes(if i % 4 > 1 { E::Wink } else { E::Open })
        .with(T::SpeakerOff, 31, 18)
        .stare();
    SoundOn, "sound on", 8, 6.0, round, |i| me()
        .across(-5)
        .right(A::Ear)
        .face(E::Happy, M::Grin)
        .with(T::Speaker, 31, 20)
        .dot(35 + (i as i32 % 3) * 2, 20, b'C')
        .dot(35 + (i as i32 % 3) * 2, 22, b'C')
        .dot(35 + (i as i32 % 3) * 2, 24, b'C');
    Ready, "ready", 8, 6.0, round, |i| {
        let up = i % 4 >= 2;
        let arm = if up { A::Up } else { A::Hip };
        me().arms(arm, arm).face(E::Fierce, M::Grin).hop(i32::from(up)).with_if(up, T::Spark, 32, 14)
    };
    Checklist, "tick the list", 12, 5.0, round, |i| me()
        .across(-5)
        .left(A::Front)
        .holding_left(T::Clipboard)
        .right(pick(i, &[A::Chest, A::Front]))
        .holding(T::Pencil)
        .face(E::Left, M::Smile)
        .with_if(i >= 3, T::Check, 31, 12)
        .with_if(i >= 6, T::Check, 31, 18)
        .with_if(i >= 9, T::Check, 31, 24);
    MilkTea, "milk tea", 10, 5.0, round, |i| {
        let sip = (3..7).contains(&i);
        me().right(if sip { A::Chin } else { A::Low })
            .holding(T::Cup)
            .face(if sip { E::Happy } else { E::Open }, if sip { M::Puff } else { M::Smile })
    };
    Snack, "fish balls", 10, 5.0, round, |i| {
        let bite = (2..6).contains(&i);
        me().right(if bite { A::Chin } else { A::Up })
            .holding(T::Stick)
            .face(E::Happy, if bite { pick(i, &[M::Puff, M::Open]) } else { M::Smile })
    };
    Selfie, "selfie", 8, 5.0, round, |i| me()
        .left(A::Peace)
        .right(A::Up)
        .holding(T::Phone)
        .face(if i > 2 { E::Wink } else { E::Open }, M::Grin)
        .with_if(i == 4, T::Spark, 28, 19)
        .stare();
    Message, "read a message", 8, 4.0, round, |i| me()
        .carrying(T::Phone)
        .nod(1)
        .face(E::Squint, if i > 4 { M::Grin } else { M::Smile });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ink, Sprite, HIGH, WIDE};
    use std::collections::HashSet;

    #[test]
    fn there_are_more_than_a_hundred_and_no_two_are_named_alike() {
        assert!(Act::ALL.len() >= 100, "only {}", Act::ALL.len());
        let names: HashSet<&str> = Act::ALL.iter().map(|act| act.name()).collect();
        assert_eq!(names.len(), Act::ALL.len());
        for act in Act::ALL {
            assert_eq!(Act::named(act.name()), Some(*act));
        }
    }

    #[test]
    fn no_two_films_show_the_same_pictures() {
        // A film is told apart from every other by what is seen in it.
        let mut seen: HashSet<Vec<[[u8; WIDE]; HIGH]>> = HashSet::new();
        for act in Act::ALL {
            let film = act.film();
            let pictures: Vec<_> = (0..film.frames).map(|index| Sprite::of(&film.frame(index)).cells).collect();
            assert!(seen.insert(pictures), "{} is the same as another", film.name);
        }
    }

    #[test]
    fn every_picture_of_every_film_can_be_drawn() {
        for act in Act::ALL {
            let film = act.film();
            assert!(film.frames > 0 && film.fps > 0.0, "{}", film.name);
            let mut changes = false;
            let first = Sprite::of(&film.frame(0));
            for index in 0..film.frames {
                let sprite = Sprite::of(&film.frame(index));
                changes |= sprite != first;
                for row in &sprite.cells {
                    for key in row {
                        assert!(*key == 0 || ink(*key).is_some(), "{}: no colour for {}", film.name, *key as char);
                    }
                }
                // Nothing of it is cut off at the top.
                assert!(sprite.cells[0].iter().all(|key| *key == 0), "{} reaches the top", film.name);
            }
            assert!(changes, "{} does not move", film.name);
        }
    }

    #[test]
    fn she_blinks_in_a_film_and_a_film_played_once_stops() {
        let blinks = (0..400).filter(|step| Act::Idle.pose(f64::from(*step) * 0.02).eyes == E::Closed).count();
        assert!(blinks > 0 && blinks < 60, "{blinks}");
        let film = Act::Arrive.film();
        assert!(film.once);
        assert_eq!(Act::Arrive.pose(100.0), {
            let mut last = film.frame(film.frames - 1);
            last.glint = Act::Arrive.pose(100.0).glint;
            last.eyes = Act::Arrive.pose(100.0).eyes;
            last
        });
        assert!(Act::Arrive.over(film.seconds()) && !Act::Arrive.over(0.1));
    }
}
