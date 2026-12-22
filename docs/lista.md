# Lista per le prossime versioni

Stato al 22/12/2026, dopo la 0.8 (il mixer mostra 1.18). Le cose fatte sono nel [README](../README.md).

## Pad
- Fatti nella 0.4: fade in/out regolabili, cambio scena con ferma / sfuma / sfuma e riparti,
  modo Pausa, volume e modo per scena.
- **Crossfade vero** al cambio scena (vecchio e nuovo campione insieme): c'è un solo flusso
  per pad. Strade: leggere il vecchio file durante il fade, oppure usare il flusso di un pad fermo.
- Clic lungo del modo Pausa: fatto nella 0.8 (1,3 s, a tasto premuto; pausa alla pressione, ripartenza al rilascio).
- Fatti nella 0.6: fade per pad e per scena, mandata EFX per pad e per scena.
- Mandata EFX dei pad: 0 / 25 / 50 / 75 / 100 % dalla 0.8.
- **Pad "uno alla volta" per scena** (da pensare): opzione della singola scena. *Tutti insieme* come oggi, oppure *uno a turno*: premendo un pad, quello che suona sfuma ed entra il nuovo (fade regolabili). Al cambio scena ripartono con i campioni nuovi i pad che erano in play.
- Revisione dei modi dei pad: chiusa (22/12), con Pausa bastano.

## Effetti
- SCIA (da sola): l'encoder 6 resta DIMENSIONE (deciso il 22/12).
- ORBITAL: Q resta fisso a 650 (deciso il 22/12).
- Banco Spring: fatto nella 0.5 (SCIA / ORBITAL / Spring originale, per scena); ORBITAL + SCIA nella 0.6 (SPREAD fisso, deciso da Mario).

## Mixer e MIDI
- AUX stereo: fatto nella 0.7 (Menu → Mixer → Modo AUX; pan AUX separato sull'encoder AUX 2, mute unico).
- **Limiter AUX collegati** in stereo (come fredguile): il codice dei limiter è nella parte audio in RAM (0x2022bd4a / 0x2022bfce), serve un aggancio a quegli indirizzi.
- AUX stereo: il display in modo AUX 2 mostra il pan come se fosse una mandata (64 = centro); si potrebbe mostrare L/C/R.
- LFO: fatti nella 0.8 (due, per scena; pan, livello, AUX 1, AUX 2, EFX).
- LFO su EQ e parametri degli effetti: da fare.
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
