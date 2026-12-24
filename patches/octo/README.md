# OCTO nel canale 8

Quattro voci di OCTO al posto dell'ingresso del canale 8 (Menu > OCTO), spente all'accensione.
Guida per chi suona: [docs/octo.md](../../docs/octo.md).

- `engine.rs` motore in virgola mobile; `guard.rs` protezione della CPU; `keys.rs` MIDI;
  `edit.rs` di chi sono gli encoder; `payload.rs` blocco audio, pagine, menu, misuratore; `presets.rs` 32 preset in A:\OCTO.BIN (copia OCTO.BAK); `factory.rs` i primi otto.
- La chiamata del blocco audio (puntatore a 0x20014b30) passa da noi: scriviamo le parole dei convertitori
  delle corsie 11 e 12 e misuriamo con DWT CYCCNT.
- SUB MIX = voci, EFX = timbro e filtro, AUX 2 = tempo e spazio, AUX 1 = preset; gli altri pulsanti restano al mixer; TAP passa da OCTO al mixer.
- `efx-loader` (scripts/toolkit.patch) dice a chi appartengono gli encoder: 1 pagina nostra, 2 OCTO, 4 TAP a OCTO.
- `host-tests.rs`: prove sul computer. `octo-tasti.toml` chiede ALSA; senza, le stesse prove col MIDI su file.
