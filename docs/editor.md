# Editor HTML

**Italiano** · [English](en/editor.md)

Un solo file, `editor/l6max-editor.html`, senza librerie esterne. Funziona in Chrome ed Edge con WebMIDI (serve il
permesso SysEx), anche su Android. È fatto per la 1.8 (il mixer mostra 1.45) e va anche con le precedenti; con la 1.3 le
pagine OCTO e GRANA restano spente.

La versione inglese, `editor/l6max-editor-en.html`, si genera da quella italiana con `python3 scripts/editor-inglese.py`.

## Porte

La L6max ha tre porte MIDI USB. L'editor usa:

- **Mixer Control** per i Control Change (cursori, mute, tipo effetto, compressore), i Program Change delle scene e le note
  delle tastiere di OCTO e GRANA;
- **Editor** (la terza porta) per la SysEx: impostazioni, pad e parametri degli effetti con i messaggi di Zoom; OCTO, GRANA e
  la lettura del mixer con i nostri.

Se i nomi non vengono riconosciuti, scegli le porte a mano nella scheda **Porte MIDI** (la scelta resta salvata).

## Collegamento

Prima il nostro saluto, poi quello di Zoom: identità → dump delle impostazioni globali (`2B`) → versione applicazione
(2.0.0.39, come l'editor Zoom) → informazioni SD → elenco file dei pad. Poi un keep-alive (`31 0B`) ogni secondo. Se il
mixer si spegne e si riaccende, per esempio per cambiare frequenza, l'editor si ricollega da solo.

Per pad e impostazioni il mixer deve stare sulla schermata principale; per mixer, OCTO e GRANA non importa.

## Schede

- **Mixer**: 8 canali (alti, freq. medi, medi, bassi, sub-mix, AUX 1/2, mandata EFX, pan, livello, mute), scene A–D, tipo
  effetto, CH5/CH6 MONO, USB, compressore. Dalla 1.29 i valori si leggono dal mixer appena ti colleghi e seguono quello che
  fai lì, scene comprese.
- **Pad**: i pad di ogni scena (vedi [sotto](#pad-per-scena)), nota MIDI e sync al clock. Con i firmware prima della 1.45: file, modo, livello e play dei pad del momento.
- **Prepara i campioni**, nella stessa scheda: converte MP3, M4A, FLAC, OGG e WAV in WAV a 24 bit alla frequenza del mixer. Fa tutto
  il browser. I file vanno tra i download, o direttamente nella cartella che scegli (con la microSD aperta sul computer, `SOUND_PAD/COMUNE`).
- **Apri la microSD del mixer**: la scheda compare sul computer come una chiavetta, senza toglierla. È USB File Transfer di Zoom, comandato da qui. Durante
  una registrazione il mixer rifiuta. Quando hai finito espellila dal computer e premi *Ho espulso: torna al mixer*: l'editor si ricollega e rilegge i file.
  Finché è aperta il mixer non può leggere né scrivere la scheda, quindi quello che cambi intanto su effetti, scene e preset può andare perso.
- **Pad per scena**: compare solo con i firmware prima della 1.45, e serve solo con quello di serie. Vedi [pad-per-scena.md](pad-per-scena.md).
- **Effetti**: l'effetto in uso, la voce *Tutti* per Room e Spring, tutti i valori dei nostri effetti (dal firmware 1.34), i delay a tempo col sequencer e i due
  parametri di ogni effetto di serie.
- **Filtro dei canali** (1.46), nella scheda Mixer: accensione generale, risonanza e, sopra ogni canale, il suo pulsante e il taglio.
- **LFO** (1.46): i due LFO di adesso e quelli di ogni scena, con *Copia questi LFO in*. Una scena che non ne ha lascia quelli che ci sono.
- **OCTO**, **GRANA** e **Sequencer**: vedi sotto.
- **Impostazioni**: batteria, spegnimento automatico, modo registratore, MIDI, punti monitor/sub-out, mix-minus, modo audio
  USB, AUX pre/post, data e ora. La frequenza di campionamento si legge soltanto.
- **Mappa CC** e **Log** (il traffico MIDI, copiabile).

Dal firmware 1.36 **il display del mixer dice quello che cambi dall'editor**, come quando giri un encoder: canali, effetti e loro
valori, OCTO e GRANA accesi o spenti con i loro parametri. Per i canali c'è anche il numero (`CH 3 LEVEL`). Con un menu aperto sul
mixer non compare niente. Pad, scene e impostazioni non hanno scritte.

### OCTO e GRANA

- Tutte le manopole nell'ordine degli encoder, con il pulsante del mixer accanto al titolo. Si trascinano in su e in giù
  (con Maiuscole più fini), con le frecce, o con la rotella se sono scelte; doppio clic torna al valore del preset. Se giri
  sul mixer si muovono qui, se giri qui si muovono gli anelli del mixer.
- Accendere e spegnere, HOLD, canale MIDI e, per GRANA, uscite, pad come strati, livello d'ingresso. Il carico del
  processore è quello vero del mixer.
- **Strati** di GRANA: il suono (canale dal vivo o file, dall'elenco della scheda), muto, congela, registra, salva la presa,
  e il punto di partenza dei file lunghi.
- **Tastiera** con il mouse, le dita o i tasti del computer (A W S E D …), sul canale MIDI dello strumento.
- **Preset e banchi**: un clic carica; trascinando un posto su un altro si scambiano, con Alt si copia. Si salva, si rinomina,
  si copia da un banco all'altro, si annulla l'ultima scrittura. Un banco si esporta e si importa come file `.BIN`, lo stesso
  della microSD. In un banco vuoto si possono mettere i venti suoni pronti.

### Sequencer

Dal firmware 1.7. Come per gli strumenti, quello che cambi qui si muove sul mixer e viceversa.

- **Passi**: scegli che cosa vedere (nota, accordo, durata, velocity, probabilità, ratchet, i quattro CC), poi trascina note e accordi in su e
  in giù, o disegna le barre, anche su più passi di seguito. Il tasto destro rimette il valore di partenza. Il numero in alto fa suonare, silenzia o
  salta il passo.
- Sotto c'è il passo scelto con tutto quello che ha, poi i valori di AUX 1 e le opzioni di Menu → Sequencer (dal firmware 1.43).
- **Sposta**, **Raddoppia**, **Svuota i passi** e **Annulla**. Da tastiera: frecce, barra spaziatrice per avviare e fermare, Ctrl+Z.
- **Pattern**: lo stesso riquadro dei preset, con i banchi da esportare e importare come file `SEQ….BIN`.
- Avvio e arresto, e quale strumento è acceso.


## Pad per scena

Dal firmware 1.45, nella scheda Pad. In alto scegli **Scena A–D**, oppure **Adesso** per i pad come sono in questo momento.

- **Per ogni pad**: campione, modo (One-shot, Loop, Hold, Pausa), livello, fade in, fade out, mandata effetti. **Pad insieme**: Normale o Uno alla volta.
- **Si salva da solo** sulla microSD, in `SOUND_PAD/SCENEPAD.TXT`. Se cambi la scena attiva sul mixer, lo senti subito.
- **Lascia com'è**: richiamando la scena quel pad non cambia. **Nessun campione**: il pad resta vuoto.
- **Una scena mai salvata sul mixer**: prepara i pad, poi tieni premuto il suo tasto SCENE. I pad preparati restano.
- **Copia questi pad in** un'altra scena, da una scena o da Adesso.
- **Un WAV con un'altra frequenza**: l'editor propone di convertirlo sul mixer, in una copia o al posto dell'originale. Con i file lunghi ci vuole tempo.
- **Suona** e **Ferma** valgono per il pad com'è adesso, quindi si vedono solo in Adesso e nella scena attiva. Ferma usa il fade out.
- Mentre il mixer registra i pad non si modificano. Quello che cambi sul mixer, qui si aggiorna da solo.
## I messaggi nostri

`F0 52 00 00 4D <comando> … F7`, sulla porta Editor. 4D non è fra i numeri che il firmware Zoom conosce (2B, 31, 45, 46, 52,
53, 67): lo ignora. Il codice è in `patches/strumenti/l6max/src/link.rs`. *Quale* è 1 OCTO, 2 GRANA, 5 sequencer. I numeri da 14 bit vanno
con i sette bassi prima; «…8» vuol dire byte interi impacchettati sette in otto, come nei messaggi Zoom.

| Comando | Dal computer | Risposta |
| --- | --- | --- |
| `00` saluto | – | versione (1), 0 = 48 o 1 = 44,1 kHz, strumento acceso, banchi, posti |
| `01` segui | quale (3 = mixer, 4 = effetti) [, 1 = tutto subito] | quale, valori…8; di nuovo a ogni cambio, per quattro secondi dall'ultima richiesta |
| `02` valore | quale, numero, valore (14 bit) | – |
| `03` `04` `06` | quale, posto | carica, salva, svuota |
| `05` nome | quale, dodici lettere | – |
| `07` banco | quale, banco | – |
| `08` leggi | quale, primo posto, quanti (otto) | per ognuno: quale, banco, posto, parole…8 |
| `09` scrivi | quale, banco, posto, parole…8 | quale, banco, posto, 1 = preso |
| `15` pad (1.45) | scena (4 = adesso), pad | gli stessi, poi cosa ha (0 lascia, 1 niente, 2 un file), il file c'è, livello, modo (3 = Pausa), fade in, fade out (14 bit), mandata, cartella (4 = COMUNE), nome impacchettato (16 bit per lettera). 7F e 3FFF = lascia |
| `16` scrivi il pad (1.45) | come sopra, senza "il file c'è"; con pad 7F: scena, 7F, uno alla volta (0, 1, 7F) | scena, pad, esito: 0 fatto, 1 manca il file, 2 formato, 3 scheda, 4 registra, 5 non valido, 6 da convertire. Uno per volta: si aspetta la risposta |
| `17` pad, opzioni (1.45) | 0 seguono le scene, 1 al cambio, 2 uno alla volta adesso, 8–11 suona (1) o ferma (0) il pad; valore | – |
| `0A` ordine | quale, cosa, valore (14 bit) | 0 acceso, 1 HOLD, 2 canale; GRANA: 3 uscite, 4 pad, 5 ingresso, 6 muto, 7 congela, 8 registra, 9 salva la presa, 10 strato |
| `0A` del sequencer | 5, 1, 1 o 0 | avvia o ferma |
| `0B` campioni | primo (14 bit) | otto alla volta: numero, quanti, cartella, (codice, nome UTF-16)…8 |
| `0C` suono | strato, due parole…8 | – |
| `0D` scheda | quale | scrive il banco adesso |
| `11` mosso | un comando del mixer, nell'ordine della mappa CC | niente: il display ne dice il valore |
| `12` passi | quali otto (0–7) | quali otto, dieci byte per passo…8 |
| `13` scrivi passi | primo, pagina (0x7F = nessuna: il display non dice niente), dieci byte per passo…8 | – |
| `14` | – | 1 = suona, passo più uno: a ogni passo mentre si segue |
| `0F` | – | strumento, protezione, carichi e MHz, due volte al secondo mentre si segue |

I pattern sono lunghi: `08` e `09` del sequencer ne portano un pezzo da 44 parole alla volta, con il numero del pezzo dopo il posto (nella
risposta a `09`, in fondo). Un posto vuoto è un pezzo 0 senza parole.

I valori muovono il suono subito; il resto passa dal task degli strumenti, che è l'unico a toccare la microSD. Senza un
editor che chiede, il mixer non manda niente.

## Fonti del protocollo Zoom

- [editor-midi.md](https://github.com/derekstavis/zoom-l6-hacks/blob/main/docs/firmware/protocols/editor-midi.md)
  e [mixer-midi.md](https://github.com/derekstavis/zoom-l6-hacks/blob/main/docs/firmware/protocols/mixer-midi.md)
- catture di [philmillman/zoom-l6-companion](https://github.com/philmillman/zoom-l6-companion) (MIT):
  valori CC del tipo effetto, scene con Program Change 0–3.

## Provato e no

- **Con il firmware vero nell'emulatore**: collegamento, valori nei due sensi, preset e banchi scritti sulla scheda, strati,
  prese, tastiera, pad, 44,1 kHz.
- **Sul mixer vero**: il collegamento. Le pagine nuove sono da provare una per una, su Chrome del Mac e di Windows.
- La decodifica dei nomi dei file dei pad (UTF-16 impacchettato 7→8): se i nomi appaiono strani l'assegnazione funziona lo
  stesso, perché l'editor rimanda i byte ricevuti.
