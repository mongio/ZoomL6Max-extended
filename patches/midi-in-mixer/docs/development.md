# midi-in-mixer – note di sviluppo

Stesso aggancio di `din-mixer-control` (derekstavis): `midi_uart_rcv_msg_task`
+0x21e, dopo che il parser del MIDI IN ha completato un messaggio. I CC (messaggi
da 3 byte) vanno a `apply_mixer_cc` solo se la preferenza `midi-in-mixer/1`
(config-loader) è accesa. Il "Mixer Control via MIDI" di serie resta per l'USB.

- Menu (menu-loader): Mixer → Mixer da MIDI IN → Acceso / Spento, con la
  notifica di serie di fine operazione (0x0f) o di errore (0x14).
- La preferenza si salva nella pagina estesa delle impostazioni e parte spenta;
  Reset All Settings la azzera.
- Caso emulatore `midi-in-mixer-switch`: menu, salvataggio, riavvio, spegnimento
  (PASS il 21/12/2026). L'inoltro dal jack non è provato qui: il probe MIDI
  dell'emulatore richiede ALSA sequencer (/dev/snd/seq), assente nel container.
