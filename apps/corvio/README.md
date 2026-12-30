# Corvio

<img src="icon.png" width="72" alt="">

Learn to sing the songs you own, and play them. It has three places: **Learn**, **Library** and **Player**.

[Download](https://github.com/pranavshantagiri/corvio/releases/latest/download/Corvio.exe) · [What it does](../../README.md) · [Its open issues](https://github.com/pranavshantagiri/corvio/issues?q=is%3Aopen+label%3ACorvio)

```powershell
cargo run --release -p corvio
```

## Where its code is

This folder only starts the program and holds its icon. The rest is shared with [Corvio DJ](../corvio-dj) in `crates`.

| To change | Look in |
|---|---|
| Learn, Karaoke | `crates/corvio-app/src/app/screen.rs`, `sing.rs`, `trainer.rs`, `recall.rs` |
| Warm-up, course | `app/warm.rs`, `app/course.rs`; the exercises in `crates/corvio-core/src/practice` |
| Player and small windows | `app/deck.rs`, `app/player.rs`, `app/widget.rs` |
| Dub | `app/round.rs`, `app/movie.rs`, `app/together.rs` |
| Scores and pitch | `crates/corvio-core/src/practice`, `dsp/yin.rs` |
| Words and their timing | `crates/corvio-core/src/lyrics` |

How to start: [CONTRIBUTING.md](../../CONTRIBUTING.md#corvio).
