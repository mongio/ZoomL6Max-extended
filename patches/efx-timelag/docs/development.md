# efx-timelag – note di sviluppo

Pacchetto effetto per il router `efx-loader` del toolkit
[derekstavis/zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks)
(L6max MAIN 1.10). Fornisce `EFFECT_STATE_BYTES`, `initialize_effect`,
`process_sample` e la tabella `CONTROLS` degli 8 encoder.

- DSP: `l6max/src/timelag.rs`, a 48 kHz, un campione stereo alla volta,
  in uscita solo il segnale effettato (il mixer somma il dry).
- Stato nel workspace condiviso degli effetti (0xBB800 byte, meno 0x100 del router).
- Prove sul computer: `patches/efx-mario-tests` (dimensioni, eco, feedback, hold/freeze,
  limiti con tutti i parametri al massimo, costo per campione).
- Prova nell'emulatore: `patches/efx-timelag/tests/emulator/cases/l6max/fw-mario-effects.toml`.

Costruzione: vedi `scripts/build.sh` nella radice del repository.

Nota per l'emulatore: il toolkit vuole i bundle SD precompilati e le lunghezze dei
payload (`tools/patch-wasm/templates/manifest.json`) per ogni combinazione di effetti
del catalogo; con effetti nuovi vanno generati in locale (`l6patch module` per ogni
coppia Room/Spring e `payload_lengths` da `l6patch firmware`) prima di `l6test`.
Esito 20/12/2026: `l6max.patches.efx-timelag.fw-mario-effects` PASS (33 passi).
