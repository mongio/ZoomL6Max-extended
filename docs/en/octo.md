# OCTO inside the L6max

[Italiano](../octo.md) · **English**

A four-voice drone synth that sounds on **channel 8** in place of its input. It is the lighter sibling of
[OCTO for the M-VAVE FM-1](https://github.com/mongio/OCTO-FM1), with the engine rewritten for the mixer's processor.

Four free generators in two pairs that modulate each other, then a resonant low-pass filter, a crossed double delay and
distortion. Level, pan, EQ, sends, LFO, scenes and recording (TRACK08) are those of channel 8. The names are the ones
of the English firmware.

## Switching it on

1. Turn channel 8 down. It must use the input, not USB.
2. **Menu → OCTO → On**, then turn it up slowly. It starts from the last preset you used. If it is the synth you used last, **hold SUB MIX**
   (0.7 s) instead.

OCTO is off every time the mixer starts. While it is on, whatever is connected to channel 8 is not heard.

## The buttons

With OCTO on, four buttons belong to it. **LEVEL, PAN, LOW, MID, FREQ and HIGH stay with the mixer.**

| Encoder | SUB MIX: voices | EFX: tone | AUX 2: time and space | AUX 1: presets |
| --- | --- | --- | --- | --- |
| 1 | level 1 | MOD voices 1-2 | attack | choose (1–32) |
| 2 | level 2 | MOD voices 3-4 | release | load |
| 3 | level 3 | MOD source | glide | save |
| 4 | level 4 | shape | drift | clear |
| 5 | tuning 1 | filter | delay time | name: position |
| 6 | tuning 2 | resonance | delay | name: letter |
| 7 | tuning 3 | LFO on the filter | distortion | bank (1–16) |
| 8 | tuning 4 | LFO speed | width | HOLD |

- **TAP** on those four buttons gives the encoders to the mixer, for the SUB MIX, EFX and AUX sends. TAP again on SUB MIX, AUX 2
  or AUX 1 gives them back to OCTO. TAP light on = OCTO.
- On the other buttons, and on EFX when it belongs to the mixer, TAP does its usual job (effect editor, tap tempo).
- **MOD source**: PARTNER, the other voice of the pair; OTHER PAIR; ALL, all the others.
- **Tuning**: turned slowly it moves by a tenth of a semitone, faster by more.

## The display

With OCTO's pages open the display shows **one figure for each pair**: voice 1 against 2 on the left, 3 against 4 on the right.

- **Still**: the pair is in tune. Every right interval has its own figure: unison, fifth, fourth, octave.
- **Turning**: the pair beats. The slower it turns, the closer you are. Above a little more than a turn a second it stays at that speed.
- **Knotted**: that is MOD. Shape and MOD source change the drawing as they change the sound.
- **Size**: the level, with attack and release. Voice 1 (or 3) makes it wider, voice 2 (or 4) taller.
- If only one voice of the pair sounds, its wave is there in place of the figure. A voice at level 0 does not even have its name.

The notes are at the bottom, the preset at the top. Turn an encoder and its name and value appear at the top. Press TAP or another button and the
mixer's own screen is back.

## Presets and banks

Sixteen banks of thirty-two slots. **Every bank is a file** in the root of the microSD card: `OCTO.BIN` is bank 1, `OCTO02.BIN`
bank 2, up to `OCTO16.BIN`. To add sounds, just copy a file.

- **Bank**: turn encoder 7. The mixer reads the file when you stop and says how many sounds it holds. The sound you are playing
  does not change until you load another.
- **Load**: choose the slot, turn encoder 2 to the right.
- **Save**: choose the slot, write the name (8 letters), turn encoder 3 to the right for five clicks in a row. The ring fills
  up. **Clear** works the same way.
- While the mixer records, the file is written at STOP; until then a bank with changes cannot be switched.
- Every file has a `.BAK` copy, used if the first one is damaged. HOLD, MIDI channel, bank and last preset are kept in
  `OCTO.SET`. A card that already holds presets is never overwritten when you insert it.

Without files on the card bank 1 has the eight starting sounds. The **ready bank 2** is
[`banchi/OCTO02.BIN`](../../banchi/OCTO02.BIN), and the [editor](editor.md) can load it too:

| Slots | Sounds | |
| --- | --- | --- |
| 1–4 | ABISSO, NEBBIA, TAMPURA, MOTORE | dark drones |
| 5–8 | ALBA, MAREA, VETRO, VOCE | wide chords |
| 9–10 | GONG, LAMIERA | metals |
| 11–12 | TUONO, PULSAR | basses |
| 13–17 | ARCHI, TASTIERA, SOLISTA, PIZZICA, DUB | for a keyboard, with HOLD off |
| 18–20 | VENTO, INSETTI, RADIO | noise and chaos |

## MIDI

From the **MIDI IN** jack, or over USB on the **Mixer Control** port. Channel 8 to begin with; change it in
**Menu → OCTO → Hold, MIDI → MIDI channel** (off, 1–16, all). A channel other than the mixer's is best.

| Message | What it does |
| --- | --- |
| Notes, **HOLD on** | the voices always sound, each key retunes the one touched longest ago |
| Notes, **HOLD off** | each key opens a voice, letting go fades it; four together |
| CC 64, pitch bend, CC 123 | pedal, ±2 semitones, all off |
| Program Change 1–32 * | loads that preset of the current bank |
| CC 0 (Bank Select) 0–15 * | bank 1–16 for the Program Changes that follow |
| CC 20–23, 24–27 * | levels, tunings |
| CC 102–109, 110–117 * | the EFX and AUX 2 pages, in the order of the table |

\* only with a channel chosen, not with "all".

## Processor

**Menu → OCTO → Processor** shows how much OCTO uses, how much all the audio uses and the peak (encoder 8 resets it, TAP
leaves). If the processor is not enough (over 84 %, or several blocks in a row that take too long) the effect stops first, if it
is one of ours: the display shows its name and PAUSED. It comes back by itself a couple of seconds after there is
room again (RESUMES); if it has to stop again soon it waits longer each time. With the stock effects OCTO drops the delay, then
two voices, then pauses, and comes back the same way.

At 44.1 kHz OCTO stays in tune and keeps the same times.

The idea comes from organic synths with paired voices such as SOMA Laboratory's Lyra-8. Code, name and sounds are our own; the
code is in [`patches/strumenti`](../../patches/strumenti/README.md).
