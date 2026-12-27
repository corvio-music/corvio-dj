# Corvio plan

Phases run one after another. A phase is finished when its check passes. Design and evidence: [docs/DESIGN.md](docs/DESIGN.md). What was done and why: [docs/LOG.md](docs/LOG.md). Older research: [ROADMAP.md](ROADMAP.md) (R4 = section 4).

## Phase 0: Alpha
- [x] Rename, library, coach, karaoke with live pitch, takes, demo song
- [x] Public repository and first alpha
- [x] Test with a real person: works, design rejected, word timing off

## Phase 1: Look (design 1, 2, 3, 7)

### 1.1 Black theme
- [x] Theme values in one place; Black by default; Lavender, Dusk and Cream as options
- [x] Panels with title bar, edge and sunken body
- [x] One type scale and spacing scale on every screen
### 1.2 Buttons
- [x] Centre labels by capital height
- [x] Top bar: one size, one gap, menus first, then screens
- [x] Two heights, bevel, pressed state, lamp on switches
- [x] Drawn symbols for playback
### 1.3 Words and crow
- [x] Remove descriptions, slogans and encouragement everywhere
- [x] Rename the crow Crovious; remove him from all screens but the start
- [x] Start screen: his face top right with a text box that stays closed once closed
- [x] Record logo as window, taskbar and file icon
- [x] A setting to remove him
### 1.4 Song header
- [x] Read cover art from tags and folder, in the background
- [x] Header with cover, blurred backdrop, title, artist, file details
- [x] Lyrics panel under it, with the current line marked
### 1.5 Settings
- [x] Every colour, corners, bevel, fonts, text sizes, spacing
- [x] Start screen, playback, singing, lyrics, library, frame rates
- [x] Themes as text files that can be shared
- [x] Dusk rebuilt as the simple, playful theme
- [x] Crovious coloured by every theme
- [x] Picture themes: End credits, Tokyo night, or the user's own picture
- [x] Scenes that move behind the notes with the song
- [x] Feedback forms on GitHub, opened from the app
- [x] Add to the Start menu from inside the app
- [x] Choose shortcut keys

**Check:** screenshots of every screen beside the first version; every label centred to within 1 px.

## Phase 2: Words in time (design 5)

### 2.1 Clock
- [x] Report the position being heard: subtract unplayed audio and output delay
- [x] A headphone delay setting
- [x] Find that delay by tapping along to a click
### 2.2 Measuring
- [x] `word_check`: compare guesses with known word times
- [x] Benchmark on 79 JamendoLyrics songs: typical error 0.23 s, held words 0.61 s
### 2.3 Word finder
- [x] Learn how each letter sounds from the song itself; place all words of a line together
- [x] Spelling rules for English, French, German, Spanish; letters alone for the rest
- [x] Cope with inexact line times
- [x] Repeated words learn a sound of their own
- [x] Confidence per word
### 2.4 Held words
- [x] Find when the voice lets go of a word
- [x] Highlight sweeps for as long as the word is held
- [x] Long and multi-note words drawn as connected bars; gaps shown
### 2.5 Corrections
- [x] Drag a word's start or end; tap words at half speed; save both

**Check:** typical error 0.10 s or less and 85% of words within 0.3 s on the benchmark, not only on the demo. Not reached yet; the rest is under Postponed.

## Phase 3: Learn (design 6)
- [x] Separate Timing and Tune exercises; remove the one-note step
- [x] Timing scores word start and length
- [x] Auto-next after a pass, with a switch
- [x] Slow down after three misses, speed up after a pass
- [x] Two lamps per line; song progress from them
- [x] Karaoke as its own mode; retake one line and join it to the rest
- [x] Choose microphone and headphones in the app

**Check:** learn a whole verse without touching the mouse.

