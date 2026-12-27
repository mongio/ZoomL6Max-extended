# Pad Extended (pad-per-scena)

Patch per la L6max 1.10 di L6max Extended (dalla 0.3; fade e modo Pausa dalla 0.4; fade per pad e mandata EFX dei pad dalla 0.6;
elenco unico dei campioni, pagina a encoder e Pausa nel Play Mode dalla 0.9).
Tutto si regola da **Menu → Sound Pad** e resta salvato sul mixer.

## Pad diversi per ogni scena

1. Assegna i campioni ai pad come sempre (Menu → Sound Pad → Assign), regola volume e modo.
2. **Tieni premuto SCENE A–D** per salvare la scena: con il mixer si salvano i 4 pad,
   e dalla 0.4 anche il **volume** e il **modo** di ogni pad (one-shot, loop, hold, pausa).
3. **Premi SCENE** per richiamarla: tornano campioni, volumi e modi di quella scena.

Dalla 0.9 un pad salvato **senza campione** torna senza campione al richiamo (le scene salvate
prima lo lasciano com'è). Se il file di una scena non è più sulla scheda il display avvisa
(`PAD 1 / FILE ASSENTE`) e il pad tiene quello che ha.

**Pad per scena** → Acceso / Spento (di partenza Acceso). **Pad al cambio** → cosa fare a un pad che
sta suonando quando cambi scena e il suo campione cambia:

| Voce | Cosa succede |
| --- | --- |
| Ferma | il pad si ferma subito (come nella 0.3, di partenza) |
| Sfuma | il pad sfuma con il fade out, poi arriva il nuovo campione, fermo |
| Sfuma e riparti | il pad sfuma, poi il nuovo campione parte da solo con il fade in |

Un vero crossfade (vecchio e nuovo campione insieme sullo stesso pad) non si può fare:
ogni pad legge un solo file alla volta. "Sfuma e riparti" ci va vicino.

Un pad a cui la scena non cambia né campione né modo continua a suonare (il volume si adegua).

**Salvare su un'altra scena (1.0.1).** I pad si salvano solo tenendo premuta la scena in cui sei. Se
sei in A e tieni premuto B, B riceve mixer, effetto e LFO di A, ma i suoi pad (file, volume, modo,
fade, mandata, uno alla volta) restano com'erano e il mixer li carica subito, perché da lì sei in B.
Se B non aveva pad salvati, restano quelli che hai: assegna i suoi e tieni premuto B di nuovo.
Subito dopo l'accensione nessuna scena è attiva: la prima che tieni premuta conserva i pad che ha già (1.6); se non ne ha, prende
quelli del momento.

## Un solo elenco di campioni (0.9)

Di serie ogni pad vede solo la sua cartella (`SOUND_PAD/PAD1` … `PAD4`). Ora tutti i pad vedono
un elenco unico, in ordine alfabetico, con:

- la cartella comune **`SOUND_PAD/COMUNE`** (il mixer la crea da solo): per i campioni nuovi basta questa;
- le quattro cartelle PAD1–PAD4, così quello che c'è già resta dov'è.

L'elenco tiene al massimo 1000 file in tutto. Due file con lo stesso nome in cartelle diverse
compaiono due volte e sul display non si distinguono: meglio nomi diversi. Un pad senza campione
all'accensione prende, come di serie, il primo file della *sua* cartella, se c'è.

## Fade e mandata EFX dei pad

Menu → Sound Pad → **Pad EFX e fade** apre una pagina sulla schermata principale:

| Encoder | Cosa fa |
| --- | --- |
| 1–4 | mandata EFX dei pad 1–4, 0–100 %: quanto vanno nell'effetto scelto sul mixer |
| 5 | di chi sono i fade dei due encoder seguenti: TUTTI, PAD 1 … PAD 4 |
| 6 | FADE IN: 0, 20, 50, 100, 200, 300, 500, 750 ms, 1 … 5 s |
| 7 | FADE OUT: gli stessi tempi |

Si esce con **TAP**, con un pulsante di modo o con MENU.

- Il fade in vale per ogni partenza di un pad.
- Il fade out vale quando fermi un pad dal suo tasto (Loop: secondo clic; Hold: rilascio;
  Pausa) e al cambio scena con "sfuma".
- Con 0 il pad parte o si ferma come di serie (la rampa di serie è di 4 ms, senza click).
- Un fade scelto "per tutti i pad" rimette tutti i pad allo stesso valore.
- La mandata prende il pad dopo il suo fade e prima del suo volume: il volume del pad
  non la cambia. Di serie i pad non vanno negli effetti.
- Fade e mandata di ogni pad si salvano con la scena (tenendo premuto SCENE) e tornano
  al richiamo; restano anche dopo lo spegnimento.

## Pausa

**Play Mode** → Pad 1–4 → **Pausa**, accanto a One-shot, Loop e Hold (dalla 0.9; prima era un
menu a parte). Scegliendo un altro modo la Pausa si toglie. Un pad in Pausa:

| Gesto | Effetto |
| --- | --- |
| clic (pad fermo) | parte dall'inizio, con il fade in |
| clic (pad che suona) | si mette in pausa appena premi, con il fade out |
| clic (pad in pausa) | riparte quando rilasci, da dove si era fermato, con il fade in |
| tenere premuto 1,3 s | si spegne e si riavvolge mentre lo tieni ancora premuto (dalla 0.8); se era in pausa lo fa senza suonare |

Arrivato alla fine del campione il pad si ferma: non riparte da capo.
La Pausa si salva con la scena come gli altri modi (nel file `M=3`).

## Uno alla volta (1.0)

**Menu → Sound Pad → Pad insieme → Normale / Uno alla volta** (anche con l'encoder 8 della pagina
Pad EFX e fade).

- **Normale**: i pad suonano insieme, come sempre.
- **Uno alla volta**: premendo un pad, quello che suona esce con il suo fade out mentre il nuovo entra
  con il suo fade in. Se quello che esce è in **Pausa** resta in pausa e riparte da lì quando lo
  premi di nuovo; in One-shot, Loop e Hold si ferma e si riavvolge.
- Un pad senza campione non ferma gli altri.
- Si salva con la scena. Le scene salvate prima della 1.0 lasciano la scelta com'è.

## La tabella sulla scheda

`SOUND_PAD/SCENEPAD.TXT`, modificabile anche dal computer:

```
A1=COMUNE/PIOGGIA.WAV   scena A, pad 1: cartella (COMUNE, PAD1-PAD4) e file
A1 L=49 M=1 I=0100 O=0300 E=050
                        scena A, pad 1: livello 0-59, modo 0 one-shot 1 loop 2 hold 3 pausa,
                        fade in e fade out 0-5000 ms, mandata EFX 0-100 %
A U=1                   scena A: 1 = pad uno alla volta, 0 = normale
B2=                     niente dopo l'uguale = pad senza campione
B3=-                    '-' = non cambiare quel pad in quella scena
```

Una riga senza cartella (`A1=PIOGGIA.WAV`, dalla 0.3 alla 0.8) cerca prima nella cartella del
pad, poi nelle altre. Le tabelle scritte dalla 0.3 (solo le righe `A1=NOME.WAV`) e dalla 0.4–0.5 (senza I, O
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
- `pad-insieme`: uno alla volta con pad 1 in Pausa e pad 2 e 3 che si fermano; poi Normale;
- `pad-sfuma`: "sfuma e riparti" al cambio scena con il nuovo file e la ripartenza;
- `pad-mandata-efx`: senza ingressi l'effetto (SCIA) resta muto finché il pad 1, con la
  mandata al 100 %, non ci arriva; poi un fade out solo per il pad 1;
- `extended-looper`: il caso audio del Looper con questa patch e Mixer da MIDI IN insieme.

[Note di sviluppo](docs/development.md)
