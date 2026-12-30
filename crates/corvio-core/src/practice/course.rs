//! The singing course: six levels, each a few lessons, each a few drills that
//! are sung and judged. Why in this order, and what is still to come, is in
//! `docs/COURSE.md`.
//!
//! How it teaches: one thing at a time until it works, then again days later,
//! mixed with others. Drills that come back are sung without seeing the own
//! pitch, which is shown afterwards: whoever watches a line learns to follow
//! the line (motor learning; the studies are named in `docs/COURSE.md`).

use std::collections::BTreeMap;

use super::routine::{first_note, Exercise, Plan, Shape, R};
use super::take::{fold, Note, Point};
use crate::learn::srs::{self, SrsState};

/// Which part of the voice a drill is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Low,
    Middle,
    High,
}

/// What has to be reached.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    /// This share of the notes, from 0 to 1.
    Hit(f32),
    /// Held notes that wander less than this many cents.
    Steady(f32),
    /// Every note louder in the middle than at its ends.
    Swell,
    /// Notes that wave evenly, five to seven times a second or close to it.
    Vibrato,
    /// Even air to the end of each breath.
    Breath,
}

pub struct Drill {
    pub ex: Exercise,
    pub place: Place,
    pub goal: Goal,
}

pub struct Lesson {
    pub name: &'static str,
    /// What to look out for.
    pub aim: &'static str,
    pub drills: &'static [Drill],
    /// Of `VIDEOS`, by address.
    pub videos: &'static [&'static str],
}

pub struct Level {
    pub name: &'static str,
    pub lessons: &'static [Lesson],
}

const fn drill(
    name: &'static str,
    sound: &'static str,
    tell: &'static str,
    beat: f64,
    shape: Shape,
    shifts: &'static [i32],
    place: Place,
    goal: Goal,
) -> Drill {
    Drill {
        ex: Exercise {
            name,
            sound,
            tell,
            beat,
            shape,
            shifts,
        },
        place,
        goal,
    }
}

use Goal::*;
use Place::*;
use Shape::{Breath as Air, Echo, Notes, Slide};

const FIVE: &[i32] = &[0, 1, 2, 3, 4];

