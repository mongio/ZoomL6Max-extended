# Guida all'uso

**Italiano** · [English](en/guide.md)

Tutto quello che L6max Extended 1.8 aggiunge al mixer, in ordine d'uso. Per i dettagli ci sono le guide di
[OCTO](octo.md), [GRANA](grana.md), del [sequencer](sequencer.md) e dell'[editor](editor.md).

1. [Installare](#installare) · 2. [Primi cinque minuti](#primi-cinque-minuti) · 3. [Di chi sono gli encoder](#di-chi-sono-gli-encoder)
4. [Effetti](#effetti) · 5. [Campioni e pad](#campioni-e-pad) · 6. [Scene](#scene) · 7. [OCTO e GRANA](#octo-e-grana)
8. [Sequencer](#sequencer) · 9. [LFO](#lfo) e [filtro](#filtro-dei-canali) · 10. [AUX stereo](#aux-stereo) · 11. [Registrare e suonare sopra](#registrare-e-suonare-sopra)
12. [Looper](#looper) · 13. [MIDI](#midi) · 14. [44,1 kHz](#441-khz) · 15. [Editor](#editor) · 16. [Se qualcosa non va](#se-qualcosa-non-va)

## Installare

1. Costruisci `L6max.bin` dal firmware Zoom 1.10 (vedi il [README](../README.md#costruire-il-firmware)) e copialo nella radice
   della microSD, formattata dalla L6max.
2. Copia lì anche `OCTO02.BIN` e `GRANA02.BIN` dalla cartella [`banchi`](../banchi): sono venti suoni pronti per ciascuno
   strumento. Non toccano i tuoi.
3. Per i preset di GRANA servono otto campioni: `python3 scripts/campioni-grana.py CARTELLA` li crea, poi vanno copiati in
   `SOUND_PAD/COMUNE`.
4. Sul mixer: **Menu → System → Firmware → Firmware Update → Execute**, poi spegni e riaccendi. REC lampeggia per circa
   un minuto. Alla fine il mixer mostra **1.45**. C'è anche il firmware in inglese: suona uguale e legge gli stessi file.

Per tornare indietro si fa lo stesso con il `L6max.bin` 1.10 di Zoom.

## Primi cinque minuti

1. **Un effetto.** Premi EFX, scegli Spring: il display scrive SCIA. Alza la mandata EFX di un canale. Batti il tempo su **TAP**,
   poi tienilo premuto mezzo secondo e gira l'encoder 8 (ECO > RIV): da solo delay a solo riverbero.
2. **Un synth.** Abbassa il livello del canale 8. **Menu → GRANA → Acceso** (o OCTO), poi alza piano. Premi AUX 1, scegli un
   preset con l'encoder 1 e caricalo girando il 2 a destra.
3. **I pad.** Copia i tuoi WAV in `SOUND_PAD/COMUNE`, assegnali da **Menu → Sound Pad → Sound Assign**, poi tieni premuto
   SCENE A: quei pad sono suoi.

## Di chi sono gli encoder

Gli otto encoder servono il mixer, l'effetto o il synth. Il display lo scrive quando cambia.

| Vuoi regolare | Fai così | Il display scrive |
| --- | --- | --- |
| il mixer | premi LEVEL, PAN o un pulsante dell'EQ | |
| l'effetto | da una di quelle pagine tieni premuto **TAP** mezzo secondo | EDIT / SCIA |
| OCTO o GRANA accesi | premi SUB MIX, EFX, AUX 2 o AUX 1 | EDIT GRANA |
| le mandate SUB MIX, EFX e AUX con un synth acceso | su quella pagina premi **TAP** | ENCODER / MIXER |

- **SUB MIX tenuto** (0,7 s) porta al synth, da qualsiasi pagina: se è spento accende l'ultimo che hai usato, se è già acceso apre la sua prima pagina
  senza toccare il suono. Il display scrive OCTO o GRANA. Se sei già sulle sue pagine, continua a tenere: a **1,5 s** passa all'altro. Per spegnere si
  usa il menu.
- Dall'effetto al synth basta premere uno dei suoi quattro pulsanti.
- Con GRANA, premendo di nuovo lo stesso pulsante si passa alla sua pagina successiva.
- Per uscire dall'effetto si fa lo stesso gesto. L'effetto continua a suonare.
- Con CORALE e ORBITAL, che non hanno un tempo da battere, basta un tocco di TAP.

## Effetti

Gira un effetto alla volta. Hall, Delay, Echo e AI NR sono quelli di serie. Negli altri due posti scegli tu:

- **Menu → Mixer → Effetto Room**: TIMELAG, CORALE, Room originale o **Tutti**;
- **Menu → Mixer → Effetto Spring**: SCIA, ORBITAL, CORO DELAY, Spring originale o **Tutti**.

Con **Tutti** il pulsante dell'effetto passa per ognuno, originale compreso, con il nome sul display.

| Effetto | Cos'è |
| --- | --- |
| **TIMELAG** | delay a nastro lungo, fino a 3,4 secondi. Con HOLD il loop resta |
| **CORALE** | chorus leggero dentro un riverbero |
| **SCIA** | delay che entra in un riverbero denso |
| **ORBITAL** | bande che girano nello stereo, Doppler, rotary, phaser e flanger |
| **CORO DELAY** | chorus davanti a un delay digitale |

**TAP** con TIMELAG, SCIA e CORO DELAY:

- **tocchi brevi**: battono il tempo, come con Delay ed Echo di Zoom; il tasto lampeggia a quel tempo e il display dice i ms e i
  **BPM**. Girando l'encoder si leggono solo i ms;
- **tenuto mezzo secondo**: gli encoder diventano quelli dell'effetto; di nuovo, e tornano al mixer.

I comandi:

| Encoder | TIMELAG | SCIA | ORBITAL |
| --- | --- | --- | --- |
| 1 | TEMPO 20–3400 ms | TEMPO 20–2000 ms | MODO (DEEP … XJET) |
| 2 | RIPETIZIONI 0–100 % | RIPETIZIONI 0–100 % | VELOCITA |
| 3 | TONO | TONO ECO | SPREAD |
| 4 | USURA (wow/flutter) | DECADIMENTO | EQ AMT |
| 5 | SATURAZIONE | SMORZAMENTO | MOTION |
| 6 | STEREO: DRITTO / PING-PONG | DIMENSIONE 50–150 % | DEPTH |
| 7 | LARGHEZZA 0–50 % | MODULAZIONE | SWEEP |
| 8 | HOLD (si spegne cambiando effetto) | ECO > RIV (0 = solo delay, 100 = solo riverbero) | PEAK EQ |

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

I valori restano anche spegnendo il mixer, e ogni scena tiene i suoi (HOLD escluso). Stanno in `EFFETTI.TXT`, nella radice della
microSD: senza scheda durano finché il mixer è acceso. Si regolano anche dall'[editor](editor.md).

**Ogni registrazione ricorda il suo effetto.** Zoom salva il mixer nella cartella della registrazione e lo rimette quando la scegli,
o all'accensione se è quella in primo piano; di Room e Spring però scrive solo il posto. Accanto al suo file ora c'è il nostro
`EFFETTI.TXT`, con l'effetto e i valori: una registrazione fatta con SCIA torna con SCIA. Quelle vecchie lo ricevono la prima volta
che le lasci per un'altra; fino ad allora aprono Room o Spring con l'effetto che c'è in quel momento.

**Se il processore non basta** per l'effetto e un synth insieme, l'effetto si ferma (IN PAUSA) e torna da solo dopo un paio di
secondi quando c'è posto (RIPARTE). Il carico si legge in **Menu → GRANA (o OCTO) → Processore**.

## Campioni e pad

I pad e GRANA leggono gli stessi file, da cinque cartelle della microSD: **`SOUND_PAD/COMUNE`**, quella giusta per i campioni
nuovi, e `PAD1`–`PAD4`, quelle di serie. Il mixer ne fa un elenco solo, in ordine alfabetico, al massimo mille file.

- Le altre cartelle e le sottocartelle non si vedono: per raggruppare usa l'inizio del nome (`DRONE 01`, `VOCE 01`).
- Dai a ogni file un nome diverso. Spostarlo da una cartella all'altra va bene, rinominarlo no: scene e preset lo perdono.
- I pad vogliono WAV alla frequenza del mixer; GRANA li legge a qualsiasi frequenza. L'[editor](editor.md) converte MP3, M4A,
  FLAC, OGG e WAV.

In **Menu → Sound Pad**:

| Voce | Cosa fa |
| --- | --- |
| **Sound Assign** | il campione di ogni pad |
| **Play Mode** | One-shot, Loop, Hold e **Pausa** |
| **Pad EFX e fade** | encoder 1–4: mandata EFX dei pad; 5: di quale pad sono i fade; 6 e 7: fade in e fade out, fino a 5 s; 8: uno alla volta. Si esce con TAP |
| **Pad insieme** | Normale, oppure Uno alla volta: il pad nuovo entra mentre l'altro sfuma |
| **Pad per scena** | Acceso o Spento |
| **Pad al cambio** | al cambio di scena un pad che suona si ferma, sfuma, oppure sfuma e riparte con il campione nuovo |

**Dall'editor** (scheda Pad) prepari tutte le scene in una volta: campione, modo, livello, fade in, fade out e mandata effetti di ogni pad, e *Uno alla volta*.
[Come si fa](editor.md#pad-per-scena)

**Pausa**: un clic parte, il successivo mette in pausa, quello dopo riprende da lì quando rilasci. Tenendo premuto 1,3 secondi si
riavvolge.

## Scene

- **Tieni premuto SCENE A–D** per salvare, **premi** per richiamare.
- Con la scena si salvano il mixer, l'effetto scelto per Room e Spring, i valori dei nostri effetti, i due LFO e i quattro pad (campione, volume, modo, fade,
  mandata EFX, uno alla volta).
- I pad si salvano solo tenendo premuta **la scena in cui sei**. Se da A tieni premuto B, B riceve mixer, effetto e LFO ma
  tiene i suoi pad: il display dice PAD SCENA B, NON COPIATI. Vale anche per la prima scena dopo l'accensione, se ha già dei pad suoi.
  Per metterceli: premi la scena, sistema i pad, poi tienila premuta.
- I preset di OCTO e GRANA e i pattern del sequencer non fanno parte della scena.
- La tabella dei pad è in `SOUND_PAD/SCENEPAD.TXT` e si può [modificare dal computer](../patches/pad-per-scena/README.md#la-tabella-sulla-scheda).

## OCTO e GRANA

Due strumenti dentro il mixer, uno alla volta, nel **canale 8**: fader, pan, EQ, mandate, LFO e registrazione sono i suoi.
Prima di accenderli abbassa il canale 8, che deve usare l'ingresso e non l'USB. Sono spenti a ogni accensione del mixer.

- **[OCTO](octo.md)**: drone synth a quattro voci che si modulano a vicenda, con filtro, doppio delay e distorsione.
- **[GRANA](grana.md)**: granulatore a quattro strati. Ogni strato è un campione, una presa fatta al momento o un canale dal vivo.

| Pulsante | OCTO | GRANA |
| --- | --- | --- |
| SUB MIX | livello e intonazione delle voci | strati: suono e volume; pitch e pan; inizio e area |
| EFX | modulazione, forma, filtro, LFO | grani; motore |
| AUX 2 | attacco, rilascio, delay, distorsione | forma e filtro; due LFO |
| AUX 1 | preset, banchi, HOLD | preset, banchi, HOLD; sampler |

**MUTE**, su queste pagine, dice nome e valore dell'encoder che ha sotto, senza cambiarlo; tenuto un secondo sulle pagine degli strati di
GRANA spegne o riaccende lo strato, con la spia rossa. Le spie dei mute dei canali lì non si vedono. Per zittire un canale passa a PAN, LEVEL o EQ.

**HOLD** acceso: suonano da soli. Spento: suonano solo con i tasti di una tastiera MIDI o dell'editor.

**Preset**, nella pagina AUX 1: encoder 1 sceglie, 2 a destra carica, 3 a destra per cinque scatti salva, 4 allo stesso modo
svuota, 5 e 6 scrivono il nome, 7 cambia banco. Ogni banco è un file della microSD, sedici banchi da trentadue posti.

## Sequencer

Una linea fino a 64 passi, una nota o un accordo per passo, per OCTO, GRANA e MIDI OUT. **[Guida completa](sequencer.md)**

- **LEVEL tenuto** lo apre (o Menu → Sequencer → Apri), **LEVEL premuto** lo chiude e lui continua a suonare. PLAY/STOP lo avvia e lo ferma, TAP batte
  il tempo, SCENE A–D scelgono gli otto passi sotto gli encoder.
- SUB MIX: note, poi accordi. EFX: durata, poi velocity. AUX 2: probabilità, poi ratchet. HIGH, FREQ, MID, LOW: un CC per passo. AUX 1:
  generali, swing e arpeggio, pattern.
- **Menu → Sequencer**: uscite, clock, tempo comune o del pattern, TAP, segui i passi. I **delay a tempo** sono in Menu → Mixer.
- **SUB MIX tenuto** ti porta al synth, e lo accende se è spento; il sequencer continua. LEVEL tenuto ti riporta al sequencer.
- Ha la sua scheda anche nell'editor.

## LFO

**HIGH tenuto** (0,7 s), o Menu → Mixer → LFO 1 / LFO 2, apre la loro pagina: 1 destinazione, 2 canale, 3 forma, 4 velocità, 5 sync,
6 profondità. **HIGH premuto** passa all'altro LFO; HIGH tenuto di nuovo, TAP o un altro pulsante chiudono, e gli LFO continuano.

- **Il display** mostra l'onda, il punto dov'è adesso, che cosa muove, il tempo e la profondità. Se anche l'altro LFO è attivo, a destra
  c'è il suo numero con un punto che si muove. In basso, se serve, perché non si sente (per esempio FILTRO SPENTO).
- **I MUTE** dicono nome e valore dell'encoder che hanno sotto, senza cambiarlo. La spia di HIGH lampeggia finché la pagina è aperta.
- Con il sequencer aperto HIGH tenuto non vale: lì è la sua pagina dei CC. Dal menu si apre lo stesso.

- Muove pan, livello, AUX, EFX, **filtro** ed EQ di un canale, MASTER e SUB OUT, oppure i parametri dell'effetto (canale su EFFETTO).
- **QUAD SUB** e **QUAD AUX** fanno girare un canale su quattro casse, **ESA** su sei: MASTER davanti, AUX ai lati, SUB OUT dietro.
- Con il canale su **GRANA** girano i suoi quattro strati; l'encoder 7 dice come si seguono.
- Gira attorno al valore impostato e non lo cambia: a profondità 0 tutto torna com'era.
- **SYNC** va da 1/16 terzinato a 8 battute, con terzine e puntati, e segue il sequencer o il clock MIDI.
- Dall'editor si regolano tutti, anche quelli di ogni scena.

[Tutti i dettagli](../patches/aux-stereo/README.md).

## Filtro dei canali

Un filtro per canale, come sui mixer da DJ. **FREQ tenuto** (0,7 s) li accende o li spegne tutti; finché sono accesi la spia di FREQ
lampeggia, su qualsiasi pagina.

Sulla pagina FREQ, a filtri accesi:

- **gli encoder** sono il taglio. Al centro il filtro non c'è. A sinistra toglie gli alti (LP), fino al silenzio a fine corsa; a destra toglie i bassi (HP);
- **i MUTE** mettono o tolgono il filtro sul loro canale: spia accesa = filtrato. La prima volta nessun canale lo ha.

Sulle altre pagine i MUTE sono quelli di sempre e i filtri continuano a suonare.

- **Menu → Mixer → Filtro**, per tutti i canali: **Risonanza** Leggera, Media o Forte; **Corsa** Normale, Rapida o Scattante, cioè quanto presto
  morde lasciando il centro. Gli estremi non cambiano.
- Spegnendoli tutti, canali e tagli restano: riaccendendo ritrovi tutto. La frequenza dei medi resta quella impostata; per cambiarla spegni i filtri.
- **Scene**: tenendo premuto SCENE si salvano canali e tagli. L'accensione generale no: la decidi solo tu. All'accensione del mixer i filtri sono spenti.
- **Registrazione**: la traccia MASTER prende il filtro, le tracce dei singoli canali restano pulite.
- Con il sequencer aperto FREQ è la sua pagina dei CC: i filtri suonano, ma per toccarli esci con LEVEL.
- Un LFO può muovere il taglio: destinazione **FILTRO**. Con il SYNC va a tempo.

## AUX stereo

**Menu → Mixer → Modo AUX → AUX stereo**: AUX SEND 1 diventa il sinistro e AUX SEND 2 il destro. L'encoder in AUX 1 è la mandata,
in AUX 2 il pan del canale in quella mandata. In AUX mono è tutto come di serie.

## Registrare e suonare sopra

OCTO e GRANA si registrano nella traccia 8 (GRANA nella traccia MASTER con le uscite dirette, solo i primi due strati).

**In play non si sentono**, come tutto quello che è collegato ai canali: le tracce registrate prendono il posto degli ingressi.
Per aggiungere parti usa il **BOUNCE** di Zoom: premi BOUNCE, le otto tracce diventano una traccia stereo, poi premi REC e la senti
mentre registri. Senza bounce, registrare di nuovo cancella le tracce.

## Looper

**Menu → Looper**, quello di derekstavis: quattro parti audio o MIDI, la prima decide la lunghezza. Nella sua schermata SCENE
A–D mettono in muto le parti. [Istruzioni](https://github.com/derekstavis/zoom-l6-hacks/tree/main/patches/looper).

## MIDI

- **OCTO e GRANA** ricevono dalla presa MIDI IN e dall'USB (porta Mixer Control), sul canale 8 di partenza. Si cambia in
  **Menu → OCTO → Hold, MIDI** o **Menu → GRANA → Uscite, MIDI**.
- **Il mixer dalla presa MIDI IN**: **Menu → Mixer → Mixer da MIDI IN → Acceso**. Di partenza è spento.
- **MIDI OUT è del sequencer.** Di serie il mixer ci manda anche una nota per ogni pad che suona (60, 62, 64, 65), un CC per ogni manopola e il
  cambio di scena, che un synth collegato lì prende per suoi. Se ti servono: **Menu → Sequencer → Mixer su MIDI OUT → Sì**. Sull'USB ci sono sempre.
- **SysEx lunghi**: da MIDI IN a USB passano interi.

## 44,1 kHz

**Menu → System → Sample Rate → 44.1kHz → Yes**: il mixer si spegne e, riacceso, lavora tutto a 44,1. A quella frequenza i pad e
il registratore leggono solo file a 44,1 kHz.

## Editor

Apri l'[editor](https://mongio.github.io/Editor-Lab/) in Chrome o Edge, collega la L6max via USB e premi **Connetti**, con il
mixer sulla schermata principale. Mixer, pad, impostazioni, OCTO, GRANA, sequencer, preset e banchi. [Guida dell'editor](editor.md).

## Se qualcosa non va

| Succede | Perché, e cosa fare |
| --- | --- |
| OCTO o GRANA muti | HOLD è spento e non arrivano note; canale 8 abbassato o su USB; il registratore è in play |
| GRANA parte da DAL VIVO | mancano i campioni `GRANA ….WAV` in `SOUND_PAD/COMUNE` |
| IN PAUSA sul display | il processore è pieno: l'effetto torna da solo, oppure scegline uno più leggero |
| Gli encoder non muovono il mixer | sono dell'effetto o del synth: TAP. Del sequencer: LEVEL |
| PAD 1 / FILE ASSENTE | il campione di quella scena non è più sulla scheda |
| Un pad non prende il file | il WAV non è alla frequenza del mixer |
| METTI SUB-MIX | l'uscita scelta vuole l'interruttore del SUB OUT su SUB-MIX |
| Un synth sul MIDI OUT si inceppa con i pad | riceve anche le note dei pad: Menu → Sequencer → Mixer su MIDI OUT → No |
| L'editor non si collega | esci dai menu del mixer e premi Connetti; altrimenti scegli le porte nella scheda Porte MIDI |
| Il telefono registra muto | alza il volume generale del mixer |
