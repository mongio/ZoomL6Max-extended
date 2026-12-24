# Editor HTML

Versione attuale: per L6max Extended 1.3 (il mixer mostra 1.27, base Zoom 1.10).

Un solo file, `editor/l6max-editor.html`, senza librerie esterne. Funziona in
Chrome/Edge con WebMIDI (serve il permesso SysEx).

## Porte

La L6max ha tre porte MIDI USB. L'editor usa:

- **Mixer Control** per i Control Change (cursori, mute, tipo effetto, compressore)
  e i Program Change delle scene;
- **Editor** (la terza porta) per la SysEx Zoom: impostazioni, pad, parametri degli effetti.

Se i nomi non vengono riconosciuti, scegli le porte a mano nella scheda **Porte MIDI**
(la scelta resta salvata).

## Collegamento

Identità → dump delle impostazioni globali (`2B`) → versione applicazione
(2.0.0.39, come l'editor Zoom) → informazioni SD → elenco file dei pad.
Poi un keep-alive (`31 0B`) ogni secondo; se il mixer non risponde 4 volte
l'editor si ricollega.

## Schede

- **Mixer**: 8 canali (alti, freq. medi, medi, bassi, sub-mix, AUX 1/2, mandata EFX,
  pan, livello, mute), scene A–D, tipo effetto, CH5/CH6 MONO, USB, compressore.
  La L6max manda i CC solo quando muovi un controllo, quindi i cursori si
  aggiornano mentre usi il mixer.
- **Pad**: file dalla SD per ogni pad, modo (one-shot/loop/hold), livello, nota MIDI,
  sync al clock, play/stop.
- **Pad per scena**: serve solo con il firmware di serie. Con Extended li fa il mixer da solo
  (dalla 0.3). Vedi [pad-per-scena.md](pad-per-scena.md).
- **Effetti**: i due parametri di serie di ogni effetto (come l'editor Zoom) e la
  tabella degli encoder dei nostri: TIMELAG e CORALE (Banco Room), SCIA, ORBITAL e
  CORO DELAY (Banco Spring). Questi si regolano dal mixer: scegli l'effetto e premi TAP.
- **Impostazioni**: batteria, spegnimento automatico, modo registratore, MIDI
  (controllo mixer via MIDI, OUT/THRU, canale, sorgente clock), punti monitor/sub-out,
  mix-minus, modo audio USB (riavvia l'USB), AUX pre/post, data e ora.
- **Mappa CC** e **Log** (tutto il traffico MIDI, copiabile).

## Fonti del protocollo

- [editor-midi.md](https://github.com/derekstavis/zoom-l6-hacks/blob/main/docs/firmware/protocols/editor-midi.md)
  e [mixer-midi.md](https://github.com/derekstavis/zoom-l6-hacks/blob/main/docs/firmware/protocols/mixer-midi.md)
- catture di [philmillman/zoom-l6-companion](https://github.com/philmillman/zoom-l6-companion) (MIT):
  valori CC del tipo effetto, scene con Program Change 0–3.

## Da verificare sul mixer

- Che il mixer mandi un Program Change quando si cambia scena dai suoi tasti
  (serve per i pad per scena «da mixer»). Guarda il Log mentre premi A–D.
- La decodifica dei nomi dei file (UTF-16 impacchettato 7→8): se i nomi appaiono
  strani l'assegnazione funziona lo stesso, perché l'editor rimanda i byte ricevuti.
