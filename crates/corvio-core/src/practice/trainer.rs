//! A marked part of a song, learned slowly at first. The player says whether
//! it went well; nothing is measured.

use serde::{Deserialize, Serialize};

pub const SLOWEST: u32 = 50;
/// The speed a new part begins at, in percent.
pub const FIRST: u32 = 60;

/// Says nothing about the recording, so it can be sent to someone else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marked {
    pub name: String,
    /// In seconds of the song.
    pub start: f64,
    pub end: f64,
    /// The speed to go on with, in percent.
    pub speed: u32,
    /// The fastest that went well, or 0.
    #[serde(default)]
    pub reached: u32,
}

impl Marked {
    pub fn new(name: String, (start, end): (f64, f64)) -> Self {
        Self {
            name,
            start,
            end,
            speed: FIRST,
            reached: 0,
        }
    }

    /// It went well at this speed: a big step up.
    pub fn got_it(&mut self, at: u32) {
        self.reached = self.reached.max(at);
        self.speed = (at + 10).min(at.max(100));
    }

    /// Not yet: a small step down.
    pub fn again(&mut self, at: u32) {
        self.speed = at.saturating_sub(5).max(SLOWEST);
    }
}

pub fn write(parts: &[Marked]) -> String {
    serde_json::to_string(parts).expect("plain data")
}

/// What cannot be a part is left out.
pub fn read(text: &str) -> Vec<Marked> {
    let mut all: Vec<Marked> = serde_json::from_str(text).unwrap_or_default();
    all.retain(|p| p.start >= 0.0 && p.end - p.start > 0.1);
    for p in &mut all {
        p.speed = p.speed.clamp(SLOWEST, 125);
        p.reached = p.reached.min(125);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_decides_the_speed() {
        let mut p = Marked::new("Bridge, \"hard\"".into(), (3.0, 7.5));
        p.got_it(p.speed);
        assert_eq!((p.speed, p.reached), (70, 60));
        p.again(p.speed);
        p.again(p.speed);
        assert_eq!((p.speed, p.reached), (60, 60));
        p.again(52);
        assert_eq!(p.speed, 50);
        p.got_it(95);
        assert_eq!((p.speed, p.reached), (100, 95));
        p.got_it(100);
        assert_eq!((p.speed, p.reached), (100, 100));
        // Faster than the record, set by hand.
        p.got_it(110);
        assert_eq!((p.speed, p.reached), (110, 110));
        assert_eq!(read(&write(&[p.clone()])), [p]);
    }

    #[test]
    fn nonsense_is_left_out() {
        assert!(read("").is_empty() && read("[{]").is_empty());
        let bad = r#"[{"name":"a","start":5,"end":2,"speed":60},
                      {"name":"b","start":1,"end":2,"speed":9000}]"#;
        let all = read(bad);
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].speed, all[0].reached), (125, 0));
    }
}
