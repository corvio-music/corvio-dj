//! Pictures of a film, and the film saved with another sound. Windows does
//! the work (Media Foundation), so the program carries no video library.
//! Elsewhere there are no films yet.

use std::path::Path;
use std::sync::mpsc::{channel, Receiver, Sender};

use anyhow::Result;
use corvio_core::audio::buffer::AudioBuffer;
use egui::ColorImage;

/// Pictures wider than this are made smaller while reading.
const WIDEST: u32 = 1280;

/// A film whose pictures another thread gets ready.
pub struct Film {
    ask: Sender<f64>,
    got: Receiver<ColorImage>,
    asked: f64,
}

impl Film {
    /// `ctx` is asked to repaint for each new picture.
    pub fn open(path: &Path, ctx: egui::Context) -> Self {
        let (ask, asks) = channel::<f64>();
        let (send, got) = channel();
        let path = path.to_path_buf();
        std::thread::spawn(move || {
            let Ok(mut reel) = Reel::open(&path) else {
                return;
            };
            while let Ok(mut at) = asks.recv() {
                // Only the newest wish counts.
                while let Ok(newer) = asks.try_recv() {
                    at = newer;
                }
                if let Ok(Some(picture)) = reel.at(at) {
                    if send.send(picture).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            }
        });
        Self {
            ask,
            got,
            asked: -1.0,
        }
    }

    /// Ask for the picture at `secs`; gives a new one if there is any.
    pub fn at(&mut self, secs: f64) -> Option<ColorImage> {
        if (secs - self.asked).abs() > 0.015 {
            self.asked = secs;
            let _ = self.ask.send(secs);
        }
        self.got.try_iter().last()
    }
}

#[cfg(windows)]
pub use real::{can, save, Reel};

#[cfg(windows)]
mod real {
    use super::*;
    use anyhow::{anyhow, Context};
    use windows::core::{GUID, HSTRING};
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    const EVERY: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
    const TICK: f64 = 1e7;

    /// Some editions of Windows come without it. The program starts there
    /// too, because `build.rs` has these libraries loaded at their first use.
    pub fn can() -> bool {
        let root = std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into());
        let dir = Path::new(&root).join("System32");
        ["mfplat.dll", "mfreadwrite.dll"]
            .iter()
            .all(|f| dir.join(f).exists())
    }

