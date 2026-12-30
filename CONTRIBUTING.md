# Contributing to Corvio

Corvio is MIT licensed and early. Code, themes, scenes, pixel art, jokes, spelling rules, testing and bug reports all help. So does improving anything that is already here: nothing is finished.

## Pick a program

| | About | Run it | Its issues |
|---|---|---|---|
| **Corvio** | [Singing and playing](apps/corvio) | `cargo run -p corvio` | [Corvio](https://github.com/pranavshantagiri/corvio/issues?q=is%3Aopen+label%3ACorvio) |
| **Corvio DJ** | [Two decks](apps/corvio-dj) | `cargo run -p corvio-dj` | [Corvio DJ](https://github.com/pranavshantagiri/corvio/issues?q=is%3Aopen+label%3A%22Corvio+DJ%22) |

Both are in this one repository. The page of each program says which files are its own. A change in `crates/corvio-core`, or in shared parts such as the library, themes and settings, reaches both, so start both before you send it. `cargo test` tests both at once.

In issues and pull requests, say which program you mean.

## Pick by what you like

| I can | Look at |
|---|---|
| Draw | [Skins](#skins-themes-and-scenes), [Crovious](#crovious) |
| Pick colours | [Skins](#skins-themes-and-scenes) |
| Write jokes | [Crovious](#crovious) |
| Speak another language | [Languages](#languages) |
| Sing or play | [Without code](#without-code) |
| Mix songs, or own a DJ controller | [Corvio DJ](#corvio-dj) |
| Write Rust | [Corvio](#corvio), [Corvio DJ](#corvio-dj), [Platforms](#platforms) |
| Do signal processing | [Sound and algorithms](#sound-and-algorithms-cratescorvio-core) |

## Start

1. Install [Rust](https://rustup.rs) and run one of the two programs, as above.
2. Core tests take seconds: `cargo test -p corvio-core`.
3. Read [PLAN.md](PLAN.md) for the tasks and [docs/DESIGN.md](docs/DESIGN.md) for the reasons.

To test without touching your own library, copy the program somewhere and make a folder called `CorvioData` beside it. Without a microphone, set `CORVIO_TEST_MIC` to a WAV file; it becomes the microphone.

Not sure where to begin, or have an idea? Ask in [Discussions](https://github.com/pranavshantagiri/corvio/discussions). Found something broken? [Open an issue](https://github.com/pranavshantagiri/corvio/issues/new/choose).

## Open problems

Each has a number to beat or a clear finish. Say in its issue that you're on it, or write to **sumbass3** on Discord. The newest ones are in the [list of issues](https://github.com/pranavshantagiri/corvio/issues).

### Sound and algorithms (`crates/corvio-core`)

| Problem | Now | Goal | Where |
|---|---|---|---|
| Word timing on dense band recordings | 78% of words within 0.3 s | 85% | `lyrics/words.rs` |
| Hearing when a held word is let go | 0.23 s off | 0.10 s | `let_go` in `lyrics/words.rs` |
| Saying when a word time is unsure | nothing | a confidence per word | `lyrics/words.rs` |
| Taking the singer out without AI | mono songs and wide reverb fail | cleaner backing | `dsp/karaoke.rs` |
| Finding the melody under loud guitars | wrong notes in dense songs | a benchmark, then a better one | `practice/take.rs`, `dsp/yin.rs` |
| Tempo of a song (`tempo_check` measures it) | 62 of 68 songs right | 66 | `dsp/tempo.rs` |
| Playing without loading the whole song | whole song in memory | streaming | `audio/decode.rs` |

Measure word timing with 79 real songs:

```
python tools/get_jamendo.py
cargo run -q -p corvio-core --example word_check -- bench/jamendo
```

The download is about 410 MB. Its songs are for measuring only and must never be committed. `--each` shows every song, and `try=gap:1,gap:3` compares settings. Tune on French, German and Spanish and judge on English, so a result isn't fitted to its own test. Put before and after in the pull request.

### Languages

`lyrics/sounds.rs` turns spelling into rough sounds. English, French, German and Spanish have rules. Portuguese, Italian, Hindi written in Latin letters, Dutch, Polish and others need a table of about 30 lines each and a list of common words. No programming beyond the table.

### Corvio

- Dragging a word's start and end.
- Keyboard and screen reader use. Try it and report what is missing.
- 150% and 200% scaling, and small windows.
- A clearer Learn screen: people should see what to do next without reading.
- Better score screens: which lines, which notes, and progress over weeks.
- What a good free player still lacks: a folder view, history, ratings, lists that fill themselves. [The list](https://github.com/pranavshantagiri/corvio/issues/30).
- Speed: find something slow, measure it, make it faster.

### Corvio DJ

- [Try it with a real controller](https://github.com/pranavshantagiri/corvio/issues/22). No programming, and the most useful thing right now: nobody has yet.
- [Add your controller](https://github.com/pranavshantagiri/corvio/issues/23): one table in `hands.rs`.
- [A shorter delay between key and sound](https://github.com/pranavshantagiri/corvio/issues/25).
- [Everything the professional programs have](https://github.com/pranavshantagiri/corvio/issues/24): crates, stems, four decks and more.

### Skins: themes and scenes

A **theme** is a text file of colours and shape. A **scene** is what moves behind the notes as the song plays.

New ones:

- A theme of your own: Settings > Theme, change it, Save, then [share it](https://github.com/pranavshantagiri/corvio/issues/new?template=theme.yml). No programming.
- A scene of your own: a few pixel art layers that repeat sideways, and about ten lines in `scene.rs`. Ideas: a train window, rain on a street, a stage with lights, under water, space.
- Full skins like Winamp's, where buttons and panels are pictures too. Needs a design first; open an issue.
- Scenes loaded from a folder, so nobody has to build the app to add one.

Better versions of what is there:

| Skin | What it needs |
|---|---|
| End credits | A cyclist riding along, as in the end of an old handheld game, drawn by you. A path to ride on. A small town at the end instead of the city |
| Tokyo night | A skyline that looks like Tokyo: the tower, signs, trains going by. Twinkling windows |
| Dusk | A drawn scene in place of the hills made in code |
| Cream, Lavender | A scene each; they have none |
| Black | Sharper details: better icons, meters and knobs |
| All | Things that move with the beat or with your pitch |

Text must stay readable, and a test checks the built-in ones. Art must be yours or under a licence that allows sharing, with its source added to [docs/CREDITS.md](docs/CREDITS.md). No pictures from games, films or artists without permission, and no generated art.

### Crovious

- Lines for him in `mascot.rs`. Dry, short, a crow with grudges. The pigeon is his rival.
- Making him move: his shapes, joints and poses are ready in `art/crovious`.
- Hats.

### Platforms

Corvio is made on Windows. The libraries it uses also support macOS and Linux, but nobody has tried it there. A build that starts and plays the demo is a good first pull request.

### Without code

- Sing with it and report what felt late, wrong or confusing. Say which headphones: wireless ones add delay.
- Musicians, before Phase 7 (playing together) starts: what do you look at while playing together? Who should lead: a laptop, a phone, the drummer? What would each player need on their own screen?
- A real voice for the demo song.

## Rules

- No locks, allocation or frees on the audio thread. Heavy work off the interface thread.
- The core needs no AI. AI features may only be optional add-ons, off by default.
- Never change the user's music files, tags included. Never capture or download protected streams.
- Labels only in the interface: no slogans, tips or emojis. Crovious is the exception.
- Colours come from the theme, never written into a screen.
- One change per pull request. Say what changed, why, and how you checked it, including what you did not test. Add an entry to [docs/LOG.md](docs/LOG.md).
- Run `cargo fmt` and `cargo test` first.