## Phase 4: Separate windows (design 4)
### 4.1 Prototype
- [x] Two borderless windows that move, snap and roll up; measure processor use
- [x] Decide: real windows, each redrawing only when its own content moves
### 4.2 Split
- [x] Shared core: one library, engine and song state for all windows
- [x] Start screen opening the Player, Karaoke or Learn (playing together joins them in Phase 7)
- [x] Player, lyrics, queue and equaliser each in a small window; roll up with a double-click
- [x] Snapping to windows and screen edges; docked groups move together
- [x] Remember positions; bring back windows left on a missing screen
- [x] "Sing" in the Player opens the song there at the current position

**Check:** all windows open and playing use no more processor than the alpha did.

## Phase 5: Player (design 4, R4)
### 5.1 Playing
- [x] Open songs quickly: decode and listen on several cores
- [ ] Very long files (an hour takes 1.3 GB of memory): keep only a part in memory while just listening
- [x] Queue, next, previous, shuffle, repeat; media keys
- [x] Gapless, equal loudness, 10-band EQ, crossfade
- [x] Cut the silence that MP3 encoders add, so that MP3 albums have no gaps either; check that saved word times still fit
- [x] The same for AAC (M4A)
### 5.2 Browsing
- [x] Cover wall, artists, track list with sortable columns
- [x] Artist and album pages
- [x] Playlists with M3U import and export
### 5.3 Now playing
- [x] Cover page: large cover, track details, synced lyrics, waveform
- [x] Mini player: the player's small window
- [x] Full-screen lyrics
- [x] Read lyrics saved by foobar2000

**Check:** a week as the only music player.

## Phase 6: Words, harmony, dubbing
- [x] Words: fill the gap, finish the line (Recall in Learn)
- [x] Words: pronunciation: phonetic spelling from the dictionary; kana and Korean in Latin letters
- [ ] The same letters under the notes in Karaoke; readings for Kanji and Chinese
- [x] More lyrics sources, after checking terms: none found that allows it, so none added
- [ ] Send lyrics you timed yourself to LRCLIB, only when asked
- [x] Warm-up: vocal range finder that suggests a key; hold a note; scales
- [x] Harmony, in the core only: key, parts above and below, slips onto the lead, a score for each move, a hummed guide (`harmony.rs`, `take.rs`, `Command::Hum`)
- [x] Harmony on the Sing screen, in Karaoke: choose Lead, Above or Below; switch for the guide; show the lead faintly and the moves; then tick the next two
- [x] Harmony (R11): find the key, build a part a third above or below, sing it alone and then against the lead
- [x] Your voice as a line over the part's notes; score each note and each move from one note to the next (how clean the slide is, and whether it lands)
- [x] Dub: your own words with the song's times, sung in Karaoke; subtitles
- [x] Several voices of yours over one backing: name, mute, volume, delay, delete, one WAV
- [x] Keep the voices of a song when another is opened or Corvio is closed
- [x] Write the recording to the disk while singing, on a thread of its own: safe from a crash and a minimised window
- [x] List the voices taken away in the last 7 days, to put them back
- [x] Hear the earlier voices while recording a further one
- [x] Dub: correct a syllable count by hand

## Phase 6b: The deck (design 10), before the rest of Phase 6

Asked for on 26 December 2026 after trying the build. An 80s hi-fi console with the clarity of a new one.

### 6b.1 Shell
- [x] Shared parts: knobs, faders, lit displays, level meters, covers that tilt towards the mouse
- [x] One flat top bar with lines between the names; Learn larger and in its own colour; no Start, no button that appears twice
- [x] Back returns to where you were: the same screen, place in the song and recording
- [x] The window shrinks to a small bar that stays on top
- [x] The picture in the header goes round from bars to wave to record, never to nothing
### 6b.2 Library as the front page
- [x] A wall of covers in different sizes, in sections, with a colour for each artist
- [x] Filters at the right
- [x] Crovious has a place among the covers
### 6b.3 Player
- [x] A deck: a record to turn by hand, display, equaliser, cue points and loop with names, tempo, key and volume in reach
- [x] A Learn button at the bottom right in a contrasting colour
### 6b.4 Karaoke
- [x] Its own screen: cover and controls at the left, lyrics over the rest; a second view with the notes
- [x] Click the waveform to go there, also while recording; Record begins there
### 6b.5 Other screens
- [x] Words: a starter set of singing words; review becomes part of it
- [x] Warm-up: larger controls; a guided routine and links to trusted voice material at the right
- [x] Settings: theme cards, knobs and switches
### 6b.6 Check
- [x] A critic looks at every screen; pictures at 1200 and 820 wide, in Black and Dusk
- [x] Opening a second copy brings the first one forward

