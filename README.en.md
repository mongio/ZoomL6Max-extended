# ZoomL6Max-extended

[Italiano](README.md) · **English**

Custom firmware and editor for the **Zoom LiveTrak L6max** (Zoom firmware 1.10). A personal project by Mario, built on the
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) toolkit (GPL-3.0). Not affiliated with ZOOM. Zoom's
firmware is not in this repository: you build yours from your own `L6max.bin` 1.10.

**[Full user guide](docs/en/guide.md)** · [OCTO](docs/en/octo.md) · [GRANA](docs/en/grana.md) · [sequencer](docs/en/sequencer.md) · [editor](docs/en/editor.md)

From 1.7 the firmware can be built with its menus and display in **English** or in Italian.

## What it adds (version 1.9, the mixer shows 1.48)

| Part | What it does |
| --- | --- |
| **GRANA** | a four-layer granulator on channel 8: samples from the card, takes from the channels or live channels, four engines, waveform and grains on the display |
| **OCTO** | a four-voice drone synth on channel 8, played from the encoders or over MIDI |
| **Preset banks** | sixteen banks of thirty-two slots for each instrument, one file per bank, with twenty ready sounds each |
| **Sequencer** | up to 64 steps with a note or one of 43 chords each, for OCTO, GRANA and MIDI OUT: gate, velocity, probability, ratchet, four CCs per step, swing, arpeggio, 16 scales, its picture on the display |
| **TIMELAG, CORALE** | long tape delay and chorus into reverb, in the Room place |
| **SCIA, ORBITAL, CORO DELAY** | delay into reverb, moving bands with Doppler and rotary, chorus into delay, in the Spring place |
| **Channel filters** | a DJ filter on every channel: low-pass and high-pass, 24 dB per octave, with resonance |
| **Two LFOs** | on pan, level, sends, EQ, filter, MASTER, SUB OUT, effect parameters, or around four or six speakers; free or synced to the clock |
| **Pads** | different ones for every scene, one common sample list, fade in and out, EFX send, a Pause mode, one at a time |
| **Stereo AUX** | AUX 1 and 2 as one stereo send with its own pan |
| **44.1 kHz** | the whole mixer, effects and instruments included (by derekstavis) |
| **MIDI** | long SysEx from MIDI IN to USB, optional mixer control from the MIDI IN jack |
| **Looper** | derekstavis's four-part looper |
| **Editor** | a WebMIDI page for mixer, pads of every scene, settings, OCTO, GRANA, sequencer, presets and banks |

### New in 1.9

