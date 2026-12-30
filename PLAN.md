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

**Check:** typical error 0.10 s or less and 85% of words within 0.3 s on the benchmark, not only on the demo. Not reached yet; the rest is in [LATER.md](docs/LATER.md).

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
### 6c.5 Dub
- [x] A few lines, a word to use in each and 90 seconds: write, sing, get points, hear it. Opened from the menu only
- [x] Films: hear a line, say it, get judged, watch the scene, save it as MP4. Three scenes built in, any film with subtitles can be opened
- [x] Together over the internet: host, join with a code, hear the others' dubs, give stars, one dub from all voices
- [ ] After the owner has played it: whether time, points, given words and the letters S to D are right
- [ ] Two real people in a room, on two home connections
### 6c.6 Third look (30 December 2026)
- [x] Learn, Library and Player in place of six names; Words is one page; quiet names, no violet blocks
- [x] Turning the record is heard
- [x] Player: a larger record and one board: pads, loop, filter, echo
- [x] Front page as one scene; the wooden shelf went
- [x] Two small windows to choose from: Disc and Dash
- [x] Tests and pictures run on GitHub, so that nothing pops up here

## Phase 6d: Organised ([docs/STRUCTURE.md](docs/STRUCTURE.md))

Asked for on 30 December 2026 after trying the third look. Comes before Phase 7.

### 6d.1 Places
- [x] Learn, Library, Player, DJ in the top bar; the pages of a place in one row below, always there
- [x] The song on every page: play or pause, and one click to where it plays
- [x] Switches that look like switches: Singer, Guide, Follow and the rest
- [x] Learn: left and right go to the line before and after; several lines as one section, looped and practised together
### 6d.2 Clean voice and instruments (add-on)
- [x] Compare open models on this computer: quality, time per song, size, licence
- [x] Download on request, with its size; separate in the background, keep the result
- [x] Karaoke, Learn, Dub and DJ use it
- [ ] Word times use it
### 6d.3 Notes
- [x] Measure the notes against singing with known notes, alone and inside music
- [x] A better note finder; the same measure afterwards
### 6d.4 A complete player
- [x] Sleep timer, stay awake, stop after this song
- [ ] Fade on pause
- [ ] Equaliser presets, preamp, balance, mono
- [ ] Folder view, history, most played, ratings, lists that fill themselves
- [ ] Remember the place in long files; skip silence; save the queue as a list
### 6d.5 DJ
- [x] Core: two decks and a mixer on one audio thread; beats and key of a song when it is loaded
- [x] Simple: waves, decks, mixer, songs below
- [x] Full: cues, loops, jumps, rolls, effects, recording, automatic DJ
- [x] Tempo and key of the whole list in the background; correct a wrong beat by hand
- [x] Samples, slip, reverse, brake, split headphones, matching keys
- [x] The whole keyboard; MIDI controllers, a drawn one to try, teaching an unknown one
- [x] Pull songs onto a deck or a sample pad, from the list or from a folder
- [x] Corvio DJ is a program of its own, with the same library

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
### 6d.6 Themes and skins
- [x] Winamp skins: open `.wsz` files, in a section of their own with their pictures
- [x] Every theme gone over; the weak ones redone or taken out
### 6d.7 A real singing course ([docs/COURSE.md](docs/COURSE.md))
- [x] Six levels of drills that are heard and judged; today's drills; progress is kept
- [x] What was learned comes back days later, mixed, without seeing the pitch
- [x] Videos by others, by topic and with each lesson
- [ ] Its limits tried with real singers
- [ ] Drills that fit the hardest places of the open song
- [ ] A test at the end of each level; where to begin; rhythm, harmony and reading courses

## Phase 7: Learn your part, play together ([docs/BAND.md](docs/BAND.md), design 8, R9)

Decided on 27 December 2026 after the first form and a look at other apps. Corvio helps each person in a group learn their own tricky part at home, for free, so that playing together works. It comes before 1.0. Alone is Corvio; together is **Corvio: Band**, a button in Corvio and a page on phones, not a second program.

**Three names** (decided on 29 December 2026):
- **Corvio:** learn a song and sing it, by yourself. Learn comes first on every screen.
- **Corvio: Band:** play it with others. It begins as a button in Corvio that phones join.
- **Corvio: Studio:** make your own music: record, cut, mix, export. Later, and only if it is still wanted; nothing is planned for it. The synth stays in Corvio.

What goes where: [docs/BAND.md](docs/BAND.md#what-goes-where).

### 7.1 Ask and look first
- [ ] Try Singbud, SheetScroll and CueTracks (each with a second device), Anytune and Moises for 20 minutes each; write down what they lack
- [ ] Five short talks: two singers, two players, one group leader. Watch them learn one tricky part in Corvio
- [ ] Three days later: who opened it again?
### 7.2 Tricky part trainer, for any instrument
- [x] A loop starts slow and gets faster each time round (Build up)
- [x] Loop any part by hand, without lyrics or a microphone
- [x] Give a loop a name and keep it with the song, in a form Band can send to others without the recording
- [x] "Got it" and "Again" decide the speed, in place of a score
- [x] A list of your marked parts with the speed reached, to go on the next day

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

### 7.5 Corvio: Band, first version
Words and chords on the real recording, slowed and looped together. This is step 1 of the [full list](docs/BAND_FEATURES.md). Sheet music is step 3.
- [ ] First: does a phone stay awake on a page from the computer? If not, find a way or stop here
- [ ] One computer plays, two phones on the same Wi-Fi open a page: one song, one leader, no account, joined by QR code
- [ ] Everyone picks words or chords; the page only shows, because browsers allow the microphone only on secure pages
- [ ] Play, stop, "again from here" and slower for everyone, with a count-in
- [ ] Clocks kept together, drift corrected, a lost connection comes back; measure it

**Check:** one real rehearsal, and the group asks to use it again.

### 7.6 Small Android app
Soon after 7.5, decided on 27 December 2026.
- [ ] Trainer and moving chords for files on the phone; the same core
- [ ] A test with friends through Google's free account for students (up to 50 devices); read the 2027 rules first

### 7.7 Learn first
- [x] Learn is first in the top bar and the only coloured key there; the largest key in the Player; beside the last song on the front page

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

Put off for now: [docs/LATER.md](docs/LATER.md).

## With 1.0
- [ ] Keep only the final edition for download, and take the test versions away