    fn begin() -> Result<()> {
        anyhow::ensure!(can(), "Windows' Media Feature Pack is missing");
        // Safe to call more than once; it stays on until the program ends.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
        }
        Ok(())
    }

    fn sides(t: &IMFMediaType) -> Result<(u32, u32)> {
        let both = unsafe { t.GetUINT64(&MF_MT_FRAME_SIZE)? };
        Ok(((both >> 32) as u32, both as u32))
    }

    pub struct Reel {
        reader: IMFSourceReader,
        size: (usize, usize),
        /// Bytes from one row to the next; below 0 from the bottom up.
        row: isize,
        pub long: f64,
        /// Where the last picture was, and the one read too far.
        now: f64,
        next: Option<(f64, IMFSample)>,
    }

    impl Reel {
        pub fn open(path: &Path) -> Result<Self> {
            begin()?;
            unsafe {
                let mut a = None;
                MFCreateAttributes(&mut a, 1)?;
                let a = a.context("no attributes")?;
                a.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
                let url = HSTRING::from(path.as_os_str());
                let r = MFCreateSourceReaderFromURL(&url, &a)?;
                r.SetStreamSelection(EVERY, false)?;
                r.SetStreamSelection(VIDEO, true).context("no picture")?;
                let (w, h) = sides(&r.GetNativeMediaType(VIDEO, 0)?)?;
                anyhow::ensure!(w > 0 && h > 0, "no picture");
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
                if w > WIDEST {
                    let high = (h as u64 * WIDEST as u64 / w as u64).max(2) & !1;
                    t.SetUINT64(&MF_MT_FRAME_SIZE, (WIDEST as u64) << 32 | high)?;
                }
                r.SetCurrentMediaType(VIDEO, None, &t)?;
                let t = r.GetCurrentMediaType(VIDEO)?;
                let (w, h) = sides(&t)?;
                let row = t.GetUINT32(&MF_MT_DEFAULT_STRIDE);
                let row = row.map_or(w as isize * 4, |r| r as i32 as isize);
                let whole = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
                let long = r.GetPresentationAttribute(whole, &MF_PD_DURATION)?;
                Ok(Self {
                    reader: r,
                    size: (w as usize, h as usize),
                    row,
                    long: u64::try_from(&long)? as f64 / TICK,
                    now: -1.0,
                    next: None,
                })
            }
        }

        fn read(&mut self) -> Result<Option<(f64, IMFSample)>> {
            loop {
                let (mut flags, mut time, mut s) = (0, 0, None);
                let r = &self.reader;
                unsafe {
                    r.ReadSample(
                        VIDEO,
                        0,
                        None,
                        Some(&mut flags),
                        Some(&mut time),
                        Some(&mut s),
                    )?;
                }
                if let Some(s) = s {
                    return Ok(Some((time as f64 / TICK, s)));
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return Ok(None);
                }
            }
        }

        /// The picture shown at `at`, if it is another than the last one.
        pub fn at(&mut self, at: f64) -> Result<Option<ColorImage>> {
            let back = at < self.now - 0.001;
            if back || at > self.now + 3.0 && self.now >= 0.0 {
                let to = PROPVARIANT::from((at.max(0.0) * TICK) as i64);
                unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &to)? };
                self.next = None;
                self.now = -1.0;
            }
            // The last one that does not begin after `at`.
            let mut found = None;
            loop {
                let (t, s) = match self.next.take() {
                    Some(n) => n,
                    None => match self.read()? {
                        Some(n) => n,
                        None => break,
                    },
                };
                if t > at + 0.002 && (self.now >= 0.0 || found.is_some()) {
                    self.next = Some((t, s));
                    break;
                }
                self.now = t;
                found = Some(s);
            }
            found.map(|s| self.picture(&s)).transpose()
        }

        fn picture(&self, s: &IMFSample) -> Result<ColorImage> {
            let (w, h) = self.size;
            unsafe {
                let b = s.ConvertToContiguousBuffer()?;
                let (mut p, mut n) = (std::ptr::null_mut(), 0);
                b.Lock(&mut p, None, Some(&mut n))?;
                let bytes = std::slice::from_raw_parts(p, n as usize);
                let row = self.row.unsigned_abs();
                let mut out = Vec::with_capacity(w * h);
                if bytes.len() >= row * h && row >= w * 4 {
                    for y in 0..h {
                        let y = if self.row < 0 { h - 1 - y } else { y };
                        let line = bytes[y * row..][..w * 4].chunks_exact(4);
                        out.extend(line.map(|c| egui::Color32::from_rgb(c[2], c[1], c[0])));
                    }
                }
                b.Unlock()?;
                anyhow::ensure!(out.len() == w * h, "a picture of another size");
                Ok(ColorImage {
                    size: [w, h],
                    pixels: out,
                })
            }
        }
    }

    fn piece(bytes: &[u8], at: f64, long: f64) -> Result<IMFSample> {
        unsafe {
            let b = MFCreateMemoryBuffer(bytes.len() as u32)?;
            let mut p = std::ptr::null_mut();
            b.Lock(&mut p, None, None)?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            b.Unlock()?;
            b.SetCurrentLength(bytes.len() as u32)?;
            let s = MFCreateSample()?;
            s.AddBuffer(&b)?;
            s.SetSampleTime((at * TICK) as i64)?;
            s.SetSampleDuration((long * TICK) as i64)?;
            Ok(s)
        }
    }

    /// The film at `from` with this sound, as an MP4. Its pictures are
    /// copied as they are, so nothing gets worse and it takes a moment only.
    pub fn save(from: &Path, to: &Path, sound: &AudioBuffer) -> Result<()> {
        begin()?;
        let sr = sound.sample_rate;
        anyhow::ensure!(
            matches!(sr, 44100 | 48000),
            "a sound of {sr} Hz does not go into an MP4"
        );
        unsafe {
            let r = MFCreateSourceReaderFromURL(&HSTRING::from(from.as_os_str()), None)?;
            r.SetStreamSelection(EVERY, false)?;
            r.SetStreamSelection(VIDEO, true)?;
            let native = r.GetNativeMediaType(VIDEO, 0)?;
            r.SetCurrentMediaType(VIDEO, None, &native)?;
            let w = MFCreateSinkWriterFromURL(&HSTRING::from(to.as_os_str()), None, None)?;
            let video = w.AddStream(&native).context("this kind of picture")?;
            w.SetInputMediaType(video, &native, None)?;
            let kind = |sub: &GUID, rate: u32, align: u32| -> Result<IMFMediaType> {
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                t.SetGUID(&MF_MT_SUBTYPE, sub)?;
                t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, sr)?;
                t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2)?;
                t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate)?;
                t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, align)?;
                Ok(t)
            };
            let audio = w.AddStream(&kind(&MFAudioFormat_AAC, 24000, 1)?)?;
            w.SetInputMediaType(audio, &kind(&MFAudioFormat_PCM, sr * 4, 4)?, None)?;
            w.BeginWriting()?;

            // The sound a little ahead of the pictures, as players want it.
            let (left, right) = (
                &sound.channels[0],
                &sound.channels[sound.num_channels() - 1],
            );
            let mut done = 0;
            let mut hear = |until: f64| -> Result<()> {
                while done < left.len() && (done as f64) < until * sr as f64 {
                    let end = (done + sr as usize / 4).min(left.len());
                    let bytes: Vec<u8> = (done..end)
                        .flat_map(|i| [left[i], right[i]])
                        .flat_map(|x| ((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
                        .collect();
                    let at = |i: usize| i as f64 / sr as f64;
                    w.WriteSample(audio, &piece(&bytes, at(done), at(end - done))?)?;
                    done = end;
                }
                Ok(())
            };
            loop {
                let (mut flags, mut time, mut s) = (0, 0, None);
                r.ReadSample(
                    VIDEO,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut time),
                    Some(&mut s),
                )?;
                if let Some(s) = s {
                    hear(time as f64 / TICK + 0.5)?;
                    w.WriteSample(video, &s)?;
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break;
                }
            }
            hear(f64::MAX)?;
            w.Finalize().map_err(|e| anyhow!("{e}"))?;
        }
        Ok(())
    }
}

