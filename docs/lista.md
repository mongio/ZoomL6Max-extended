# Lista per le prossime versioni

Stato al 21/12/2026, dopo la 0.3 (il mixer mostra 1.13). Le cose fatte sono nel [README](../README.md).

## Pad
- **Fade in / fade out** dei pad, con i tempi regolabili da Menu → Sound Pad e salvati sul mixer.
  - Il fade out vale anche quando fermi un pad (Loop/Hold).
  - Serve un volume con rampa per ogni pad, da mettere nel punto in cui i pad entrano nel mixer (da trovare nel firmware).
- **Fade out al cambio scena** (pad per scena): oggi il pad si ferma di colpo prima di caricare il nuovo campione.
- **Crossfade a scelta** al cambio scena se il pad sta suonando.
  - È più difficile perché c'è un solo flusso per pad.
  - Strade: leggere il vecchio file dalla scheda durante il fade, oppure usare il flusso di un pad fermo.
  - Ripiego: prima fade out, poi fade in.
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
- **Android** (Samsung A53): provare Stereo mix con alimentatore. Se non basta, formato a 24/16 bit o scelta automatica come sulla L6.

## Looper (derekstavis, da integrare)
- Va verificata la convivenza con i pad per scena (anche il looper usa i tasti SCENE, per i mute).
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
