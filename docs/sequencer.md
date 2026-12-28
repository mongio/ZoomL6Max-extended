# Sequencer

In prova (il mixer mostra 1.39). Una sequenza fino a 64 passi, una nota o un accordo per passo, per OCTO, GRANA e MIDI OUT.

## Aprire, chiudere, suonare

- **LEVEL tenuto** (0,7 s) o Menu → Sequencer: si apre. **LEVEL breve**: si chiude, e se sta suonando continua.
- **PLAY/STOP**, a sequencer aperto, lo avvia dal passo 1 e lo ferma. REC resta al registratore. A sequencer chiuso PLAY è del registratore.
- **TAP** batte il tempo sulle pagine del sequencer; la sua spia segue il tempo.
- A sequencer aperto **SCENE A–D** scelgono i passi 1–8, 9–16, 17–24, 25–32; premute di nuovo 33–40, 41–48, 49–56, 57–64. Le scene
  tornano quando lo chiudi.
- PAN, EFX, AUX 2 e l'EQ restano al mixer.

## Pagine

**SUB MIX: i passi.** Prima pressione le note, seconda gli accordi. **MUTE breve** = passo muto (spia accesa), **tenuto** = passo saltato
(spia lampeggiante); di nuovo, suona. La spia del passo che suona si inverte.

**AUX 1**, tre pagine:

| Encoder | GENERALI | USCITE | PATTERN |
|---|---|---|---|
| 1 | lunghezza, 1–64 | uscita: interno, MIDI OUT, tutti e due | scegli |
| 2 | divisione, da 1/1 a 1/32 con terzine | canale MIDI OUT | carica |
| 3 | tempo, 30–300 BPM | clock: interno o esterno | salva (5 scatti) |
| 4 | scala (16) | invia clock | svuota (5 scatti) |
| 5 | tonica | note MIDI: massimo 4 o tutte | posto nel nome |
| 6 | rivolti: fermi o auto | velocity | lettera |
| 7 | durata; al massimo LEGATO | | banco |
| 8 | trasposta, ±24 semitoni | | |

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
SCALA. Tempo, clock, uscita e canale valgono per tutti i pattern.

## Provato e no

- **Nell'emulatore**: note e clock letti byte per byte sul MIDI OUT, accordi dentro OCTO e GRANA, clock esterno, SysEx di 4000 byte interi
  mentre suona, salvataggio e riavvio, 380 comandi a caso.
- **Sul mixer vero**: ancora niente.
- **Da fare**: CC, durata, velocity, probabilità, ratchet e swing per passo, arpeggio, editor.
