# GRANA dentro la L6max

Il granulatore [GRANA per M-VAVE FM-1](https://github.com/mongio/grana-fm1) dentro il mixer, con quattro strati. Ogni
strato può essere un campione della microSD, una presa fatta al momento da un canale, o un canale **dal vivo**.

Ci sono i quattro motori, i due LFO e i preset dell'FM-1. Non ci sono i suoi effetti (ci pensa il mixer), il sequencer e
l'arpeggiatore. Il suono è a 48 kHz.

## Accendere

1. Copia i campioni `GRANA ….WAV` nella cartella `SOUND_PAD/COMUNE` della microSD: servono ai preset di fabbrica.
   Senza, GRANA parte dal preset 17, DAL VIVO, che usa il canale 1.
2. Abbassa il livello del canale 8, che deve usare l'ingresso e non l'USB.
3. **Menu → GRANA → Acceso**, poi alza piano.

GRANA è spento a ogni accensione del mixer. OCTO e GRANA suonano uno alla volta: accendendone uno l'altro si spegne.

## I pulsanti

Quattro pulsanti sono di GRANA. **Premendo di nuovo quello già acceso si passa alla sua pagina successiva.** LEVEL, PAN,
LOW, MID, FREQ e HIGH restano del mixer. **TAP** passa gli encoder al mixer e di nuovo a GRANA, come con OCTO.

| Encoder | SUB MIX 1: strati | SUB MIX 2 | SUB MIX 3 | EFX 1: grani | EFX 2: motore |
| --- | --- | --- | --- | --- | --- |
| 1 | suono 1 | pitch 1 | inizio 1 | posizione | motore |
| 2 | suono 2 | pitch 2 | inizio 2 | area | manopola 1 del motore |
| 3 | suono 3 | pitch 3 | inizio 3 | scan | manopola 2 |
| 4 | suono 4 | pitch 4 | inizio 4 | direzione | manopola 3 |
| 5 | volume 1 | pan 1 | area 1 | dimensione | manopola 4 |
| 6 | volume 2 | pan 2 | area 2 | densità | finestra |
| 7 | volume 3 | pan 3 | area 3 | spray | reverse |
| 8 | volume 4 | pan 4 | area 4 | pitch | jitter |

| Encoder | AUX 2, 1: forma | AUX 2, 2: LFO | AUX 1, 1: preset | AUX 1, 2: sampler |
| --- | --- | --- | --- | --- |
| 1 | attacco | LFO 1 forma | scegli (1–32) | strato su cui lavori |
| 2 | rilascio | LFO 1 velocità | carica | ingresso (canale 1–8) |
| 3 | filtro | LFO 1 intensità | salva | congela lo strato |
| 4 | risonanza | LFO 1 destinazione | svuota | registra (destra parte, sinistra ferma) |
| 5 | stereo | LFO 2 forma | nome: posto | salva la presa sulla microSD |
| 6 | salto | LFO 2 velocità | nome: lettera | sezione dei file lunghi |
| 7 | ripartenza | LFO 2 intensità | – | livello d'ingresso |
| 8 | tempo | LFO 2 destinazione | – | congela tutti |

## Gli strati

La manopola del suono passa da *nessuno* agli otto canali *dal vivo* e poi ai file, in ordine alfabetico: quelli di
`SOUND_PAD/COMUNE` e delle cartelle PAD1–PAD4, cioè lo stesso elenco dei pad.

- **File**: WAV a 16, 24 o 32 bit, mono o stereo (sommati in mono), di qualsiasi frequenza. In memoria ci stanno dieci
  secondi a strato. Di un file più lungo si sceglie il pezzo con *sezione*, a passi di cinque secondi.
- **Dal vivo**: lo strato tiene sempre gli ultimi dieci secondi del canale, dopo guadagno ed EQ. *Posizione* a zero è
  adesso; girando si torna indietro nel tempo. **Congela** ferma il nastro: i grani restano su quell'istante.
- **Presa**: fino a dieci secondi, suona appena finisce. Resta in memoria finché non la salvi. Salvando un preset che la
  usa si salva da sola, come `PRESA001.WAV` e così via in `SOUND_PAD/COMUNE`, quindi è pronta anche per i pad.
- **Ingresso 7 e 8**: anche quando GRANA suona al loro posto, quello che è collegato lì si può granulare.

## Le uscite

**Menu → GRANA → Uscite, MIDI**, encoder 3.

| Scelta | Cosa fa |
| --- | --- |
| **STEREO SU 8** | i quattro strati nel canale 8, ognuno con il suo pan. EQ, mandate, scene e TRACK08 sono quelli del canale |
| **CANALI 7-8** | uno strato per lato: 1 e 2 a sinistra e a destra del 7, 3 e 4 dell'8. Quattro suoni separati in TRACK07 e TRACK08, da mandare dove vuoi con i comandi dei due canali |
| **MASTER + SUB** | gli strati vanno diretti a MASTER L, MASTER R, SUB L e SUB R. L'interruttore del SUB OUT deve stare su SUB-MIX, altrimenti il display lo ricorda. In registrazione vanno solo i primi due, nella traccia MASTER |

Nella stessa pagina: encoder 1 HOLD, 2 canale MIDI, 4 PAD, 7 velocità del processore, 8 azzera il massimo.

## I pad come strati

Con **PAD** su STRATI i quattro pad sono i quattro strati (di partenza è NORMALI e i pad restano quelli di sempre):

- un tocco spegne o riaccende lo strato;
- tenendo premuto uno strato dal vivo lo congeli, o lo liberi;
- tenendo premuto uno degli altri registri dal suo ingresso finché non lasci.

La luce è fissa se lo strato suona, lenta se è congelato, veloce se registra.

## MIDI

Dalla presa **MIDI IN**, o via USB sulla porta **Mixer Control**. Canale 8 di partenza.

| Messaggio | Cosa fa |
| --- | --- |
| Note, **HOLD acceso** | l'accordo resta finché non ne premi un altro; senza note suona un DO da solo |
| Note, **HOLD spento** | quattro note insieme, con la dinamica |
| CC 64, pitch bend, CC 123 | pedale, ±2 semitoni, tutto spento |
| Clock | dà il tempo a RITMO e agli LFO a battute |
| Program Change 1–32 * | carica il preset |
| CC 20–32, 34, 48, 57, 58, 78, 79, 82–89, 110–114 * | gli stessi parametri dell'FM-1 |
| CC 74–77, 102–105, 106–109, 36–39, 40–43 * | volume, pitch, pan, inizio e area degli strati 1–4 |
| CC 53, 54, 90–93 * | congela tutti, registra lo strato scelto, strati 1–4 accesi |

\* solo con un canale scelto, non con «tutti».

## Preset

Trentadue, nei file `GRANA.BIN` e `GRANA.BAK` della microSD, con gli stessi gesti di OCTO e nomi di dodici lettere.

- **1–14** quelli dell'FM-1: VOCI, CAMPANA, ARPA, PIOGGIA, ORGANO, RITMO, VETRO, MOTORE, MARE FERMO, CATTEDRALE, CORO BASSO,
  SUSSURRO, CORDE, CAMPANE. Qui sono asciutti: aggiungi tu eco e riverbero.
- **15–16** a quattro strati: GIOSTRA (un LFO gira fra i suoni), QUARTETTO.
- **17–21** dal canale 1: DAL VIVO, OTTAVE, A RITROSO, AL RALLENTO, CORDE VIVE.

## Il processore

La pagina **Uscite, MIDI** mostra quanto usano GRANA e tutto l'audio. Sopra l'80 % GRANA dimezza i grani, poi scende a due
voci, poi va in pausa e lo scrive; riparte da sola quando c'è posto.

## Provato e no

- **Nell'emulatore**: tutto quello che è scritto qui sopra, con l'audio misurato.
- **Sul mixer vero**: ancora niente. Da guardare per primi il carico del processore, le prese mentre il mixer registra e il
  livello degli strati dal vivo.

Il codice è in [`patches/strumenti`](../patches/strumenti/README.md).
