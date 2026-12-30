# AUX stereo e LFO

Due aggiunte al mixer: due LFO (0.8, ampliati nella 0.9 e nella 1.0) e l'AUX stereo (0.7).

# I due LFO

**HIGH tenuto**, o **Menu → Mixer → LFO 1** / **LFO 2**, apre la loro pagina: dalla 1.47 pagina e display sono di `patches/strumenti`
(`lfo/`), che chiede qui valori e testi (`comune/lfo_ask.rs`). Gli encoder dei canali diventano:

| Encoder | Parametro |
| --- | --- |
| 1 | DESTINAZIONE: pan, livello, AUX 1, AUX 2, EFX (in AUX stereo: AUX e PAN AUX), QUAD SUB, QUAD AUX, ESA, FILTRO, EQ FREQ, EQ MID, EQ HIGH, EQ LOW; con CANALE su EFFETTO i parametri dell'effetto |
| 2 | CANALE: 1, 2, 3, 4, 5/6, 7/8, 9/10, 11/12, MASTER, SUB OUT, EFFETTO, GRANA |
| 3 | FORMA: seno, triangolo, rampa su, rampa giù, quadra, casuale |
| 4 | VELOCITÀ: da 0,02 a 10 Hz |
| 5 | SYNC: off, 1/16 terzina, 1/16, 1/8 terzina, 1/8, 1/8 puntato, 1/4 terzina, 1/4, 1/4 puntato, 1/2, 1, 2, 4, 8 battute |
| 6 | PROFONDITÀ: 0 = spento |
| 7 | con CANALE su GRANA: come si seguono gli strati |
| 8 | passa da LFO 1 a LFO 2 e viceversa |

HIGH premuto passa all'altro LFO. Si esce con **TAP**, HIGH tenuto, un altro pulsante di modo (LEVEL, PAN, AUX…) o MENU.
L'LFO continua a girare.

- L'LFO si muove **attorno al valore impostato** e non lo cambia: spento
  l'LFO, il canale torna dov'era. A profondità piena si sposta di metà corsa in
  su e metà in giù.
- Una mandata o un livello **a zero restano a zero**: l'LFO non apre un canale
  chiuso o in mute.
- I due LFO possono lavorare sullo stesso canale; sulla stessa destinazione si
  sommano.
- **Scene**: tenendo premuto SCENE si salvano tutti e due gli LFO; al richiamo
  tornano. Le scene salvate prima della 0.8 lasciano gli LFO come sono.
- **MASTER e SUB OUT** (0.9): solo *livello* (tremolo di tutta l'uscita: dal volume
  impostato in giù) e *pan* (bilanciamento).
  - Il LFO sul MASTER si sente anche nel MONITOR e finisce nella **traccia MASTER**
    registrata; le tracce dei singoli canali non cambiano.
  - Con l'interruttore del SUB OUT su MASTER, il SUB OUT segue il LFO del MASTER; il *pan*
    del SUB OUT funziona solo con l'interruttore su SUB-MIX (il display lo ricorda).
- **Clock MIDI** da MIDI IN o dalla porta USB MIDI IN/OUT: Start rimette in
  fase; se il clock si ferma l'LFO prosegue alla sua VELOCITÀ. Se arrivano due
  clock insieme vale il primo.

## Filtro del canale (1.46)

- **FILTRO** muove il taglio del filtro da DJ del canale (`patches/strumenti`, `filter`) attorno al suo encoder: vicino al centro passa da LP a HP.
  Se il filtro di quel canale è spento il display scrive FILTRO SPENTO.

## EQ del canale (1.0)

- **EQ MID**, **EQ HIGH**, **EQ LOW**: guadagno della banda. A profondità piena ±15 dB attorno al
  valore impostato, sempre entro i ±15 dB della manopola.
- **EQ FREQ**: centro dei medi, da 100 Hz a 8 kHz. Si sente solo se MID del canale non è a 0 dB:
  in quel caso il display scrive ALZA MID al posto del titolo.
- I filtri passano da un valore all'altro in 12 piccoli passi ogni 16 ms, per non sentire scatti.

## Parametri degli effetti (1.0)

Con **CANALE su EFFETTO** la manopola DESTINAZIONE scorre i parametri dell'effetto attivo, con i
nomi che hanno nell'editor (TAP). Vale per TIMELAG, CORALE, SCIA, ORBITAL e CORO DELAY; con gli
effetti di serie il display scrive SOLO EFFETTI NUOVI.

