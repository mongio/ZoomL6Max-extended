# Sequencer

**Italiano** · [English](en/sequencer.md)

Dalla 1.7. Una sequenza fino a 64 passi, una nota o un accordo per passo, per OCTO, GRANA e MIDI OUT.

## Entrare e uscire

- **Entrare: tieni premuto LEVEL** (circa 0,7 s), oppure Menu → Sequencer → Apri.
- **Uscire: premi LEVEL.** Se sta suonando, continua. Per fermarlo premi PLAY/STOP prima di uscire, o rientra.

A sequencer aperto:

- **PLAY/STOP** lo avvia dal passo 1 e lo ferma. REC resta al registratore.
- **TAP** batte il tempo; la sua spia lo segue. Si può lasciare all'effetto: vedi [il menu](#il-menu).
- **SCENE A–D** scelgono gli otto passi sotto gli encoder: 1–8, 9–16, 17–24, 25–32; premute di nuovo 33–40, 41–48, 49–56, 57–64.
- **SUB MIX tenuto** (0,7 s) porta alle pagine di OCTO o GRANA, e accende l'ultimo usato se sono spenti. Il sequencer continua; LEVEL tenuto ci torna.
- **PAN** resta al mixer. Tutto il resto torna al mixer quando esci.

## Il display

- **In alto**: play o stop, passo e lunghezza, tempo (EXT con il clock esterno), accordo che suona. Girando un encoder c'è il suo valore.
- **Al centro**: gli otto passi, uno sotto ogni encoder, con il loro **numero**: si vede sempre quali passi hai sotto le mani, cioè quale SCENE. I trattini sono le note; sulle pagine dei valori c'è una barra. Il passo che suona
  è in negativo, quello muto è grigio, quello saltato è una X, il punto è oltre la lunghezza.
- **In basso**: tutti i 64 passi, con una riga sotto gli otto che stai vedendo.

## I passi

Un encoder per passo. Lo stesso pulsante premuto di nuovo apre la seconda pagina.

| Pulsante | Prima | Di nuovo |
|---|---|---|
| SUB MIX | nota | accordo |
| EFX | durata, 5–99 % o LEGATO | velocity |
| AUX 2 | probabilità | ratchet, da 1 a 8 colpi |
| HIGH, FREQ, MID, LOW | un CC ciascuno | |

- **Durata e velocity**: finché non le tocchi seguono il valore generale (barra vuota, `*` accanto al numero). Girando fino in fondo a
  sinistra tornano a seguirlo.
- **CC**: `---` = il passo non manda niente. Di partenza sono 74 cutoff, 71 risonanza, 73 attacco, 72 rilascio.
- **MUTE breve** = passo muto (spia accesa), **tenuto** = saltato (spia lampeggiante); di nuovo, suona. Il passo muto manda comunque i CC.

## AUX 1

| Encoder | GENERALI | ARP E CC | PATTERN |
|---|---|---|---|
| 1 | lunghezza, 1–64 | swing, dritto o 51–75 % | scegli |
| 2 | divisione, da 1/1 a 1/32 con terzine | arpeggio: spento, su, giù, su e giù, a caso | carica |
| 3 | tempo, 10–300 BPM | velocità dell'arpeggio | salva (5 scatti) |
| 4 | scala (16) | velocity generale | svuota (5 scatti) |
| 5 | tonica | numero del CC di HIGH | posto nel nome |
| 6 | rivolti: fermi o auto | numero del CC di FREQ | lettera |
| 7 | durata generale | numero del CC di MID | banco |
| 8 | trasposta, ±24 semitoni | numero del CC di LOW | |

- **Arpeggio**: le note dell'accordo una alla volta. NEL PASSO le fa stare tutte nel passo; con 1/8 … 1/64 girano a quella velocità finché il
  passo dura. Il ratchet lo raddoppia, triplica e così via.
- **CC morbidi** (nel menu): il valore scivola fino a quello del passo dopo.
- **Swing**: quanto arriva tardi il secondo di ogni coppia di passi.

## Il menu

Quello che si sceglie una volta sta in **Menu → Sequencer**, non sotto gli encoder.

