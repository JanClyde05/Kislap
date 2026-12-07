//! Kisla, the girl who shows the lab to its students.
//!
//! Her name is the name of the application with its last letter left off, as Rami's is made
//! from RAMS. She is a Filipina: black hair that falls behind her shoulders, a warm brown
//! skin, and the colours of the flag in what she wears, white, red and blue. What is gold on
//! her is the spark the application is named after: the sun in her hair, which glints, the
//! ends of her hair, the pendant that is the dot of the mark, and the spark that stands over
//! her head.
//!
//! She is drawn as Rami is: in pixels, from small sprites and a palette, so that she is the
//! same girl at every size and in everything she does. A [`Pose`] is how she stands at a
//! moment: her body, her face, her arms, what she holds and wears, and what is around her.
//! [`Sprite::of`] turns a pose into her picture. An [`Act`] is a short film of her, and
//! there are more than a hundred: `films.rs` has them all.
//!
//! Nothing here knows how a picture gets on a screen: the application paints the pixels,
//! and `examples/sheet.rs` writes them to files to be looked at.

mod films;
mod mind;
mod room;

pub use films::{Act, Film};
pub use mind::{Doing, Event, Kisla, Part, Place};
pub use room::{paint, Board, Look, Picture, ROOM_HIGH, ROOM_WIDE};

/// What she is called.
pub const NAME: &str = "Kisla";

/// Her picture, in her own pixels: herself in the middle, and room around her for an arm
/// thrown up, a jump, what she holds and what stands beside her.
pub const WIDE: usize = 44;
pub const HIGH: usize = 42;

/// The row her feet are on, and the column of the middle of her.
pub const FLOOR: i32 = HIGH as i32 - 1;
pub const MIDDLE: i32 = WIDE as i32 / 2;

/// Where she stands in her picture: the left edge of her head, which is eighteen wide, and
/// the column of the arm on the right of the picture, counted from that edge. The other arm
/// is its mirror image.
const LEFT: i32 = (WIDE as i32 - 18) / 2;
const ARM: i32 = 12;

/// Her head from the front: twelve of head and three to either side.
const HEAD: [&str; 13] = [
    ".........U........",
    "........Q.........",
    "......QQQQQQ......",
    "....QQhhQQQQQQ....",
    "....QhQQQQQQYQ....",
    "...QQQQQQQQYHYQ...",
    "...QQSQQSSQQYQQ...",
    "...QQSSSSSSSSQQ...",
    "...QQ________QQ...",
    "...QQ________QQ...",
    "...QQ________QQ...",
    "...QQQSSSSSSQQQ...",
    "...QQ..SSSS..QQ...",
];

/// And from behind: all hair, and the sun on the other side.
const HEAD_BACK: [&str; 13] = [
    ".........U........",
    "........Q.........",
    "......QQQQQQ......",
    "....QQQQQQhhQQ....",
    "....QYQQQQQQhQ....",
    "...QYHYQQQQQQQQ...",
    "...QQYQQQQQQQQQ...",
    "...QQQQQQQQQQQQ...",
    "...QQQQQhQQQQQQ...",
    "...QQQQQQQQQQQQ...",
    "...QQQQQQQQQQQQ...",
    "...QQQQQQQQQQQQ...",
    "...QQQQQQQQQQQQ...",
];

/// Her head from the side, looking to the right of the picture: her hair is behind her.
const HEAD_SIDE: [&str; 13] = [
    "..........U.......",
    ".........Q........",
    "......QQQQQQ......",
    "....QQQQhhQQQQ....",
    "...QQQQQQQQQYQ....",
    "...QQQQQQQQYHYQ...",
    "...QQQQQQQQQYSQ...",
    "...QQQQQQQSSSSS...",
    "...QQQQQQ_____S...",
    "...QQQQQQ_____S...",
    "...QQQQQS_____....",
    "....QQQQSSSSSS....",
    "....QQQ..SSS......",
];

/// And the rest of her from the side: her arm hangs before her.
const TORSO_SIDE: [&str; 9] = [
    ".....WWWS.....",
    "....WWWWW.....",
    "....WWWWW.....",
    "....WWSWW.....",
    "....WWSWW.....",
    "....RRSRR.....",
    "....BBBBB.....",
    "...BBbBBbB....",
    "...BBbBBbB....",
];

/// A white blouse with the dot of the mark on it, a red sash and a blue skirt: what all of
/// her bodies have above the knee.
const TORSO: [&str; 9] = [
    "....WWSSWW....",
    "...WWWWWWWW...",
    "...WWWWWWWW...",
    "...SWWWWWWS...",
    "...SWWYYWWS...",
    "...SRRRRRRS...",
    "....BBBBBB....",
    "...BBbBBbBB...",
    "...BBbBBbBB...",
];

/// The same from behind.
const TORSO_BACK: [&str; 9] = [
    "....WWWWWW....",
    "...WWWWWWWW...",
    "...WWWWWWWW...",
    "...SWWWWWWS...",
    "...SWWWWWWS...",
    "...SRRRRRRS...",
    "....BBBBBB....",
    "...BBbBBbBB...",
    "...BBbBBbBB...",
];

/// Sitting on the ground, her skirt spreads and her feet are towards whoever looks.
const TORSO_SAT: [&str; 9] = [
    "....WWSSWW....",
    "...WWWWWWWW...",
    "...WWWWWWWW...",
    "...SWWWWWWS...",
    "...SWWYYWWS...",
    "...SRRRRRRS...",
    "...BBBBBBBB...",
    "..BBBbBBbBBB..",
    "..BBBBBBBBBB..",
];

