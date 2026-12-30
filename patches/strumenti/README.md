# Gli strumenti: OCTO e GRANA

Due strumenti dentro il mixer, uno alla volta, spenti all'accensione (Menu > OCTO, Menu > GRANA).
Guide per chi suona: [OCTO](../../docs/octo.md), [GRANA](../../docs/grana.md).

In comune, in `l6max/src`:

- `payload.rs` il posto nell'audio, il task, il misuratore, i menu. La chiamata del blocco audio (puntatore a 0x20014b30)
  passa da noi: scriviamo le parole dei convertitori delle corsie 9-12 (canali 7 e 8) e misuriamo con DWT CYCCNT.
- `guard.rs` la protezione della CPU; `edit.rs` di chi sono gli encoder; `midi.rs` MIDI IN e USB; `text.rs` display e
  anelli; `math.rs` 2^x.
- `presets.rs` sedici banchi da 32 preset. Un banco è un file con copia (`NOME.BIN`, `NOME02.BIN` …): otto parole
  [sigla, versione 1, somma, preset, quattro impostazioni], poi i 32 posti, dieci parole l'uno per OCTO e venticinque per
  GRANA: nome, valori, e 1 se il posto è pieno. In memoria ce n'è uno alla volta. `NOME.SET` tiene banco, preset e
  impostazioni. I banchi pronti li fa `scripts/banchi.py`.
- `link.rs` e `wire.rs` l'editor: messaggi nostri sulla porta Editor ([formato](../../docs/editor.md#i-messaggi-nostri)).
- La frequenza del mixer si legge a ogni accensione: i motori la ricevono, niente è scritto per 48 kHz.

OCTO, in `octo`: `engine.rs` il motore, `keys.rs` le note, `factory.rs` i primi otto preset, `mod.rs` pagine e parametri.
La linea di ritardo sta nei primi 256 KB della SDRAM alta (0x83c04000).

GRANA, in `grana`:

- `engine.rs` il motore: 4 voci da 8 grani, 4 strati, 4 motori, 2 LFO, in virgola mobile. Regole e curve sono quelle
  di `grana.c` dell'FM-1; `tables.rs` le sue finestre; `factory.rs` i preset.
- `slots.rs` i suoni: quattro posti da 10 s in SDRAM (0x83c44000), scritti dall'interruzione audio (dal vivo, prese) o dal
  task (file, un pezzo ogni 20 ms). Un posto si chiude prima di riscriverlo.
- `files.rs` l'elenco dei campioni, che è quello di `pad-per-scena`; `show.rs` i valori come testo; `keys.rs` le note e i CC;
  `mod.rs` pagine, uscite, pad, preset.
- `view.rs` il disegno per il display (128×64, senza firmware) e `screen.rs` chi lo aggiorna: il task prepara l'immagine
  dieci volte al secondo, la finestra dei valori (`knob-dialog`, cambiata da `scripts/toolkit.patch`) la mette sul suo piano.
- Le uscite MASTER + AUX e MASTER + SUB entrano in `dsp_live_ainr_veneer`, quando i bus sono completi e i volumi ancora da applicare.
  `aux-stereo` le chiama per prima (0x108), così LFO delle uscite e limiter degli AUX le sentono, e scrive lì i guadagni quando un LFO
  fa girare gli strati.

I filtri dei canali, in `filter`:

- `engine.rs` il filtro: due filtri a variabili di stato in fila (24 dB per ottava), il secondo risonante con un limite morbido nella banda;
  negli ultimi passi a sinistra scende a zero. Prove in `host-tests-filter.rs`.
- `mod.rs` l'accensione (FREQ tenuto), la pagina, i MUTE, la spia. Lavora su `dsp_live_input_planes` all'ingresso del mixer, prima dell'EQ: la traccia
  MASTER lo prende, quelle dei canali no. Costo contato: circa 40 istruzioni a campione per lato, 3-5 % del processore con tutti e otto i canali.
- Taglio e canali li tiene `efx-loader` in `EFFETTI.TXT`, riga FILTRO, con le scene e le registrazioni; la risonanza è nelle preferenze.

Le patch si parlano con `mixer_apply_channel_parameter` sul canale 0x4c464f31: 0x100 e 0x101 di chi sono gli encoder
(`efx-loader`, in `scripts/toolkit.patch`), 0x102 dov'è il clock MIDI (`aux-stereo`), 0x10b i pad per l'editor (`pad-per-scena`, `comune/pad_ask.rs`), 0x103 se un pad è uno strato
(`pad-per-scena` chiede, GRANA risponde), 0x104 chi disegna l'immagine di GRANA, 0x10c dove sono i filtri dei canali (`comune/filter_ask.rs`), 0x10d gli LFO per l'editor (`comune/lfo_ask.rs`), 0x107 se gli AUX sono in stereo (`aux-stereo` risponde), 0x105 gli
effetti (`efx-loader`: 0 c'è di nuovo posto, l'effetto riparte; 1 dove sono le tre parole `EFFECT_WORK` — in pausa, blocchi
fatti, volte che l'effetto è cambiato; 2 scrivi che si è fermato, 3 che è tornato).

OCTO usa i mattoni di [`comune/linea.rs`](../comune/linea.rs), gli stessi degli effetti: linee e nastri letti e scritti a
sedici campioni per volta, con i cicli scritti a mano per il Cortex-M7 e gli stessi in Rust per le prove sul computer.

`l6max/linker/opt-level` chiede al toolkit di compilare per velocità: a `z` il ciclo dei grani chiama una funzione a ogni campione.

`host-tests.rs`, `host-tests-grana.rs`, `host-tests-view.rs` e `host-tests-octo.rs`: prove sul computer, a 48 e a 44,1 kHz (`GRANA_WAV` = la
cartella dei campioni, per i livelli dei preset; `VISTA` = dove scrivere le immagini del display). `octo-tasti.toml` chiede ALSA; senza, le stesse prove col MIDI su file.
