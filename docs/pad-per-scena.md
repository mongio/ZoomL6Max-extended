# Pad diversi per ogni scena

La L6max di serie ha **un** file per ognuno dei 4 pad, uguale in tutte le scene.
Le scene salvano solo il mixer (sei blocchi da 0x25A byte nelle impostazioni:
scene 0–3, mixer corrente, appoggio); i percorsi dei file dei pad stanno nelle
impostazioni globali.

## Versione 0.1: nell'editor

Nella scheda **Pad per scena** scegli i 4 file per ogni scena (o «Prendi i pad attuali»).
Al cambio scena l'editor riassegna i pad con il comando SysEx `31 05`
(lo stesso dell'editor Zoom), conferma il dialogo del mixer se compare e
verifica con `46 02` che il file sia davvero cambiato. La tabella si salva nel
browser e si può esportare/importare in JSON.

Limiti: serve il computer collegato; un pad che sta suonando non si può cambiare
(errore `0C`); se il mixer non manda il Program Change quando premi la scena sui
suoi tasti, la riassegnazione parte solo dai pulsanti scena dell'editor.

## Versione nel firmware (in studio)

Idea: una patch che, al richiamo di una scena dai tasti (evento UI `0x26`–`0x29`,
già noto nel toolkit come `UI_EVENT_SCENE_A`), legga da un file sulla SD
(per esempio `SOUND_PAD/SCENE.TXT`) i 4 percorsi di quella scena e li assegni ai pad
con la stessa procedura che usa il menu (worker di assegnazione,
`sound_pad_assignment_pending` a `0x80463001`, controllo `pad_validate_wave` a `0x8000e480`).
Da trovare nel disassemblato: la funzione che accoda l'assegnazione di un pad
e come distinguere richiamo e salvataggio della scena (pressione breve/lunga).
Così funzionerebbe anche senza computer.