/// How she stands, sits or turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Body {
    #[default]
    Stand,
    /// Her feet apart.
    Step,
    /// One foot lifted, toes out: she taps it.
    Tap,
    /// On the ground.
    Sit,
    /// The same, her feet the other way: she swings them.
    SitSwing,
    /// Her knees bent.
    Crouch,
    /// Seen from behind.
    Back,
    /// Seen from the side, looking to the right of the picture, her feet together.
    Side,
    /// The same in the middle of a stride.
    Stride,
}

impl Body {
    fn torso(self) -> &'static [&'static str; 9] {
        match self {
            Body::Sit | Body::SitSwing => &TORSO_SAT,
            Body::Back => &TORSO_BACK,
            Body::Side | Body::Stride => &TORSO_SIDE,
            _ => &TORSO,
        }
    }

    /// Whether she is seen from the side.
    pub fn side(self) -> bool {
        matches!(self, Body::Side | Body::Stride)
    }

    /// Her legs: bare knees, white socks and gold shoes.
    fn legs(self) -> &'static [&'static str] {
        match self {
            Body::Stand | Body::Back => &[
                ".....SS.SS....",
                ".....SS.SS....",
                ".....TT.TT....",
                ".....TT.TT....",
                ".....YY.YY....",
            ],
            Body::Step => &[
                "....SS..SS....",
                "....SS..SS....",
                "....TT..TT....",
                "....TT..TT....",
                "....YY..YY....",
            ],
            Body::Tap => &[
                ".....SS.SS....",
                ".....SS.SS....",
                ".....TT.TT....",
                ".....TT.YYY...",
                ".....YY.......",
            ],
            Body::Sit => &["...TT....TT...", "...YY....YY..."],
            Body::SitSwing => &["...TT....TT...", "..YY......YY.."],
            Body::Crouch => &[".....SS.SS....", ".....TT.TT....", ".....YY.YY...."],
            Body::Side => &[
                ".....SS.......",
                ".....SS.......",
                ".....TT.......",
                ".....TT.......",
                ".....YYY......",
            ],
            Body::Stride => &[
                "....SS.SS.....",
                "...SS...SS....",
                "...TT....TT...",
                "..TT.....TT...",
                "..YY.....YYY..",
            ],
        }
    }
}

/// What her eyes do. Two rows of the face, eight wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Eyes {
    #[default]
    Open,
    Closed,
    /// Curved, as eyes are in a smile.
    Happy,
    Wide,
    Wink,
    Up,
    Left,
    Right,
    Star,
    Heart,
    /// Crossed, one way and the other: she is dizzy, or has had a shock.
    Dizzy,
    DizzyToo,
    /// Half shut: sleepy, or pleased with herself.
    Squint,
    /// The brows drawn down.
    Fierce,
    /// Wet.
    Teary,
}

impl Eyes {
    fn rows(self) -> [&'static str; 2] {
        match self {
            Eyes::Open => ["SHKSSHKS", "SKKSSKKS"],
            Eyes::Closed => ["SSSSSSSS", "SKKSSKKS"],
            Eyes::Happy => ["SKSSSSKS", "KSKSSKSK"],
            Eyes::Wide => ["KHKSSKHK", "KKKSSKKK"],
            Eyes::Wink => ["SHKSSSSS", "SKKSSKKS"],
            Eyes::Up => ["SKKSSKKS", "SHHSSHHS"],
            Eyes::Left => ["HKSSHKSS", "KKSSKKSS"],
            Eyes::Right => ["SSHKSSHK", "SSKKSSKK"],
            Eyes::Star => ["SYYSSYYS", "SYYSSYYS"],
            Eyes::Heart => ["SRRSSRRS", "SRRSSRRS"],
            Eyes::Dizzy => ["KSKSSKSK", "SKSSSSKS"],
            Eyes::DizzyToo => ["SKSSSSKS", "KSKSSKSK"],
            Eyes::Squint => ["SSSSSSSS", "KKKSSKKK"],
            Eyes::Fierce => ["KSSSSSSK", "SKKSSKKS"],
            Eyes::Teary => ["SHKSSHKS", "CKKSSKKC"],
        }
    }

    /// The same eyes on a face seen from the side: one of them, five wide.
    fn side(self) -> [&'static str; 2] {
        match self {
            Eyes::Closed => ["SSSSS", "SKKSS"],
            Eyes::Happy => ["SSKSS", "SKSKS"],
            Eyes::Wide => ["KHKSS", "KKKSS"],
            Eyes::Squint => ["SSSSS", "KKKSS"],
            Eyes::Star => ["SYYSS", "SYYSS"],
            _ => ["SHKSS", "SKKSS"],
        }
    }

    /// Whether these are eyes that blink: open ones, wherever they look.
    fn blink(self) -> bool {
        matches!(self, Eyes::Open | Eyes::Up | Eyes::Left | Eyes::Right)
    }
}

/// What her mouth does. The third row of the face, with her cheeks at its ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Mouth {
    #[default]
    Smile,
    Grin,
    Open,
    Wide,
    /// Straight: she is busy, or not amused.
    Line,
    Frown,
    Pout,
    /// To one side: she knows something.
    Smirk,
    /// Her cheeks full.
    Puff,
    Whistle,
    /// Her cheeks red.
    Shy,
    /// Tears down her cheeks.
    Cry,
    Teeth,
    Tongue,
    /// Soot on her cheeks, after something burnt.
    Soot,
}