| Voce | Scelte |
|---|---|
| Apri | come LEVEL tenuto |
| Tempo | **Comune**: vale quello generale, qualunque pattern carichi. **Del pattern**: caricandolo prendi il suo |
| TAP | **Acceso**: sulle pagine del sequencer batte il suo tempo. **Spento**: lì batte il tempo dell'effetto, come sul resto del mixer |
| Segui i passi | **Sì**: gli otto passi sotto gli encoder sono sempre quelli che suonano |
| Uscita | interno, MIDI OUT, tutti e due |
| Mixer su MIDI OUT | **No**: dalla presa escono solo note, CC e clock del sequencer. **Sì**: anche le note dei pad, le manopole e le scene del mixer, come di serie |
| Canale MIDI | 1–16 |
| Clock | interno, esterno |
| Invia clock | sì, no |
| Note MIDI | massimo 4, tutte |
| CC | a scatti, morbidi; si salva con il pattern |

- **Il tempo si salva sempre con il pattern**, anche con Comune. Quelli salvati prima della 1.43 non ne hanno uno e tengono quello che c'è.
- **Nessuno cambia il tempo del sequencer** tranne te e il clock esterno. I delay lo seguono, mai il contrario.
- **Delay a tempo** sta fra gli effetti, in **Menu → Mixer**: Spento, o da 1/32 terzina a 1 battuta, con terzine e puntati. TIMELAG, SCIA e CORO DELAY prendono il
  tempo dal sequencer. Vale anche a sequencer fermo, e con il clock esterno. Se il tempo è troppo lungo per l'effetto si dimezza (1/2 a 40 BPM su SCIA
  diventa 1/4). Il TEMPO dell'effetto non si gira più e TAP lo mostra soltanto. Dopo l'accensione parte quando apri il sequencer o uno strumento.
  Delay ed Echo di Zoom restano come sono.
- **Segui i passi**: mentre giri una manopola o dopo SCENE la pagina aspetta un secondo e mezzo prima di muoversi.

## CC dentro il mixer

OCTO e GRANA ricevono gli stessi CC, senza guardare il canale. 74, 71, 73 e 72 muovono filtro, risonanza, attacco e rilascio; gli altri sono
quelli elencati in [octo.md](octo.md) e [grana.md](grana.md). Il suono resta com'è all'ultimo valore: ricarica il preset per tornare indietro.

## Accordi

43. Dentro il mixer al massimo 4 note, sul MIDI OUT fino a 6.

- NOTA, OTTAVA, QUINTA
- MAGGIORE, MINORE, SUS2, SUS4, DIMINUITO, AUMENTATO
- 6, m6, 7, MAJ7, m7, m MAJ7, m7 b5, DIM7, 7 SUS4
- ADD9, m ADD9, 9, MAJ9, m9, 6/9
- 11, m11, MAJ7 #11, 13, MAJ13, m13
- 7 b9, 7 #9, 7 b5, 7 #5
- QUARTE, QUINTE, TRISTANO, MISTICO, TONI INTERI, CLUSTER
- TRIADE, SETTIMA, NONA: seguono la scala scelta. Con CROMATICA usano la scala maggiore della tonica.

Le note dei passi stanno sempre nella scala; gli accordi con un nome no. **RIVOLTI AUTO** sceglie il rivolto che muove meno le voci, senza
allontanarsi dal registro scritto.

## Clock

- **Interno**: manda Start, clock e Stop sul MIDI OUT. LFO sincronizzati e GRANA seguono il sequencer.
- **Esterno**: segue Start, Continue e Stop da MIDI IN o dal computer (porta MIDI). Dopo l'accensione apri il sequencer una volta, poi
  segue anche da chiuso. PLAY parte al clock successivo.

Le note escono dalla presa MIDI OUT, non via USB. Durante un SysEx lungo dal computer verso MIDI OUT le note aspettano la fine.

## Pattern

Sedici banchi da 32 sulla microSD: `SEQ.BIN`, `SEQ02.BIN`… con copia `.BAK`. I primi cinque sono esempi: INIZIO, QUATTRO, NEBBIA, PENTA, IN
SCALA. Le voci del menu valgono per tutti i pattern, tranne *CC*. Quelli salvati con le prove 1.39 e 1.40 si leggono.

## Provato e no

- **Sul mixer vero**: note, accordi, clock e MIDI OUT (1.39); la 1.40 e poi, con il menu e i delay a tempo, la 1.45 approvate da Mario; il MIDI OUT senza le note dei pad (1.48).
- **Misurato nell'emulatore**: durata, velocity, probabilità, ratchet, swing, arpeggio e CC, letti sul MIDI OUT e dentro OCTO e
  GRANA; SysEx di 4000 byte da MIDI IN o dal computer mentre suona, quelli dal computer verso MIDI OUT non sempre interi se il sequencer è molto fitto; salvataggio e riavvio; comandi a caso. I delay a tempo con il clock esterno solo lì.
- **Da fare**: un accordo preso dalla tastiera MIDI, tracce separate.
