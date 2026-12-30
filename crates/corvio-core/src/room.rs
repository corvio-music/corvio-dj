//! Dubbing with others: who is there, what they said, and what it was worth.
//! The host decides; guests ask. Nothing here knows of a network: messages
//! are bytes in and bytes out, and what comes in is not trusted.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::practice::scene::VOICES;
use crate::practice::take::Take;

/// Everyone, the host included.
pub const MOST: usize = 12;
/// What can be called out while someone's dub plays.
pub const CALLS: [&str; 4] = ["Bravo", "Haha", "What", "Boo"];
/// Voices are sent with no more than this.
const RATE: u32 = 24000;

/// The film a room is about. Everyone needs the file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct About {
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Piece {
    line: usize,
    start: f64,
    end: f64,
    shift: f64,
    sr: u32,
    len: usize,
    voice: usize,
}

#[derive(Serialize, Deserialize)]
enum Message {
    /// From a guest, first of all.
    Hello {
        name: String,
    },
    /// What a guest is told about itself.
    You {
        id: u64,
    },
    People(Vec<Person>),
    Scene(About),
    /// The samples follow.
    Dub {
        who: u64,
        pieces: Vec<Piece>,
    },
    /// Everyone hears this one now; without a name all together.
    Play {
        who: Option<u64>,
    },
    Stars {
        who: u64,
        stars: u8,
    },
    Call {
        who: u64,
        what: usize,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: u64,
    pub name: String,
    pub stars: u32,
}

/// One line someone said.
#[derive(Clone)]
pub struct Voice {
    pub line: usize,
    pub take: Take,
    pub voice: &'static str,
}

/// What the screen has to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Another film: dubs of the old one are gone.
    Open(About),
    Play(Option<u64>),
    Call {
        who: u64,
        what: usize,
    },
}

#[derive(Default)]
pub struct Room {
    pub host: bool,
    pub me: u64,
    pub people: Vec<Person>,
    pub about: About,
    pub dubs: BTreeMap<u64, Vec<Voice>>,
    /// Who gave whom how much. Only the host knows.
    given: BTreeMap<(u64, u64), u8>,
    /// Messages to send: to one, or to everyone.
    pub out: Vec<(Option<u64>, Vec<u8>)>,
}

fn pack(m: &Message, sound: &[u8]) -> Vec<u8> {
    let head = serde_json::to_vec(m).unwrap_or_default();
    let mut out = (head.len() as u32).to_le_bytes().to_vec();
    out.extend(head);
    out.extend(sound);
    out
}

fn unpack(b: &[u8]) -> Option<(Message, &[u8])> {
    let (long, rest) = b.split_first_chunk::<4>()?;
    let long = u32::from_le_bytes(*long) as usize;
    let (head, sound) = rest.split_at_checked(long)?;
    Some((serde_json::from_slice(head).ok()?, sound))
}

fn tidy(name: &str) -> String {
    let name = name.chars().filter(|c| !c.is_control());
    let name: String = name.take(24).collect();
    match name.trim() {
        "" => "Someone".into(),
        n => n.into(),
    }
}