impl Mouth {
    fn row(self) -> &'static str {
        match self {
            Mouth::Smile => "PSSMMSSP",
            Mouth::Grin => "PSMMMMSP",
            Mouth::Open => "PSSmmSSP",
            Mouth::Wide => "PSmmmmSP",
            Mouth::Line => "SSSMMSSS",
            Mouth::Frown => "SSMSSMSS",
            Mouth::Pout => "PSSSMSSP",
            Mouth::Smirk => "PSSSMMSP",
            Mouth::Puff => "PPSMMSPP",
            Mouth::Whistle => "PSSSmSSP",
            Mouth::Shy => "PPSMMSPP",
            Mouth::Cry => "CSSmmSSC",
            Mouth::Teeth => "PSHHHHSP",
            Mouth::Tongue => "PSSIISSP",
            Mouth::Soot => "ASSMMSSA",
        }
    }

    /// The same mouth on a face seen from the side.
    fn side(self) -> &'static str {
        match self {
            Mouth::Grin | Mouth::Teeth => "SPMMS",
            Mouth::Open | Mouth::Wide | Mouth::Whistle => "SPSmS",
            Mouth::Line | Mouth::Frown | Mouth::Pout => "SSSMS",
            _ => "SPSMS",
        }
    }
}

/// What an arm does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Arm {
    /// It hangs.
    #[default]
    Down,
    Up,
    Wave,
    High,
    Out,
    Point,
    Low,
    /// Reaching down and out, to put something on the ground or take it up.
    Reach,
    Hip,
    Chin,
    Chest,
    /// The hand in front of her, to hold something with.
    Front,
    /// Further in: with the other hand, a clap.
    Clap,
    Ear,
    Brow,
    /// Over her mouth.
    Mouth,
    /// Behind her back.
    Back,
    Peace,
    Thumb,
    /// Across her chest.
    Cross,
    /// Out, palm up: who knows.
    Shrug,
}

impl Arm {
    /// The rows of the hanging arm to take away, counted from the top of the body, and the
    /// pixels of skin to draw instead: how far out from the arm's column, and how far down
    /// from the top of the body. The last of them is the hand.
    fn shape(self) -> (&'static [i32], &'static [(i32, i32)]) {
        match self {
            Arm::Down => (&[], &[(0, 5)]),
            Arm::Up => (&[3, 4, 5], &[(1, 2), (2, 1), (3, 0), (4, -1), (4, -2)]),
            Arm::Wave => (&[3, 4, 5], &[(1, 2), (2, 1), (3, 0), (4, -1), (5, -2)]),
            Arm::High => (&[3, 4, 5], &[(1, 2), (2, 1), (2, 0), (2, -1), (2, -2), (2, -3)]),
            Arm::Out => (&[4, 5], &[(1, 3), (2, 3), (3, 3), (4, 3)]),
            Arm::Point => (&[4, 5], &[(1, 3), (2, 3), (3, 3), (4, 3), (5, 3)]),
            Arm::Low => (&[4, 5], &[(1, 4), (2, 5)]),
            Arm::Reach => (&[4, 5], &[(1, 4), (2, 5), (3, 6), (4, 7)]),
            Arm::Hip => (&[3, 4], &[(1, 3), (1, 4), (0, 5)]),
            Arm::Chin => (&[3, 4, 5], &[(0, 3), (-1, 2), (-1, 1), (-1, 0), (-1, -1)]),
            Arm::Chest => (&[4, 5], &[(-1, 3), (-2, 3)]),
            Arm::Front => (&[4, 5], &[(-1, 4), (-2, 4)]),
            Arm::Clap => (&[4, 5], &[(-1, 4), (-2, 4), (-3, 4)]),
            Arm::Ear => (&[3, 4, 5], &[(1, 2), (1, 1), (1, 0), (1, -1), (1, -2)]),
            Arm::Brow => (&[3, 4, 5], &[(1, 2), (2, 1), (2, 0), (2, -1), (2, -2), (2, -3), (2, -4), (1, -5), (0, -6)]),
            Arm::Mouth => (&[3, 4, 5], &[(0, 3), (-1, 2), (-1, 1), (-1, 0), (-2, -1), (-3, -2)]),
            Arm::Back => (&[3, 4, 5], &[]),
            Arm::Peace => (&[3, 4, 5], &[(1, 2), (2, 1), (3, 0), (4, -1), (3, -2), (5, -2), (3, -3), (5, -3), (4, -1)]),
            Arm::Thumb => (&[4, 5], &[(1, 3), (2, 3), (3, 3), (3, 2), (3, 1)]),
            Arm::Cross => (&[4, 5], &[(-1, 3), (-2, 4), (-3, 4)]),
            Arm::Shrug => (&[4, 5], &[(1, 3), (2, 2), (3, 1), (4, 1)]),
        }
    }
}

/// What she has on her head or over her eyes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Wear {
    #[default]
    Nothing,
    /// Safety goggles, down over her eyes: for the soldering iron.
    Goggles,
    Headphones,
    /// A hard hat.
    Helmet,
    /// The cap of someone who has finished her studies, with its tassel.
    Mortarboard,
    /// The wide straw hat of the fields, against the sun.
    Salakot,
    Crown,
    /// Her hair on end: she has had a shock.
    Frizz,
    /// The red and blue glasses that make a flat picture deep.
    Glasses,
}

