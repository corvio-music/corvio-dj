# How Corvio is organised

Asked for on 30 December 2026: the parts are good, but nobody can tell where they are. This page is the plan for that, and the list of what a player and a DJ program need. Tasks are in [PLAN.md](../PLAN.md), Phase 6d.

## Two programs

Since 30 December 2026: **Corvio** has Learn, Library and Player. **Corvio DJ** has Decks and Library. A singer and a DJ want different screens, and nobody looks for decks in a singing program. Each has a folder in `apps`, and both are built from the same `crates`, so they share the library, the settings, the sound and every repair. The table below was made when they were still one.

## Four places

| Place | Its pages | What it is for |
|---|---|---|
| **Library** | Songs, Albums, Artists, Folders, Playlists, History | The front page. One library for everything: other places take songs from it and have no list of their own |
| **Player** | Listen, Karaoke | One song. Karaoke is a way to play it, so it lives here |
| **DJ** | Decks, Recordings | Two songs at once |
| **Learn** | Lines, Warm-up, Words | Practise singing |

**Rules**
1. The place is in the top bar. Its pages are always in one row right below, under the same words everywhere. Nothing important is only in a menu.
2. The song is at the bottom of every page that has no play button of its own: play or pause, its name, the time, and a key that leads to it and says so: "Open player", "Back to Karaoke 1:24" or "Back to DJ".
3. Back goes one screen back. The song goes to the song. They are never the same button.
4. One sound at a time: the decks stop the player, the player stops the decks.
5. A switch looks like a switch: name, lamp, on or off. Plain text is never a button.
6. The same thing has one name, one picture and one place on all screens: play in the middle below, volume at the right.
7. One separation of voice and instruments serves Karaoke, DJ and Learn. A song is separated once and kept.

**Thought about and not taken**
- *Karaoke as a fifth place:* it plays one song like the Player. Two places for that would be two sets of controls.
- *A list of places down the left side:* takes width from the decks and the notes, which need it most.
- *DJ as a window of its own inside Corvio:* it would need its own library, volume and settings. As a program of its own it shares them.

## Player: what is there and what is missing

From the feature lists of foobar2000, MusicBee, AIMP, Winamp and Poweramp.

| | Has | To add, most missed first | Not now |
|---|---|---|---|
| **Playing** | Gapless, crossfade, shuffle, repeat, speed, key, A to B loop, build up, continue where it ended | Sleep timer; stay awake; stop after this song; fade on pause; remember the place in long files; skip silence | Alarm |
| **Sound** | 10-band equaliser, equal loudness, filter, echo, output device | Saved equaliser presets; preamp; balance; mono; limiter | Own drivers (exclusive, ASIO), VST |
| **Library** | Search, covers, artists, sortable columns, profiles, pins | Folder view; history; most played, recently played, never played; ratings; doubles; files that moved | |
| **Lists** | Queue, playlists, M3U | Lists that fill themselves by a rule; save the queue as a list; undo | |
| **Tags** | Reads them | Nothing: Corvio does not change music files. Corrections would be kept in its own database | Writing into files |
| **Words** | Line and word times, search, own timing, full screen | | |
| **Windows** | Small windows, media keys, shortcuts, themes, snapping | Winamp skins; keys on the taskbar picture; tray icon | |

## DJ: everything, in three sizes

The layout is the one all the popular programs share (rekordbox, Serato, VirtualDJ, djay, Mixxx), so hands know it already: both waves on top, deck A left in one colour, deck B right in another, mixer between, songs below. **Simple, Full** and **Pads** show more or fewer parts; what stays never moves.

| Where | Simple | Full adds | Later |
|---|---|---|---|
| **Waves** | Both waves running, beats marked, overview to click | Coloured by low, middle, high; zoom; cues and loops marked; beat meter; end warning; editing the beat grid | |
| **Deck** | Load, title, cover, Play, Cue, Sync, platter, tempo, BPM, time left; asks before replacing a song that plays | Key; key lock; tempo range; nudge; tap; quantize; load at the first sound; change key; slip, reverse, brake | Four decks |
| **Loops** | Length, half, double, in and out | Beat jump, roll, keep loops | |
| **Pads** | Hot cues with colours | Loops, jumps, samples | Slicer, pitched cues |
| **Voice and instruments** | | Voice, drums, bass, rest: each on or off | Volume for each |
| **Mixer** | Gain, high, middle, low, filter, volume, level lights, crossfader, headphones, main volume with a warning | Switch a band off; crossfader curve; automatic gain; limiter; split headphones | Booth |
| **Effects** | One: choice, amount, on | Two units, deck A or B, length in beats; echo, reverb, flanger, phaser, delay, repeat | Chains |
| **Samples** | | Eight, once or in a loop, volume | Own banks |
| **Songs** | Library with BPM and key, search, Load A, Load B, pull onto a deck | What fits in key and tempo, played already, listen in the headphones, up next | |
| **All** | Output and headphones | Record the mix, automatic DJ, shortcuts, MIDI controllers | Record decks with timecode, Ableton Link |

**What confuses beginners elsewhere, and what is done here:** Cue has two meanings, so the headphone one shows headphones. The pitch slider changes speed, so it is called Tempo. Gain and volume look alike, so gain is a knob at the top and volume a fader. Effects and loops stay on unnoticed, so both light the whole deck edge. A deck gets replaced while it plays, so that needs a second click. No sound for an unknown reason: the display names the fader that is down.
