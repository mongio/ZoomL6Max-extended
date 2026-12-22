# Banco Spring

Lo slot **Spring** della L6max tiene quattro effetti, uno alla volta:

- **SCIA**: delay + riverbero;
- **ORBITAL**: SUPERORBITAL di Mario Texture;
- **ORBITAL + SCIA** (0.6): ORBITAL seguito in serie dal delay e dal riverbero di SCIA;
- **Spring originale**: il riverbero a molla di serie.

## ORBITAL + SCIA

| Encoder | Parametro |
| --- | --- |
| 1 | MODO (parte da XPHASER) |
| 2 | VELOCITA |
| 3 | RISONANZA: nei modi XPHASER, XFLANGE, XJET la retroazione; negli altri la Q delle campane di EQ |
| 4 | MOTION: quanto si muovono le bande; nei modi X l'escursione dello sweep |
| 5 | TEMPO del delay |
| 6 | RIPETIZIONI |
| 7 | DECADIMENTO del riverbero |
| 8 | SPAZIO: 0 = solo ORBITAL; fino a metà entrano gli echi; da metà a fine gli echi passano nel riverbero |

Il suono di ORBITAL esce sempre. Fissi: SPREAD 90 %, DEPTH, SWEEP, PEAK EQ, TONO ECO,
SMORZAMENTO 35 %, DIMENSIONE e modulazione del riverbero ai valori di partenza.
Sul computer costa circa il doppio di NEBBIA della 0.1: va provato sul mixer.

Si sceglie da **Menu → Mixer → Effetto Spring**. La scelta resta dopo lo
spegnimento. Tenendo premuto un tasto **SCENE** per salvare la scena si salva
anche l'effetto Spring scelto; richiamando la scena torna quello. Le scene
salvate prima non cambiano l'effetto.

Con SCIA, ORBITAL e ORBITAL + SCIA, **TAP** apre l'editor degli 8 encoder come prima.

Il pacchetto usa le preferenze (config-loader) e il menu (menu-loader) senza
dichiararli: li portano midi-in-mixer e pad-per-scena come unità a sé. Se
fossero dichiarati qui finirebbero dentro l'unità degli effetti e il servizio
delle preferenze non si troverebbe più (anche per le altre patch).
