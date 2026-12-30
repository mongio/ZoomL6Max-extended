# OCTO dentro la L6max

**Italiano** · [English](en/octo.md)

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
| 7 | intonazione 3 | LFO sul filtro | distorsione | banco (1–16) |
| 8 | intonazione 4 | velocità LFO | larghezza | HOLD |

- **TAP** su quei quattro pulsanti passa gli encoder al mixer, per le mandate SUB MIX, EFX e AUX. Di nuovo TAP su
  SUB MIX, AUX 2 o AUX 1 e tornano a OCTO. LED di TAP acceso = OCTO.
- Sugli altri pulsanti, e su EFX quando è del mixer, TAP fa quello di sempre (editor dell'effetto, tap tempo).
- **Sorgente MOD**: la voce compagna, l'altra coppia, tutte le altre.
- **Intonazione**: girando piano si muove di un decimo di semitono, veloce di più.

## Il display

Con le pagine di OCTO aperte il display mostra **una figura per ogni coppia**: a sinistra la voce 1 contro la 2, a destra la 3 contro la 4.

- **Ferma**: la coppia è intonata. Ogni intervallo giusto ha la sua figura: unisono, quinta, quarta, ottava.
- **Gira**: la coppia batte. Più gira piano, più sei vicino. Oltre poco più di un giro al secondo resta a quella velocità.
- **Si annoda**: è il MOD. Forma e sorgente MOD cambiano il disegno come cambiano il suono.
- **Grandezza**: il livello, con attacco e rilascio. La voce 1 (o 3) allarga, la 2 (o 4) alza.
- Se della coppia suona una voce sola, al posto della figura c'è la sua onda. Una voce a livello 0 non ha nemmeno il nome.

In basso ci sono le note, in alto il preset. Girando un encoder, in alto compaiono nome e valore. TAP o un altro pulsante e torna la schermata del mixer.

## Preset e banchi

Sedici banchi da trentadue posti. **Ogni banco è un file** nella radice della microSD: `OCTO.BIN` è il banco 1,
`OCTO02.BIN` il 2, e così via fino a `OCTO16.BIN`. Per aggiungere suoni basta copiare un file.

- **Banco**: gira l'encoder 7. Il mixer legge il file quando ti fermi e dice quanti suoni ci sono. Il suono che stai
  suonando non cambia finché non ne carichi un altro.
- **Carica**: scegli il posto, gira l'encoder 2 a destra.
- **Salva**: scegli il posto, scrivi il nome (8 lettere), gira l'encoder 3 a destra per cinque scatti di seguito.
  L'anello si riempie. **Svuota** funziona allo stesso modo.
- Mentre il mixer registra, il file si scrive allo STOP, e fino ad allora un banco con modifiche non si cambia.
- Ogni file ha una copia `.BAK`, usata se il primo è rovinato. HOLD, canale MIDI, banco e ultimo preset stanno in
  `OCTO.SET`. Una scheda che ha già i suoi preset non viene mai sovrascritta quando la inserisci.

Senza file sulla scheda il banco 1 ha gli otto suoni di partenza. Il **banco 2 pronto** è [`banchi/OCTO02.BIN`](../banchi/OCTO02.BIN)
(si può caricare anche dall'[editor](editor.md)):

| Posti | Suoni | |
| --- | --- | --- |
| 1–4 | ABISSO, NEBBIA, TAMPURA, MOTORE | droni scuri |
| 5–8 | ALBA, MAREA, VETRO, VOCE | accordi larghi |
| 9–10 | GONG, LAMIERA | metalli |
| 11–12 | TUONO, PULSAR | bassi |
| 13–17 | ARCHI, TASTIERA, SOLISTA, PIZZICA, DUB | da tastiera, con HOLD spento |
| 18–20 | VENTO, INSETTI, RADIO | rumori e caos |

## MIDI

Dalla presa **MIDI IN**, o via USB sulla porta **Mixer Control**. Canale 8 di partenza; si cambia in
**Menu → OCTO → Hold, MIDI → Canale MIDI** (spento, 1–16, tutti). Meglio un canale diverso da quello del mixer.

| Messaggio | Cosa fa |
| --- | --- |
| Note, **HOLD acceso** | le voci suonano sempre, ogni tasto reintona quella toccata da più tempo |
| Note, **HOLD spento** | ogni tasto apre una voce, lasciandolo sfuma; quattro insieme |
| CC 64, pitch bend, CC 123 | pedale, ±2 semitoni, tutto spento |
| Program Change 1–32 * | carica il preset del banco in uso |
| CC 0 (Bank Select) 0–15 * | banco 1–16 per i Program Change che seguono |
| CC 20–23, 24–27 * | livelli, intonazioni |
| CC 102–109, 110–117 * | le pagine EFX e AUX 2, nell'ordine della tabella |

\* solo con un canale scelto, non con «tutti».

## Dal computer

L'[editor](editor.md) ha la pagina OCTO: le stesse 24 manopole, che seguono il mixer mentre le giri, una tastiera, i preset e i
banchi da riordinare, copiare, esportare e importare via USB, senza togliere la scheda.

## A 44,1 kHz

Con **Menu → System → Sample Rate** a 44,1 kHz OCTO funziona uguale, intonato e con gli stessi tempi.

## Il processore

**Menu → OCTO → Processore** mostra quanto usa OCTO, quanto usa tutto l'audio e il massimo (encoder 8 lo azzera, TAP esce).
Se il processore non basta (oltre l'84 %, o blocchi troppo lunghi di fila) si ferma prima l'effetto, se è uno dei nostri:
il display scrive il suo nome e IN PAUSA. Torna da solo un paio di secondi dopo che c'è di nuovo posto (RIPARTE); se deve
rifermarsi subito aspetta ogni volta di più. Con gli effetti di serie OCTO toglie il delay, poi due voci, poi va in pausa, e
torna allo stesso modo. Un singhiozzo isolato, come l'avvio del registratore o un cambio di effetto, non ferma niente.

## Provato e no

- **Sul mixer**: suono, comandi, pausa e ripartenza con gli effetti pesanti.
- **Nell'emulatore**: preset e banchi (scheda assente, inserita dopo, file rovinato, salvataggio in registrazione), MIDI da
  DIN e USB, TRACK08 con le altre tracce invariate, l'editor, i 44,1 kHz.
- **Da provare**: il MIDI, i banchi e l'editor sul mixer vero, i suoni del banco 2 all'ascolto, il canale 8 impostato su USB.

L'idea viene dai synth organici a voci accoppiate come il Lyra-8 di SOMA Laboratory. Codice, nome e suoni sono nostri.
Il codice è in [`patches/strumenti`](../patches/strumenti/README.md).
