# User guide

[Italiano](../guida.md) · **English**

Everything L6max Extended 1.8 adds to the mixer, in the order you will need it. The guides to [OCTO](octo.md),
[GRANA](grana.md), the [sequencer](sequencer.md) and the [editor](editor.md) have the details.

From 1.7 the firmware comes in **two languages**. This guide uses the names of the English one. If your mixer runs the Italian
one, the [glossary](#glossary) at the end has the most common names. The two sound the same and read the same files: to change
language just install the other one.

1. [Installing](#installing) · 2. [The first five minutes](#the-first-five-minutes) · 3. [Whose encoders are they](#whose-encoders-are-they)
4. [Effects](#effects) · 5. [Samples and pads](#samples-and-pads) · 6. [Scenes](#scenes) · 7. [OCTO and GRANA](#octo-and-grana)
8. [Sequencer](#sequencer) · 9. [LFOs](#lfos) and [filters](#channel-filters) · 10. [Stereo AUX](#stereo-aux) · 11. [Recording and overdubbing](#recording-and-overdubbing)
12. [Looper](#looper) · 13. [MIDI](#midi) · 14. [44.1 kHz](#441-khz) · 15. [Editor](#editor) · 16. [Troubleshooting](#troubleshooting)

## Installing

1. Build `L6max.bin` from Zoom's 1.10 firmware with `LINGUA=en` (see the [README](../../README.en.md#building-the-firmware)) and copy it to the
   root of a microSD card formatted by the L6max.
2. Copy `OCTO02.BIN` and `GRANA02.BIN` there too, from the [`banchi`](../../banchi) folder: twenty ready sounds for each
   instrument. They leave your own sounds alone.
3. GRANA's presets need eight samples: `python3 scripts/campioni-grana.py FOLDER` makes them, then copy them into
   `SOUND_PAD/COMUNE`.
4. On the mixer: **Menu → System → Firmware → Firmware Update → Execute**, then switch off and on again. REC blinks for about
   a minute. When it is done the mixer shows **1.45**.

To go back, do the same with Zoom's own 1.10 `L6max.bin`.

## The first five minutes

1. **An effect.** Press EFX and choose Spring: the display shows SCIA. Raise the EFX send of a channel. Tap the time on **TAP**,
   then hold it for half a second and turn encoder 8 (ECHO > REV): it goes from delay only to reverb only.
2. **A synth.** Turn channel 8 down. **Menu → GRANA → On**, or OCTO, then turn it up slowly. Press AUX 1, choose a
   preset with encoder 1 and load it by turning encoder 2 to the right.
3. **The pads.** Copy your WAV files into `SOUND_PAD/COMUNE`, assign them in **Menu → Sound Pad → Sound Assign**, then hold
   SCENE A: those pads now belong to it.

## Whose encoders are they

The eight encoders serve the mixer, the effect or the synth. The display tells you when that changes.

| To adjust | Do this | The display shows |
| --- | --- | --- |
| the mixer | press LEVEL, PAN or an EQ button | |
| the effect | from one of those pages hold **TAP** for half a second | EDIT / SCIA |
| OCTO or GRANA, when on | press SUB MIX, EFX, AUX 2 or AUX 1 | EDIT GRANA |
| the SUB MIX, EFX and AUX sends while a synth is on | press **TAP** on that page | ENCODER / MIXER |

- **Hold SUB MIX** (0.7 s) to go to the synth, from any page: if it is off, the one you used last goes on; if it is already on, its first page
  opens and the sound is left alone. The display says OCTO or GRANA. If you are already on its pages keep holding: at **1.5 s** it changes to the
  other one. To switch it off use the menu.
- From the effect to the synth, just press one of the synth's four buttons.
- With GRANA, pressing the same button again moves to its next page.
- The same gesture leaves the effect. It keeps sounding.
- CORALE and ORBITAL have no time to tap: there a short press of TAP is enough.

## Effects

One effect runs at a time. Hall, Delay, Echo and AI NR are the stock ones. You choose what goes in the other two places:

- **Menu → Mixer → Room effect**: TIMELAG, CORALE, Original Room or **All**;
- **Menu → Mixer → Spring effect**: SCIA, ORBITAL, CORO DELAY, Original Spring or **All**.

With **All** the effect button goes through each of them, the stock one included, with the name on the display.

| Effect | What it is |
| --- | --- |
| **TIMELAG** | long tape delay, up to 3.4 seconds. With HOLD the loop stays |
| **CORALE** | light chorus into a reverb |
| **SCIA** | delay running into a dense reverb |
| **ORBITAL** | bands moving around the stereo field, Doppler, rotary, phaser and flanger |
| **CORO DELAY** | chorus in front of a digital delay |

**TAP** with TIMELAG, SCIA and CORO DELAY:

- **short taps** set the time, as with Zoom's Delay and Echo; the button blinks at that time and the display shows ms and
  **BPM**. Turning the encoder shows ms only;
- **held for half a second**, it gives the encoders to the effect; again, and they go back to the mixer.

The controls:

| Encoder | TIMELAG | SCIA | ORBITAL |
| --- | --- | --- | --- |
| 1 | TIME 20–3400 ms | TIME 20–2000 ms | MODE (DEEP … XJET) |
| 2 | REPEATS 0–100 % | REPEATS 0–100 % | RATE |
| 3 | TONE | ECHO TONE | SPREAD |
| 4 | WEAR (wow and flutter) | DECAY | EQ AMT |
| 5 | SATURATION | DAMPING | MOTION |
| 6 | STEREO: STRAIGHT / PING-PONG | SIZE 50–150 % | DEPTH |
| 7 | WIDTH 0–50 % | MODULATION | SWEEP |
| 8 | HOLD (goes off when you change effect) | ECHO > REV (0 = delay only, 100 = reverb only) | PEAK EQ |

ORBITAL: MIX is fixed at 100% (the dry sound stays on the channel), Q at 650.

| Encoder | CORALE | CORO DELAY |
| --- | --- | --- |
| 1 | CHORUS 0–100 % | CHORUS 0–100 % |
| 2 | RATE of the chorus 0.1–3 Hz | RATE of the chorus 0.1–3 Hz |
| 3 | DECAY | TIME 20–3000 ms |
| 4 | DAMPING | REPEATS |
| 5 | SIZE 50–150 % | TONE |
| 6 | PRE-DELAY 0–250 ms | LOW CUT |
| 7 | LOW CUT | STEREO: STRAIGHT / PING-PONG |
| 8 | MODULATION of the reverb | DRY CHORUS: the chorus outside the echoes too |

The values stay after power-off, and every scene keeps its own (HOLD excluded). They are in `EFFETTI.TXT`, in the root of the
microSD card: without a card they last while the mixer is on. The [editor](editor.md) sets them too.

**Every recording remembers its effect.** Zoom saves the mixer in the recording's folder and puts it back when you select it, or at
power-on if it is the one in the foreground; but for Room and Spring it only writes the place. Beside its file there is now our own
`EFFETTI.TXT`, with the effect and its values: a recording made with SCIA comes back with SCIA. Old ones get it the first time you
leave them for another; until then they open Room or Spring with whatever effect is there at that moment.

**If the processor cannot run** the effect and a synth together, the effect stops (PAUSED) and comes back by itself a
couple of seconds after there is room again (RESUMES). **Menu → GRANA (or OCTO) → Processor** shows the load.

## Samples and pads

The pads and GRANA read the same files, from five folders of the microSD card: **`SOUND_PAD/COMUNE`** (common), the right place
for new samples, and the stock `PAD1`–`PAD4`. The mixer makes one alphabetical list of them, a thousand files at most.

- Other folders and subfolders are not seen: to group sounds use the start of the name (`DRONE 01`, `VOICE 01`).
- Give every file a different name. Moving one between those folders is fine, renaming it is not: scenes and presets lose it.
- The pads need WAV files at the mixer's sample rate; GRANA reads any rate. The [editor](editor.md) converts MP3, M4A, FLAC, OGG and
  WAV.

In **Menu → Sound Pad**:

| Item | What it does |
| --- | --- |
| **Sound Assign** | each pad's sample |
| **Play Mode** | One-shot, Loop, Hold and **Pause** |
| **Pad EFX, fade** | encoders 1–4: the pads' EFX sends; 5: which pad the fades belong to; 6 and 7: fade in and fade out, up to 5 s; 8: one at a time. TAP to leave |
| **Pads together** | Normal, or One at a time: the new pad comes in while the other fades |
| **Pads per scene** | On or Off |
| **Pads on change** | what a playing pad does when the scene changes: Stop, Fade, or Fade, restart (with the new sample) |

**Pause**: a click starts it, the next one pauses it, the one after resumes from there when you let go. Hold for 1.3 seconds to
rewind.

## Scenes

- **Hold SCENE A–D** to save, **press** to recall.
- A scene keeps the mixer, the effects chosen for Room and Spring, the values of our effects, both LFOs and the four pads (sample, volume, mode, fades, EFX
  send, one at a time).
- The pads are only saved when you hold **the scene you are in**. If you are in A and hold B, B gets the mixer, effect and LFOs
  but keeps its own pads: the display says PAD SCENE B, NOT COPIED. The same goes for the first scene after
  power-on, if it already has pads of its own. To store them: press the scene, set the pads, then hold it.
- OCTO and GRANA presets and the sequencer's patterns are not part of a scene.
- The pad table is `SOUND_PAD/SCENEPAD.TXT` on the card, and can be edited on a computer: `A1=COMUNE/RAIN.WAV` is scene A, pad 1.

## OCTO and GRANA

Two instruments inside the mixer, one at a time, on **channel 8**: its fader, pan, EQ, sends, LFO and recording are theirs. Turn
channel 8 down before switching them on; it must use the input, not USB. They are off every time the mixer starts.

- **[OCTO](octo.md)**: a drone synth with four voices that modulate each other, a filter, a double delay and distortion.
- **[GRANA](grana.md)**: a granulator with four layers. Each layer is a sample, a take recorded on the spot or a live channel.

| Button | OCTO | GRANA |
| --- | --- | --- |
| SUB MIX | level and tuning of the voices | layers: sound and volume; pitch and pan; start and area |
| EFX | modulation, shape, filter, LFO | grains; engine |
| AUX 2 | attack, release, delay, distortion | shape and filter; two LFOs |
| AUX 1 | presets, banks, HOLD | presets, banks, HOLD; sampler |

**MUTE**, on these pages, tells the name and value of the encoder below it without changing it; held for a second on
GRANA's layer pages it turns the layer off or on, with a red lamp. The channels' mute lamps are not shown there. To mute a channel go to PAN, LEVEL or EQ.

**HOLD** on: they sound by themselves. Off: they only sound with a MIDI keyboard or the editor's.

**Presets**, on the AUX 1 page: encoder 1 chooses, 2 to the right loads, 3 to the right for five clicks saves, 4 clears the same
way, 5 and 6 write the name, 7 changes bank. Every bank is a file on the card: sixteen banks of thirty-two slots.

## Sequencer

One line of up to 64 steps, a note or a chord each, for OCTO, GRANA and MIDI OUT. **[Full guide](sequencer.md)**

- **Hold LEVEL** to open it (or Menu → Sequencer → Open), **press LEVEL** to leave: it goes on playing. PLAY/STOP starts and stops it, TAP beats
  the tempo, SCENE A–D choose which eight steps are under the encoders.
- SUB MIX: notes, then chords. EFX: gate, then velocity. AUX 2: probability, then ratchet. HIGH, FREQ, MID, LOW: a CC per step. AUX 1:
  common values, swing and arpeggio, patterns.
- **Menu → Sequencer**: outputs, clock, common or pattern's tempo, TAP, follow steps. The **delays in time** are in Menu → Mixer.
- **Hold SUB MIX** to go to the synth, which goes on if it was off; the sequencer keeps playing. Hold LEVEL to go back to the sequencer.
- It has its own tab in the editor.

## LFOs

**Hold HIGH** (0.7 s), or Menu → Mixer → LFO 1 / LFO 2, to open their page: 1 destination, 2 channel, 3 shape, 4 speed, 5 sync, 6 depth.
**Press HIGH** to go to the other LFO; hold it again, or press TAP or another button, to close the page. The LFOs keep running.

- **The display** shows the wave, a dot where it is now, what it moves, its time and depth. If the other LFO is active too, its number is on
  the right with a dot that moves. At the bottom, when needed, why it is not heard (FILTER OFF, for example).
- **The MUTE buttons** say the name and value of the encoder below them without changing it. HIGH's lamp blinks while the page is open.
- With the sequencer open holding HIGH does nothing: it is a CC page there. The menu still opens the page.
- It moves the pan, level, AUX, EFX, **filter** or EQ of a channel, MASTER and SUB OUT, or the effect's parameters (channel set to EFFECT).
- **QUAD SUB** and **QUAD AUX** move a channel around four speakers, **HEX** around six: MASTER in front, AUX at the sides, SUB OUT behind.
- With the channel on **GRANA** its four layers turn; encoder 7 says how they follow one another.
- It moves around the value you set and never changes it: at depth 0 everything is back where it was.
- A send or a level at zero stays at zero. Two LFOs on the same destination add up.
- With SYNC it follows the sequencer or the MIDI clock, from 1/16 triplets to 8 bars, triplets and dotted ones included. At depth 0 it is off.
- The editor sets all of them, those of each scene too.

## Channel filters

A filter for each channel, as on a DJ mixer. **Hold FREQ** (0.7 s) to turn them all on or off; while they are on FREQ's lamp blinks, on
any page.

On the FREQ page, with the filters on:

- **the encoders** are the cutoff. In the middle there is no filter. To the left it takes the highs away (LP), down to silence at the end; to the right the lows (HP);
- **the MUTE buttons** put the filter on their channel or take it away: lamp on = filtered. The first time no channel has it.

On the other pages the MUTE buttons are the usual ones and the filters go on.

- **Menu → Mixer → Filter**, for every channel: **Resonance** Light, Medium or Strong; **Travel** Normal, Quick or Snappy, that is how soon it
  bites as you leave the middle. The ends stay the same.
- Turning them all off keeps channels and cutoffs for the next time. The mid frequency stays as set; to change it turn the filters off.
- **Scenes**: holding SCENE saves channels and cutoffs, not the main switch, which is only yours. The filters are off when the mixer starts.
- **Recording**: the MASTER track takes the filter, the channels' own tracks stay clean.
- With the sequencer open FREQ is its CC page: the filters go on, but leave with LEVEL to touch them.
- An LFO can move the cutoff: destination **FILTER**. With SYNC it keeps time.

## Stereo AUX

**Menu → Mixer → AUX mode → Stereo AUX**: AUX SEND 1 becomes the left and AUX SEND 2 the right. In AUX 1 the encoder is the send,
in AUX 2 it is the channel's pan inside that send. With Mono AUX everything is as in the stock firmware.

## Recording and overdubbing

OCTO and GRANA are recorded on track 8 (GRANA on the MASTER track with its direct outputs, the first two layers only).

**They are not heard during playback**, like everything else connected to the channels: the recorded tracks take the place of
the inputs. To add parts use Zoom's **BOUNCE**: press BOUNCE, the eight tracks become one stereo track, then press REC and you
hear it while you record. Recording again without a bounce erases the tracks.

## Looper

**Menu → Looper**, by derekstavis: four audio or MIDI parts, the first one sets the length. On its own screen SCENE A–D mute the
parts. [Instructions](https://github.com/derekstavis/zoom-l6-hacks/tree/main/patches/looper).

## MIDI

- **OCTO and GRANA** listen to the MIDI IN jack and to USB (the Mixer Control port), on channel 8 to begin with. Change it in
  **Menu → OCTO → Hold, MIDI** or **Menu → GRANA → Outputs, MIDI**.
- **The mixer from the MIDI IN jack**: **Menu → Mixer → Mixer by MIDI IN → On**. It starts off.
- **MIDI OUT is the sequencer's.** Stock, the mixer also sends a note for each pad that plays (60, 62, 64, 65), a CC for each knob and the scene
  changes there, and a synth on that jack takes them for its own. If you need them: **Menu → Sequencer → Mixer to MIDI OUT → Yes**. USB always has
  them.
- **Long SysEx messages** go from MIDI IN to USB whole.

## 44.1 kHz

**Menu → System → Sample Rate → 44.1kHz → Yes**: the mixer switches off and, once on again, works entirely at 44.1. At that rate
the pads and the recorder only read 44.1 kHz files.

## Editor

Open the [editor](https://mongio.github.io/Editor-Lab/en/) in Chrome or Edge, connect the L6max over USB and press **Connect**,
with the mixer on its main screen. Mixer, pads, settings, OCTO, GRANA, sequencer, presets and banks. [Editor guide](editor.md).

## Troubleshooting

| What happens | Why, and what to do |
| --- | --- |
| OCTO or GRANA silent | HOLD is off and no notes arrive; channel 8 is down or set to USB; the recorder is playing |
| GRANA starts from the preset DAL VIVO | the `GRANA ….WAV` samples are missing from `SOUND_PAD/COMUNE` |
| PAUSED on the display | the processor is full: the effect comes back by itself, or choose a lighter one |
| The encoders do not move the mixer | they belong to the effect or the synth: TAP. To the sequencer: LEVEL |
| PAD 1 / FILE MISSING | that scene's sample is no longer on the card |
| A pad does not take a file | the WAV is not at the mixer's sample rate |
| SET SUB-MIX | the chosen output needs the SUB OUT switch on SUB-MIX |
| A synth on MIDI OUT gets stuck with the pads | it gets the pads' notes too: Menu → Sequencer → Mixer to MIDI OUT → No |
| The editor does not connect | leave the mixer's menus and press Connect; otherwise choose the ports in the MIDI ports tab |
| A phone records silence | turn up the mixer's main output |

## Glossary

With the Italian firmware. The names of effects, presets and patterns are the same in both.

| On the display | Meaning | On the display | Meaning |
| --- | --- | --- | --- |
| Acceso / Spento | on / off | Processore | processor load |
| Attacco / Rilascio | attack / release | Presa | take (a recording) |
| Banco / Posto | bank / slot | Risonanza | resonance |
| Canale / Tutti | channel / all | Salva / Carica / Svuota | save / load / clear |
| Congela | freeze | Passo, passi | step, steps |
| Durata | gate | Accordi | chords |
| Densità / Dimensione | density / size | Strato, strati | layer, layers |
| Deriva | drift | Suono, nessun suono | sound, no sound |
| Forma | shape | Tempo | time, or tempo |
| Ingresso / Uscite | input / outputs | Velocità / Profondità | speed / depth |
| Motore | engine | Voce, voci | voice, voices |
