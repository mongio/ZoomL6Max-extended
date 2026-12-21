# Pad per scena

Ogni scena del mixer (A–D) ha i suoi quattro campioni sui pad.

- **Salvare**: assegna i file ai pad come sempre (Menu → Sound Pad → Assign),
  poi tieni premuto il tasto **SCENE** per salvare la scena: insieme al mixer
  vengono salvati anche i quattro file dei pad.
- **Richiamare**: premi il tasto **SCENE** (o manda il Program Change): il mixer
  richiama la scena e rimette sui pad i file di quella scena.
- **Interruttore**: Menu → Sound Pad → **Pad per scena** → Acceso / Spento
  (salvato, di partenza Acceso).

La tabella sta sulla scheda in `SOUND_PAD/SCENEPAD.TXT`, un file di testo:
una riga per scena e pad (`A1=KICK.WAV` = scena A, pad 1). `-` vuol dire
"non cambiare questo pad", una riga vuota dopo `=` vuol dire "pad vuoto".
Le scene salvate prima di questa versione non toccano i pad finché non le
salvi di nuovo. Se un file non c'è più sulla scheda, quel pad resta com'è.
