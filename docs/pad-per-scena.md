# Pad diversi per ogni scena

La L6max di serie ha **un** file per ognuno dei 4 pad, uguale in tutte le scene.
Le scene salvano solo il mixer (sei blocchi da 0x25A byte nelle impostazioni:
scene 0–3, mixer corrente, appoggio); i percorsi dei file dei pad stanno nelle
impostazioni globali.

## Versione dell'editor (0.1)

Nella scheda **Pad per scena** scegli i 4 file per ogni scena (o «Prendi i pad attuali»).
Al cambio scena l'editor riassegna i pad con il comando SysEx `31 05`
(lo stesso dell'editor Zoom), conferma il dialogo del mixer se compare e
verifica con `46 02` che il file sia davvero cambiato. La tabella si salva nel
browser e si può esportare/importare in JSON.

Limiti: serve il computer collegato; un pad che sta suonando non si può cambiare
(errore `0C`); se il mixer non manda il Program Change quando premi la scena sui
suoi tasti, la riassegnazione parte solo dai pulsanti scena dell'editor.

## Versione nel firmware (0.3)

Dalla 0.3 i pad per scena stanno nel firmware: vedi
[patches/pad-per-scena](../patches/pad-per-scena/README.md). Si salvano tenendo
premuto il tasto SCENE e si richiamano premendolo, senza computer.
Con il firmware 0.3 lascia spenta la funzione dell'editor (le due farebbero
lo stesso lavoro due volte).

## Fade, modo Pausa, volume e modo per scena (0.4)

La 0.4 aggiunge al firmware i fade in e out regolabili, la scelta di cosa fare al
cambio scena (ferma, sfuma, sfuma e riparti), il modo Pausa e il volume e il modo
di ogni pad salvati scena per scena. Istruzioni in
[patches/pad-per-scena](../patches/pad-per-scena/README.md).