fn pack_dub(who: u64, voices: &[Voice]) -> Vec<u8> {
    let (mut pieces, mut sound) = (Vec::new(), Vec::new());
    for v in voices {
        let t = &v.take;
        let step = t.voice_sr.div_ceil(RATE).max(1) as usize;
        let mean = |c: &[f32]| c.iter().sum::<f32>() / c.len() as f32;
        let small = t.voice.chunks(step).map(mean);
        let from = sound.len();
        sound.extend(small.flat_map(|x| ((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
        pieces.push(Piece {
            line: v.line,
            start: t.start,
            end: t.end,
            shift: t.shift,
            // Not whole for 44.1 kHz by 2 only if odd, which no device is.
            sr: t.voice_sr / step as u32,
            len: (sound.len() - from) / 2,
            voice: VOICES.iter().position(|n| *n == v.voice).unwrap_or(0),
        });
    }
    pack(&Message::Dub { who, pieces }, &sound)
}

/// Nothing if any of it is not as it should be.
fn unpack_dub(pieces: &[Piece], mut sound: &[u8]) -> Option<Vec<Voice>> {
    let mut all = Vec::new();
    for p in pieces.iter().take(400) {
        let numbers = [p.start, p.end, p.shift];
        let fine = numbers.iter().all(|x| x.is_finite() && x.abs() < 1e4)
            && (8000..=200_000).contains(&p.sr);
        let (mine, rest) = sound.split_at_checked(p.len.checked_mul(2)?)?;
        sound = rest;
        if !fine {
            return None;
        }
        let samples = mine.chunks_exact(2);
        let samples = samples.map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32767.0);
        all.push(Voice {
            line: p.line,
            take: Take {
                voice: Arc::new(samples.collect()),
                voice_sr: p.sr,
                start: p.start,
                end: p.end,
                speed: 1.0,
                key: 0,
                shift: p.shift,
            },
            voice: VOICES.get(p.voice).copied().unwrap_or(VOICES[0]),
        });
    }
    Some(all)
}

impl Room {
    pub fn open(name: &str, about: About) -> Self {
        let me = Person {
            name: tidy(name),
            ..Person::default()
        };
        Self {
            host: true,
            people: vec![me],
            about,
            ..Self::default()
        }
    }

    /// Ask to come in. The host is number 0.
    pub fn enter(name: &str) -> Self {
        let mut r = Self::default();
        r.send(&Message::Hello { name: tidy(name) });
        r
    }

    fn send(&mut self, m: &Message) {
        self.out.push((None, pack(m, &[])));
    }

    fn tell(&mut self, who: u64, m: &Message) {
        self.out.push((Some(who), pack(m, &[])));
    }

    fn show_people(&mut self) {
        for p in &mut self.people {
            let to = self.given.iter().filter(|(k, _)| k.1 == p.id);
            p.stars = to.map(|(_, n)| *n as u32).sum();
        }
        let m = Message::People(self.people.clone());
        self.send(&m);
    }

    pub fn left(&mut self, who: u64) {
        self.people.retain(|p| p.id != who);
        self.dubs.remove(&who);
        self.given.retain(|k, _| k.0 != who && k.1 != who);
        if self.host {
            self.show_people();
        }
    }

    pub fn name(&self, who: u64) -> &str {
        let p = self.people.iter().find(|p| p.id == who);
        p.map_or("", |p| &p.name)
    }

    /// The host goes to another film.
    pub fn go_to(&mut self, about: About) {
        self.about = about.clone();
        self.dubs.clear();
        self.given.clear();
        self.send(&Message::Scene(about));
        self.show_people();
    }

    /// Give everyone your dub.
    pub fn show(&mut self, voices: Vec<Voice>) {
        self.out.push((None, pack_dub(self.me, &voices)));
        self.dubs.insert(self.me, voices);
    }

    /// The host starts it for everyone, and hears it too.
    pub fn play(&mut self, who: Option<u64>) {
        self.send(&Message::Play { who });
    }

    pub fn give(&mut self, who: u64, stars: u8) {
        if self.host {
            self.count(self.me, who, stars);
        } else {
            self.send(&Message::Stars { who, stars });
        }
    }

    pub fn call(&mut self, what: usize) {
        let who = self.me;
        self.send(&Message::Call { who, what });
    }

    /// Nobody votes for their own.
    fn count(&mut self, from: u64, who: u64, stars: u8) {
        if from != who && self.dubs.contains_key(&who) {
            self.given.insert((from, who), stars.min(5));
            self.show_people();
        }
    }

    /// The scene with a voice from each: every part is said by another one,
    /// as far as they said it.
    pub fn together(&self, parts: &[usize]) -> Vec<Voice> {
        let who: Vec<_> = self.dubs.values().collect();
        let line = |(i, part): (usize, &usize)| {
            let n = who.len().max(1);
            let next = (0..who.len()).map(|k| who[(part + k) % n]);
            let mut said = next.filter_map(|d| d.iter().find(|v| v.line == i));
            said.next().cloned()
        };
        parts.iter().enumerate().filter_map(line).collect()
    }

    /// A message from number `from`. The host passes on what is for all.
    pub fn take_in(&mut self, from: u64, bytes: &[u8]) -> Option<Do> {
        let (m, sound) = unpack(bytes)?;
        // Guests hear only from the host, which already checked.
        let known = !self.host || self.people.iter().any(|p| p.id == from);
        match m {
            Message::Hello { name } if self.host && !known && self.people.len() < MOST => {
                self.people.push(Person {
                    id: from,
                    name: tidy(&name),
                    stars: 0,
                });
                self.tell(from, &Message::You { id: from });
                let about = self.about.clone();
                self.tell(from, &Message::Scene(about));
                let dubs = self.dubs.iter().map(|(w, d)| (Some(from), pack_dub(*w, d)));
                let dubs: Vec<_> = dubs.collect();
                self.out.extend(dubs);
                self.show_people();
            }
            Message::You { id } if !self.host => self.me = id,
            Message::People(mut all) if !self.host => {
                all.truncate(MOST);
                for p in &mut all {
                    p.name = tidy(&p.name);
                }
                self.dubs.retain(|w, _| all.iter().any(|p| p.id == *w));
                self.people = all;
            }
            Message::Scene(about) if !self.host => {
                self.about = about.clone();
                self.dubs.clear();
                return Some(Do::Open(about));
            }
            Message::Dub { who, pieces } if known => {
                let who = if self.host { from } else { who };
                let voices = unpack_dub(&pieces, sound)?;
                if self.host {
                    self.out.push((None, pack_dub(who, &voices)));
                } else if who == self.me {
                    return None;
                }
                if self.dubs.len() < MOST || self.dubs.contains_key(&who) {
                    self.dubs.insert(who, voices);
                }
            }
            Message::Play { who } if !self.host => return Some(Do::Play(who)),
            Message::Stars { who, stars } if self.host && known => self.count(from, who, stars),
            Message::Call { who, what } if known && what < CALLS.len() => {
                if !self.host && who == self.me {
                    return None;
                }
                let who = if self.host { from } else { who };
                if self.host {
                    self.send(&Message::Call { who, what });
                }
                return Some(Do::Call { who, what });
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(line: usize, level: f32) -> Voice {
        Voice {
            line,
            take: Take {
                voice: Arc::new(vec![level; 4800]),
                voice_sr: 48000,
                start: 1.0,
                end: 1.1,
                speed: 1.0,
                key: 0,
                shift: 0.02,
            },
            voice: "Deep",
        }
    }

    /// Carry messages until there are none. `all[0]` hosts.
    fn carry(all: &mut [Room]) -> Vec<(usize, Do)> {
        let mut done = Vec::new();
        loop {
            let mut any = false;
            for i in 0..all.len() {
                for (to, bytes) in std::mem::take(&mut all[i].out) {
                    any = true;
                    let to: Vec<usize> = match (i, to) {
                        (0, Some(t)) => vec![t as usize],
                        (0, None) => (1..all.len()).collect(),
                        _ => vec![0],
                    };
                    for t in to {
                        let act = all[t].take_in(i as u64, &bytes);
                        done.extend(act.map(|a| (t, a)));
                    }
                }
            }
            if !any {
                return done;
            }
        }
    }

    #[test]
    fn a_room_shares_dubs_and_counts_stars() {
        let film = About {
            name: "Bridge".into(),
            bytes: 7,
        };
        let mut all = vec![
            Room::open("Host\n", film.clone()),
            Room::enter(""),
            Room::enter("Bea"),
        ];
        let done = carry(&mut all);
        assert!(done.contains(&(1, Do::Open(film.clone()))) && done.contains(&(2, Do::Open(film))));
        let names = |r: &Room| r.people.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&all[2]), ["Host", "Someone", "Bea"]);
        assert_eq!((all[1].me, all[2].me), (1, 2));

        all[1].show(vec![voice(0, 0.5), voice(1, 0.5)]);
        carry(&mut all);
        let got = &all[2].dubs[&1][1];
        assert_eq!((got.line, got.voice, got.take.voice_sr), (1, "Deep", 24000));
        assert!(got.take.voice.len() == 2400 && (got.take.voice[9] - 0.5).abs() < 0.001);

        all[2].give(1, 9);
        all[0].give(1, 4);
        all[1].give(1, 5);
        all[1].call(1);
        let done = carry(&mut all);
        assert_eq!(all[2].people[1].stars, 9, "5 at most, and none to oneself");
        let call = Do::Call { who: 1, what: 1 };
        assert_eq!(done, [(0, call.clone()), (2, call)]);

        // Two parts, two people: each says one.
        all[2].show(vec![voice(0, 0.1), voice(1, 0.1)]);
        carry(&mut all);
        let both = all[0].together(&[0, 1]);
        assert!(both[0].take.voice[0] > 0.4 && both[1].take.voice[0] < 0.2);

        all[0].play(Some(2));
        assert_eq!(carry(&mut all).len(), 2);
        all[0].left(1);
        carry(&mut all[..]);
        assert!(!all[2].dubs.contains_key(&1));
    }

    #[test]
    fn nobody_can_pretend_or_break_it() {
        let mut host = Room::open("H", About::default());
        // Not even here yet.
        let dub = pack_dub(0, &[voice(0, 0.5)]);
        assert!(host.take_in(5, &dub).is_none() && host.dubs.is_empty());
        let hello = pack(
            &Message::Hello {
                name: "x".repeat(99),
            },
            &[],
        );
        host.take_in(5, &hello);
        assert_eq!(host.people[1].name.len(), 24);
        host.take_in(5, &hello);
        assert_eq!(host.people.len(), 2, "only once");
        // Says it is the host's.
        host.take_in(5, &dub);
        assert!(host.dubs.contains_key(&5) && !host.dubs.contains_key(&0));
        // A guest can't play for all, or go to another film.
        let play = pack(&Message::Play { who: None }, &[]);
        assert!(host.take_in(5, &play).is_none());
        // Cut short, or not one of ours.
        host.dubs.clear();
        for n in [0, 3, 10, dub.len() - 1] {
            assert!(host.take_in(5, &dub[..n]).is_none());
        }
        assert!(host.dubs.is_empty());
        let huge = Piece {
            line: 0,
            start: 0.0,
            end: 0.0,
            shift: 0.0,
            sr: 24000,
            len: usize::MAX,
            voice: 0,
        };
        assert!(unpack_dub(&[huge], &[0; 8]).is_none());
    }
}
