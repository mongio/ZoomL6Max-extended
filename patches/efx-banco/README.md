# Banco Spring

Lo slot **Spring** della L6max tiene quattro effetti, uno alla volta:

- **SCIA**: delay + riverbero;
- **ORBITAL**: SUPERORBITAL di Mario Texture;
- **CORO DELAY** (0.9): chorus seguito da un delay digitale;
- **Spring originale**: il riverbero a molla di serie.

Con **Tutti** (1.6), l'ultima voce del menu, il pulsante dell'effetto passa per ognuno, in quest'ordine, e poi va a Delay. Vale anche per
[Effetto Room](../efx-banco-room/README.md): TIMELAG, CORALE, Room originale.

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

## Valori, TAP e spie (1.6)

Valgono per tutti i nostri effetti, anche del banco Room (`keeper.rs` e `kept.rs` in efx-loader, dentro
[`scripts/toolkit.patch`](../../scripts/toolkit.patch)).

- **TAP** con un effetto che ha un tempo (TIMELAG, SCIA, CORO DELAY): i tocchi brevi lo battono, tenuto mezzo secondo apre o chiude
  gli encoder. Con CORALE e ORBITAL un tocco apre e chiude gli encoder.
  Dopo un tocco il display dice `TEMPO 500 MS` e `120 BPM`; l'encoder del tempo dice solo i ms.
- **Spia** di Room o Spring quando suona uno dei nostri: accesa, con un buio di un decimo di secondo a ogni battuta, nello stesso
  istante in cui si accende TAP. Sotto i 300 ms ne salta una su due (o tre su quattro…), per non tremolare. CORALE e ORBITAL: ogni due
  secondi.
- **`EFFETTI.TXT`** nella radice della microSD: `N` sono i valori di adesso, scritti quattro secondi dopo l'ultima modifica; `A`–`D`
  quelli delle scene, scritti quando tieni premuto SCENE. Gli otto numeri sono gli encoder: ms, %, decimi di Hz, scelte da 0; `-`
  lascia com'è. HOLD non si salva mai. Durante una registrazione il file aspetta lo STOP.

```
A SCIA=375 45 60 70 35 100 40 50
A TIMELAG=1500 60 60 25 30 0 0 -
```

Una scena salvata prima della 1.6 non ha valori suoi: richiamandola restano quelli di adesso. La riga `T` dice a quale registrazione
appartengono i valori di adesso.

## Registrazioni (1.6)

Zoom tiene il mixer di ogni registrazione in `L6MAXPRJDATA.prj`, nella sua cartella; dell'effetto scrive solo il tipo (Room, Spring…).
Accanto mettiamo `EFFETTI.TXT`:

```
ROOM=TIMELAG
SPRING=SCIA
N SCIA=500 33 60 70 35 50 40 0
```

`ZOOM` è l'effetto originale. Seguiamo Zoom passo per passo:

- quando prende il mixer com'è (STOP di una registrazione, passaggio a un'altra) prendiamo effetto e valori;
- quando scrive il suo file scriviamo il nostro. A volte riscrive una registrazione con quello che aveva già, e così facciamo noi;
- quando ne carica una, rimettiamo l'effetto prima che lo applichi. Senza il nostro file non cambia niente.

All'accensione, se la registrazione in primo piano è la stessa di prima, i valori sono quelli di `A:\EFFETTI.TXT`, più recenti, e per
Room e Spring vale la scelta del menu; con *Tutti* invece torna l'effetto della registrazione.

Il pacchetto usa le preferenze (config-loader) e il menu (menu-loader) senza
dichiararli: li portano midi-in-mixer e pad-per-scena come unità a sé. Se
fossero dichiarati qui finirebbero dentro l'unità degli effetti e il servizio
delle preferenze non si troverebbe più (anche per le altre patch).
