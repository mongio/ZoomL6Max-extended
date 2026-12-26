# ZoomL6Max-extended

Firmware ed editor personalizzati per la **Zoom LiveTrak L6max** (firmware Zoom 1.10).
Progetto personale di Mario, costruito sul toolkit
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) (GPL-3.0).
Non è affiliato a ZOOM. Il firmware Zoom non è nel repository: lo costruisci
partendo dal tuo `L6max.bin` 1.10.

## Cosa c'è (versione 1.4, firmware 1.32)

| Parte | Stato | Dove |
| --- | --- | --- |
| **GRANA**, il granulatore dell'FM-1 a quattro strati (Menu → GRANA): campioni della microSD, prese dai canali o canali dal vivo, quattro motori, forma d'onda e grani sul display, uscita in stereo sul canale 8 o uno strato per uscita | 1.4, provato sul mixer; MIDI, prese e uscite separate solo nell'emulatore | [guida](docs/grana.md), [`patches/strumenti`](patches/strumenti/README.md) |
| **OCTO**, un drone synth a quattro voci dentro il mixer, nel canale 8 (Menu → OCTO): si suona dagli encoder o via MIDI, 32 preset sulla microSD, si mette in pausa da solo se il processore è pieno | 1.3, provato sul mixer (MIDI solo nell'emulatore) | [guida](docs/octo.md), [`patches/strumenti`](patches/strumenti/README.md) |
| **Banchi di preset** per OCTO e GRANA: sedici da trentadue posti, ognuno un file della microSD, scelti dal mixer o via MIDI; un banco pronto da venti suoni per ciascuno | 1.4, provato nell'emulatore | [`banchi`](banchi), [OCTO](docs/octo.md#preset-e-banchi), [GRANA](docs/grana.md#preset-e-banchi) |
| **44,1 kHz** (Menu → System → Sample Rate, di derekstavis): tutto il mixer, per lavorare con altri strumenti. Effetti, OCTO, GRANA, looper e fade restano intonati e a tempo | 1.4, provato nell'emulatore | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| **Banco Room**: nello slot Room TIMELAG, **CORALE** (chorus leggero → riverbero) o la Room originale, scelti da Menu → Mixer → Effetto Room e salvati con la scena | 0.9, provato nell'emulatore (audio, menu, scene) | [`patches/efx-banco-room`](patches/efx-banco-room/README.md) |
| **TIMELAG**: delay a nastro lungo (fino a 3,4 s) stile Fripp/Eno | provato sul mixer (0.1) | [`patches/efx-timelag`](patches/efx-timelag/README.md) |
| **Banco Spring**: nello slot Spring SCIA, ORBITAL, **CORO DELAY** (chorus → delay digitale) o lo Spring originale, scelti da Menu → Mixer → Effetto Spring e salvati con la scena | 0.5 (CORO DELAY dalla 0.9; ORBITAL + SCIA tolto: bloccava il mixer), provato nell'emulatore (audio, menu, scene) | [`patches/efx-banco`](patches/efx-banco/README.md) |
| **Due LFO** (Menu → Mixer → LFO 1 / LFO 2) su pan, livello, AUX 1, AUX 2 o EFX di un canale, su MASTER e SUB OUT, o in cerchio su quattro casse (QUAD): 6 forme, 0,02–10 Hz o sync al clock MIDI, salvati con la scena | 0.8 (MASTER, SUB OUT e QUAD dalla 0.9), sui canali provato sul mixer, il resto misurato nell'emulatore (audio in uscita) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **LED che seguono l'LFO**: nella pagina del parametro mosso (PAN, LEVEL, AUX, EFX, EQ) e nell'editor dell'effetto | 1.1, provato nell'emulatore | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **LFO su EQ ed effetti**: FREQ, MID, HIGH e LOW di un canale, o i parametri dell'effetto attivo (CANALE su EFFETTO) | 1.0, provato nell'emulatore (audio) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **AUX stereo** (Menu → Mixer → Modo AUX): AUX 1 = sinistro, AUX 2 = destro; encoder AUX 1 = mandata, encoder AUX 2 = pan del canale nell'AUX (parte dal pan principale, salvato con le scene); canali stereo separati; un solo mute per AUX 1 e AUX 2. In mono tutto come di serie | 0.7, provato nell'emulatore (guadagni in memoria) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **Fade per pad e per scena** e **mandata EFX dei pad** (Sound Pad → Pad EFX e fade, sugli encoder dalla 0.9) | 0.6, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Un solo elenco di campioni** per i quattro pad: cartella comune `SOUND_PAD/COMUNE` più PAD1–PAD4; avviso se a una scena manca un file | 0.9, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Nome dell'effetto** sul display quando lo scegli con il suo pulsante (non al cambio di scena o di registrazione), AI NOISE compreso | 0.9, corretto nella 1.0.1, provato nell'emulatore | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| **SCIA**: delay che entra in un riverbero denso, con crossfade | provato sul mixer (0.2); molto più leggera nella 1.32 e ancora nella 1.33, con lo stesso suono | [`patches/efx-scia`](patches/efx-scia/README.md) |
| **ORBITAL**: SUPERORBITAL di Mario Texture (bande orbitanti, Doppler, rotary, phaser/flanger risonanti) | 0.5, uguale al sorgente C campione per campione; da ascoltare sul mixer | [`patches/efx-orbital`](patches/efx-orbital/README.md) |
| **Delay ed Echo di serie** di nuovo funzionanti dopo TIMELAG/SCIA (prima restavano muti) | 0.5, provato nell'emulatore | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| **Mixer da MIDI IN** con interruttore salvato nel menu | 0.2, provato nell'emulatore (menu e salvataggio) | [`patches/midi-in-mixer`](patches/midi-in-mixer/README.md) |
| **SysEx lunghi da MIDI IN a USB**: passano interi (per esempio il pattern del volca FM2 letto da STROMBOLI) e il MIDI IN non si blocca più | 1.2, provato sul mixer | [`patches/sysex-lunghi`](patches/sysex-lunghi/README.md) |
| **Valori grandi sul display** (knob-dialog di derekstavis) | incluso | toolkit |
| **Editor HTML** (WebMIDI): mixer, pad, impostazioni, effetti, mappa CC; dalla 1.4 anche OCTO, GRANA, preset e banchi, e i valori del mixer letti al collegamento | si collega al mixer vero; le pagine nuove provate nell'emulatore con il firmware vero | [`editor/l6max-editor.html`](editor/l6max-editor.html), [guida](docs/editor.md) |
| **Pad diversi per ogni scena**, salvati sullo strumento (dalla 0.4 anche volume e modo) | 0.3, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Fade in / fade out dei pad** regolabili, e al cambio scena: ferma, sfuma, sfuma e riparti | 0.4, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Pausa**, quarto Play Mode dei pad: clic parte, pausa alla pressione, riprende al rilascio, 1,3 s premuto riavvolge | 0.4, rivisto nella 0.8, nel Play Mode dalla 0.9, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Pad uno alla volta** (Sound Pad → Pad insieme): premendo un pad quello che suona sfuma e lascia il posto; Pausa va in pausa, gli altri modi si fermano. Salvato con la scena | 1.0, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Looper** di derekstavis: 4 parti audio/MIDI, progetti sulla microSD | 0.4, incluso; provato nell'emulatore insieme alle altre patch | [Looper](https://github.com/derekstavis/zoom-l6-hacks/tree/main/patches/looper) |
| Uscendo dall'editor degli effetti con TAP l'effetto non si azzera più (code e loop restano) | 0.3, efx-loader modificato | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| NEBBIA (riverbero FDN della 0.1) | tolto dalla build, il codice resta | [`patches/efx-nebbia`](patches/efx-nebbia/README.md) |

La parte MIDI è quella della 1.10 originale, con la correzione dei SysEx lunghi e, a OCTO acceso, l'ascolto delle sue note.
Hall, Delay, Echo e AI NR restano quelli di serie.

## Usare gli effetti sul mixer

1. Premi **EFX** e scegli **Room** o **Spring**: il display mostra per un attimo il
   nome dell'effetto. Quale effetto sta nei due slot si sceglie in Menu → Mixer →
   Effetto Room (TIMELAG, CORALE, Room originale) e Effetto Spring (SCIA, ORBITAL,
   CORO DELAY, Spring originale).
2. Premi **TAP**: gli 8 encoder dei canali diventano i parametri dell'effetto,
   il display mostra nome e valore mentre giri.
3. Premi di nuovo **TAP** per tornare agli encoder normali. Con OCTO o GRANA accesi, SUB MIX, EFX, AUX 2 e AUX 1 chiudono
   l'editor dell'effetto e aprono subito la pagina dello strumento. Il display scrive di chi sono gli encoder: EDIT SCIA,
   EDIT GRANA, ENCODER MIXER.

I valori restano finché il mixer è acceso; alla riaccensione si riparte dai valori iniziali.

| Encoder | TIMELAG | SCIA | ORBITAL |
| --- | --- | --- | --- |
| 1 | TEMPO 20–3400 ms | TEMPO 20–2000 ms | MODO (DEEP … XJET) |
| 2 | RIPETIZIONI 0–100 % | RIPETIZIONI 0–100 % | VELOCITA |
| 3 | TONO | TONO ECO | SPREAD |
| 4 | USURA (wow/flutter) | DECADIMENTO | EQ AMT |
| 5 | SATURAZIONE | SMORZAMENTO | MOTION |
| 6 | STEREO: DRITTO / PING-PONG | DIMENSIONE 50–150 % | DEPTH |
| 7 | LARGHEZZA 0–50 % | MODULAZIONE | SWEEP |
| 8 | HOLD | ECO > RIV (0 = solo delay, 100 = solo riverbero) | PEAK EQ |

ORBITAL: MIX fisso al 100% (il diretto resta sul canale), Q fisso a 650.

| Encoder | CORALE | CORO DELAY |
| --- | --- | --- |
| 1 | CORO 0–100 % | CORO 0–100 % |
| 2 | VELOCITA del coro 0,1–3 Hz | VELOCITA del coro 0,1–3 Hz |
| 3 | DECADIMENTO | TEMPO 20–3000 ms |
| 4 | SMORZAMENTO | RIPETIZIONI |
| 5 | DIMENSIONE 50–150 % | TONO |
| 6 | PRE-DELAY 0–250 ms | TAGLIO BASSI |
| 7 | TAGLIO BASSI | STEREO: DRITTO / PING-PONG |
| 8 | MODULAZIONE del riverbero | CORO DIRETTO: il coro anche fuori dagli echi |

**Effetti per scena**: tenendo premuto un tasto SCENE si salvano anche gli
effetti scelti per Room (0.9) e Spring; richiamando la scena torna quello (anche se lo slot
Spring è già acceso). Le scene salvate prima della 0.5 non cambiano l'effetto.

## OCTO, il synth interno

**Menu → OCTO → Acceso** (abbassa prima il livello del canale 8). Da lì SUB MIX, EFX, AUX 2 e AUX 1 sono le sue pagine:
voci, timbro, tempo e spazio, preset. LEVEL, PAN e l'EQ restano del mixer, e **TAP** ridà gli encoder al mixer.
Tabella dei comandi, preset, banchi e MIDI nella [guida](docs/octo.md).

## GRANA, il granulatore

**Menu → GRANA → Acceso.** Stessi pulsanti di OCTO: SUB MIX gli strati, EFX i grani e il motore, AUX 2 forma e LFO, AUX 1
preset e sampler; premendo di nuovo lo stesso pulsante si passa alla pagina dopo. I suoni dei preset di fabbrica si fanno
con `python3 scripts/campioni-grana.py CARTELLA` e vanno in `SOUND_PAD/COMUNE`. Tutto il resto nella [guida](docs/grana.md).

## 44,1 kHz

**Menu → System → Sample Rate** (il segno è sulla frequenza in uso) → 44.1kHz → **Yes**: il mixer si spegne, e alla
riaccensione tutto lavora a 44,1 kHz: ingressi, USB, registrazioni, effetti. Allo stesso modo si torna a 48.
A 44,1 kHz i pad e il registratore leggono solo file a 44,1 kHz; a 48 tutto come di serie. GRANA li legge tutti in ogni
caso. I progetti del Looper si riaprono alla frequenza con cui sono nati.

## Pad per scena, fade e Pausa

1. Assegna i campioni ai pad come sempre (Menu → Sound Pad → Assign), con volume e modo.
2. **Tieni premuto SCENE A–D** per salvare la scena: con il mixer si salvano i 4 pad
   (file, volume, modo, fade, mandata EFX, uno alla volta).
   I pad si salvano solo se tieni premuta **la scena in cui sei**. Se da A tieni premuto B, su B
   vanno mixer, effetto e LFO; i pad di B restano i suoi.
3. **Premi SCENE** per richiamarla: tornano anche i suoi pad.

Tutto in **Menu → Sound Pad** (il segno di spunta è sulla scelta attiva):

- **Pad per scena** → Acceso / Spento.
- **Pad al cambio** → cosa fare a un pad che suona al cambio scena: *Ferma* (di partenza),
  *Sfuma*, *Sfuma e riparti*.
- **Pad insieme** → Normale / Uno alla volta.
- **Pad EFX e fade**: gli encoder dei canali diventano 1–4 mandata EFX dei pad 1–4,
  5 di quale pad sono i fade (tutti, 1–4), 6 fade in, 7 fade out (0–5 s). Si esce con TAP.
- **Play Mode** → One-shot, Loop, Hold e **Pausa**: clic parte, la pressione mette in
  pausa, il rilascio di quella dopo riprende dallo stesso punto, tenendo premuto 1,3 s si
  riavvolge; a fine campione si ferma.
- **Sound Assign**: ogni pad vede tutti i campioni, quelli della cartella comune
  `SOUND_PAD/COMUNE` e quelli di PAD1–PAD4 (1000 in tutto).

La tabella è in `SOUND_PAD/SCENEPAD.TXT` sulla scheda, modificabile anche dal computer.
Dettagli in [`patches/pad-per-scena`](patches/pad-per-scena/README.md).

## Looper

**Menu → Looper.** È il Looper di derekstavis così com'è: fino a 4 parti (audio da
CH1–CH8 o MIDI), la prima ripresa decide la lunghezza, REC per registrare e sovraincidere,
SCENE A–D per mettere in muto le parti (solo nella schermata del Looper: fuori di lì
i tasti SCENE richiamano le scene e i pad come sempre). I progetti si salvano sulla microSD.
Istruzioni complete:
[README del Looper](https://github.com/derekstavis/zoom-l6-hacks/tree/main/patches/looper).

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

La versione mostrata dal mixer è **1.32** (0.1 = 1.11, … 0.9 = 1.19, 1.0 = 1.20, 1.0.1 = 1.21, 1.1 = 1.22, 1.2 = 1.23; da 1.24 a 1.26 prove di OCTO; 1.3 = 1.27; da 1.28 a 1.31 prove di GRANA).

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

- La CPU reale non si misura nell'emulatore: sul mixer la mostra Menu → OCTO o GRANA → Processore. Misure sul mixer, a
  strumenti spenti: SCIA 64–67 % con la 1.32 (prima della 1.4 85–90 %, e poteva bloccare il mixer), gli altri effetti circa
  55 %. La 1.33 è più leggera, da misurare.
- Mixer da MIDI IN: il controllo del mixer dal jack non è provato nell'emulatore, va provato sul mixer.
- Se il processore non basta per uno dei nostri effetti e uno strumento insieme, si ferma l'effetto (IN PAUSA) e torna da
  solo quando c'è posto (RIPARTE). Con gli effetti di serie si riduce o si ferma lo strumento, che torna allo stesso modo.
- OCTO: MIDI non ancora provato sul mixer vero. I preset non si legano alle scene.
- Gli effetti funzionano solo quando sono selezionati (la L6max fa girare un effetto alla volta).
- ORBITAL + SCIA, tolto, bloccava il mixer.
- Il caso `extended-looper` dell'emulatore (Looper con pad per scena) a volte fallisce sui
  mute delle parti con i tasti SCENE, anche con il codice della 0.5: da guardare.
- Dalla 0.5 alla 0.8, scegliere *Spring originale* dal menu con il segnale in ingresso poteva
  bloccare il limiter del MASTER fino allo spegnimento. Corretto nella 0.9.
- I fade e la pausa dei pad sono provati nell'emulatore, l'ascolto vero va fatto sul mixer.
- Telefono Android (Samsung A53) come registratore: funziona, ma bisogna alzare l'output generale, altrimenti registra muto.

## Licenza

GPL-3.0-or-later, come il toolkit su cui si basa. Vedi [LICENSE](LICENSE).
