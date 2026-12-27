# Playing together: basics

A first draft of 26 December 2026. No code yet. Changed on 27 December 2026 after the first form and a look at other apps.

## Decided
- Playing together starts small and inside Corvio, before 1.0 (Phase 7 in [PLAN.md](../PLAN.md)). This replaces the decision for an app of its own after 1.0: people want this most, and two apps are too much for one developer.
- First come learning the own part at home, and chords and words that move with the song. Notes on staves come later.

## Open
- Whether it ever needs an app of its own. The name then: Corvio Band or Corvio Studio. "Studio" makes people think of recording and mixing.

Everything below is a suggestion.

## What it is for
A group in one room rehearses one song. Every player sees their own part, and all screens show the same moment.

## The full version
The first version is smaller: one computer, two phones, one song, words or chords (7.5 in the plan).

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
- New: rooms, reading MusicXML and MIDI, drawing notes on staves.

## Devices
The host runs on Windows. The others open a page in the browser of a phone or tablet, so nobody has to install anything and no phone app is needed at first.

## What exists
From a short web search; the makers' own pages are marked. Not tried out.

| App | What it does | To check |
|---|---|---|
| [Newzik](https://newzik.com/en/resources-sheet-music-app/ensemble-sheet-music-sharing) | Each musician gets their own part, made from MusicXML; notes on the page are shared (maker's page) | Whether pages move in time with a recording; price |
| [BandHelper](https://apps.apple.com/us/app/bandhelper/id552012927) | Setlists and band data, shared through an account (maker's page) | Use without internet; price, on which sources differ |
| [Notavus](https://apps.apple.com/app/id6825045579) | Everyone reads their own part, from PDF (maker's page) | How it keeps time |
| [SheetScroll](https://play.google.com/store/apps/details?id=app.sheetscroll) | One device leads and the pages of a whole band turn with it on one Wi-Fi; followers need only a browser, no account; reads MusicXML (maker's page). The closest one | Whether everyone can see a different part; whether it can follow a recording |
| [syncMNFST](https://apps.apple.com/app/id6761986889) | Each iPad shows that player's own part of the song the leader calls, without internet (maker's page) | Whether anything moves in time |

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
Phase 7 in [PLAN.md](../PLAN.md). After that, if a real rehearsal went well: a MusicXML file with one part moving, more people in a room, setlist and count-in.

## Risks
- Drawing notes well is the largest piece of work.
- Many bands have no MusicXML for their songs.
- School and venue Wi-Fi often keeps devices from seeing each other.
- SheetScroll may already be enough. Try it before building 7.5.

## Questions for musicians
- What do you read from at rehearsal: paper, phone, tablet, laptop?
- What do you use: notes, chords, tabs or lyrics, and where do you get them?
- What wastes the most time at rehearsal?
- Should one person control the song, or anyone?
