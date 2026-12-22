# Pad Extended (pad-per-scena)

Patch per la L6max 1.10 di L6max Extended (dalla 0.3; fade e modo Pausa dalla 0.4; fade per pad e mandata EFX dei pad dalla 0.6).
Tutto si regola da **Menu → Sound Pad** e resta salvato sul mixer.

## Pad diversi per ogni scena

1. Assegna i campioni ai pad come sempre (Menu → Sound Pad → Assign), regola volume e modo.
2. **Tieni premuto SCENE A–D** per salvare la scena: con il mixer si salvano i 4 pad,
   e dalla 0.4 anche il **volume** e il **modo** di ogni pad (one-shot, loop, hold, pausa).
3. **Premi SCENE** per richiamarla: tornano campioni, volumi e modi di quella scena.

**Pad per scena** → Acceso / Spento (di partenza Acceso), e cosa fare a un pad che
sta suonando quando cambi scena e il suo campione cambia:

| Voce | Cosa succede |
| --- | --- |
| Cambio: ferma | il pad si ferma subito (come nella 0.3, di partenza) |
| Cambio: sfuma | il pad sfuma con il fade out, poi arriva il nuovo campione, fermo |
| Cambio: sfuma e riparti | il pad sfuma, poi il nuovo campione parte da solo con il fade in |

Un vero crossfade (vecchio e nuovo campione insieme sullo stesso pad) non si può fare:
ogni pad legge un solo file alla volta. "Sfuma e riparti" ci va vicino.

Un pad a cui la scena non cambia né campione né modo continua a suonare (il volume si adegua).

## Fade e mandata EFX dei pad

Menu → Sound Pad → **Fade e mandata pad**. Prima scegli a chi si applica, poi il valore:

| Voce | Cosa fa |
| --- | --- |
| Per tutti i pad / Per il pad 1–4 | sceglie il bersaglio delle voci sotto (resta finché non lo cambi; all'accensione è "tutti") |
| Fade in 0 / 20 ms / 100 ms / 300 ms / 1 s / 2 s | fade in del bersaglio |
| Fade out 0 / 20 ms / 100 ms / 300 ms / 1 s / 2 s | fade out del bersaglio |
| Mandata EFX 0 % / 50 % / 100 % | quanto il bersaglio va nell'effetto scelto sul mixer (Room, Spring, Hall, Delay…) |

- Il fade in vale per ogni partenza di un pad.
- Il fade out vale quando fermi un pad dal suo tasto (Loop: secondo clic; Hold: rilascio;
  Pausa) e al cambio scena con "sfuma".
- Con 0 il pad parte o si ferma come di serie (la rampa di serie è di 4 ms, senza click).
- Un fade scelto "per tutti i pad" rimette tutti i pad allo stesso valore.
- La mandata prende il pad dopo il suo fade e prima del suo volume: il volume del pad
  non la cambia. Di serie i pad non vanno negli effetti.
- Fade e mandata di ogni pad si salvano con la scena (tenendo premuto SCENE) e tornano
  al richiamo; restano anche dopo lo spegnimento.
- I menu sono compatti perché il mixer ha posto per 128 testi in tutto e il Looper ne usa
  già circa 78.

## Modo Pausa

**Modo Pausa** → Pad 1–4 Pausa / normale. Un pad in Pausa:

| Gesto | Effetto |
| --- | --- |
| clic (pad fermo) | parte dall'inizio, con il fade in |
| clic breve (pad che suona) | si mette in pausa, con il fade out |
| clic breve (pad in pausa) | riparte da dove si era fermato, con il fade in |
| clic lungo (almeno 0,6 s, conta al rilascio) | si spegne, con il fade out |

Arrivato alla fine del campione il pad si ferma: non riparte da capo.
Il modo Pausa si salva con la scena come gli altri modi (nel file `M=3`).

## La tabella sulla scheda

`SOUND_PAD/SCENEPAD.TXT`, modificabile anche dal computer:

```
A1=PIOGGIA.WAV          scena A, pad 1: il file (nella cartella PAD1)
A1 L=49 M=1 I=0100 O=0300 E=050
                        scena A, pad 1: livello 0-59, modo 0 one-shot 1 loop 2 hold 3 pausa,
                        fade in e fade out 0-5000 ms, mandata EFX 0-100 %
B2=-                    '-' = non cambiare quel pad in quella scena
```

Le tabelle scritte dalla 0.3 (solo le righe `A1=NOME.WAV`) e dalla 0.4–0.5 (senza I, O
ed E) vanno bene: quello che manca resta com'è finché non risalvi la scena.

## Come funziona

Il motore dei pad del firmware moltiplica già ogni campione per un inviluppo con un
passo per campione (è la rampa di 4 ms dello stop di serie). La patch guida quell'inviluppo:
avvia le rampe e, all'inizio del mixer live (subito dopo che i pad sono stati calcolati),
le porta a fine, ferma il pad quando arriva a zero e tiene ferma la posizione di lettura
dei pad in pausa. La mandata EFX somma ogni pad (dal buffer stereo che il motore dei pad
scrive per ciascuno) al bus mono della mandata EFX del mixer, subito prima che passi
all'effetto. I cambi di scena girano in un task a parte ("PadScena"), così i fade
non bloccano il pannello.

## Prove nell'emulatore

- `pad-per-scena-recall`: scene, interruttore, salvataggio e riavvio;
- `pad-pausa`: fade 100 ms, partenza, pausa (resta muto 2 s), ripresa, clic lungo che spegne;
- `pad-sfuma`: "sfuma e riparti" al cambio scena con il nuovo file e la ripartenza;
- `pad-mandata-efx`: senza ingressi l'effetto (SCIA) resta muto finché il pad 1, con la
  mandata al 100 %, non ci arriva; poi un fade out solo per il pad 1;
- `extended-looper`: il caso audio del Looper con questa patch e Mixer da MIDI IN insieme.

[Note di sviluppo](docs/development.md)
