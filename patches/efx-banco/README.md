# Banco Spring

Lo slot **Spring** della L6max tiene tre effetti, uno alla volta:

- **SCIA**: delay + riverbero;
- **ORBITAL**: SUPERORBITAL di Mario Texture;
- **Spring originale**: il riverbero a molla di serie.

Si sceglie da **Menu → Mixer → Effetto Spring**. La scelta resta dopo lo
spegnimento. Tenendo premuto un tasto **SCENE** per salvare la scena si salva
anche l'effetto Spring scelto; richiamando la scena torna quello. Le scene
salvate prima non cambiano l'effetto.

Con SCIA e ORBITAL, **TAP** apre l'editor degli 8 encoder come prima.

Il pacchetto usa le preferenze (config-loader) e il menu (menu-loader) senza
dichiararli: li portano midi-in-mixer e pad-per-scena come unità a sé. Se
fossero dichiarati qui finirebbero dentro l'unità degli effetti e il servizio
delle preferenze non si troverebbe più (anche per le altre patch).
