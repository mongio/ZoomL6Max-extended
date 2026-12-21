# ZoomL6Max-extended

Firmware ed editor personalizzati per la **Zoom LiveTrak L6max** (firmware Zoom 1.10).
Progetto personale di Mario, costruito sul toolkit
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) (GPL-3.0).
Non è affiliato a ZOOM. Il firmware Zoom non è nel repository: lo costruisci
partendo dal tuo `L6max.bin` 1.10.

## Cosa c'è (versione 0.3, firmware 1.13)

| Parte | Stato | Dove |
| --- | --- | --- |
| **TIMELAG** al posto di Room: delay a nastro lungo (fino a 3,4 s) stile Fripp/Eno | provato sul mixer (0.1) | [`patches/efx-timelag`](patches/efx-timelag/README.md) |
| **SCIA** al posto di Spring: delay che entra in un riverbero denso, con crossfade | provato sul mixer (0.2) | [`patches/efx-scia`](patches/efx-scia/README.md) |
| **Mixer da MIDI IN** con interruttore salvato nel menu | 0.2, provato nell'emulatore (menu e salvataggio) | [`patches/midi-in-mixer`](patches/midi-in-mixer/README.md) |
| **Valori grandi sul display** (knob-dialog di derekstavis) | incluso | toolkit |
| **Editor HTML** (WebMIDI): mixer, pad, impostazioni, effetti, mappa CC | 0.1, da provare sul mixer | [`editor/l6max-editor.html`](editor/l6max-editor.html) |
| **Pad diversi per ogni scena**, salvati sullo strumento | 0.3, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| Uscendo dall'editor degli effetti con TAP l'effetto non si azzera più (code e loop restano) | 0.3, efx-loader modificato | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| NEBBIA (riverbero FDN della 0.1) | tolto dalla build, il codice resta | [`patches/efx-nebbia`](patches/efx-nebbia/README.md) |

Nessuna modifica alla parte MIDI USB/SysEx: la base è la 1.10 originale.
Hall, Delay, Echo e AI NR restano quelli di serie.

## Usare gli effetti sul mixer

1. Premi **EFX** e scegli **Room** (TIMELAG) o **Spring** (SCIA).
2. Premi **TAP**: gli 8 encoder dei canali diventano i parametri dell'effetto,
   il display mostra nome e valore mentre giri.
3. Premi di nuovo **TAP** per tornare agli encoder normali.

I valori restano finché il mixer è acceso; alla riaccensione si riparte dai valori iniziali.

| Encoder | TIMELAG | SCIA |
| --- | --- | --- |
| 1 | TEMPO 20–3400 ms | TEMPO 20–2000 ms |
| 2 | RIPETIZIONI 0–100 % | RIPETIZIONI 0–100 % |
| 3 | TONO | TONO ECO |
| 4 | USURA (wow/flutter) | DECADIMENTO |
| 5 | SATURAZIONE | SMORZAMENTO |
| 6 | STEREO: DRITTO / PING-PONG | DIMENSIONE 50–150 % |
| 7 | LARGHEZZA 0–50 % | MODULAZIONE |
| 8 | HOLD | ECO > RIV (0 = solo delay, 100 = solo riverbero) |

## Pad per scena

1. Assegna i campioni ai pad come sempre (Menu → Sound Pad → Assign).
2. **Tieni premuto SCENE A–D** per salvare la scena: con il mixer si salvano anche i 4 pad.
3. **Premi SCENE** per richiamarla: tornano anche i suoi campioni.

Interruttore: Menu → Sound Pad → **Pad per scena** → Acceso / Spento (di partenza Acceso).
La tabella è in `SOUND_PAD/SCENEPAD.TXT` sulla scheda, modificabile anche dal computer.
Le scene salvate prima della 0.3 non toccano i pad finché non le risalvi.

## Mixer da MIDI IN

**Menu → Mixer → Mixer da MIDI IN → Acceso / Spento.** Con Acceso, i Control Change
che arrivano dal jack MIDI IN (TRS) muovono il mixer, con le stesse assegnazioni CC
e lo stesso canale dell'USB. La scelta resta salvata anche da spento; di partenza è Spento.
È separata da "Mixer Control via MIDI" di serie, che riguarda l'USB.

## Installare il firmware

1. Copia `L6max.bin` nella radice della microSD (formattata dalla L6max).
2. Sul mixer: **Menu → System → Firmware → Firmware Update → Execute**, spegni e
   riaccendi. Il tasto REC lampeggia per circa un minuto.
3. Per tornare all'originale rifai lo stesso con il `L6max.bin` 1.10 di Zoom.

La versione mostrata dal mixer è **1.13** (0.1 = 1.11, 0.2 = 1.12).

## Costruire il firmware

Serve Rust (rustup) e il `L6max.bin` 1.10 originale (SHA-256 `4e20f92c…`).

```sh
scripts/build.sh ~/Downloads/L6max_v1.10_E/L6max.bin out
# altre combinazioni: SPRING=nebbia PATCHES="" scripts/build.sh …
```

Lo script scarica il toolkit alla versione provata, applica `scripts/toolkit.patch`
(efx-loader e dichiarazioni del firmware), ci copia le patch di questo repository,
esegue le prove del DSP e scrive `out/L6max.bin`.

## Editor

Apri `editor/l6max-editor.html` in **Chrome** (anche sull'iMac 2011 con Ventura),
collega la L6max via USB e premi **Connetti**. Chrome chiede il permesso per la SysEx.
Il mixer deve stare sulla schermata principale (non in un menu) quando l'editor si collega.
Per i dettagli vedi [`docs/editor.md`](docs/editor.md).

## Limiti noti

- La CPU reale non si misura nell'emulatore. Sul mixer la 0.1 (NEBBIA, un po' più
  pesante del Plateau) non dava scatti; SCIA costa come il Plateau.
- L'inoltro dal jack MIDI IN non è provato nell'emulatore (serve ALSA): va provato sul mixer.
- Gli effetti funzionano solo quando sono selezionati (la L6max fa girare un effetto alla volta).

## Licenza

GPL-3.0-or-later, come il toolkit su cui si basa. Vedi [LICENSE](LICENSE).
