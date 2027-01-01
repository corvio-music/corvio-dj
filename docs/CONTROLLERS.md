# Controllers

Read on 1 January 2027. **Nobody has tried any real controller with Corvio DJ yet.** [Be the first](https://github.com/pranavshantagiri/corvio-dj/issues/1), or [add yours](https://github.com/pranavshantagiri/corvio-dj/issues/2).

## Here now

| Controller | How |
|---|---|
| DDJ-200, DDJ-400, DDJ-FLX4 | Built in, from the maker's list |
| Any other with DDJ in its name | Gets the same numbers. Most should fit; teach what doesn't |
| Any other that sends MIDI | Teach: click a control in the drawing, move the real one |

## Lists by the makers

These say which numbers a controller sends. Only such lists may be used here: no mapping from Mixxx or openDJ, because of their licence.

| Controller | List |
|---|---|
| DDJ-FLX2 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-FLX2/DDJ-FLX2_MIDI_Message_List_E1.pdf) |
| DDJ-REV1 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-REV1/DDJ-REV1_MIDI_Message_List_E1.pdf) |
| DDJ-SB3 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-SB3/DDJ-SB3_MIDI_Message_List_E1.pdf) |
| DDJ-FLX6 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-FLX6/DDJ-FLX6_MIDI_message_List_E1.pdf) |
| DDJ-GRV6 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-GRV6/DDJ-GRV6_MIDI_Message_List_E1.pdf) |
| DDJ-800 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-800/DDJ-800_MIDI_Message_List_E1.pdf) |
| DDJ-1000 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-1000/DDJ-1000_MIDI_Message_List_E1.pdf) |
| DDJ-FLX10 | [PDF](https://downloads.support.alphatheta.com/software_info/dj-controllers/DDJ-FLX10/DDJ-FLX10_MIDI_Message_List_E1.pdf) |
| Denon MC4000 | [In its manual](https://cdn.inmusicbrands.com/denondj/MC4000/MC4000-User-Guide-v1.2_00.pdf) |
| Reloop Beatmix 2 and 4 | [PDF](https://www.reloop.com/media/custom/upload/Reloop-bm2_4_midi_map.pdf) |
| Reloop Mixon 4 | [PDF](https://www.reloop.com/media/custom/upload/Reloop-Mixon4_MIDI-Map.pdf) |
| Hercules Inpulse 200, 300, 500 | On the [maker's support site](https://support.hercules.com). Not opened: it refuses automated reading |
| Numark Mixtrack Pro FX, Platinum FX | None found. An owner has to write the numbers down |
| Traktor S2, S3, S4 MK3 | They send HID, not MIDI. The S2 MK3 [can be switched to MIDI](https://support.native-instruments.com/support/solutions/articles/69000879412-traktor-switching-your-kontrol-s2-mk3-to-midi-mode) |

## What goes wrong elsewhere

From about 20 reports to openDJ, which has over 200 controllers. Try these first:
- keys that work once or stay down ([789](https://github.com/openwave-studio/opendj/issues/789), [1289](https://github.com/openwave-studio/opendj/issues/1289))
- the knob for songs, and Back ([2002](https://github.com/openwave-studio/opendj/issues/2002), [1586](https://github.com/openwave-studio/opendj/issues/1586))
- lights ([1823](https://github.com/openwave-studio/opendj/issues/1823)) and the modes of the pads ([1806](https://github.com/openwave-studio/opendj/issues/1806))
- how the wheel feels ([803](https://github.com/openwave-studio/opendj/issues/803))
- a knob that waits for the value on the screen looks broken ([1787](https://github.com/openwave-studio/opendj/issues/1787)). Here a line at the top says which way to turn it.

What works there: their testers fill in a short form, are fixed first, and are thanked by name.
