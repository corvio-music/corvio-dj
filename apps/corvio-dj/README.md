# Corvio DJ

<img src="icon.png" width="72" alt="">

Two decks for the songs you own. Mix with the laptop's keyboard, the mouse or a DJ controller. It has two places: **Decks** and **Library**, and shares its songs with [Corvio](../corvio).

![Two decks with their waves, the mixer between them and the songs below](../../docs/history/42-corvio-dj-decks.webp)

There is no download yet; it comes with the next release. Until then you need [Rust](https://rustup.rs):

```powershell
cargo run --release -p corvio-dj
```

[Its open issues](https://github.com/pranavshantagiri/corvio/issues?q=is%3Aopen+label%3A%22Corvio+DJ%22) · [What it has and what is missing](../../docs/STRUCTURE.md#dj-everything-in-three-sizes)

## Where its code is

This folder only starts the program and holds its icon. The rest is in `crates`.

| To change | Look in |
|---|---|
| Decks, mixer | `crates/corvio-app/src/app/dj.rs` |
| Folders, song list, Next | `crates/corvio-app/src/app/songs.rs` |
| Keyboard, controllers | `crates/corvio-app/src/app/hands.rs` |
| The sound of the decks | `crates/corvio-core/src/audio/desk.rs` |
| Effects | `crates/corvio-core/src/dsp/rack.rs` |
| Tempo and beats | `crates/corvio-core/src/dsp/tempo.rs` |

Everything in this table is used only by Corvio DJ, except tempo and beats.

No controller? **Controller** draws one on the screen, and it sends the same signals as a real one.

How to start: [CONTRIBUTING.md](../../CONTRIBUTING.md#corvio-dj).
