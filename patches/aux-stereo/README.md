# AUX stereo (L6max Extended 0.7)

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
  - Il display mostra il valore come se fosse una mandata: a metà corsa
    (64) il canale è al centro.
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

I due limiter delle uscite AUX restano indipendenti: se uno dei due limita,
l'immagine stereo si sposta un poco. Il collegamento dei limiter
(come in fredguile/zoom-l6max-firmware) è in lista.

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
