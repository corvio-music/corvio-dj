//! Themes made from the colours of other programs' themes: a Mixxx skin, or a
//! base16 file. Only colours are read. A skin's pictures and layout stay out.

use std::path::Path;

use egui::Color32;

use crate::theme::{brightness, contrast, shade, Theme, MATT};

/// Names and themes from a file the user chose: a Mixxx skin may hold several.
pub fn open(path: &Path) -> Result<Vec<(String, Theme)>, String> {
    let read = |p: &Path| -> Result<String, String> {
        let big = std::fs::metadata(p).map_err(|e| e.to_string())?.len() > 4_000_000;
        if big {
            return Err("the file is too large for a theme".into());
        }
        let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    };
    let text = read(path)?;
    let named = |p: &Path| {
        let name = p.file_stem().unwrap_or_default().to_string_lossy();
        match name.replace('.', " ").trim() {
            "" => "Theme".to_string(),
            n => n.to_string(),
        }
    };
    let kind = path.extension().unwrap_or_default().to_ascii_lowercase();
    let mut out = Vec::new();
    match kind.to_str() {
        Some("theme") => out.push((named(path), Theme::parse(&text))),
        Some("yaml" | "yml") => out.extend(base16(&text).map(|t| (named(path), t))),
        Some("xml") => {
            let dir = path.parent().unwrap_or(Path::new(""));
            let style = |xml: &str| -> String {
                let all = xml.split("<Style src=\"").skip(1);
                let all =
                    all.filter_map(|s| s.split(['"', '/', ':']).find(|f| f.ends_with(".qss")));
                // Only the name: nothing outside this folder is read.
                all.filter_map(|f| read(&dir.join(f)).ok()).collect()
            };
            let xml = without(&text, "<!--", "-->");
            let (head, rest) = xml.split_once("<Scheme>").unwrap_or((&xml, ""));
            let (schemes, tail) = rest.rsplit_once("</Scheme>").unwrap_or(("", rest));
            let own = style(head) + &style(tail);
            for s in schemes.split("<Scheme>") {
                let word = s
                    .split_once("<Name>")
                    .and_then(|x| x.1.split_once("</Name>"));
                let name = match word {
                    Some((w, _)) => format!("{} {}", named(dir), clean(w)),
                    None => named(dir),
                };
                let xml = format!("{s}{head}{tail}");
                let found = skin(&xml, &(own.clone() + &style(s)));
                out.extend(found.map(|t| (name, t)));
            }
        }
        _ => {}
    }
    if out.is_empty() {
        return Err("there are no colours in it".into());
    }
    Ok(out)
}

/// A name that a file can have.
fn clean(name: &str) -> String {
    let ok = |c: &char| c.is_alphanumeric() || " -_".contains(*c);
    name.chars()
        .filter(ok)
        .take(40)
        .collect::<String>()
        .trim()
        .into()
}

/// Sixteen colours, each with its place: <https://github.com/tinted-theming/home>.
fn base16(text: &str) -> Option<Theme> {
    let find = |key: &str| {
        text.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            let same = k.trim().trim_matches('"').eq_ignore_ascii_case(key);
            let v = v.trim().trim_start_matches(['"', '\'']);
            let v = v.trim_start_matches('#');
            same.then(|| colour(&format!("#{}", v.get(..6)?)))?
        })
    };
    let wall = find("base00")?;
    let mut t = from(wall, find("base01")?, find("base05")?);
    t.key = find("base02")?;
    t.select = t.key;
    t.miss = find("base08")?;
    t.song = find("base0D")?;
    t.you = find("base09")?;
    Some(finish(t))
}

/// What a style gives the first of these that it knows. The last rule wins.
fn rule(style: &str, who: &[&str], what: &[&str]) -> Option<Color32> {
    who.iter().find_map(|who| {
        let mut got = None;
        for part in style.split('}') {
            let (names, body) = part.split_once('{').unwrap_or(("", ""));
            if names.split(',').any(|n| n.trim() == *who) {
                let pairs = body.split(';').filter_map(|p| p.split_once(':'));
                let pairs = pairs.filter(|(k, _)| what.contains(&k.trim()));
                got = pairs.filter_map(|(_, v)| colour(v.trim())).last().or(got);
            }
        }
        got
    })
}

