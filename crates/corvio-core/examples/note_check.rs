//! Which notes Corvio hears in people singing alone, as JSON, to compare with
//! notes that people wrote down: `note_check out.json voice.wav ...`
use corvio_core::audio::decode::decode_file;
use corvio_core::dsp::karaoke;
use corvio_core::lyrics::align;
use corvio_core::practice::take;

fn main() -> anyhow::Result<()> {
    let a: Vec<std::path::PathBuf> = std::env::args().skip(1).map(Into::into).collect();
    let mut all = Vec::new();
    for f in &a[1..] {
        let (song, _) = decode_file(f)?;
        let (notes, off) = take::melody(
            &karaoke::vocal_guide(&song),
            song.sample_rate,
            &align::vocal_envelope(&song),
        );
        let list: Vec<String> = notes
            .iter()
            .map(|n| format!("[{:.3},{:.3},{}]", n.start, n.end, n.midi as f32 + off))
            .collect();
        let name = f.file_stem().unwrap_or_default().to_string_lossy();
        all.push(format!("\"{name}\":[{}]", list.join(",")));
    }
    std::fs::write(&a[0], format!("{{{}}}", all.join(",\n")))?;
    Ok(())
}
