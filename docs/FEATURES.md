# Features and how each one works

| Feature | How it works |
|---|---|
| Music library | Add your folders; tags are read in the background and search works as you type (Ctrl+F) |
| Karaoke | Records you over the song, with the singer's voice on or off. Your pitch is drawn on the melody as you sing, in any octave. Afterwards: a score per line, playback with music or voice alone, and saving as WAV |
| Learn | Two exercises: Timing (say or sing each word at its moment and hold it as long as the song does) and Tune (the right notes, in any octave). A pass goes on to the next line; three misses slow the line down, a pass speeds it up again |
| Dub: films | In the menu. Hear a line of a scene, say it, get a letter from S to D: **timing** (speech and pauses together), **force** (loud and soft together) and **tone** (pitch rising and falling together). The film's own voice is taken out while you speak. The whole scene can be saved as an MP4. Three scenes are built in; your own films open too, with an `.srt` beside them or without. Windows' own Media Foundation reads them |
| Dub: together | One hosts and shares a code; up to 12 people hear each other's dubs, give stars and play one version made of all voices. Direct and encrypted over the internet with [iroh](https://github.com/n0-computer/iroh), through its public relays where a direct way is blocked. Voices are sent, films are not |
| Dub: a song | Up to four lines of the song, a word to use in each and 90 seconds to write your own. Then you sing them over the backing. Points for syllables, the given word and the tune |
| Small windows | *Disc*, a round record with the song as a line around it, or *Dash*, a bar with a raised display. Both stay above other windows |
| Corvio DJ, a program of its own | Two decks with a mixer on one audio thread. **Sync** takes the tempo of the other deck and holds the beats together; loops and jumps go by beats; a roll repeats while held and goes on where the song would have been. Three bands, filter, eight cue points, two of seven effects, headphones of their own, recording, and songs that change over by themselves. Tempo and key are worked out for a song or a whole list, and the list marks what fits. Slip, reverse, brake, samples, and beats that can be put right by hand |
| DJ: songs | Folders and playlists beside the list; **Fits** shows what goes with the song that plays, in tempo and key; **Played** is the set so far and can be saved as a playlist. **Next** holds what comes, in any order, and Automatic takes from it first. The page Songs makes the decks flat and the list long |
| DJ: keyboard and controllers | Every control of both decks is on the keyboard; **Keys** shows where. The Pioneer DJ DDJ-200, DDJ-400 and DDJ-FLX4 are known, any other MIDI controller can be taught, and a drawn one can be tried without having any. No real controller has been tried yet |
| Winamp skins | Open a `.wsz` file and the small window wears it, at twice its size. None come with Corvio, as their makers keep their rights |
| Timer | Stop after a while, getting quieter, or after this song. The screen stays on while something plays, if wanted |
| Player board | Cue pads, pads that repeat a beat while held, loops, a filter and an echo. Turning the record is heard, forwards and backwards |
| Practise one line | **Start line** takes it from slow to full speed; **Loop** repeats it at the chosen speed. Left and right go to the line before and after. **+** adds the next line: several lines are then looped and practised as one |
| Settings | Every colour, fonts, sizes, corners, delays, scoring, frame rates. Six themes, three of them with a scene that moves as the song plays, or your own picture. A theme is a small text file you can share. The mascot can be removed |
| Slow down without pitch change | Streaming **WSOLA** time-stretch, written from scratch and allocation-free, running in the audio callback |
| Loop a line cleanly | Loop wrap goes through WSOLA's overlap-add, so it crossfades; 8 ms gain ramps on pause/play |
| Change key (transpose) | WSOLA stretch then resample, so pitch moves by up to 6 semitones each way while tempo stays put; scoring follows the new key |
| Singer's voice off | **Centre-channel cancellation** (L−R) with the low end restored through a 4th-order Butterworth low-pass |
| Shadowing loop | Pure **state machine**: listen at 100% → listen slow → your turn → score → climb or descend a speed ladder |
| Practice orders | Line by line, **backchaining** (last line first), chunks of 2 or 4 |
| "Wait for you" | Energy **VAD** with noise-floor calibration, hysteresis, a minimum-speech filter and end-of-speech hangover |
| Scoring | **YIN** pitch tracking → octave normalisation → **DTW** alignment (tempo doesn't matter) → melody and coverage scores, plus a pitch-contour plot |
| Synced lyrics | LRC parser/writer (word-level timing, offsets, several timestamps per line); **tap-to-sync** for plain text |
| Lyrics lookup | Automatic: library, then tags embedded in the file, then .lrc/.txt beside it, then the open **LRCLIB** API (title/artist/album/duration only; can be turned off). Uses the Windows certificate store, so it works behind antivirus HTTPS scanning. |
| Word timing | Most lyrics only time whole lines. Corvio learns how the singer's letters sound from the song itself and finds each word: typically 0.07 s off on 79 test songs, with no AI model. [How it works](WORD_TIMING.md) |
| Lyric timing check | Lyrics timed for a different release (longer intro, remaster) are shifted to fit your file: a vocal-presence signal (voice band, centre-weighted) is slid against the lines, as subtitle tools ffsubsync and alass do for speech; it only acts when both halves of the song agree |
| Audio formats | Built in: MP3, MP2, FLAC, WAV, AIFF, CAF, Ogg Vorbis, AAC, M4A (AAC/ALAC), MKA. With FFmpeg installed, also Opus, WebM, WMA, WavPack, APE, AC3, DSD and anything else FFmpeg reads |
| Song identity | **Haitsma–Kalker acoustic fingerprint**: notes and progress follow the song across renames and re-encodes |
| Word meanings | Offline **Wiktionary** dictionary (kaikki.org JSONL dumps) |
| Notes | Meaning, translation, pronunciation and free-form notes per line or word |
| Memory | **SM-2** spaced repetition for sung lines (from your score) and for flashcards |
| Storage | One local SQLite file (`%APPDATA%\Corvio\corvio.db`). **Portable mode:** create a folder named `CorvioData` next to `corvio.exe` and everything is kept there instead |

## Architecture

```
apps/corvio, apps/corvio-dj   (the two programs: start file and icon)
crates/corvio-core   (library, no UI)
  audio/   decode (symphonia, FFmpeg fallback in external.rs), engine (cpal + lock-free rtrb queues), input (mic)
  dsp/     wsola, karaoke, vad, yin, dtw, fingerprint
  lyrics/  lrc, lrclib, auto (source order and matching), align (timing check)
  practice/ plan, session (state machine), score, coach (word ticks, notes, timing), take (sing-along)
  learn/   srs (SM-2), dictionary
  library.rs folder scan and search
  store.rs SQLite
crates/corvio-app    (egui desktop UI of both)
  app.rs, app/wall.rs (the front page), app/sing.rs (Karaoke and Learn), practice.rs (bridges the session to the engine, mic and VAD), widgets.rs, mascot.rs (the crow)
```

Real-time rules on the audio thread: no locks, no allocation, no frees. A
replaced song is sent back over a ring buffer and dropped on the UI thread.
