# Corvio: Band, everything a band may need

27 December 2026. This is the full list, not a promise. The idea and the first version are in [BAND.md](BAND.md). What is built next is in [PLAN.md](../PLAN.md).

**How to read it**
- **Has it:** apps that say they do it. Found on their own pages; only SheetScroll's web app was tried. A gap in the column means only that it was not found.
- **Where:** Corvio (one person alone), Band (a group), or both.
- **Step:** *have* = Corvio does it now. 1 to 6 = the order of building, [explained at the end](#the-order).

Short names: SS SheetScroll, BH BandHelper, ST StageSync, CT CueTracks, SY syncMNFST, OS OnSong, MS MobileSheets, FS forScore, BC Band Companion, SP StagePilot, LY Lyricco, SL Songlivo, SC SetCue, MO Moises, SO Soundslice.

## 1. Connecting

### Ways to connect
| # | Way | Good for | Limits | Step |
|---|---|---|---|---|
| C1 | **Same Wi-Fi** (home, rehearsal room) | The normal case. No internet needed | School and guest networks often block devices from seeing each other | 1 |
| C2 | **Hotspot of a phone** | No Wi-Fi, or a blocked one | Uses that phone's battery. Phones may complain that there is no internet | 1 |
| C3 | **Hotspot of the Windows computer** | No other device needed | Windows describes it as [sharing an internet connection](https://support.microsoft.com/en-us/windows/use-your-windows-device-as-a-mobile-hotspot-c89b0fad-72d5-41e8-f7ea-406ad9036b85). Test whether it starts without one | 1 |
| C4 | **Small travel router** | Always the same network, always works | Costs a little, one more thing to carry | 1, only a tip |
| C5 | **Network cable** from the computer to the router | Steadier than Wi-Fi for the computer | Phones still use Wi-Fi | 1, works by itself |
| C6 | **Several phones, no computer:** an Android phone leads and [opens its own small network](https://developer.android.com/develop/connectivity/wifi/localonlyhotspot) | Rehearsal without a laptop | Needs the Android app | 5 |
| C7 | **Wi-Fi Direct** | Two Android devices | Not possible from a web page, so C6 is better | No |
| C8 | **Bluetooth** | Song changes when there is no Wi-Fi at all | [Not in every browser](https://developer.mozilla.org/en-US/docs/Web/API/Web_Bluetooth_API); needs an app. MS and SL offer it | 6 |
| C9 | **Over the internet** | Someone at home follows the rehearsal | Needs a small server. Reading along works; playing in time does not | 6 |
| C10 | **No connection at all** | Everyone has the song | "3, 2, 1, start" together, then each goes on alone. Drifts slowly | 2 |
| C11 | **By ear:** a phone hears the song in the room and finds the place itself | Nothing to join | Needs the microphone and a quiet room. A test, not a promise | 6 |
| C12 | **One big screen:** TV or second monitor | People who do not want phones | Everyone sees the same | 2 |

Leaving the rehearsal: nobody needs a connection at home. The phone keeps its parts and marks (step 2).

### Joining
| # | Needed | Has it | Step |
|---|---|---|---|
| J1 | QR picture that opens the page | SS, ST | 1 |
| J2 | Second QR picture that joins the Wi-Fi first | | 1 |
| J3 | Short code to type | SS (4 digits), SY, SP | 1 |
| J4 | Link to send in a chat | SS | 1 |
| J5 | Nothing to install, no account | SS | 1 |
| J6 | A known device comes back without a code | SS | 2 |
| J7 | Rooms nearby shown by name | SS, CT, BH | 5, app only |
| J8 | Name, instrument and colour of each person | SY (roles) | 1 |
| J9 | Host sees who is here, and can remove someone | SS (count), BH | 1 |
| J10 | Join in the middle of a song and be at the right place | SS | 1 |
| J11 | New code when a stranger tries | SS | 1 |

### Staying in time
| # | Needed | Step |
|---|---|---|
| T1 | Every phone learns how far its clock is from the host's, again every few seconds | 1 |
| T2 | Orders are sent a little ahead, so all act together. Words within 0.05 s of the sound | 1 |
| T3 | Bluetooth speaker on the computer: its delay can be set or measured | 1 |
| T4 | "Later / earlier" button on each phone | 2 |
| T5 | Test screen: all phones flash together | 1 |

### When something breaks
| # | What happens | What Corvio does | Step |
|---|---|---|---|
| E1 | Phone loses the connection | Goes on by its own clock, says so, comes back by itself | 1 |
| E2 | Computer sleeps or Corvio closes | Corvio keeps the computer awake; phones say "host gone" and keep the page | 1 |
| E3 | Windows firewall asks | Explain before it appears; check whether a phone can really get in | 1 |
| E4 | Network blocks devices from each other | Notice it after some seconds and offer the hotspot way | 1 |
| E5 | Phone leaves a Wi-Fi without internet for mobile data | Say what to press | 1 |
| E6 | VPN on the computer, or two networks | Choose the right address; let the person choose another | 1 |
| E7 | **Phone goes dark** | See below | 1 |
| E8 | Phone is locked or a call comes | On return it jumps to the right place | 1 |
| E9 | Host's computer dies | Another device can take over the lead | 5 |

### The secure page problem
Browsers allow [keeping the screen on](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API) and the microphone only on secure pages. A page straight from the computer is not one. Four ways:

| Way | Good | Bad |
|---|---|---|
| **A. Plain page from the computer** | Simplest, never needs internet | Screen may go dark, no microphone |
| **B. Secure page on the web, which then talks straight to the computer.** The QR picture holds the computer's address and fingerprint, as [libp2p's WebRTC-direct](https://github.com/libp2p/specs/blob/master/webrtc/webrtc-direct.md) does | Screen stays on, microphone works, still no account and no server for songs. [str0m](https://github.com/algesten/str0m) (MIT) does this kind of connection in Rust | Internet once, the first time; after that the page can be [kept on the phone](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API). More work. Chrome is [tightening access to local networks](https://developer.chrome.com/blog/local-network-access) |
| **C. A certificate for the computer** | Normal secure page | Needs a domain and a service that must never fail |
| **D. Android app** | Everything works | Must be installed |

**Suggestion:** A for the first test, then B, and D for people who stay. The page is the same in all of them. B is not tested yet.

### Safety
| # | Needed | Step |
|---|---|---|
| S1 | The room is open only while its window is open, and needs its code | 1 |
| S2 | Wrong codes are slowed down, then blocked | 1 |
| S3 | Phones can send only a few known messages; no files | 1 |
| S4 | Messages are encrypted (comes with way B) | 3 |
| S5 | The recording never leaves the computer; words and chords go only to the room | 1 |

## 2. The song everyone plays
| # | Needed | Has it | Where | Step |
|---|---|---|---|---|
| P1 | Play the real recording from the computer | CT, BH, MO, BC | Corvio | have |
| P2 | Slower without changing the key | BH, MO, SO | Corvio | have |
| P3 | Other key without changing the speed | BH, MO | Corvio | have |
| P4 | Loop a part | BH, MO, SO, SS (notes) | Corvio | have |
| P5 | Named parts with their speed | | Corvio | have |
| P6 | Slower, looped or in another key, and every phone stays right | not found | Band | 1 |
| P7 | Play, stop, back 5 seconds for all | CT, SP | Band | 1 |
| P8 | "Again from here" and "again from the chorus" | SP (sections) | Band | 1 |
| P9 | Count-in on all screens, with sound | ST, SS (alone) | Band | 1 |
| P10 | Song sections: verse, chorus, bridge, solo | SP, CT, MO | Both | 1 |
| P11 | Warning before the next section | CT | Band | 2 |
| P12 | Click with the song, loud beat first | ST, BH, CT, SY | Both | 2 |
| P13 | Voice quieter | MO | Corvio | have (simple way) |
| P14 | One instrument quieter, so its player takes over | MO, CT | Both | 5, with the splitter |
| P15 | Own finished tracks: drums, bass and so on as files | BH, OS | Both | 4 |
| P16 | Play without the recording: click and moving chords only | ST, SP | Band | 2 |
| P17 | Follow Spotify or another player | OS links to it | Both | 2, if the test works |
| P18 | Different ending, cut or extra chorus, without changing the file | BandStudio | Both | 4 |
| P19 | Tuning note, and a tuner on each phone | SS, BH, SL | Both | 3, needs a secure page |

## 3. What each person sees

### Words and chords
| # | Needed | Has it | Where | Step |
|---|---|---|---|---|
| W1 | Words that move with the recording | CT, BH (timed by hand) | Both | 1 |
| W2 | Chords above the words | ST, CT, OS, SS, LY | Both | 1 |
| W3 | Only words, only chords, or both, chosen on each phone | ST, LY, CT | Band | 1 |
| W4 | Own text size, light or dark | BC, BH, SP | Band | 1 |
| W5 | Type chords; open ChordPro and pasted chord sheets | OS, SS, ST, SP | Corvio | 1 |
| W6 | Open OnSong, Word and PDF chord sheets | ST, SS (OnSong) | Corvio | 4 |
| W7 | Own key on each phone, for clarinet, trumpet or saxophone | SP, BH | Band | 2 |
| W8 | Capo, and simple chord shapes | SS, OS, SP | Band | 2 |
| W9 | Nashville numbers, do re mi, German H | SS, OS, SP, ST | Band | 3 |
| W10 | Chord pictures for guitar, ukulele, piano | ST, LY, OS | Both | 3 |
| W11 | Chords found in the recording, marked as a guess | CT, MO, ChordFlask | Corvio | 4 |
| W12 | Second voice for singers | not found with words | Both | 2 |
| W13 | Bars and beats view for bass and drums | CT | Band | 3 |
| W14 | Next song, next section, time left | SS, BH, CT | Band | 2 |

### Sheet music and tabs: all that SheetScroll does
| # | Needed | Step |
|---|---|---|
| N1 | Open MusicXML and MIDI | 3 |
| N2 | Open Guitar Pro | 3 |
| N3 | Open PDF, photos and scans as pages | 3 |
| N4 | Open MuseScore files, ABC, MEI, Humdrum, text tabs | 6; until then, save as MusicXML in MuseScore |
| N5 | "My part" out of a full score, with long rests joined | 3 |
| N6 | Everyone at the same bar, each in their own part, also with another edition | 3 |
| N7 | **Notes moving with the real recording.** Not found in SheetScroll | 3 |
| N8 | Words and chords beside notes, together at the same place. SheetScroll says it cannot | 3 |
| N9 | Pages turn by themselves: by the recording first | 3 |
| N10 | Turn early, by beats or bars; hold when unsure | 3 |
| N11 | One page, two pages, half pages, line by line, larger notes | 3 |
| N12 | Repeats, first and second ending, D.S., coda; skip a repeat | 3 |
| N13 | Other key; written pitch for B flat and E flat instruments | 3 |
| N14 | Foot pedal, tap, keys | 3 |
| N15 | Hear it: the notes played, only my part, or all but my part | 3 |
| N16 | Pen, marker, eraser, stamps for fingers, bows and breath; marks stay with their bar | 4 |
| N17 | A layer of marks for me, one for the group | 4 |
| N18 | **Turns pages by listening to a player**, by microphone | 5 |
| N19 | The same from a digital piano by cable or Bluetooth (MIDI) | 5 |
| N20 | Hold a bar to say "I am here"; ask when two places sound alike | 5 |
| N21 | Practice that listens: right notes, in time, in tune, bars to work on, history | 5 |
| N22 | Left hand, right hand | 5 |
| N23 | Free old scores to search | 5; [PDMX](https://zenodo.org/records/15571083) is a large public set, each file's licence to be checked |
| N24 | Beginner courses for instruments | 6; the lesson packs in [LATER.md](LATER.md) |
| N25 | Scans read as real notes | 6; needs AI, so an add-on |
| N26 | Write down what I play or sing as notes | 6; Corvio already finds the tune of one voice |
| N27 | Print, share as PDF, make a video of the score | 6 |
| N28 | Bring a library from forScore or MobileSheets | 6 |
| N29 | Sync between own devices through an own folder or cloud, encrypted | 6 |

## 4. Learning alone, for the group
This is Corvio. It is the half that stage apps leave out.

| # | Needed | Has it | Step |
|---|---|---|---|
| L1 | Mark a hard part, start slow, "Got it" or "Again" | SO, Anytune (loop trainer) | have |
| L2 | Marks from the rehearsal are in everyone's trainer | SP (its own list, without a recording) | 2 |
| L3 | "Not ready yet", shown only if I allow it | SP (state per part) | 2 |
| L4 | Who learns which part until when | BH, SP | 4 |
| L5 | Sing line by line, hidden words, harmony | Singbud, in part | have |
| L6 | Record myself with the song and compare | MO | have |
| L7 | A file with words, chords and marks to send, without the recording | SP, OS | 2 |
| L8 | That file finds the song on my computer by itself | not found | 2 |
| L9 | All this on the phone, without a computer | MO, Anytune | 4, the Android app |

## 5. The rehearsal and the show
| # | Needed | Has it | Where | Step |
|---|---|---|---|---|
| R1 | Today's songs, in order; drag to change | nearly all | Both | 2 |
| R2 | Leader picks the song, all follow | nearly all | Band | 1 |
| R3 | A follower looks ahead, then "back to the group" | SP | Band | 1 |
| R4 | Give the lead to someone else; all may lead | BH, ST | Band | 2 |
| R5 | Notes for each song: "capo 2, no repeat" | SS, SC, BC | Both | 2 |
| R6 | Notes only for one role | SC, SP | Band | 2 |
| R7 | Short message on every screen: "once more", "last time" | LY | Band | 3 |
| R8 | Rehearsal timer, breaks, total length | BH, SP | Band | 3 |
| R9 | What we did today, what to learn until next time | SP | Band | 3 |
| R10 | Record the rehearsal, with marks for the song | BH (recording) | Both | 4 |
| R11 | Stage view: nothing but the text, no accidental touch | SY, SP | Band | 3 |
| R12 | Print or save the list of songs | BH, SS, SP | Both | 3 |
| R13 | Everything also works without internet | SS, ST, SY, SP | Both | 1 |

## 6. Stage equipment
| # | Needed | Has it | Step |
|---|---|---|---|
| G1 | Click only in the headphones, song in the speakers (two outputs) | BH (Apple only) | 4 |
| G2 | Voice that says "chorus in 2" in the headphones | CT | 5 |
| G3 | Change sounds on keyboards and effects with the song (MIDI) | BH, OS, MS | 6 |
| G4 | Words for the audience on a projector | OS, CT | 5 |
| G5 | Lights and video | OS, CT | No; those apps do it |
| G6 | Mixing desk from the tablet | BandPilot | No |
| G7 | Buttons on a watch or a foot switch | BH | 6, foot switch in step 3 |
| G8 | Tempo shared with music programs (Ableton Link) | | 6, as an add-on; its licence does not fit |

## 7. Organising a band
None of it needs music. BandHelper, Band Companion and a group chat do it well, so Corvio leaves it until a group asks.

| # | Needed | Has it | Step |
|---|---|---|---|
| O1 | Find a date; who can come | BC, BH | 6 |
| O2 | Calendar, reminders, address, times | BC, BH, SP | 6 |
| O3 | Vote for new songs | BH (ratings) | 6 |
| O4 | Checklist: who brings what | BH, SP | 6 |
| O5 | Stage plan and list of inputs for the sound person | BH, SP | 6 |
| O6 | Money, contracts, contacts, invoices | BH | No |
| O7 | Chat | everyone's phone | No |
| O8 | Several bands, each with its own songs | BH, ST | 4 |
| O9 | Who may change what | ST | 4 |

## 8. Other kinds of groups
| Group | Extra needs | Step |
|---|---|---|
| Choir | Own voice loud, the others quiet; starting note for each voice; bars and pages called out | 3 |
| School class | Teacher leads; no accounts for children; blocked school Wi-Fi | 1 to 3 |
| Church band | New key for the singer at the last minute; words on a wall | 2, 5 |
| Drummer | Form of the song and hits, no free hand | 3 |
| Singer with one guitar | Works with two people and one phone | 1 |
| Dancers, theatre | Loop, slower, count in eights | 3 |

## 9. For everyone
- Large buttons and text; works with one hand; colours that also work for people who mix up red and green.
- Several languages; words from right to left.
- Old phones: the page must be light. No picture is drawn when nothing moves.
- Battery: dark page, few messages.
- Free, no account, no ads, no tracking.
- An own copy of all data in plain files, so nobody is locked in.

## 10. Playing from different houses
Sound needs too long: the internet takes 30 to 100 ms, and players notice 20 to 30. [Jamulus](https://jamulus.io/) and [SonoBus](https://sonobus.net/) work on that; Corvio links to them. What Corvio can do later is the same page and the same place for everyone (C9), each playing alone.

## 11. Legal
Not legal advice.
- Never send the recording to others, never take sound from Spotify or YouTube.
- Words, chords and notes of protected songs stay within the group. Nothing is put in a public collection.
- Free scores: check the licence of each.

## Building blocks
| For | Use | Licence |
|---|---|---|
| Notes and tabs in the page, moving with a real recording, loops, other keys | [alphaTab](https://alphatab.net/): reads Guitar Pro and MusicXML; for browsers and Android | MPL-2.0: fits if its files stay separate and changes to them stay open |
| The same, notes only | [OpenSheetMusicDisplay](https://github.com/opensheetmusicdisplay/opensheetmusicdisplay) | BSD |
| Connection of way B | [str0m](https://github.com/algesten/str0m) | MIT |
| Following a player (N18) | Corvio has matching of two melodies (`dsp/dtw.rs`) and finding of notes. It works on finished recordings, not live | own |
| Reading scans (N25) | [oemer](https://github.com/BreezeWhite/oemer), MIT. [Audiveris](https://github.com/Audiveris/audiveris) and [homr](https://github.com/liebharc/homr) are AGPL and cannot go into Corvio | see left |

**One page for all.** The notes are drawn by a web library, which the Windows app's own window cannot run. So the page for phones is also what the computer shows for notes, in the browser. On the computer itself such a page counts as [secure](https://developer.mozilla.org/en-US/docs/Web/Security/Secure_Contexts), so its microphone works.

## The order
| Step | Name | Ready when |
|---|---|---|
| **1** | **One song, one room.** Words and chords on phones, in time with the recording, slower and looped | One group rehearses with it for 30 minutes and wants it again |
| **2** | **A real rehearsal.** Today's songs, own key and capo, click, marks that go home | The same group uses it three times |
| **3** | **Notes.** Own part from MusicXML, Guitar Pro and PDF, moving with the recording; secure page; pedals | A flute, a violin and a singer play one song from three different parts |
| **4** | **At home and on the phone.** Android app, pens, own tracks, chords found by Corvio | Someone without a computer learns a part |
| **5** | **It listens.** Pages turn by hearing the player; practice that listens; phones only, without a computer | It holds the page rather than turn wrongly, tested with real players |
| **6** | **Only if a group asks** | |

**Honest about the size:** steps 1 and 2 are a feature. Steps 3 to 5 are a second product as large as Corvio itself. SheetScroll already gives most of step 3 away for free, so step 3 begins with what it does not do: N7 and N8, notes, words and chords together on the real recording. Step 5 is the hardest; a wrong page turn is worse than none.