impl Wear {
    /// What is drawn over her head: the row of the head, and its pixels.
    fn rows(self) -> &'static [(usize, &'static str)] {
        match self {
            Wear::Nothing => &[],
            Wear::Goggles => &[
                (7, "...AA........AA..."),
                (8, "...NLCCHNNCCHLN..."),
                (9, "...NLCCCNNCCCLN..."),
            ],
            Wear::Headphones => &[
                (1, ".....AAAAAAAA....."),
                (2, "....AA......AA...."),
                (7, "..RR..........RR.."),
                (8, "..RR..........RR.."),
                (9, "..RR..........RR.."),
            ],
            Wear::Helmet => &[
                (0, "........  ........"),
                (1, "......YYYYYY......"),
                (2, ".....YYYHHYYYY...."),
                (3, "....YYYYYYYYYY...."),
                (4, "...YYYYYYYYYYYY..."),
                (5, "..OOOOOOOOOOOOOO.."),
            ],
            Wear::Mortarboard => &[
                (0, "........  ........"),
                (1, ".......ZZZZ......."),
                (2, "..ZZZZZZZZZZZZZZ.."),
                (3, "....ZZZZZZZZZZY..."),
                (4, "..............Y..."),
                (5, "..............Y..."),
            ],
            Wear::Salakot => &[
                (0, "........dd........"),
                (1, "......dddddd......"),
                (2, "....ddDddddDdd...."),
                (3, "..dddddddddddddd.."),
                (4, ".DDDDDDDDDDDDDDDD."),
            ],
            Wear::Crown => &[
                (0, ".....Y..YY..Y....."),
                (1, ".....YY.YY.YY....."),
                (2, ".....YYYYYYYY....."),
                (3, ".....YRYYCYYR....."),
            ],
            Wear::Frizz => &[
                (0, "...Q.Q...Q..Q.Q..."),
                (1, "....Q.Q.QQ.Q.Q...."),
                (2, ".Q...QQQQQQQQ...Q."),
                (3, "..QQQQhhQQQQQQQQ.."),
                (4, "Q..QQhQQQQQQYQQ..Q"),
                (5, ".QQQQQQQQQQYHYQQQ."),
                (7, "..Q............Q.."),
                (9, ".Q..............Q."),
            ],
            Wear::Glasses => &[(8, "...AARRRAACCCAA..."), (9, ".....RRR..CCC.....")],
        }
    }
}

/// A small thing that she holds, or that is beside her.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    // What is in the air around her.
    Spark,
    Star,
    Bang,
    Question,
    Bolt,
    Heart,
    Note,
    Zed,
    Drop,
    Dots,
    Check,
    Cross,
    BulbOff,
    BulbOn,
    Smoke,
    Puff,
    ArrowLeft,
    ArrowRight,
    // Parts.
    Resistor,
    LedOff,
    LedOn,
    Battery,
    Capacitor,
    Chip,
    Diode,
    Transistor,
    Coil,
    Crystal,
    SwitchOff,
    SwitchOn,
    Buzzer,
    Antenna,
    // The tools of the bench.
    Iron,
    Meter,
    ScopeOne,
    ScopeTwo,
    Breadboard,
    Board,
    Laptop,
    LaptopBusy,
    Key,
    Remote,
    Eye,
    ScreenSmile,
    ScreenBlink,
    Screwdriver,
    Plug,
    Thermometer,
    ThermometerHot,
    Knob,
    Magnifier,
    Calculator,
    // What a student has.
    Book,
    Clipboard,
    Pencil,
    Phone,
    Cup,
    Stick,
    Fan,
    Flag,
    Trophy,
    Scroll,
    Chalkboard,
    Formula,
    Omega,
    Card,
    // What the application does.
    GearOne,
    GearTwo,
    Disk,
    Folder,
    Bin,
    Speaker,
    SpeakerOff,
    Pole,
}

