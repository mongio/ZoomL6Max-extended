# Banco Spring

Lo slot **Spring** della L6max tiene quattro effetti, uno alla volta:

- **SCIA**: delay + riverbero;
- **ORBITAL**: SUPERORBITAL di Mario Texture;
- **CORO DELAY** (0.9): chorus seguito da un delay digitale;
- **Spring originale**: il riverbero a molla di serie.

ORBITAL + SCIA (0.6–0.8) è stato tolto: costava il doppio di SCIA e bloccava il mixer.
Chi lo aveva salvato, anche in una scena, trova SCIA.

Se il processore non basta per un effetto e uno strumento (OCTO, GRANA) insieme, l'effetto si ferma e torna da solo quando
c'è di nuovo posto. Vale per tutti quelli di questo repository, anche nel banco Room (1.33).

## Quanto costano (1.33)

Istruzioni a campione stereo, contate eseguendo il codice vero; il suono è lo stesso di prima.

| | 1.32 | 1.33 |
| --- | --- | --- |
| SCIA | 735 (750 e molta più memoria dopo aver girato TEMPO, DIMENSIONE o ECO > RIV) | 235 (655 mentre girano) |
| CORALE | 816 | 234 (620) |
| TIMELAG | 440 | 121 |
| CORO DELAY | 395 | 144 |
| ORBITAL, bande / DOPPLER e ROTARY / XPHASER / flanger | 691 / 1299 / 1062 / 895 | 245 / 570 / 471 / 420 |

Fino alla 1.32 i valori che scorrono verso una nuova posizione si fermavano un soffio prima, per l'arrotondamento dei numeri:
dopo aver girato uno di quei comandi SCIA e CORALE restavano per sempre nel modo lento. Ora arrivano, e il modo lento non c'è
più.

## CORO DELAY (0.9)

Chorus stereo leggero tipo Roland/Boss davanti a un delay digitale pulito.

| Encoder | Parametro |
| --- | --- |
| 1 | CORO 0–100 % |
| 2 | VELOCITA del coro 0,1–3 Hz |
| 3 | TEMPO 20–3000 ms; cambiandolo passa al nuovo con una dissolvenza, senza piegare l'intonazione |
| 4 | RIPETIZIONI (al massimo si spengono piano: 98 %) |
| 5 | TONO delle ripetizioni |
| 6 | TAGLIO BASSI delle ripetizioni |
| 7 | STEREO: DRITTO / PING-PONG |
| 8 | CORO DIRETTO: quanto coro esce subito, prima degli echi (0 = solo echi) |

Si sceglie da **Menu → Mixer → Effetto Spring**. La scelta resta dopo lo
spegnimento. Tenendo premuto un tasto **SCENE** per salvare la scena si salva
anche l'effetto Spring scelto; richiamando la scena torna quello. Le scene
salvate prima non cambiano l'effetto.

Con SCIA, ORBITAL e CORO DELAY, **TAP** apre l'editor degli 8 encoder come prima.

Il pacchetto usa le preferenze (config-loader) e il menu (menu-loader) senza
dichiararli: li portano midi-in-mixer e pad-per-scena come unità a sé. Se
fossero dichiarati qui finirebbero dentro l'unità degli effetti e il servizio
delle preferenze non si troverebbe più (anche per le altre patch).
