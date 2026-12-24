# Gli strumenti: OCTO e GRANA

Due strumenti dentro il mixer, uno alla volta, spenti all'accensione (Menu > OCTO, Menu > GRANA).
Guide per chi suona: [OCTO](../../docs/octo.md), [GRANA](../../docs/grana.md).

In comune, in `l6max/src`:

- `payload.rs` il posto nell'audio, il task, il misuratore, i menu. La chiamata del blocco audio (puntatore a 0x20014b30)
  passa da noi: scriviamo le parole dei convertitori delle corsie 9-12 (canali 7 e 8) e misuriamo con DWT CYCCNT.
- `guard.rs` la protezione della CPU; `edit.rs` di chi sono gli encoder; `midi.rs` MIDI IN e USB; `presets.rs` 32 preset
  in un file con copia; `text.rs` display e anelli; `math.rs` 2^x.

OCTO, in `octo`: `engine.rs` il motore, `keys.rs` le note, `factory.rs` i primi otto preset, `mod.rs` pagine e parametri.
La linea di ritardo sta nei primi 256 KB della SDRAM alta (0x83c04000).

GRANA, in `grana`:

- `engine.rs` il motore: 4 voci da 8 grani, 4 strati, 4 motori, 2 LFO, in virgola mobile a 48 kHz. Regole e curve sono quelle
  di `grana.c` dell'FM-1; `tables.rs` le sue finestre; `factory.rs` i preset.
- `slots.rs` i suoni: quattro posti da 10 s in SDRAM (0x83c44000), scritti dall'interruzione audio (dal vivo, prese) o dal
  task (file, un pezzo ogni 20 ms). Un posto si chiude prima di riscriverlo.
- `files.rs` l'elenco dei campioni, che è quello di `pad-per-scena`; `show.rs` i valori come testo; `keys.rs` le note e i CC;
  `mod.rs` pagine, uscite, pad, preset.
- L'uscita MASTER + SUB entra in `dsp_live_ainr_veneer`, quando i bus sono completi e i volumi ancora da applicare.

Le patch si parlano con `mixer_apply_channel_parameter` sul canale 0x4c464f31: 0x100 e 0x101 di chi sono gli encoder
(`efx-loader`, in `scripts/toolkit.patch`), 0x102 dov'è il clock MIDI (`aux-stereo`), 0x103 se un pad è uno strato
(`pad-per-scena` chiede, GRANA risponde).

`l6max/linker/opt-level` chiede al toolkit di compilare per velocità: a `z` il ciclo dei grani chiama una funzione a ogni campione.

`host-tests.rs` e `host-tests-grana.rs`: prove sul computer (`GRANA_WAV` = la cartella dei campioni, per i livelli dei
preset). `octo-tasti.toml` chiede ALSA; senza, le stesse prove col MIDI su file.
