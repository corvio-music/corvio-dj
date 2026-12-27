"""Crovious singing do re mi fa sol, in three ways, to choose from.

    python tools/caw.py

Writes target/caw/caw-*.wav. Made from nothing: no recording of a bird.
"""
import os
import wave

import numpy as np

RATE = 48_000
FORMANTS = {  # Hz, width, strength
    "soft": ([(900, 200, 1.0), (1500, 250, 0.6), (2600, 500, 0.2)], 0.12, 0.02),
    "crow": ([(1150, 220, 1.0), (1750, 260, 0.9), (3000, 500, 0.35)], 0.45, 0.06),
    "rough": ([(1300, 300, 1.0), (1900, 300, 1.0), (3300, 700, 0.5)], 0.8, 0.12),
}


def caw(midi, secs, how):
    formants, rough, breath = FORMANTS[how]
    n = int(RATE * secs)
    t = np.arange(n) / RATE
    # Scoops up to the note, holds it and falls off at the end.
    bend = -2.5 * np.exp(-t / 0.035) - 1.5 * np.clip((t - secs + 0.09) / 0.09, 0, 1) ** 2
    hz = 440 * 2 ** ((midi + bend - 69) / 12)
    turn = 2 * np.pi * np.cumsum(hz) / RATE
    # The mouth opens from "k" over "aa" to "w".
    mouth = 0.75 + 0.3 * np.clip(t / 0.06, 0, 1) - 0.25 * np.clip((t - secs * 0.6) / (secs * 0.4), 0, 1)
    out = np.zeros(n)
    for k in range(1, int(9000 / hz.max())):
        f = k * hz
        gain = sum(a / (1 + ((f - c * mouth) / w) ** 2) for c, w, a in formants)
        out += (gain + 0.25 / k) * np.sin(k * turn) / k**0.35
    rng = np.random.default_rng(midi)
    # A crow's rasp: every second swing of the voice is weaker.
    out *= 1 - rough * 0.5 * (1 + np.sin(turn / 2 + 0.3))
    out += breath * rng.normal(size=n) * np.abs(out).max() * mouth
    rise = np.clip(t / 0.012, 0, 1) * np.clip((secs - t) / 0.07, 0, 1)
    out *= rise
    return out / np.abs(out).max()


def main():
    os.makedirs("target/caw", exist_ok=True)
    for how in FORMANTS:
        song = []
        for low in (55, 62):
            for step, secs in ((0, 0.42), (2, 0.42), (4, 0.42), (5, 0.42), (7, 0.8)):
                song += [caw(low + step, secs, how), np.zeros(int(RATE * 0.08))]
            song.append(np.zeros(int(RATE * 0.5)))
        out = (np.concatenate(song) * 0.6 * 32767).astype("<i2")
        with wave.open(f"target/caw/caw-{how}.wav", "wb") as w:
            w.setparams((1, 2, RATE, 0, "NONE", ""))
            w.writeframes(out.tobytes())
        # In tune? The middle of the first note, by autocorrelation.
        x = caw(57, 0.6, how)[RATE // 5 : RATE // 5 + 8192]
        a = np.correlate(x, x, "full")[8191:]
        lags = np.arange(150, 320)
        lag = lags[np.argmax(a[150:320])]
        print(how, f"{RATE / lag:.1f} Hz, asked for 220.0")


if __name__ == "__main__":
    main()
