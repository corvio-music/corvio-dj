# The band app: basics

A first draft of 26 December 2026. No code yet. Results of the owner's survey are still to come and may change it.

## Decided
- Corvio stays an app for one person. The band gets an app of its own, after Corvio 1.0.

## Open
- The name: Corvio Band or Corvio Studio. "Studio" makes people think of recording and mixing.

Everything below is a suggestion.

## What it is for
A group in one room rehearses one song. Every player sees their own part, and all screens show the same moment.

## The first version
- One person opens a room and picks the song. The others join on the same Wi-Fi, without an account.
- Each picks a part: notes for the flute, notes for the violin, lyrics for the singer.
- The host starts, stops, loops and slows the song; everyone follows. A count-in starts it.
- A setlist: the songs of today, in order.

**Left out at first:** playing together from different houses, recording and mixing, buying notes, chat, accounts.

## A room
- **Time:** every device works out how far its clock is from the host's, and is told a little ahead what to do. Aim: under 10 ms between screens. Not measured yet.
- **Sound:** comes from the host only. The players hear each other through the air.
- **Lost connection:** a device goes on by its own clock, says that it is alone, and catches up when it is back.
- **No zero delay:** nothing sent over a network arrives in no time. Acting at an agreed moment hides that in one room, not between houses.

## Where the parts come from
- MusicXML first: it names the instruments, so a score splits into parts. Then MIDI, which has the notes but not how they are written.
- Lyrics and their times come from Corvio.
- For a single voice without notes, the tune Corvio finds, marked as a guess. It cannot write out a whole band.
- The band brings its own files. Notes and lyrics of protected songs are never shipped or shared publicly.

## Shared with Corvio
- `corvio-core` as it is: opening songs, playback, slowing down, lyrics, finding the tune.
- To move into a crate of its own: themes, keys and knobs, from `corvio-app`.
- New: rooms, reading MusicXML and MIDI, drawing notes on staves.
- A song prepared in Corvio opens in the band app with its lyrics and times.

## Devices
The host runs on Windows. The others open a page in the browser of a phone or tablet, so nobody has to install anything and no phone app is needed at first.

## What exists
From a short web search; the makers' own pages are marked. Not tried out.

| App | What it does | To check |
|---|---|---|
| [Newzik](https://newzik.com/en/resources-sheet-music-app/ensemble-sheet-music-sharing) | Each musician gets their own part, made from MusicXML; notes on the page are shared (maker's page) | Whether pages move in time with a recording; price |
| [BandHelper](https://apps.apple.com/us/app/bandhelper/id552012927) | Setlists and band data, shared through an account (maker's page) | Use without internet; price, on which sources differ |
| [Notavus](https://apps.apple.com/app/id6825045579) | Everyone reads their own part, from PDF (maker's page) | How it keeps time |

People have [asked MuseScore](https://musescore.org/en/node/272361) for each musician to follow the group with their own part and mix. The gap may be this: own part, in time with the real recording, no account. That needs checking against these apps, forScore and OnSong before anything is built.

## What the first form says
27 December 2026, 10 answers. That is a hint, not proof. Seven sing or play.

| Question | Answers |
|---|---|
| Only one may stay: which? | Playing or singing with others 6, learning my part 3, a good music player 1 |
| Friends in one room, each with their own part | Often 5, once 2, no 3 |
| Notes, tabs or chords that move with the song | Often 5, once 2, no 3 |
| What wasted the most time together? | Someone had not learned their part 4; keeping in time, finding lyrics or chords, finding a time to meet 2 each |
| Who starts and stops the song? | It depends 3, one person 1, would not want screens 3 |
| Others see what I have not learned | Fine or wanted 5, only if I show it 2 |
| Where do your songs come from? | Only streaming 7, mostly streaming 2, mostly files 1 |
| Which devices? | Nearly all an Android phone; about 6 a Windows computer |

- Learning the own part and playing together belong together: the most common waste of time was a part not learned.
- Three of seven do not want screens, so a room must also work with one screen or none.
- The device is a phone and the songs are streamed. Corvio has neither. This is the largest open question.

## Order of work
1. Survey results and one working musician's answers go into this page.
2. Try the apps above; write down what they lack.
3. Two devices that keep the same time; measure it.
4. Read a MusicXML file and show one part moving with a song.
5. Rooms: open, join, pick a part, lose the connection and come back.
6. Setlist and count-in, then a real rehearsal.

## Risks
- Drawing notes well is the largest piece of work.
- Many bands have no MusicXML for their songs.
- School and venue Wi-Fi often keeps devices from seeing each other.
- Two apps to look after.

## Questions for musicians
- What do you read from at rehearsal: paper, phone, tablet, laptop?
- What do you use: notes, chords, tabs or lyrics, and where do you get them?
- What wastes the most time at rehearsal?
- Should one person control the song, or anyone?
