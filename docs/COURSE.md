# The singing course

What Learn teaches beyond songs, how, and what is still to come. Built on 30 December 2026; the drills are in `crates/corvio-core/src/practice/course.rs`.

## What it is

Six levels, 24 lessons, 48 drills. A drill is a short exercise in your own range: Corvio plays it, hears you, and says what it measured. A lesson is done when both of its drills were passed once.

| Level | Lessons |
|---|---|
| 1 Find your voice | Stand and breathe, Match a note, Hold a note, Slide |
| 2 Breath and beginnings | Long breath, Clean beginnings, From hum to vowel, Join the notes |
| 3 Your ear | Steps, Thirds and fifths, Wide skips, Remember a phrase |
| 4 Chest, head and between | Chest voice, Head voice, Over the bridge, Mix |
| 5 Colour and control | Vowels, Loud and soft, Vibrato, Joined and short |
| 6 Runs and strength | Fast notes, Runs of pop and soul, Half steps, Strong high notes |

The order is the usual one in teaching: breath, then how notes begin, then tone and registers, then vibrato and agility, and strong high notes last ([vocal pedagogy](https://en.wikipedia.org/wiki/Vocal_pedagogy)). Nothing is locked: whoever knows a level goes on to the next.

## What Corvio measures, and what it cannot

| Goal | Passed when |
|---|---|
| Notes | most of them were on pitch for a good part of their length, in any octave |
| Steady | held notes wander less than 35 to 45 cents (a semitone is 100) |
| Swell | each note is clearly louder in the middle than at both ends |
| Vibrato | the second half of the note waves four to eight times a second |
| Breath | the hiss stays even from its second fifth to its end |

It cannot hear whether a throat is tight, whether it is chest or head voice, or whether a vowel is right. Those lessons measure the notes and say what to feel; the rest needs a teacher. **It does not replace one, and it is not medical advice.** The limits are first guesses; they have been tried with made-up voices only. Real singers have to show whether they are too strict or too mild.

## How it teaches

- **One thing until it works, then mixed.** Practising one thing in a row helps at first; mixing helps to keep it ([studies on voice training](https://hub.hku.hk/bitstream/10722/125377/1/Content.pdf)). So a new lesson is sung drill by drill, and what was passed before comes back in between.
- **It comes back when it is about to be forgotten.** After a day, then six, then longer, as with the words (SM-2). What fails comes back at once.
- **Less help over time.** In drills that come back your own pitch is hidden and shown afterwards. Watching it all the time makes one follow the line instead of the ear ([feedback in singing lessons](https://www.sciencedirect.com/science/article/abs/pii/S0892199717306094)).
- **Slowly first.** Every drill can be sung at two thirds of its speed. That is practice; it counts at its own speed.
- **You decide when it goes on.** After a drill its result stays until you choose Again, Slower or Next.

The evidence for singers is thin; much of it comes from sport and speech therapy.

## Videos

55 lessons by others, by topic, and two or so with each lesson. They open in the browser. Nothing is downloaded or shown inside Corvio: that would need YouTube's player and its rules. All were looked up on 30 December 2026. To suggest one: is the teacher named, is it free, does it teach one thing, is it safe for the voice?

## Roadmap

**Next**
- [ ] Try the limits with real singers, beginners among them, and correct them
- [ ] Teach on the song in the player: find its hardest places (widest skips, highest notes, longest breaths) and offer the drill that fits
- [ ] A test at the end of each level: all of it, mixed, without seeing the pitch
- [ ] Weekly look back: minutes sung, drills passed, range over time

**Then**
- [ ] Placement: five minutes of singing decide where to begin
- [ ] Rhythm course: clap and sing on the beat, before it, after it; triplets, syncopation (Corvio already measures timing)
- [ ] Harmony course: hold a note against another, thirds above and below, the second voice of a song
- [ ] Reading course: do re mi from notes on a staff
- [ ] Styles: pop, soul, musical, classical, Indian (sargam), each with its own runs and ornaments
- [ ] Voice types: exercises for deep, high and changing voices
- [ ] Graded pieces out of copyright, in the order the exam boards use

**Later**
- [ ] Listen to timbre: breathy or pressed, chest or head. Needs measuring against labelled recordings first
- [ ] Lessons as files, so that teachers can write their own ([DESIGN.md](DESIGN.md), section 9)
- [ ] Send a recording to a teacher
- [ ] The same course for flute and violin, with the Band app

**Not planned**
- Marks for how beautiful a voice is
- Streaks that punish a day off: a tired voice needs one