- Esclusi quelli a scatti (MODO, STEREO, HOLD) e TEMPO di CORO DELAY, che cambia in dissolvenza.
- L'LFO è **legato all'effetto** su cui l'hai impostato: con un altro effetto sta fermo (ALTRO
  EFFETTO sul display) e riprende quando torni. Girando DESTINAZIONE si lega a quello attivo.
- Le manopole dell'editor continuano a lavorare sul valore impostato, anche mentre l'LFO gira.
- Sui TEMPI dei delay (TIMELAG, SCIA) l'intonazione degli echi si piega: per un effetto nastro
  bastano pochi punti di PROFONDITÀ.

## I LED seguono l'LFO (1.1)

- L'anello del canale segue l'LFO **solo nella pagina del parametro che muove**: PAN, LEVEL, AUX 1,
  AUX 2, EFX, HIGH, FREQ, MID o LOW. Nelle altre pagine resta sul valore impostato.
- Nell'**editor dell'effetto** (TAP) si muove l'anello del parametro.
- Girando la manopola, o entrando nella pagina, l'anello mostra per 0,7 secondi il valore impostato,
  poi torna a seguire l'LFO.
- QUAD, MASTER e SUB OUT non hanno un anello che corrisponda al movimento.

## Quattro casse: QUAD SUB e QUAD AUX (0.9)

Il canale gira in cerchio su quattro casse: davanti a sinistra → davanti a destra →
dietro a destra → dietro a sinistra.

| Destinazione | Davanti | Dietro | Da alzare sul canale |
| --- | --- | --- | --- |
| QUAD SUB | MASTER L/R | SUB OUT L/R (interruttore su SUB-MIX) | LEVEL e SUB-MIX |
| QUAD AUX | MASTER L/R | AUX SEND 1/2, con AUX stereo acceso | LEVEL e AUX 1 |

Se manca qualcosa il display lo dice al posto del titolo (ALZA SUB-MIX, ALZA AUX 1,
SERVE AUX STEREO).

- FORMA è il percorso: RAMPA SU gira sempre nello stesso verso, RAMPA GIÙ nel verso opposto,
  SENO e TRIANGOLO un giro avanti e uno indietro, QUADRA salta da una cassa all'altra in
  ordine, CASUALE salta a caso.
- VELOCITÀ o SYNC è la durata di un giro intero.
- PROFONDITÀ: a 100 il suono sta tutto sul cerchio, sotto resta in parte dov'è il canale.
- Fra due casse vicine la potenza resta costante.
- LEVEL e SUB-MIX (o AUX 1) fanno da equilibrio fra davanti e dietro.
- Un canale stereo ruota tenendo la sua larghezza: sinistro e destro stanno su due casse vicine.

## Sei casse: ESA (1.6)

Vale per qualsiasi canale. Il giro, verso destra: MASTER L → MASTER R → AUX SEND 2 → SUB OUT R → SUB OUT L → AUX SEND 1. Le casse
del MASTER davanti, quelle degli AUX ai lati, quelle del SUB OUT dietro. Servono l'AUX stereo, l'interruttore del SUB OUT su SUB-MIX
e, sul canale, LEVEL, SUB-MIX e AUX 1 alzati. Forme, velocità e profondità come per QUAD.

## Gli strati di GRANA (1.6)

Con CANALE su **GRANA** e le sue uscite su MASTER + AUX o MASTER + SUB girano i quattro strati, che escono separati. La destinazione è
QUAD (le quattro uscite scelte in GRANA) o ESA (tutte e sei). L'encoder 7, STRATI:

- **IN CERCHIO**: a distanze uguali, tutti nello stesso verso;
- **OPPOSTI**: 1 e 3 in un verso, 2 e 4 nell'altro;
- **IN FILA**: uno vicino all'altro, il primo davanti;
- **UNITI**: tutti nello stesso punto.

A profondità 0 ogni strato sta sulla sua uscita. L'AUX stereo qui non serve.

Un task calcola i guadagni ogni 16 ms con le curve di serie e li manda come
rampe di serie da 16 ms (`l6max/src/lfo.rs`).

Prove (emulatore, firmware completo, guadagni letti in memoria): le cinque
destinazioni, canale mono e stereo, scene A/B, AUX stereo, riaccensione,
ritorno esatto ai valori di partenza, byte di clock sui due ingressi. Forme e
aggancio al clock provati al computer con lo stesso codice (120 BPM: errore di
fase sotto 0,3 % del ciclo). Dalla 0.9 anche
l'audio in uscita, con un tono in ingresso: cerchio nell'ordine giusto e potenza costante su
canale mono e stereo, QUAD AUX, MASTER, SUB OUT, traccia MASTER registrata.