## Phase 6c: Second look at the deck, before the rest of Phase 6

Asked for on 26 December 2026 after using the deck.

### 6c.1 Working better
- [x] Words squashed together get the time they need; a line in Learn fills its board
- [x] One Sync window: push the words along the voice by hand, all lines or some; match, tap, undo, headphone delay
- [x] Recall goes on by itself from line to line, and shows no lyrics beside it
- [x] Warm-up: solfege (do re mi fa) within your range, guided
- [x] Learn: find out what helps people learn songs, write it down, add the most useful
- [x] A place for what a song is about: links to its meaning, context and inspiration; nothing fetched until asked
### 6c.2 Looking better
- [x] Bottom panel: modern hardware, slimmer, with larger Library, Karaoke and Learn in the bar at the top
- [x] A volume control like no other in the app
- [x] The small bar, and a quieter way to it and back
- [x] Front page: calmer, the same character; Crovious has a place of his own
- [x] Player: a record with real grooves, edge and light; a little more control
- [x] Theme choices that are pictures of the app, not drawings; nothing looks generated
- [x] Settings: every section and control gone over
- [x] Knobs, keys, plates, arm and shelf rendered from 3D models in place of drawn shapes
- [x] Front page: covers of different sizes again; an artist is the back of a box of records
- [x] The bar below as a pocket player: dot letters, file type, time; a real volume knob
- [x] The whole record turns, not only its label
- [x] Learn opens on singing; Recall is a side exercise
- [x] Build up: a loop or line gets faster each time round; the album beside the queue
### 6c.3 Crovious, a bandmate (design 3)
- [x] With the front page: his shelf, a record he picks, and his nest with missed lines to practise
- [x] Best recordings in the nest too
- [x] A short sample of his caw in tune, for the owner to judge: he sings smoothly (`soft`), with a caw in between
- [x] With solfege in Warm-up: he sings the note first, you sing it back; or a plain tone
- [x] Synth in a small window: two octaves, four sounds, tone, attack, release, echo; mouse and computer keyboard
- [x] Hum a tune, and he plays it back on the synth with its notes
- [x] Everything but him still works when he is hidden
### 6c.4 People
- [x] Profiles on this computer: round pictures, own settings, pinned albums and songs, own progress; nothing is sent anywhere
- [x] Delete a profile, after asking; never the one in use

## Phase 7: Learn your part, play together ([docs/BAND.md](docs/BAND.md), design 8, R9)

Decided on 27 December 2026 after the first form and a look at other apps. Corvio helps each person in a group learn their own tricky part at home, for free, so that playing together works. It comes before 1.0, inside Corvio, not as a second app.

### 7.1 Ask and look first
- [ ] Try Singbud, SheetScroll, Anytune and Moises for 20 minutes each; write down what they lack
- [ ] Five short talks: two singers, two players, one group leader. Watch them learn one tricky part in Corvio
- [ ] Three days later: who opened it again?
### 7.2 Tricky part trainer, for any instrument
- [x] A loop starts slow and gets faster each time round (Build up)
- [x] Loop any part by hand, without lyrics or a microphone
- [ ] Give a loop a name and keep it with the song
- [ ] "Got it" and "Again" decide the speed, in place of a score
- [ ] A list of your marked parts with the speed reached, to go on the next day

**Check:** three of five players use it again without being asked.

### 7.3 Chords and words that move with the song
- [ ] Type chords, or open a ChordPro file
- [ ] Put them in time by hand in the Sync window; they follow the key and the speed
- [ ] Show them in the Player and beside the trainer
### 7.4 Follow mode: a test of a few days (R3)
- [ ] Read song and position from Windows while Spotify or another player plays; take no sound
- [ ] Words and chords in time; pause after a line; go back to a marked part
- [ ] Measure how exact the position is, with a free account too; read the terms before any release

