//! Numbers too small to hear. An echo that fades out ends in them, and many
//! processors work on them slowly; on a Raspberry Pi another DJ program ended
//! in noise. While sound is made they are zero.

use std::hint::black_box;

/// Do this with such numbers taken as zero, and put the processor back as it
/// was. It is a switch of one thread, so other sums are not touched.
pub fn without<R>(work: impl FnOnce() -> R) -> R {
    let _back = Back(switch::on());
    // The compiler does not know that the switch matters to sums. Left alone
    // it moved one past the end, where they are slow again: seen on ARM.
    black_box(apart(black_box(work)))
}

#[inline(never)]
fn apart<R>(work: impl FnOnce() -> R) -> R {
    work()
}

/// Also when the work ends in a panic.
struct Back(switch::Old);

impl Drop for Back {
    fn drop(&mut self) {
        switch::put(self.0);
    }
}

#[cfg(target_arch = "aarch64")]
mod switch {
    use std::arch::asm;
    pub type Old = u64;

    pub fn on() -> Old {
        let old: u64;
        // FPCR, bit 24 (FZ): what goes in and what comes out.
        unsafe { asm!("mrs {}, fpcr", out(reg) old, options(nomem, nostack)) };
        put(old | 1 << 24);
        old
    }
    pub fn put(to: Old) {
        unsafe { asm!("msr fpcr, {}", in(reg) to, options(nostack)) };
    }
}

#[cfg(target_arch = "x86_64")]
mod switch {
    use std::arch::asm;
    pub type Old = u32;

    pub fn on() -> Old {
        let mut old = 0u32;
        // MXCSR, bits 15 and 6: what comes out, and what goes in.
        unsafe { asm!("stmxcsr [{}]", in(reg) &mut old, options(nostack)) };
        put(old | 1 << 15 | 1 << 6);
        old
    }
    pub fn put(to: Old) {
        unsafe { asm!("ldmxcsr [{}]", in(reg) &to, options(nostack)) };
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
mod switch {
    pub type Old = ();
    pub fn on() -> Old {}
    pub fn put(_: Old) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::rack::{Rack, Set, KINDS};
    use std::time::{Duration, Instant};

    #[test]
    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
    fn they_are_zero_inside_and_not_outside() {
        let half = || black_box(f32::MIN_POSITIVE) * black_box(0.5);
        assert!(half() > 0.0);
        assert_eq!(without(half), 0.0);
        // What goes in too: this one is made outside.
        let small = half();
        assert_eq!(without(|| black_box(small) * black_box(1e30)), 0.0);
        assert!(half() > 0.0, "put back");
        let _ = std::panic::catch_unwind(|| without(|| panic!("on purpose")));
        assert!(half() > 0.0, "put back after a panic");
    }

    /// Every effect: loud, and then a minute of silence. Without this some took
    /// many times longer then. Twice as long is let pass, as clocks are rough.
    #[test]
    fn silence_after_an_effect_is_little_work() {
        const RATE: usize = 48_000;
        for (kind, name) in KINDS {
            let mut r = Rack::new(RATE as u32);
            r.set(Set {
                kind,
                on: true,
                amount: 1.0,
                secs: 0.25,
            });
            // The quickest second counts: a busy computer only adds time.
            let mut second = |loud: f32| {
                let t = Instant::now();
                without(|| {
                    for i in 0..RATE {
                        black_box(r.run([(i as f32 * 0.05).sin() * loud; 2]));
                    }
                });
                t.elapsed()
            };
            let least = |all: &[Duration]| *all.iter().min().unwrap();
            let sound: Vec<_> = (0..5).map(|_| second(0.9)).collect();
            let silence: Vec<_> = (0..60).map(|_| second(0.0)).collect();
            // In parts, or one quick second would hide fifty slow ones.
            let slowest = silence.chunks(10).map(least).max().unwrap();
            let sound = least(&sound);
            assert!(slowest < sound * 2, "{name}: {slowest:?} after {sound:?}");
        }
    }
}