# AUX stereo (0.7)

Le due uscite AUX possono diventare un'unica mandata stereo.
Si sceglie da **Menu → Mixer → Modo AUX → AUX stereo / AUX mono**. La scelta
resta salvata anche dopo lo spegnimento.

## AUX mono

Le due AUX funzionano esattamente come nel firmware di serie: in questo modo
la patch non interviene.

## AUX stereo

- **AUX SEND 1 è il sinistro e AUX SEND 2 è il destro** della mandata stereo.
- **Encoder in modo AUX 1**: regola quanto di ogni canale va nell'AUX stereo.
  Il punto pre/post fader è quello impostato per AUX 1.
- **Encoder in modo AUX 2**: è il **pan del canale nell'AUX stereo**, un pan
  separato da quello principale.
  - Quando passi in stereo parte uguale al pan principale del canale, poi lo
    puoi spostare per avere nel mix delle cuffie o del monitor una posizione
    diversa da quella del master.
  - Segue la stessa legge del pan principale.
  - Il valore è quello di AUX 2 del canale, quindi viene salvato con le scene.
  - Dalla 0.9 il display mostra la posizione: L 25%, CENTER, R 100%.
- **Canali stereo (5/6 … 11/12)**: sinistro e destro restano separati, non
  vengono sommati in mono come nelle AUX di serie. L'encoder AUX 2 fa da
  bilanciamento, come il pan principale dei canali stereo.
- **Mute**: c'è un solo mute per canale.
  - **AUX 1 + mute** e **AUX 2 + mute** (tenendo premuto AUX e premendo mute)
    lo attivano o lo tolgono allo stesso modo.
  - Le due spie mostrano sempre lo stesso stato.
  - Il pan dell'AUX non cambia.
- **Tornare in mono**:
  - ogni canale riprende la mandata AUX 2 e il mute AUX 2 che aveva in mono;
  - se nel frattempo hai spento il mixer, la mandata AUX 2 riparte da 0;
  - ripassando in stereo i pan dell'AUX tornano come li avevi lasciati, finché
    il mixer resta acceso; dopo una riaccensione ripartono dal pan principale.

Sound pad ed effetto interno non sono nelle mandate AUX, come nel firmware di
serie.

I limiter delle due uscite AUX lavorano insieme (1.0, vedi in fondo).

## Come funziona

Ogni guadagno AUX passa per la funzione di serie che lo calcola, canale per
canale (0x8005fec0: corsia, riga, rampa). In stereo questa patch calcola lei
le righe AUX 1 e AUX 2:

    guadagno = mandata AUX 1 (× livello × mute se post) × fattore L o R del pan AUX

Il pan AUX è il valore AUX 2 del canale, letto con le tabelle di pan di serie
(0x800a6ebc per i canali mono, 0x8009486c per il bilanciamento dei canali
stereo). Il mute (0x80053640) in stereo usa sempre il mute di AUX 1 e copia il
suo stato su quello di AUX 2, così le due spie coincidono.

L'idea viene da fredguile/zoom-l6max-firmware (AUX stereo); il codice è
scritto per questo toolkit.

## Prove

- Emulatore con il firmware completo, guadagni letti in memoria con gdb:
  - mono come il firmware di serie;
  - stereo con il canale 1 al centro (L = R) e i canali 5/6 separati
    (corsia 5 solo a sinistra, corsia 6 solo a destra);
  - pan AUX tutto a sinistra (L × 1,41, R 0);
  - mute AUX 2 e poi AUX 1 sullo stesso canale (entrambe le spie si attivano
    e poi si spengono, il pan resta);
  - ritorno in mono e di nuovo in stereo con i pan ricordati;
  - riavvio in stereo.
- **Da fare**: la misura dell'audio in uscita. Il caso
  `tests/emulator/cases/l6max/aux-stereo.toml` (mono, stereo, pan e di nuovo
  mono, con l'acquisizione TDM `L6_AUDIO_TDM_CAPTURE`) è scritto ma non è
  ancora arrivato in fondo con un risultato valido.

Autore: Mario (mongio), GPL-3.0-or-later.

## Limiter collegati (1.0)

In stereo i limiter delle due uscite AUX lavorano insieme: se un picco ne fa scendere una, scende
anche l'altra della stessa misura e l'immagine non si sposta. In mono restano indipendenti, come di
serie. Provato nell'emulatore: con AUX 1 oltre il limite AUX 2 cala della stessa quantità in stereo e
non cambia in mono.
