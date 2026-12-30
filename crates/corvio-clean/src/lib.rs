//! Taking the voice cleanly out of a song, with a trained model. Optional:
//! nothing of it comes with Corvio. `fetch` downloads it once the user asks.
//!
//! The model is UVR-MDX-NET Inst HQ 4 by the makers of Ultimate Vocal Remover
//! (MIT). It is given the spectrum of a few seconds and returns that of the
//! instruments. What is missing from the song then is the voice. In that,
//! GAME by OpenVPI (MIT) finds the notes.

mod model;
mod notes;
mod parts;

pub use model::instruments;
pub use notes::notes;
pub use parts::{fetch, installed, SIZE};
