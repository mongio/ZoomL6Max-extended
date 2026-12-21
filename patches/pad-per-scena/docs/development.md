# pad-per-scena – note di sviluppo

Funzioni del MAIN 1.10 trovate nel disassemblato (dichiarate in `scripts/toolkit.patch`,
`patches/api/firmware/l6max/rec.rs`):

| Funzione | Indirizzo | Uso |
| --- | --- | --- |
| `scene_recall(n) -> i32` | 0x80052ad0 | richiamo scena (0 = fatto, -1 = scena vuota); carica il blocco 0x25a da 0x80463640 + n·0x25a |
| `scene_save(n)` | 0x80053298 | salvataggio scena (chiama 0x8000c1a0) |
| `sound_pad_settings_path(pad)` | 0x8000b4d0 | percorso UTF-16 nel settings, 0x80461254 + pad·0x20a |
| `sound_pad_store_path(pad, path)` | 0x8000c010 | copia il percorso nel settings (max 260) |
| `sound_pad_file_index(pad, name)` | 0x8000ddb8 | numero del file nella cartella del pad, <0 se manca |
| `sound_pad_file_path(pad, n)` | 0x8000dde8 | percorso completo, in un buffer statico condiviso (0x80468190) |
| `sound_pad_file_count(pad)` | 0x8000de10 | numero di file della cartella |
| `sound_pad_playing(pad)` / `sound_pad_stop(pad)` | 0x80003d78 / 0x80004c80 | |
| `sound_pad_assign_request(mode, path, pad, n, count, flag)` | 0x8000d420 | accoda l'assegnazione al worker di serie, come l'editor Zoom (0x8004ea58): modo 0 assegna, modo 2 svuota |

Ganci d'ingresso (catalogo in `hooks.rs`, 4 byte `push; mov r4, r0`, Linear):
- `scene_recall`: dopo il richiamo di serie, se riuscito, assegna i file della scena.
  Il percorso va prima nel settings del pad (il buffer di `sound_pad_file_path`
  viene riusato dal pad successivo) e la richiesta punta lì.
- `scene_save`: dopo il salvataggio, memorizza i nomi dei file dei 4 pad e
  riscrive `A:\SOUND_PAD\SCENEPAD.TXT` (dimensione fissa, 1.137 byte, così non
  serve troncare il file).

Stato nell'immagine (`.data.pad_per_scena`, ~3 KB): tabella dei nomi e buffer del file.
Il codice non usa slicing con panico (il builder rifiuta i messaggi di panico).

Prova: `tests/emulator/cases/l6max/pad-per-scena-recall.toml` (scheda
`pad-per-scena`: AAA.WAV e BBB.WAV nel pad 1, tabella A1=BBB, B1=AAA):
interruttore Spento, salva A e B, Acceso, richiama A → BBB, B → AAA, salva C,
riavvio, A → BBB, C → AAA. PASS il 21/12/2026.
