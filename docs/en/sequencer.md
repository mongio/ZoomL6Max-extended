# Sequencer

[Italiano](../sequencer.md) · **English**

From 1.7. One line of up to 64 steps, a note or a chord each, for OCTO, GRANA and MIDI OUT. The names are the ones of the English firmware.

## In and out

- **To open it: hold LEVEL** (about 0.7 s), or Menu → Sequencer → Open.
- **To leave: press LEVEL.** If it is playing, it goes on. To stop it press PLAY/STOP before you leave, or go back in.

With the sequencer open:

- **PLAY/STOP** starts it from step 1 and stops it. REC stays with the recorder.
- **TAP** beats the tempo; its light follows it. It can be left to the effect: see [the menu](#the-menu).
- **SCENE A–D** choose the eight steps under the encoders: 1–8, 9–16, 17–24, 25–32; pressed again 33–40, 41–48, 49–56, 57–64.
- **Hold SUB MIX** (0.7 s) to go to the pages of OCTO or GRANA; if they are off, the one used last goes on. The sequencer keeps playing; hold LEVEL
  to go back to it.
- **PAN** stays with the mixer. Everything else goes back to the mixer when you leave.

## The display

- **Top**: play or stop, step and length, tempo (EXT with an external clock), the chord that sounds. When you turn an encoder, its value.
- **Middle**: the eight steps, one below each encoder, with their **numbers**: you always see which steps you have in your hands, that is
  which SCENE. The dashes are the notes; on the pages of values there is a bar. The step that sounds
  is inverted, a muted one is grey, a skipped one is an X, a dot is beyond the length.
- **Bottom**: all 64 steps, with a line under the eight you are looking at.

## The steps

An encoder per step. Pressing the same button again opens its second page.

| Button | First | Again |
|---|---|---|
| SUB MIX | note | chord |
| EFX | gate, 5–99 % or LEGATO | velocity |
| AUX 2 | probability | ratchet, 1 to 8 hits |
| HIGH, FREQ, MID, LOW | a CC each | |

- **Gate and velocity** follow the common value until you touch them (empty bar, `*` beside the number). Turned all the way to the left they
  follow it again.
- **CC**: `---` = the step sends nothing. They start as 74 cutoff, 71 resonance, 73 attack, 72 release.
- **MUTE, short press** = muted step (light on), **held** = skipped (light blinking); again, and it plays. A muted step still sends its CCs.

## AUX 1

| Encoder | COMMON | ARP, CC | PATTERN |
|---|---|---|---|
| 1 | length, 1–64 | swing, straight or 51–75 % | choose |
| 2 | division, 1/1 to 1/32 with triplets | arpeggio: off, up, down, up and down, random | load |
| 3 | tempo, 10–300 BPM | arpeggio rate | save (5 clicks) |
| 4 | scale (16) | common velocity | clear (5 clicks) |
| 5 | root | CC number of HIGH | name: position |
| 6 | inversions: fixed or auto | CC number of FREQ | name: letter |
| 7 | common gate | CC number of MID | bank |
| 8 | transpose, ±24 semitones | CC number of LOW | |

- **Arpeggio**: the notes of the chord one at a time. IN THE STEP fits them all in the step; with 1/8 … 1/64 they go round at that rate as
  long as the step lasts. Ratchet doubles it, triples it and so on.
- **Smooth CCs** (in the menu): the value slides to the one of the next step.
- **Swing**: how late the second step of every pair comes.

## The menu

What you choose once is in **Menu → Sequencer**, not under the encoders.

| Item | Choices |
|---|---|
| Open | as holding LEVEL |
| Tempo | **Common**: the general one, whatever pattern you load. **Pattern's**: loading a pattern brings its own |
| TAP | **On**: on the sequencer's pages it beats the sequencer's tempo. **Off**: there it beats the effect's time, as on the rest of the mixer |
| Follow steps | **Yes**: the eight steps under the encoders are always the ones that sound |
| Output | internal, MIDI OUT, both |
| Mixer to MIDI OUT | **No**: only the sequencer's notes, CCs and clock leave the jack. **Yes**: the pads' notes, the knobs and the scenes of the mixer too, as stock |
| MIDI channel | 1–16 |
| Clock | internal, external |
| Send clock | yes, no |
| MIDI notes | 4 at most, all |
| CC | stepped, smooth; saved with the pattern |

- **The tempo is always saved with the pattern**, with Common too. Patterns saved before 1.43 have none and keep the one there is.
- **Nobody changes the sequencer's tempo** but you and the external clock. The delays follow it, never the other way round.
- **Delays in time** is with the effects, in **Menu → Mixer**: Off, or 1/32 triplet to 1 bar, with triplets and dotted ones. TIMELAG, SCIA and CORO DELAY take
  their time from the sequencer. It also works while the sequencer is stopped, and with the external clock. A time too long for the effect is halved (1/2 at 40 BPM
  becomes 1/4 on SCIA). The effect's TIME no longer turns, and TAP only shows it. After power-on it starts when you open the sequencer or a synth.
  Zoom's Delay and Echo stay as they are.
- **Follow steps**: while you turn an encoder, or after SCENE, the page waits a second and a half before it moves.

## CCs inside the mixer

OCTO and GRANA receive the same CCs, whatever the channel. 74, 71, 73 and 72 move filter, resonance, attack and release; the others are the ones
listed in [octo.md](octo.md) and [grana.md](grana.md). The sound stays at the last value: load the preset again to go back.

## Chords

43 of them. At most 4 notes inside the mixer, up to 6 on MIDI OUT.

- NOTE, OCTAVE, FIFTH
- MAJOR, MINOR, SUS2, SUS4, DIM, AUG
- 6, m6, 7, MAJ7, m7, m MAJ7, m7 b5, DIM7, 7 SUS4
- ADD9, m ADD9, 9, MAJ9, m9, 6/9
- 11, m11, MAJ7 #11, 13, MAJ13, m13
- 7 b9, 7 #9, 7 b5, 7 #5
- FOURTHS, FIFTHS, TRISTAN, MYSTIC, WHOLE TONE, CLUSTER
- TRIAD, SEVENTH, NINTH: they follow the scale. With CHROMATIC they use the major scale of the root.

The notes of the steps are always in the scale; the named chords are not. **INVERSIONS AUTO** chooses the inversion that moves the voices least,
without leaving the register you wrote.

## Clock

- **Internal**: sends Start, clock and Stop on MIDI OUT. Synced LFOs and GRANA follow the sequencer.
- **External**: follows Start, Continue and Stop from MIDI IN or from the computer (the MIDI port). After power-on open the sequencer once, then
  it follows even when closed. PLAY starts at the next clock.

The notes leave from the MIDI OUT jack, not over USB. During a long SysEx from the computer to MIDI OUT the notes wait for its end.

## Patterns

Sixteen banks of 32 on the microSD card: `SEQ.BIN`, `SEQ02.BIN`… with a `.BAK` copy. The first five are examples: INIZIO, QUATTRO, NEBBIA, PENTA,
IN SCALA. The items of the menu are the same for all patterns, but *CC*.

## The editor

The [editor](editor.md#sequencer) has a tab for it: draw the steps, set everything AUX 1 has, copy patterns, export and import banks.

## Tried and not

- **On the real mixer**: notes, chords, clock and MIDI OUT.
- **Measured in the emulator**, with the real firmware: gate, velocity, probability, ratchet, swing, arpeggio and CCs, read on MIDI OUT and inside
  OCTO and GRANA; 4000-byte SysEx messages from MIDI IN or the computer while it plays, those from the computer to MIDI OUT not always whole when it is very busy; saving and restarting; random commands. Holding SUB MIX and the editor's tab only
  there.
