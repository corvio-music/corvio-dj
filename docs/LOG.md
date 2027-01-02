# Corvio log

What was done, why, and what came of it. Newest first. Tasks are in [PLAN.md](../PLAN.md).

## 3 January 2027

### Linux: the sound comes back after a late buffer
- **Why:** in an emulated ARM computer with Debian 13 the sound stopped for good, and an error was written about 100 times a second. The sound card was in the state XRUN: one buffer had come too late. cpal 0.15.3 gives up with an error before it reaches its own recovery. On a Pi that plays straight to its sound card, one crackle would mean silence until the next start.
- **Done:** a copy of cpal in `third_party/cpal` with that one repair, for playing and for recording. Other errors, such as an unplugged device, now rest 0.2 s between tries.
- **Why not cpal 0.18,** which has the repair: it names devices in another way, so that chosen speakers could be forgotten, and picks sample formats the program does not know. It needs a test on Windows first.
- **Checked:** it compiles on Linux. Not run yet when committed; the ARM build and the emulator are next. The changed file is not part of the Windows program.

### DJ: sound also when something else had the device
- **Why:** in the emulated ARM computer Play did nothing. When DJ opens, a search for all sound devices started just before the desk took its own. On Linux that search has every device open at once, so the desk was sometimes refused ("dmix unable to open slave"). There was no second try.
- **Done:** the desk opens first. On Linux searching and opening wait for each other (`audio/devices.rs`). Play and Cue try again when there is no desk.
- **Checked:** a new test takes the desk away and presses Play. Not run yet when committed; the ARM build runs it.

## 2 January 2027