/// The colours of a Mixxx skin: from the names most skins share, or else by how
/// often they are used. Those of the decks are variables.
fn skin(xml: &str, style: &str) -> Option<Theme> {
    let (xml, style) = (
        without(xml, "<!--", "-->"),
        without(&without(style, "/*", "*/"), "<!--", "-->"),
    );
    let of = |text: &str, which: &[&str]| -> Vec<Color32> {
        let parts = text.split([';', '{', '}', '<', '>']);
        let pairs = parts.filter_map(|p| p.split_once(':'));
        let right = pairs.filter(|(k, _)| which.contains(&k.trim()));
        right.filter_map(|(_, v)| colour(v.trim())).collect()
    };
    let back = ["background-color", "background"];
    let mut backs = common(of(&style, &back));
    let wall = rule(&style, &["#SkinContainer", "#Mixxx"], &back);
    let wall = wall.or(of(&xml, &back).first().copied());
    backs.extend(wall);
    let plain = |c: &Color32| vivid(*c) < 60;
    let panel = rule(&style, &["#Deck1", "WTrackTableViewHeader::section"], &back);
    let panel = panel.or(backs.iter().find(|c| plain(c)).copied());
    let panel = panel.or(backs.first().copied())?;
    let inks = common(of(&style, &["color"]));
    let text = rule(&style, &["WSearchLineEdit", "WTrackTableView"], &["color"]);
    let text = text.or(inks.first().copied());
    let text = text.unwrap_or(Color32::GRAY);
    let mut t = from(wall.unwrap_or(panel), panel, text);
    let keys = [
        "#LibraryFeatureControls QPushButton",
        "#LibraryFeatureControls QPushButton:enabled",
    ];
    t.well = rule(&style, &["WTrackTableView"], &back).unwrap_or(t.well);
    t.key = rule(&style, &keys, &back).unwrap_or(t.key);
    t.weak = rule(&style, &["#KnobLabel", "#TrackComment"], &["color"]).unwrap_or(t.weak);
    let chosen = ["selection-background-color"];
    t.select = rule(&style, &["WTrackTableView"], &chosen).unwrap_or(t.select);

    let mut vars = Vec::new();
    for part in xml.split("<SetVariable").skip(1) {
        let name = part.split('"').nth(1).unwrap_or("");
        let value = part.split('>').nth(1).and_then(|v| v.split('<').next());
        if let Some(c) = value.and_then(|v| colour(v.trim())) {
            vars.push((name, c));
        }
    }
    let named = |k: &str| {
        let all = vars.iter().filter(move |v| v.0.starts_with(k));
        all.map(|v| v.1).collect::<Vec<_>>()
    };
    let mut decks = named("DeckSignalColor");
    decks.extend(named("SignalColor_"));
    decks.extend(named("SignalColor"));
    decks.extend(inks.iter().chain(&backs).filter(|c| vivid(**c) > 90));
    decks.retain(|c| vivid(*c) > 40);
    if let Some(a) = decks.first() {
        t.song = *a;
        let other = |c: &&Color32| apart(**c, *a) > 120;
        t.you = *decks.iter().find(other).unwrap_or(&t.you);
    }
    Some(finish(t))
}

/// The greys between a wall, a panel and the text on them.
fn from(wall: Color32, panel: Color32, text: Color32) -> Theme {
    let between = |f: f32| panel.lerp_to_gamma(text, f);
    Theme {
        case: wall,
        low: wall,
        panel,
        well: shade(wall, if brightness(panel) > 0.5 { 0.3 } else { -0.3 }),
        key: between(0.10),
        edge: between(0.18),
        text,
        weak: between(0.62),
        lit: text,
        select: between(0.20),
        ..MATT
    }
}

