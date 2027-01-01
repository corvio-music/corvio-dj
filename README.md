# Corvio DJ

<img src="apps/corvio-dj/icon.png" width="72" alt="">

Two decks for the songs you own. Mix with the laptop's keyboard, the mouse or a DJ controller.

![Two decks with their waves, the mixer between them and the songs below](docs/history/42-corvio-dj-decks.webp)

**An early alpha, and it waits.** It works, but for now the work goes into [Corvio](https://github.com/pranavshantagiri/corvio), the program for learning songs. No real DJ controller has been tried yet: **Controller** draws one on the screen that sends the same signals.

## Get it

[Download CorvioDJ.exe](https://github.com/pranavshantagiri/corvio-dj/releases/latest/download/CorvioDJ.exe) (Windows) and open it. Windows will probably say the publisher is unknown, because I haven't paid for a certificate: **More info**, then **Run anyway**.

It shares its library and settings with Corvio, if you have both.

## Build it

```powershell
cargo run --release -p corvio-dj
```

| To change | Look in |
|---|---|
| Decks, mixer | `crates/corvio-app/src/app/dj.rs` |
| Folders, song list, Next | `crates/corvio-app/src/app/songs.rs` |
| Keyboard, controllers | `crates/corvio-app/src/app/hands.rs` |
| The sound of the decks | `crates/corvio-core/src/audio/desk.rs` |
| Effects | `crates/corvio-core/src/dsp/rack.rs` |
| Tempo and beats | `crates/corvio-core/src/dsp/tempo.rs` |

The code began as a copy of Corvio, with its history up to 30 December 2026, so it still holds Corvio's screens for learning and karaoke, which cannot be reached here. Repairs made in Corvio since then have to be brought over by hand.

[What it has and needs](docs/STRUCTURE.md) · [Plan](PLAN.md) · [MIT](LICENSE) · [Picture credits](docs/CREDITS.md)
