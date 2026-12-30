# ZoomL6Max-extended

**Italiano** · [English](README.en.md)

Firmware ed editor personalizzati per la **Zoom LiveTrak L6max** (firmware Zoom 1.10).
Progetto personale di Mario, costruito sul toolkit
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) (GPL-3.0).
Non è affiliato a ZOOM. Il firmware Zoom non è nel repository: lo costruisci
partendo dal tuo `L6max.bin` 1.10.

## Cosa c'è (versione 1.9, firmware 1.48)

**Novità della 1.9**: un **[filtro da DJ per ogni canale](docs/guida.md#filtro-dei-canali)**, passa-basso e passa-alto con risonanza e corsa a scelta, su FREQ tenuto; gli **[LFO](docs/guida.md#lfo)** hanno la loro pagina e il
loro display (HIGH tenuto), muovono anche il filtro, vanno a tempo con terzine e puntati e si preparano dall'editor per ogni scena; **delay a tempo** da 1/32 a 1 battuta, in Menu → Mixer; sequencer da 10 a 300 BPM. Corretto: sul **MIDI OUT** uscivano
anche le note dei pad e i CC delle manopole, che facevano inceppare il synth collegato; ora ci va solo il sequencer, e si riattivano dal menu.

**Novità della 1.8**: i **[pad di ogni scena dall'editor](docs/editor.md#pad-per-scena)**, con campione, modo, livello, fade, mandata effetti e uno alla volta; l'editor apre la **microSD del mixer** sul
computer; **[OCTO](docs/octo.md#il-display)** ha la sua schermata, una figura per ogni coppia di voci, ferma quando sono intonate; le opzioni del sequencer stanno in **[Menu → Sequencer](docs/sequencer.md#il-menu)**: delay a tempo
(TIMELAG, SCIA, CORO DELAY), tempo comune o del pattern, TAP escludibile, segui i passi; sul display si legge sempre il numero dei passi; **SUB MIX tenuto** porta a OCTO o GRANA da qualsiasi pagina. Corretto: la spia di TAP faceva due lampi mentre il
sequencer suonava.

**Novità della 1.7**: il **[sequencer](docs/sequencer.md)**, fino a 64 passi con una nota o uno di 43 accordi ciascuno, per OCTO, GRANA e MIDI OUT (LEVEL tenuto lo apre), con la sua vista sul
display e la sua scheda nell'editor; **SUB MIX tenuto** porta a OCTO o GRANA, accendendo l'ultimo usato, e tenuto più a lungo passa dall'uno all'altro; il firmware si costruisce anche **in inglese**.

**Novità della 1.6**: il pulsante dell'effetto può passare per tutti gli effetti di Room e di Spring, originali compresi; TAP batte il tempo di TIMELAG, SCIA e CORO DELAY, con i BPM sul display; i
valori degli effetti restano anche spegnendo e si salvano con la scena; ogni registrazione ricorda quale dei nostri effetti aveva; quello che cambi dall'editor si legge sul display del mixer; l'LFO fa girare un canale su **sei casse** (ESA) e i quattro strati di
GRANA sulle uscite, che ora possono essere anche MASTER + AUX; sulle pagine di OCTO e GRANA il MUTE dice che cosa fa l'encoder che ha sotto e, tenuto un secondo, spegne lo strato di GRANA; l'editor regola gli effetti e converte MP3, M4A, FLAC e OGG in WAV. Corretto: TIMELAG restava
muto tornandoci con HOLD bloccato.

**Novità della 1.5**: tutti i nostri effetti, GRANA e OCTO molto più leggeri e con lo stesso suono; SCIA e CORALE non restano più
nel modo pesante dopo aver girato una manopola; se il processore non basta l'effetto si ferma e torna da solo; dall'editor
dell'effetto si va dritti alle pagine dello strumento; guida unica ed editor anche in inglese.

| Parte | Stato | Dove |
| --- | --- | --- |
| **Filtro da DJ per canale** (FREQ tenuto): 24 dB per ottava, chiude fino al silenzio; canali e tagli salvati con la scena | 1.9, provato sul mixer | [guida](docs/guida.md#filtro-dei-canali), [`patches/strumenti`](patches/strumenti/README.md) |
| **Pagina degli LFO** (HIGH tenuto) con il suo display, LFO sul filtro, terzine e puntati, LFO di ogni scena dall'editor | 1.9, LFO sul filtro provato sul mixer | [guida](docs/guida.md#lfo), [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **MIDI OUT solo del sequencer**: niente note dei pad, CC e cambi di scena del mixer, salvo riattivarli dal menu | 1.9, provato sul mixer | [guida](docs/sequencer.md#il-menu) |
| **Pad di ogni scena dall'editor**, e la microSD del mixer aperta sul computer | 1.8, provato sul mixer | [guida](docs/editor.md#pad-per-scena), [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Schermata di OCTO**: una figura per coppia di voci, con battimenti e modulazione | 1.8, provato sul mixer | [guida](docs/octo.md#il-display) |
| **Delay a tempo**: TIMELAG, SCIA e CORO DELAY seguono il tempo del sequencer | 1.8, provato sul mixer; con il clock esterno solo nell'emulatore | [guida](docs/sequencer.md#il-menu) |
| **Sequencer**: note, 43 accordi, 16 scale, durata, velocity, probabilità, ratchet e quattro CC per passo, swing, arpeggio, clock interno o esterno, 512 pattern sulla microSD | 1.7, provato sul mixer | [guida](docs/sequencer.md), [`patches/strumenti`](patches/strumenti/README.md) |
| **Menu e display in inglese**: `LINGUA=en scripts/build.sh …` | 1.7, provato nell'emulatore | [`scripts/firmware-inglese.py`](scripts/firmware-inglese.py) |
| **Tutti** in Effetto Room e in Effetto Spring: il pulsante dell'effetto passa per ogni effetto di quel posto | 1.6, provato sul mixer | [`patches/efx-banco`](patches/efx-banco/README.md) |
| **Valori dei nostri effetti** conservati allo spegnimento e salvati con la scena, in `EFFETTI.TXT` sulla microSD | 1.6, provato sul mixer (con SCIA) | [`patches/efx-banco`](patches/efx-banco/README.md#valori-e-tap-16) |
| **Registrazioni** che ricordano quale dei nostri effetti avevano, con i valori: un `EFFETTI.TXT` nella loro cartella | 1.6, provato sul mixer | [`patches/efx-banco`](patches/efx-banco/README.md#registrazioni-16) |
| **TAP** batte il tempo di TIMELAG, SCIA e CORO DELAY; tenuto mezzo secondo dà gli encoder all'effetto | 1.6, provato sul mixer | [`patches/efx-banco`](patches/efx-banco/README.md#valori-e-tap-16) |
| **GRANA**, il granulatore dell'FM-1 a quattro strati (Menu → GRANA): campioni della microSD, prese dai canali o canali dal vivo, quattro motori, forma d'onda e grani sul display, uscita in stereo sul canale 8 o uno strato per uscita | 1.4, provato sul mixer; MIDI, prese e uscite separate solo nell'emulatore | [guida](docs/grana.md), [`patches/strumenti`](patches/strumenti/README.md) |
| **OCTO**, un drone synth a quattro voci dentro il mixer, nel canale 8 (Menu → OCTO): si suona dagli encoder o via MIDI, 32 preset sulla microSD, si mette in pausa da solo se il processore è pieno | 1.3, provato sul mixer (MIDI solo nell'emulatore) | [guida](docs/octo.md), [`patches/strumenti`](patches/strumenti/README.md) |
| **Banchi di preset** per OCTO e GRANA: sedici da trentadue posti, ognuno un file della microSD, scelti dal mixer o via MIDI; un banco pronto da venti suoni per ciascuno | 1.4, provato nell'emulatore | [`banchi`](banchi), [OCTO](docs/octo.md#preset-e-banchi), [GRANA](docs/grana.md#preset-e-banchi) |
| **44,1 kHz** (Menu → System → Sample Rate, di derekstavis): tutto il mixer, per lavorare con altri strumenti. Effetti, OCTO, GRANA, looper e fade restano intonati e a tempo | 1.4, provato nell'emulatore | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| **Banco Room**: nello slot Room TIMELAG, **CORALE** (chorus leggero → riverbero) o la Room originale, scelti da Menu → Mixer → Effetto Room e salvati con la scena | 0.9, provato nell'emulatore (audio, menu, scene) | [`patches/efx-banco-room`](patches/efx-banco-room/README.md) |
| **TIMELAG**: delay a nastro lungo (fino a 3,4 s) stile Fripp/Eno | provato sul mixer (0.1) | [`patches/efx-timelag`](patches/efx-timelag/README.md) |
| **Banco Spring**: nello slot Spring SCIA, ORBITAL, **CORO DELAY** (chorus → delay digitale) o lo Spring originale, scelti da Menu → Mixer → Effetto Spring e salvati con la scena | 0.5 (CORO DELAY dalla 0.9; ORBITAL + SCIA tolto: bloccava il mixer), provato nell'emulatore (audio, menu, scene) | [`patches/efx-banco`](patches/efx-banco/README.md) |
| **Due LFO** (Menu → Mixer → LFO 1 / LFO 2) su pan, livello, AUX 1, AUX 2 o EFX di un canale, su MASTER e SUB OUT, o in cerchio su quattro casse (QUAD) o sei (ESA, 1.6): 6 forme, 0,02–10 Hz o sync al clock MIDI, salvati con la scena | 0.8 (MASTER, SUB OUT e QUAD dalla 0.9), sui canali provato sul mixer, il resto misurato nell'emulatore (audio in uscita) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **LED che seguono l'LFO**: nella pagina del parametro mosso (PAN, LEVEL, AUX, EFX, EQ) e nell'editor dell'effetto | 1.1, provato nell'emulatore | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **LFO su EQ ed effetti**: FREQ, MID, HIGH e LOW di un canale, o i parametri dell'effetto attivo (CANALE su EFFETTO) | 1.0, provato nell'emulatore (audio) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **AUX stereo** (Menu → Mixer → Modo AUX): AUX 1 = sinistro, AUX 2 = destro; encoder AUX 1 = mandata, encoder AUX 2 = pan del canale nell'AUX (parte dal pan principale, salvato con le scene); canali stereo separati; un solo mute per AUX 1 e AUX 2. In mono tutto come di serie | 0.7, provato nell'emulatore (guadagni in memoria) | [`patches/aux-stereo`](patches/aux-stereo/README.md) |
| **Fade per pad e per scena** e **mandata EFX dei pad** (Sound Pad → Pad EFX e fade, sugli encoder dalla 0.9) | 0.6, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Un solo elenco di campioni** per i quattro pad: cartella comune `SOUND_PAD/COMUNE` più PAD1–PAD4; avviso se a una scena manca un file | 0.9, provato nell'emulatore | [`patches/pad-per-scena`](patches/pad-per-scena/README.md) |
| **Nome dell'effetto** sul display quando lo scegli con il suo pulsante (non al cambio di scena o di registrazione), AI NOISE compreso | 0.9, corretto nella 1.0.1, provato nell'emulatore | [`scripts/toolkit.patch`](scripts/toolkit.patch) |
| **SCIA**: delay che entra in un riverbero denso, con crossfade | provato sul mixer (0.2); dalla 1.5 pesa un terzo della 1.4, con lo stesso suono | [`patches/efx-scia`](patches/efx-scia/README.md) |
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

La parte MIDI è quella della 1.10 originale, con la correzione dei SysEx lunghi e, a OCTO acceso, l'ascolto delle sue note. Il sequencer manda note, CC e clock sul MIDI OUT per la stessa strada dei messaggi del mixer.
Hall, Delay, Echo e AI NR restano quelli di serie.

## Guida all'uso

**[Guida completa](docs/guida.md)**: installazione, encoder, effetti, campioni e pad, scene, OCTO e GRANA, LFO, AUX stereo,
registrazione, MIDI, 44,1 kHz, editor e cosa fare se qualcosa non va.

Nel dettaglio: [OCTO](docs/octo.md) · [GRANA](docs/grana.md) · [sequencer](docs/sequencer.md) · [editor](docs/editor.md) ·
[pad](patches/pad-per-scena/README.md) · [LFO e AUX stereo](patches/aux-stereo/README.md).

## Installare il firmware

1. Copia `L6max.bin` nella radice della microSD (formattata dalla L6max).
2. Sul mixer: **Menu → System → Firmware → Firmware Update → Execute**, spegni e
   riaccendi. Il tasto REC lampeggia per circa un minuto.
3. Per tornare all'originale rifai lo stesso con il `L6max.bin` 1.10 di Zoom.

La versione mostrata dal mixer è **1.48** (0.1 = 1.11, … 0.9 = 1.19, 1.0 = 1.20, 1.0.1 = 1.21, 1.1 = 1.22, 1.2 = 1.23; da 1.24 a 1.26 prove di OCTO; 1.3 = 1.27; da 1.28 a 1.31 prove di GRANA; 1.4 = 1.32; 1.5 = 1.33; da 1.34 a 1.37 prove della 1.6; 1.6 = 1.38; 1.39 e 1.40 prove del sequencer; 1.7 = 1.41; da 1.42 a 1.44 prove della 1.8; 1.8 = 1.45; 1.46 e 1.47 prove della 1.9).

## Costruire il firmware

Serve Rust (rustup) e il `L6max.bin` 1.10 originale (SHA-256 `4e20f92c…`).

```sh
scripts/build.sh ~/Downloads/L6max_v1.10_E/L6max.bin out
# con menu e display in inglese:
LINGUA=en scripts/build.sh ~/Downloads/L6max_v1.10_E/L6max.bin out/en
# altre combinazioni: SPRING=nebbia PATCHES="" scripts/build.sh …
```

Lo script scarica il toolkit alla versione provata, applica `scripts/toolkit.patch`
(efx-loader e dichiarazioni del firmware), ci copia le patch di questo repository,
esegue le prove del DSP e scrive `out/L6max.bin`.

## Editor

Apri `editor/l6max-editor.html` (in inglese `editor/l6max-editor-en.html`) in **Chrome** (anche sull'iMac 2011 con Ventura),
collega la L6max via USB e premi **Connetti**. Chrome chiede il permesso per la SysEx.
Il mixer deve stare sulla schermata principale (non in un menu) quando l'editor si collega.
Per i dettagli vedi [`docs/editor.md`](docs/editor.md).

## Limiti noti

- La CPU reale non si misura nell'emulatore: sul mixer la mostra Menu → OCTO o GRANA → Processore. Misure sul mixer:
  con la 1.5 SCIA insieme a GRANA arriva al 73 % al massimo; SCIA da sola stava al 64–67 % con la 1.4 e all'85–90 % prima
  (e poteva bloccare il mixer).
- Mixer da MIDI IN: il controllo del mixer dal jack non è provato nell'emulatore, va provato sul mixer.
- Se il processore non basta per uno dei nostri effetti e uno strumento insieme, si ferma l'effetto (IN PAUSA) e torna da
  solo quando c'è posto (RIPARTE). Con gli effetti di serie si riduce o si ferma lo strumento, che torna allo stesso modo.
- OCTO: MIDI non ancora provato sul mixer vero. I preset non si legano alle scene.
- I nomi degli effetti, dei suoni e dei pattern di fabbrica restano italiani anche nel firmware inglese.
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