/// Whatever the colours were, everything must be readable afterwards.
fn finish(mut t: Theme) -> Theme {
    let light = brightness(t.panel) > 0.5;
    let away = if light {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    let towards = if light {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    let step = |c: Color32, to: Color32| {
        // At least one on, or the last steps would be lost in rounding.
        let f = |a: u8, b: u8| match a < b {
            true => (a as f32 + ((b - a) as f32 * 0.08).max(1.0)) as u8,
            false => (a as f32 - ((a - b) as f32 * 0.08).max(1.0).min(a as f32)) as u8,
        };
        Color32::from_rgb(f(c.r(), to.r()), f(c.g(), to.g()), f(c.b(), to.b()))
    };
    for c in [&mut t.case, &mut t.low, &mut t.panel, &mut t.well] {
        while contrast(*c, away) < 9.0 {
            *c = step(*c, towards);
        }
    }
    let backs = [t.case, t.low, t.panel, t.well];
    for (c, need) in [
        (&mut t.text, 7.5),
        (&mut t.lit, 7.5),
        (&mut t.weak, 4.0),
        (&mut t.song, 4.0),
        (&mut t.you, 4.0),
        (&mut t.miss, 4.0),
    ] {
        while backs.iter().any(|b| contrast(*c, *b) < need) {
            *c = step(*c, away);
        }
    }
    while contrast(t.key, t.text) < 4.5 {
        t.key = step(t.key, towards);
    }
    // Names of the songs on the decks stand on it in their colours.
    let on_it = [(t.text, 4.5), (t.song, 3.0), (t.you, 3.0)];
    while on_it.iter().any(|(c, need)| contrast(*c, t.select) < *need) {
        t.select = step(t.select, towards);
    }
    // Crovious must not sink into the panel.
    let by = if light { -0.55 } else { 0.22 };
    (t.crow, t.throat, t.beak) = (shade(t.panel, by), t.song, t.you);
    t
}

/// The most used first.
fn common(all: Vec<Color32>) -> Vec<Color32> {
    let mut out: Vec<(Color32, usize)> = Vec::new();
    for c in all {
        match out.iter_mut().find(|x| x.0 == c) {
            Some(x) => x.1 += 1,
            None => out.push((c, 1)),
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.1));
    out.into_iter().map(|x| x.0).collect()
}

/// How far from grey, 0 to 255.
fn vivid(c: Color32) -> u8 {
    c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b())
}

fn apart(a: Color32, b: Color32) -> u32 {
    let d = |a: u8, b: u8| a.abs_diff(b) as u32;
    d(a.r(), b.r()) + d(a.g(), b.g()) + d(a.b(), b.b())
}

/// `#rgb`, `#rrggbb`, or `#aarrggbb` as Qt writes it. Others are left out, and
/// those one sees through.
fn colour(s: &str) -> Option<Color32> {
    let hex: String = s
        .strip_prefix('#')?
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    let v = u32::from_str_radix(&hex, 16).ok()?;
    let b = |v: u32, by: u32| (v >> by) as u8;
    match hex.len() {
        3 => {
            let f = |by| (b(v, by) & 15) * 17;
            Some(Color32::from_rgb(f(8), f(4), f(0)))
        }
        8 if b(v, 24) < 200 => None,
        6 | 8 => Some(Color32::from_rgb(b(v, 16), b(v, 8), b(v, 0))),
        _ => None,
    }
}

fn without(text: &str, from: &str, to: &str) -> String {
    let mut parts = text.split(from);
    let mut out = parts.next().unwrap_or("").to_string();
    for p in parts {
        out += p.split_once(to).map_or("", |x| x.1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readable(t: &Theme) {
        for back in [t.case, t.panel, t.well] {
            assert!(contrast(t.text, back) >= 7.0, "{t:?}");
            for c in [t.weak, t.song, t.you, t.miss] {
                assert!(contrast(c, back) >= 3.0, "{c:?} on {back:?}");
            }
        }
        for c in [t.text, t.song, t.you] {
            assert!(contrast(c, t.select) >= 3.0, "{c:?} when chosen");
        }
    }

    #[test]
    fn a_skin_gives_its_colours() {
        let xml = r##"<skin><!-- <SetVariable name="SignalColor_12">#00ff00</SetVariable> -->
            <Style>#Mixxx { background-color: #101214; }</Style>
            <SetVariable name="SignalBgColor_12">#3A0440</SetVariable>
            <SetVariable name="SignalColor_12">#DF4DF0</SetVariable>
            <SetVariable name="SignalColor_34">#5EBAFF</SetVariable></skin>"##;
        let style = "/* WWidget { background-color: #ff0000; } */
            A { background-color: #222426; color: #d0d0d0; } B { background-color: #222426 }
            C { background-color: #80ffffff; color: #d0d0d0; border-color: #123456 }
            D { background: #5EBAFF; color: #000 }
            X, WTrackTableView { selection-background-color: #333; background-color: #0a0a0a }";
        let t = skin(xml, style).unwrap();
        let c = |h| colour(h).unwrap();
        assert_eq!(
            (t.case, t.panel, t.text),
            (c("#101214"), c("#222426"), c("#d0d0d0"))
        );
        assert_eq!((t.song, t.you), (c("#DF4DF0"), c("#5EBAFF")));
        assert_eq!((t.well, t.select), (c("#0a0a0a"), c("#333")));
        assert!(!t.bevel);
        readable(&t);
        assert!(skin("<skin/>", "").is_none());
    }

    #[test]
    fn base16_gives_its_colours() {
        let mut text = String::from("system: \"base16\"\nname: \"Some\"\npalette:\n");
        let all = "282828 383838 484848 585858 b8b8b8 d8d8d8 e8e8e8 f8f8f8 \
            ab4642 dc9656 f7ca88 a1b56c 86c1b9 7cafc2 ba8baf a16946";
        for (k, c) in all.split_whitespace().enumerate() {
            text += &format!("  base{k:02X}: \"#{c}\" # so\n");
        }
        let t = base16(&text).unwrap();
        assert_eq!(t.case, colour("#282828").unwrap());
        assert_eq!(t.song, colour("#7cafc2").unwrap());
        readable(&t);
        // The older way, without a sign and without a palette.
        assert_eq!(base16(&text.replace('#', "")), Some(t));
        assert!(base16("name: x").is_none());
    }

    /// Skins from a folder: `CORVIO_SKINS=folder cargo test skins_of -- --ignored`.
    #[test]
    #[ignore]
    fn skins_of_a_folder() {
        for d in std::fs::read_dir(std::env::var("CORVIO_SKINS").unwrap()).unwrap() {
            let d = d.unwrap().path();
            if d.is_dir() {
                for (name, t) in open(&d.join("skin.xml")).unwrap() {
                    readable(&t);
                    println!("== {name}\n{}", t.to_text());
                }
            }
        }
    }

    /// A theme nobody could read is made readable, and it ends.
    #[test]
    fn bad_colours_are_mended() {
        for (a, b) in [(0x77, 0x78), (0, 0), (255, 255), (0x90, 0x10)] {
            let g = Color32::from_gray;
            let t = finish(Theme {
                song: g(a),
                you: g(b),
                miss: g(a),
                ..from(g(a), g(a), g(b))
            });
            readable(&t);
        }
    }
}
