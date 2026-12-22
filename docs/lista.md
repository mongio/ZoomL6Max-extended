# Lista per le prossime versioni

Stato al 22/12/2026, dopo la 0.5 (il mixer mostra 1.15). Le cose fatte sono nel [README](../README.md).

## Pad
- Fatti nella 0.4: fade in/out regolabili, cambio scena con ferma / sfuma / sfuma e riparti,
  modo Pausa, volume e modo per scena.
- **Crossfade vero** al cambio scena (vecchio e nuovo campione insieme): c'è un solo flusso
  per pad. Strade: leggere il vecchio file durante il fade, oppure usare il flusso di un pad fermo.
- **Clic lungo** del modo Pausa: oggi conta al rilascio; si può far spegnere il pad mentre lo tieni ancora premuto.
- **Fade per pad e per scena** (scelto da Mario il 22/12, prossima versione): fade in e fade out di ogni pad di ogni scena, salvati come livello e modo (es. `A1 L=49 M=1 I=100 O=300`).
- **Pad nell'effetto interno**: mandata EFX per ogni pad (da Menu → Sound Pad, salvata per scena), verso l'effetto selezionato. Di serie i pad non passano per gli effetti: da verificare nel firmware dove si forma l'ingresso EFX.
- **Pad "uno alla volta" per scena** (da pensare): opzione della singola scena. *Tutti insieme* come oggi, oppure *uno a turno*: premendo un pad, quello che suona sfuma ed entra il nuovo (fade regolabili). Al cambio scena ripartono con i campioni nuovi i pad che erano in play.
- **Revisione dei modi dei pad**: avvio, retrigger, loop, spegnimento. Mario deve ancora studiarla.

## Effetti
- SCIA: sull'encoder 6 DIMENSIONE oppure PREDELAY (da decidere).
- ORBITAL: Q è fisso a 650 (8 encoder per 10 parametri); da decidere se scambiarlo con un altro.
- Banco Spring: fatto nella 0.5 (SCIA / ORBITAL / Spring originale, per scena).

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
