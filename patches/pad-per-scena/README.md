# Pad Extended (pad-per-scena)

Patch per la L6max 1.10 di L6max Extended (dalla 0.3; fade e modo Pausa dalla 0.4).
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

## Fade in e fade out

**Fade pad** → Fade in 0 / 20 ms / 100 ms / 300 ms / 1 s / 2 s, e Fade out con gli stessi tempi.

- Il fade in vale per ogni partenza di un pad.
- Il fade out vale quando fermi un pad dal suo tasto (Loop: secondo clic; Hold: rilascio;
  Pausa) e al cambio scena con "sfuma".
- Con 0 il pad parte o si ferma come di serie (la rampa di serie è di 4 ms, senza click).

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
A1 L=49 M=1             scena A, pad 1: livello 0-59, modo 0 one-shot 1 loop 2 hold 3 pausa
B2=-                    '-' = non cambiare quel pad in quella scena
```

Le tabelle scritte dalla 0.3 (solo le righe `A1=NOME.WAV`) vanno bene: volume e modo
restano quelli del momento finché non risalvi la scena.

## Come funziona

Il motore dei pad del firmware moltiplica già ogni campione per un inviluppo con un
passo per campione (è la rampa di 4 ms dello stop di serie). La patch guida quell'inviluppo:
avvia le rampe e, all'inizio del mixer live (subito dopo che i pad sono stati calcolati),
le porta a fine, ferma il pad quando arriva a zero e tiene ferma la posizione di lettura
dei pad in pausa. I cambi di scena girano in un task a parte ("PadScena"), così i fade
non bloccano il pannello.

## Prove nell'emulatore

- `pad-per-scena-recall`: scene, interruttore, salvataggio e riavvio;
- `pad-pausa`: fade 100 ms, partenza, pausa (resta muto 2 s), ripresa, clic lungo che spegne;
- `pad-sfuma`: "sfuma e riparti" al cambio scena con il nuovo file e la ripartenza;
- `extended-looper`: il caso audio del Looper con questa patch e Mixer da MIDI IN insieme.

[Note di sviluppo](docs/development.md)