impl Thing {
    /// Its picture.
    fn rows(self) -> &'static [&'static str] {
        match self {
            Thing::Spark => &["Y.Y", ".H.", "Y.Y"],
            Thing::Star => &[".Y.", "YHY", ".Y."],
            Thing::Bang => &["R", "R", "R", ".", "R"],
            Thing::Question => &["YYY", "..Y", ".Y.", "...", ".Y."],
            Thing::Bolt => &["..Y", ".YY", "YYY", "YY.", "Y.."],
            Thing::Heart => &["R.R", "RRR", ".R."],
            Thing::Note => &["..C", "..C", "..C", "CCC", "CC."],
            Thing::Zed => &["CCC", ".C.", "CCC"],
            Thing::Drop => &["C", "C"],
            Thing::Dots => &["A.A.A"],
            Thing::Check => &["....E", "...E.", "E.E..", ".E..."],
            Thing::Cross => &["R.R", ".R.", "R.R"],
            Thing::BulbOff => &[".AA.", "AGGA", "AGGA", ".AA.", ".LL."],
            Thing::BulbOn => &[".YY.", "YHHY", "YHHY", ".YY.", ".LL."],
            Thing::Smoke => &[".L", "L.", ".L"],
            Thing::Puff => &[".LL.", "LGGL", ".LL."],
            Thing::ArrowLeft => &["..C..", ".C...", "CCCCC", ".C...", "..C.."],
            Thing::ArrowRight => &["..C..", "...C.", "CCCCC", "...C.", "..C.."],
            Thing::Resistor => &["LdRdVdL"],
            Thing::LedOff => &[".r.", "rrr", "rrr", "L.L", "L.L"],
            Thing::LedOn => &[".I.", "RHR", "RRR", "L.L", "L.L"],
            Thing::Battery => &["NYYYYL", "NYYYYL"],
            Thing::Capacitor => &["ZZZ", "ZGZ", "ZZZ", "L.L", "L.L"],
            Thing::Chip => &["L.L.L.L", "AAAAAAA", "ALAAAAA", "L.L.L.L"],
            Thing::Diode => &["LOOOkOL"],
            Thing::Transistor => &[".AAA.", "AAAAA", "AAAAA", "L.L.L", "L.L.L"],
            Thing::Coil => &["LEDEDEL"],
            Thing::Crystal => &["LLLLL", "LGGGL", "LLLLL", ".L.L."],
            Thing::SwitchOff => &["..L..", ".L...", "ZZZZZ", "ZZZZZ"],
            Thing::SwitchOn => &["..L..", "...L.", "ZZZZZ", "ZZZZZ"],
            Thing::Buzzer => &[".AAA.", "AAkAA", "AAAAA", ".L.L."],
            Thing::Antenna => &["..L..", "..L..", "..L..", ".LLL.", "..L..", "..L..", ".AAA."],
            Thing::Iron => &["....O", "...OO", "..LO.", ".L...", "L...."],
            Thing::Meter => &["YYYYY", "YCCCY", "YCCCY", "YYYYY", "YkYkY", "YYYYY"],
            Thing::ScopeOne => &[
                "NNNNNNNNN", "NkkkkkkkN", "NkEkkkEkN", "NEkEkEkEN", "NkkkEkkkN", "NkkkkkkkN", "NNNNNNNNN", "...A.A...",
            ],
            Thing::ScopeTwo => &[
                "NNNNNNNNN", "NkkkkkkkN", "NkkkEkkkN", "NEkEkEkEN", "NkEkkkEkN", "NkkkkkkkN", "NNNNNNNNN", "...A.A...",
            ],
            Thing::Breadboard => &["WWWWWWWWW", "WAWAWAWAW", "WWWWWWWWW", "WAWAWAWAW", "WWWWWWWWW"],
            Thing::Board => &["eeeeeee", "eYeAAAe", "eYeAAAe", "eYYYYee", "eeeeeee"],
            Thing::Laptop => &[".AAAAAAA.", ".ACCCCCA.", ".ACCCCCA.", ".ACCCCCA.", ".AAAAAAA.", "LLLLLLLLL"],
            Thing::LaptopBusy => &[".AAAAAAA.", ".AECCECA.", ".ACECCCA.", ".ACCCECA.", ".AAAAAAA.", "LLLLLLLLL"],
            Thing::Key => &["...D..", "LLLLLD", "NNNNNN"],
            Thing::Remote => &["NNN", "NRN", "NAN", "NAN", "NNN"],
            Thing::Eye => &["NNN", "NrN", "NNN", "L.L"],
            Thing::ScreenSmile => &["ZZZZZZZ", "ZkkkkkZ", "ZkCkCkZ", "ZkkkkkZ", "ZkCCCkZ", "ZZZZZZZ"],
            Thing::ScreenBlink => &["ZZZZZZZ", "ZkkkkkZ", "ZkkkkkZ", "ZCCkCCZ", "ZkCCCkZ", "ZZZZZZZ"],
            Thing::Screwdriver => &["....R", "...R.", "..L..", ".L...", "L...."],
            Thing::Plug => &["LL", "NN", "NN", ".N", ".N"],
            Thing::Thermometer => &["L", "L", "L", "L", "R", "R"],
            Thing::ThermometerHot => &["L", "R", "R", "R", "R", "R"],
            Thing::Knob => &[".AAA.", "AAkAA", "AkAAA", ".AAA."],
            Thing::Magnifier => &[".LLL.", "LCCCL", "LCCCL", ".LLL.", "...DD", "....D"],
            Thing::Calculator => &["AAAA", "ACCA", "AkLA", "ALkA", "AAAA"],
            Thing::Book => &["RRR.RRR", "WWWLWWW", "WAWLWAW", "WWWLWWW"],
            Thing::Clipboard => &["LNNL", "WWWW", "WAAW", "WWWW", "WAAW", "WWWW"],
            Thing::Pencil => &["..Y", ".Y.", "k.."],
            Thing::Phone => &["NNN", "NCN", "NCN", "NCN", "NNN"],
            Thing::Cup => &["..R.", "WWWW", "WDDW", "WDDW", ".NN."],
            Thing::Stick => &["O", "O", "O", "D", "D"],
            Thing::Fan => &[".dDd.", "dDdDd", ".dDd.", "..D..", "..D.."],
            Thing::Flag => &["WBBBBBB", "YWBBBBB", "YWRRRRR", "WRRRRRR", "D......", "D......"],
            Thing::Trophy => &["YYYYY", "YYHYY", ".YYY.", "..Y..", ".YYY."],
            Thing::Scroll => &["WWWWWW", "WAAAAW", "WWWRWW"],
            Thing::Chalkboard => &[
                "DDDDDDDDDDD", "DeeeeeeeeeD", "DeeeeeeeeeD", "DeeeeeeeeeD", "DeeeeeeeeeD", "DeeeeeeeeeD", "DDDDDDDDDDD", "..D.....D..", "..D.....D..",
            ],
            Thing::Formula => &["W.W...W.WW.", "W.W.W.W.W.W", "W.W...W.WW.", ".W..W.W.W.W"],
            Thing::Omega => &[".YYY.", "Y...Y", "Y...Y", ".Y.Y.", "YY.YY"],
            Thing::Card => &["WWWWW", "WYYYW", "WWWYW", "WWYWW", "WWWWW", "WWYWW", "WWWWW"],
            Thing::GearOne => &[".L.L.", "LLLLL", ".LkL.", "LLLLL", ".L.L."],
            Thing::GearTwo => &["..L..", "LLLLL", "LLkLL", "LLLLL", "..L.."],
            Thing::Disk => &["ZZZZZ.", "ZWWWZZ", "ZZZZZZ", "ZLLLLZ", "ZLLLLZ"],
            Thing::Folder => &["YY....", "YYYYYY", "YyyyyY", "YyyyyY", "YYYYYY"],
            Thing::Bin => &[".LLL.", "LLLLL", ".A.A.", ".A.A.", ".AAA."],
            Thing::Speaker => &["..L", ".LL", "LLL", ".LL", "..L"],
            Thing::SpeakerOff => &["..L.R.R", ".LL..R.", "LLL.R.R", ".LL....", "..L...."],
            Thing::Pole => &["DDDDDDDDDDDDDDDDDDDDDDDDDD"],
        }
    }

    /// Where a hand holds it: the pixel of its picture that is on the hand.
    fn grip(self) -> (i32, i32) {
        let rows = self.rows();
        let (wide, high) = (rows[0].len() as i32, rows.len() as i32);
        match self {
            // By its handle, its legs or its foot.
            Thing::Iron | Thing::Screwdriver => (wide - 1, 0),
            Thing::Pencil => (2, 0),
            Thing::Flag => (0, high - 1),
            Thing::Fan | Thing::Stick | Thing::Thermometer | Thing::ThermometerHot | Thing::Antenna => {
                (wide / 2, high - 1)
            }
            Thing::Magnifier => (wide - 1, high - 1),
            // Everything else by the middle of its lower edge.
            _ => (wide / 2, high - 1),
        }
    }
}