### A view for fingers
- **Why:** on the 7 inch screen of a Raspberry Pi the keys were too small for a finger, and some were cut off at 800 x 480 ([corvio-pi, issue 2](https://github.com/corvio-music/corvio-pi/issues/2)).
- **Done:** `corvio-dj --touch` opens full screen with two pages. Decks: waves with words, the whole song, Cue, Play, Sync, loop, four cues and level for each deck. Songs: a list to pull, with a key for each deck, and All, Fits, Same words, Find tempo. The crossfader is on both. Leave goes to the usual view, and Touch comes back from there. Without `--touch` nothing changes.
- **Size:** everything grows with the screen, so the view is always 800 points wide, and no key is smaller than 47 points, 9 mm on 7 inches.
- **More than one finger:** egui 0.31 follows the first finger only; the others are told of but move nothing. So `app/touch.rs` follows them itself. Keys and faders take any finger: Cue held on one deck while the other starts, or two faders at once. Waves, the line of the whole song and the list take the first finger only.
- **Kept from happening by accident:** a finger that rests is a right-click to egui, and two quick taps a double-click. Neither changes the crossfader here. Words under the waves are not keys. Songs load when the finger goes up, so that pulling the list loads nothing.
- **First start:** an empty library offers to add the folder Music, as there is no keyboard.
- **Missing here:** tempo by hand, effects, clearing a cue, search, and folders other than Music. They are in the usual view.
- **Known flaw:** a message covers the top of the upper wave for some seconds.
- **Found on ARM:** a finger held still for more than 0.8 s was let go by egui, which opens menus that way. Cue went quiet by itself and a fader stopped following. The test held for 0.6 s and passed on the PC; on a fast ARM computer it ran a little over. In this view a press now has no such end, and the test holds for 1.2 s.
- **Checked:** new tests at 800 x 480, 1024 x 600 and 1280 x 720: size of every key, none on another or off the screen; loading, playing, cue, faders, two fingers. All 102 screen tests pass, on Linux on a PC. Pictures in Black and Dusk.
- **Not tested:** a real finger on a real screen; and Windows, where the build was stopped because the antivirus kept showing messages and memory ran out.

### Very small numbers are zero while sound is made
- **Why:** an echo fades into numbers that processors handle slowly, and another DJ program on a Pi ended in noise from them ([corvio-pi, issue 5](https://github.com/corvio-music/corvio-pi/issues/5)).
- **Done:** `dsp/tiny.rs` sets the switch for it (FPCR on ARM, MXCSR on PCs) at the start of each sound callback of the desk and of the player, and puts it back after.
- **Checked:** the numbers are zero inside and not outside, also after a panic. Every effect gets a loud sound and then a minute of silence, which may take at most twice as long for each second; the issue asked for no longer, but clocks are too rough for that. All 168 core tests pass, on Linux on a PC.
- **Went wrong on ARM:** the test failed there. The compiler had moved a sum past the point where the processor is put back. The sound writes its results before that point, so it was probably not affected. Now the work is kept apart from the switch, so that nothing can move.
- **Not tested:** by ear.

## 1 January 2027

### All Corvio repositories under corvio-music
- **Why:** the owner wants the programs together as one project.
- **Done:** moved to github.com/corvio-music, and every link here changed. Old links and downloads are forwarded by GitHub, as long as nobody makes a repository with an old name.
- **Went wrong before:** Report a problem in Corvio DJ led to Corvio's page. Now it leads to its own.
- **Raspberry Pi:** the main direction for DJ now, in a repository of its own, [corvio-pi](https://github.com/corvio-music/corvio-pi).

### A matt look, and themes from elsewhere
- **Why:** the owner does not like the coloured themes, wants one without gloss, and wants people to bring themes of other programs.
- **Matt:** near black, thin lines, sharp corners, and the yellow and purple of Crovious for the decks. His purple is a little lighter here, or it could not be read on black. Instead of records there are rings with the tempo, the time left, how far the song is and a mark that turns. They are held and turned like records. Black stays the first. The others are still there, after it.
- **All of it can be changed** in Settings, Look, Edit: every colour, corners, shine, records or rings.
- **Gloss is one switch now.** `bevel` in a theme flattened the buttons only. Without it knobs, faders, displays, round keys, glowing numbers and records are flat too. In Settings it is called Shine and shadows.
- **Open,** in Settings, Look: takes a `.theme`, the `skin.xml` of a Mixxx skin, or a base16 file, and makes a theme of ours from it, which can then be changed and shared. A skin with several colour schemes gives one theme for each.
- **Only colours are taken.** The pictures and the layout of a skin are not: Mixxx's layout is a language of its own. Nothing of Mixxx is shipped, its skins have other licences.
- **How:** `theme_from.rs` looks at the names most skins share, and else at how often a colour is used. Then everything is made readable, whatever the colours were.
- **Went wrong:** the first Matt had soft colours and grooves drawn as plain circles; the owner disliked both. Counting alone gave black panels and white text for LateNight. Blue names on the blue row of Deere could not be read.
- **Checked:** Mixxx's own four skins, all seven schemes, against their files; one base16 file; tests with made-up ones. CHECKED
- **Not tested:** skins made by others. Shade is only near, since its look is in its pictures.
- **Research:** [CONTROLLERS.md](CONTROLLERS.md) lists where the makers publish the numbers of their controllers, and what goes wrong in openDJ.

### What DJs ask for, and the first wish of it
- **Why:** the owner saw how much feedback openDJ got, and wanted the same read and used here.
- **Read:** openDJ's issues from people outside its core team, Mixxx's most wanted, and the forums of djay, Engine DJ, Traktor and VirtualDJ. Counted in [WISHES.md](WISHES.md), with what is here, planned or not planned. Five real gaps became issues.
- **Not read:** Reddit refuses automated reading. Only comments the owner copied from one thread are counted.
- **Jumps by beats** were pads only. Now the deck in Full has two keys beside In, Out and Slip, and a right-click makes the jump longer or shorter (a row of its own did not fit in a usual window); a controller can be taught two keys or a knob for the jump, and a knob for its size, 1/2 to 64 beats. The drawn controller has all four.
- **Found on the way:** two quick jumps could both start from the same place, so one was lost. They are now counted where the sound is made (`Do::Jump`), for the pads too.
- **Readme:** Alpha at the top, "Why this instead of Mixxx?", and Discord as a place to ask.
- **Checked:** all 166 core tests and 94 of 96 screen tests in one run on a busy computer. The two that failed measure time in the song player, which did not change, and passed when run alone. New tests: three quick jumps add up; a knob and keys of an unknown controller are taught and used. Pictures in Black and Dusk.
- **Not tested:** a real controller, and by ear. The jump has no key on the keyboard, where none is free.

### The readme says what this is
- **Why:** the owner does not want to race Mixxx. This is a side project now, and what it offers is that nearly any feature a DJ asks for is tried and added.
- **Readme:** names Mixxx first for whoever needs a complete program, and asks DJs for their ideas, with or without code.

### The screen can be arranged
- **Why:** the owner asked for much better ways to change the layout, above all here.
- **Looked at first:** [VirtualDJ](https://www.virtualdj.com/manuals/virtualdj/settings/interface.html) has ready skins, and another arrangement means writing a skin file; people [asked for a key for it](https://www.virtualdj.com/forums/250810/Wishes_and_new_features/Default_Layout_(Custom)_edit_option.html). [Mixxx](https://manual.mixxx.org/2.5/en/chapters/user_interface) shows and hides fixed parts. openDJ switches between ready layouts. foobar2000 can be arranged freely. Only ideas were taken, no code.
- **Simple, Full, Songs and Controller** are now layouts that can be changed, no longer fixed pages.
- **Arrange:** the blocks go dim and show their names. Pull one beside or onto another, take it away with the cross, bring it back with Add, which finds the place with the most room. Undo, Reset, New for a layout of one's own with its own name.
- **Gaps** between the blocks can be pulled at any time, without Arrange.
- **Share** copies a layout as a line of text and takes one from the clipboard. Text that is not a layout is refused.
- **Too little room:** the least needed blocks go first, then the rest get smaller. They come back with a larger window; what was chosen is kept.
- **A deck made low** becomes the flat one, with a wave as tall as there is room for.
- **Opens by itself:** a layout can open when one deck plays, when both do, or when a certain controller is plugged in, and it goes back when that is unplugged. Never while a mouse button is down.
- **Peek:** while the key left of 1 is held, the songs are large. F1 to F12 open the layouts.
- **Blocks:** Waves with the words, Deck A, Deck B, Mixer, Songs, Next, Effects, Controller, Pads A, Pads B.
- **How:** `arrange.rs`, a tree of rows and columns, the same file as in Corvio; what belongs to the decks is in `app/layouts.rs`.
- **Went wrong:** in a window of 860 by 560 the songs had gone, because the decks kept their full height. Now effects go first and the decks get lower before the songs go.
- **Checked:** all 95 tests of the screens pass; the core did not change. Pictures in Black and Dusk, at 100 and 150%, in windows from 860 by 560 to 1700 by 1000.
- **Not tested:** a real mouse and a real controller (the tests use made-up ones), and blocks cannot be moved with the keyboard yet.

### Songs that sing the same words
- **Why:** the owner asked for Corvio DJ to be better than openDJ, the nearest rival. That one has four decks, stems and over 200 controllers, which cannot be caught up with soon. Mixing on shared words was found in no program.
- **Words under the wave:** a bar for each word and the word itself. A click puts Cue on it; a deck that stands still goes there. Found as in Corvio, without an AI model, in the background after loading.
- **Same words,** a place at the left: songs that share words with the deck that plays, with the words and when they come. Loaded from there, a song waits on those words, and a line on the other wave shows where to go over. A click on a word keeps to its line.
- **How they are found:** the longest run of equal words of two lines. Rare words count more, and small ones ("the", "was") next to nothing. The small words are English only so far.
- **Find lyrics** looks in the files, beside them, and at lrclib.net if that is allowed in Settings. What is not found is not asked for again.
- **Red** where both decks would sing at once, for the seconds in view.
- **Sync keeps a push** by hand, as Mixxx does. Sync again, or a jump, goes back to the beat.
- **Waves** are drawn as tall as there is room for; a quiet song was a thin line before. In a window of 760 points the decks are lower and the list has a row more.
- **Went wrong:** the test first used one recording under two names. The library knows songs by their sound, so both had the same lyrics.
- **Went wrong:** with the list open before the words of the deck were found, it stayed empty. The test now opens it first.
- **Checked:** tests for the search, for the push, and for a song loaded from the list that waits on its word. Pictures with eight made-up songs.
- **Not tested:** real songs with real lyrics on the decks, a library of thousands, and by ear.

### Read Mixxx and other open source DJ programs
- **What:** [OPEN_SOURCE.md](OPEN_SOURCE.md): which are alive, how Mixxx works, what to take, and which licences fit.
- **Why:** the owner likes Mixxx, and the plan said that others lack some ideas without having looked at it.
- **Corrected in the plan:** Mixxx undoes a load, VirtualDJ mutes chosen words, and openDJ, eleven weeks old, shows timed words on the wave and checks the loudness of a recorded set. Songs that share words, a trainer with marks and search by humming were found nowhere.
- **Nearly fell for it:** Serato's "Word Sync", which finds songs with the same words, was an April Fools' joke of 2022.
- **Licences:** Rubber Band, Ableton Link and Mixxx's mappings do not fit an MIT program. Signalsmith Stretch, Beat This!, rekordcrate and Triseratops do. The author of Demucs says that its models are for science only.
- **Not tested:** no program was run or heard. What else is open stands at the end of the page.

## 30 December 2026

### DJ: folders, a list Next, and room for the songs
- **Why:** the owner sent a picture of a well-known DJ program. Beside it, ours had a list of five rows, no folders and no place for the songs that come next.
- **Left:** all songs, **Fits** (goes with the deck that plays, in tempo and key), **Played**, playlists, folders. A song pulled onto a playlist is added to it.
- **Middle:** a click on Title, Artist, BPM, Key or Time sorts, a second turns it round, a third goes back. Keys are sorted around the circle of fifths, so that neighbours fit. Songs without a tempo go last.
- **Right:** **Next**. Pull songs there and up or down in it, from the list or from a folder of Windows. It is kept for the next start. A song leaves it when it goes on a deck, and Automatic takes from it first; without it, the next song of the list that did not sound yet.
- **Songs,** a page beside Full: the decks become two flat lines and the list gets twice the room.
- **Played** can be saved as a playlist with the day as its name.
- **Repaired:** a second song could go onto a deck that was still loading the first. Tempos kept by the old way of finding them are not used any more; the list finds them again.
- **Not taken:** a tree of the whole computer. Only folders of the library are shown, as only their songs have a tempo and a key.
- **Checked:** tests pull a song into Next, load it, reorder it, open and shut a folder and save a set. Pictures in Black and Dusk, at 1280 by 680 and 860 by 560.
- **Not tested:** pulling a file from Explorer into Next with a real mouse, and a library of thousands of songs.

### The tempo of a song is right far more often
- **Found by chance:** songs made for a picture had known tempos, and two of ten came out wrong: 134 as 89, 112 as 90. Of 82 plain dance beats between 80 and 160, 27 were wrong.
- **Why:** a song was compared with itself in steps of 10 ms. A beat that lasts 44.8 steps was looked for at 45, and four beats later at 180 in place of 179, beside the peak. A tempo at two thirds could win.
- **Now:** the length of the beat is put right at each doubling, up to sixteen beats. The bass is listened to on its own, because a cymbal between two beats is as sudden as the drum on them. Tempos far from 118 are held back less.
- **Judged by singers:** the word times of 79 real songs are known, and words mostly begin on an eighth or a sixteenth. For 68 songs they say clearly what the tempo is. Right before: 48. Now: 62. Half and twice the tempo count as right. `tempo_check` repeats it.
- **Not fitted to its own test:** one number was chosen on 34 songs; the other 34 went from 27 to 29 with it.
- **Left:** six songs at two thirds or four thirds, and very fast ones with a clap on every other beat, which may be counted at half speed. The page Beats has 1/2 and x2.
- **The marks were between the drums:** a sharp cymbal between two beats could be taken for the beat, and cues and Sync went half a beat beside it. Now the marks go where the bass gets louder.
- **Time:** the sums go eight at a time. In a test build 75 ms for a song, in place of 200.
- **Tried first:** only looking beside the peak. It repaired the plain beats but made songs of 120 into 90.

### A folder, a page and a label for each program
- **Why:** the owner asked how people would see in the repository that there are two programs, and how they would know where to help.
- **What:** `apps/corvio` and `apps/corvio-dj`, each a package with its start file, icon and README. The README of the repository begins with both. CONTRIBUTING begins with choosing one. Issues have the label Corvio or Corvio DJ, and the forms ask which program. GitHub Discussions is on.
- **Shared code stays shared:** the screens of both are still one crate, because the decks use its library, themes and settings. Moving them apart would add code that only connects the two.
- **Taken out of CONTRIBUTING:** things that are done, such as choosing keys, the queue and the equaliser.
- **Repaired:** `tools/tour.py` looked for the DJ page inside Corvio.
- **Checked:** 162, 84 and 6 tests. Both programs were built from their folders and started on a desktop nobody sees, with their own names in Windows. The links in the four pages lead somewhere.
- **Not tested:** a release build from the new folders.

### Corvio DJ is a program of its own
- **Why:** the owner's idea. Someone who sings at home and someone who mixes want different screens, and a DJ does not look for decks in a singing program.
- **What:** one crate, two programs. Corvio has Learn, Library and Player; Corvio DJ has Decks and Library, its own icon (two records in the colours of the decks), window name, line in the Start menu, and only the settings that mean something there. A song chosen in its library goes onto a free deck.
- **Shared:** library, settings, profiles, clean vocals. Only a setting that changed is written, so both can be open at once. Each brings its own first copy forward.
- **From one to the other:** by name in the menu, when the other file lies beside it or is in the Start menu.
- **Changed with it:** choosing other speakers now moves the decks there too, with their songs and places. Before, the decks kept the old ones until the next start.
- **Checked:** 162, 84 and 6 tests, among them one that each program shows its own places only and no way leads out of them. The real Corvio DJ was started on a desktop nobody sees, and a second start handed over its song and ended.
- **Not tested:** both open at once on one library, and other speakers chosen while a deck plays.
- **Not taken:** two repositories. Every repair of sound or library would have to be made twice.

### Small windows in any size, songs pulled onto the decks, ways to help
- **Asked for:** smaller words in the small window, a size of 50 to 200%, a record that is held to move the window, a very small cross at the top left in place of the arrow. For DJ: pulling songs onto the decks.
- **Small window size** (Settings, Theme) draws everything larger or smaller, so words stay sharp. The size sent to Windows is still in the old measure on that picture, so it is corrected there.
- **Dash:** a long line of the song gets smaller, then a second row.
- **Disc:** holding the record moves the window. The line around it still goes to a moment.
- **DJ:** a row of the list or a file from a folder falls on the deck, wave or sample pad under the mouse, which lights up. While a file hangs over a window, Windows does not tell the window where the mouse is, so it is asked.
- **Eleven new issues** on GitHub: things to test, and the wide ones: DJ, player, memory, what is confusing. How to reach the owner is in the README.
- **The DJ list in the plan** was compared with what VirtualDJ writes about itself.
- **Checked:** tests hold the record and see that the song stays, pull a row onto deck B, and close with the cross. In real windows, on a desktop nobody sees, Disc and Dash had exactly the size asked for at 50 and 200%, and the full window came back.
- **Not tested:** a file pulled over from Explorer with a real mouse.

### DJ: hands on the keyboard and on a controller
- **Why:** people should be able to use it as they use the well-known programs, on a laptop alone and with a DJ controller. The owner has none, so it must be possible to try one without having it.
- **Keyboard:** every key a deck needs, in the same shape for both hands; **Keys** shows them as they lie. Arrows choose and load songs and move the crossfader.
- **Controllers:** the DDJ-200, DDJ-400 and DDJ-FLX4 are known, from the maker's own lists of MIDI messages. Any other can be taught: click a control in the drawing, move the real one. Sliders do not jump: one is taken along when it passes what the screen shows. Lamps for play, cue, sync, loop and pads are sent back. [midir](https://github.com/Boddlnagg/midir) (MIT) talks to Windows.
- **Trying it without one:** the page **Controller** is a drawn one. It sends the bytes a real one sends, through everything that reads them.
- **New on the decks:** reverse, brake, slip, eight samples (a file, or the loop just heard), beats put right by hand (moved, halved, tapped), a key that goes with the other deck, tempo and key of the whole list, songs already played are dimmed, headphones and room on the two sides of one output.
- **One list of actions:** screen, keyboard and controller end in the same place (`app/hands.rs`), so none can do something the others cannot.
- **Failed first:** two keys called "Half" on one deck, found by a test that pressed the wrong one; the beat pad is "1/2" now. IAudioClient3, Windows' way to short sound blocks, gains nothing on the PC here: its driver allows 10.7 ms and no less. With the device to itself a program could have 3 ms; not built yet.
- **Checked:** a short set played with the bytes of a DDJ-400 (play, held cue, faders in 16384 steps, the wheel, pads with and without Shift, then every control at its limits); an unknown controller taught; the keyboard on both decks; reverse, brake, slip and split measured in the sound. 162, 83 and 6 tests pass.
- **Not tested:** a real controller, so how far the platter goes for one turn is a guess. How long it takes from a key to the ear.

### Pitch black, sharp covers and a large equaliser
- **Why:** the owner's reply to the new look: covers should be sharp, Black really black, all themes with the same buttons, cleaner colours, and an equaliser one can set finely.
- **What:** Black has a black window; Tokyo night is darker too. Colours are flat, without a gradient from top to bottom. Dusk and End credits lost their larger controls and have the same buttons as the rest; "Large, simple controls" is still a choice when editing a theme. Covers are square again, with an edge.
- **Equaliser:** a page of the display in the Player, three times as high, in steps of 0.1 dB. Shift moves a fader five times finer, the wheel by one step, a double-click back to 0.
- **Also:** the line below the page you are on is as thin as that in the top bar. "Own window" was written twice when the mouse rested on it.
- **Failed first:** Crovious sank into the darker Dusk; a test measures that. He is violet there now.
- **Checked:** pictures of all six themes; 160 tests of the core, 77 of the program (that one test again after the colour was changed), 6 of the add-on. Not tested: moving the faders with a real hand.

### Softer buttons, and new themes
- **Why:** the owner found the interface edgy, wanted the purple buttons as elegant dents, and disliked the themes.
- **Buttons:** every one is now a hollow with a soft shadow inside, drawn by one function (`hud::dent`) in all themes. What a button is for colours its words, not a block. One that cannot be used sinks back; it used to look brighter than the others.
- **Edges:** black outlines around panels are gone and corners are rounder. Covers have round corners too, also while they lean towards the mouse.
- **Themes:** Lavender and Cream were Black in another tint and are replaced by Walnut and Silver. Whoever used them gets Black. Dusk is softer. End credits and Tokyo night have photographs, public domain, 2048 pixels wide, in place of pixel art nobody could read words on. They are darkened, more so towards the bottom.
- **Tried and dropped:** stars drawn by the program. The owner wants real pictures or none.
- **Not tested:** how it looks on the owner's screen, which shows everything at 150%; pictures were made at 100% and 150% without a window.

### Vocals taken out cleanly, as an add-on
- **Why:** Karaoke left an echo of the singer, did nothing for mono songs, and notes inside a song were mostly wrong. The owner pointed at Ultimate Vocal Remover.
- **Measure:** 13 clips of songs whose voice exists alone (MUSDB18, not in this repository). The old way left the voice as loud as before in many. Separated with UVR's *Inst HQ 4*, the instruments are 14.3 dB cleaner than nothing (5.3 dB) and the voice reaches 9.2 dB. Of the notes 76% are right, against about 13% before (measured against the same finder on the true voice).
- **What:** Settings, Sound, "Clean vocals" downloads 130 MB once, off by default. After that a song is separated in the background when it is opened in Karaoke or Learn, or its vocals are turned off, also on a DJ deck. It is heard as soon as it is ready, without a break; the notes follow. Separated songs are kept, up to 2 GB.
- **How:** new crate `corvio-clean`, running on the graphics chip (DirectML) or without one. The files are checked by their SHA-256 before they are used.
- **Checked:** a test separates the demo song inside the app in 16 seconds and gets its notes. While the graphics chip works, a picture of the window took 345 ms at worst, against 141 ms usually: the window can hitch for a moment.
- **Not solved:** word times do not use it yet. Without a graphics chip it takes longer than the song lasts.

### A singing course, and videos
- **Why:** the owner wants professional courses, better ways to learn, and videos, under Learn.
- **What:** Learn has two new pages. *Course*: six levels, 24 lessons, 48 drills in your own range; Corvio plays, listens and says what it measured: notes hit, how steady, louder and softer, vibrato, even breath. "Start today" puts together the next lesson and up to four drills from before. *Videos*: 55 lessons by others, opened in the browser.
- **How it teaches:** one thing until it works, then mixed; it comes back after days; then the own pitch is hidden until the end; everything can be slower. Reasons, sources and what comes next: [COURSE.md](COURSE.md).
- **It waits:** after a drill its result stays until you go on.
- **Checked:** made-up voices pass every drill in four ranges, silence passes none; singing two semitones off, wandering, no vibrato and a shiver too fast for a voice do not pass. All 55 videos were looked up; their teachers are those named.
- **Tests:** the app's tests now run eight at a time. Sixteen overloaded the computer, and those that wait for a song to play failed.
- **Not tested:** a real voice. The limits are first guesses.

### Learn stays on a line
- **Why:** it went on to the next line by itself.
- **What:** Play in Learn plays the chosen line, or the chosen lines, and stops at the end. An exercise stays on its line too, unless "Next line after every try" is on in the settings; it is off now, also for those who had it on. Two arrow keys stand beside the line, and left and right on the keyboard do the same.
- **Also:** a song that was playing when Learn was opened ran on through all lines, and so did one that opened while Learn was there. It stops now.
- **Result:** a test opens Learn while a song plays, plays a line to its end and looks where it stands.

### Notes that are right more often
- **Why:** the notes were wrong. Until now nobody had measured how often.
- **Measure:** 40 recordings of people singing alone, whose notes two musicians wrote down ([vocadito](https://zenodo.org/record/5578807), CC BY 4.0, not in this repository). `cargo run -p corvio-core --example note_check` lists what Corvio hears.
- **What:** three faults. A note was given up whenever the pitch wobbled over a border; now the likeliest row of notes in the whole recording is looked for. Quiet singing was cut off at a fixed level; now it is measured by the loudest. Every song was taken for tuned to 440 Hz; now its own tuning is found, and the singer is measured by it, as is the hummed voice.
- **Result:** right notes from 46% to 67%, right pitch from 57% to 82% of the time. The two musicians agree with each other on 74% and 94%.
- **Not solved:** inside a full song it finds about a seventh of the notes. No pitch formula tried did better than half, even with the voice perfectly alone. That needs the add-on for a clean voice.

### Timer, and the screen stays on
- **What:** Timer beside shuffle and repeat: 15 to 90 minutes, getting quieter in the last 20 seconds, or after this song. The screen stays on while something plays; it can be turned off in Settings, Playing.
- **Not tested:** whether a real screen stays on overnight.

### Winamp skins
- **Why:** the owner asked for Winamp themes in a section.
- **What:** Settings, Look, "Winamp skins": add `.wsz` files, see them as pictures, click one. The small window then is Winamp's main window, with every button working except balance, which Corvio does not have.
- **How:** a skin is a zip of pictures. Where each part lies is known from [Webamp](https://github.com/captbaritone/webamp) (MIT). None come with Corvio: who made a skin keeps the rights to it. A button opens the [skin museum](https://skins.webamp.org).
- **Checked:** a made-up skin in a test; the same file with every byte broken in turn, and cut off at every length, is refused or read, never a crash.

### DJ, a place of its own
- **Why:** the owner wants "a full on DJ mode" with everything a DJ program has, laid out like the popular ones.
- **What:** two decks with their waves above each other, the mixer between, two effects, the library below. *Simple* hides what a first try does not need. Tempo, key, cue, loops by beats, rolls, jumps, eight cue points (the same as in the Player), voice on and off, headphones, recording, and a list that goes on by itself.
- **How:** both decks and the mixer run in one audio callback (core `audio/desk.rs`), so nothing can drift between them. Sync holds the second deck to the beats of the first by speeding it up or down by a hair, never by a jump. A song is looked at once when it is loaded: beats, key, how loud low, middle and high are.
- **One sound at a time:** starting a deck stops the player, and the other way round.
- **Checked:** core tests: Sync takes tempo and beat and stays; loops repeat exactly; a roll ends where the song would be; bands, faders and limiter; a recorded mix reads back as it sounded. An app test loads two songs, plays them together, and is not let to replace a playing one with one click.
- **Not tested:** real headphones on a second device, real speakers, a real party. Beats that change tempo in a song (live drums) are not followed, and a wrong beat can't be corrected by hand yet. Automatic stops when the window is minimised, as it runs with the screen.

### Four places, and the way back
- **Why:** the owner: "nothing is organised". How it was decided: [STRUCTURE.md](STRUCTURE.md).
- **What:** Learn, Library, Player and DJ in the top bar. The pages of a place are in one row right below, so Karaoke is seen as soon as Player is open. The bar with the song at the bottom has a key that says where it leads: "Open player", "Back to Karaoke 1:24", "Back to DJ". What is on or off is a lever now; "Singer" is called "Vocals".
- **Learn:** left and right go to the line before and after. "+" adds the next line, or Shift and a click in the list: the lines are looped, shown and practised as one.
- **Checked:** tests for the way back from every screen, the arrows and a loop of two lines; pictures of all pages in Black and Dusk.

### Tests are built in under a minute
- **Why:** after every change the interface was built for four to five minutes.
- **What:** it is no longer optimised for tests. The libraries and the sound still are, so the tests run as fast as before: 48 seconds against 51.
- **Result:** 43 seconds after a change in the core, 3 to 20 after one in the interface.

### New pictures in the README
- **What:** the front page and Learn as they are now, and Dub. The two Karaoke pictures still show the older top bar; the README says so.

### The tests pass on GitHub's computer
- **Why:** the first runs there stopped in the middle or failed, for reasons of that computer.
- **Crash after a dozen tests:** the list of sound devices lives as long as some thread uses COM. A window keeps it alive; between two tests nothing did. The tests now keep it.
- **Failures:** windows snapped to the edge of a screen of 1024 points, so tests have no screen; a test looked for a title that is painted now; one looked for a shadow where none is.
- **Pictures:** `real_windows.py` starts the real program and photographs both small windows. The made-up songs have a melody each: with one tone in all, Corvio took them for the same song, and rightly so.
- **A copy to try** is built by the workflow `Copy`, started by hand. It publishes nothing.

### Dub together
- **Why:** the owner: host a room, hear other people's dubs, and some fun in it.
- **What:** one hosts and copies a code, the others join. Everyone hears the others' dubs, gives up to five stars, calls out over the film, and can hear one dub made of all voices, each part said by another person. What the host plays, everyone hears.
- **How:** rooms use [iroh](https://github.com/n0-computer/iroh) 1.7 (MIT or Apache 2.0), which gets through home routers without a server of ours; what can't connect directly goes encrypted through its makers' public relays, which are free and promise nothing. It is a crate of its own, `corvio-net`, and brings 174 more packages. The rules of a room are in core `room.rs`, without any network.
- **Safety:** voices are sent, films are not. Messages have a longest length, are checked, and a guest cannot speak for another or start something for all. Others in a room can see your internet address; the panel says so.
- **Checked:** two programs met over the real internet and passed a voice on, on GitHub's computer; tests for nonsense and for guests that claim to be someone else.
- **Not tested:** two homes, more than two people, and slow connections.

### Dub: scenes of films
- **Why:** the owner wants movie dubbing "like that popular game streamers use" ([The Choicer Voicer](https://yeahmaybe.itch.io/the-choicer-voicer)) and a Dub page that looks good. The page was four boxes of text fields.
- **What:** Dub opens on films. Pick a scene, hear a line, say it in its place. It is judged at once by timing, force and tone, from S to D, and played back with the picture. A line can sound deep, high or like a radio. Then the whole scene, or save it as an MP4. Three scenes are built in, from *Tears of Steel* (CC BY 3.0); any film up to 10 minutes can be opened, with subtitles of the same name or without. Films put into the folder `Scenes` are listed too.
- **How:** Windows reads and writes the films (Media Foundation), so there is no video library. Saving copies the pictures as they are. The libraries are loaded at their first use, as some editions of Windows lack them and Corvio would not start there.
- **The game with a song** and Own words are the two other pages, without their boxes.
- **Not used:** the film's own mix without voices, as its music may not be changed (CC BY-ND). The voice is taken out of the stereo sound instead, which thins the music there.
- **Checked:** core tests with made-up voices: the right line gets an S, another line and silence do not. An app test opens a scene, says a line, gets it judged and reads the saved film back. A build without Media Foundation still starts.
- **Not tested:** a real microphone, players, and films from phones and cameras of every kind. Up to where S to D reach is a first guess.

### Two small windows to choose from
- **Why:** the owner: the floating window could be the record itself, with a line around it for the song, and a tap on the cover to pause; or a bar with a bump, like the display in a car, with controls at the sides.
- **What:** *Disc* and *Dash*, in place of the small bar. Settings, Look, "Small window", or the key on each of them. Both stay above other windows. On the disc: the cover pauses and carries the window along, the grooves move the song, the line around goes to a moment, and previous, next, the other window and the full one appear under the mouse. On the dash: the song or the line being sung in the raised middle, a clock and levels; the raised edge is the song.
- **How:** Windows can give a window any outline, but only by whole pixels. So a second window lies over it, which the mouse goes through, and it draws a thin rim with soft edges and a shadow. It moves with the first, as it hears the same messages. `shape.rs`, without a new library.
- **Checked:** the real program on a Windows desktop at GitHub, photographed over other windows; tests for the seek, the pause, the change and the way back.
- **Not tested:** two screens with different scaling, dragging by a real hand, and processor use.

### Learn begins with the same key as Karaoke and Dub
- **Why:** a wide box and a square play key were left over from before; the owner does not want blocks.
- **What:** round keys: teal to begin (it listens to you), red to stop, orange to play.
- **Also:** About in the Player is as quiet and as wide apart as the keys beside it, and the profile card says only "No password".
- **Checked:** pictures.

### The front page as one scene
- **Why:** the owner: the front screen still does not look good. It had a wooden plank, boxes in boxes, a framed speech bubble and a glass box at the bottom, each in a style of its own.
- **What:** the last song stands large on a ledge of dark metal, with its title and the words Learn and Karaoke beside it. The colours of its cover fall on the wall. Crovious sits on the same ledge, the other songs small behind him. His words have no frame. The strip at the bottom is flat: play, small cover, title over artist, waveform, volume. The places in the top bar are words, lit from below.
- **How:** the light is the cover as 5 by 4 dots, kept with the cover, and drawn as one mesh that fades out. It costs nothing while still.
- **Lost:** the wooden shelf and its picture (70 KB).
- **Checked:** pictures in Black and Dusk, drawn on GitHub.

### Every change is built and tested on GitHub
- **Why:** test runs on the owner's computer open windows (an antivirus sandbox) and since 01:06 its antivirus holds every newly built program, so nothing could be run here.
- **What:** `.github/workflows/check.yml` builds on a Windows machine of GitHub's, runs all tests and draws the screens listed in `tools/look.txt`, if that file is there. The made-up albums for the pictures are on the branch `pictures`.

### Test runs that cannot come to the front
- **Why:** the owner: windows pop up while watching something.
- **Cause:** the tests open no window. But antivirus (Norton here) holds a new program for about half a minute and starts it again in a terminal window in front of everything. Seen by listing new windows during a run.
- **What:** `tools/unseen.py` runs a program on a desktop nobody sees, from a copy marked as having no terminal, and reports any window that appears. Runs since then opened none; Norton's own small notice about a new program still comes.
- **Also:** the queue test used songs of 1.2 s, too short to be noticed on a busy computer. Now 3 s.

### The Player: a larger record, and a board like a DJ's
- **Why:** the owner: the record should have more of the screen and the rest less; more to do in the Player, "like a DJ board"; not too big, but sleek.
- **What:** the record is as tall as the window allows, up to half of its width. Below the waveform is one slim board in place of four panels: play; eight cue pads; pads that repeat 1/4 to 2 beats while held (the song goes on behind them) and pads that jump 1 or 4 beats; the loop; the equaliser (beside the pads in a wide window, else a page); knobs, with two new ones, Filter and Echo; levels.
- **How:** `dsp/effects.rs` is a state variable filter and an echo with memory taken at the start, both on the audio thread. The echo comes one beat later. `dsp/tempo.rs` finds the length of a beat from where it gets louder; it runs with the other work when a song is opened. The display shows the tempo.
- **Checked:** core tests for the filter, the echo and the beat (84, 120 and 143 to the minute; none for a held note); an app test that a pad repeats and the song goes on behind it. Pictures in Black and Dusk, three window sizes.
- **Not checked:** the tempo on real songs with known tempo (it can be half or double), and how it all sounds through real speakers.

### Three places in place of six names
- **Why:** the owner: Learn, Player and Karaoke all seem to open the same thing, the large violet keys are ugly, the row of keys over the library is "like a microwave", and Words is big and talks down.
- **What:** the top bar has Learn, Library and Player. The pages of a place stand beside them as quiet words: Lines, Warm-up and Words in Learn; Deck and Karaoke in the Player. A place opens where it was left. Names in title bars and over the library are words too, with a line under the chosen one. Learn shines violet instead of being a violet block.
- **Words** is one page: the lyrics, the dictionary with the 52 singing words in small rows, and what was saved. Before, these were four pages, and the 52 words were large cards. Own words for a whole song moved to Dub in the menu.
- **Also:** the sign for Settings is three faders, as a cog that small was a blot; no squares before the names in Settings and Filter.
- **Lost:** cards that turn over, "Add all", and the key that played a line at 70%.
- **Checked:** 64 app tests; pictures in Black and Dusk.

### Turning the record is heard
- **What:** the song sounds while the record, or the board of notes, is moved by hand: as fast and as high as it is turned, and backwards. Held still, it is silent.
- **Why:** the owner missed it. Until now the song was paused while it was held.
- **How:** the window tells the sound thread where the hand is; the needle follows as if on a damped spring, about 30 ms behind, so that 60 messages a second are not heard as steps.
- **Checked:** a tone turned at 1, 2 and -1.5 times its speed has that pitch within 3%. **Not tested:** by ear, on real speakers.

## 29 December 2026

### New pictures in the README
- **Why:** they were from before the redesign. The owner asked for colourful ones.
- **What:** the front page, Karaoke, Learn and four themes as they are now. The albums are made up; their covers are CC0 paintings from the Cleveland Museum of Art, listed in the credits. Real album covers belong to others, and this repository is public.
- **Also:** the README names Warm-up, harmony, the dub game and the small bar, and says what the download does not have yet.
- **Failed on the way:** five picture runs at the same time hung in the graphics driver. One at a time works.

### Three names
- **Decided by the owner:** Corvio is for learning and singing by yourself, Corvio: Band for playing with others, Corvio: Studio for making your own music. Studio comes later, and only if it is still wanted. The synth stays in Corvio. Written into the plan and [BAND.md](BAND.md); mixing moved from "in neither" to Studio.

### A small bar with a record in it
- **Why:** the owner wanted it smaller in its words and with some character. Its volume knob was squeezed.
- **What:** while a song plays, the record slides out of its sleeve and turns; paused, it slides back. Click it to pause, turn it to move in the song. The line being sung stands where the artist was. Words went from 14 to 12 and 11 points; the volume is a thin line.
- **Its pictures** are made in their own small size, since a large one made small by the graphics card is ragged.
- **Not chosen:** Crovious on top of it. He is in three places, and design 3 says he never appears uncalled.
- **Cost:** 9% of a core with 29 pictures a second. Before, 4 pictures a second took 2 to 9%, so it can cost more than it did.
- **Checked:** a test for the volume, the record and the way back; pictures in Black.
- **Not tested:** turning the small record with a real mouse.

### Learn comes first
- **Why:** the owner: "learn should be prime".
- **What:** Learn is the first name in the top bar and the only coloured key there; Karaoke went back to the size of the others. In the Player it is the largest key. On the front page it stands beside the last song and opens that song.
- **Against a rule:** design 10 says that no key appears twice. Learn is now the one exception.
- **Checked:** a test for the key on the shelf; pictures in Black and Dusk, also at 900x600.

### No ragged edges
- **Found by enlarging pictures at 150%:** round keys had a bright pixel at the left and right, covers that lean had hard steps along their edges, and so had the label of the record.
- **What:** round keys are drawn as circles; slanted edges and the label fade over one pixel.

### The record turns evenly
- **Why:** the owner saw it jerk. It was meant to be shown 30 times a second.
- **Measured** with the window outside the screen, 6 s each, and with nothing else busy: only 22 pictures a second came, 47 ms apart. Corvio's own work took 1 to 2 ms of that. The rest was the graphics driver (AMD, OpenGL) waiting in steps of about 15 ms. Asking for 60 changed nothing.
- **Tried:** OpenGL without waiting for the screen: 57 a second, but 112% of a core. Vulkan: 31 a second, 9 to 17%.
- **What:** Corvio draws with DirectX 12 on Windows. The Player shows 60 pictures a second while the record turns and the window is in front; otherwise the old rates. Whoever set fewer than 30 keeps that.
- **Result:** 60.0 a second, 16.6 ms apart, never more than 18.7. It takes 34% of a core; before, 22 a second took 35%.
- **Failed on the way:** the first build did not start, because DirectX was not built in unless asked for. For the same reason the first "DirectX" numbers were Vulkan's.
- **Limits:** a computer without DirectX 12 cannot start it (Windows 10 and later have it). The program is 4 MB larger.
- **Not tested:** other graphics cards, a screen with more than 60 pictures a second, and how it looks to an eye on a real screen.

## 27 December 2026

### Dub game, in the menu
- **Why:** the owner asked for dubbing as a small game, reached from the menu alone and not from the bar at the top.
- **How it goes:** up to four lines in a row, without a long break between them, and for each a word from elsewhere in the song that has to be in yours. The clock of 90 s starts with the first letter. A lamp for each syllable shows whether a line is too short or too long. Then you sing it over the backing, get points and hear it.
- **Points for a line:** 40 for as many syllables as the song has, 20 for the given word, 40 for the tune. What a song cannot offer, such as a tune that was not found, is left out of the sum. An empty line is worth nothing. The best result for each song is kept.
- **What is kept:** nothing by itself. Save writes a WAV; Keep words adds the lines to Dub in Words, but only where nothing is written yet. The recording is not one of the voices in Karaoke.
- **Failed on the way:** each row began at the text field of the one before, so three rows of lamps were covered. The first version had a name in the top bar; it was taken out.
- **Checked:** a made-up singer on the demo song from writing to hearing it, pictures, and tests for the choice of lines, the points and a whole round.
- **Not tested:** a real microphone, real songs, languages other than English. Syllables are guessed from the spelling; they can be corrected in Words, Dub.

### The loop test waits for the engine
- **Why:** the test that a loop gets faster each time round failed twice while the computer was busy with other builds. It asked before the engine's own thread had begun to play. The app was right.
- **Checked:** 62 app tests, twice.

### Released 0.1.0, the first release
- **What:** the version is 0.1.0, no longer an alpha. One file, `Corvio.exe`, and the same in a zip with the licences. The three alphas stay up.
- **Why:** the owner asked for the present state as the first release, before anything else is changed.
- **Known when released:** the turning record is not smooth, and small covers have rough edges.
- **Checked:** 136 core and 61 app tests pass. `a_loop_gets_faster_each_time_round` failed once while a release build used every core, then passed in every later run; it depends on the playing position. No real microphone or speakers.
- **Went wrong:** the first build was made without the release flags, so it needed Microsoft's runtime and held folder paths. It was not published. The command is now in `CLAUDE.md`.

### Processor use, measured again after a restart
- **Result:** a song opened from cold uses 135% of a core for 2 s and 45% for the next 2, then 5 to 8% while it plays, and about 5% paused. Hidden desktop, Player screen.
- **Why the start is busy:** that is when the song is read and its words, tune and harmony are found, once per opening. The high figure measured before the restart came from a test program that had hung.

### First versions of other looks, chosen in Settings, Look
- **Why:** the owner wants to change how the library looks, found the names of artists like book binders, and sent a picture of a player with a large cover and lyrics beside it.
- **Library:** Wall (as before), Carousel (records to leaf through by wheel, dragging or clicking) and Scroll (covers of one size in even rows).
- **Names in the library:** Titles, now the default, are thin capitals set wide apart with a fine line in the artist's colour, like the titles of a film. Spines are the old ones.
- **Player:** Record player, or Cover and lyrics: the background takes its colour from the cover, with the controls in one slim bar.
- **Changed while building:** the arrow keys turned the carousel and moved the song at once. They belong to the song.
- **Checked:** pictures in Black, Dusk and Cream, one in a narrow window, and a test.
- **Left for after the owner has seen them:** the carousel has no shelf and no Crovious; Cover and lyrics has no queue or equaliser; filters are not tried with the carousel. The title font is Gill Sans, which not every Windows has; Segoe UI Light stands in.

### What was wrong after the owner's first long try
- **Lines and words:** the word finder may start a line up to 0.2 s before its written time, but the big line took its words by time. So the first words of a line showed at the end of the line before. Lines now own their words, and the big line, Learn, loops and Sync all ask the same function which line is sung.
- **Learn did not go on:** a line lasted until the next one began, up to 86 s across a solo, and then a missed line was repeated. A line now ends 0.6 s after its last word, and Learn goes on after every try. **Stay on line** repeats one until it is switched off; missing it three times slows it down.
- **Back:** a key beside the menu, Alt+Left and the back button of the mouse return to the screen, mode and page before. Recall stands beside Timing and Tune, so it is left the way it was entered.
- **Karaoke:** **Practise line** opens the line being sung in Learn, staying on it. **Back to Karaoke** returns to the same second.
- **Sync** was a window over the lyrics with words on top of each other. It is now a strip below, 8 s wide, with the words in three rows.
- **Checked:** a made-up singer in Learn: lines 1, 2 and 3 one after the other, then line 3 up to try 4 with Stay on. Pictures of three real songs from a copy of a library. 136 core and 60 app tests, one of which goes back from every screen.
- **Not tested:** a real microphone and loudspeakers; the back button of a real mouse.

### Words found in a break go back to their line
- **Why:** the owner found the lyrics "really messed up". On real songs a last word was placed 6 to 13 s after its line, behind an instrumental part, and words at the start of a line were squashed 0.02 s apart.
- **What:** words parted from their line by more than 3 s of silence are put back beside the others. Squashed words may now also move the words after them.
- **Result on the 79 songs, every word, mean by song:** 0.24 s, 82% within 0.3 s. Leaving the limit out, or setting it to 2, 4 or 6 s, scored worse on the search for the best setting.
- **Not solved:** where the lyrics file itself has a wrong time for a line, the words around it are still bunched. **Match to the singing** corrects that only when it can hear the line clearly.

### 100, 75 or 50% in Learn
- **Why:** the owner wants to slow a line down to 75% and 50%. There was only "First speed" with 100 and 50%, hidden under Options, and no way to change it during a line.
- **What:** three speed keys in the Practice panel, for Timing and Tune. Before a line they say what every line begins at; while singing they start this line again at that speed, and the lit key shows the present one. Three misses and a pass change the speed from there. Settings has the same keys in place of "Start slow", and whoever had that on begins at 50%.
- **Fault found and mended:** Tune compared the length of the singing with the line at full speed. At 50% a whole line lost points for being twice too long, and little more than a third of it counted as all of it.
- **Checked:** a core test for each speed and what follows it, in both exercises; one for the score at each speed; the old setting. 135 core and 58 app tests pass. A session with the demo song as the microphone went from 75 to 50% in the middle of a line.
- **Not tested:** with a real microphone. The knob "Speed" at the bottom is that of the player and stays apart; it cannot be used during a line.

### Everything a band may need, in one list
- **Why:** the owner wants all that SheetScroll does in Corvio: Band, and a full list of needs, ways to connect and what other apps do.
- **What:** [BAND_FEATURES.md](BAND_FEATURES.md): each need with who has it, whether it belongs to Corvio or Band, and one of six steps. Sheet music is decided, as step 3; the first version stays small.
- **Found:** alphaTab draws notes and tabs and says it can move them with a real recording; its licence can be used. For the dark phone screen there may be a way: a secure page that talks straight to the computer.
- **Not tested:** any of the ways to connect, alphaTab, and the other apps, which were only read about.

### Where the processor time goes
- **Why:** the check of a new build showed 1 to 4 cores while playing and 30 to 40% of one while paused. On 23 December it was 14% and 4%.
- **Found:** the builds before and after the sharp keys use the same. The audio engine needs 0.5% of a core paused and 0.8% playing, measured alone. The busy thread belongs to the graphics driver (`atio6axx.dll`), and almost all its time is spent inside Windows. Corvio's own code took 2 to 7% in those samples.
- **Not reliable yet:** a test program of mine had been stuck inside Windows since the morning and used a whole core; only a restart ends it. To measure again after that, in a real window too.
- **Learned:** do not stop a build with a time limit. It broke the build files again, and `cargo clean -p corvio-core` repaired them.

### Tricky parts, slowly at first
- **Why:** one tricky part was the hardest thing for 5 of 7 in the form, and slowing down and repeating is how they learn it.
- **What:** Parts, in the Player beside the lyrics. Keep loop saves a loop with the song, named after its line of lyrics or "Part 1"; the name can be changed. It begins at 60%. Got it goes 10% faster up to 100%, Again 5% slower down to 50%, and both start the part over. The list shows the fastest speed that went well; a click goes on where it was left. No loop goes back to full speed. It works without lyrics and without a microphone.
- **How it is stored:** name, times and speeds only, nothing about the recording, so that Band can send it later.
- **Checked:** two core tests (the speeds, bad data) and one that clicks through the Player and reads the parts back. All tests pass. Pictures in Black and Dusk at 150%.
- **Not tested:** by ear, and with a real player. The steps of 10% and 5% are a guess.

### What is put off has its own document
- **Why:** the owner wants the plan to show only what comes next, and an Android app soon after playing together.
- **What:** the section Postponed is now [LATER.md](LATER.md), unchanged. 7.6 no longer depends on the talks. The order is: trainer, chords and words, follow mode, Band, Android.

### Sharp keys, and the normal font in the bar
- **Why:** the owner: button edges look pixelated, the buttons do not suit the panels behind them, and the font in the bar is far too large. My pictures were all taken at 100% scaling; the owner's screen has 150%.
- **What:** keys, round keys, bars and displays are drawn by one helper, `hud::block`, for the pixels of the screen. A key that is on lies in the panel with coloured text; the line under it ran into the text. Knobs are made smaller by the program, once for each size and position. The bar is lower, in the normal font: time 19, title 13.5, details 11. Seven pictures and the dot font are gone.
- **Checked:** Player, Library, Learn and Settings at 150% in Black, Cream and Dusk, and the synth in Black. All 57 app tests. One test (the mix of voices) failed once while four programs ran at the same time; alone it passed four times.
- **Not tested:** in a real window, and how long the first turn of a knob takes on a slow computer.

### What is Corvio and what is Corvio: Band
- **Why:** the owner asked for a closer look at other apps and an exact division.
- **What:** alone is Corvio, together is Corvio: Band. Band is a button in Corvio and a page on phones, with three conditions before it becomes a program of its own. The table is in [BAND.md](BAND.md).
- **Open:** whether to keep parts from MusicXML and MIDI. SheetScroll's web app took the recorder part out of a score for recorder and piano, for free.
- **Corrected:** syncMNFST also runs on Android tablets; BandHelper and CueTracks can move words along with a recording. No single feature of the plan is new, only the combination.
- **To test first:** a phone may go dark on a page served by the computer, because browsers keep the screen awake only on secure pages.
- **Not tested:** SheetScroll's listening and its following on a second device; the other apps were only read about.

### A new direction in the plan
- **Why:** the first form (10 answers, so hints) and a look at about 40 other apps. The songs are streamed and the device is a phone; Corvio has files and Windows. Playing together was the favourite, and a part not learned wasted the most time.
- **What:** Phase 7 is now "Learn your part, play together": a trainer for any instrument, moving chords and words, a test of follow mode, the own part on a phone, and perhaps a small Android app. It begins with trying four apps and five talks.
- **Changed decision:** no separate band app for now. A small version goes into Corvio before 1.0.
- **Postponed, not dropped:** lesson packs, trading phrases, video clips, effects behind the notes, the last gains in word timing, extras for the plain player, iPhone.
- **Found:** Singbud says it teaches your own songs line by line, and SheetScroll is close to the band plan.
- **Not tested:** none of those apps was tried; this comes from their pages and reviews. The terms for follow mode were not settled.

### The best recordings lie in the nest
- **Why:** planned in 6c.3: the nest holds what you missed and what went well.
- **What:** a recording's score, the average of its lines, is now kept with it. The nest lists the best recording of five songs; a click opens the song in Karaoke, where the recording is.
- **Older recordings** get a score the next time their song is opened in Karaoke; they were scored each time but the result was not kept.
- **Crovious hidden:** the nest, Warm-up's plain tone and the synth work without him.
- **Checked:** one test of the list, with a voice taken away and one saved again before it is scored; one that clicks through the nest with him and without him.
- **Not tested:** with real recordings.

### A synth, and Crovious sings
- **Why:** planned in 6c.3; the owner chose his smooth voice with a caw in between.
- **What:** a synth of eight voices in the audio engine (`dsp/synth.rs`): keys, organ, strings and Crovious, with tone, attack, release and echo. It replaces the single struck note used until now. Its small window opens from the menu and from Warm-up. Hum up to 30 seconds and the tune is played back on the keys.
- **Warm-up:** in Do re mi he sings the phrase, caws, and then it is your turn. "Crovious sings" off, or hiding him, gives the plain tone.
- **Why his voice is made of filters:** the first sample added up to sixty waves for each note. A saw wave through three filters sounds alike for a fraction of the work, and it takes no memory while playing.
- **Knobs do not change exercises:** guide notes and the clicks for the headphone delay always use plain settings.
- **Checked:** every sound within 0.15 of a semitone at three heights, and silent again afterwards; more keys than voices; a tune sung by the synth is written down as its notes; mouse, computer keys, and losing the keyboard while holding a key. 130 core and 57 app tests.
- **Not tested:** by ear, a real hummed voice, and how quickly a key is heard on real devices.
- **Known limits:** the same note hummed twice needs a short gap. The letters on the keys are those of an English keyboard.

### Delete a profile
- **Why:** asked for by the owner.
- **What:** Settings, Profile, Delete lists the others by name; one more click deletes, as with playlists. The folder goes to the recycle bin, because recordings cannot be made again.
- **Refused:** the profile in use, and the first one, whose folder holds the others.
- **Checked:** a test of the folders, a test that clicks through Settings, and once with the real recycle bin.
- **Not done:** the first profile cannot be deleted at all.

### Real parts, a pocket player, covers of different sizes
- **Why:** the owner tried the copy. The knobs, the volume and the arm looked fake; text in the bar below sat badly; the label turned faster than the record; the dividers were flat; covers of different sizes were missed; Learn seemed gone.
- **What:** 15 parts modelled and rendered in Blender (`tools/render_parts.py`), coloured by theme in `parts.rs`. The volume is a bright metal knob everywhere. The bar below is a lit display with dot letters (DotGothic16). Rows mix large covers with pairs of small ones; artists are cloth spines; the shelf is walnut.
- **Why the record looked wrong:** only the label turned. The vinyl was a still picture, and the 60 dots on its rim passed at a rate that made them seem to stand. Marks on the vinyl now turn with the label, and the dots are gone.
- **Why Learn seemed gone:** it remembered the last exercise, so after Recall it opened on the blanks. It now always opens on singing, and Recall is a key below.
- **Added from the first form:** Build up. A loop or line starts at 60% and gets 5% faster each time round. The album of the song is listed below the queue.
- **Wrong on the way:** colouring a picture brighter than white made amber turn yellow; now all three channels are changed by the same amount. Cream's bar was too dark to read; the metal was made paler.
- **Checked:** 56 app tests, five of them new; pictures in Black, Dusk, Cream and Tokyo night. The program grew by about 2 MB.
- **Not tested:** how it moves in a real window, high scaling, processor use with the new pictures.

### Crovious's voice is chosen
- **Decided by the owner:** he sings smoothly, with a caw in between. Also wanted: deleting a profile.
- **Next:** the owner tries the new copy first; the rest of Phase 6c comes after that.

### Half and double loops
- **Why:** the owner asked for a little more control in the Player.
- **What:** Half and Double beside shuffle and repeat change where a loop ends. They stay off when it would pass the end of the song or be too short to hear.
- **Checked:** a test, and a picture. Also repaired: a test that moved in a song before that had finished opening, and so failed on a busy computer.

### Profiles, and pins on the shelf
- **Why:** the owner wants several people to use one Corvio, each with a round picture, own preferences and pinned albums and songs.
- **What:** Settings begins with Profile: the people as round pictures, name, picture, Add profile. Another person's picture closes Corvio and opens it for them. Everything is theirs alone: settings, pins, lyrics, progress, playlists, recordings. Someone new finds the same music folders and nothing else; the copy is packed again, so nothing of the first person can be read out of the file. **Pin** is in the menu of songs and albums and puts them first on the shelf.
- **How:** each person has a folder. The first person's is the main folder, as before, so nothing was moved. Corvio starts anew instead of changing everything while it runs, so nothing of one person can stay behind for the next.
- **Not a login:** there is no password and no account, and nothing is sent anywhere. Whoever uses this Windows account can open every profile. Deleting a profile is not built; its folder is in `People`.
- **Checked:** tests for the folders, the picture, the pins and the handing over; and the real program on a desktop nobody sees: it closed, came back as the second person and opened their library. On this computer the security software holds a program it has not seen before for about 25 seconds, the older build too, so a first switch can be slow. The window is hidden at once.
- **Not tested:** switching while a recording is being saved.
- **Found on the way:** the menu of a cover on the front page closed when the mouse moved into it, so nothing in it could be used. Fixed.

### Three samples of Crovious's voice
- **Why:** he is to sing the notes in Warm-up, but only if a caw in tune sounds good. The owner judges that first.
- **What:** `tools/caw.py` makes do to sol in two octave ranges, in three ways: soft, crow and rough. It is calculated; no recording of a bird is used.
- **Checked:** a held note is 220.2 Hz where 220.0 was asked for. **Not done:** nobody has listened to them yet, and nothing in Corvio uses them.

### Where to read about a song
- **Why:** the owner wants to get from the lyrics to their meaning, context and inspiration.
- **What:** About, beside Sync. It opens Genius, Wikipedia, a search for interviews, or MusicBrainz in the browser, with artist and title filled in. Corvio itself fetches and shows nothing, since what others wrote about songs is protected.
- **Checked:** a test of how names become an address; a picture. **Not tested:** the four pages were not opened.

### What helps people learn a song, and the singer who leaves
- **Why:** the owner asked what would really help in Learn.
- **What:** the findings are in [DESIGN.md](DESIGN.md), section 6; most were already built. New: **New lines only**, beside Singer in Karaoke once a line is learned. The singer is silent in lines passed in both Timing and Tune, and sings the rest.
- **Honest about it:** less help over time is supported for movement and mostly for speech. No study was found for singing.
- **Checked:** a test with the demo song. **Not tested:** by ear.

### Do re mi in Warm-up
- **Why:** the owner asked for guided solfege within the singer's range.
- **What:** four exercises: do to sol, the whole scale, skips, and one where only do is given. A phrase is heard first and then sung back; the name of the note is shown large and under the notes. What lies above the singer's highest note is left out.
- **Checked:** a test that nothing sounds while you sing, and that small voices are asked for nothing too high; pictures with a made-up voice.
- **Not tested:** by ear, and with a real microphone. A teacher has not looked at the exercises.

### Settings on one page, with a search
- **Why:** the owner asked for every section to be gone over, and said the theme choices looked like generated polygon art.
- **What:** all settings on one page in ten parts, an index at the left and a search. A choice of theme is a small piece of the app itself, drawn with that theme's own colours, keys and knob. Every row has the same shape.
- **Checked:** a test that finds settings by name and by part; pictures of three parts and in Dusk.
- **Not tested:** a screen reader; every control by hand.

### A calmer front page, with a shelf for Crovious
- **Why:** the owner liked the wall of covers but found it cluttered, and wanted Crovious to have a place that means something.
- **What:** whole covers in straight rows that fill the width, with a narrow divider for each artist. Filters are behind a key. Above them a shelf: the last songs, Crovious, a song he picks from those not played lately, and his nest. Each egg is a line that was missed; click one to practise it.
- **Checked:** two new tests; pictures in Black and Dusk, and at 820 wide.
- **Not built yet:** best recordings in the nest. **Not tested:** a very large library.

### A record with grooves, an edge and a paper label
- **Why:** the old one was flat rings. The owner asked for real material, texture and edge.
- **What:** the grooves are drawn once for each song from its loudness: loud parts catch more light, as on a real record. The light stays where it is while the record turns. A raised rim, a dead groove, a paper label with title and artist, and a metal pin. The picture is kept, so turning costs no more than before.
- **Checked:** a test that a loud part is lighter; pictures in Black and Dusk at two sizes.
- **Not tested:** 150% and 200% scaling.

### Slimmer bars, larger main keys, a roller for the volume
- **Why:** the owner wanted the open screen and the three play keys larger, the rest slimmer, and a volume control like no other.
- **What:** the open screen is a raised tab. Previous, play and next are round. The volume is a ribbed wheel lying in a slot, to drag or to turn with the wheel of the mouse. The small bar opens with a small arrow or M. Messages are in the bar at the top; the box that floated over the screen took clicks meant for what lay under it.
- **Also:** a review found that Sync could move the wrong line when a song changed in the middle of a drag, and that Recall stopped at lines without words. Both fixed.
- **Checked:** 45 tests of the app and 125 of the core; pictures of every screen, the Sync window and the small bar.
- **Not tested:** the small bar in a real window.

### Crovious may leave the front page, and gets work to do
- **Why:** he was only there to look at and to joke. The owner wants him to be of use.
- **What:** a plan, no code. He becomes a bandmate: a nest with missed lines and best recordings, a voice that sings the note first in Warm-up, a small synth he plays, and phrases traded over a song. The rule that he appears on the front page only now allows Warm-up and the synth as well. He does not interrupt or give advice.
- **Not done:** nothing is built. Whether a caw sounds good in tune is not known yet; a sample comes first.

## 26 December 2026

### The band gets an app of its own, and a pack of effects to try
- **Why:** playing alone and rehearsing together are different jobs, and Corvio is full already. The owner also pointed to PixelFX, a pack of pixel effects.
- **What:** `docs/BAND.md` holds the basics: first version, rooms, parts, what is shared, what exists, risks and questions. Phase 7 now comes after 1.0. PixelFX is in Phase 6c as something to try in the scenes behind the notes; its licence is MIT and it can write picture strips, so no JavaScript is needed in Corvio.
- **Not done:** the other band apps were only read about, not tried. No effect has been tried in Corvio.

### Recall goes on by itself, without the lyrics beside it
- **Why:** the other lines could be read in the list at the left, which defeats the exercise. It also stayed on one line through three rounds.
- **What:** the list is gone in Recall. A row of lamps, one for each line, shows how far you are and takes you to any line. A filled line plays while the next one is asked at once. Lines with a mistake come again; when all are right, the song starts over with more hidden: gaps, second half, whole line. The line before is shown small, except when it is the same as the one being asked.
- **Removed:** Auto-next in Recall; it always goes on.

### Words get the time they need, and one window to sync them
- **Why:** in a loud song the last words of a line could be pushed into a tenth of a second, so their blocks and names lay on top of each other. Correcting times was spread over a menu, with steps of 0.25 s.
- **What:** words closer together than 0.12 s for each syllable are spread over the time there is, and marked as not certain. Learn's board ends where the line's last word ends, not at the next line. Sync, a key wherever lyrics are, shows the voice under a needle with the words on it: push them by hand, or with Earlier and Later (0.05 s); all lines, from here on, or one. It also has matching, tapping, Undo and the headphone delay.
- **Fixed:** moving lyrics moved where words start but not where they end.
- **Result on the 79 test songs:** mean error of guessed words 0.27 to 0.26 s, within 0.3 s 79% to 80%. The words that are sure stay at 92 to 93%. Tried 0.06 to 0.20 s for each syllable; 0.12 was best.
- **Not tested:** by ear.

### Pictures of every step, in the repository

- **What:** `docs/history` shows Corvio from the prototype to today in 15 steps and 55 pictures. `tools/keep.py` adds the next ones; it never writes over an old one.
- **Why:** the owner wants people to see how it grew. Until now pictures were thrown away after a check, and only two were in the repository.
- **How:** collected from the checks made at the time and from older commits. Left out: pictures with real album covers or folder paths, and one with a photograph that is not in the credits.
- **Checked:** every picture looked at; the page and the folder hold the same files.
- **Missing:** the look before 22 December 2026 (the crow was already there in the oldest picture), and small changes between the steps.

### What the critic found on the new screens

A subagent looked at 40 pictures and named 12 faults. What changed:

- **Learn:** one large violet key, "Start line 1", in the middle below the waveform, where Karaoke has its microphone. Timing, Tune and Recall are in the bar above the line; everything else is behind "Options". Knobs instead of sliders. The words of a line show at once, before its notes are worked out.
- **Karaoke:** the round key says "Record" and which voice it replaces. The notes have the whole height, since the line was shown three times.
- **Recordings** in the Library lists the voices that were kept, by song. It said "Empty" although there were some.
- **Warm-up:** the note is named in the octave it is drawn in. During the routine nothing else is on offer, and "Notes hit" is in the display.
- **Crovious** has a place of his own among the covers, another one at each start, and no longer hides their names. He jumps when clicked instead of moving to another cover.
- **Knobs** always have a lamp lit, and Volume is lit from nothing up to where it stands.
- **Dusk:** Learn is violet; it was as pink as Stop.
- **Words:** "Sing it" and "Save subtitles" stand with the text, not among the pages. Review is there once and tells how many are due.
- At 820 wide the filters no longer cover the Library, and nothing is cut off in Warm-up and Learn.

**Not changed:** the large Learn key in Player stays beside the one in the top bar, because it was asked for.

**Checked:** pictures of all screens in Black and Dusk, at 1200 and 820 wide; app tests.

**Left:** at 820 wide the last lyric line in Player is cut in half.

### Tests of the app are ready sooner

**What:** while developing, the interface is compiled with less optimisation and only line numbers for debugging. The core keeps the full level, since sound needs it.

**Why:** a change to one screen took 4 to 10 minutes to try on a busy computer.

**Failed once:** after all 40 tests had passed, the test program did not end. Its threads kept running inside Windows and even a forced stop did not remove it. Seven more runs of single tests ended normally, the new code for a second start among them. The cause is not known; Corvio itself has not done this.

### Starting Corvio again brings it forward

**What:** a second start shows the window that is already open, opens the song it was given there, and ends. A copy with its own `CorvioData` folder still runs beside it.

**Why:** Phase 6b.6. A slow start made people click again, and then several copies opened and shared one library.

**How:** `one.rs`. The first copy holds a named Windows event for its data folder and a thread sleeps until somebody rings it. Windows removes the event with the program, so a crash leaves nothing behind. No new package, no network port.

**Checked:** a test with two folders: a start before the first one listens is not lost, and the song arrives with its full path. In a real window on a hidden desktop: the minimised window came back and opened the song, and the second program ended, twice out of twice.

### Settings: theme pictures, switches and rows of lamps

**What:** each theme is shown as a small picture of itself. On and off are switches that slide over, numbers are rows of lamps to drag along.

**Why:** Phase 6b.5.

**Checked:** pictures in Black and Dusk, app tests.

### Words: singing words, and review beside them

**What:** Words has a page with 52 words singers meet, from "Chest voice" to "Coda". A click turns a card over to its meaning; the plus adds it to Review. "Add all" adds the rest. The page opens by itself when no song is open. Review tells how many cards are due.

**Why:** Phase 6b.5. Words was empty without a song, and nobody could see what Review was for.

**How:** `app/vocabulary.rs` and `assets/words.txt`, one line per word, so that anybody can add some. The meanings were written for Corvio.

**Checked:** a test that adds all words and finds them in Review; pictures.

### Warm-up: a routine to follow

**What:** at the right, eight exercises of about six minutes together. "Start routine" goes through them; a click on one starts there. It shows what to sing on and how, counts breaths with lamps, plays the notes and draws them with your voice. "Read more" links to seven pages of voice clinics and music schools. The buttons are larger.

**Why:** Phase 6b.5.

**How:** the exercises are in `practice/routine.rs`, their sources in docs/DESIGN.md, section 10. They begin a little above the lowest note found by "Find range" and never go above the highest. Without a microphone the routine still runs.

**Checked:** tests that the whole takes 5.5 to 6.3 minutes and stays within large and small voices. Pictures of the breath and of the falling notes.

**Not tested:** by a singer or a teacher. By ear.

### Karaoke is a screen of its own

**What:** the cover, title, time and three knobs (speed, key, volume) stand at the left and the lyrics fill the rest. The line being sung fills word by word, the next ones wait below it, and lamps count down to the next word after a pause. "Notes" swaps the words for the melody, with the lyrics at the right.

One large microphone button records from where the song is, not from the beginning. A click in the waveform goes there at any time: while recording, what was sung is kept and recording goes on from there. Space plays and pauses, R records. Going to Karaoke no longer stops the song.

**Why:** Phase 6b.4. Karaoke looked the same as Player, and the waveform did nothing while recording.

**How:** `app/along.rs`. Recording from the middle uses what "From line N" did, which this replaces.

**Checked:** pictures of the words, a recording, a take and the notes, at 1200 and 820 wide, in Black and Dusk, with a made-up voice. App tests (38). The test of the queue ran out of time twice while other programs used the whole processor and passed alone, so it now waits longer.

**Not tested:** by ear, with a real microphone. The click into the waveform during a recording has no test yet.

### Player is a deck

**What:** a record that turns by hand, with an arm that shows how far the song has come and can be moved to go elsewhere. A click on the record plays or pauses. Beside it a lit display with the cover, time, sound and lyrics, and the queue. Below: play buttons, cue points, loop, ten faders, three knobs, level lamps for left and right, and Learn at the bottom right.

The buttons 1 to 8, A and B now say what they do. "Cue 1" keeps the present moment and then shows its time; a click goes back to it. "Loop in" and "Loop out" are the ends of a part that repeats.

**Why:** Phase 6b.3. Nobody could tell what 1 to 8, A and B were for, and Player had little to offer.

**How:** `app/deck.rs`, with knobs, faders and displays from `hud.rs`: drag, wheel, arrow keys, Shift for small steps, double-click to reset. The part of the waveform that was played now has the colour of the song in Black too.

**Checked:** pictures at 820, 1200 and 1600 wide in Black and Dusk. App tests (38).

**Not tested:** turning the knobs and the arm by a real hand. Player now draws as often as Karaoke, since the record turns; what that costs has not been measured.

### Library as the front page, one top bar, Back, a small bar

**What:** Corvio opens on a wall of covers in different sizes. Each artist with several albums has a coloured block before them; the rest stand under "More". The wall can be grouped by artist, genre or decade, and a panel at the right filters by genre, decade and format. Covers lean towards the mouse. Crovious sits on their edges and hops when clicked or when his cover goes out of sight.

The top bar is flat, with lines between the names. Learn is larger and has its own colour, Karaoke has a microphone. Start is gone, and so are the second set of Listen, Karaoke and Learn buttons below. Recordings are a view of the library, Review is a page of Words, and the File and Lyrics menus are behind one sign at the left.

"Back to Karaoke" (or Learn) appears after leaving for another screen, with the place in the song. It goes on recording from there if a recording was going on. The sign beside Settings turns the window into a bar 46 high that stays on top. A click on the header picture goes from bars to wave to record and round again, never to nothing.

**Why:** Phase 6b.1 and 6b.2, asked for after trying the build.

**How:** `hud.rs` holds the shared parts, `app/shell.rs` the bar and the way back, `app/wall.rs` the wall. The tiles are laid out once for each width and choice of songs, not in every frame, and only those in sight are drawn. Covers are kept at 256 pixels instead of 200 (at most 240 of them, 63 MB of graphics memory instead of 38). Songs without an album get a cover for each artist, or they would be missing.

**Checked:** pictures in Black and Dusk with 34 made-up songs. Tests: the wall has no holes at 2 to 8 columns, and leaving Karaoke for the warm-up and coming back returns to the same second. Core tests (120), app tests (38).

**Not tested:** the small bar in a real window. A very large library. Going on with a recording after Back, by ear.

### Genre and year from the files

**What:** the library knows each song's genre and year. Every file is read once more after this update to fill them in.

**Why:** the filters and groups of the new front page need them.

**How:** the first of several genres counts, and the numbers old MP3 files hold ("17") become names ("Rock"). The first release counts before the date of a later edition.

**Checked:** a test with written-out examples; 34 made-up FLAC and MP3 files.

## 24 December 2026

### M4A files start on time

**What:** the silence that AAC encoders add at both ends of an M4A file is left out, as it is for MP3. Lyrics saved for such a song move along, once.

**Why:** Phase 5.1. The file was 1024 samples (23 ms) late, and albums had small gaps.

**How:** the amount is noted in the file, either in its edit list or in the note iTunes writes. Symphonia reads neither, so `audio/mp4.rs` does. More than 0.2 s is taken for somebody's edit and left alone, as is a list that joins several pieces.

**Checked:** two files made with FFmpeg, one with the description at the end and one at the start: 132,300 samples as in the original, and a click where it was, to the sample. Tests for both notes, for damaged files, and for what is left alone. Core tests (119), app tests (37).

**Not tested:** a file bought from iTunes; its note was only tried with a made-up file. HE-AAC. A real album by ear.

### Words: how they are said

**What:** on the Words screen, Japanese kana and Korean are also written in Latin letters, under the line and for the chosen word. With a Wiktionary dictionary loaded, the chosen word shows its phonetic spelling. Japanese letters now stand level with Latin ones.

**Why:** to sing in a language whose letters you cannot read.

**How:** by rule (`lyrics/roman.rs`), close to what is sung: Korean consonants change as they do in speech ("dongnimmun", "gachi"). No AI and no download. The phonetic spelling comes from the same file as the meanings. The Japanese font is a collection file, which the code that centres letters could not read.

**Limits:** Kanji and Chinese stay as they are, as they need a dictionary of readings. The Japanese particle "ha" is written "ha", though it is said "wa".

**Checked:** 25 examples of words and phrases, the dictionary file, and the screen. Core tests (117), app tests (37), a picture in Black.

**Not tested:** by someone who speaks Japanese or Korean; a whole Wiktionary file.

### More lyrics sources: none added

**Decision:** LRCLIB stays the only online source, beside the lyrics in the song file, files next to it and those of foobar2000.

**Why:** a source was to be added only after checking its terms. A search found no other whose terms clearly allow a free program to use it. Musixmatch sells full and timed lyrics under a licence, and the free programs for it go around that. The programs that use NetEase and Deezer do so without an official way in; no terms that allow it were found. lyrics.ovh: no terms found.

**Not done:** the services were not asked, and their own pages of terms were not read one by one. Sending lyrics you timed yourself to LRCLIB is possible (its interface has a way to publish) and would help everyone; it is on the list.

### Dub: correct a syllable count by hand

**What:** the count beside each line is a key. It opens the words of the line, yours and the song's, each with its number of syllables. A click gives a word one more, a right click one less. The words are timed by the corrected numbers.

**Why:** the count is a guess from the spelling, and singers stretch or swallow syllables ("fire", "every").

**How:** a correction belongs to the word, not the line. It is kept per language, so it holds in every song and stays when the lyrics change. Set back to the guess, it is forgotten.

**Checked:** tests for counting, timing, saving, and the keys on the screen. Pictures in Black and Dusk.

**Failed on the way:** a test expected "fire" to be guessed as two; it is guessed as one.

**Not tested:** right click on the screen; languages other than English.

### Recordings: safe when saving fails, and never twice

**What was possible, and now is not:**
- With a library that could not be opened, Corvio could not be closed at all. It now closes when there is nothing to lose, and asks otherwise. "Saving" offers a way out after 5 seconds.
- A voice whose saving had failed, and which was then deleted or retaken, was never written. It now goes to the disk and is listed under Removed.
- A crash just after saving brought the same recording back a second time. The file written while singing now has the same name as the voice, so one is known to be the other.
- If the kept voices came late, they took the place of what had just been recorded. They now go beside it, or under Removed when they do not fit.
- A song that got no number in the library is tried again, and the next song does not start by itself while there are voices that cannot be saved.
- A try that is not kept is deleted before Corvio closes. If the sound output hangs, the recording is judged by its own length.

**On the screen:** what Record replaces stands beside it. `Removed (1)` shows how many there are, and one changed by a retake is called "Voice 1 before line 3". Play stays in a small window when the voices are open. Only whole rows are shown.

**Left as it is:** every retake writes the whole voice again, about 11 MB a minute, and the old one is kept for 7 days. Deleting older ones sooner would save room at the cost of recordings.

**Checked:** core tests (115) and app tests (36), with new ones for a voice deleted while saving fails, a file left beside its saved voice, and closing without a library. Pictures in both themes and sizes.

**Not tested:** two Corvios at once, the keys of the closing question, a sound output that hangs.

### Hear the voices you have while recording a further one

**What:** while a voice is recorded, the others sound along with the song: all of them for a further voice, all but the one shown when that one or a line of it is sung again. Muted ones stay silent, and each keeps its volume. The song is turned down to the level it has in the mix.

**Why:** a second voice is sung to the first one, not to the song alone.

**How:** the voices are mixed beside the window and played by the engine on its own track, tied to the song's position. Stretching moves the song about by some milliseconds; the voices follow by going up to 0.2% faster or slower, which is not heard, and jump only when more than 30 ms off. They fade in and out in 8 ms. Nothing is locked, allocated or freed on the audio thread.

**Checked:** a test compares voices and song at speeds 0.5, 1 and 1.25 and after a jump: within 32 ms. Core tests (115), app tests (34).

**Not tested:** by ear. Without headphones the microphone records the other voices too.

### Put removed voices back; more room for the notes in a small window

**What:**
- The Take panel has a `Removed` key when voices of the song were taken away in the last 7 days: deleted, recorded over or changed by a retake. Each has a `Restore` key. One at another speed or key takes the place of the voices there, which then stand under Removed themselves.
- A recording cut off by a crash that was at another speed or key than the kept voices is listed there too. Before, nothing told of it.
- In a window less than 640 points high, the voice rows are behind the `Voices` key in both themes and take the place of the other keys. The Words panel goes when the notes would get less than 100 points; the words are on the notes as well. "Voice delay" stays in one piece.
- `Undo record` no longer brings back a voice at another speed or key among others that do not fit it.

**Why:** a replaced voice could not be reached once its song was closed, though its file was still kept. In a small window the rows left the notes 70 points.

**Checked:** core tests (114) and app tests (34): a voice deleted in one run comes back in the next through the keys; a cut-off one at another speed is listed. Pictures in Black and Dusk, normal and small.

**Failed on the way:** in Dusk the opened rows first pushed the notes out of a small window, and the song's key was drawn over the panel's title.

**Not tested:** restoring one at another speed on the screen; the list with many entries.

### Recordings survive a crash and a minimised window

**What:** the microphone is now taken in by a thread of its own (`audio/tape.rs`), which also writes the recording to a `.cut` file in the Voices folder about four times a second. When the finished voice is saved, that file is deleted. One that is still there when the song is opened was cut off by a crash: it comes back as a voice named "Cut off".

**Why:** until now a crash lost the whole recording. And the window took in the microphone, from a buffer of 60 seconds, so a longer recording with the window minimised could lose its end.

**Checked:** core tests (114) and app tests (34), with new ones for the thread, the file and finding it again. The real program on a hidden desktop, with a sound file as the microphone: ended without warning 10 s into a recording and started again, 9.9 s came back; minimised for 90 s while recording, all 93 s were kept.

**Failed on the way:** a test could not open a file it had just written, as another program held it for a moment (probably the virus scanner; not confirmed). Opening, renaming and deleting are now tried for half a second.

**Not tested:** a real microphone, a power cut, a full disk. A recording at another speed or key than the kept voices of the song stays in its file until those are gone, and nothing on the screen says so yet.

### Recordings: more ways to lose one, closed

**What was possible, and now is not:**
- Closing Corvio after a failed write lost the recording. Corvio now tries once more and, if it fails, stays open and asks. "Not saved" stands in the Take panel, with the reason, as long as it is true.
- Another song opening while you sang threw the recording away as too short. It is now kept up to where it had come. Record waits while a song is being opened.
- A song removed from the library left its recordings without an owner, and its number could go to another song. Removing now forgets the lyrics, notes, scores and own words, but the number stays taken. If the song comes back, so do its recordings.
- If the library could not be opened, recordings were silently not saved. It is now tried every 5 seconds.
- Record, pressed before the kept voices had been read, replaced one that had never been on the screen. It now adds a voice.
- With two Corvios open, a voice deleted in one came back through the other.

**Why:** a review that walked through every order of events.

**Checked:** by tests: a blocked folder is reported and saved later; voices of a removed song come back; deleting from two sides.

The real program was closed on a hidden desktop: with nothing recorded it ends; in the middle of a recording it ends and the 6.1 s are on the disk; with the folder blocked it stays open.

**Not tested:** the keys of the question on closing; another song opening while recording. A crash while singing still loses that recording. When the window is minimised for more than a minute while recording, the end may be missing: the microphone is read by the window.

### Karaoke: recordings are kept

**What:** the voices of a song are there again when it is opened in Karaoke, with their names, volumes and delays. They are saved as soon as you stop singing, and when another song begins or Corvio is closed, also in the middle of a recording. They are in the folder `Voices` beside the library.

**Why:** recordings were lost with the next song, which the queue could begin by itself.

**How:** a thread of its own writes each recording to a new file, under another name until it is complete and on the disk, and only then notes it in the library. A file is never written over: singing a line again makes a new one. What was taken away stays on the disk for 7 days. If writing fails, the recording stays in memory, Corvio says so and tries again every 5 seconds. A file that cannot be read keeps its place in the library. The sound is stored as 32-bit float, about 11 MB a minute. Voices are read only when Karaoke is opened, so listening costs nothing.

**Checked:** saving, deleting, renaming, closing and opening again on the screen; files that are cut short or not Corvio's; voices of a deleted song do not go to the next one.

**Not tested:** a full disk, a crash while writing, and long recordings. What is being sung is lost if Corvio crashes. There is no screen yet to bring back a voice deleted before the last start.

### Karaoke: sing on from a line, and undo further back

**What:**
- "From line 3" now keeps what you sang before that line, and replaces the rest up to where you stop. Before, it replaced the whole recording by a part.
- "Add voice" begins at the chosen line, and says so on the key.
- The last three recordings taken away can be brought back, and "Redo record" returns the newer one.
- While recording, the notes, the key and the sound delay follow the speed and key that are heard. With a further voice they could be those set for the song, which showed the wrong notes.

**Why:** found by a review of the several voices.

**Checked:** a recording that grows at both ends, undo and redo in tests, and three recordings in both themes. A further voice in another key than the song's was not tried on the screen.

### Player: the end of a song is counted, not guessed

**What:** the engine counts the songs that came to their own end. Only that starts the next song.

**Why:** the repair before this one judged by the position and the time since the last hand-over. Playing only the last line of a song could then skip to the next song, and a song opened paused could be skipped.

**Checked:** the queue tests five times in a row. Playing a last line on its own was not tried in a test.

### Karaoke: several voices of yours together

**What:** "Add voice" in the Take panel records a further voice, up to eight. With two or more there is a row for each: a name you can change, its score, Mute, volume and Delete. All are heard together over the backing and saved as one WAV. The voice chosen by its number is the one whose line, score and delay are shown. In Dusk the rows are behind "Voices".

Record sings the chosen voice again. The old one is only replaced once the new one is long enough to keep, and "Undo record" brings it back; "Undo delete" does the same for a deleted one.

**Why:** Phase 6, dubbing with several voices, and harmonies with yourself.

**How:** the backing at the speed and key of the recording is slow to make, so it is made once and kept. A new volume only adds the voices up again, on a thread of its own, one mix at a time. The audio thread was not changed. Voices heard together share the first one's speed and key. A mix that is too loud is turned down as a whole; before, its peaks were cut off.

**Checked:** voices that begin at different places are heard where they were sung, to within 3 samples at half speed; muting; adding, replacing, deleting and undoing; a voice deleted while listening keeps the place in the song; three voices recorded one after another with the made-up voice, in both themes.

**Known:** the voices are gone when another song is opened or Corvio is closed; that comes next. The earlier voices are not heard while recording.

**Not tested:** by ear, and with a real microphone.

### Dub: no word of yours is hidden or lost

**What:** words whose line is gone from the lyrics are listed under "Other lines" and can be edited. They are never put on an instrumental line. If saving fails, Corvio says so and tries again; if the saved words cannot be read, they are not written over. Without a library, replacing the lyrics no longer empties them.

Scales allow for a singer who follows the tone a little late, and for the 0.05 s the pitch finder lags. The word keys in Recall are centred.

**Why:** a second review found that the last repair kept such words but showed them nowhere.

**Checked:** by tests for moved lines and late singers, on the screen with a line that is gone, and with pictures of Recall in both themes. Failing to save or read was not tried out.

### Player: the queue could stop between songs

**What:** the next song now always starts. Before, playback could end for good when a song was over before the next one had been read, as with very short songs, a slow disk or a busy computer.

**Why:** a test of the queue failed twice. It looked like a slow computer, but it was right. There were two causes. The next song was handed to an engine that had already stopped, and nothing started it. And the engine told that a song had ended a moment before it told that it was not playing any more, which cancelled the wait for the next song.

**Checked:** a new test plays twelve songs of a quarter second and one long one. It stopped at song 1 and at song 9 before the change, and got through six times out of six after it. The whole suite passed four times in a row.

**Not tested:** by ear, on a real sound device.

### Recall, Warm-up and Dub: faults found by a review

**What was wrong, and now is not:**
- Dub: shorter lyrics cut your lines off, and added lines moved them to the wrong place. Your words now follow their lines; one whose line is gone goes to the next free place.
- Recall: Space after the last word started practice with the microphone. It now plays or stops the line, and is ignored just after the last word.
- Recall: a clicked word had to be only nearly right, and "where" passed for "there". Clicks must be exact, and a typed slip that is another word of the song is wrong. Words are judged at Space or Enter, not while typing.
- Recall: a repeated line could be read elsewhere in the list.
- Warm-up: the microphone stayed on when a shortcut led to another screen. One single note was saved as a whole range. A correction by hand was undone during a search. Mains hum could count as the lowest note. A song playing could be measured instead of you.
- Scales: touching a note for an instant was a hit, and the last note never counted. Now 40% of its length must be on pitch.
- The word box is as wide as it should be, and Auto-next is in the title bar in both themes.

**Why:** a second reader went through the code of the three new screens looking for faults.

**Checked:** tests for moved lines, near words, brief hits, hum, a known key, and Space after the last word; pictures in Black and Dusk.

**Not tested:** switching the microphone off through the shortcuts, and anything with a real voice.

### Tests: two clocks that ran apart

**What:** the windowless test tool now waits on the real clock and on egui's. `tools/tour.py` says so when a theme's run fails.

**Why:** the sorting test failed in 7 of 12 runs of the whole suite, but never alone. egui's clock moves 1/60 s per frame; on a busy computer fewer frames fit in the wait, so two single clicks counted as a double-click and opened the song. The app itself was right.

**Checked:** the whole suite eight times in a row without a failure.

**Not explained:** one run of the picture tool made no Black pictures and said nothing. It has not happened again; next time it will show an error.

### Dub: your own words to the song

**What:** the Words screen has a switch, Lyrics or Dub. Dub has a line to write in below each line of the song, with your syllables next to the song's: green when they match. Enter plays the line and goes to the next. "Sing it" opens Karaoke with your words and the singer turned off, if the song allows it; Dub in the Melody bar switches between the two texts. "Save subtitles" writes an SRT file next to the recordings.

**Why:** Phase 6, and the wish for a dubbing section.

**How the times are found:** every word of the song is cut into its syllables, and your syllables take those times one by one. With more or fewer, they are spread over the same stretch. Lines you leave empty keep the song's words.

**Checked:** times, pauses and subtitles by tests; writing, keeping and singing a line on the screen. The song's lyrics and files are not changed: your words are kept in Corvio's own library.

**Known:** syllables are counted from the spelling, by rules for English, French, German and Spanish and a rough guess elsewhere, and cannot be corrected by hand yet. If a song's lyrics are replaced by others with different lines, your words stay at their line numbers.

**Not tested:** the subtitle file in a video editor.

### Warm-up: your range, a key that fits, and scales

**What:** a screen opened from Start and from Karaoke. "Find range" listens: a note held for 0.8 s counts, a squeak or a slide does not. It shows how far a held note wanders in cents. Lowest and highest can be heard, corrected by hand and cleared. "Scales" plays five notes up and down, starting a semitone higher each time, within the range, and counts the notes you hit. When the range is known and another key would suit it better, Karaoke shows "Fits -2" beside Key; a click takes that key.

**Why:** Phase 6. A song in the wrong key is the usual reason that a line cannot be sung.

**How the key is found:** the share of the singing time inside the range, in the singer's best octave. Each semitone away from the original costs 1%, so a song that nearly fits stays as it is.

**Checked:** made-up voices with a slide, a squeak and a wobble; keys for ranges that need moving up, down and by an octave; the key offered and taken on the screen.

**Not tested:** with a real voice. The scales are heard through the speakers, so without headphones the microphone hears them too and may count them as yours. One range for everyone who uses the computer.

### Recall: fill in the hidden words

**What:** a third exercise in Learn. Words of the line are hidden: every third one, then the second half, then the whole line. Type the next word or click it among a few others; the line is played when it is complete. A line done without help or mistakes goes on to the harder kind, and after the whole line its Recall lamp lights. "Show word" gives one away. The lyrics list hides the line you are on. Capitals, accents and punctuation do not matter, and one slip in a word of five letters or more is forgiven.

**Why:** Phase 6, learning the words. It needs no microphone, and works for lyrics without times.

**Checked:** hiding, comparing and choosing words by tests, and one line filled in by clicks on the screen. Typing on the screen only by the same code, not by a test. The other lamps and a line's review dates do not change.

**Not done:** pronunciation. Languages written without spaces count as one word a line.

### A start screen, and a play strip on every screen

**What:** Start is a screen of its own. Choose where songs open (Player, Karaoke or Learn), then a file, a recent song or an album by its cover. Screens without a player have one row at the bottom to play, move and turn up the song. Learn gives the board the space its settings took, with words as large as fit. The Player has larger lyrics with the current line in colour, and the bars beside the buttons. The equaliser has a scale, values and four curves, and goes grey when off. The song list shows covers and marks the song that plays. Small windows show more of the notes.

**Why:** "Start window" was open in Phase 4.2, and two rounds of review of every screen in Black and Dusk by a second agent. It found lyrics you could not play while editing, settings larger than the exercise, and empty space.

**Fixed on the way:** Recent did not change while the start screen was open.

**Checked:** new tests for the start screen and the second voice; all screens in pictures, also at 820 by 560. `tools/tour.py` takes them all without a window, in under two minutes: in one program for each theme, since starting a program took up to half a minute on this computer.

**Not done:** columns to filter by artist and album; a volume for the guide.

### A second voice in Karaoke, and a voice line that stands out

**What:** the Melody bar has the song's key, Lead, Above and Below, and Guide, which hums the chosen part. The lead stays visible as outlines. The take shows a score for the moves between notes, with a dot at each: green if clean, red if not. Your voice is drawn with a dark rim, ends in a dot at the playhead, and a line from the dot to the note shows how far off it is. Each line gets its score as soon as it is over. While recording, a meter shows that the microphone hears you. The take needs one row instead of two.

**Why:** Phase 6, and a review of pictures of every screen by a second agent, which found the voice line to be the weakest thing on the board, though it is the point of it.

**Result:** the made-up singer from `make_demo.py` gets 87 for the notes and 75 for the moves of the demo's first line.

**Known:** a line's score while recording comes from the live pitch, and the final one from the whole recording, so they may differ a little. The guide has no volume of its own.

**Not tested:** with a real voice, a real microphone, or by ear.

### Harmony, the part without a screen

**What:** the core finds a song's key, writes a second voice about a third above or below the lead that fits the scale and the chord sounding at that moment, and can hum it along with the song. It notices when a singer slips onto the lead, and judges each move between two notes: clean, late, past the note, a slow slide, or never there. **Nothing of this is on the screen yet.**

**Why:** Phase 6.

**Result:** over 30 real songs the song itself plays the notes of these parts at 35% (above) and 43% (below) of its strongest note, plain thirds at 28% and the lead at 88%. Nearly every note of the part above is in the scale found. `harmony_check` repeats this.

**Checked:** made-up singers with known mistakes, chords in all 24 keys, and the hum's pitch and timing at half speed an octave up.

**Known limits:** each moment is judged from 0.74 s of sound, so quick chord changes blur, and chord notes that sound only above 600 Hz are not heard. **Not tested:** whether the keys are right, for which there is no reference, and how the parts sound to a musician.

### Songs open more than twice as fast

**What:** a song is decoded, and listened to for its words, on several cores: at most half of them, 8 at the most. The work is cut into the same pieces on every computer, so the result is too.

**Why:** Phase 5.1 planned to stream songs from disk. Measured first: of the time a 4-minute song took to open, decoding was 0.57 s and listening 0.66 s, each on one core. Learning a song needs all of it anyway, so streaming would only have helped the first second of plain listening.

**Result:** old and new version one after the other on a busy computer, five songs of 2:40 to 4:10: 1.4 to 1.9 s before, 0.6 to 0.9 s now. With the computer idle, 0.3 to 0.46 s now.

**Checked:** 27 files decoded in pieces of 97 packets and in one go: MP3 from 8 to 320 kbit/s, MP2, Ogg, FLAC, ALAC and WAV are the same to the last sample. AAC is too, once its random noise is switched off in the encoder; with it, the noise differs, as it does between any two decoders. Word timing on the 79 songs did not change.

**Not solved:** the whole song is still kept in memory, 21 MB a minute, which is a lot for a recording of an hour.

### Full-screen lyrics

**What:** F11, or the button in the Player, fills the screen with the lyrics; a song without any shows its name. Moving the mouse brings up the waveform and the buttons. Escape or F11 ends it.

**Why:** Phase 5.3.

**Result:** working out a frame takes 0.33 ms. A test goes in and out of full screen.

**Not tested:** a real full screen, or one on a second monitor.

### Lyrics saved by foobar2000

**What:** songs without lyrics of their own also use what foobar2000's lyrics components saved. Those files are only read.

**Why:** Phase 5.3.

**Result:** a test checks that a song never gets another artist's lyrics or those of a longer title. Every file of a real foobar2000 folder is found by its artist and title.

**Not tested:** a foobar2000 kept anywhere but in Program Files is not found.

### No gap between MP3s

**What:** the silence that MP3 and Ogg encoders add at both ends of a song (and note in the file) is left out. Lyrics saved for a song with that silence are moved by the same amount, once.

**Why:** Phase 5.1. The engine already goes from song to song without a gap, but an MP3 brought about 25 ms of silence of its own at the start and up to 25 ms at the end.

**Result:** a tone cut in two, saved as two MP3s and joined again has exactly its old length, and differs from the original at the join as little as anywhere else (0.0077 and 0.0075, at a level of 0.25). Known songs are still recognised: over 24 songs at most 7.5% of the fingerprint changes, 30% is allowed. A test covers moving the saved lyrics, and that a FLAC of the same song is left alone.

**Word timing on the 79 songs:** within 0.3 s as before (78% guessed, 81% every word). Within 0.1 s it is 1 to 4 points lower for French, German and Spanish, and the mean by song goes from 0.29 to 0.31 s. All times are now 25 ms earlier against the reference. Which of the two starts the reference was written for is not known, so nothing was tuned to it; this belongs to 2.3.

**Not solved:** M4A (AAC) still starts 1024 samples late, because Symphonia does not read its delay; MP3s without the note keep their silence.

**Not tested:** a real album by ear.

## 23 December 2026

### Small windows that stick together

**What:** the player, lyrics, queue and equaliser can each have a small window of their own (the button in the panel's title). They snap to each other and to the edges of the screen, roll up with a double-click on the title, change size at the corner, and come back in the same place. Moving the player takes along what is docked to it. Rolled up, it shows the time and the song. Closing a window puts the part back into the Player screen.

**Why:** Phase 4.2, and a small player for Phase 5.3.

**Result:** measured with real windows on a desktop that nobody sees (`tools/hidden_desktop.py`), 4 to 5 seconds at a time on a computer in use. Playing: the main window alone 14% of a core, with all four small windows 22 to 24%. With the main one minimised 19 to 30%, so the runs differ too much to say that minimising saves anything. Paused: 4%, with the small windows 14%.

**Found by the tests, and fixed:** a dragged window stayed a few points behind the mouse.

**Also checked there:** closing a small window as Alt+F4 does puts it away, also while the main window is minimised.

**Not tested:** dragging real windows with a real mouse (Windows does not deliver made-up clicks to the hidden desktop, so dragging, snapping and rolling up are tested inside the program), two screens with different scaling.

### Library: albums, artists, playlists, sorting

**What:** the library shows songs, albums (a wall of covers), artists and playlists. Columns sort with a click. An album or artist has a page of its own with Play and Shuffle. Playlists can be made from anything with a right-click, reordered by dragging, renamed, and read from and written to M3U files. The queue can be kept as a playlist.

**Why:** Phase 5.2.

**How:** tags for the album artist, disc and track number are now read, so albums play in their order. An existing library gets the new columns by itself, and every file is read once more; notes, scores and lyrics are not touched. New files are read several at a time. Covers are read on a thread of their own, only when they come into view.

**Result:** on 79 real songs, the wall takes 0.41 ms a frame and the sorted list 0.65 ms. A test adds a folder, sorts it, makes a playlist, adds to it and reorders it by dragging.

**Not tested:** a library of many thousands of songs, the file windows for import and export (reading and writing M3U itself is tested), files from other players.

### A Player with a queue

**What:** a Player screen with the large cover, lyrics that follow the song (click a line to go there), a queue (double-click, drag to reorder, right-click to remove), shuffle, repeat, next and previous, and the equaliser. A double-click in the library plays that track and then the rest of the list; right-click for "Play next" and "Add to queue". Settings > Playback has fading and equal loudness. Media keys work, and Windows' own controls show the song. N and B go to the next and previous song.

**Why:** Phase 5: a real music player, not only a practice tool.

**How:** a thread of its own (`playing.rs`) opens songs, gets the next one ready early and hands it to the engine, because a minimised window gets no frames. The version without the singer is now worked out while playing instead of being kept as a second copy, so an open song needs half the memory for its sound. The song never changes by itself while someone sings or practises.

**Result:** opening a song takes about 1.4 s for 2:40 of music, but Next is at once, because it is ready. Working out a frame takes 0.4 to 0.5 ms. A test plays real files: it goes on by itself, leaves out a broken file, repeats, goes back, and pauses.

**Found by running the tests four at a time on a busy PC, and fixed:** the music stopped if a song ended before the next was ready, and Pause was ignored while a song was opening.

**Not tested:** real sound by ear, pressing real media keys, playing on while minimised, dragging in the queue. MP3 files still have a short gap from the silence their encoder added.

New package: souvlaki (MIT), for the media keys.

### Separate windows: measured and decided

**What:** a prototype with four windows without borders that move, snap and roll up, and the code for snapping with its tests.

**Why:** 4.1: find out whether separate windows cost too much before moving any screen.

**Result:** real windows, each redrawing by itself. Four with only one moving cost no more than a single one (41 and 57% of a core against 87 and 67% in the same minutes). Redrawing all of them together is too expensive.

**Not covered:** the PC was in use, so the numbers vary a lot. Dragging a window in the prototype was never seen to work in an automatic test; only the snapping rules are tested.

### The engine can go from one song to the next

**What:** the engine takes the next song early and goes on with it at the exact sample where the last one ends, or fades one into the other. It can also play every song equally loud (measured as broadcasters do, brought to -18 LUFS) and has a 10-band equaliser. A play queue with shuffle and repeat, without any screen yet.

**Why:** Phase 5, gapless playing.

**Result:** the test compares 10,000 samples around the change with what they should be. It first found a gap of about 8 ms, because the part that changes speed faded every song in from silence; it now hears the start of the song beforehand. The loudness matches the standard's own test tone within 0.15 dB at three sample rates.

**Not covered:** not heard by ear. MP3 files still carry a little silence at both ends that the program making them added, so those have a short gap. Songs with different sample rates do not fade into each other. Nothing in the app uses this yet.

### The app can be tested without a window

**What:** `look.rs` runs the whole app in memory: it clicks, drags, types, takes pictures and times each frame. A new test opens every screen. Test runs get an empty library of their own.

**Why:** test windows kept opening over the owner's work, and clicks missed when a window was covered.

**Result:** a run takes 3 seconds instead of about 20, and nothing appears on the screen. Working out a frame of the empty library takes 0.42 ms. Uses `egui_kittest` (MIT or Apache), in tests only, so it is not in the program.

**Not covered:** real windows (moving, snapping, minimising), the file dialog, sound.

### Lesson packs planned

**What:** a plan for free courses that anyone can write, for each instrument, shared through a public collection (PLAN.md, design 9).

**Why:** asked for, after seeing a paid service with courses for several instruments.

**Result:** plan only, nothing built. The rules on protected songs are a cautious reading, not legal advice.

### The word finder says when it is not sure
- **What:** every word now has a confidence, and in Learn a word with a doubtful time is drawn hollow. Word times are also a little better.
- **How:** the finder searches three times, each from another guessed singing speed. Where the searches agree the word is nearly always right. For each line it now goes on from the search the others are closest to, instead of one search for the whole song.
- **Result on 79 songs, 18197 words:** within 0.3 s 80% (was 78%), average error 0.25 s (was 0.27 s). The typical error stays 0.07 s. Words all searches agree on: 92% within 0.3 s. Words none agree on: 50%.
- **Failed first:** on the 17-word demo the vote doubled the error. Cutting the 79 songs to 4, 8 and 16 lines showed that it helps only from about 100 words, so shorter songs do without.
- **Also:** when one line is given back to the finder it now learns from the whole song, not from that line alone. `word_check` takes `lines=8` to look at short songs.
- **Tried:** five searches: no better (80%, 0.25 s) and slower, so it stays at three.
- **Not reached:** 85% within 0.3 s, and letting go of held words within 0.10 s (still 0.23 s). Loud English band songs hold most of the error.

### Put words and the headphone delay right by hand
- **What:** in Learn, drag the start or end of a word, or press "Tap words" and hold Space for each word at half speed. Both are saved with the lyrics; "Reset words" gives the line back to the word finder. Settings > Sound > "Tap along to a click" finds the headphone delay. A word sung on several notes is drawn as joined bars, with gaps where the voice pauses.
- **Why:** the rest of 2.1, 2.4 and 2.5. The finder is wrong at times, and Bluetooth delay cannot be measured by the computer.
- **Decided:** the delay is the middle of nine taps, after three to find the beat. Uneven taps change nothing. Lines that were not touched keep their words while the finder works again.
- **Failed first:** Space did nothing if a button still had the focus.
- **Checked:** tests; in the app both edges of words moved and were saved, five words were tapped and saved, and taps on a steady clock gave a delay. 
- **Not tested:** real Bluetooth headphones and a real person's taps.

### Lyrics can say when a word ends
- **What:** a time after a word in the lyrics now ends that word, and is written back. Before, only starts were kept.
- **Also fixed:** saving word times put spaces between words in languages that have none.
- **Checked:** two tests: read and written back unchanged.

### Plan: rooms for a band, phones at the very end
- **What:** the band phase now has rooms where each person picks a part. Harmony gets a voice line over the notes with a score for moving between them. Android and iPhone apps come after everything else, and only the final edition stays for download.
- **Why:** asked for by the owner.
- **Decided:** "no delay" is reached with a shared clock and orders given ahead, not by sending sound. See design 8.

### Play with the song by hand
- **What:** on the Sing screen: drag the note board to move through the song, wheel to zoom, click a note or the new piano keys to hear it, click a word to go there (in Learn, to hear that word alone). Eight pads keep moments (keys 1 to 8, right-click clears; saved per song). A and B loop any part, and their edges can be dragged on the waveform. The header shows bars, a wave, or a record that can be turned by hand; click to change.
- **Why:** asked for: more things to interact with.
- **Decided:** all of it is locked while recording or practising, except hearing notes. The song pauses while held and carries on when let go. Simple themes show the pads with "Singer, key, speed".
- **Checked:** in the app with sent mouse and key events: drag, wheel, pads, A and B with an edge moved, one word in Learn, bars and record, in Black and Dusk.
- **Not tested:** turning the record by hand, the wave picture, and the sound of any of it. Dragging makes no scratching sound; it is silent.

### Measure the loudness of low to high sounds
- **What:** `dsp/spectrum.rs` turns the sound around one moment into bars from 50 Hz to 14 kHz.
- **Why:** for the moving bars in the header. It reads the song in memory on the screen's side, so the audio thread does nothing extra.
- **Checked:** a test with single tones: each lights its own place.

### A note can be struck
- **What:** the engine can sound one note over the song or in silence, like a piano key. It fades by itself.
- **Why:** to hear a note before singing it, by clicking it on the board.
- **Decided:** made from three waves on the audio thread, without memory or locks. It rises over a few milliseconds so it does not click.
- **Checked:** a test: right pitch, fades to nothing, no jump. Not heard on real speakers.

### Choose shortcut keys
- **What:** Settings > Keys lists 20 actions. Click one, press the new key. A key does one thing only, so its old action is left without. New: speed, key, volume, singer, and F1 to F3 for Listen, Karaoke and Learn.
- **Why:** planned in phase 1, and issue #15.
- **Decided:** plain letters do nothing while typing in a text box. Holding a key repeats steps (seek, speed, volume), never starting and stopping.
- **Checked:** a test, and real key presses sent to the app: speed fell to 90%, Space played, F2 opened Karaoke, and "Loop line" was moved from L to K.

### The clock no longer pushes the controls
- **What:** every digit of the running time has the same width, with room for the song's longest time. It also cuts tenths instead of rounding, which used to show "0:60.0" for a moment.
- **Why:** the owner saw Singer, Key and Speed wobble as the time ran, because a 1 is narrower than an 8.
- **Checked:** five screenshots of a playing song compared pixel by pixel: the controls are identical.

### Choose microphone and headphones
- **What:** Settings > Sound lists what is connected, with a level meter to try the microphone. The two delays moved there. Changing headphones keeps the song where it is. A chosen device that is not connected is replaced by the Windows default, and the status bar says so.
- **Why:** Windows often picks the wrong one, such as a webcam's microphone.
- **Decided:** an old microphone is paused, not closed, because closing can freeze on some drivers.
- **Checked:** 74 core and 9 app tests; the page with a stand-in microphone; the messages when nothing can be opened.
- **Not tested:** real devices. None could be opened where this was built, so the list, switching while playing and the "not connected" message still need a person.
- **Phase 3 is complete**, with its check done by the stand-in voice in Timing. Learn was looked at in Black and Dusk.

### Retake one line
- **What:** after a Karaoke take, "Retake line" sings the chosen line again, with the usual run-up, at the take's own speed and key. Only that line is replaced, faded over 30 ms at both ends. "Undo retake" brings the last version back. Stopping early keeps the old line.
- **Why:** one bad line should not cost a whole take.
- **Checked:** a test with a wrong line, a second microphone at another rate and a different start: the line's score rises above 90, everything before it is unchanged and the joins do not click. In the app, line 2 was retaken and undone with the stand-in voice.
- **Not tested:** by ear, and with a real voice. A singer who moves closer to the microphone will sound louder in the new line; levels are not matched.

### Crovious talks to you
- **What:** he says hey, introduces himself, greets people who come back, and chats. Most of his lines are new or rewritten.
- **Why:** the owner found "I'm Crovious." stiff. The old lines were one-liners about himself; now he speaks to the person in front of him.
- **Checked:** his tests, and a look at his box on the start screen.

### Two lamps per line
- **What:** in Learn, each line shows a lamp for Timing and one for Tune, lit when passed at full speed. The panel's title counts them for the song. Lamps move with their words when the lyrics change. Lines without words are passed over and have no lamps.
- **Why:** design 6: a line is learned when both are passed. Without the skip, Auto-next would have kept a singer on an instrumental line for nine tries.
- **Checked:** 73 core and 9 app tests. The demo voice went through the whole verse on one click in Timing (100, 99, 100, 75). In Tune it passed the first three lines (73, 76, 88) and the check ended during the fourth.
- **For testing:** the stand-in microphone now sings from the place in the song where recording starts.
- **Known:** lines sung well in earlier versions start with their lamps off.

### Learn: Timing and Tune
- **What:** two exercises instead of the mixed steps; the one-note step is gone. Timing marks when each word starts and how long it is held, shows the singer's sound under the words and turns missed words red. A pass goes on to the next line (Auto-next). Three misses in a row slow the line to 75%, then 50%; a pass brings the speed back. Space stops practice.
- **Why:** design 6. One exercise judges one thing, so the singer knows what to change.
- **Decided:** a line that will not come is left after 12 tries, so the session never gets stuck. A line starts at full speed; "First speed 50%" is an option. The last word of a line now ends when the voice does, not when the next line begins, or it could not be judged for length.
- **Went wrong:** the first score was far too kind. Made-up singers following the real word times of 79 songs (`timing_check`) showed that 61% of those singing the wrong line passed, and 84% of those half a second late. Now each sound counts for one word only, stray sounds and lateness cost marks, and long notes cannot make up for missed words.
- **Result:** 95% of careful made-up singers pass, 81% of ordinary ones, 36% of sloppy ones, 34% on the wrong line (many lines share a rhythm, and Timing does not listen to the words), 7% half a second late, 3% at random, no hums. The score line for each kind is in the tool's output.
- **Went wrong:** the stricter score then failed the demo's own voice on "Stays", because "st" sounds twice. Sounds just after a word's start now belong to it.
- **Checked:** 72 core and 9 app tests. In the app with a stand-in microphone: line 1 passed and line 2 started by itself; three misses there slowed it to 75%.
- **Known:** the demo voice gets only 75 on its own fourth line.
- **Not tested:** real people and real microphones. The limits come from made-up singers and one synthetic voice.

### Notes that stand out from a scene
- **What:** in front of a picture scene, notes are pale and solid, with no border. Settings > Theme can give them the song's colour or a border instead. Released as 0.1.0-alpha.3.
- **Why:** the owner saw orange notes vanish among Tokyo night's orange windows, and found the border a matter of taste. Any scene can go with any theme, so the colour has to suit the scenes, not the theme.
- **Checked:** screenshots over day sea, sunset, forest and city; all tests.
- **Not tested:** the singer's own line over pale notes, with a real voice.

### Released 0.1.0-alpha.2
- **What:** one file, `Corvio.exe`, and the same in a zip with the licences. It is marked as the latest release so the download link in the README always works.
- **Checked on the release file:** it starts, plays the demo, removes its Start menu entry and opens the licences. GitHub accepts the three feedback forms. All 80 tests pass.
- **Processor use while playing:** 47% of one core in Black, 28% in End credits, 17% in Tokyo night, one reading each. Readings on this computer swing too much to compare themes; none shows a scene costing more.
- **Not tested:** other computers, a real microphone and headphones, 200% scaling.

### Themes with pictures and moving scenes
- **What:** End credits and Tokyo night. In End credits the board behind the notes travels from a day sea to a sunset sea, a forest at night and a lit town as the song goes on. Tokyo night has a skyline passing under a starry window. Dusk's hills now move too. Any scene works with any theme, and anyone can put their own picture behind the window.
- **Why:** the owner asked for the bicycle ending of a Pokemon game and a Tokyo night, then found still pictures pointless and asked for movement. Nintendo's art can't be published here, so free pixel art follows the same journey. Who drew it: [CREDITS.md](CREDITS.md).
- **How:** the layers are 50 KB together, and placed by the song's position. A paused song is a still picture and costs nothing.
- **Changed along the way:** a photo of Tokyo behind the window fought with the skyline, so it became a dark sky. Notes vanished against the sunset, so they got a dark rim. The only free bicycle was a 3D model that looked wrong, so nobody rides yet; it is in [CONTRIBUTING.md](../CONTRIBUTING.md).
- **Checked:** tests of the order of the scenes; screenshots of each stage, playing and paused, and of a personal picture. In the smallest window the sung words were cut off, and now scale to fit.
- **Not tested:** 200% scaling, processor use while a scene plays.

### Crovious has better jokes
- **What:** 38 new lines. He has grudges, a rival pigeon and a seagull for an agent, and gets crosser each time he is poked.
- **Why:** the owner asked for better dialogue.

### Feedback from inside the app
- **What:** Settings > Feedback opens one of three forms on GitHub. The app sends nothing itself; the address holds only the version.
- **Why:** the owner asked for a way to hear from users.
- **Not tested:** the buttons, before the forms were online.

### Simpler install
- **What:** the program is one file. Settings > System adds it to the Start menu for this user, without administrator rights, and removes it. Licences and credits are inside it.
- **Checked:** adding, in a stand-in user folder. **Not tested:** removing, and opening the licences from the button.

### More for contributors, and a splitter planned
- **What:** the contributing guide now lists skins to make, what each present skin lacks, Crovious, and the player. A splitter for voice and instruments is last in [PLAN.md](../PLAN.md).
- **Why:** the owner wants help with much of this, including improving what exists.

### Dusk rebuilt, and Crovious dressed for every theme
- **What:** Dusk is now the simple, playful theme: an evening sky, chunky buttons, rounder letters, a colour for each mode, and rarely used controls put away under More, Options, and Singer, key, speed. Crovious takes his feathers, throat and beak from the theme. All of it can be set in a theme file or in Settings > Theme.
- **Why:** the owner called the old theme poor, and wanted it kept as the simpler, more childish choice, with the mascot fitted to every theme.
- **How:** his picture now comes with maps of which part each pixel belongs to, made by `tools/make_crovious.py` from the owner's `perch.svg`, so his edges stay smooth in any colour. The sky is drawn once and does not move.
- **Changed along the way:** the first version was all one blue, its numerals sat unevenly in the clock, and two switches shared one state.
- **Checked:** tests that he wears every built-in theme and stands out from what is behind him, that text stays readable, and that theme files survive saving; screenshots of all four themes.
- **Not tested:** small windows, or 150% and 200% scaling.

### Word timing written up
- **What:** [WORD_TIMING.md](WORD_TIMING.md) explains the method, measures what each part adds, and compares it with published work. The benchmark now also averages by song, as papers do.
- **Found:** learning from the song does nearly all the work. A sound of its own for each word, and the reward for sudden changes, add almost nothing. The best published system is more accurate without being told when lines start, but was trained on 87,785 songs.

### New word finder
- **What:** words are placed by learning what this singer's letters sound like from the song itself. See [DESIGN.md](DESIGN.md), section 5.
- **Why:** the owner saw words out of step and held words missed. The old guess shared a line out by syllables.
- **Result on 79 songs:** typical error 0.23 to 0.07 s, average 0.66 to 0.27 s, held words 0.61 to 0.10 s, letting go 0.56 to 0.23 s. Within 0.3 s: 58% to 78%. The targets of 85% within 0.3 s, and 9 in 10 under 0.5 s (now 0.62 s), are not met.
- **English** was left out of all tuning: 0.26 to 0.13 s. It is still the weakest, because more of its songs are dense band recordings. English results were looked at along the way, and one threshold for spotting exact lyrics was set after seeing them.
- **Real lyrics are inexact**, so it was also measured with each line moved by up to 0.4 s: 0.09 s.
- **Went wrong:** letting words learn their own sound from the first round made things worse; it now happens last. The benchmark once counted its own cache files as songs; those figures were thrown away. A line ending before it starts crashed the finder; a test found it.
- **In the app:** the old guess shows for a second or two, then the found times replace it. Songs are also analysed in parallel while loading. The time this saves was not measured.
- **Not tested:** by ear, with real headphones, or on the owner's own songs.

### Crovious got his real body and something to say
- **What:** the owner's drawing replaces the one made in code. He grips the edge of the first panel, with his box at his beak. Clicking him gives another of 30 lines; he has a few for after midnight and complains when poked.
- **Why:** the owner sent the finished parts and asked for cuter dialogue. He is the one exception to labels only.
- **How:** one 46 KB picture, loaded only when the start screen is shown. All his shapes, joints and pose scripts are kept in `art/crovious` for moving him later. The scripts were read, not run.
- **Checked:** a test that he introduces himself first and doesn't repeat himself; screenshots of five states.

### New look, settings, and a song header
- **What:** black panels with title bars, raised buttons with a lamp on switches, and one set of sizes. A song header with cover art and file details. A settings screen with eight pages. Four themes: Black, Lavender, Dusk, Cream.
- **Why:** the owner rejected the soft blue look and the wordy screens, then asked for a technical design with extensive control, themes, and a way to remove the mascot.
- **Also:** Crovious appears only on the start screen, as a still face with a text box. All his movement was taken out; the owner put animation off. Words now fill from left to right for as long as they are held. Files can be dropped on the window.
- **How:** every colour is read from the theme, and every setting is one row in the database, so adding one takes two lines. Letters are centred from the font's own measurements, so any chosen font sits right.
- **Went wrong:** Cream failed the readability test and was darkened. Song details were hard to read over a pale cover, so the cover is dimmed more.
- **Went wrong:** two test copies ran without their own data folder and wrote three rows into the owner's real library: a demo song, the last song, and a theme. They were removed, and every table was compared with the state before. The test script now refuses to start without that folder.
- **Checked:** 71 tests. Every screen looked at, all four themes used, settings kept after a restart, mascot off, one full take with a recorded voice instead of a microphone.
- **Processor:** 32% of one core while playing, against 25% for the first alpha. The alpha was a release build and this was not, so they can't be compared yet.
- **Not tested:** a real microphone and headphones, a small window, 150% and 200% scaling.

### Shortened the score messages
- **What:** scores say "Late", "No voice heard" or "Off the melody" instead of giving advice.
- **Why:** the owner asked for labels only.

### Fixed the song clock
- **What:** the position now means what is heard at this moment. Each audio block notes which part of the song it holds and when the sound device will play it; the screen works out the rest between blocks.
- **Why:** the owner saw words out of step. The old clock pointed at sound that was prepared, not heard: up to 23 ms early from stretching, plus the whole delay of the sound device. It also moved in steps.
- **Result:** in tests at 50%, 100% and 125% speed the clock is within 5 ms, and a jump shows its target at once.
- **Went wrong:** the first version showed up to 9 ms before the target right after a jump. The test caught it.
- **Not tested:** real headphones. Bluetooth adds delay the computer does not know about, so that needs the setting.

### Found cover art
- **What:** the core finds a song's picture: the one inside the file first, then a picture beside it named after the song, or `cover`, `folder`, `front` or `album`.
- **Why:** the song header needs it. The file is only read, never changed.
- **Checked:** a test with files on disk; the app shows a picture lying beside the demo song. A real album file was not tried.

### Started this log
- **Why:** the owner wants every step and its reason on record. Commits now hold one change each, with the reason in the message.
- Entries before today were written afterwards, from notes and the old commits.

### Measured word timing on real songs
- **What:** `tools/get_jamendo.py` fetches the JamendoLyrics test songs. `word_check` hides their word times and compares Corvio's guesses.
- **Why:** the demo has 17 words, too few to tell a real improvement from luck.
- **Result:** 79 songs, 18,197 guessed words. Typical error 0.23 s; 58% within 0.3 s. Words held 1 s or longer: 0.61 s, and 75% of them late. This is the number Phase 2 has to beat.
- **Went wrong:** the first download fetched links instead of songs, and refused one file by mistake. Both fixed and the download repeated.

### Rewrote the crow prompts
- **What:** 21 separate parts in two sets, with a joint table and a list of poses that proves the parts are enough. The open wing is three pieces, the leg is three, and eyelids, tongue, brow and crest are separate.
- **Why:** the old list had whole wings and legs, which can only be swapped, not bent. Whole-picture poses were dropped because they can't be animated.
- **Also:** his colours changed from slate blue to charcoal with a cream record eye, to match the black theme and the logo.

### Took the owner's players as references
- **What:** a table in [DESIGN.md](DESIGN.md) of what to take from foobar2000 and WACUP, and where it goes.
- **Why:** both are already loved and used daily, so they settle layout questions better than guesses do.
- Lit controls are now planned in cream instead of amber, so amber only ever means the song.

### Fixed the top bar and label centring
- **What:** menus and screens share one text size, one gap and one line, with menus first and a divider between. Labels are centred in every button.
- **Why:** the owner reported uneven spacing twice. Causes: the toolkit cuts menu bars to 2 px of padding, the row mixed 17 and 15 px text, and the font's letters sit 0.16 of its size above the middle of the line.
- **Checked:** screenshots of the running app.

### New logo
- **What:** the record in the corner of a black tile, as window, taskbar and program icon.
- **Why:** the owner chose it. It was redrawn in `tools/make_icon.py` because the reference is about 200 px wide and Windows needs 256. Sizes up to 32 px use a thicker rim and no grooves, to stay readable.
- **Changed from the reference:** the centre hole now sits at the true centre of the record.
- The published alpha 1 still has the old icon.

## 22 December 2026

### Researched the redesign and planned eight phases
- **Why:** after using the alpha, the owner loved that it works but rejected its look, its wording and the crow being everywhere, and found the words out of time with the singing.
- **Decided:** black, structured look by default; labels only; Crovious on the start screen only; Player, Learn and Band as separate windows; Timing and Tune as separate exercises; refactor last.
- **Found:** the screen clock runs early because output delay is ignored. See [DESIGN.md](DESIGN.md).

### Published 0.1.0 alpha 1
- **What:** public repository and a pre-release for Windows.
- **Why:** the owner asked for it before any redesign.
- **How:** published as one clean commit, so older drafts stay private. MIT licence. The program needs no installer and no extra files.
- **Checked:** 67 tests passed, and the zip was unpacked and used to record, score and save a take with a simulated microphone. Real sound was not tested by the developer's tools.

### Rebuilt the singing screen
- **Why:** the owner could play a song but couldn't find recording, pitch or karaoke.
- **What:** Listen, Sing along and Learn by line on one screen; live pitch over the tune; a score per line; takes to hear and save; a demo song with a voice.
- **Went wrong:** the tune finder first followed the bass line, so a perfect singer scored 47 to 64. It now keeps only notes in the singer's range, and the same take scores 83 to 99.
- **Went wrong:** redrawing too often used far too much processor time. Frame rate now depends on what is moving.

### Earlier
- Named the app Corvio (it was Echoline) and chose a crow mascot.
- Built the music library and search.
- Built the first version: playback, slow-down without pitch change, voice removal, synced lyrics, line practice and review.
