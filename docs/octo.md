# OCTO dentro la L6max

Un drone synth a quattro voci che suona nel **canale 8** al posto dell'ingresso. È il fratello leggero di
[OCTO per M-VAVE FM-1](https://github.com/mongio/OCTO-FM1), con il motore riscritto per il processore del mixer.

Quattro generatori liberi in due coppie, che si modulano a vicenda; poi un filtro passa-basso con risonanza, un
doppio delay incrociato e una distorsione. Livello, pan, EQ, mandate, LFO, scene e registrazione (TRACK08) sono
quelli del canale 8.

## Accendere

1. Abbassa il livello del canale 8, che deve usare l'ingresso e non l'USB.
2. **Menu → OCTO → Acceso**, poi alza piano. Si parte dall'ultimo preset usato.

OCTO è spento a ogni accensione del mixer. Finché è acceso, quello che è collegato al canale 8 non si sente.

## I pulsanti

Con OCTO acceso quattro pulsanti sono suoi. **LEVEL, PAN, LOW, MID, FREQ e HIGH restano del mixer.**

| Encoder | SUB MIX: voci | EFX: timbro | AUX 2: tempo e spazio | AUX 1: preset |
| --- | --- | --- | --- | --- |
| 1 | livello 1 | MOD voci 1-2 | attacco | scegli (1–32) |
| 2 | livello 2 | MOD voci 3-4 | rilascio | carica |
| 3 | livello 3 | sorgente MOD | glide | salva |
| 4 | livello 4 | forma | deriva | svuota |
| 5 | intonazione 1 | filtro | tempo delay | nome: posto |
| 6 | intonazione 2 | risonanza | delay | nome: lettera |
| 7 | intonazione 3 | LFO sul filtro | distorsione | – |
| 8 | intonazione 4 | velocità LFO | larghezza | – |

- **TAP** su quei quattro pulsanti passa gli encoder al mixer, per le mandate SUB MIX, EFX e AUX. Di nuovo TAP su
  SUB MIX, AUX 2 o AUX 1 e tornano a OCTO. LED di TAP acceso = OCTO.
- Sugli altri pulsanti, e su EFX quando è del mixer, TAP fa quello di sempre (editor dell'effetto, tap tempo).
- **Sorgente MOD**: la voce compagna, l'altra coppia, tutte le altre.
- **Intonazione**: girando piano si muove di un decimo di semitono, veloce di più.

## Preset

Trentadue posti sulla microSD; i primi otto hanno già un suono e si possono cambiare.

- **Carica**: scegli il posto, gira l'encoder 2 a destra.
- **Salva**: scegli il posto, scrivi il nome (8 lettere), gira l'encoder 3 a destra per cinque scatti di seguito.
  L'anello si riempie. **Svuota** funziona allo stesso modo.
- Mentre il mixer registra, il file si scrive allo STOP.
- I file sono `OCTO.BIN` e `OCTO.BAK` (la copia, usata se il primo è rovinato) nella radice della scheda. Tengono
  anche HOLD, canale MIDI e ultimo preset. Una scheda che ha già i suoi preset non viene mai sovrascritta quando la
  inserisci.

## MIDI

Dalla presa **MIDI IN**, o via USB sulla porta **Mixer Control**. Canale 8 di partenza; si cambia in
**Menu → OCTO → HOLD, MIDI, CPU**, encoder 2 (spento, 1–16, tutti). Meglio un canale diverso da quello del mixer.

| Messaggio | Cosa fa |
| --- | --- |
| Note, **HOLD acceso** | le voci suonano sempre, ogni tasto reintona quella toccata da più tempo |
| Note, **HOLD spento** | ogni tasto apre una voce, lasciandolo sfuma; quattro insieme |
| CC 64, pitch bend, CC 123 | pedale, ±2 semitoni, tutto spento |
| Program Change 1–32 * | carica il preset |
| CC 20–23, 24–27 * | livelli, intonazioni |
| CC 102–109, 110–117 * | le pagine EFX e AUX 2, nell'ordine della tabella |

\* solo con un canale scelto, non con «tutti».

## Il processore

La pagina **HOLD, MIDI, CPU** mostra quanto usa OCTO, quanto usa tutto l'audio e il massimo (encoder 8 lo azzera).
Sopra l'80 % OCTO toglie il delay, poi due voci, poi va in pausa e lo scrive sul display. Quando scegli un effetto più
leggero riparte da solo. Sul mixer vero **SCIA lo manda in pausa**; anche TIMELAG può farlo.

## Provato e no

- **Sul mixer**: suono, comandi, pausa e ripartenza con gli effetti pesanti.
- **Nell'emulatore**: preset (scheda assente, inserita dopo, file rovinato, salvataggio in registrazione), MIDI da
  DIN e USB, TRACK08 con le altre tracce invariate.
- **Da provare**: il MIDI sul mixer vero, il canale 8 impostato su USB.

L'idea viene dai synth organici a voci accoppiate come il Lyra-8 di SOMA Laboratory. Codice, nome e suoni sono nostri.
Il codice è in [`patches/strumenti`](../patches/strumenti/README.md).
