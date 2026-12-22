# Lista per le prossime versioni

Stato al 22/12/2026, dopo la 0.7 (il mixer mostra 1.17). Le cose fatte sono nel [README](../README.md).

## Pad
- Fatti nella 0.4: fade in/out regolabili, cambio scena con ferma / sfuma / sfuma e riparti,
  modo Pausa, volume e modo per scena.
- **Crossfade vero** al cambio scena (vecchio e nuovo campione insieme): c'è un solo flusso
  per pad. Strade: leggere il vecchio file durante il fade, oppure usare il flusso di un pad fermo.
- **Clic lungo** del modo Pausa (deciso da Mario il 22/12): deve scattare a tasto ancora premuto, dopo 1,2-1,5 s (oggi 0,6 s, al rilascio).
- Fatti nella 0.6: fade per pad e per scena, mandata EFX per pad e per scena.
- Mandata EFX dei pad: oggi 0 / 50 / 100 % dal menu (posto per i testi dei menu quasi finito); valori intermedi solo da SCENEPAD.TXT.
- **Pad nell'effetto interno**: mandata EFX per ogni pad (da Menu → Sound Pad, salvata per scena), verso l'effetto selezionato. Di serie i pad non passano per gli effetti: da verificare nel firmware dove si forma l'ingresso EFX.
- **Pad "uno alla volta" per scena** (da pensare): opzione della singola scena. *Tutti insieme* come oggi, oppure *uno a turno*: premendo un pad, quello che suona sfuma ed entra il nuovo (fade regolabili). Al cambio scena ripartono con i campioni nuovi i pad che erano in play.
- Revisione dei modi dei pad: chiusa (22/12), con Pausa bastano; resta solo il clic lungo.

## Effetti
- SCIA (da sola): l'encoder 6 è DIMENSIONE; il PREDELAY non c'è. Da decidere se cambiarlo.
- ORBITAL: Q resta fisso a 650 (deciso il 22/12).
- Banco Spring: fatto nella 0.5 (SCIA / ORBITAL / Spring originale, per scena); ORBITAL + SCIA nella 0.6 (SPREAD fisso, deciso da Mario).

## Mixer e MIDI
- AUX stereo: fatto nella 0.7 (Menu → Mixer → Modo AUX; pan AUX separato sull'encoder AUX 2, mute unico).
- **Limiter AUX collegati** in stereo (come fredguile): il codice dei limiter è nella parte audio in RAM (0x2022bd4a / 0x2022bfce), serve un aggancio a quegli indirizzi.
- AUX stereo: il display in modo AUX 2 mostra il pan come se fosse una mandata (64 = centro); si potrebbe mostrare L/C/R.
- **LFO interni assegnabili**: due, salvati per ogni scena (deciso il 22/12):
  - destinazioni: pan, mandate, EQ, livello, parametri degli effetti;
  - forma, velocità o sync al clock, profondità;
  - impostati da menu (dalla 0.7 i testi di menu possibili sono 192 invece di 128: ne restano circa 60).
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