pub const LEVELS: &[Level] = &[
    Level {
        name: "Find your voice",
        lessons: &[
            Lesson {
                name: "Stand and breathe",
                aim: "Feet apart, knees loose. The belly moves, the shoulders do not",
                videos: &["GwFdntVDQn0", "FSkwDqP-1ZA"],
                drills: &[
                    drill(
                        "Low breath",
                        "sss",
                        "In through the nose, out evenly",
                        1.0,
                        Air(&[(4.0, 8.0), (4.0, 8.0), (4.0, 10.0)]),
                        &[0],
                        Middle,
                        Breath,
                    ),
                    drill(
                        "Quick breath",
                        "sss",
                        "In fast without lifting the shoulders",
                        1.0,
                        Air(&[(2.0, 8.0), (1.0, 8.0), (1.0, 8.0)]),
                        &[0],
                        Middle,
                        Breath,
                    ),
                ],
            },
            Lesson {
                name: "Match a note",
                aim: "Listen to the end before you sing",
                videos: &["00vt7RAvG70", "sW0kDEtH53I"],
                drills: &[
                    drill(
                        "One note back",
                        "noo",
                        "Listen, then sing it back",
                        1.0,
                        Echo(&[&[0], &[2], &[4], &[2], &[5], &[7]], true),
                        &[0],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Two notes back",
                        "noo",
                        "Listen, then sing it back",
                        0.9,
                        Echo(&[&[0, 2], &[2, 0], &[0, 4], &[4, 2], &[7, 5]], true),
                        &[0],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Hold a note",
                aim: "As even as a line drawn with a ruler",
                videos: &["jog-nfLldRI"],
                drills: &[
                    drill(
                        "Four counts",
                        "oo",
                        "Begin softly and stay",
                        1.0,
                        Notes(&[(0, 4.0), (R, 2.0)]),
                        &[2, 4, 5, 4],
                        Middle,
                        Steady(40.0),
                    ),
                    drill(
                        "Eight counts",
                        "oo",
                        "Begin softly and stay",
                        1.0,
                        Notes(&[(0, 8.0), (R, 3.0)]),
                        &[2, 4, 5],
                        Middle,
                        Steady(35.0),
                    ),
                ],
            },
            Lesson {
                name: "Slide",
                aim: "No step and no push anywhere on the way",
                videos: &["0xYDvwvmBIM", "BRJUwQW_3Gs"],
                drills: &[
                    drill(
                        "Straw slide",
                        "straw",
                        "Hum through a straw, or on oo",
                        1.0,
                        Slide(&[(0, 0.0), (7, 3.0), (0, 3.0), (R, 2.0)]),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.5),
                    ),
                    drill(
                        "Trill slide",
                        "brrr",
                        "Loose lips, even air",
                        1.0,
                        Slide(&[(0, 0.0), (7, 3.0), (0, 3.0), (R, 2.0)]),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.5),
                    ),
                ],
            },
        ],
    },
    Level {
        name: "Breath and beginnings",
        lessons: &[
            Lesson {
                name: "Long breath",
                aim: "The ribs stay wide while the air goes out",
                videos: &["oDrhkt8KIA4", "RbxxqHJymBI"],
                drills: &[
                    drill(
                        "Sixteen counts",
                        "sss",
                        "Hiss evenly to the end",
                        1.0,
                        Air(&[(4.0, 12.0), (4.0, 16.0), (4.0, 16.0)]),
                        &[0],
                        Middle,
                        Breath,
                    ),
                    drill(
                        "One breath, one line",
                        "vvv",
                        "All of it on one breath",
                        0.8,
                        Notes(&[(0, 2.0), (2, 2.0), (4, 2.0), (2, 2.0), (0, 4.0), (R, 3.0)]),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Clean beginnings",
                aim: "The note is there at once: no scoop, no click, no puff of air",
                videos: &["zD93yklO9yE", "3IKXjTZUs-s"],
                drills: &[
                    drill(
                        "Short notes",
                        "goo",
                        "Short, light, all alike",
                        0.6,
                        Notes(&[
                            (0, 0.7),
                            (R, 0.3),
                            (0, 0.7),
                            (R, 0.3),
                            (0, 0.7),
                            (R, 0.3),
                            (0, 0.7),
                            (R, 1.3),
                        ]),
                        &[2, 4, 5, 7, 5, 4],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Short, then long",
                        "goo",
                        "The long one begins like the short ones",
                        0.6,
                        Notes(&[(0, 0.7), (R, 0.3), (0, 0.7), (R, 0.3), (0, 4.0), (R, 2.0)]),
                        &[2, 4, 5, 4],
                        Middle,
                        Hit(0.65),
                    ),
                ],
            },
            Lesson {
                name: "From hum to vowel",
                aim: "Keep the buzz in the face when the mouth opens",
                videos: &["hqCu6YI_81s", "ryuf_tv231c"],
                drills: &[
                    drill(
                        "Mmm-ah",
                        "mmm-ah",
                        "Hum, then open on the third count",
                        1.0,
                        Notes(&[(0, 6.0), (R, 2.0)]),
                        &[2, 4, 5, 7],
                        Middle,
                        Steady(35.0),
                    ),
                    drill(
                        "Hum down",
                        "mmm",
                        "Join the notes",
                        0.7,
                        Notes(&[(7, 1.0), (5, 1.0), (4, 1.0), (2, 1.0), (0, 2.0), (R, 2.0)]),
                        FIVE,
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Join the notes",
                aim: "One line, not five notes",
                videos: &["ALQn0GMT6cQ"],
                drills: &[
                    drill(
                        "Five up and down",
                        "noo",
                        "Join the notes",
                        0.6,
                        Notes(&[
                            (0, 1.0),
                            (2, 1.0),
                            (4, 1.0),
                            (5, 1.0),
                            (7, 1.0),
                            (5, 1.0),
                            (4, 1.0),
                            (2, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        FIVE,
                        Middle,
                        Hit(0.65),
                    ),
                    drill(
                        "Three and back",
                        "mee",
                        "Join the notes",
                        0.6,
                        Notes(&[(0, 1.0), (4, 1.0), (7, 1.0), (4, 1.0), (0, 2.0), (R, 2.0)]),
                        FIVE,
                        Middle,
                        Hit(0.65),
                    ),
                ],
            },
        ],
    },
    Level {
        name: "Your ear",
        lessons: &[
            Lesson {
                name: "Steps",
                aim: "Know where do is all the time",
                videos: &["-S2D-BxSkBU", "3eT2NoTYwNA"],
                drills: &[
                    drill(
                        "Steps by name",
                        "do",
                        "Listen, then sing it back",
                        0.7,
                        Echo(
                            &[&[0, 2, 4], &[4, 5, 7], &[7, 5, 4, 2, 0], &[0, 2, 4, 5, 7]],
                            true,
                        ),
                        &[0, 2],
                        Middle,
                        Hit(0.65),
                    ),
                    drill(
                        "Steps from do",
                        "do",
                        "Hear do, find the rest yourself",
                        0.8,
                        Echo(&[&[0, 2], &[0, 2, 4], &[0, 2, 4, 2, 0]], false),
                        &[0, 3],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Thirds and fifths",
                aim: "Hear the note before you sing it",
                videos: &["EazFLAA-Pog", "LF6Zl-Uu-Ls"],
                drills: &[
                    drill(
                        "Skips back",
                        "do",
                        "Listen, then sing it back",
                        0.8,
                        Echo(&[&[0, 4], &[0, 7], &[4, 0], &[7, 4, 0], &[0, 4, 7]], true),
                        &[0, 2],
                        Middle,
                        Hit(0.65),
                    ),
                    drill(
                        "Skips from do",
                        "do",
                        "Hear do, find the rest yourself",
                        0.9,
                        Echo(&[&[0, 4], &[0, 7], &[0, 7, 4]], false),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Wide skips",
                aim: "Aim for the middle of the note, not from below",
                videos: &["bBKH3sNeikg"],
                drills: &[
                    drill(
                        "Fourth, sixth, octave",
                        "do",
                        "Listen, then sing it back",
                        0.9,
                        Echo(&[&[0, 5], &[0, 9], &[0, 12], &[12, 0], &[7, 12]], true),
                        &[0],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Mixed from do",
                        "do",
                        "Hear do, find the rest yourself",
                        0.9,
                        Echo(&[&[0, 5], &[0, 9, 7], &[0, 12], &[0, 4, 9]], false),
                        &[0],
                        Middle,
                        Hit(0.55),
                    ),
                ],
            },
            Lesson {
                name: "Remember a phrase",
                aim: "Hear it once more inside before you begin",
                videos: &["hR3oE7CECJM"],
                drills: &[
                    drill(
                        "Five notes back",
                        "la",
                        "Listen, then sing it back",
                        0.55,
                        Echo(
                            &[
                                &[0, 2, 4, 2, 7],
                                &[7, 5, 4, 5, 2],
                                &[4, 7, 9, 7, 4],
                                &[0, 7, 5, 4, 0],
                            ],
                            true,
                        ),
                        &[0],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Seven notes back",
                        "la",
                        "Listen, then sing it back",
                        0.5,
                        Echo(
                            &[
                                &[0, 2, 4, 5, 4, 2, 0],
                                &[7, 9, 7, 5, 4, 2, 0],
                                &[0, 4, 7, 5, 4, 2, 4],
                            ],
                            true,
                        ),
                        &[0],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
        ],
    },
    Level {
        name: "Chest, head and between",
        lessons: &[
            Lesson {
                name: "Chest voice",
                aim: "As you speak: easy, with a buzz in the chest",
                videos: &["Rg2qjuzloKE"],
                drills: &[
                    drill(
                        "Low five",
                        "yah",
                        "As if speaking",
                        0.6,
                        Notes(&[(7, 1.0), (5, 1.0), (4, 1.0), (2, 1.0), (0, 2.0), (R, 2.0)]),
                        &[0, 1, 2, 3, 2, 1],
                        Low,
                        Hit(0.6),
                    ),
                    drill(
                        "Low hold",
                        "ah",
                        "Do not press for more",
                        1.0,
                        Notes(&[(0, 5.0), (R, 2.0)]),
                        &[1, 2, 3, 2],
                        Low,
                        Steady(35.0),
                    ),
                ],
            },
            Lesson {
                name: "Head voice",
                aim: "Light and narrow, like an owl",
                videos: &["KaMJ9YvnUNw", "qxQOespT4Bs"],
                drills: &[
                    drill(
                        "Owl",
                        "hoo",
                        "Light, no push",
                        1.0,
                        Slide(&[(7, 0.0), (0, 3.0), (R, 2.0)]),
                        &[-4, -2, 0],
                        High,
                        Hit(0.5),
                    ),
                    drill(
                        "High five down",
                        "hoo",
                        "Light, no push",
                        0.6,
                        Notes(&[(7, 1.0), (5, 1.0), (4, 1.0), (2, 1.0), (0, 2.0), (R, 2.0)]),
                        &[-5, -3, -2, 0],
                        High,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Over the bridge",
                aim: "Let it become lighter on the way up; do not carry the weight",
                videos: &["pYsO7HX84P8", "_XKDm46W2po"],
                drills: &[
                    drill(
                        "Octave slide",
                        "oo",
                        "One voice from bottom to top",
                        1.0,
                        Slide(&[(0, 0.0), (12, 4.0), (0, 4.0), (R, 2.0)]),
                        &[0, 1, 2, 3],
                        Middle,
                        Hit(0.5),
                    ),
                    drill(
                        "Octave steps",
                        "gee",
                        "The top is as small as the bottom",
                        0.5,
                        Notes(&[
                            (0, 1.0),
                            (4, 1.0),
                            (7, 1.0),
                            (12, 1.0),
                            (7, 1.0),
                            (4, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        &[0, 1, 2, 3],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Mix",
                aim: "Speak it on the pitch: bright, not loud",
                videos: &["POy09B_r-34", "-e5ULS6EURU"],
                drills: &[
                    drill(
                        "Nay",
                        "nay",
                        "Bright and a little cheeky, not loud",
                        0.45,
                        Notes(&[
                            (12, 1.0),
                            (12, 1.0),
                            (12, 1.0),
                            (12, 1.0),
                            (7, 1.0),
                            (4, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        &[-3, -2, -1, 0],
                        High,
                        Hit(0.6),
                    ),
                    drill(
                        "Mum",
                        "mum",
                        "The jaw hangs",
                        0.45,
                        Notes(&[
                            (0, 1.0),
                            (4, 1.0),
                            (7, 1.0),
                            (12, 1.0),
                            (12, 1.0),
                            (7, 1.0),
                            (4, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        &[-3, -2, -1, 0],
                        High,
                        Hit(0.6),
                    ),
                ],
            },
        ],
    },
    Level {
        name: "Colour and control",
        lessons: &[
            Lesson {
                name: "Vowels",
                aim: "The tongue changes, the note does not",
                videos: &["i4r_jcgWimg", "96KWLPo1Fpg"],
                drills: &[
                    drill(
                        "Five vowels",
                        "ee eh ah oh oo",
                        "One vowel for each count, on one note",
                        1.0,
                        Notes(&[(0, 5.0), (R, 2.0)]),
                        &[2, 4, 5, 7],
                        Middle,
                        Steady(35.0),
                    ),
                    drill(
                        "Vowels on a scale",
                        "ee ah oo",
                        "One vowel a round",
                        0.5,
                        Notes(&[
                            (0, 1.0),
                            (2, 1.0),
                            (4, 1.0),
                            (5, 1.0),
                            (7, 1.0),
                            (5, 1.0),
                            (4, 1.0),
                            (2, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        FIVE,
                        Middle,
                        Hit(0.65),
                    ),
                ],
            },
            Lesson {
                name: "Loud and soft",
                aim: "Only the volume changes, not the pitch",
                videos: &["RVc4biG6-14", "AljwFZMojV4"],
                drills: &[
                    drill(
                        "Swell",
                        "ah",
                        "Soft, loud, soft",
                        1.0,
                        Notes(&[(0, 8.0), (R, 3.0)]),
                        &[2, 4, 5],
                        Middle,
                        Swell,
                    ),
                    drill(
                        "Swell, steady pitch",
                        "oh",
                        "Soft, loud, soft, on one pitch",
                        1.0,
                        Notes(&[(0, 8.0), (R, 3.0)]),
                        &[3, 5],
                        Middle,
                        Steady(35.0),
                    ),
                ],
            },
            Lesson {
                name: "Vibrato",
                aim: "It comes when the throat is loose. Never shake it",
                videos: &["OLfwxzY-l7o", "gXVVQ-5o5YE"],
                drills: &[
                    drill(
                        "Slow wave",
                        "ah",
                        "Between two neighbours, faster each time",
                        0.5,
                        Notes(&[
                            (0, 1.0),
                            (1, 1.0),
                            (0, 1.0),
                            (1, 1.0),
                            (0, 0.5),
                            (1, 0.5),
                            (0, 0.5),
                            (1, 0.5),
                            (0, 3.0),
                            (R, 2.0),
                        ]),
                        &[2, 4, 5],
                        Middle,
                        Hit(0.5),
                    ),
                    drill(
                        "Let it wave",
                        "ah",
                        "Hold straight, then let go",
                        1.0,
                        Notes(&[(0, 7.0), (R, 3.0)]),
                        &[2, 4, 5],
                        Middle,
                        Vibrato,
                    ),
                ],
            },
            Lesson {
                name: "Joined and short",
                aim: "The same notes both ways, equally in tune",
                videos: &["Zw5N6Dk9KnI"],
                drills: &[
                    drill(
                        "Broken chord, joined",
                        "ah",
                        "One line",
                        0.5,
                        Notes(&[
                            (0, 1.0),
                            (4, 1.0),
                            (7, 1.0),
                            (12, 2.0),
                            (7, 1.0),
                            (4, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        &[0, 1, 2, 3],
                        Middle,
                        Hit(0.65),
                    ),
                    drill(
                        "Broken chord, short",
                        "ha",
                        "Each from the belly",
                        0.5,
                        Notes(&[
                            (0, 0.6),
                            (R, 0.4),
                            (4, 0.6),
                            (R, 0.4),
                            (7, 0.6),
                            (R, 0.4),
                            (12, 0.6),
                            (R, 0.4),
                            (7, 0.6),
                            (R, 0.4),
                            (4, 0.6),
                            (R, 0.4),
                            (0, 1.0),
                            (R, 2.0),
                        ]),
                        &[0, 1, 2, 3],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
        ],
    },
    Level {
        name: "Runs and strength",
        lessons: &[
            Lesson {
                name: "Fast notes",
                aim: "Every note its own place. Slower is better than smeared",
                videos: &["7WDfTJIJetY", "ftfrxhYD1os"],
                drills: &[
                    drill(
                        "Five, fast",
                        "ah",
                        "Clear, not smeared",
                        0.28,
                        Notes(&[
                            (0, 1.0),
                            (2, 1.0),
                            (4, 1.0),
                            (5, 1.0),
                            (7, 1.0),
                            (5, 1.0),
                            (4, 1.0),
                            (2, 1.0),
                            (0, 3.0),
                            (R, 4.0),
                        ]),
                        &[0, 1, 2, 3, 4, 5],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Nine, fast",
                        "ah",
                        "Clear, not smeared",
                        0.26,
                        Notes(&[
                            (0, 1.0),
                            (2, 1.0),
                            (4, 1.0),
                            (5, 1.0),
                            (7, 1.0),
                            (9, 1.0),
                            (11, 1.0),
                            (12, 1.0),
                            (14, 1.0),
                            (12, 1.0),
                            (11, 1.0),
                            (9, 1.0),
                            (7, 1.0),
                            (5, 1.0),
                            (4, 1.0),
                            (2, 1.0),
                            (0, 3.0),
                            (R, 5.0),
                        ]),
                        &[0, 1],
                        Middle,
                        Hit(0.55),
                    ),
                ],
            },
            Lesson {
                name: "Runs of pop and soul",
                aim: "Learn it slowly; speed comes by itself",
                videos: &["hVvrF2rOufo", "wKqQmmRIjrk"],
                drills: &[
                    drill(
                        "Five-tone run down",
                        "yeah",
                        "Fall from note to note",
                        0.32,
                        Notes(&[
                            (12, 1.0),
                            (9, 1.0),
                            (7, 1.0),
                            (4, 1.0),
                            (2, 1.0),
                            (0, 3.0),
                            (R, 4.0),
                        ]),
                        &[0, 1, 2, 3],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Blue run",
                        "oh",
                        "The low third is the colour",
                        0.36,
                        Notes(&[
                            (0, 1.0),
                            (3, 1.0),
                            (5, 1.0),
                            (6, 1.0),
                            (7, 1.0),
                            (10, 1.0),
                            (7, 1.0),
                            (5, 1.0),
                            (3, 1.0),
                            (0, 3.0),
                            (R, 4.0),
                        ]),
                        &[0, 1, 2],
                        Middle,
                        Hit(0.55),
                    ),
                ],
            },
            Lesson {
                name: "Half steps",
                aim: "The smallest step is harder than the largest",
                videos: &["LauVoXN7iwY"],
                drills: &[
                    drill(
                        "Half steps up",
                        "noo",
                        "Think of every step",
                        0.6,
                        Notes(&[(0, 1.0), (1, 1.0), (2, 1.0), (3, 1.0), (4, 2.0), (R, 2.0)]),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Half steps down",
                        "noo",
                        "Do not sink",
                        0.6,
                        Notes(&[
                            (5, 1.0),
                            (4, 1.0),
                            (3, 1.0),
                            (2, 1.0),
                            (1, 1.0),
                            (0, 2.0),
                            (R, 2.0),
                        ]),
                        &[0, 2, 4],
                        Middle,
                        Hit(0.6),
                    ),
                ],
            },
            Lesson {
                name: "Strong high notes",
                aim: "Call, do not shout. Stop at the first scratch",
                videos: &["3bylCYaXHgc", "FOkxljQPIXA"],
                drills: &[
                    drill(
                        "Call",
                        "hey",
                        "As if across the street, and rest",
                        0.6,
                        Notes(&[(0, 0.8), (R, 0.2), (5, 1.5), (R, 2.5)]),
                        &[-1, 0, 1, 2],
                        Middle,
                        Hit(0.6),
                    ),
                    drill(
                        "Call and hold",
                        "hey",
                        "Bright and easy, and rest",
                        0.8,
                        Notes(&[(7, 3.0), (R, 3.0)]),
                        &[-2, -1, 0, 1],
                        Middle,
                        Steady(45.0),
                    ),
                ],
            },
        ],
    },
];

pub struct Video {
    /// What YouTube calls it.
    pub id: &'static str,
    pub name: &'static str,
    pub who: &'static str,
    pub minutes: u32,
    pub topic: &'static str,
}

const fn video(
    topic: &'static str,
    id: &'static str,
    name: &'static str,
    who: &'static str,
    minutes: u32,
) -> Video {
    Video {
        id,
        name,
        who,
        minutes,
        topic,
    }
}

/// Lessons by others. They open in the browser: nothing is downloaded, and
/// they stay with those who made them. All looked up on 30 December 2026.
pub const VIDEOS: &[Video] = &[
    video(
        "Begin here",
        "jog-nfLldRI",
        "Your first singing lesson",
        "Ramsey Voice Studio",
        11,
    ),
    video(
        "Begin here",
        "9-1Padxsmio",
        "How to warm up your voice",
        "New York Vocal Coaching",
        15,
    ),
    video(
        "Begin here",
        "Plm0T4xQWFw",
        "Warm-up in ten minutes",
        "Singeo",
        10,
    ),
    video(
        "Begin here",
        "KfnxccMdi-A",
        "Seven exercises",
        "New York Vocal Coaching",
        19,
    ),
    video(
        "Begin here",
        "LauVoXN7iwY",
        "What to practise",
        "New York Vocal Coaching",
        17,
    ),
    video(
        "How the voice works",
        "-1Fv7IPmJo4",
        "Inside an opera singer's throat",
        "The Royal Institution",
        4,
    ),
    video(
        "How the voice works",
        "JF8rlKuSoFM",
        "How the body makes voice and speech",
        "US National Institutes of Health",
        4,
    ),
    video(
        "How the voice works",
        "0xYDvwvmBIM",
        "Singing through a straw",
        "National Center for Voice and Speech",
        5,
    ),
    video(
        "How the voice works",
        "BRJUwQW_3Gs",
        "Why the straw works",
        "National Center for Voice and Speech",
        5,
    ),
    video(
        "Breath and posture",
        "GwFdntVDQn0",
        "Posture for singing",
        "Healthy Vocal Technique",
        7,
    ),
    video(
        "Breath and posture",
        "FSkwDqP-1ZA",
        "Anatomy of breathing",
        "Berklee Online",
        6,
    ),
    video(
        "Breath and posture",
        "oDrhkt8KIA4",
        "Appoggio breathing",
        "New York Vocal Coaching",
        13,
    ),
    video(
        "Breath and posture",
        "RbxxqHJymBI",
        "Five breathing exercises",
        "Healthy Vocal Technique",
        9,
    ),
    video(
        "Breath and posture",
        "Zw5N6Dk9KnI",
        "The muscles of breath support",
        "Opus Myo",
        18,
    ),
    video(
        "Pitch and ear",
        "00vt7RAvG70",
        "How to match pitch",
        "Berklee Online",
        4,
    ),
    video(
        "Pitch and ear",
        "sW0kDEtH53I",
        "Pitch in ten minutes",
        "Singeo",
        10,
    ),
    video(
        "Pitch and ear",
        "bBKH3sNeikg",
        "Three exercises for pitch",
        "Ramsey Voice Studio",
        14,
    ),
    video(
        "Pitch and ear",
        "EazFLAA-Pog",
        "Ear training, level 1",
        "Jacobs Vocal Academy",
        5,
    ),
    video(
        "Pitch and ear",
        "LF6Zl-Uu-Ls",
        "Ear training to sing along",
        "Singeo",
        9,
    ),
    video(
        "Pitch and ear",
        "-S2D-BxSkBU",
        "Sight singing and do re mi",
        "Brad Harrison Music",
        12,
    ),
    video(
        "Pitch and ear",
        "3eT2NoTYwNA",
        "Daily scales and triads",
        "The Singing School",
        4,
    ),
    video(
        "Pitch and ear",
        "hR3oE7CECJM",
        "Singing the roots of chords",
        "Berklee Online",
        2,
    ),
    video(
        "Pitch and ear",
        "-xBjXfquTUA",
        "Singing harmonies",
        "Singeo",
        10,
    ),
    video(
        "Tone",
        "3IKXjTZUs-s",
        "Beginnings and endings of notes",
        "Dr Dan's Voice Essentials",
        8,
    ),
    video(
        "Tone",
        "zD93yklO9yE",
        "How notes begin",
        "Healthy Vocal Technique",
        12,
    ),
    video(
        "Tone",
        "ryuf_tv231c",
        "The tongue when singing",
        "Singgeek",
        13,
    ),
    video("Tone", "hqCu6YI_81s", "Resonance", "Henry Frater", 2),
    video(
        "Tone",
        "ALQn0GMT6cQ",
        "Clear vowels, joined notes",
        "Healthy Vocal Technique",
        16,
    ),
    video(
        "Tone",
        "i4r_jcgWimg",
        "Vowels one by one",
        "Vocal Warmups with Kathleen",
        12,
    ),
    video(
        "Tone",
        "96KWLPo1Fpg",
        "Better diction",
        "Healthy Vocal Technique",
        12,
    ),
    video(
        "Chest, head and mix",
        "Rg2qjuzloKE",
        "Chest voice",
        "New York Vocal Coaching",
        12,
    ),
    video(
        "Chest, head and mix",
        "KaMJ9YvnUNw",
        "Head voice",
        "New York Vocal Coaching",
        13,
    ),
    video(
        "Chest, head and mix",
        "qxQOespT4Bs",
        "Falsetto and head voice",
        "New York Vocal Coaching",
        7,
    ),
    video(
        "Chest, head and mix",
        "pYsO7HX84P8",
        "Find your mix",
        "New York Vocal Coaching",
        16,
    ),
    video(
        "Chest, head and mix",
        "_XKDm46W2po",
        "Between the registers",
        "Tina's Vocal Studio",
        10,
    ),
    video(
        "Chest, head and mix",
        "POy09B_r-34",
        "Daily mix exercises",
        "Jacobs Vocal Academy",
        10,
    ),
    video("Chest, head and mix", "-e5ULS6EURU", "Twang", "Singgeek", 7),
    video(
        "Control",
        "RVc4biG6-14",
        "Loud and soft on one note",
        "Jacobs Vocal Academy",
        8,
    ),
    video(
        "Control",
        "AljwFZMojV4",
        "Volume and texture",
        "Healthy Vocal Technique",
        10,
    ),
    video(
        "Control",
        "OLfwxzY-l7o",
        "An exercise for vibrato",
        "Power To Sing",
        6,
    ),
    video(
        "Control",
        "gXVVQ-5o5YE",
        "Singing with vibrato",
        "Singeo",
        8,
    ),
    video(
        "Runs and strength",
        "7WDfTJIJetY",
        "An exercise for agility",
        "Jacobs Vocal Academy",
        3,
    ),
    video(
        "Runs and strength",
        "ftfrxhYD1os",
        "Daily agility",
        "Jacobs Vocal Academy",
        26,
    ),
    video(
        "Runs and strength",
        "hVvrF2rOufo",
        "Riffs and runs, advanced",
        "Aussie Vocal Coach",
        14,
    ),
    video(
        "Runs and strength",
        "wKqQmmRIjrk",
        "Sing the blues scale",
        "Berklee Online",
        3,
    ),
    video(
        "Runs and strength",
        "3bylCYaXHgc",
        "High notes without strain",
        "Studio West",
        23,
    ),
    video(
        "Runs and strength",
        "FOkxljQPIXA",
        "Five tips for belting",
        "Tina's Vocal Studio",
        10,
    ),
    video(
        "On stage",
        "rfeYdOaNW9Q",
        "Phrasing",
        "Healthy Vocal Technique",
        12,
    ),
    video(
        "On stage",
        "UdbaRF7iRaQ",
        "Singing with feeling",
        "Healthy Vocal Technique",
        8,
    ),
    video(
        "On stage",
        "BMbvcgeD5Ok",
        "Using a microphone",
        "Sweetwater",
        12,
    ),
    video(
        "On stage",
        "M71ROlMHisI",
        "Learning lyrics fast",
        "Freya Casey",
        10,
    ),
    video(
        "On stage",
        "V9CYkJmlG8k",
        "Joyce DiDonato teaches",
        "Royal Ballet and Opera",
        107,
    ),
    video(
        "On stage",
        "_-A5RRCgJnc",
        "Joyce DiDonato teaches",
        "Carnegie Hall",
        133,
    ),
    video(
        "Care",
        "u-72j-WmA18",
        "Taking care of your voice",
        "Sweetwater",
        6,
    ),
    video(
        "Care",
        "MMg9XxFo4xM",
        "Keeping the voice healthy",
        "Berklee Online",
        4,
    ),
];

/// All drills in the order they are learned, with the number of their lesson.
pub fn drills() -> impl Iterator<Item = (usize, &'static Drill)> {
    lessons()
        .enumerate()
        .flat_map(|(i, l)| l.drills.iter().map(move |d| (i, d)))
}

pub fn lessons() -> impl Iterator<Item = &'static Lesson> {
    LEVELS.iter().flat_map(|l| l.lessons)
}

impl Drill {
    /// Worked out for a voice from `low` to `high`, beginning after `wait`.
    pub fn plan(&self, low: i32, high: i32, wait: f64) -> Plan {
        let first = match self.place {
            Low => low,
            Middle => first_note(low, high),
            // Its highest note is that of the voice, less one to be safe.
            High => (high - 1 - self.ex.top()).max(low),
        };
        // Some rounds are sung lower than the first.
        let down = self.ex.shifts.iter().copied().min().unwrap_or(0);
        self.ex.plan(first.max(low - down), high, wait)
    }
}

/// How a drill went.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// From 0 to 1; what counts as passed depends on the goal.
    pub score: f32,
    pub passed: bool,
    /// In words, such as "7 of 9 notes".
    pub shown: String,
}

/// On the note for a good part of its time, in any octave. The first moment is
/// left out: there the microphone may hear the piano instead of you.
pub fn hit(trace: &[Point], n: &Note) -> bool {
    let from = trace.partition_point(|p| p.0 < n.start + 0.15);
    // Who follows the tone is a little late.
    let to = trace.partition_point(|p| p.0 < n.end + 0.1);
    let target = n.midi as f32;
    let on = |p: &Point| (fold(p.1, target) - target).abs() < 0.6;
    let on_time: f64 = trace[from..to]
        .windows(2)
        .filter(|w| on(&w[0]) && on(&w[1]))
        .map(|w| (w[1].0 - w[0].0).min(0.1))
        .sum();
    // Of a fast note little is left after that moment.
    on_time > 0.4 * (n.end - n.start - 0.15)
}

/// The points inside a note, without its first moment, if it was sung.
fn held<'a>(trace: &'a [Point], n: &Note, skip: f64) -> Option<&'a [Point]> {
    let from = trace.partition_point(|p| p.0 < n.start + skip);
    let to = trace.partition_point(|p| p.0 < n.end);
    let part = trace.get(from..to)?;
    let sung = part
        .windows(2)
        .map(|w| (w[1].0 - w[0].0).min(0.1))
        .sum::<f64>();
    (sung > 0.6 * (n.end - n.start - skip)).then_some(part)
}

/// How far the pitch wanders from its own middle, in cents.
fn wander(part: &[Point]) -> f32 {
    let n = part.len().max(1) as f32;
    let mean = part.iter().map(|p| p.1).sum::<f32>() / n;
    100.0 * (part.iter().map(|p| (p.1 - mean).powi(2)).sum::<f32>() / n).sqrt()
}

/// How often a second it waves, and how far to each side in cents.
fn wave(part: &[Point]) -> (f32, f32) {
    let (Some(a), Some(b)) = (part.first(), part.last()) else {
        return (0.0, 0.0);
    };
    // Against its own average over about one wave, so that drifting off is
    // not taken for one.
    let from_mean: Vec<f32> = part
        .iter()
        .map(|p| {
            let near = |q: &&Point| (q.0 - p.0).abs() < 0.11;
            let (n, sum) = part
                .iter()
                .filter(near)
                .fold((0, 0.0), |s, q| (s.0 + 1, s.1 + q.1));
            p.1 - sum / n as f32
        })
        .collect();
    let size = (from_mean.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt();
    // A wave crosses the middle twice. Small shivers around it do not count.
    let (mut turns, mut side) = (0, 0.0);
    for x in &from_mean {
        if x.abs() > size * 0.5 && x.signum() != side {
            turns += 1;
            side = x.signum();
        }
    }
    let secs = (b.0 - a.0).max(0.1) as f32;
    (turns as f32 / 2.0 / secs, size * 141.0)
}

fn mean(levels: &[Point], from: f64, to: f64) -> f32 {
    let a = levels.partition_point(|p| p.0 < from);
    let b = levels.partition_point(|p| p.0 < to);
    levels[a..b].iter().map(|p| p.1).sum::<f32>() / (b - a).max(1) as f32
}

/// `trace` is the pitch and `levels` the loudness of the microphone, both over
/// the time of the plan.
pub fn judge(goal: Goal, plan: &Plan, trace: &[Point], levels: &[Point]) -> Mark {
    let of = |good: usize, all: usize, need: f32, what: &str| {
        let score = good as f32 / all.max(1) as f32;
        Mark {
            score,
            passed: all > 0 && score >= need,
            shown: format!("{good} of {all} {what}"),
        }
    };
    let notes = &plan.notes;
    match goal {
        Hit(need) => {
            let good = notes.iter().filter(|n| hit(trace, n)).count();
            of(good, notes.len(), need, "notes")
        }
        Steady(most) => {
            let sung = notes.iter().filter_map(|n| held(trace, n, 0.5));
            let all: Vec<f32> = sung.map(wander).collect();
            if all.len() * 3 < notes.len() * 2 {
                return of(all.len(), notes.len(), 0.67, "notes held");
            }
            let cents = all.iter().sum::<f32>() / all.len() as f32;
            Mark {
                score: (most / cents.max(1.0)).min(1.0),
                passed: cents <= most,
                shown: format!("Within {cents:.0} cents"),
            }
        }
        Swell => {
            let good = |n: &&Note| {
                let long = n.end - n.start;
                let at = |a: f64, b: f64| mean(levels, n.start + long * a, n.start + long * b);
                let ends = at(0.05, 0.25).max(at(0.8, 1.0));
                held(trace, n, 0.5).is_some() && at(0.4, 0.65) > 1.4 * ends
            };
            of(
                notes.iter().filter(good).count(),
                notes.len(),
                0.6,
                "swells",
            )
        }
        Vibrato => {
            let good = |n: &&Note| {
                let late = held(trace, n, 0.5 * (n.end - n.start));
                let (often, wide) = late.map_or((0.0, 0.0), wave);
                (4.0..=8.0).contains(&often) && (12.0..=150.0).contains(&wide)
            };
            of(
                notes.iter().filter(good).count(),
                notes.len(),
                0.6,
                "notes with vibrato",
            )
        }
        Breath => {
            let room = plan.breaths.iter().filter(|b| b.2);
            let room = room
                .map(|b| mean(levels, b.0, b.1))
                .fold(f32::MAX, f32::min);
            let outs: Vec<_> = plan.breaths.iter().filter(|b| !b.2).collect();
            let good = |b: &&&(f64, f64, bool)| {
                let part = |k: usize| {
                    let each = (b.1 - b.0) / 5.0;
                    mean(levels, b.0 + k as f64 * each, b.0 + (k + 1) as f64 * each)
                };
                // The first fifth is the beginning, which may come late.
                let parts = [1, 2, 3, 4].map(part);
                let most = parts.iter().copied().fold(0.0, f32::max);
                let least = parts.iter().copied().fold(f32::MAX, f32::min);
                least > 1.5 * room && least > 0.35 * most
            };
            of(
                outs.iter().filter(good).count(),
                outs.len(),
                0.6,
                "breaths even",
            )
        }
    }
}

/// What someone reached in the course, by the name of each drill.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Progress(BTreeMap<String, Done>);

#[derive(Clone, Debug, PartialEq)]
struct Done {
    best: f32,
    shown: String,
    passed: bool,
    again: SrsState,
}

impl Progress {
    pub fn read(text: &str) -> Self {
        let line = |l: &str| {
            let mut p = l.split('\t');
            let name = p.next()?.to_string();
            let mut number = || p.next()?.parse::<f64>().ok().filter(|x| x.is_finite());
            let (best, passed) = (number()? as f32, number()? > 0.0);
            let again = SrsState {
                ease: number()?.clamp(1.3, 5.0),
                interval_days: number()?.max(0.0),
                reps: number()? as u32,
                due_at: number()? as i64,
            };
            let shown = p.next().unwrap_or_default().to_string();
            Some((
                name,
                Done {
                    best,
                    shown,
                    passed,
                    again,
                },
            ))
        };
        Self(text.lines().filter_map(line).collect())
    }

    pub fn write(&self) -> String {
        let line = |(name, d): (&String, &Done)| {
            let a = d.again;
            format!(
                "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                d.best, d.passed as u8, a.ease, a.interval_days, a.reps, a.due_at, d.shown
            )
        };
        self.0.iter().map(line).collect()
    }

    /// Passed at least once.
    pub fn passed(&self, d: &Drill) -> bool {
        self.0.get(d.ex.name).is_some_and(|x| x.passed)
    }

    /// The best result so far, in words.
    pub fn best(&self, d: &Drill) -> Option<&str> {
        self.0.get(d.ex.name).map(|x| x.shown.as_str())
    }

    pub fn note(&mut self, d: &Drill, m: &Mark, now: i64) {
        let x = self.0.entry(d.ex.name.into()).or_insert(Done {
            best: -1.0,
            shown: String::new(),
            passed: false,
            again: SrsState::default(),
        });
        if m.score > x.best {
            (x.best, x.shown) = (m.score, m.shown.clone());
        }
        // Sung twice on one day it is still remembered for one day.
        if m.passed && x.again.due_at > now {
            return;
        }
        x.passed |= m.passed;
        if x.passed {
            let quality = if m.passed { 4 } else { 2 };
            x.again = srs::review(x.again, quality, now);
        }
    }

    /// The first drill that was never passed.
    pub fn next(&self) -> Option<usize> {
        drills().position(|(_, d)| !self.passed(d))
    }

    /// What to sing today: the lesson that comes next, one drill until it
    /// works and then the other; then up to four from before whose time has
    /// come, from different lessons. The number of each in `drills`.
    pub fn today(&self, now: i64) -> (Vec<usize>, Vec<usize>) {
        let next = self.next();
        let lesson = next.and_then(|i| drills().nth(i)).map(|d| d.0);
        let new = drills()
            .enumerate()
            .filter(|(_, (l, d))| Some(*l) == lesson && !self.passed(d))
            .map(|(i, _)| i)
            .collect();
        let mut due: Vec<(i64, usize)> = drills()
            .enumerate()
            .filter(|(_, (l, _))| Some(*l) != lesson)
            .filter_map(|(i, (_, d))| {
                let at = self.0.get(d.ex.name).filter(|x| x.passed)?.again.due_at;
                (at <= now).then_some((at, i))
            })
            .collect();
        due.sort_unstable();
        due.truncate(4);
        // Neighbours in the course are alike, so they are taken in turns.
        due.sort_unstable_by_key(|d| d.1);
        let half = due.len().div_ceil(2);
        let (a, b) = due.split_at(half);
        let mixed = (0..half).flat_map(|k| [a.get(k), b.get(k)]);
        (new, mixed.flatten().map(|d| d.1).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sings a plan, `off` semitones beside it, at 60 points a second.
    fn sing(p: &Plan, off: impl Fn(f64) -> f32) -> Vec<Point> {
        let steps = (p.end * 60.0) as usize;
        let at = |t: f64| p.notes.iter().find(|n| (n.start..n.end).contains(&t));
        (0..steps)
            .map(|i| i as f64 / 60.0)
            .filter_map(|t| Some((t, at(t)?.midi as f32 + off(t))))
            .collect()
    }

    #[test]
    fn every_drill_fits_every_voice_and_can_be_passed() {
        let mut names: Vec<_> = drills().map(|d| d.1.ex.name).collect();
        let all = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all, "progress is kept by name");
        for (low, high) in [(48, 72), (40, 60), (55, 81), (50, 58)] {
            for (_, d) in drills() {
                let p = d.plan(low, high, 4.0);
                let name = d.ex.name;
                assert!(
                    p.notes.iter().all(|n| (low..=high).contains(&n.midi)),
                    "{name} {low} {high}"
                );
                assert!(p.end < 90.0, "{name} {}", p.end);
                let waves = |t: f64| 0.4 * (std::f64::consts::TAU * 6.0 * t).sin() as f32;
                let trace = sing(&p, |t| if d.goal == Vibrato { waves(t) } else { 0.0 });
                let swell = |t: f64| {
                    let n = p.notes.iter().find(|n| (n.start..n.end).contains(&t));
                    let hill = |n: &Note| 0.5 - ((t - n.start) / (n.end - n.start) - 0.5).abs();
                    let air = p.breaths.iter().any(|b| !b.2 && (b.0..b.1).contains(&t));
                    (0.01 + n.map_or(0.0, hill) + air as u8 as f64 * 0.2) as f32
                };
                let levels: Vec<Point> = (0..(p.end * 60.0) as usize)
                    .map(|i| (i as f64 / 60.0, swell(i as f64 / 60.0)))
                    .collect();
                let m = judge(d.goal, &p, &trace, &levels);
                assert!(m.passed, "{name}: {m:?}");
                // Silence passes nothing.
                let quiet: Vec<Point> = levels.iter().map(|l| (l.0, 0.01)).collect();
                assert!(!judge(d.goal, &p, &[], &quiet).passed, "{name}");
            }
        }
    }

    #[test]
    fn what_is_wrong_does_not_pass() {
        let find = |name| drills().find(|d| d.1.ex.name == name).unwrap().1;
        let of = |name, off: &dyn Fn(f64) -> f32| {
            let d = find(name);
            let p = d.plan(48, 72, 4.0);
            judge(d.goal, &p, &sing(&p, off), &[])
        };
        assert!(!of("One note back", &|_| 2.0).passed);
        // Wanders slowly by a semitone.
        assert!(!of("Four counts", &|t| t.sin() as f32).passed);
        // Straight, and shaken twice as fast as a voice can.
        assert!(!of("Let it wave", &|_| 0.0).passed);
        assert!(!of("Let it wave", &|t| 0.4 * (t * 75.0).sin() as f32).passed);
    }

    #[test]
    fn a_day_has_the_next_lesson_and_what_is_due() {
        let day = 86_400;
        let good = Mark {
            score: 1.0,
            passed: true,
            shown: "6 of 6 notes".into(),
        };
        let mut p = Progress::default();
        assert_eq!(p.today(0), (vec![0, 1], vec![]));
        for (_, d) in drills().take(6) {
            p.note(d, &good, 0);
        }
        // On the same day nothing comes back; the next lesson is there.
        assert_eq!(p.today(60), (vec![6, 7], vec![]));
        assert_eq!(p.today(day), (vec![6, 7], vec![0, 2, 1, 3]));
        // Passed again, one stays away for days.
        p.note(drills().next().unwrap().1, &good, day);
        assert!(!p.today(2 * day).1.contains(&0));
        for (_, d) in drills().take(6).skip(1) {
            p.note(d, &good, day);
        }
        assert!(p.today(2 * day).1.is_empty());
        assert!(p.today(9 * day).1.contains(&0));
        assert_eq!(Progress::read(&p.write()), p);
        assert_eq!(Progress::read("nonsense\n\t\t\n"), Progress::default());
    }

    #[test]
    fn lessons_point_to_videos_that_are_listed() {
        for l in lessons() {
            assert!(!l.videos.is_empty(), "{}", l.name);
            for v in l.videos {
                assert!(VIDEOS.iter().any(|x| x.id == *v), "{v}");
            }
        }
        let mut ids: Vec<_> = VIDEOS.iter().map(|v| v.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), VIDEOS.len());
    }
}
