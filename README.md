<img src="apps/corvio-dj/icon.png" width="72" alt="">

# Corvio DJ

**DJ software that knows the words.** Two decks for the music you own, free and open source, for Windows.

> **Alpha.** Parts are missing, things change, and no real DJ controller has been tried with it yet. Don't rely on it for a night that matters.

![Two decks with the words of both songs under their waves, and a list of songs that sing the same words](docs/history/44-dj-words-same.webp)

[**Download CorvioDJ.exe**](https://github.com/corvio-music/corvio-dj/releases/latest/download/CorvioDJ.exe) · [What it can do](#what-it-can-do) · [Help build it](CONTRIBUTING.md) · [Plan](PLAN.md)

## A small side project, open to your ideas

This is a mini project beside [Corvio](https://github.com/corvio-music/corvio). **If you DJ and want something added, tell me:** message **sumbass3** on Discord, or [write it here](https://github.com/corvio-music/corvio-dj/issues/new?template=idea.yml). Nearly any feature a DJ really wants gets built, tested and added, however special it is. You don't have to write code: say how you would use it, and try it when it is there. If you do write code, [CONTRIBUTING.md](CONTRIBUTING.md) has tasks of every size.

[What DJs ask for](docs/WISHES.md) shows what is here, what is planned, and what can't be added, such as sound from Spotify or YouTube.

## Why this instead of Mixxx?

For most people today: don't, take [Mixxx](https://mixxx.org). It is free and open source too, with four decks, stems, macOS and Linux, over a hundred controllers and years of use.

Try this one if you want

- to mix by **words**, which Mixxx doesn't show at all
- a screen where **every block can be moved**, without writing a skin
- to **ask for a feature** and have a say in how it works

## What is different

Most DJ programs look at beats and keys. Corvio DJ also finds **when each word is sung**, on your computer and without an AI model.

- **Same words:** one song sings "hold on to the morning". The list shows your other songs that sing it too. Load one, and it waits on those words.
- **Cue on a word:** click a word under the wave, and the deck starts there.
- **Clashing voices:** where both songs would sing at once, the bar above the words turns red.

This is new, and in the code but not in the download yet: [build it](#build-it) to try it. It needs lyrics with times, from the file, from an `.lrc` beside it, or from [LRCLIB](https://lrclib.net), which receives title and artist. That can be turned off in Settings.

## What it can do

| | |
|---|---|
| **Decks** | Two, with running waves, platters, key lock, key change, slip, reverse, brake, Sync that keeps your push |
| **Pads** | Cues, rolls, jumps, samples, and correcting the beat by hand. Jumps also have keys of their own, and a knob on a controller (not in the download yet) |
| **Mixer** | Three bands, filter, gain, crossfader, limiter, headphones |
| **Effects** | Two at a time out of echo, reverb, flanger, phaser, repeat, gate and crush |
| **Voice** | On or off |
| **Songs** | Folders, playlists, a list of what comes next, songs that fit in tempo and key |
| **Screen** | Move, size and leave out every block; keep and share layouts; one can open when your controller is plugged in (not in the download yet) |
| **Look** | Black, Matt and five more, or your own: change every colour, or open a Mixxx skin or a [base16](https://github.com/tinted-theming/schemes) file, and its colours are taken (not in the download yet) |
| **Hands** | The whole keyboard, MIDI controllers, and a controller drawn on the screen to try without owning one |
| **Mixes** | Recording, and an automatic DJ |

**Missing:** four decks, separate drums and bass, macOS. Linux is started with the Raspberry Pi: [corvio-pi](https://github.com/corvio-music/corvio-pi). It plays files you own.

## Get it

Open [CorvioDJ.exe](https://github.com/corvio-music/corvio-dj/releases/latest/download/CorvioDJ.exe). There is nothing to install. Windows will probably say the publisher is unknown, because I haven't paid for a certificate: **More info**, then **Run anyway**.

It never changes your music files. It shares its library and settings with [Corvio](https://github.com/corvio-music/corvio), the program for learning songs, if you have both.

## Build it

With [Rust](https://rustup.rs) on Windows:

```powershell
cargo run --release -p corvio-dj
```

The first build takes ten minutes or more.

## Help

Own a DJ controller? Know a language other than English? Write Rust? [CONTRIBUTING.md](CONTRIBUTING.md) has a task for each, with where to start and when it is done.

[What it has and needs](docs/STRUCTURE.md) · [Controllers](docs/CONTROLLERS.md) · [What other open source DJ programs do](docs/OPEN_SOURCE.md) · [Log](docs/LOG.md) · [MIT licence](LICENSE) · [Picture credits](docs/CREDITS.md)
