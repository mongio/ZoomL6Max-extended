# Lista per le prossime versioni

Stato al 30/12/2026: pubblicata la 1.8 (il mixer mostra 1.45): pad di ogni scena dall'editor, microSD dall'editor, schermata di OCTO, menu del sequencer con delay a tempo. Le cose fatte
sono nel [README](../README.md); qui restano quelle da fare e le regole.

## Strumenti interni
- Fatto nella 1.3: OCTO nel canale 8, con preset e MIDI. Vedi [octo.md](octo.md).
- OCTO: preset legati alle scene (da decidere); gli 8 suoni di partenza da rivedere all'ascolto.
- Fatto nella 1.4: sedici banchi di preset per OCTO e per GRANA, un file per banco; un banco 2 pronto da venti
  suoni per ciascuno, che lascia stare quello che è già sulla scheda.
- **GRANA dentro la L6max** (fatto nella 1.4): quattro strati da file, prese o canali dal vivo, quattro motori,
  preset, MIDI, tre modi di uscita, pad come strati, forma d'onda e grani sul display. Vedi [grana.md](grana.md).
- GRANA, idee: campionare anche MASTER e i pad; strati e preset legati alle scene; quantità dei grani per strato e split della
  tastiera come sull'FM-1; soglia d'avvio per le prese.

- Blocco del 25/12 sul mixer (GRANA/OCTO con SCIA): dalla 1.30 SCIA si ferma lei. Causa possibile, da confermare: la routine
  di serie che riceve dal pannello (ITCM 0x38f0) legge i byte in un'area di 8 sullo stack finché ne arrivano; se l'audio al
  100 % la interrompe di continuo può andare oltre. Nell'emulatore succede (HardFault) fermando per 0,6 s il processore
  principale mentre si girano gli encoder: anche con il firmware Zoom 1.10 senza patch.
  Con la linea dell'emulatore a 115200 baud, come quella vera, 35.000 comandi a caso passano senza blocchi.
  Idea: mettere un limite a quella lettura. La usa anche il MIDI, quindi solo in una versione di prova a parte.

- GRANA, campioni lenti dalla SD (Mario, prova 1.30): corretto nella 1.32. Quando la scheda è libera legge quasi sempre e a
  pezzi da 32 KB; con i pad o il registratore resta prudente; prima lo strato scelto; avanzamento sul display; SEZIONE
  rilegge solo la metà nuova. Provato da Mario sul mixer: va bene.
- **SCIA troppo pesante anche da sola** (Mario, 25/12, prova 1.30, strumenti spenti): 85 %, massimo 90 %; con gli altri
  effetti circa 55 %; il mixer si blocca tornando su SCIA, anche da TIMELAG e fuori dalla pagina Processore. Corretto nella
  1.31, da misurare sul mixer: non un picco ma peso costante. Il codice vero, eseguito e contato sul computer, faceva a ogni
  campione 1.230 istruzioni e 28 salti nella SDRAM (la memoria veloce non trattiene le scritture isolate); ora 740 e 4,
  perché SCIA e CORALE lavorano 16 campioni alla volta e ricalcolano solo quando un comando si muove. Suono identico bit
  per bit. Con un LFO su TEMPO, DIMENSIONE o ECO > RIV si torna a un campione alla volta: costa di più.
- Misura di Mario con la 1.31: SCIA da sola 64–67 %. Dalla 1.32 suona insieme a OCTO e GRANA; se il processore non basta si
  ferma lei e lo strumento resta intero. Riparte spegnendo lo strumento o scegliendola di nuovo.

