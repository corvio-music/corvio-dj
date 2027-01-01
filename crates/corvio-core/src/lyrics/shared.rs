//! Songs that sing the same words, to go from one into the other on them.

use std::collections::{HashMap, HashSet};

use super::lrc;
use crate::practice::coach::pieces;

/// Words that fill a line and say nothing about it.
const SMALL: &str = "a an and are as at be been but by can cant could did do dont for from get \
    got had has have he her hes him his how i id if ill im in into is it its ive just la let like \
    me my na no not now of oh on one or our out she so some than that thats the them then there \
    theres these they this those to too uh up us was we well were what when where which who why \
    will with wont would yeah yes you youre your ooh ah hey cause gonna wanna";

/// A place in a song: a line, and a word in it.
pub type Spot = (usize, usize);

/// Words two songs have in common.
#[derive(Debug, Clone, PartialEq)]
pub struct Shared {
    pub path: String,
    pub words: String,
    /// Where they are in the song asked about, and in this one.
    pub from: Spot,
    pub to: Spot,
    /// When that line begins in this song.
    pub start: f64,
    pub weight: f32,
}

struct Line {
    at: usize,
    start: f64,
    words: Vec<String>,
}

/// The timed lines of many songs, by their words.
#[derive(Default)]
pub struct Library {
    songs: Vec<(String, Vec<Line>)>,
    by: HashMap<String, Vec<(usize, usize)>>,
    small: HashSet<&'static str>,
}

/// As it sounds, without commas and capitals.
fn plain(word: &str) -> String {
    let letters = word.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

fn plain_line(text: &str) -> Vec<String> {
    pieces(text).iter().map(|w| plain(w)).collect()
}

impl Library {
    /// From paths and their lyrics. Lines without a time are left out.
    pub fn new(songs: impl Iterator<Item = (String, String)>) -> Self {
        let mut all = Self {
            small: SMALL.split_whitespace().collect(),
            ..Self::default()
        };
        for (path, text) in songs {
            let mut seen = HashSet::new();
            let mut lines = Vec::new();
            for (at, l) in lrc::parse(&text).lines.iter().enumerate() {
                let words = plain_line(&l.text);
                // A chorus counts once.
                let (Some(start), true) = (l.start, seen.insert(words.clone())) else {
                    continue;
                };
                for w in words.iter().collect::<HashSet<_>>() {
                    if !all.small.contains(w.as_str()) {
                        let place = (all.songs.len(), lines.len());
                        all.by.entry(w.clone()).or_default().push(place);
                    }
                }
                lines.push(Line { at, start, words });
            }
            all.songs.push((path, lines));
        }
        all
    }

    /// How much a word says: rare ones more, and small ones next to nothing.
    fn weight(&self, word: &str) -> f32 {
        match self.by.get(word) {
            Some(at) => 1.0 + (self.songs.len() as f32 / at.len() as f32).ln().max(0.0),
            None => 0.1,
        }
    }

    /// For each other song, the words it shares best with these lines. The
    /// best songs first.
    pub fn like<'a>(
        &self,
        path: &str,
        lines: impl Iterator<Item = (usize, &'a str)>,
    ) -> Vec<Shared> {
        let mut best: HashMap<usize, Shared> = HashMap::new();
        let mut seen = HashSet::new();
        for (at, text) in lines {
            let own = plain_line(text);
            if !seen.insert(own.clone()) {
                continue;
            }
            let places = own.iter().filter_map(|w| self.by.get(w)).flatten();
            for &(song, line) in places.collect::<HashSet<_>>() {
                let (other, lines) = &self.songs[song];
                if other == path {
                    continue;
                }
                let l = &lines[line];
                let Some((a, b, n)) = self.run(&own, &l.words) else {
                    continue;
                };
                let weight = own[a..a + n].iter().map(|w| self.weight(w)).sum();
                // The earliest of equals, whatever order they come in.
                let order = |s: &Shared| (s.from, s.to);
                let better = best.get(&song).is_none_or(|s| {
                    weight > s.weight || weight == s.weight && ((at, a), (l.at, b)) < order(s)
                });
                if better {
                    let shared = Shared {
                        path: other.clone(),
                        words: pieces(text)[a..a + n].join(" "),
                        from: (at, a),
                        to: (l.at, b),
                        start: l.start,
                        weight,
                    };
                    best.insert(song, shared);
                }
            }
        }
        let mut all: Vec<Shared> = best.into_values().collect();
        all.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.path.cmp(&b.path)));
        all
    }

    /// The words in a row that weigh most: where in each line, and how many.
    /// Only small words are nothing.
    fn run(&self, a: &[String], b: &[String]) -> Option<(usize, usize, usize)> {
        let mut best = (0.0, None);
        for i in 0..a.len() {
            for j in 0..b.len() {
                if i > 0 && j > 0 && a[i - 1] == b[j - 1] {
                    continue; // Inside a run that was seen.
                }
                let same = a[i..].iter().zip(&b[j..]).take_while(|(x, y)| x == y);
                let words: Vec<&String> = same.map(|p| p.0).collect();
                let weight: f32 = words.iter().map(|w| self.weight(w)).sum();
                let says = words.iter().any(|w| self.by.contains_key(*w));
                if says && weight > best.0 {
                    best = (weight, Some((i, j, words.len())));
                }
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_that_sing_the_same_words() {
        let song = |path: &str, text: &str| (path.to_string(), text.to_string());
        let lib = Library::new(
            [
                song("own", "[00:01.00]Dancing in the moonlight"),
                song(
                    "long",
                    "[00:05.00]Hello\n[00:09.00]We were dancing, in the Moonlight!",
                ),
                song("one", "[00:03.00]Moonlight on the sea"),
                song("small", "[00:03.00]It was in the end"),
                song("untimed", "Dancing in the moonlight"),
            ]
            .into_iter(),
        );
        let lines = [
            (0, "I am"),
            (1, "Dancing in the moonlight"),
            (7, "Dancing in the moonlight"),
        ];
        let found = lib.like("own", lines.into_iter());
        let paths: Vec<&str> = found.iter().map(|s| s.path.as_str()).collect();
        assert_eq!(paths, ["long", "one"], "not itself, small words or untimed");
        assert_eq!(found[0].words, "Dancing in the moonlight");
        assert_eq!((found[0].from, found[0].to), ((1, 0), (1, 2)));
        assert_eq!((found[0].start, found[1].from), (9.0, (1, 3)));
    }
}
