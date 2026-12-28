# GRANA inside the L6max

[Italiano](../grana.md) · **English**

The [GRANA granulator for the M-VAVE FM-1](https://github.com/mongio/grana-fm1) inside the mixer, with four layers. Each layer
can be a sample from the microSD card, a take recorded on the spot from a channel, or a **live** channel.

It has the FM-1's four engines, two LFOs and presets. It leaves out its effects (the mixer takes care of those), the sequencer
and the arpeggiator. It works at 48 and at 44.1 kHz, always in tune. The names in capitals are the ones on the display, which is
in Italian.

## Switching it on

1. Copy the `GRANA ….WAV` samples into `SOUND_PAD/COMUNE` on the card: the factory presets need them. Without them GRANA starts
   from preset 17, DAL VIVO (live), which uses channel 1.
2. Turn channel 8 down. It must use the input, not USB.
3. **Menu → GRANA → Acceso** (on), then turn it up slowly.

GRANA is off every time the mixer starts. OCTO and GRANA play one at a time: switching one on switches the other off.

## The buttons

Four buttons belong to GRANA. **Pressing the lit one again moves to its next page.** LEVEL, PAN, LOW, MID, FREQ and HIGH stay
with the mixer. **TAP** gives the encoders to the mixer and back, as with OCTO.

| Encoder | SUB MIX 1: layers | SUB MIX 2 | SUB MIX 3 | EFX 1: grains | EFX 2: engine |
| --- | --- | --- | --- | --- | --- |
| 1 | sound 1 | pitch 1 | start 1 | position | engine |
| 2 | sound 2 | pitch 2 | start 2 | area | engine knob 1 |
| 3 | sound 3 | pitch 3 | start 3 | scan | knob 2 |
| 4 | sound 4 | pitch 4 | start 4 | direction | knob 3 |
| 5 | volume 1 | pan 1 | area 1 | size | knob 4 |
| 6 | volume 2 | pan 2 | area 2 | density | window |
| 7 | volume 3 | pan 3 | area 3 | spray | reverse |
| 8 | volume 4 | pan 4 | area 4 | pitch | jitter |

| Encoder | AUX 2, 1: shape | AUX 2, 2: LFOs | AUX 1, 1: presets | AUX 1, 2: sampler |
| --- | --- | --- | --- | --- |
| 1 | attack | LFO 1 shape | choose (1–32) | the layer you work on |
| 2 | release | LFO 1 rate | load | input (channel 1–8) |
| 3 | filter | LFO 1 depth | save | freeze the layer |
| 4 | resonance | LFO 1 destination | clear | record (right starts, left stops) |
| 5 | stereo | LFO 2 shape | name: position | save the take to the card |
| 6 | jump | LFO 2 rate | name: letter | section of long files |
| 7 | restart | LFO 2 depth | bank (1–16) | input level |
| 8 | tempo | LFO 2 destination | HOLD | freeze all |

The engines are CLASSICO (classic), STIRAMENTO (stretch), FORMANTI (formants) and RISONATORE (resonator). Their four knobs:
rhythm, chaos, intervals, glissando; speed, blur, harmonics, drift; formant, width, breath, vibrato; decay, timbre, dispersion,
mix.

## The display

With GRANA's pages open the display shows the sounds of the layers, one below the other:

- the **waveform**: white inside the grains' area, grey outside, all grey if the layer is off;
- the **dashed line** is the reading point, which moves with *scan*;
- the **small squares** are the grains playing now, where they are;
- the **double line** on live layers and takes is where it is writing now.

The band at the top normally shows page, engine, sound name and processor load. When you turn an encoder it goes white, with name
and value in large letters, and the waveform stays visible below. The SAMPLER page shows only the chosen layer, full height.

## The layers

The sound knob goes from *none* to the eight *live* channels and then to the files, in alphabetical order: those in
`SOUND_PAD/COMUNE` and in PAD1–PAD4, the same list the pads use.

- **File**: WAV at 16, 24 or 32 bit, mono or stereo (summed to mono), any sample rate. Ten seconds per layer fit in memory. For a
  longer file you choose the piece with *section*, in steps of five seconds.
- **Live** (DAL VIVO): the layer always holds the last ten seconds of the channel, after gain and EQ. *Position* at zero is now;
  turning it goes back in time. **Freeze** stops the tape: the grains stay on that moment.
- **Take** (PRESA): up to ten seconds, plays as soon as it ends. It stays in memory until you save it. Saving a preset that uses
  it saves the take too, as `PRESA001.WAV` and so on in `SOUND_PAD/COMUNE`, ready for the pads as well.
- **Input 8** (11/12): even when GRANA sounds in its place, what is connected there can be granulated.

## The outputs

**Menu → GRANA → Uscite, MIDI → Uscite** (outputs):

| Choice | What it does |
| --- | --- |
| **Stereo su 8** | the four layers in channel 8, each with its own pan. EQ, sends, scenes and TRACK08 are the channel's |
| **Master + Aux** | the layers go straight to MASTER L, MASTER R, AUX SEND 1 and AUX SEND 2. The SUB OUT stays free. Only the first two are recorded, in the MASTER track |
| **Master + Sub** | the layers go straight to MASTER L, MASTER R, SUB L and SUB R. The SUB OUT switch must be on SUB-MIX. Only the first two are recorded, in the MASTER track |

With the direct outputs GRANA takes no channel: every input stays free, but the layers have no EQ, sends or effects. **Master + Aux**
replaced *Canali 7-8* in 1.6.

**The layers can turn** around the four outputs, or around all six: Menu → Mixer → LFO 1, CANALE on **GRANA**. Encoder 1 chooses
QUAD or ESA (six), encoder 7 how the layers follow one another: IN CERCHIO (equally spaced), OPPOSTI (1 and 3 one way, 2 and 4 the
other), IN FILA (one close behind the other), UNITI (all in one place).

## Reading an encoder without moving it

On the pages of GRANA (and OCTO) the **MUTE** button above an encoder shows the name and value of its parameter without changing it.
On those pages muted channels stay muted, but their lamps are off: they come back as soon as you go to PAN, LEVEL or EQ, or when TAP
gives the encoders back to the mixer.

## Turning a layer off

On the three layer pages (SUB MIX) **hold MUTE for one second**: that encoder's layer goes off at once, without waiting for you to let
go. The layer's two MUTE buttons light red (1 and 5 for layer 1, 2 and 6 for layer 2, and so on) and its waveform turns grey. Hold again
to turn it back on. A layer that is off makes no grains and takes no processor time, but its reading goes on; the free grains go to the
other layers. The pads stay free for samples.

The same menu has **Canale MIDI** (off, 1–16, all), **Hold** and **Pad**.

## The pads as layers

With **Pad** set to Strati (layers) the four pads are the four layers. They start as Normali, the usual pads.

- a tap switches the layer off or on;
- holding freezes a live layer, or releases it;
- holding one of the others records from its input until you let go.

The light is steady if the layer sounds, slow if it is frozen, fast if it is recording.

## MIDI

From the **MIDI IN** jack, or over USB on the **Mixer Control** port. Channel 8 to begin with.

| Message | What it does |
| --- | --- |
| Notes, **HOLD on** | the chord stays until you press another; with no notes a C plays by itself |
| Notes, **HOLD off** | four notes together, with velocity |
| CC 64, pitch bend, CC 123 | pedal, ±2 semitones, all off |
| Clock | sets the tempo of RITMO and of the synced LFOs |
| Program Change 1–32 * | loads that preset of the current bank |
| CC 0 (Bank Select) 0–15 * | bank 1–16 for the Program Changes that follow |
| CC 20–32, 34, 48, 57, 58, 78, 79, 82–89, 110–114 * | the same parameters as on the FM-1 |
| CC 74–77, 102–105, 106–109, 36–39, 40–43 * | volume, pitch, pan, start and area of layers 1–4 |
| CC 53, 54, 90–93 * | freeze all, record the chosen layer, layers 1–4 on |

\* only with a channel chosen, not with "all".

## Presets and banks

Sixteen banks of thirty-two slots, one per file (`GRANA.BIN`, `GRANA02.BIN` … `GRANA16.BIN`), with the
[same gestures as OCTO](octo.md#presets-and-banks) and twelve-letter names. Bank 1, with no files on the card:

- **1–14** from the FM-1: VOCI, CAMPANA, ARPA, PIOGGIA, ORGANO, RITMO, VETRO, MOTORE, MARE FERMO, CATTEDRALE, CORO BASSO,
  SUSSURRO, CORDE, CAMPANE. Here they are dry: add echo and reverb yourself.
- **15–16** with four layers: GIOSTRA (an LFO goes round the sounds), QUARTETTO.
- **17–21** from channel 1: DAL VIVO, OTTAVE, A RITROSO, AL RALLENTO, CORDE VIVE.

The **ready bank 2** is [`banchi/GRANA02.BIN`](../../banchi/GRANA02.BIN), with the same `GRANA ….WAV` samples:

| Slots | Sounds | |
| --- | --- | --- |
| 1–4 | NUBE, AURORA, GHIACCIO, SCIAME | clouds |
| 5–8 | CARILLON, TELAIO, ROTTAMI, OROLOGIO | in time |
| 9–12 | FONDALE, TURBINA, CORO ALTO, FLAUTO | basses and voices |
| 13–15 | SITAR, TETTO, GAMELAN | strings |
| 16 | STAGIONI | four layers |
| 17–20 | ECO DI GRANI, SPECCHIO, NEVE VIVA, ROBOT | from channel 1, live |

## Processor

**Menu → GRANA → Processore** shows how much GRANA and all the audio use (encoder 8 resets the peak, TAP leaves). If the
processor is not enough the effect stops first, if it is one of ours, and comes back by itself. With the stock effects GRANA
halves its grains, then goes down to two voices, then pauses, and comes back the same way. See [OCTO](octo.md#processor).

The code is in [`patches/strumenti`](../../patches/strumenti/README.md).
