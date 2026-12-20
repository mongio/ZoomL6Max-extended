# ZoomL6Max-extended

Firmware ed editor personalizzati per la **Zoom LiveTrak L6max** (firmware Zoom 1.10).
Progetto personale di Mario, costruito sul toolkit
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) (GPL-3.0).
Non è affiliato a ZOOM. Il firmware Zoom non è nel repository: lo costruisci
partendo dal tuo `L6max.bin` 1.10.

## Cosa c'è

| Parte | Stato | Dove |
| --- | --- | --- |
| **TIMELAG** al posto di Room: delay a nastro lungo (fino a 3,4 s) stile Fripp/Eno | 0.1, provato nell'emulatore | [`patches/efx-timelag`](patches/efx-timelag/README.md) |
| **NEBBIA** al posto di Spring: riverbero lungo con shimmer e freeze | 0.1, provato nell'emulatore | [`patches/efx-nebbia`](patches/efx-nebbia/README.md) |
| **Editor HTML** (WebMIDI): mixer, pad, impostazioni, effetti, mappa CC | 0.1, da provare sul mixer | [`editor/l6max-editor.html`](editor/l6max-editor.html) |
| **Pad diversi per ogni scena** | 0.1 nell'editor; nel firmware in studio | [`docs/pad-per-scena.md`](docs/pad-per-scena.md) |

Le modifiche alla parte MIDI (SysEx lunghi) sono state tolte: si riparte dalla 1.10 originale.
Hall, Delay, Echo e AI NR restano quelli di serie.

## Usare gli effetti sul mixer

1. Premi **EFX** e scegli **Room** (TIMELAG) o **Spring** (NEBBIA).
2. Premi **TAP**: gli 8 encoder dei canali diventano i parametri dell'effetto,
   il display mostra nome e valore mentre giri.
3. Premi di nuovo **TAP** per tornare agli encoder normali.

I valori restano memorizzati finché il mixer è acceso; alla riaccensione si riparte dai valori iniziali.

| Encoder | TIMELAG | NEBBIA |
| --- | --- | --- |
| 1 | TEMPO 20–3400 ms | DIMENSIONE 10–100 % |
| 2 | RIPETIZIONI 0–100 % | DECADIMENTO 0,2–20 s |
| 3 | TONO | SMORZAMENTO |
| 4 | USURA (wow/flutter) | PREDELAY 0–250 ms |
| 5 | SATURAZIONE | MODULAZIONE |
| 6 | STEREO: DRITTO / PING-PONG | SHIMMER |
| 7 | LARGHEZZA 0–50 % | DIFFUSIONE |
| 8 | HOLD | FREEZE |

## Installare il firmware

1. Copia `L6max.bin` nella radice della microSD (formattata dalla L6max).
2. Sul mixer: **Menu → System → Firmware → Firmware Update → Execute**, spegni e
   riaccendi. Il tasto REC lampeggia per circa un minuto.
3. Per tornare all'originale rifai lo stesso con il `L6max.bin` 1.10 di Zoom.

La versione mostrata dal mixer è **1.11** (per distinguerla dalla 1.10 di serie).

## Costruire il firmware

Serve Rust (rustup) e il `L6max.bin` 1.10 originale (SHA-256 `4e20f92c…`).

```sh
scripts/build.sh ~/Downloads/L6max_v1.10_E/L6max.bin out
# altre combinazioni: ROOM=timelag SPRING=stock scripts/build.sh …
```

Lo script scarica il toolkit alla versione provata, ci copia gli effetti,
esegue le prove del DSP e scrive `out/L6max.bin`.

## Editor

Apri `editor/l6max-editor.html` in **Chrome** (anche sull'iMac 2011 con Ventura),
collega la L6max via USB e premi **Connetti**. Chrome chiede il permesso per la SysEx.
Il mixer deve stare sulla schermata principale (non in un menu) quando l'editor si collega.
Per i dettagli vedi [`docs/editor.md`](docs/editor.md).

## Limiti noti

- La CPU reale non si misura nell'emulatore: TIMELAG costa circa metà del Plateau di
  derekstavis, NEBBIA un po' più del Plateau (misure sul computer). Se senti scatti
  con NEBBIA, dimmelo: c'è margine per alleggerirla.
- Gli effetti funzionano solo quando sono selezionati (la L6max fa girare un effetto alla volta).

## Licenza

GPL-3.0-or-later, come il toolkit su cui si basa. Vedi [LICENSE](LICENSE).