#[cfg(not(windows))]
pub use none::{can, save, Reel};

#[cfg(not(windows))]
mod none {
    use super::*;

    pub struct Reel {
        pub long: f64,
    }

    impl Reel {
        pub fn open(_: &Path) -> Result<Self> {
            anyhow::bail!("Films need Windows for now")
        }

        pub fn at(&mut self, _: f64) -> Result<Option<ColorImage>> {
            Ok(None)
        }
    }

    pub fn can() -> bool {
        false
    }

    pub fn save(_: &Path, _: &Path, _: &AudioBuffer) -> Result<()> {
        anyhow::bail!("Films need Windows for now")
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_film_is_read_and_saved_with_another_sound() {
        if !can() {
            println!("no Media Foundation here");
            return;
        }
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scenes");
        let from = dir.join("On the bridge.mp4");
        let mut reel = Reel::open(&from).unwrap();
        assert!((reel.long - 23.4).abs() < 0.2, "{}", reel.long);
        let first = reel.at(6.0).unwrap().expect("a picture");
        assert_eq!(first.size, [854, 356]);
        assert!(reel.at(6.01).unwrap().is_none(), "still the same one");
        let later = reel.at(20.0).unwrap().unwrap();
        assert!(first.pixels != later.pixels);
        assert!(reel.at(6.0).unwrap().unwrap().pixels == first.pixels);

        let n = 44100 * 20;
        let beep = |i: usize| (i as f32 * 0.06).sin() * 0.3;
        let sound = AudioBuffer::mono(44100, (0..n).map(beep).collect());
        let to = std::env::temp_dir().join(format!("corvio-film-{}.mp4", std::process::id()));
        save(&from, &to, &sound).unwrap();
        let mut again = Reel::open(&to).unwrap();
        assert!((again.long - 23.4).abs() < 0.5, "{}", again.long);
        assert!(again.at(6.0).unwrap().unwrap().pixels == first.pixels);
        let (heard, _) = corvio_core::audio::decode::decode_file(&to).unwrap();
        assert!((heard.duration_secs() - 20.0).abs() < 0.2);
        let loud = heard.channels[0][44100..88200].iter();
        assert!(loud.fold(0f32, |m, x| m.max(x.abs())) > 0.2);
        std::fs::remove_file(to).unwrap();
    }
}