- **Pause di SCIA e CORALE** (Mario, 26/12, 1.32: capita con Play, e col telefono sull'audio USB). Corretto nella 1.33: dopo aver girato TEMPO, DIMENSIONE o ECO > RIV SCIA restava nel modo lento; tutti gli effetti, GRANA e OCTO sono
  più leggeri (vedi [Banco Spring](../patches/efx-banco/README.md)); l'effetto fermato torna da solo; un singhiozzo isolato
  non conta più. Prova di Mario sul mixer (27/12): SCIA con GRANA 73 % al massimo, tutti gli effetti ciclati con GRANA e
  con OCTO senza problemi. Play e telefono sull'audio USB: nessuna interruzione.
- 1.33: dall'editor dell'effetto i pulsanti dello strumento portano subito alle sue pagine; il display scrive EDIT e il nome.

## Editor
- Fatto nella 1.5: editor, README e guide anche in inglese (`scripts/editor-inglese.py`). Dalla 1.7 anche display e menu del
  mixer, con un firmware a parte (`scripts/firmware-inglese.py`): Mario ha amici all'estero.
- WAV dal computer alla microSD: basta il File Transfer di Zoom (Menu → USB File Transfer) con *Prepara i campioni* dell'editor,
  scegliendo SOUND_PAD/COMUNE sul disco del mixer. Niente altro da fare (Mario, 28/12).
- Fatto nella 1.4: pagine OCTO e GRANA, preset e banchi via USB, valori del mixer letti al collegamento.
- **In lista (Mario, 30/12)**: i due LFO di ogni scena nell'editor. Serve anche il firmware; si fa insieme agli altri cambiamenti della prossima revisione.

## Frequenza di campionamento
- Fatto nella 1.4: 44,1 kHz da Menu → System → Sample Rate, per lavorare con altri strumenti. Vale per tutto: OCTO,
  GRANA, effetti, pad, registratore, looper.

## Campioni
- **Sottocartelle dentro `SOUND_PAD/COMUNE`** (approvata da Mario, 26/12): scegliere prima la cartella e poi il suono, per i pad e
  per GRANA. Oggi l'elenco è unico: COMUNE più PAD1–PAD4, al massimo 1000 file. Da decidere: come si sceglie la cartella con
  gli encoder e nel menu dei pad. Da rispettare: scene e preset già salvati devono ritrovare i loro file; anche l'editor va
  aggiornato.

## Pad
- Fatti nella 0.4: fade in/out regolabili, cambio scena con ferma / sfuma / sfuma e riparti,
  modo Pausa, volume e modo per scena.
- **Crossfade vero** al cambio scena (vecchio e nuovo campione insieme): c'è un solo flusso
  per pad. Strade: leggere il vecchio file durante il fade, oppure usare il flusso di un pad fermo.
- Clic lungo del modo Pausa: fatto nella 0.8 (1,3 s, a tasto premuto; pausa alla pressione, ripartenza al rilascio).
- Fatti nella 0.6: fade per pad e per scena, mandata EFX per pad e per scena.
- Fatto nella 1.0: pad uno alla volta, anche per scena.
- Fatti nella 0.9: Pausa nel Play Mode, cartella comune ed elenco unico dei campioni, avviso di file assente, pagina a encoder per mandata EFX e fade.
- Da verificare sul mixer: registrazione REC + pad con l'elenco unico (non provata nell'emulatore).
- **Pad "uno alla volta" per scena** (da pensare): opzione della singola scena. *Tutti insieme* come oggi, oppure *uno a turno*: premendo un pad, quello che suona sfuma ed entra il nuovo (fade regolabili). Al cambio scena ripartono con i campioni nuovi i pad che erano in play.
- Revisione dei modi dei pad: chiusa (22/12), con Pausa bastano.

## Effetti
- Fatti nella 1.6 e approvati sul mixer (1.34): voce *Tutti* in Effetto Room e in Effetto Spring; TAP breve per il tempo e tenuto per
  gli encoder; valori conservati e salvati con la scena.
- Fatti nella 1.6 e approvati sul mixer (1.35): BPM sul display quando batti TAP; registrazioni che ricordano il nostro effetto e i suoi valori; HOLD di TIMELAG che riparte spento.
  Dalla L6 anche la prima scena dopo l'accensione che conserva i suoi pad e, nell'editor, effetti e conversione dei campioni.
