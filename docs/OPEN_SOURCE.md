# What other open source DJ programs teach us

Read on 1 January 2027. Mixxx was read at commit [`c639375`](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f) (28 December 2026), openDJ at [`47967d9`](https://github.com/openwave-studio/opendj/tree/47967d9d44583d541652e14871842c149c4fc4ee). Nothing was installed, run or listened to: all of this comes from code, manuals and web pages. What could not be checked is at the end.

**In short**
- Mixxx is ahead in beats, hardware and years of use. It has no words of songs at all.
- The one to watch is **openDJ**: also Rust, eleven weeks old, and it already shows timed words on the wave.
- Three of our ideas are still found nowhere: songs that share words, a trainer that marks a change, finding a song by humming.

## The projects

"Alive" is the last change and the last release, as GitHub shows them.

### Programs

| Project | What it is | Licence | Language | Alive |
|---|---|---|---|---|
| [Mixxx](https://github.com/mixxxdj/mixxx) | The big one, since 2001 | [GPL 2 or later](https://github.com/mixxxdj/mixxx/blob/main/LICENSE); [skins CC BY-SA 3.0](https://github.com/mixxxdj/mixxx/blob/main/packaging/debian/copyright) | C++ | Yes: 28 Dec 2026, [2.6.1](https://github.com/mixxxdj/mixxx/releases) on 22 Dec |
| [openDJ](https://github.com/openwave-studio/opendj) | Two or four decks, stems, words, a studio | [GPL 2 or later](https://github.com/openwave-studio/opendj/blob/main/NOTICE), built copies GPL 3 | Rust | Yes: 31 Dec 2026, 0.9.8 on 14 Dec. Began 14 Oct 2026 |
| [Backspn](https://github.com/suitux/Backspn) | Decks, stems, 74 effects | GPL 3 or later | Rust | 0.0.40 on 8 Dec 2026. Began Oct 2026 |
| [ClubCraft](https://github.com/beneaze/ClubCraft) | Builds a set on a timeline, finds mashups | [MIT or Apache 2.0](https://github.com/beneaze/ClubCraft#license) | Rust | 0.3.5 on 24 Nov 2026. Began Oct 2026 |
| [Dawnset](https://github.com/demartinogiuseppe/dawnset) | Four decks for Windows, explains its own mixes | GPL 2 | JavaScript, C++ | 1.0.0 on 30 Dec 2026, its first day on GitHub |
| [DJ Moo](https://github.com/ayourtch-llm/djmoo) | Two decks with words, built with egui as we are | MIT or Apache 2.0 | Rust | Quiet: last change 2 Aug 2026, no release |
| [xwax](https://github.com/xwax/xwax) | Only records with timecode, on Linux | [GPL 3 only](https://github.com/xwax/xwax/blob/master/README) | C | Yes: 3 May 2026 |
| [Giada](https://github.com/monocasual/giada) | A loop machine, not decks | GPL 3 | C++ | Yes: 1.6.1 on 21 Dec 2026 |

Many more young ones exist, such as [OpenDJDecks](https://github.com/nurkert/OpenDJDecks), [Mixless](https://github.com/backrunner/mixless) and [MixCanvas](https://github.com/sebedard-creator/MixCanvas). Several started within the last six months, so how long they will live is unknown.

### Libraries, and whether an MIT program may use them

| Library | For | Licence | Alive | For Corvio DJ |
|---|---|---|---|---|
| [Signalsmith Stretch](https://github.com/Signalsmith-Audio/signalsmith-stretch) | Tempo without key | MIT | 22 Oct 2026 | **Yes.** Keep its notice. [Rust crate](https://github.com/colinmarc/signalsmith-stretch-rs), MIT |
| [Bungee](https://github.com/bungee-audio-stretch/bungee) | The same | MPL 2.0 | 2.4.43 on 8 Dec 2026 | Yes. Changes to its own files must stay open |
| [Rubber Band](https://breakfastquay.com/rubberband/license.html) | The same; Mixxx's best | GPL 2 or later, or paid | 4.0.0, 24 Dec 2026 | **No**, unless paid for or the program becomes GPL |
| [SoundTouch](https://www.surina.net/soundtouch/license.html) | The same, simpler | LGPL 2.1 | Not checked | Only as a separate DLL people can swap. Not worth it |
| [Beat This!](https://github.com/CPJKU/beat_this) | Beats and the first of each bar, with AI | MIT | 1.1.0 on 14 Apr 2026 | **Yes**, as an add-on. [Rust crate](https://github.com/danigb/beat-this-rs), MIT |
| [stratum-dsp](https://github.com/HLLMR-VENTURES/stratum-dsp) | Tempo, beats and key | MIT or Apache 2.0 | 2.3.0 on 30 Dec 2026 | Yes. Good to measure ours against |
| [aubio](https://github.com/aubio/aubio) | Beats | GPL 3 | Code Apr 2026, release 2019 | No |
| [libKeyFinder](https://github.com/mixxxdj/libkeyfinder) | Key | GPL 3 | 2.2.8 in 2023 | No |
| [qm-dsp](https://github.com/c4dm/qm-dsp) | Beats and key in Mixxx | GPL 2 | Last change 2020 | No |
| [Essentia](https://github.com/MTG/essentia) | Everything about sound | AGPL 3 | Code Nov 2026 | No |
| [madmom](https://github.com/CPJKU/madmom) | Beats | [Code BSD, models not for commercial use](https://github.com/CPJKU/madmom/blob/main/LICENSE) | Release 2018 | Code yes, models no |
| [Ableton Link](https://github.com/Ableton/link) | One beat on many devices | [GPL 2 or later, or paid](https://github.com/Ableton/link#license) | 17 Dec 2026 | Not inside an MIT copy. The Rust wrappers are GPL too |
| [rekordcrate](https://github.com/Holzhaus/rekordcrate) | Reads rekordbox sticks | MPL 2.0 | 0.4.0 on 24 Dec 2026 | **Yes**, used as it is |
| [Triseratops](https://github.com/Holzhaus/triseratops) | Reads Serato's data | MPL 2.0 | 0.2.0 on 27 Dec 2026 | **Yes**, used as it is |
| [libdjinterop](https://github.com/xsco/libdjinterop) | Denon Engine | LGPL 3 | 8 Nov 2026 | Only as a separate DLL |
| [Demucs](https://github.com/facebookresearch/demucs) | Drums, bass, voice, rest | Code MIT. Its author says the [models are not, and are for science only](https://github.com/facebookresearch/demucs/issues/327) | Old home closed; [new one](https://github.com/adefossez/demucs) Oct 2026 | **Ask first.** Do not ship its models |

**What the words mean.** MIT and Apache: use it, name it. MPL: use it, and share changes to its own files. GPL: a program that contains it must become GPL as a whole. AGPL: the same, also when used over a network. These are readings by a non-lawyer.

**Our rule:** ideas may be learned from anywhere. No code, mapping, picture or skin comes from a GPL project. Mixxx's mappings are off limits too; the makers' own MIDI lists are the source, as now.

## How Mixxx works

### One thread makes the sound, and never waits
The sound card asks for a small block of sound again and again. [`EngineMixer::process`](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/enginemixer.cpp#L366) answers: every deck makes its block, effects and faders are applied, then the blocks are added up. Mixxx's own rule for it is ["no allocations, no locks"](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/AGENTS.md), the same as ours.

The deck that leads the beat is [worked out first](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/enginemixer.cpp#L238), so the others follow where it is now, not where it was.

### Songs are read in pieces
A [second thread](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/cachingreader/cachingreader.h) decodes only the parts near the needle, the cues and the loops. We hold the whole song: simpler, and every jump works at once. The price is memory: about 115 MB for five minutes of stereo at 48 kHz (our sum), so four decks need nearly half a gigabyte.

### Every knob has a name
This is Mixxx's best idea. Each thing that can change is a [control](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/control) with a group and a name, such as `[Channel1], play`. The screen, the keyboard, a controller and a script all turn the same one and know nothing of each other. The [list](https://manual.mixxx.org/2.5/en/chapters/appendix/mixxx_controls) is public, so strangers can build on it.

Our `Act` in `hands.rs` is a small form of this.

### Controllers
- A mapping is an [XML file](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/res/controllers/Pioneer-DDJ-400.midi.xml): this message turns that control.
- What XML cannot say is [JavaScript](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/controllers/scripting/legacy/controllerscriptinterfacelegacy.h): lights that blink, a jog wheel, Shift.
- About 145 MIDI mappings and 20 for other kinds come with it, mostly made by users.
- [Soft takeover](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/controllers/softtakeover.cpp) keeps a fader from jumping when the screen shows another value. We have that.

### Beats
1. It [looks at the sound](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/analyzer/plugins/analyzerqueenmarybeats.cpp) every 12 ms for sudden changes and picks the beats one by one.
2. Each beat may be 12 ms off. So it [looks for long stretches of one tempo](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/track/beatutils.cpp) and smooths the beats inside them.
3. It tries a whole number first, such as 120, then halves and thirds. We try the whole number as well.

A song may hold [several stretches with their own tempo](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/track/beats.h). Ours has one tempo for the whole song, so a band without a click drifts away from the marks.

### Sync
Ours and theirs work alike: speed up or slow down a little until the beats meet. Mixxx knows [one thing more](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/controls/bpmcontrol.cpp#L600). If you push a deck by hand under Sync, it takes that as your wish and keeps the distance. Ours pulls the deck back (`follow` in `desk.rs`).

### Tempo without key
Mixxx lets you choose between [SoundTouch and Rubber Band](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/enginebuffer.cpp#L872). Version 2.6 [spreads Rubber Band over several threads](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/bufferscalers/rubberbandworkerpool.h), because four stems at once were too much for one. We use WSOLA, which was [written for speech](https://doi.org/10.1109/ICASSP.1993.319366).

### Effects
[27 are built in](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/effects/backends/builtin/builtinbackend.cpp), many of them equalisers. [Up to four](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/effects/defs.h#L40) sit in a chain. Each can run [before or after the fader](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/effects/engineeffectsmanager.h), and for the headphones alone. After the fader, an echo rings on when the fader is shut.

### Stems
New in [2.6](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/CHANGELOG.md): it plays files that already hold drums, bass, melody and voice, each with volume, mute and effect. It does not split a song itself; that is [planned](https://github.com/mixxxdj/mixxx/issues/15495).

### Data of other programs
- [rekordbox](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/library/rekordbox/rekordboxfeature.cpp): the database on a USB stick, with cues, loops and beats.
- [Serato](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/track/serato): cues and beats hidden in the song file's tags.
- [Traktor](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/library/traktor/traktorfeature.cpp): one XML file. The table it fills has tempo and key, but no cues.

**The trap:** programs disagree by up to 60 ms about where an MP3 begins, so every cue lands a little off. Mixxx [guesses the gap](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/track/serato/tags.cpp#L75) from the kind of MP3.

### Automatic DJ
It marks the [first and last sound above -60 dB](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/analyzer/analyzersilence.cpp#L11). You can also mark where the [intro ends and the outro begins](https://manual.mixxx.org/2.5/en/chapters/djing_with_mixxx). Of its [five ways to change](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/library/autodj/autodjprocessor.h#L168), the best lays one song's intro over the other's outro. Ours always takes the last 32 beats.

### Records with timecode
The record holds a tone, not music. Its pitch gives the speed, and a pattern in it gives the place. Mixxx uses [xwax's reader](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f/lib/xwax), which is GPL 3. We would have to write our own.

### Streaming out, and the look
- It sends the mix to [Icecast or Shoutcast](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/engine/sidechain/shoutconnection.cpp) from a thread of its own, so a slow network cannot stop the music.
- The look is [XML skins](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f/res/skins). A new one in [QML](https://github.com/mixxxdj/mixxx/tree/c639375e5bfe3a642beda3ee8a7572a26c51b11f/res/qml) is being built beside the old.

### What people say
**Praise,** mostly from one [long review](https://www.digitaldjtips.com/reviews/mixxx-2-5-1-dj-software/) of version 2.5.1: free, calm, familiar, no selling, a helpful wiki and community, and any MIDI controller can be taught.

**Complaints in the same review:** setting up takes patience, mappings are uneven, effects are average, no record-style stop, beats not always reliable. The [stop on Play](https://github.com/mixxxdj/mixxx/issues/15071) is wished for in the tracker as well. We have one.

**Most wanted,** by thumbs on GitHub:

| Wish | Thumbs |
|---|---|
| [Music from your own server](https://github.com/mixxxdj/mixxx/issues/13251) | 31 |
| [Write sticks for Pioneer players](https://github.com/mixxxdj/mixxx/issues/9463) | 22 |
| [Streaming services](https://github.com/mixxxdj/mixxx/issues/6277), 103 comments | 13 |
| [Splitting songs into stems](https://github.com/mixxxdj/mixxx/issues/11391) | 13 |
| [A mark on the first beat of every four bars](https://github.com/mixxxdj/mixxx/issues/10164) | 11 |
| [Show how far two beats are apart](https://github.com/mixxxdj/mixxx/issues/5852) | 9 |
| [Keep pairs of songs that go well together](https://github.com/mixxxdj/mixxx/issues/14277) | 7 |

[Words of songs](https://github.com/mixxxdj/mixxx/issues/7319) have been asked for since 2014 and still wait for someone to build them.

## Three others worth knowing

**[openDJ](https://github.com/openwave-studio/opendj)** is the nearest to our plan.
- [Words on the wave](https://github.com/openwave-studio/opendj/blob/main/website/docs/src/content/docs/guide/lyrics.md): a bar under everything that is sung, at any zoom, and words only near the needle. A click on a line in the side panel plays from there.
- It finds word times with an AI model of [about 550 MB](https://github.com/openwave-studio/opendj/blob/main/openspec/changes/add-whisper-word-timing/proposal.md). Ours needs none.
- It [checks a recorded set](https://github.com/openwave-studio/opendj/blob/main/website/docs/src/content/docs/guide/recorded-sets.md#check-my-mix) for clipping, silence, jumps in loudness and missing files; a click goes there. Checks for drifting beats, effects left on and jumps inside a phrase are [written](https://github.com/openwave-studio/opendj/blob/47967d9d44583d541652e14871842c149c4fc4ee/crates/engine/src/set_checks.rs#L243), but only their tests use them so far.
- Its lesson: their first word lane [could not be read](https://github.com/openwave-studio/opendj/blob/main/openspec/changes/improve-waveform-lyrics/proposal.md) and was made again. Words as wide as they are sung get cut off.

**[Dawnset](https://github.com/demartinogiuseppe/dawnset)** has an automatic DJ with a mode called Learning. It says what it will move and why, makes that knob flash, repeats four bars and waits until you press Next.

**[ClubCraft](https://github.com/beneaze/ClubCraft#find-mashups)** finds which voice fits over which song, and where. It compares the sung notes with the bass and chords bar by bar. Its makers say the real pairing wins 93% of the time, against 84% for comparing keys only. That is their own number.

## What to take

Most useful first. Small: one change. Medium: a few. Large: a project of its own.

| # | Idea | Why | Effort | Where |
|---|---|---|---|---|
| 1 | **A better tempo without key** with Signalsmith Stretch | Everything a DJ plays goes through it. [Backspn](https://github.com/suitux/Backspn/blob/main/crates/stretch/Cargo.toml), openDJ, ClubCraft, Dawnset and DJ Moo all chose it. Compare by ear and processor use before replacing ours | Medium | `dsp/wsola.rs`, `audio/desk.rs` |
| 2 | **Sync keeps your push** | Marks are never perfect, the ear is. Mixxx has it | Small | `follow` in `audio/desk.rs` |
| 3 | **Undo a load** | Mixxx: press Eject twice. It [refuses while the deck plays](https://github.com/mixxxdj/mixxx/pull/13023) | Small | `dj_load` in `app/dj.rs` |
| 4 | **Words on the deck's wave,** the openDJ way: a bar for what is sung, words near the needle | The base for cue on a word, safe moments and word mixing | Medium | `running_wave` in `app/dj.rs` |
| 5 | **Intro and outro,** first and last sound | Automatic DJ then changes where the music does. Our word times also say where nobody sings | Medium | `dsp/vad.rs`, `dj_auto` in `app/dj.rs` |
| 6 | **Beats that follow a band, and marks for bars** | Our biggest gap in Sync. First several stretches in one song, then Beat This! as an add-on | Large | `dsp/tempo.rs`, `audio/desk.rs` |
| 7 | **Cues and beats from rekordbox and Serato** | The two libraries exist and fit our licence. Only read, never write. Mind the 60 ms | Medium | new file in `corvio-core`, `app/songs.rs` |
| 8 | **Automatic DJ away from the screen** | Ours stops when the window is minimised | Medium | `dj_auto` in `app/dj.rs` |
| 9 | **Mappings as files to share** | Mixxx has its controllers from its users. Ours are already kept as text | Small | `keep` and `read_map` in `app/hands.rs` |
| 10 | **Keep pairs that went well** | Asked for in Mixxx; openDJ [saves a change](https://github.com/openwave-studio/opendj/blob/main/website/docs/src/content/docs/guide/recorded-sets.md) and plays it again | Medium | `app/songs.rs`, `store.rs` |
| 11 | **Effects after the fader** | An echo rings on when the fader closes. Ours run before it | Medium | `render` in `audio/desk.rs` |

**Not to take:** scripts in JavaScript, skins, reading songs in pieces (until four decks need it), streaming services.

## Better there, better here

**Mixxx does better:** beats in songs that change tempo; four decks, 64 samplers, stems, more effects; about 165 controller mappings against ours for three controllers and a drawn one; timecode, booth, broadcasting; reading other programs; Mac and Linux; 25 years of real use on stages.

**Corvio DJ has or can do better:**
- It knows when each word is sung, without an AI model. This is now shared with openDJ and VirtualDJ, so what counts is what we *do* with it.
- It can take the voice out of a song itself. Mixxx needs a prepared file.
- One file to start, and a controller drawn on the screen to try without owning one.
- Trainers from Corvio: slow, repeat, faster. The DJ programs here explain or show, but none found marks you.

## Is it true that others don't have it?

Each item of the plan, checked. "Not found" means looked for, not proven.

| Item | Who has it | So |
|---|---|---|
| **Cue on a word** | The words along the wave: [VirtualDJ 2026](https://virtualdj.com/forums/266309/General_Discussion/%5BNEWS%5D_VirtualDJ_2026.html), openDJ. A click on a *line*: openDJ. A click on a *word*: not found | Partly taken |
| **Word mixing** | Nobody found. VirtualDJ shows the words for "word-play mixing", but you find the match yourself. Serato's "Word Sync" looks like proof and is an [April Fools' joke of 1 April 2022](https://www.digitaldjtips.com/serato-first-to-add-word-sync-feature-to-its-software/) | **Still ours** |
| **Say why it fits** | Mixxx says ["harmonic with…"](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/widget/wsearchrelatedtracksmenu.cpp#L155) in a search menu. Dawnset explains its own changes. Reasons beside each song: not found | Mostly ours |
| **Safe moments** | [djay Pro 6](https://wearecrossfader.co.uk/blog/djay-pro-6-review/) and openDJ show where the voices are; you compare. ClubCraft finds the best place for a voice. Both songs laid over each other with the clashes marked: not found | Partly taken |
| **Trainer for a change** | Dawnset's Learning explains and waits. openDJ has tutorials. Slower to faster, with marks: not found | **Still ours** |
| **Look back at a set** | openDJ lists clipping, silence and loudness, each with a click. Drifting beats are written there but not used yet. Clashing voices: not found | Partly taken |
| **The crowd sings** | openDJ has a [words page on the local network](https://github.com/openwave-studio/opendj/blob/main/openspec/changes/add-karaoke-screen/proposal.md), meant for a TV or tablet | Mostly taken |
| **Undo** | **[Mixxx has it](https://github.com/mixxxdj/mixxx/blob/c639375e5bfe3a642beda3ee8a7572a26c51b11f/src/mixer/basetrackplayer.cpp#L432).** Back where the song would be by now: not found there | Partly taken |
| **Clean version** | **VirtualDJ has it:** ["the audio will be muted for the defined word(s)"](https://virtualdj.com/manuals/virtualdj/editors/lyricseditor.html), on all songs | Taken |
| **Find by a line, or humming** | Not found in any of these | Open |
| **Beats by ear** | Not in a DJ program. Free trainers: [openskool](https://github.com/pc-style/openskool) (MIT, with your own songs), [Beatmatch Mastery](https://github.com/v3rm0n/beatmatch-mastery) | Exists outside |

## Not checked

- No program was run, so nothing here says how any of them sounds or feels.
- Whether a click on a word in VirtualDJ jumps there. Its manual only says words can be dragged and edited.
- rekordbox, Serato, Traktor and djay were not searched again, apart from words and voices. openDJ's authors write that rekordbox shows lyrics in its waves; no page of the maker was read.
- Opinions on Mixxx come from one review, one discussion and its issue list. Reddit and its forum were not read.
- Licences of single files inside the young projects, and of the models they download.
- SoundTouch's last release, and whether the new home of Demucs has other terms for its models.
