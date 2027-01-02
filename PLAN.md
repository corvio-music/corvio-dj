# Corvio DJ plan

Small steps beside [Corvio](https://github.com/corvio-music/corvio) (1 January 2027). Tasks for anyone: [CONTRIBUTING.md](CONTRIBUTING.md).

## Done
- [x] Core: two decks and a mixer on one audio thread; beats and key of a song when it is loaded
- [x] Simple: waves, decks, mixer, songs below
- [x] Full: cues, loops, jumps, rolls, effects, recording, automatic DJ
- [x] Tempo and key of the whole list in the background; correct a wrong beat by hand
- [x] Samples, slip, reverse, brake, split headphones, matching keys
- [x] The whole keyboard; MIDI controllers, a drawn one to try, teaching an unknown one
- [x] Pull songs onto a deck or a sample pad, from the list or from a folder
- [x] Corvio DJ is a program of its own, with the same library
- [x] The screen can be arranged: blocks moved, sized, left out; own layouts kept, shared, and opening by themselves; a look at the songs while a key is held

## Next: what DJs ask for

- [ ] **First: run well on a Raspberry Pi.** Setup, builds and tasks are in [corvio-pi](https://github.com/corvio-music/corvio-pi)
  - [x] A view for fingers on a 7 inch screen: `--touch`

From [docs/WISHES.md](docs/WISHES.md), by how often it is asked against how much work it is (1 January 2027). Small and wanted first:
- [x] Jumps by beats as a control of their own: two keys, or a knob, on a controller
- [ ] [Stars, colours and comments](https://github.com/corvio-music/corvio-dj/issues/20) on songs
- [ ] [Sort by two columns](https://github.com/corvio-music/corvio-dj/issues/21)
- [ ] [Say why a song fits](https://github.com/corvio-music/corvio-dj/issues/8), and remember two that go together
- [x] A matt look, and themes from Mixxx skins and base16 files
- [ ] More of the DDJ family from the [makers' lists](docs/CONTROLLERS.md): FLX2, REV1, SB3, FLX6, GRV6, 800
- [ ] [Controller maps as files](https://github.com/corvio-music/corvio-dj/issues/9), so that one person's work helps everyone with the same one
- [ ] [Cues and beats from rekordbox](https://github.com/corvio-music/corvio-dj/issues/18), then writing sticks for Pioneer players
- [ ] [Stem files](https://github.com/corvio-music/corvio-dj/issues/22)
- [ ] [Beats that follow a band](https://github.com/corvio-music/corvio-dj/issues/23)
- [ ] [A second window](https://github.com/corvio-music/corvio-dj/issues/24)

## Everything else

All that VirtualDJ, Serato and rekordbox have and Corvio does not, most used first (30 December 2026):
- [x] **Songs:** folders and playlists beside the list, a list Next, what was played with a list to save, songs that fit on their own, sorting by column, a page with a long list
- [ ] **Songs:** preview in the headphones; cues and beats from rekordbox and Serato
- [ ] **Drums, bass and rest** on and off and with their own volume, not only the voice
- [ ] **Four decks**
- [ ] **Pads:** slicer, cues at another pitch, names and colours for cues, kept loops, sample banks, own pad pages
- [ ] **Effects:** three in a row, on the voice or instruments alone, more kinds (gate, crusher, roll-out echo)
- [ ] **Sound:** the device for Corvio alone (blocks of 3 ms in place of 10.7), a booth output, a microphone that lowers the music
- [ ] **Automatic DJ:** changes at quiet places, own changes kept for two songs, order by pulling
- [ ] **Hearing the next change ahead** in the headphones while the room hears this one
- [ ] **Hardware:** a real controller tried, more makers, records with timecode, Ableton Link
- [ ] **For a room with a screen:** videos, moving pictures to the beat, the song's name; sending the mix to a stream

## What few others have

Ideas that fit what this code can already do: it knows when each word is sung, and it runs on your own files. Most useful first. Checked again on 1 January 2027, also against Mixxx and other open source programs: who has what is in [docs/OPEN_SOURCE.md](docs/OPEN_SOURCE.md). Not found is not proven, so look again before saying so in public.

Found nowhere:
- [x] **Word mixing:** songs of yours that sing the same words, ready to load at that spot. "…tonight" into "Tonight…"
- [ ] The second deck starts on the word by itself
- [ ] **Trainer for a change:** repeat one change slowly, then faster, as hard parts in Corvio do, with marks for beat, place and loudness. Dawnset explains a change and waits, but gives no marks.
- [ ] **Find a song by a line of it,** or by humming

Others have a part of it:
- [x] **Cue on a word:** click a word of the lyrics, and the deck starts there. VirtualDJ and openDJ show the words along the wave; openDJ starts at a clicked line.
- [ ] **Say why it fits:** beside each suggested song, in a few words: same key, 2 BPM faster, no voice for 16 beats
- [ ] **Safe moments** (red for the seconds in view is there): both songs laid over each other ahead of time, showing where two voices would clash and the best place to begin. djay and openDJ show where the voices are, and leave the rest to you.
- [ ] **Undo:** the last song comes back to the deck where it would be by now. Mixxx and Serato bring the song back.
- [ ] **Look back at a set:** after recording, a line of the evening with each change marked: beats drifted, voices clashed, too loud. Click to hear it. openDJ finds what is too loud or silent, not yet the beats or voices.

Others have it, and it is worth having here:
- [ ] **The crowd sings:** the words on their phones, through Corvio Band, in time with the mix. openDJ has a page with the words for a TV or tablet.
- [ ] **Clean version:** mute the voice on words you choose, by the word times. VirtualDJ has it.
- [ ] **Beats by ear:** hide the tempo and Sync, match by ear, get a mark. Separate trainers do this.

## Learned from Mixxx and others

The best of [docs/OPEN_SOURCE.md](docs/OPEN_SOURCE.md), most useful first:
- [ ] **A better sound at another tempo:** Signalsmith Stretch (MIT) against our WSOLA, by ear and processor use
- [x] **Sync keeps your push:** a deck nudged by hand stays where it was put
- [x] **Words on the wave:** a bar for what is sung, words only near the needle. Cue on a word, Safe moments and Word mixing need it.
- [ ] **Intro and outro:** first and last sound found, and Automatic DJ changes there
- [ ] **Automatic DJ goes on while the window is minimised**