/// How she stands at a moment, and what is around her.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pose {
    pub body: Body,
    pub eyes: Eyes,
    pub mouth: Mouth,
    /// The arm on the left of the picture, and the one on the right.
    pub left: Arm,
    pub right: Arm,
    /// What the hand on the left holds, and the one on the right.
    pub left_holds: Option<Thing>,
    pub right_holds: Option<Thing>,
    /// What she holds before her, in both hands.
    pub carries: Option<Thing>,
    pub wear: Wear,
    /// Her head is this many pixels lower: a nod, a breath, a bow.
    pub nod: i32,
    /// Her head is this many pixels to the right: she tilts it.
    pub lean: i32,
    /// All of her is this many pixels off the ground.
    pub hop: i32,
    /// All of her is this many pixels to the right of the middle.
    pub across: i32,
    /// The sun in her hair glints: its rays turn from a plus to a cross.
    pub glint: bool,
    /// Turned the other way round, so that what was on the right is on the left.
    pub turned: bool,
    /// Her eyes are held as they are: she does not blink.
    pub stare: bool,
    /// What is around her, and where in her picture its top left corner is.
    pub things: Vec<(Thing, i32, i32)>,
    /// Single pixels around her: where, and of what colour.
    pub dots: Vec<(i32, i32, u8)>,
}

impl Pose {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn face(mut self, eyes: Eyes, mouth: Mouth) -> Self {
        self.eyes = eyes;
        self.mouth = mouth;
        self
    }

    pub fn eyes(mut self, eyes: Eyes) -> Self {
        self.eyes = eyes;
        self
    }

    pub fn mouth(mut self, mouth: Mouth) -> Self {
        self.mouth = mouth;
        self
    }

    pub fn body(mut self, body: Body) -> Self {
        self.body = body;
        self
    }

    /// The arm on the left of the picture, and the one on the right.
    pub fn arms(mut self, left: Arm, right: Arm) -> Self {
        self.left = left;
        self.right = right;
        self
    }

    pub fn left(mut self, arm: Arm) -> Self {
        self.left = arm;
        self
    }

    pub fn right(mut self, arm: Arm) -> Self {
        self.right = arm;
        self
    }

    /// Gives the hand on the right of the picture something to hold.
    pub fn holding(mut self, thing: Thing) -> Self {
        self.right_holds = Some(thing);
        self
    }

    /// And the hand on the left.
    pub fn holding_left(mut self, thing: Thing) -> Self {
        self.left_holds = Some(thing);
        self
    }

    /// Gives her something to hold before her in both hands.
    pub fn carrying(mut self, thing: Thing) -> Self {
        self.carries = Some(thing);
        self.left = Arm::Front;
        self.right = Arm::Front;
        self
    }

    pub fn wearing(mut self, wear: Wear) -> Self {
        self.wear = wear;
        self
    }

    pub fn nod(mut self, by: i32) -> Self {
        self.nod = by;
        self
    }

    pub fn lean(mut self, by: i32) -> Self {
        self.lean = by;
        self
    }

    pub fn hop(mut self, by: i32) -> Self {
        self.hop = by;
        self
    }

    pub fn across(mut self, by: i32) -> Self {
        self.across = by;
        self
    }

    pub fn glint(mut self, on: bool) -> Self {
        self.glint = on;
        self
    }

    pub fn turned(mut self, on: bool) -> Self {
        self.turned = on;
        self
    }

    pub fn stare(mut self) -> Self {
        self.stare = true;
        self
    }

    /// Puts something beside her, its top left corner at this place of her picture.
    pub fn with(mut self, thing: Thing, x: i32, y: i32) -> Self {
        self.things.push((thing, x, y));
        self
    }

    /// The same, if `wanted`.
    pub fn with_if(self, wanted: bool, thing: Thing, x: i32, y: i32) -> Self {
        if wanted {
            self.with(thing, x, y)
        } else {
            self
        }
    }

    /// Puts one pixel beside her.
    pub fn dot(mut self, x: i32, y: i32, key: u8) -> Self {
        self.dots.push((x, y, key));
        self
    }

    /// A row of pixels, from `x` to the right.
    pub fn line(mut self, x: i32, y: i32, long: i32, key: u8) -> Self {
        for step in 0..long.max(0) {
            self.dots.push((x + step, y, key));
        }
        self
    }
}

