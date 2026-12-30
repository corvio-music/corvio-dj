//! The files of the add-on: where they come from, and that they are the right
//! ones.

use std::io::Read;
use std::path::Path;

use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};

struct Part {
    url: &'static str,
    size: usize,
    /// SHA-256, as this program is about to run what is inside.
    hash: &'static str,
}

/// ONNX Runtime with DirectML 1.24.4 by Microsoft (MIT): what runs the model,
/// on any graphics chip. A zip.
const RUNTIME: Part = Part {
    url: "https://files.pythonhosted.org/packages/60/53/2bd2696fac19cf8ca55496a0bcfe431f3aff9579eabbb0e231dc238acf6f/onnxruntime_directml-1.24.4-cp313-cp313-win_amd64.whl",
    size: 25_112_253,
    hash: "2f1031cb2281e5b27cca9efe0b9399317c7286e4d226f7a79d4ab79bbd94d19e",
};
const MODEL: Part = Part {
    url: "https://github.com/TRvlvr/model_repo/releases/download/all_public_uvr_models/UVR-MDX-NET-Inst_HQ_4.onnx",
    size: 59_074_342,
    hash: "3c4b5b9b05090fdf238f38ba5046813982d50e2a652e9cb3324ea79720c3c9c8",
};

/// GAME 1.0.3, small, by OpenVPI (MIT): finds the notes in singing. A zip.
const NOTES: Part = Part {
    url: "https://github.com/openvpi/GAME/releases/download/v1.0.3/GAME-1.0.3-small-onnx.zip",
    size: 45_676_364,
    hash: "00ba0c64115b6b874d9ea4afd3e6cf822abda2a04e52569233b0a044fd40e4e8",
};

/// What is downloaded, in bytes.
pub const SIZE: usize = RUNTIME.size + MODEL.size + NOTES.size;

pub(crate) const DLLS: [&str; 2] = ["directml.dll", "onnxruntime.dll"];
pub(crate) const NET: &str = "voice.onnx";
/// In the order they are used.
pub(crate) const GAME: [&str; 5] = [
    "encoder.onnx",
    "dur2bd.onnx",
    "segmenter.onnx",
    "bd2dur.onnx",
    "estimator.onnx",
];

/// Whether all of it is in `dir`. `fetch` puts each file there complete.
pub fn installed(dir: &Path) -> bool {
    let mut all = DLLS.iter().chain(&GAME).chain([&NET]);
    all.all(|f| dir.join(f).is_file())
}

/// Download the add-on into `dir`. `on` is told how far it is, from 0 to 1,
/// and says whether to go on.
pub fn fetch(dir: &Path, on: &dyn Fn(f32) -> bool) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let unpack = |zip: Vec<u8>, names: &[&str]| -> Result<()> {
        let files = corvio_core::zip::read(&zip, 200 << 20)?;
        for name in names {
            put(
                &dir.join(name),
                files.get(*name).context("Incomplete download")?,
            )?;
        }
        Ok(())
    };
    unpack(get(&RUNTIME, 0, on)?, &DLLS)?;
    unpack(get(&NOTES, RUNTIME.size, on)?, &GAME)?;
    put(&dir.join(NET), &get(&MODEL, RUNTIME.size + NOTES.size, on)?)
}

fn get(part: &Part, before: usize, on: &dyn Fn(f32) -> bool) -> Result<Vec<u8>> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(30))
        .user_agent("Corvio")
        .build();
    let mut from = agent.get(part.url).call()?.into_reader();
    let mut got = Vec::with_capacity(part.size);
    let mut piece = vec![0; 1 << 16];
    loop {
        let n = from.read(&mut piece)?;
        if n == 0 {
            break;
        }
        got.extend_from_slice(&piece[..n]);
        ensure!(got.len() <= part.size, "The download is not the right file");
        ensure!(on((before + got.len()) as f32 / SIZE as f32), "Stopped");
    }
    check(&got, part.hash)?;
    Ok(got)
}

fn check(got: &[u8], hash: &str) -> Result<()> {
    let is: String = Sha256::digest(got)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    ensure!(is == hash, "The download is not the right file");
    Ok(())
}

/// Under another name first, so that a file is never there by half.
fn put(path: &Path, bytes: &[u8]) -> Result<()> {
    let half = path.with_extension("part");
    std::fs::write(&half, bytes)?;
    Ok(std::fs::rename(half, path)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_changed_download_is_refused() {
        let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(super::check(b"abc", hash).is_ok());
        assert!(super::check(b"abd", hash).is_err());
    }
}
