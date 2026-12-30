# Corvio

*Everyone starts with a caw.*

Learn to sing the songs you already own. Play one, sing over it, watch your pitch against the tune, then practise the lines you missed.

![The front page: the last song on a ledge with Crovious the crow, above a wall of covers](docs/front.webp)

It's a Windows app for your own audio files. It works offline and needs no AI. **This is the first release**, and it's still early, so expect rough edges.

## Get it

1. [Download Corvio.exe](https://github.com/pranavshantagiri/corvio/releases/latest/download/Corvio.exe) and open it. That's the whole program.
2. Press **Demo song**, then **Karaoke**, then the record button. Wear headphones. Orange is the tune, teal is you.
3. To keep it, choose **Settings > System > Start menu > Add**.

Windows will probably say the publisher is unknown, because I haven't paid for a certificate. Choose **More info**, then **Run anyway**, or build it yourself.

## What it does

- **Learn:** one line at a time, first its timing, then its tune. Miss it three times and it slows down, get it right and it speeds up.
- **Karaoke** with your pitch drawn live, a score for each line, and playback of your take.
- **Slow a line to half speed** without the voice going deep, or move the song up to six semitones either way.
- **Turn the singer down.** This works best when the voice is in the middle of the mix.
- **Lyrics** from the file, a `.lrc` beside it, or [LRCLIB](https://lrclib.net). Most only time whole lines, so Corvio finds each word itself: [how](docs/WORD_TIMING.md).
- **A proper music player:** a wall of covers, a record that turns, an equaliser, playlists, a small window for the corner of the screen (a record or a car display), and six themes you can change.
- **Warm-ups** with scales, and a harmony to sing above or below the tune.
- **Dub:** hear a line of a film, say it, see how close you came, and save the scene with your voice. Alone, or in a room with others over the internet. Or write your own words to a song and sing them.

**Corvio DJ** is a second program from the same code, for mixing: two decks, effects, samples, loops, and recording, from the keyboard or a DJ controller. It uses the same library. It comes with the next release; until then, `cargo run --release -p corvio-app --bin corvio-dj` starts it.

[Everything it does, and how each part works](docs/FEATURES.md)

Karaoke: orange is the tune, teal is you.

![Recording along to the demo song, with a score for each line](docs/screenshot.webp)

Learn: say or sing each word at its moment.

![Learning the first line of the demo song](docs/learn.webp)

Dubbing a line of *Tears of Steel* ((CC) Blender Foundation, mango.blender.org):

![A film scene with both voices drawn below it, judged S](docs/dub.webp)

The front page in Black, Walnut, Silver, Dusk, End credits and Tokyo night:

![The front page in all six themes](docs/themes.jpg)

The pictures show the newest code, except the two of Karaoke, whose top bar has changed since. The download is a few days older, so Dub, the small windows, the DJ board and the new front page come with the next release. It looked very different a week ago: [how it grew](docs/history/README.md).

## Your music stays with you

Songs, recordings and scores never leave your computer, with one exception: in a Dub room, the voices you choose to show go to the people in it, encrypted, and they can see your internet address. If a song has no lyrics, Corvio sends its title, artist, album and length to LRCLIB to look for them. You can turn that off in Settings > Lyrics.

## Known problems

- Removing the singer, and scoring, work less well on mono files and on voices with wide stereo effects.
- Japanese and Chinese lyrics aren't split into proper words yet.
- The word timing is an estimate. Notes only show where the melody was clear.

## Build it

You need [Rust](https://rustup.rs).

```powershell
cargo run --release -p corvio-app
```

The sound code is in `crates/corvio-core` and has no interface in it. `crates/corvio-app` is the window.

Want to help? [CONTRIBUTING.md](CONTRIBUTING.md) lists open problems, each with a number to beat. Plans are in the [roadmap](ROADMAP.md). Found a bug or made a theme? [Tell me](https://github.com/pranavshantagiri/corvio/issues/new/choose).

Questions, or just want to talk? I'm **sumbass3** on Discord.

[MIT](LICENSE). Picture credits are [here](docs/CREDITS.md).
