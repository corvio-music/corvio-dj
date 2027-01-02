# Copies of others' code, changed

| | |
|---|---|
| [cpal](cpal) 0.15.3, Apache 2.0, from [RustAudio](https://github.com/RustAudio/cpal) | On Linux the sound comes back after a late buffer. Before, one was enough for silence until the next start. Only `src/host/alsa/mod.rs` is changed, where it says "Changed for Corvio DJ"; examples are left out |

cpal 0.18 has the same repair. It also names devices in another way and picks other formats, so moving there needs a test on Windows. Then this copy can go.
