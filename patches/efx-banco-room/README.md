# Banco Room (0.9)

Lo slot **Room** della L6max tiene tre effetti, uno alla volta:

- **TIMELAG**: il Time Lag Accumulator ([`efx-timelag`](../efx-timelag/README.md));
- **CORALE**: chorus leggero tipo Roland/Boss, poi un riverbero a piastra (Dattorro) stereo;
- **Room originale**: il riverbero di serie.

Si sceglie da **Menu → Mixer → Effetto Room**. La scelta resta dopo lo spegnimento e, tenendo
premuto un tasto **SCENE**, si salva con la scena. Le scene salvate prima della 0.9 non
cambiano l'effetto.

## CORALE

| Encoder | Parametro |
| --- | --- |
| 1 | CORO 0–100 % (0 = riverbero puro) |
| 2 | VELOCITA del coro 0,1–3 Hz |
| 3 | DECADIMENTO |
| 4 | SMORZAMENTO degli acuti |
| 5 | DIMENSIONE 50–150 % |
| 6 | PRE-DELAY 0–250 ms |
| 7 | TAGLIO BASSI prima del riverbero (circa 20–500 Hz) |
| 8 | MODULAZIONE della coda |

Esce solo il suono dell'effetto: il coro si sente attraverso il riverbero. I due lati del coro
si muovono in senso opposto ed entrano ognuno nel suo lato del riverbero.

Sul computer costa un po' meno di SCIA (107 contro 117 ns per campione stereo).