- **[A DJ filter on every channel](docs/en/guide.md#channel-filters)**: hold FREQ. Low-pass and high-pass, down to silence, with resonance and travel to choose.
- **[The LFOs](docs/en/guide.md#lfos)** have their own page and display: hold HIGH. They move the filter too, take triplets and dotted times, and the editor sets those of
  every scene.
- **Delays in time** from 1/32 to one bar, now in Menu → Mixer. The sequencer goes from 10 to 300 BPM.
- Fixed: the pads' notes and the knobs' CCs went out of **MIDI OUT** too, and the synth connected there got stuck. Now only the sequencer uses it;
  *Menu → Sequencer → Mixer to MIDI OUT* brings them back.
- Filter, LFO on the filter and MIDI OUT tried on the real mixer; the English texts in the emulator only.

### New in 1.8

- **[Pads of every scene from the editor](docs/en/editor.md#pads-per-scene)**: sample, mode, level, fade in and out, effect send, one at a time, and copies from scene to scene.
- The editor opens **the mixer's microSD card** on the computer.
- **[OCTO's own display](docs/en/octo.md#the-display)**: one figure for each pair of voices, still when they are in tune, turning when they beat.
- The sequencer's options are in **[Menu → Sequencer](docs/en/sequencer.md#the-menu)**: delays in time (TIMELAG, SCIA, CORO DELAY), common or pattern's tempo, TAP on or off, follow steps.
- The display always shows the numbers of the steps.
- **Hold SUB MIX** goes to OCTO or GRANA from any page.
- Fixed: the TAP light flashed twice while the sequencer was playing.
- Tried on the real mixer. Delays in time with an external clock, and the English texts, in the emulator only.

### New in 1.7

- The **[sequencer](docs/en/sequencer.md)**: hold LEVEL to open it. It drives OCTO, GRANA and MIDI OUT, follows an external clock or sends its own, and
  the display shows it while it plays.
- **Hold SUB MIX** to go to OCTO or GRANA, turning on the one used last; held longer, it changes from one to the other.
- The sequencer in the **editor**: draw the steps, copy patterns, export and import banks.
- The firmware **in English** too.
- The sequencer was tried on the real mixer; holding SUB MIX, the editor's tab and the English texts in the emulator, with the real firmware.

### New in 1.6

- The effect button can go through all the effects of Room and Spring, the stock ones included (*Tutti* in the menu).
- Every recording remembers which of our effects it had, with its values.
- TAP sets the time of TIMELAG, SCIA and CORO DELAY and shows the BPM; held for half a second, it gives the encoders to the effect.
- The values of our effects stay after power-off and are saved with the scenes.
- What you change from the editor shows on the mixer's display.
- An LFO can move a channel around six speakers (ESA) and GRANA's four layers around its outputs, which can now be MASTER + AUX too.
- On OCTO's and GRANA's pages a MUTE button tells what the encoder below it does; held for a second it turns GRANA's layer off.
- The editor sets our effects and converts MP3, M4A, FLAC and OGG into WAV.
- Fixed: TIMELAG stayed silent when you came back to it with HOLD on.
- Tried on the real mixer. The six outputs of ESA and of GRANA's layers were measured in the emulator only.

### New in 1.5

- Every effect of ours, GRANA and OCTO are much lighter, with the same sound: SCIA takes a third of the instructions of 1.4.
- Fixed: after turning TIME, SIZE or ECHO > REV, SCIA stayed in its heavy mode until it was chosen again, and could pause.
- If the processor is not enough, the effect stops and comes back by itself.
- From an effect's editor the instrument's buttons go straight to its pages, and the display says whose the encoders are.

Measured on the mixer: SCIA together with GRANA peaks at 73 %. The Italian [README](README.md) lists what was tried on the real
mixer and what only in the emulator.

## Installing the firmware

1. Copy `L6max.bin` to the root of a microSD card formatted by the L6max.
2. On the mixer: **Menu → System → Firmware → Firmware Update → Execute**, then switch off and on again. REC blinks for about a
   minute.
3. To go back, do the same with Zoom's 1.10 `L6max.bin`.

## Building the firmware

You need Rust (rustup) and Zoom's original `L6max.bin` 1.10 (SHA-256 `4e20f92c…`).

```sh
LINGUA=en scripts/build.sh ~/Downloads/L6max_v1.10_E/L6max.bin out
```

The script downloads the toolkit at the tested version, applies `scripts/toolkit.patch`, copies in this repository's patches,
runs the DSP tests and writes `out/L6max.bin`. Without `LINGUA=en` the menus and the display are in Italian.

## Editor

Open [`editor/l6max-editor-en.html`](editor/l6max-editor-en.html) in **Chrome**, or use it
[online](https://mongio.github.io/Editor-Lab/en/). Connect the L6max over USB, leave it on its main screen and press **Connect**.

## Known limits

- Effects only run when selected: the L6max runs one effect at a time.
- OCTO and GRANA presets are not tied to scenes.
- During playback the recorded tracks take the place of the inputs, so OCTO and GRANA are not heard.
- MIDI control of the mixer from the MIDI IN jack has not been tried on the real mixer yet.

## Licence

GPL-3.0-or-later, like the toolkit it is built on. See [LICENSE](LICENSE).