**Check:** keep it only if words stay in time and people use it although it cannot slow down.

### 7.5 Own part on a phone
Only if SheetScroll is not enough for the same people.
- [ ] One computer plays, two phones on the same Wi-Fi open a page: one song, one leader, no account
- [ ] Everyone picks words or chords; the page only shows, because browsers allow the microphone only on secure pages
- [ ] Clocks kept together, drift corrected, a lost connection comes back; measure it
### 7.6 Small Android app
Only if the talks in 7.1 speak for it.
- [ ] Trainer and moving chords for files on the phone; the same core
- [ ] A test with friends through Google's free account for students (up to 50 devices); read the 2027 rules first

## Later: Crovious moving
- [x] His parts, drawn by the owner: `art/crovious`, with joints in `rig.json`
- [ ] Joints, poses and swaps for the parts

## Phase 8: Refactor and interface check (last)
- [ ] Split `app.rs` by window; remove dead code and duplicate drawing code
- [ ] Measure start time, memory and processor use; fix the worst
- [ ] Every button, menu and shortcut used once; keyboard and screen reader pass
- [ ] Every window at 100%, 150% and 200% scaling and at its smallest size
- [ ] Replace the demo's computer voice with a real singer's
- [ ] Signed installer; trademark search; website with a support link and the open problems from [CONTRIBUTING.md](CONTRIBUTING.md)
- [ ] Version 1.0

## After 1.0: Splitter
An optional add-on, off by default. It separates a song into voice, drums, bass and the rest, on this computer.
- [ ] Compare open models: quality, time per song without a graphics card, size, and whether the licence allows shipping them
- [ ] Switch in Settings; ask before downloading the model, and show its size
- [ ] Volume and mute for each part while playing; save parts as WAV; never change the song file
- [ ] Use the separated voice for cleaner karaoke, pitch and word times; measure each against the built-in way
- [ ] Edit parts: cut, fade and move pieces, if people ask for it

## Postponed
Not dropped. Each comes back only when people ask for it or Phase 7 is done.

**Few people asked for it:**
- [ ] Dub: video clips
- [ ] Try a few effects from [PixelFX](https://github.com/patch-gg/pixelfx) (MIT) in the scenes behind the notes: rain, falling leaves, fireflies. As picture strips; off in Black; keep only what does not look generated
- [ ] Trading phrases over a song, in its key
- [ ] More for the plain music player: only faults are mended

**Good enough for now; words can be moved by hand:**
- [ ] Dense band recordings, where the finder still settles on wrong answers (80% of all words within 0.3 s; the aim is 85%)
- [ ] Letting go within 0.10 s (now 0.23 s)

**Band, the larger part:** after 7.5 has been used in a real rehearsal
- [ ] Parts from MusicXML and MIDI files, or the melody Corvio finds; written pitch for instruments that need it
- [ ] Setlist, count-in, click; a harmony part per person
- [ ] An app of its own, only if it no longer fits into Corvio

**Lesson packs (design 9):** a teacher or player who wants to write one comes first
- [ ] Open file format: steps with notes, tabs, loops, target speed and what counts as passed; one folder per pack
- [ ] Play a pack in Learn: voice first, then piano, guitar, bass, drums, flute and violin
- [ ] Make and edit a pack inside Corvio, from a song or from nothing
- [ ] Public collection on GitHub, one folder per instrument; every change checked by a script and a person
- [ ] Browse, install and update packs in Corvio; free, no account; nothing is fetched until asked
- [ ] Rules for contributors: own work, public domain or open licence only; no recordings, lyrics or notes of protected songs
- [ ] First packs: one short course for each instrument
- [ ] Link to support a pack's maker. Selling packs: decide after 1.0

**Almost nobody in the form has one:**
- [ ] iPhone app

## With 1.0
- [ ] Keep only the final edition for download, and take the test versions away
