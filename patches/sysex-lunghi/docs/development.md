# Note di sviluppo

Firmware MAIN 1.10, B = 0x805dccc4.

- `MidiUartRcvMsg` (0x8003e6d0) copia i SysEx nell'anello del cavo USB 0 (dati B, scrittura B+0x800,
  lettura B+0x804) a blocchi di 256 byte, l'ultimo con F7.
- `UsbMidiSendMsg` (0x8005c720) scorre l'anello fino a F7, a 256 byte o alla fine. Il confronto con la
  fine (0x8005c9f0, 0x8005cd28) viene prima di quello con 256: con 256 byte esatti il segno B+0x9093
  non si accende.
- Con il segno spento e un byte di dati in testa il codice avanza fino al prossimo byte di stato; con
  F7 in testa esce senza consumarlo (0x8005cafc): blocco.
- Aggancio: chiamata a `usb_midi_endpoint_send` in 0x8005cc7c (solo cavo 0). `midi-recorder` aggancia
  invece l'ingresso della funzione: possono stare insieme.
- I cavi 1 e 2 (Mixer Control, Editor) non sono toccati.

Per provare serve un ponte MIDI su file nell'emulatore (un `HostMidi` che legge da FIFO e scrive su
registro) e un ritmo di 320 µs per byte sulla LPUART3: senza, i byte arrivano a raffica e il firmware,
anche quello di serie, può andare in fault.
