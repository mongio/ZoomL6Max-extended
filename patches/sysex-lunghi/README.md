# SysEx lunghi da MIDI IN a USB

Di serie la L6max passa dal jack MIDI IN alla porta USB solo i SysEx fino a 255 byte. Con uno più
lungo (per esempio il pattern del volca FM2 letto da STROMBOLI, 2196 byte) arriva soltanto
l'inizio, e da lì in poi dal MIDI IN non passa più niente finché non si stacca il cavo USB.

Con questa patch passano interi, uno dopo l'altro, e il MIDI IN non si blocca. Non c'è niente da
impostare. Note, CC, Program Change, clock e SysEx corti fanno la strada di prima.

## Perché succede

Il firmware consegna i SysEx a blocchi di 256 byte. Chi li manda all'USB si segna "sono dentro un
SysEx" solo se trova *più* di 256 byte in attesa, ma un blocco appena arrivato ne ha esattamente
256. Il segno resta spento: i blocchi seguenti cominciano con un byte di dati, vengono presi per
scarti e buttati, e il byte finale F7 resta in testa alla coda, dove niente lo toglie. La coda si
svuota solo staccando l'USB.

La patch scrive quel segno guardando i byte davvero spediti, subito prima di ogni blocco.

## Prove nell'emulatore

MIDI IN alla velocità del cavo vero (31250 baud), uscita USB letta byte per byte:

- con il firmware Zoom 1.10 il difetto si ripresenta uguale: 255 byte su 2196, poi niente più;
- con la patch: SysEx da 163, 255, 256, 257, 258, 511, 512, 513, 768, 2048, 2049, 2196 e 4104 byte,
  tre pattern di fila, clock in mezzo al SysEx, SysEx troncato e poi note: tutto arriva;
- centinaia di messaggi misti (note, CC, PC, pitch bend, clock, SysEx) con un pattern in mezzo, per
  alcuni minuti: nessun byte perso;
- da USB al MIDI OUT: nota, programma e pattern arrivano uguali.

Provato sul mixer vero il 24/12/2026: il problema è risolto.

[Note di sviluppo](docs/development.md)