- Fatto nella 1.6 e approvato sul mixer (1.38): il display dice quello che si cambia dall'editor.
- Fatti nella 1.6 e approvati sul mixer (1.38; le sei uscite misurate solo nell'emulatore): ESA per i canali; uscite MASTER + AUX di GRANA al posto di Canali 7-8; strati di GRANA
  che girano con l'LFO; MUTE che dice nome e valore dell'encoder sulle pagine di OCTO e GRANA e, tenuto un secondo, spegne lo strato. Tolto il cenno della spia Room / Spring.
- SCIA (da sola): l'encoder 6 resta DIMENSIONE (deciso il 22/12).
- ORBITAL: Q resta fisso a 650 (deciso il 22/12).
- Banco Spring: fatto nella 0.5 (SCIA / ORBITAL / Spring originale, per scena); ORBITAL + SCIA (0.6-0.8) tolto nella 0.9: bloccava il mixer.
- Fatti nella 0.9: Banco Room (TIMELAG / CORALE / Room originale), CORO DELAY nel Banco Spring, nome dell'effetto sul display.

## Mixer e MIDI
- **Sequencer** (Mario, 27–29/12): fatto nella 1.7, vedi [sequencer.md](sequencer.md). Più avanti: un accordo preso dalla tastiera MIDI, tracce
  separate.
- **Regola di Mario (29/12)**: le opzioni generali stanno nel menu, non sotto gli encoder, dove si girano per sbaglio. Sugli encoder solo quello che si
  tocca suonando.
- **Regola di Mario (29/12)**: il tempo del sequencer lo cambia solo chi lo comanda apposta o il clock esterno. Gli effetti possono seguirlo, mai il
  contrario; il TAP degli effetti resta separato.
- Fatto nella 1.8: **pad per scena dall'editor** (chiesto da Mario il 30/12): campione, modo con Pausa, livello, fade, mandata effetti, uno alla volta, copia fra scene, conversione sul mixer.
- Fatto nella 1.8: *Apri la microSD del mixer* nell'editor.
- Fatto nella 1.8: schermata di OCTO, una figura per coppia (scelta da Mario il 30/12 fra tre disegni). Approvati sul mixer: SUB MIX tenuto (1.42) e delay a
  tempo con il tempo del sequencer (1.43).
- **In prova nella 1.48 (30/12)**: note dei pad, manopole e scene fuori dal MIDI OUT (Mixer su MIDI OUT: No); tempo del sequencer 10-300 BPM; TAP degli
  effetti: niente colpi sotto i 200 ms.
- **In prova nella 1.47 (30/12)**: pagina degli LFO con il suo display e HIGH tenuto, MUTE che leggono gli encoder; delay a tempo da 1/32 terzina a 1 battuta;
  puntati e 1/4 terzina nel SYNC degli LFO; corsa del filtro a scelta.
- **Da fare in una prova MIDI a parte**: i SysEx dal computer verso MIDI OUT (USB) passano da un anello di 2048 byte di Zoom che si sovrascrive. Mentre il
  sequencer riempie il MIDI OUT, ogni tanto se ne perde un pezzo (nell'emulatore circa 1 su 8 a 300 BPM con accordi; uguale nella 1.8). Rimedio: far
  aspettare la USB finché c'è posto.
- **In prova nella 1.46 (30/12), approvati da Mario filtro e LFO**: filtro da DJ per canale (FREQ tenuto, encoder, MUTE; risonanza nel menu; canali e tagli con la scena), LFO sul filtro, terzine nel SYNC degli
  LFO, LFO di ogni scena nell'editor, *Delay a tempo* in Menu → Mixer. Provata solo nell'emulatore: vedi [guida](guida.md#filtro-dei-canali).
- Fatto nella 1.8: menu del sequencer, tempo comune o del pattern, TAP escludibile, delay a tempo, segui i passi, numeri dei passi sul display.
- Delay ed Echo di Zoom a tempo col sequencer: da studiare. Hanno già un aggancio al clock MIDI, con la figura (0x80052e50, tempo da 0x8000b1e8).
- AUX stereo: fatto nella 0.7 (Menu → Mixer → Modo AUX; pan AUX separato sull'encoder AUX 2, mute unico).
- Fatto nella 1.0: limiter AUX collegati in stereo.
- AUX stereo: il display mostra il pan L / CENTER / R dalla 0.9.
- LFO: fatti nella 0.8 (due, per scena; pan, livello, AUX 1, AUX 2, EFX).
- Fatti nella 0.9: LFO su MASTER e SUB OUT, QUAD SUB e QUAD AUX (cerchio su quattro casse).
- Fatti nella 1.0: LFO su EQ e sui parametri dei nostri effetti. Effetti di serie: da studiare.
- Fatto nella 1.2: SysEx lunghi da MIDI IN → USB (provato sul mixer).

## Looper (incluso dalla 0.4)
- Convive con i pad per scena: i tasti SCENE fanno i mute solo nella schermata del Looper (provato nell'emulatore).
- Pad a loop sincronizzati:
  - partenza a tempo e ripartenza a ogni giro;
  - la prima ripresa prende la durata del loop del pad.
- Pad come comandi delle parti, oppure le parti armate con i tasti SCENE.
- "Manda la parte ai pad": il looper scrive WAV a 32 bit float, verificare se i pad li leggono.
- Quantizzazione:
  - lunghezza arrotondata a battute (BPM o clock in ingresso);
  - REC che parte sul battere;
  - il looper che manda il clock MIDI.
- Cambiare il set dei pad dentro il looper? Da decidere.

## Altri mixer
- **L6 normale** per il team hydra: i pad per scena (con fade e Pausa) sulla L6 1.20.
