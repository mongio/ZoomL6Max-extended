# HTML editor

[Italiano](../editor.md) · **English**

A single file, `editor/l6max-editor-en.html`, with no external libraries. It works in Chrome and Edge with WebMIDI (it needs the
SysEx permission), on Android too. It is made for 1.8 (the mixer shows 1.45) and also works with older versions; with 1.3
the OCTO and GRANA pages stay off.

If your mixer runs the Italian firmware, hover over a knob to see what the mixer calls it.

## Connecting

1. Connect the L6max over USB and open the editor in Chrome.
2. Leave the mixer on its main screen, not in a menu.
3. Press **Connect** and allow SysEx.

For the mixer, OCTO and GRANA the mixer's screen does not matter; the pads and the settings need the main one. If the mixer
switches off and on, for example to change sample rate, the editor connects again by itself. If the ports are not recognised,
choose them in the **MIDI ports** tab: *Mixer Control* for CCs and notes, *Editor* (the third one) for SysEx.

## Tabs

- **Mixer**: 8 channels (EQ, sub-mix, AUX 1/2, EFX send, pan, level, mute), scenes A–D, effect type, CH5/CH6 MONO, USB,
  compressor. The values are read from the mixer when you connect and follow what you do there, scenes included.
- **Pads**: the pads of every scene (see [below](#pads-per-scene)), MIDI note and clock sync. With firmware older than 1.45: file, mode, level and play of the pads as they are.
- **Prepare samples**, on the same tab: converts MP3, M4A, FLAC, OGG and WAV into 24-bit WAV at the mixer's rate, inside the browser.
  The files go to your downloads, or straight into the folder you choose (with the card open on the computer, `SOUND_PAD/COMUNE`).
- **Open the mixer's microSD**: the card appears on the computer like a USB stick, without taking it out. It is Zoom's USB File Transfer, driven from
  here. The mixer refuses while it records. When you are done, eject it from the computer and press *Ejected: back to the mixer*: the editor connects again
  and reads the files. While it is open the mixer can neither read nor write the card, so what you change meanwhile in effects, scenes and presets may be
  lost.
- **Pads per scene**: only there with firmware older than 1.45, and only useful with the stock one.
- **Effects**: the effect in use, *all* for Room and Spring, every value of our effects (from firmware 1.34), the delays in time with the sequencer and the two parameters of
  each stock effect.
- **Channel filters** (1.46), on the Mixer tab: the main switch, the resonance and, above each channel, its button and cutoff.
- **LFO** (1.46): the two LFOs as they are now and those of each scene, with *Copy these LFOs into*. A scene without its own leaves the ones there are.
- **OCTO**, **GRANA** and **Sequencer**: see below.
- **Settings**: battery, auto power off, recorder mode, MIDI, monitor and sub-out points, mix-minus, USB audio mode, AUX
  pre/post, date and time. The sample rate can only be read.
- **CC map** and **Log** (the MIDI traffic, which you can copy).

From firmware 1.36 **the mixer's display shows what you change from the editor**, as when you turn an encoder: channels, effects and
their values, OCTO and GRANA on or off with their parameters. For channels it also gives the number (`CH 3 LEVEL`). Nothing appears
while a menu is open on the mixer. Pads, scenes and settings have no text.

### OCTO and GRANA

- All the knobs in the order of the encoders, with the mixer's button next to the title. Drag them up and down (finer with
  Shift), or use the arrow keys, or the wheel once selected; double-click goes back to the preset's value. Turn them on the mixer
  and they move here, turn them here and the mixer's rings move.
- On and off, HOLD, MIDI channel and, for GRANA, outputs, pads as layers and input level. The processor load is the mixer's own.
- GRANA's **layers**: the sound (live channel or file, from the card's list), mute, freeze, record, save the take, and the
  starting point of long files.
- A **keyboard** for the mouse, your fingers or the computer keys (A W S E D …), on the instrument's MIDI channel.
- **Presets and banks**: a click loads; drag a slot onto another to swap them, with Alt to copy. Save, rename, copy from bank to
  bank, undo the last write. A bank can be exported and imported as a `.BIN` file, the same one the card holds. An empty bank can
  take the twenty ready sounds.

### Sequencer

From firmware 1.7, in either language. Changes work both ways, as for the synths.

- **Steps**: choose what to see (note, chord, gate, velocity, probability, ratchet, the four CCs), then drag notes and chords up or down, or
  draw the bars, across several steps too. The right mouse button puts a value back to its start. The number at the top of a step plays, mutes or skips it.
- Below there is the chosen step with everything it has, then the values of AUX 1 and the options of Menu → Sequencer (from firmware 1.43).
- **Shift**, **Double**, **Clear the steps** and **Undo**. Keyboard: arrows, space bar for start and stop, Ctrl+Z.
- **Patterns**: the same panel as the presets, with banks exported and imported as `SEQ….BIN` files.
- Start and stop, and which synth is on.

The message format is described in the [Italian page](../editor.md#i-messaggi-nostri).

## Pads per scene

From firmware 1.45, in the Pads tab. At the top choose **Scene A–D**, or **Now** for the pads as they are at this moment.

- **For each pad**: sample, mode (One-shot, Loop, Hold, Pause), level, fade in, fade out, effect send. **Pads together**: Normal or One at a time.
- **It saves by itself** on the microSD card, in `SOUND_PAD/SCENEPAD.TXT`. If you change the scene that is active on the mixer, you hear it at once.
- **Leave as it is**: recalling the scene does not change that pad. **No sample**: the pad stays empty.
- **A scene never saved on the mixer**: prepare its pads, then hold its SCENE button. The pads you prepared stay.
- **Copy these pads into** another scene, from a scene or from Now.
- **A WAV at another sample rate**: the editor offers to convert it on the mixer, into a copy or in place of the original. Long files take time.
- **Play** and **Stop** are for the pad as it is now, so they only show in Now and in the active scene. Stop uses the fade out.
- While the mixer records the pads cannot be changed. What you change on the mixer is updated here by itself.
