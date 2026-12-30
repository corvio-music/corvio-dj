//! What the add-on does with a song, and how long it takes:
//! `clean_check folder-of-the-add-on song.wav out.wav notes.json`.
//! Downloads the add-on if the folder is empty.
use corvio_core::audio::{buffer::AudioBuffer, decode::decode_file};
use corvio_core::practice::take::write_wav;

fn main() -> anyhow::Result<()> {
    let a: Vec<std::path::PathBuf> = std::env::args().skip(1).map(Into::into).collect();
    let now = std::time::Instant::now;
    let t = now();
    if !corvio_clean::installed(&a[0]) {
        corvio_clean::fetch(&a[0], &|_| true)?;
        println!("downloaded in {:.1?}", t.elapsed());
    }
    let (song, _) = decode_file(&a[1])?;
    let t = now();
    let out = corvio_clean::instruments(&song, &a[0], &|_| true)?;
    println!(
        "{:.0} s of music in {:.1?}",
        song.duration_secs(),
        t.elapsed()
    );
    write_wav(&a[2], &out)?;
    let less = |(x, y): (f32, f32)| x - y;
    let voice = song.to_mono().into_iter().zip(out.to_mono()).map(less);
    let voice = AudioBuffer::mono(song.sample_rate, voice.collect());
    let t = now();
    let (notes, off) =
        corvio_clean::notes(&voice.channels[0], voice.sample_rate, &a[0], &|_| true)?;
    println!(
        "{} notes in {:.1?}, tuned {off:+.2}",
        notes.len(),
        t.elapsed()
    );
    let one = |n: &corvio_core::practice::take::Note| {
        format!("[{:.3},{:.3},{}]", n.start, n.end, n.midi as f32 + off)
    };
    let list: Vec<String> = notes.iter().map(one).collect();
    std::fs::write(&a[3], format!("{{\"song\":[{}]}}", list.join(",")))?;
    Ok(())
}
