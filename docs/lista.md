# Lista per le prossime versioni

Stato al 22/12/2026, dopo la 0.4 (il mixer mostra 1.14). Le cose fatte sono nel [README](../README.md).

## Pad
- Fatti nella 0.4: fade in/out regolabili, cambio scena con ferma / sfuma / sfuma e riparti,
  modo Pausa, volume e modo per scena.
- **Crossfade vero** al cambio scena (vecchio e nuovo campione insieme): c'è un solo flusso
  per pad. Strade: leggere il vecchio file durante il fade, oppure usare il flusso di un pad fermo.
- **Clic lungo** del modo Pausa: oggi conta al rilascio; si può far spegnere il pad mentre lo tieni ancora premuto.
- **"Sfuma e riparti" sequenziale** (da pensare): al cambio scena i pad che cambiano ripartono tutti insieme (come nella 0.4) oppure uno alla volta, forse con i fade in/out regolabili.
- **Revisione dei modi dei pad**: avvio, retrigger, loop, spegnimento. Mario deve ancora studiarla.

## Effetti
- SCIA: sull'encoder 6 DIMENSIONE oppure PREDELAY (da decidere).

## Mixer e MIDI
- **AUX stereo** come fredguile: AUX 1 = L, AUX 2 = R, pan del canale, limiter collegati.
- **LFO interni assegnabili**:
  - destinazioni: pan, mandate, EQ, livello, parametri degli effetti;
  - forma, velocità o sync al clock, profondità;
  - impostati da menu.
- **SysEx lunghi da MIDI IN → USB**: secondo tentativo, senza liberare il flag "occupato" a metà trasferimento (il primo tentativo peggiorava le cose).

## Looper (incluso dalla 0.4)
- Convive con i pad per scena: i tasti SCENE fanno i mute solo nella schermata del Looper (provato nell'emulatore).
- Pad a loop sincronizzati:
  - partenza a tempo e ripartenza a ogni giro;
  - la prima ripresa prende la durata del loop del pad.
- Pad come comandi delle parti, oppure le parti armate con i tasti SCENE.
- "Manda la parte ai pad": il looper scrive WAV a 32 bit float, verificare se i pad li leggono.
- Quantizzazione:
  - lunghezza arrotondata a battute (BPM o clock in ingresso);
  - REC che parte sul battere;
  - il looper che manda il clock MIDI.
- Cambiare il set dei pad dentro il looper? Da decidere.

## Altri mixer
- **L6 normale** per il team hydra: i pad per scena (con fade e Pausa) sulla L6 1.20.
