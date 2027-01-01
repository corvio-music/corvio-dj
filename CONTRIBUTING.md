# Help build Corvio DJ

Pick a task, say in its issue that you are on it, and ask there if anything is unclear. Questions without an issue go to [Discussions](https://github.com/pranavshantagiri/corvio-dj/discussions), or to **sumbass3** on Discord. What DJs ask for most: [WISHES.md](docs/WISHES.md).

## Pick a task

### Good to start with

| Task | About |
|---|---|
| [Try it with a real controller](https://github.com/pranavshantagiri/corvio-dj/issues/1) | An evening, no code: nobody has yet |
| [Add your controller](https://github.com/pranavshantagiri/corvio-dj/issues/2) | A day, with the device |
| [Same words: small words in your language](https://github.com/pranavshantagiri/corvio-dj/issues/5) | An hour, no Rust needed |
| [Cues: names and colours](https://github.com/pranavshantagiri/corvio-dj/issues/6) | A day |
| [Share a theme](https://github.com/pranavshantagiri/corvio-dj/issues/new?template=theme.yml) | Minutes, no code |
| [Songs: small covers in the list](https://github.com/pranavshantagiri/corvio-dj/issues/7) | A day |
| [Songs: say why one fits](https://github.com/pranavshantagiri/corvio-dj/issues/8) | A day or two |
| [Songs: stars, colours and comments](https://github.com/pranavshantagiri/corvio-dj/issues/20) | Two days |
| [Songs: sort by two columns](https://github.com/pranavshantagiri/corvio-dj/issues/21) | An evening or two |
| [Controller maps as files to share](https://github.com/pranavshantagiri/corvio-dj/issues/9) | A day or two |

### Words: what makes it different

| Task | About |
|---|---|
| [Word mixing: start the second deck on the word by itself](https://github.com/pranavshantagiri/corvio-dj/issues/10) | Several days |
| [Safe moments: the best place for a change](https://github.com/pranavshantagiri/corvio-dj/issues/11) | Several days |
| [Find a song by humming it](https://github.com/pranavshantagiri/corvio-dj/issues/12) | A week or more |
| [Trainer: repeat a change, slowly and then faster](https://github.com/pranavshantagiri/corvio-dj/issues/13) | A week or more |

### Decks and sound

| Task | About |
|---|---|
| [Better sound at another tempo](https://github.com/pranavshantagiri/corvio-dj/issues/14) | Several days |
| [Intro and outro: where the music begins and ends](https://github.com/pranavshantagiri/corvio-dj/issues/15) | Several days |
| [Automatic goes on while the window is minimised](https://github.com/pranavshantagiri/corvio-dj/issues/16) | A day or two |
| [Undo a load](https://github.com/pranavshantagiri/corvio-dj/issues/17) | A day or two |
| [Play stem files: drums, bass, voice and rest](https://github.com/pranavshantagiri/corvio-dj/issues/22) | A week or more |
| [Beats that follow a band](https://github.com/pranavshantagiri/corvio-dj/issues/23) | A week or more |
| [A second window for another screen](https://github.com/pranavshantagiri/corvio-dj/issues/24) | Several days |
| [A shorter delay between key and sound](https://github.com/pranavshantagiri/corvio-dj/issues/4) | A week or more |

### Your songs

| Task | About |
|---|---|
| [Cues and beats from rekordbox](https://github.com/pranavshantagiri/corvio-dj/issues/18) | A week or more |
| [Hear a song in the headphones before loading it](https://github.com/pranavshantagiri/corvio-dj/issues/19) | Several days |

Every issue says why it matters, where to start and when it is done. All of them: [good first issues](https://github.com/pranavshantagiri/corvio-dj/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) · [help wanted](https://github.com/pranavshantagiri/corvio-dj/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22). **Want something else?** If a DJ would use it, it will most likely be added. [Say what is missing](https://github.com/pranavshantagiri/corvio-dj/issues/new?template=idea.yml) before you write much code.

## Run it

You need Windows and [Rust](https://rustup.rs).

```powershell
cargo run -p corvio-dj
```

The first build takes ten minutes or more, later ones seconds to a minute. To leave your own library alone, copy `corvio-dj.exe` from `target/debug` somewhere and make a folder `CorvioData` beside it.

```powershell
cargo test -p corvio-core
cargo test -p corvio-app -- --test-threads=1
cargo fmt --all
```

GitHub runs the tests again on your pull request.

## Find your way

| To change | Look in |
|---|---|
| Decks, mixer, waves | `crates/corvio-app/src/app/dj.rs` |
| Words on the decks, Same words | `crates/corvio-app/src/app/same.rs` |
| Folders, song list, Next | `crates/corvio-app/src/app/songs.rs` |
| Keyboard, controllers | `crates/corvio-app/src/app/hands.rs` |
| The sound of the decks, Sync | `crates/corvio-core/src/audio/desk.rs` |
| Effects | `crates/corvio-core/src/dsp/rack.rs` |
| Tempo and beats | `crates/corvio-core/src/dsp/tempo.rs` |
| Finding songs that share words | `crates/corvio-core/src/lyrics/shared.rs` |
| When each word is sung | `crates/corvio-core/src/lyrics/words.rs` |

`corvio-core` has no screens, so it builds and tests fast. The code began as a copy of Corvio, so it still holds screens for learning and karaoke that cannot be reached here.

Look at a screen without opening a window; the picture goes to `target/look/now.png`:

```powershell
$env:CORVIO_STEPS = "dj;music:C:/your/songs;wait:1;shot:now"; cargo test -p corvio-app look::look -- --ignored --nocapture
```

## What a change needs

- **One thing per pull request**, with a title that says what is different for the user.
- **A test** for anything that can be wrong. A picture for anything that can be seen.
- **The audio thread never waits:** no locks, no allocation and no freeing in `desk.rs`, `rack.rs` or what they call.
- **Heavy work stays off the thread that draws.**
- **Your own code.** This is MIT. Learn from Mixxx, openDJ and other GPL programs, but do not copy or translate their code, skins or controller files. New libraries and pictures need a licence that fits MIT.
- **No protected streams**, and music files are never changed.
- **Short labels on the screen:** no slogans, no emojis, colours from the theme.

Say in the pull request what you could not test. "I have no controller" is fine.