/// The colour of a key of the sprites: red, green and blue.
pub fn ink(key: u8) -> Option<[u8; 3]> {
    Some(match key {
        // Hair: black with a little brown in it, and its highlight.
        b'Q' => [52, 38, 44],
        b'h' => [104, 76, 74],
        // Gold: the sun, the ends of her hair, the pendant, the shoes; and a paler gold.
        b'U' | b'Y' => [255, 196, 60],
        b'y' => [255, 236, 170],
        // Her skin, her cheeks, her eyes and the light in them, her mouth and inside it.
        b'S' => [226, 172, 128],
        b'P' => [236, 122, 116],
        b'K' => [30, 22, 30],
        b'H' | b'T' | b'F' => [255, 255, 255],
        b'M' => [176, 66, 76],
        b'm' => [128, 38, 52],
        // The white of the blouse and white in shade, the red of the sash and a darker red,
        // the blue of the skirt and its folds.
        b'W' => [246, 246, 248],
        b'G' => [206, 208, 220],
        b'R' => [222, 52, 60],
        b'r' => [140, 34, 46],
        b'B' => [40, 86, 200],
        b'b' => [28, 60, 150],
        // What things are made of: dark and grey and bright metal, the black of a screen,
        // wood and straw, the green of a board and of a trace on a screen, the blue of
        // steel and of a screen that is lit, and orange, violet and pink.
        b'N' => [58, 64, 84],
        b'A' => [112, 120, 142],
        b'L' => [190, 198, 214],
        b'k' => [22, 22, 30],
        b'D' => [150, 96, 60],
        b'd' => [224, 192, 140],
        b'e' => [22, 112, 82],
        b'E' => [40, 214, 150],
        b'Z' => [70, 124, 204],
        b'C' => [120, 214, 255],
        b'O' => [246, 142, 52],
        b'V' => [167, 139, 250],
        b'I' => [255, 110, 168],
        _ => return None,
    })
}

/// Her picture in a pose: a key of the palette for every pixel, and 0 where there is none.
#[derive(Clone, PartialEq, Eq)]
pub struct Sprite {
    pub cells: [[u8; WIDE]; HIGH],
}

impl Sprite {
    fn put(&mut self, x: i32, y: i32, key: u8) {
        if key != b'.' && key != b'_' && (0..WIDE as i32).contains(&x) && (0..HIGH as i32).contains(&y) {
            // A blank in a sprite takes away what was there.
            self.cells[y as usize][x as usize] = if key == b' ' { 0 } else { key };
        }
    }

    fn clear(&mut self, x: i32, y: i32) {
        if (0..WIDE as i32).contains(&x) && (0..HIGH as i32).contains(&y) {
            self.cells[y as usize][x as usize] = 0;
        }
    }

    fn blit(&mut self, rows: &[&str], x: i32, y: i32) {
        for (down, row) in rows.iter().enumerate() {
            for (across, key) in row.bytes().enumerate() {
                self.put(x + across as i32, y + down as i32, key);
            }
        }
    }

    /// Where the hand of an arm is, in the picture: `side` is -1 for the arm on the left
    /// and 1 for the one on the right, and `top` the row her body begins at.
    fn hand(left: i32, top: i32, side: i32, arm: Arm) -> Option<(i32, i32)> {
        let column = left + if side > 0 { ARM } else { 17 - ARM };
        arm.shape().1.last().map(|(out, down)| (column + side * out, top + down))
    }

    /// Her picture in a pose.
    pub fn of(pose: &Pose) -> Self {
        let mut sprite = Self {
            cells: [[0; WIDE]; HIGH],
        };
        let left = LEFT + pose.across;
        let legs = pose.body.legs();
        // Where her body begins, and her head.
        let top = HIGH as i32 - 9 - legs.len() as i32 - pose.hop;
        let head = top - HEAD.len() as i32 + pose.nod;
        if pose.body.side() {
            sprite.side(pose, left, top, head);
        } else {
            sprite.front(pose, left, top, head);
        }
        for (thing, x, y) in &pose.things {
            sprite.blit(thing.rows(), *x, *y);
        }
        for (x, y, key) in &pose.dots {
            sprite.put(*x, *y, *key);
        }
        if pose.turned {
            for row in &mut sprite.cells {
                row.reverse();
            }
        }
        sprite
    }

    /// She is seen from the side, looking to the right of the picture.
    fn side(&mut self, pose: &Pose, left: i32, top: i32, head: i32) {
        // Her hair falls down her back.
        for step in 0..6 {
            for x in if step < 5 { 3..6 } else { 4..6 } {
                self.put(left + x, top - 1 + step, if step == 5 { b'U' } else { b'Q' });
            }
        }
        self.blit(pose.body.torso(), left + 2, top);
        self.blit(pose.body.legs(), left + 2, top + 9);
        self.blit(&HEAD_SIDE, left + pose.lean, head);
        let [upper, lower] = pose.eyes.side();
        self.blit(&[upper, lower, pose.mouth.side()], left + pose.lean + 9, head + 8);
        if pose.glint {
            let (x, y) = (left + pose.lean + 12, head + 5);
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                self.put(x + dx, y + dy, b'Q');
            }
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                self.put(x + dx, y + dy, b'Y');
            }
        }
        // The one arm that is seen: it hangs, swings with her stride, or is held out.
        let column = left + 8;
        let reach: &[(i32, i32)] = match pose.right {
            Arm::Down if pose.body == Body::Stride => &[(1, 3), (2, 4), (3, 5)],
            Arm::Down => &[(0, 3), (0, 4), (0, 5)],
            Arm::Back => &[(-1, 3), (-2, 4), (-3, 5)],
            Arm::Up | Arm::Wave | Arm::High => &[(1, 3), (2, 2), (3, 1), (4, 0), (4, -1)],
            Arm::Low | Arm::Reach => &[(1, 3), (2, 4), (3, 5), (4, 6)],
            _ => &[(1, 3), (2, 3), (3, 3), (4, 3)],
        };
        for row in 3..6 {
            self.put(column, top + row, if row == 5 { b'R' } else { b'W' });
        }
        for (out, down) in reach {
            self.put(column + out, top + down, b'S');
        }
        if let (Some(thing), Some((out, down))) = (pose.right_holds, reach.last()) {
            let (grip_x, grip_y) = thing.grip();
            self.blit(thing.rows(), column + out - grip_x, top + down - 1 - grip_y);
        }
    }

    /// She is seen from the front, or from behind.
    fn front(&mut self, pose: &Pose, left: i32, top: i32, head: i32) {
        let sprite = self;
        let back = pose.body == Body::Back;
        if !back {
            // Her hair falls behind her shoulders to her elbows; its ends are gold.
            for step in 0..6 {
                let strands: &[i32] = if step < 4 { &[3, 4, 13, 14] } else { &[4, 13] };
                for x in strands {
                    sprite.put(left + x, top - 1 + step, if step == 5 { b'U' } else { b'Q' });
                }
            }
        }
        sprite.blit(pose.body.torso(), left + 2, top);
        sprite.blit(pose.body.legs(), left + 2, top + 9);
        if back {
            // From behind it covers her back.
            for step in 0..6 {
                let inset = if step == 5 { 1 } else { 0 };
                for x in 3 + inset..15 - inset {
                    sprite.put(left + x, top - 1 + step, if step == 5 { b'U' } else { b'Q' });
                }
            }
            sprite.blit(&HEAD_BACK, left + pose.lean, head);
        } else {
            sprite.blit(&HEAD, left + pose.lean, head);
            let [upper, lower] = pose.eyes.rows();
            sprite.blit(&[upper, lower, pose.mouth.row()], left + pose.lean + 5, head + 8);
        }
        if pose.glint {
            let (x, y) = (left + pose.lean + if back { 5 } else { 12 }, head + 5);
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                sprite.put(x + dx, y + dy, b'Q');
            }
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                sprite.put(x + dx, y + dy, b'Y');
            }
        }
        if !back {
            for (row, pixels) in pose.wear.rows() {
                sprite.blit(&[pixels], left + pose.lean, head + *row as i32);
            }
        }
        for (side, arm) in [(-1, pose.left), (1, pose.right)] {
            let (hang, skin) = arm.shape();
            let column = left + if side > 0 { ARM } else { 17 - ARM };
            for row in hang {
                sprite.clear(column, top + row);
            }
            for (out, down) in skin {
                sprite.put(column + side * out, top + down, b'S');
            }
        }
        // What she holds: in one hand, by its grip; in both, before her chest.
        for (side, arm, held) in [(-1, pose.left, pose.left_holds), (1, pose.right, pose.right_holds)] {
            if let (Some(thing), Some((x, y))) = (held, Self::hand(left, top, side, arm)) {
                let (grip_x, grip_y) = thing.grip();
                sprite.blit(thing.rows(), x - grip_x, y - 1 - grip_y);
            }
        }
        if let Some(thing) = pose.carries {
            let rows = thing.rows();
            let wide = rows[0].len() as i32;
            // Its lower edge is on her hands, and the middle of it before her pendant.
            sprite.blit(rows, left + 9 - wide / 2, top + 4 - rows.len() as i32);
            for side in [-1, 1] {
                if let Some((x, y)) = Self::hand(left, top, side, Arm::Front) {
                    sprite.put(x, y, b'S');
                }
            }
        }
    }

    /// The rows and columns of her head and shoulders, standing still in the middle: for a
    /// small place, where the whole of her would be too small to see.
    pub fn portrait() -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let first = HIGH - 14 - HEAD.len();
        (first..first + HEAD.len() + 3, LEFT as usize..LEFT as usize + 18)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sprites_are_as_wide_as_they_say() {
        assert!(HEAD.iter().chain(HEAD_BACK.iter()).chain(HEAD_SIDE.iter()).all(|row| row.len() == 18));
        assert_eq!(HEAD.iter().filter(|row| row.contains("________")).count(), 3);
        for torso in [&TORSO, &TORSO_BACK, &TORSO_SAT, &TORSO_SIDE] {
            assert!(torso.iter().all(|row| row.len() == 14));
        }
        for body in [
            Body::Stand,
            Body::Step,
            Body::Tap,
            Body::Sit,
            Body::SitSwing,
            Body::Crouch,
            Body::Back,
            Body::Side,
            Body::Stride,
        ] {
            assert!(body.legs().iter().all(|row| row.len() == 14), "{body:?}");
        }
    }

    #[test]
    fn she_stands_on_the_ground() {
        let standing = Sprite::of(&Pose::new());
        assert!(standing.cells[HIGH - 1].iter().any(|key| *key == b'Y'), "her shoes are on the last row");
        assert!(standing.cells[0].iter().all(|key| *key == 0));
    }

    #[test]
    fn turned_she_is_her_own_mirror_image() {
        let pose = Pose::new().right(Arm::Point).face(Eyes::Right, Mouth::Open);
        let (one, other) = (Sprite::of(&pose), Sprite::of(&pose.clone().turned(true)));
        for (row, mirrored) in one.cells.iter().zip(other.cells.iter()) {
            assert!(row.iter().eq(mirrored.iter().rev()));
        }
    }
}
