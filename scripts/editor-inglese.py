#!/usr/bin/env python3
"""L'editor in inglese, da quello italiano: editor/l6max-editor.html -> editor/l6max-editor-en.html.

Ogni frase italiana sta qui sotto con la sua traduzione. Se una frase cambia nell'editor
italiano lo script si ferma e lo dice, e alla fine cerca parole italiane rimaste indietro.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / 'editor/l6max-editor.html'
OUT = ROOT / 'editor/l6max-editor-en.html'

PAIRS = r'''
<html lang="it"> ⇒ <html lang="en">
Versione del firmware per cui è fatto questo editor ⇒ The firmware version this editor is made for
per firmware Extended 1.9 (il mixer mostra 1.48; base Zoom 1.10); va anche dalla 1.3 in poi ⇒ for firmware Extended 1.9 (the mixer shows 1.48; based on Zoom 1.10); also works from 1.3 on
class="primary">Connetti</button> ⇒ class="primary">Connect</button>
id="status">Non connesso< ⇒ id="status">Not connected<
Frequenza di campionamento del mixer ⇒ The mixer's sample rate
data-tab="pads">Pad< ⇒ data-tab="pads">Pads<
data-tab="scenepads">Pad per scena< ⇒ data-tab="scenepads">Pads per scene<
data-tab="fx">Effetti< ⇒ data-tab="fx">Effects<
data-tab="settings">Impostazioni< ⇒ data-tab="settings">Settings<
data-tab="ccmap">Mappa CC< ⇒ data-tab="ccmap">CC map<
data-tab="ports">Porte MIDI< ⇒ data-tab="ports">MIDI ports<
<h2>Scene ed effetto</h2> ⇒ <h2>Scenes and effect</h2>
Scena (Program Change) ⇒ Scene (Program Change)
Richiama la scena salvata sul mixer. ⇒ Recalls the scene saved on the mixer.
<label>Tipo effetto</label> ⇒ <label>Effect type</label>
<label>Globali</label> ⇒ <label>Global</label>
<button data-global="93">COMPRESSORE</button> ⇒ <button data-global="93">COMPRESSOR</button>
Rilegge tutti i valori dal mixer">Leggi stato< ⇒ Reads every value from the mixer again">Read state<
Dal firmware 1.29 i valori si leggono dal mixer appena ti colleghi e seguono quello che fai lì. Con i firmware precedenti si aggiornano solo i controlli che tocchi. ⇒ From firmware 1.29 the values are read from the mixer as soon as you connect, and follow what you do there. With older firmware only the controls you touch are updated.
<label>Filtro dei canali <span class="pill">FREQ tenuto</span></label> ⇒ <label>Channel filters <span class="pill">hold FREQ</span></label>
<button id="filterOn">ACCESO</button> ⇒ <button id="filterOn">ON</button>
aria-label="Risonanza del filtro"><option value="0">Risonanza leggera</option><option value="1">Risonanza media</option><option value="2">Risonanza forte</option> ⇒ aria-label="Filter resonance"><option value="0">Light resonance</option><option value="1">Medium resonance</option><option value="2">Strong resonance</option>
aria-label="Corsa del filtro"><option value="0">Corsa normale</option><option value="1">Corsa rapida</option><option value="2">Corsa scattante</option> ⇒ aria-label="Filter travel"><option value="0">Normal travel</option><option value="1">Quick travel</option><option value="2">Snappy travel</option>
Il pulsante del canale dice se il filtro ce l'ha. A sinistra chiude dagli alti fino al silenzio, a destra dai bassi. ⇒ The channel's button says whether it has the filter. To the left it closes from the highs down to silence, to the right from the lows.
<label for="delayTime">Delay a tempo col sequencer</label> ⇒ <label for="delayTime">Delays in time with the sequencer</label>
<span class="hint">TIMELAG, SCIA e CORO DELAY.</span> ⇒ <span class="hint">TIMELAG, SCIA and CORO DELAY.</span>
<button data-ls="0">Scena A</button><button data-ls="1">Scena B</button><button data-ls="2">Scena C</button><button data-ls="3">Scena D</button><button data-ls="4">Adesso</button> ⇒ <button data-ls="0">Scene A</button><button data-ls="1">Scene B</button><button data-ls="2">Scene C</button><button data-ls="3">Scene D</button><button data-ls="4">Now</button>
<span>Copia questi LFO in</span> <select id="lfoCopy" aria-label="Copia questi LFO in"><option value="">scegli…</option><option value="0">Scena A</option><option value="1">Scena B</option><option value="2">Scena C</option><option value="3">Scena D</option><option value="4">Adesso</option></select> ⇒ <span>Copy these LFOs into</span> <select id="lfoCopy" aria-label="Copy these LFOs into"><option value="">choose…</option><option value="0">Scene A</option><option value="1">Scene B</option><option value="2">Scene C</option><option value="3">Scene D</option><option value="4">Now</option></select>
data-flt="${ch}">FILTRO</button> ⇒ data-flt="${ch}">FILTER</button>
aria-label="Filtro ch${ch + 1}" ⇒ aria-label="Filter ch${ch + 1}"
if (v === 0) return 'chiuso'; ⇒ if (v === 0) return 'closed';
if (v === 64) return 'aperto'; ⇒ if (v === 64) return 'open';
['Canale ' + n, i]).concat([['MASTER', 8], ['SUB OUT', 9], ['Strati di GRANA', 11]]) ⇒ ['Channel ' + n, i]).concat([['MASTER', 8], ['SUB OUT', 9], ['GRANA layers', 11]])
[['Pan', 0], ['Livello', 1], ['AUX 1', 2], ['AUX 2 o pan AUX', 3], ['Mandata EFX', 4], ['QUAD SUB', 5], ['QUAD AUX', 6], ['ESA', 11], ['Filtro', 12], ⇒ [['Pan', 0], ['Level', 1], ['AUX 1', 2], ['AUX 2 or AUX pan', 3], ['EFX send', 4], ['QUAD SUB', 5], ['QUAD AUX', 6], ['HEX', 11], ['Filter', 12],
const LFO_SYNCS = [['Spento', 0], ⇒ const LFO_SYNCS = [['Off', 0],
['1/8 puntato', 11] ⇒ ['1/8 dotted', 11]
['1/4 puntato', 13] ⇒ ['1/4 dotted', 13]
['1 battuta', 5], ['2 battute', 6], ['4 battute', 7], ['8 battute', 8]] ⇒ ['1 bar', 5], ['2 bars', 6], ['4 bars', 7], ['8 bars', 8]]
const LFO_SHAPES = ['Seno', 'Triangolo', 'Rampa su', 'Rampa giù', 'Quadra', 'Casuale']; ⇒ const LFO_SHAPES = ['Sine', 'Triangle', 'Ramp up', 'Ramp down', 'Square', 'Random'];
const LFO_FOLLOW = ['In cerchio', 'Opposti', 'In fila', 'Uniti']; ⇒ const LFO_FOLLOW = ['Circle', 'Opposite', 'In a row', 'Together'];
return [['Le sue uscite', 0], ['ESA', 1]]; ⇒ return [['Its own outputs', 0], ['HEX', 1]];
ui.channel = list('Canale', ⇒ ui.channel = list('Channel',
ui.dest = list('Destinazione', ⇒ ui.dest = list('Destination',
ui.shape = list('Forma', ⇒ ui.shape = list('Shape',
makeKnob({ name: 'Velocità', max: 127, text: hz, ⇒ makeKnob({ name: 'Speed', max: 127, text: hz,
makeKnob({ name: 'Profondità', max: 100, ⇒ makeKnob({ name: 'Depth', max: 100,
ui.layers = list('Strati', ⇒ ui.layers = list('Layers',
$('#lfoMissing').textContent = !st.edOut ? 'Collega il mixer e premi Connetti.' ⇒ $('#lfoMissing').textContent = !st.edOut ? 'Connect the mixer and press Connect.'
'Per regolare gli LFO da qui serve la prova 1.46 del firmware Extended o una più nuova.' ⇒ 'Setting the LFOs from here needs test 1.46 of the Extended firmware or a newer one.'
m.on ? 'ACCESO' : 'SPENTO' ⇒ m.on ? 'ON' : 'OFF'
'Questa scena non lo cambia. Tocca un controllo per darglielo.' ⇒ 'This scene leaves it as it is. Touch a control to give it one.'
'Il filtro di questo canale è spento.' ⇒ 'The filter of this channel is off.'
'Come sono adesso sul mixer. Per tenerli in una scena copiali lì, o tieni premuto il suo tasto SCENE sul mixer.' : 'Quelli che tornano quando richiami la scena.' ⇒ 'As they are on the mixer now. To keep them in a scene copy them there, or hold its SCENE button on the mixer.' : 'The ones that come back when you recall the scene.'
<h2 id="padStockTitle">Sound pad</h2> ⇒ <h2 id="padStockTitle">Sound pads</h2>
<h2>Pad per scena</h2> ⇒ <h2>Pads per scene</h2>
<button data-ps="0">Scena A</button><button data-ps="1">Scena B</button><button data-ps="2">Scena C</button><button data-ps="3">Scena D</button><button data-ps="4">Adesso</button> ⇒ <button data-ps="0">Scene A</button><button data-ps="1">Scene B</button><button data-ps="2">Scene C</button><button data-ps="3">Scene D</button><button data-ps="4">Now</button>
<label>Pad insieme</label><button data-v="0">Normale</button><button data-v="1">Uno alla volta</button> ⇒ <label>Pads together</label><button data-v="0">Normal</button><button data-v="1">One at a time</button>
<span>Copia questi pad in</span> <select id="padCopy" aria-label="Copia questi pad in"><option value="">scegli…</option><option value="0">Scena A</option><option value="1">Scena B</option><option value="2">Scena C</option><option value="3">Scena D</option></select> ⇒ <span>Copy these pads into</span> <select id="padCopy" aria-label="Copy these pads into"><option value="">choose…</option><option value="0">Scene A</option><option value="1">Scene B</option><option value="2">Scene C</option><option value="3">Scene D</option></select>
<label for="padFollow">I pad seguono le scene</label><select id="padFollow"><option value="1">Sì</option> ⇒ <label for="padFollow">The pads follow the scenes</label><select id="padFollow"><option value="1">Yes</option>
<label for="padChange">Se un pad suona quando cambi scena</label><select id="padChange"><option value="0">Si ferma</option><option value="1">Sfuma</option><option value="2">Sfuma e riparte</option> ⇒ <label for="padChange">If a pad is playing when the scene changes</label><select id="padChange"><option value="0">It stops</option><option value="1">It fades</option><option value="2">It fades and restarts</option>
const MODES = ['One-shot', 'Loop', 'Hold', 'Pausa']; ⇒ const MODES = ['One-shot', 'Loop', 'Hold', 'Pause'];
const PAD_WHY = ['Salvato', 'Il file non è sulla scheda', 'Formato non adatto: serve un WAV mono o stereo a 16, 24 o 32 bit', 'La microSD non è pronta', 'Il mixer sta registrando: riprova dopo', 'Il mixer non ha accettato il nome', 'frequenza diversa da quella del mixer']; ⇒ const PAD_WHY = ['Saved', 'The file is not on the card', 'Wrong format: it takes a mono or stereo WAV at 16, 24 or 32 bits', 'The microSD card is not ready', 'The mixer is recording: try again later', 'The mixer did not accept the name', 'not at the mixer\'s sample rate'];
text: 'Salvo…' ⇒ text: 'Saving…'
|| 'Errore'), bad: ⇒ || 'Error'), bad:
text: 'Nessuna risposta dal mixer' ⇒ text: 'No answer from the mixer'
`Copiati nella scena ${'ABCD'[to]}` : 'Non tutti copiati' ⇒ `Copied into scene ${'ABCD'[to]}` : 'Not all copied'
'Il mixer sta convertendo. Con i file lunghi ci vuole un po’: non spegnerlo.' ⇒ 'The mixer is converting. Long files take a while: do not switch it off.'
'Conversione non riuscita: c’è posto sulla scheda?' ⇒ 'Conversion failed: is there room on the card?'
<button data-k="play">▶︎ Suona</button> ⇒ <button data-k="play">▶︎ Play</button>
aria-label="Campione del pad ${p + 1}" ⇒ aria-label="Sample of pad ${p + 1}"
<label>Modo<select data-k="mode"> ⇒ <label>Mode<select data-k="mode">
<label>Livello<output> ⇒ <label>Level<output>
<label>Mandata effetti<output> ⇒ <label>Effect send<output>
on ? 'Nota MIDI e clock' : 'Sound pad' ⇒ on ? 'MIDI note and clock' : 'Sound pads'
>Lascia com’è< ⇒ >Leave as it is<
>Nessun campione< ⇒ >No sample<
 (nome troppo lungo)' ⇒  (name too long)'
 (non trovato)</option> ⇒  (not found)</option>
'Il mixer sta registrando: i pad si modificano dopo.' : !s.card ? 'microSD assente, o aperta sul computer.' : s.scene < 4 ? `Sul mixer è attiva la scena ${'ABCD'[s.scene]}.` : 'Sul mixer nessuna scena è attiva.' ⇒ 'The mixer is recording: change the pads later.' : !s.card ? 'No microSD card, or it is open on the computer.' : s.scene < 4 ? `Scene ${'ABCD'[s.scene]} is active on the mixer.` : 'No scene is active on the mixer.'
'I pad come sono in questo momento. Per tenerli in una scena copiali lì, oppure tieni premuto SCENE sul mixer.' ⇒ 'The pads as they are right now. To keep them in a scene copy them there, or hold SCENE on the mixer.'
`Si salva subito sulla microSD. Se la scena ${'ABCD'[scene]} non esiste ancora sul mixer, prepara i pad qui e poi tieni premuto il suo tasto: restano questi.` ⇒ `Saved at once on the microSD card. If scene ${'ABCD'[scene]} does not exist on the mixer yet, prepare the pads here, then hold its button: these stay.`
playing === 2 ? '■ In pausa' : playing ? '■ Ferma' : '▶︎ Suona' ⇒ playing === 2 ? '■ Paused' : playing ? '■ Stop' : '▶︎ Play'
{ text: 'Il file non è sulla scheda', bad: true } ⇒ { text: 'The file is not on the card', bad: true }
['Converti in una copia', 2], ['Converti e sostituisci', 1] ⇒ ['Convert into a copy', 2], ['Convert and replace', 1]
'conversione: ' ⇒ 'conversion: '
I file vengono dalle cartelle <b>SOUND_PAD/COMUNE</b> e <b>PAD1…PAD4</b> della microSD: con Extended sono un elenco solo per tutti i pad. Servono WAV a <b class="wavRate">48 kHz</b>, come il mixer. ⇒ The files come from the folders <b>SOUND_PAD/COMUNE</b> and <b>PAD1…PAD4</b> of the microSD card: with Extended they are one list for all the pads. They must be WAV files at <b class="wavRate">48 kHz</b>, like the mixer.
<th>File</th><th>Modo</th><th>Livello</th><th>Nota MIDI</th><th>Sync clock</th> ⇒ <th>File</th><th>Mode</th><th>Level</th><th>MIDI note</th><th>Clock sync</th>
>Rileggi i file della SD< ⇒ >Read the card's files again<
>Apri la microSD del mixer< ⇒ >Open the mixer's microSD<
La microSD si apre sul computer come una chiavetta. Prima ferma il registratore. Quando hai finito, espellila dal computer e torna al mixer da qui. ⇒ The microSD card opens on the computer like a USB stick. Stop the recorder first. When you are done, eject it from the computer and go back to the mixer from here.
La microSD del mixer è aperta sul computer. ⇒ The mixer's microSD card is open on the computer.
>Ho espulso: torna al mixer< ⇒ >Ejected: back to the mixer<
'Prima collega il mixer' ⇒ 'Connect the mixer first'
'Aspetta…' ⇒ 'Wait…'
'Il mixer sta registrando: ferma il registratore e riprova' ⇒ 'The mixer is recording: stop the recorder and try again'
<h2>Pad diversi per ogni scena</h2> ⇒ <h2>Different pads for every scene</h2>
<b>Dal firmware Extended 0.3 i pad per scena li fa il mixer da solo</b>: salvi la scena tenendo premuto SCENE e i pad la seguono. Con la 0.4 il fade dei pad e il modo Pausa si regolano dal menu del mixer (Sound Pad); dalla 0.6 fade e mandata EFX anche per singolo pad (dalla 0.9 Sound Pad → Pad EFX e fade, con gli encoder), salvati con la scena; un pad in Pausa resta in Pausa anche se qui gli cambi modo, finché non scegli un altro Play Mode dal mixer. ⇒ <b>From firmware Extended 0.3 the mixer does pads per scene by itself</b>: hold SCENE to save the scene and the pads follow it. From 0.4 the pads' fades and the Pausa mode are set in the mixer's menu (Sound Pad); from 0.6 fades and EFX send are per pad too (from 0.9 Sound Pad → Pad EFX e fade, with the encoders) and saved with the scene. A pad in Pausa stays in Pausa even if you change its mode here, until you choose another Play Mode on the mixer.
Questa scheda serve solo con il firmware di serie: sceglie i campioni per ogni scena e li riassegna quando cambi scena dall'editor. ⇒ This tab is only useful with the stock firmware: it chooses the samples for every scene and assigns them again when you change scene from the editor.
<th>Scena</th> ⇒ <th>Scene</th>
Riassegna i pad al cambio scena (solo firmware di serie) ⇒ Assign the pads again when the scene changes (stock firmware only)
Segui i cambi scena fatti sul mixer ⇒ Follow scene changes made on the mixer
>Esporta (.json)< ⇒ >Export (.json)<
style="cursor:pointer">Importa <input ⇒ style="cursor:pointer">Import <input
<h2>Parametri degli effetti di serie</h2> ⇒ <h2>Parameters of the stock effects</h2>
I due parametri di ogni effetto Zoom. Room e Spring sono quelli originali. ⇒ The two parameters of each Zoom effect. Room and Spring are the original ones.
<h2>Effetto sul mixer</h2> ⇒ <h2>Effect on the mixer</h2>
<label>Il pulsante dell'effetto</label> ⇒ <label>The effect button</label>
> in Room passa per tutti< ⇒ > goes through all of Room's<
> in Spring passa per tutti< ⇒ > goes through all of Spring's<
I valori restano anche spegnendo il mixer. Per tenerli in una scena, insieme all'effetto, tieni premuto il suo tasto SCENE sul mixer. Con TIMELAG, SCIA e CORO DELAY, sul mixer <b>TAP</b> batte il tempo; tenuto premuto dà gli encoder all'effetto. ⇒ The values stay after power-off. To keep them in a scene, together with the effect, hold its SCENE button on the mixer. With TIMELAG, SCIA and CORO DELAY, <b>TAP</b> on the mixer sets the time; held down, it gives the encoders to the effect.
<h2>Prepara i campioni</h2> ⇒ <h2>Prepare samples</h2>
Converte MP3, M4A, FLAC, OGG e WAV in WAV a 24 bit, a <b class="wavRate">48 kHz</b>. I file restano sul tuo computer. Metti i WAV in <b>SOUND_PAD/COMUNE</b> sulla microSD: li vedono i pad e GRANA. Con la scheda nel computer puoi scegliere direttamente quella cartella. ⇒ Converts MP3, M4A, FLAC, OGG and WAV into 24-bit WAV at <b class="wavRate">48 kHz</b>. The files stay on your computer. Put the WAV files into <b>SOUND_PAD/COMUNE</b> on the microSD card: the pads and GRANA both see them. With the card in the computer you can choose that folder directly.
>Scegli i file audio…< ⇒ >Choose audio files…<
>Salva in una cartella…< ⇒ >Save into a folder…<
>Vanno tra i download. Puoi anche trascinarli qui.< ⇒ >They go to your downloads. You can also drop them here.<
{ name: 'TIMELAG', slot: 1, id: 0, what: 'delay a nastro lungo', p: [['Tempo', 3400, 20, x => ms(x)], ['Ripetizioni', 100], ['Tono', 100], ['Usura', 100], ['Saturazione', 100], ['Stereo', ['Dritto', 'Ping-pong']], ['Larghezza', 50], ['Hold', ['Libero', 'Bloccato']]] }, ⇒ { name: 'TIMELAG', slot: 1, id: 0, what: 'long tape delay', p: [['Time', 3400, 20, x => ms(x)], ['Repeats', 100], ['Tone', 100], ['Wear', 100], ['Saturation', 100], ['Stereo', ['Straight', 'Ping-pong']], ['Width', 50], ['Hold', ['Free', 'Held']]] },
{ name: 'CORALE', slot: 1, id: 1, what: 'coro e riverbero', p: [['Coro', 100], ['Vel. coro', 30, 1, x => (x / 10).toFixed(1) + ' Hz'], ['Decadimento', 100], ['Smorzamento', 100], ['Dimensione', 150, 50], ['Pre-delay', 250, 0, x => ms(x)], ['Taglio bassi', 100], ['Modulazione', 100]] }, ⇒ { name: 'CORALE', slot: 1, id: 1, what: 'chorus and reverb', p: [['Chorus', 100], ['Chorus rate', 30, 1, x => (x / 10).toFixed(1) + ' Hz'], ['Decay', 100], ['Damping', 100], ['Size', 150, 50], ['Pre-delay', 250, 0, x => ms(x)], ['Low cut', 100], ['Modulation', 100]] },
{ name: 'SCIA', slot: 2, id: 0, what: 'delay nel riverbero', p: [['Tempo', 2000, 20, x => ms(x)], ['Ripetizioni', 100], ['Tono eco', 100], ['Decadimento', 100], ['Smorzamento', 100], ['Dimensione', 150, 50], ['Modulazione', 100], ['Eco > riv', 100]] }, ⇒ { name: 'SCIA', slot: 2, id: 0, what: 'delay into reverb', p: [['Time', 2000, 20, x => ms(x)], ['Repeats', 100], ['Echo tone', 100], ['Decay', 100], ['Damping', 100], ['Size', 150, 50], ['Modulation', 100], ['Echo > rev', 100]] },
{ name: 'ORBITAL', slot: 2, id: 1, what: 'bande in movimento', p: [['Modo', ['Deep', 'Orbit', 'Galaxy', 'Quant', 'EQ wave', 'EQ rand', 'Doppler', 'Rotary', 'Xphaser', 'Xflange', 'Xjet']], ['Vel. giro', 100], ['Spread', 100], ['EQ amt', 100], ['Motion', 100], ['Depth', 100], ['Sweep', 100], ['Peak EQ', 100]] }, ⇒ { name: 'ORBITAL', slot: 2, id: 1, what: 'moving bands', p: [['Mode', ['Deep', 'Orbit', 'Galaxy', 'Quant', 'EQ wave', 'EQ rand', 'Doppler', 'Rotary', 'Xphaser', 'Xflange', 'Xjet']], ['Spin rate', 100], ['Spread', 100], ['EQ amt', 100], ['Motion', 100], ['Depth', 100], ['Sweep', 100], ['Peak EQ', 100]] },
{ name: 'CORO DELAY', slot: 2, id: 4, what: 'coro e delay digitale', p: [['Coro', 100], ['Vel. coro', 30, 1, x => (x / 10).toFixed(1) + ' Hz'], ['Tempo', 3000, 20, x => ms(x)], ['Ripetizioni', 100], ['Tono', 100], ['Taglio bassi', 100], ['Stereo', ['Dritto', 'Ping-pong']], ['Coro diretto', 100]] }, ⇒ { name: 'CORO DELAY', slot: 2, id: 4, what: 'chorus and digital delay', p: [['Chorus', 100], ['Chorus rate', 30, 1, x => (x / 10).toFixed(1) + ' Hz'], ['Time', 3000, 20, x => ms(x)], ['Repeats', 100], ['Tone', 100], ['Low cut', 100], ['Stereo', ['Straight', 'Ping-pong']], ['Direct chorus', 100]] },
<button>Scegli</button> ⇒ <button>Choose</button>
here ? 'In uso' : 'Scegli' ⇒ here ? 'In use' : 'Choose'
'Collega il mixer e premi Connetti.' : 'Per regolare da qui i nostri effetti serve il firmware Extended 1.34 o più nuovo.' ⇒ 'Connect the mixer and press Connect.' : 'To set our effects from here you need firmware Extended 1.34 or newer.'
|| 'CAMPIONE' ⇒ || 'SAMPLE'
': converto…' ⇒ ': converting…'
': il browser non sa leggere questo formato' : ': non riuscito (' ⇒ ': the browser cannot read this format' : ': failed ('
'Vanno nella cartella ' ⇒ 'They go into the folder '
'Lì non posso scrivere: ' ⇒ 'Cannot write there: '
<h2>Voci < ⇒ <h2>Voices <
<h2>Timbro e filtro < ⇒ <h2>Tone and filter <
<h2>Tempo e spazio < ⇒ <h2>Time and space <
<h2>Strati < ⇒ <h2>Layers <
<h2>Grani < ⇒ <h2>Grains <
<h2>Motore < ⇒ <h2>Engine <
<h2>Forma < ⇒ <h2>Shape <
EFX, seconda pagina ⇒ EFX, second page
AUX 2, seconda pagina ⇒ AUX 2, second page
<h2>Sistema</h2> ⇒ <h2>System</h2>
<label>Frequenza</label> ⇒ <label>Sample rate</label>
Si cambia sul mixer, <b>Menu → System → Sample Rate</b>, e vale dal riavvio. A 44,1 kHz i pad e il registratore leggono solo file a 44,1 kHz. ⇒ Change it on the mixer, <b>Menu → System → Sample Rate</b>; it applies after a restart. At 44.1 kHz the pads and the recorder only read 44.1 kHz files.
<label>Data e ora</label> ⇒ <label>Date and time</label>
>Imposta dall'orologio del computer< ⇒ >Set from this computer's clock<
<h2>Uscite e USB</h2> ⇒ <h2>Outputs and USB</h2>
<th>Canale</th> ⇒ <th>Channel</th>
<h2>Mappa dei Control Change</h2> ⇒ <h2>Control Change map</h2>
Numero CC di ogni controllo del mixer. 0 = non assegnato. Non sono ammessi 0, 32, 96–101 e oltre 119. ⇒ The CC number of every mixer control. 0 = not assigned. 32, 96–101 and anything above 119 are not allowed.
>Invia la mappa al mixer< ⇒ >Send the map to the mixer<
>Ripristina predefinita< ⇒ >Restore the default<
<th>Controllo</th> ⇒ <th>Control</th>
<h2>Porte MIDI</h2> ⇒ <h2>MIDI ports</h2>
Di solito vengono trovate da sole. La L6max ha tre porte USB: la seconda (Mixer Control) per i CC e la terza (Editor) per la SysEx. ⇒ They are usually found automatically. The L6max has three USB ports: the second (Mixer Control) for CCs and the third (Editor) for SysEx.
Mixer Control – ingresso ⇒ Mixer Control – input
Mixer Control – uscita ⇒ Mixer Control – output
Editor – ingresso ⇒ Editor – input
Editor – uscita ⇒ Editor – output
>Usa queste porte< ⇒ >Use these ports<
<h2>Log MIDI</h2> ⇒ <h2>MIDI log</h2>
> Mostra keep-alive< ⇒ > Show keep-alive<
id="btnLogClear">Pulisci< ⇒ id="btnLogClear">Clear<
id="btnLogCopy">Copia< ⇒ id="btnLogCopy">Copy<
{ 'HIGH': 'Alti', 'FREQ': 'Freq medi', 'MID': 'Medi', 'LOW': 'Bassi', ⇒ { 'HIGH': 'High', 'FREQ': 'Mid freq', 'MID': 'Mid', 'LOW': 'Low',
'EFX': 'Mandata EFX' ⇒ 'EFX': 'EFX send'
'LEVEL': 'Livello' ⇒ 'LEVEL': 'Level'
93: 'COMPRESSORE' ⇒ 93: 'COMPRESSOR'
Room → Banco (TIMELAG ⇒ Room → bank (TIMELAG
Spring → Banco (SCIA ⇒ Spring → bank (SCIA
'lettore SD rifiutato: il registratore è occupato' ⇒ 'SD card reader refused: the recorder is busy'
'reset rifiutato: registratore occupato' ⇒ 'reset refused: the recorder is busy'
'reset: in attesa di conferma' ⇒ 'reset: waiting for confirmation'
'versione applicazione fuori intervallo' ⇒ 'application version out of range'
'versione applicazione zero' ⇒ 'application version zero'
'assegnazione pad: in attesa di conferma' ⇒ 'pad assignment: waiting for confirmation'
'file del pad rifiutato (controllo 1)' ⇒ 'pad file refused (check 1)'
'file del pad rifiutato (controllo 2)' ⇒ 'pad file refused (check 2)'
'file del pad rifiutato (controllo 3)' ⇒ 'pad file refused (check 3)'
'cambio modo registratore rifiutato: occupato' ⇒ 'recorder mode change refused: busy'
0x0B: 'rifiutato' ⇒ 0x0B: 'refused'
'il pad è in uso (fermalo prima di cambiarlo)' ⇒ 'the pad is in use (stop it before changing it)'
'nessuna risposta' ⇒ 'no answer'
`controllo ${id} senza CC assegnato` ⇒ `control ${id} has no CC assigned`
'Errore dal mixer: ' ⇒ 'Error from the mixer: '
'codice ' ⇒ 'code '
'Scheda SD inserita' : 'Scheda SD tolta' ⇒ 'SD card inserted' : 'SD card removed'
'il mixer chiede conferma per il pad: rispondo sì' ⇒ 'the mixer asks to confirm the pad: answering yes'
(canale ${ch + 1}) ⇒ (channel ${ch + 1})
Questo browser non supporta WebMIDI. Usa Chrome o Edge. ⇒ This browser does not support WebMIDI. Use Chrome or Edge.
'Accesso MIDI negato: ' ⇒ 'MIDI access denied: '
`porta ${e.port.name}: ${e.port.state === 'connected' ? 'collegata' : 'scollegata'}` ⇒ `port ${e.port.name}: ${e.port.state === 'connected' ? 'connected' : 'disconnected'}`
'Mixer scollegato' ⇒ 'Mixer disconnected'
'Porta Editor non trovata: scegli le porte nella scheda Porte MIDI' ⇒ 'Editor port not found: choose the ports in the MIDI ports tab'
'Collegamento in corso…' ⇒ 'Connecting…'
'modello ' ⇒ 'model '
setStatus('Collegato') ⇒ setStatus('Connected')
'Collegati mixer, OCTO e GRANA. Per pad e impostazioni il mixer deve stare sulla schermata principale: poi premi Connetti' ⇒ 'Mixer, OCTO and GRANA are connected. For pads and settings the mixer must be on its main screen: then press Connect'
'Il mixer non risponde (' ⇒ 'The mixer does not answer ('
'). Deve essere sulla schermata principale, non in un menu.' ⇒ '). It must be on its main screen, not in a menu.'
'sessione: ' ⇒ 'session: '
'sessione persa: ricollego' ⇒ 'session lost: connecting again'
['assente', 'pronta', 'non utilizzabile'] ⇒ ['missing', 'ready', 'not usable']
usati di ${gb(cap)} · registrazione residua ⇒ used of ${gb(cap)} · recording time left
>(nessuno)< ⇒ >(none)<
data-k="nonote" ${off ? 'checked' : ''}> no</label> ⇒ data-k="nonote" ${off ? 'checked' : ''}> off</label>
`parametro ${ ⇒ `parameter ${
: nessun file` ⇒ : no file`
: file "${name}" non trovato sulla SD` ⇒ : file "${name}" not found on the card`
: il mixer non ha preso "${name}"` ⇒ : the mixer did not take "${name}"`
: il mixer non ha preso ${name}. ${ ⇒ : the mixer did not take ${name}. ${
'Il mixer è a 44,1 kHz: serve un WAV a 44,1 kHz' : 'Controlla che sia un WAV e che il pad sia fermo' ⇒ 'The mixer runs at 44.1 kHz: it needs a 44.1 kHz WAV' : 'Check that it is a WAV and that the pad is stopped'
>(non cambiare)< ⇒ >(leave as is)<
title="Copia i file assegnati ora ai pad">Prendi i pad attuali< ⇒ title="Copies the files the pads have now">Take the current pads<
>Applica< ⇒ >Apply<
`Scena ${'ABCD'[s]}: ${n} pad riassegnati` : `Scena ${'ABCD'[s]}: pad già a posto` ⇒ `Scene ${'ABCD'[s]}: ${n} pads assigned again` : `Scene ${'ABCD'[s]}: the pads are already right`
['Tipo di batteria', 'batteryType', 0x01, ['Alcaline', 'Ni-MH', 'Litio']] ⇒ ['Battery type', 'batteryType', 0x01, ['Alkaline', 'Ni-MH', 'Lithium']]
['Spegnimento automatico', 'autoPowerOff', 0x02, ['Dopo 10 ore', 'Mai']] ⇒ ['Auto power off', 'autoPowerOff', 0x02, ['After 10 hours', 'Never']]
['Modo registratore', 'recorderMode', 0x04, ['Multitraccia', 'Solo master']] ⇒ ['Recorder mode', 'recorderMode', 0x04, ['Multitrack', 'Master only']]
['Controllo mixer via MIDI', 'mixerControlViaMidi', 0x03, ['Spento', 'Acceso']] ⇒ ['Mixer control via MIDI', 'mixerControlViaMidi', 0x03, ['Off', 'On']]
['Canale MIDI', 'midiChannel' ⇒ ['MIDI channel', 'midiChannel'
'Canale ' + (i + 1) ⇒ 'Channel ' + (i + 1)
['Sorgente clock', 'midiClockSyncSource', 0x16, ['Spento', ⇒ ['Clock source', 'midiClockSyncSource', 0x16, ['Off',
['Punto monitor' ⇒ ['Monitor point'
['Punto sub-out' ⇒ ['Sub-out point'
['USB mix-minus', 'usbMixMinus', 0x15, ['Spento', 'Acceso']] ⇒ ['USB mix-minus', 'usbMixMinus', 0x15, ['Off', 'On']]
['Modo audio USB', 'usbAudioIFMode', 0x18, ['Mix stereo', 'Multitraccia']] ⇒ ['USB audio mode', 'usbAudioIFMode', 0x18, ['Stereo mix', 'Multitrack']]
'Cambiare il modo audio USB riavvia l\'USB del mixer: l\'editor si ricollega. Continuare?' ⇒ 'Changing the USB audio mode restarts the mixer USB: the editor connects again. Go on?'
'Ci sono CC ripetuti (' + dup.join(', ') + '). Inviare lo stesso?' ⇒ 'Some CCs are used twice (' + dup.join(', ') + '). Send anyway?'
'il mixer non risponde' ⇒ 'the mixer does not answer'
'OCTO e GRANA: collegati' : 'OCTO e GRANA: questo firmware non risponde (serve Extended 1.29 o più nuovo)' ⇒ 'OCTO and GRANA: connected' : 'OCTO and GRANA: this firmware does not answer (Extended 1.29 or newer is needed)'
`è un banco di ${other.name}` : `non è un banco di ${inst.name}` ⇒ `it is a bank for ${other.name}` : `it is not a bank for ${inst.name}`
'è di un\'altra versione' ⇒ 'it is from another version'
'è rovinato' ⇒ 'it is damaged'
'elenco dei campioni: ' ⇒ 'list of samples: '
`Scrivo ${i + 1} di ${entries.length}…` : 'Scrivo…' ⇒ `Writing ${i + 1} of ${entries.length}…` : 'Writing…'
`il posto ${+n + 1} non è passato` ⇒ `slot ${+n + 1} did not go through`
': il file si scrive allo STOP' : '' ⇒ ': the file is written at STOP' : ''
'Nel mixer manca la microSD: il banco resta solo in memoria' ⇒ 'There is no microSD card in the mixer: the bank only stays in memory'
['DO', 'DO#', 'RE', 'RE#', 'MI', 'FA', 'FA#', 'SOL', 'SOL#', 'LA', 'LA#', 'SI'] ⇒ ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']
['Voce 1', 'Voce 2', 'Voce 3', 'Voce 4', 'MOD 1-2', 'MOD 3-4', 'Forma', 'Filtro', 'LFO', 'Distorsione', 'Tempo delay', 'Delay', 'Attacco', 'Rilascio', 'Risonanza', 'LFO filtro', 'Sorgente MOD', 'Deriva', 'Larghezza', 'Glide', 'Intona 1', 'Intona 2', 'Intona 3', 'Intona 4'] ⇒ ['Voice 1', 'Voice 2', 'Voice 3', 'Voice 4', 'MOD 1-2', 'MOD 3-4', 'Shape', 'Filter', 'LFO', 'Distortion', 'Delay time', 'Delay', 'Attack', 'Release', 'Resonance', 'Filter LFO', 'MOD source', 'Drift', 'Width', 'Glide', 'Tune 1', 'Tune 2', 'Tune 3', 'Tune 4']
['Compagna', 'Altra coppia', 'Tutte'] ⇒ ['Partner', 'Other pair', 'All']
['Classico', 'Stiramento', 'Formanti', 'Risonatore'] ⇒ ['Classic', 'Stretch', 'Formants', 'Resonator']
[['Ritmo', 'Caos', 'Intervalli', 'Glissando'], ['Velocità', 'Sfocatura', 'Armonici', 'Deriva'], ['Formante', 'Larghezza', 'Respiro', 'Vibrato'], ['Decadimento', 'Timbro', 'Dispersione', 'Mix']] ⇒ [['Rhythm', 'Chaos', 'Intervals', 'Glissando'], ['Speed', 'Blur', 'Harmonics', 'Drift'], ['Formant', 'Width', 'Breath', 'Vibrato'], ['Decay', 'Timbre', 'Dispersion', 'Mix']]
['Sinusoide', 'Triangolo', 'Dente su', 'Dente giù', 'Quadra', 'A gradini', 'A caso'] ⇒ ['Sine', 'Triangle', 'Saw up', 'Saw down', 'Square', 'Steps', 'Random']
['Posizione', 'Area', 'Scan', 'Dimensione', 'Densità', 'Spray', 'Pitch', 'Filtro', 'Risonanza', 'Volume', 'Stereo', 'Strati 1-2', 'Giro strati', 'Motore 1', 'Motore 2', 'Motore 3', 'Motore 4', ⇒ ['Position', 'Area', 'Scan', 'Size', 'Density', 'Spray', 'Pitch', 'Filter', 'Resonance', 'Volume', 'Stereo', 'Layers 1-2', 'Layer round', 'Engine 1', 'Engine 2', 'Engine 3', 'Engine 4',
'Vel. LFO 1', 'Int. LFO 1' ⇒ 'LFO 1 rate', 'LFO 1 depth'
[['Forma', 6, null, LFO_WAVES], ['Velocità', 133], ['Intensità', 200, 100], ['Destinazione', ⇒ [['Shape', 6, null, LFO_WAVES], ['Rate', 133], ['Depth', 200, 100], ['Destination',
['Posizione', 200] ⇒ ['Position', 200]
['Direzione', 3, null, ['Avanti', 'Indietro', 'Alternato', 'A caso']], ['Dimensione', 63], ['Densità', 63] ⇒ ['Direction', 3, null, ['Forward', 'Backward', 'Back and forth', 'Random']], ['Size', 63], ['Density', 63]
['Motore', 3, null, ENGINES] ⇒ ['Engine', 3, null, ENGINES]
['Finestra', 3, null, ['Morbida', 'Piatta', 'Perc', 'Inversa']] ⇒ ['Window', 3, null, ['Soft', 'Flat', 'Perc', 'Inverse']]
['Attacco', 63], ['Rilascio', 63], ['Filtro', 200], ['Risonanza', 100], ['Stereo', 100], ['Salto', 100], ['Ripartenza', 1, null, ['No', 'Sì']], ['Tempo', 220] ⇒ ['Attack', 63], ['Release', 63], ['Filter', 200], ['Resonance', 100], ['Stereo', 100], ['Jump', 100], ['Restart', 1, null, ['No', 'Yes']], ['Tempo', 220]
['Inizio', 200, 100] ⇒ ['Start', 200, 100]
: 'Libero' ⇒ : 'Free'
['Ott. ', 'Quinte ', 'Scala '] ⇒ ['Oct. ', 'Fifths ', 'Scale ']
? 'Centro' : ⇒ ? 'Centre' :
? 'Aperto' : ⇒ ? 'Open' :
<b>STRATO ${n + 1}</b> ⇒ <b>LAYER ${n + 1}</b>
title="Strato spento" ⇒ title="Layer off"
aria-label="Suono dello strato ${n + 1}" ⇒ aria-label="Sound of layer ${n + 1}"
title="Ferma il nastro del canale dal vivo">Congela< ⇒ title="Freezes the live channel's tape">Freeze<
title="Registra fino a dieci secondi dal canale scelto">Registra< ⇒ title="Records up to ten seconds from the chosen channel">Record<
<label>da</label> ⇒ <label>from</label>
aria-label="Canale da registrare" ⇒ aria-label="Channel to record"
>canale ${c}< ⇒ >channel ${c}<
title="Scrive la presa in SOUND_PAD/COMUNE">Salva la presa< ⇒ title="Writes the take into SOUND_PAD/COMUNE">Save the take<
<label>Dal secondo</label> ⇒ <label>From second</label>
>Nessun suono< ⇒ >No sound<
>Presa in memoria< ⇒ >Take in memory<
>File assente< ⇒ >File missing<
group('Dal vivo' ⇒ group('Live'
>Canale ${c} dal vivo< ⇒ >Channel ${c} live<
.replace('.', ',') + ' s' ⇒  + ' s'
'salvo la presa…' ⇒ 'saving the take…'
'registra ' + t ⇒ 'recording ' + t
'congelato' : 'ultimi 10 s' ⇒ 'frozen' : 'last 10 s'
` di ${clock(l.seconds)}` ⇒ ` of ${clock(l.seconds)}`
'manca sulla scheda' ⇒ 'missing on the card'
? 'Ferma' : 'Registra' ⇒ ? 'Stop' : 'Record'
['Spento', ...Array.from({ length: 16 }, (_, i) => String(i + 1)), 'Tutti'] ⇒ ['Off', ...Array.from({ length: 16 }, (_, i) => String(i + 1)), 'All']
'Acceso: le voci suonano sempre e i tasti le reintonano. Spento: suonano i tasti' : 'Acceso: l\'accordo resta finché non ne premi un altro' ⇒ 'On: the voices always sound and the keys retune them. Off: the keys play' : 'On: the chord stays until you press another'
<label>Canale MIDI <select ⇒ <label>MIDI channel <select
<label>Uscite <select ⇒ <label>Outputs <select
>Stereo sul canale 8< ⇒ >Stereo on channel 8<
>MASTER e AUX, uno strato per uscita< ⇒ >MASTER and AUX, a layer per output<
>MASTER e SUB, uno strato per uscita< ⇒ >MASTER and SUB, a layer per output<
title="Un tocco accende o spegne lo strato, tenendo premuto congela o registra">Pad = strati< ⇒ title="A tap turns the layer on or off, holding freezes or records">Pads = layers<
Livello d'ingresso <select ⇒ Input level <select
`Spegni ${inst.name}` : `Accendi ${inst.name}` ⇒ `Turn ${inst.name} off` : `Turn ${inst.name} on`
'tolto il delay' : 'metà grani', 'due voci', 'in pausa: processore pieno' ⇒ 'delay removed' : 'half the grains', 'two voices', 'paused: processor full'
`processore: ${inst.name} ⇒ `processor: ${inst.name}
· tutto <b> ⇒ · all <b>
· massimo ${ ⇒ · peak ${
? 'il pattern' : 'il suono'; ⇒ ? 'the pattern' : 'the sound';
<h2>${inst.seq ? 'Pattern' : 'Preset'}</h2> ⇒ <h2>${inst.seq ? 'Patterns' : 'Presets'}</h2>
<label>Banco</label><select class="bank" aria-label="Banco"> ⇒ <label>Bank</label><select class="bank" aria-label="Bank">
<label>Nome</label> ⇒ <label>Name</label>
aria-label="Nome"> ⇒ aria-label="Name">
title="Rimette il banco com'era prima dell'ultima scrittura">Annulla< ⇒ title="Puts the bank back as it was before the last write">Undo<
class="copy">Copia< ⇒ class="copy">Copy<
class="paste">Incolla< ⇒ class="paste">Paste<
class="empty">Svuota< ⇒ class="empty">Clear<
>Esporta il banco< ⇒ >Export the bank<
>Importa…< ⇒ >Import…<
title="Vanno in un banco vuoto: scegline uno qui sopra">Metti qui i 20 suoni pronti< ⇒ title="They go into an empty bank: choose one above">Put the 20 ready sounds here<
Un clic carica ${kind}. Trascinando un posto su un altro si scambiano; con Alt si copia. Ogni banco è un file della microSD ( ⇒ A click loads ${kind}. Drag a slot onto another to swap them, with Alt to copy. Every bank is a file on the microSD card (
' I suoni pronti usano i campioni GRANA … .WAV in SOUND_PAD/COMUNE; gli ultimi quattro il canale 1.' : ' Dei suoni pronti, da ARCHI a DUB sono da tastiera, con HOLD spento.' ⇒ ' The ready sounds use the GRANA … .WAV samples in SOUND_PAD/COMUNE; the last four use channel 1.' : ' Among the ready sounds, ARCHI to DUB are for a keyboard, with HOLD off.'
`Copiato il ${from + 1} sul ${n + 1}` ⇒ `Copied ${from + 1} onto ${n + 1}`
`Scambiati ${from + 1} e ${n + 1}` ⇒ `Swapped ${from + 1} and ${n + 1}`
`Salvato nel posto ${inst.sel + 1}: il file si scrive allo STOP` : `Salvato nel posto ${inst.sel + 1}` ⇒ `Saved in slot ${inst.sel + 1}: the file is written at STOP` : `Saved in slot ${inst.sel + 1}`
: 'Nel mixer manca la microSD', ⇒ : 'There is no microSD card in the mixer',
'Rimesso com\'era' ⇒ 'Put back as it was'
`Copiato ${nameIn(inst, w)}: scegli il posto, anche in un altro banco, e incolla` ⇒ `Copied ${nameIn(inst, w)}: choose a slot, in another bank too, and paste`
`Incollato nel posto ${ ⇒ `Pasted into slot ${
`Svuotato il posto ${ ⇒ `Cleared slot ${
'i 20 suoni pronti' ⇒ 'the 20 ready sounds'
`Nel banco ${inst.tableBank + 1}: ${what}` ⇒ `In bank ${inst.tableBank + 1}: ${what}`
'leggo…' ⇒ 'reading…'
'manca la microSD' ⇒ 'no microSD card'
count + ' pattern' : `${count} suon${count === 1 ? 'o' : 'i'}` : 'vuoto' ⇒ `${count} pattern${count === 1 ? '' : 's'}` : `${count} sound${count === 1 ? '' : 's'}` : 'empty'
'SENZA NOME' ⇒ 'NO NAME'
`Salva nel posto ${ ⇒ `Save in slot ${
? 'modificato' : ⇒ ? 'changed' :
<h2>Passi</h2> ⇒ <h2>Steps</h2>
id="stepTitle">Passo 1< ⇒ id="stepTitle">Step 1<
'Passo ' + (seq.step + 1) ⇒ 'Step ' + (seq.step + 1)
<h2>Generali < ⇒ <h2>Common <
<h2>Swing, arpeggio, CC < ⇒ <h2>Swing, arpeggio, CC <
AUX 1, seconda pagina ⇒ AUX 1, second page
<h2>Opzioni < ⇒ <h2>Options <
['Cromatica', ⇒ ['Chromatic',
['Maggiore', [0, 2, ⇒ ['Major', [0, 2,
['Minore', [0, 2, ⇒ ['Minor', [0, 2,
['Dorica', ⇒ ['Dorian',
['Frigia', ⇒ ['Phrygian',
['Lidia', ⇒ ['Lydian',
['Misolidia', ⇒ ['Mixolydian',
['Locria', ⇒ ['Locrian',
['Minore armonica', ⇒ ['Harmonic minor',
['Pentatonica maggiore', ⇒ ['Major pentatonic',
['Pentatonica minore', ⇒ ['Minor pentatonic',
['Toni interi', ⇒ ['Whole tone',
['Diminuita', ⇒ ['Diminished',
['Frigia dominante', ⇒ ['Phrygian dominant',
['Nota', [0]] ⇒ ['Note', [0]]
['Ottava', [ ⇒ ['Octave', [
['Quinta', [ ⇒ ['Fifth', [
['Maggiore', [0, 4 ⇒ ['Major', [0, 4
['Minore', [0, 3 ⇒ ['Minor', [0, 3
['Diminuito', ⇒ ['Diminished',
['Aumentato', ⇒ ['Augmented',
['Quarte', ⇒ ['Fourths',
['Quinte', ⇒ ['Fifths',
['Tristano', ⇒ ['Tristan',
['Mistico', ⇒ ['Mystic',
['Triade', ⇒ ['Triad',
['Settima', ⇒ ['Seventh',
['Nona', ⇒ ['Ninth',
1: 'modulazione', 2: 'fiato', ⇒ 1: 'modulation', 2: 'breath',
11: 'espressione', 64: 'pedale', 71: 'risonanza', 72: 'rilascio', 73: 'attacco', ⇒ 11: 'expression', 64: 'pedal', 71: 'resonance', 72: 'release', 73: 'attack',
75: 'decadimento', 91: 'riverbero', ⇒ 75: 'decay', 91: 'reverb',
name: 'Lunghezza', ⇒ name: 'Length',
' passo' : ' passi' ⇒ ' step' : ' steps'
name: 'Divisione', ⇒ name: 'Division',
: 'nessun clock' ⇒ : 'no clock'
name: 'Scala', ⇒ name: 'Scale',
name: 'Tonica', ⇒ name: 'Root',
name: 'Rivolti', choices: ['Fermi', ⇒ name: 'Inversions', choices: ['Fixed',
name: 'Durata', min: ⇒ name: 'Gate', min:
name: 'Trasposta', ⇒ name: 'Transpose',
? 'Dritto' : v ⇒ ? 'Straight' : v
choices: ['Spento', 'Su', 'Giù', 'Su e giù', 'A caso'] ⇒ choices: ['Off', 'Up', 'Down', 'Up and down', 'Random']
name: 'Velocità arp.', choices: ['Nel passo', ⇒ name: 'Arp rate', choices: ['In the step',
name: 'Passaggio CC', choices: ['A scatti', 'Morbido'] ⇒ name: 'CC movement', choices: ['Stepped', 'Smooth']
name: 'CC di ' + k ⇒ name: k + ' CC'
name: 'Uscita', choices: ['Interno', 'MIDI OUT', 'Tutti e due'] ⇒ name: 'Output', choices: ['Internal', 'MIDI OUT', 'Both']
name: 'Canale MIDI OUT', ⇒ name: 'MIDI OUT channel',
name: 'Clock', choices: ['Interno', 'Esterno'] ⇒ name: 'Clock', choices: ['Internal', 'External']
name: 'Invia clock', choices: ['No', 'Sì'] ⇒ name: 'Send clock', choices: ['No', 'Yes']
name: 'Note MIDI', choices: ['Al massimo 4', 'Tutte'] ⇒ name: 'MIDI notes', choices: ['4 at most', 'All']
name: 'Tempo', choices: ['Comune', 'Del pattern'] ⇒ name: 'Tempo', choices: ['Common', 'The pattern\'s']
choices: ['Dell\'effetto', 'Del sequencer'] ⇒ choices: ['The effect\'s', 'The sequencer\'s']
name: 'Segui i passi', choices: ['No', 'Sì'] ⇒ name: 'Follow steps', choices: ['No', 'Yes']
name: 'Mixer su MIDI OUT', choices: ['No', 'Sì'] ⇒ name: 'Mixer to MIDI OUT', choices: ['No', 'Yes']
name: 'Delay a tempo', choices: ['Spento', '1/16', '1/8 terzina', '1/8', '1/8 puntato', '1/4 terzina', '1/4', '1/4 puntato', '1/2', '1/32 terzina', '1/32', '1/16 terzina', '1 battuta'] ⇒ name: 'Delays in time', choices: ['Off', '1/16', '1/8 triplet', '1/8', '1/8 dotted', '1/4 triplet', '1/4', '1/4 dotted', '1/2', '1/32 triplet', '1/32', '1/16 triplet', '1 bar']
['Suona', 'Muto', 'Saltato'] ⇒ ['Plays', 'Muted', 'Skipped']
name: 'Nota', on: ⇒ name: 'Note', on:
name: 'Accordo', on: ⇒ name: 'Chord', on:
name: 'Durata', on: ⇒ name: 'Gate', on:
name: 'Probabilità', on: ⇒ name: 'Probability', on:
, di nuovo' ⇒ , again'
'Trascina in su o in giù per cambiare la nota.' ⇒ 'Drag up or down to change the note.'
'Trascina in su o in giù per cambiare accordo.' ⇒ 'Drag up or down to change the chord.'
title="Suona, muto, saltato" ⇒ title="Plays, muted, skipped"
'Clicca o disegna sulle barre' ⇒ 'Click or draw on the bars'
'; tasto destro: torna al valore generale (barra vuota).' ⇒ '; right button: back to the common value (empty bar).'
'; tasto destro: il passo non manda il CC.' ⇒ '; right button: the step sends no CC.'
'; tasto destro: torna al valore di partenza.' ⇒ '; right button: back to the starting value.'
' Il numero in alto accende, silenzia o salta il passo. Frecce e barra spaziatrice funzionano anche da tastiera.' ⇒ ' The number at the top plays, mutes or skips the step. The arrow keys and the space bar work too.'
'◀ Sposta', 'Tutto un passo prima' ⇒ '◀ Shift', 'Everything one step earlier'
'Sposta ▶', 'Tutto un passo dopo' ⇒ 'Shift ▶', 'Everything one step later'
'Raddoppia', 'Ripete i passi e raddoppia la lunghezza' ⇒ 'Double', 'Repeats the steps and doubles the length'
'Più di 64 passi non ci stanno' ⇒ 'There is room for 64 steps only'
'Svuota i passi', 'Tutti sulla nota di partenza, senza altro' ⇒ 'Clear the steps', 'All on the starting note, with nothing else'
'Annulla', 'Torna indietro di un gesto (Ctrl+Z)' ⇒ 'Undo', 'One gesture back (Ctrl+Z)'
{ name: 'Stato', ⇒ { name: 'State',
{ name: 'Nota', min ⇒ { name: 'Note', min
{ name: 'Accordo', choices ⇒ { name: 'Chord', choices
<label>Strumento del mixer < ⇒ <label>Instrument in the mixer <
<option value="0">spento</option> ⇒ <option value="0">off</option>
Sul mixer: LEVEL tenuto apre il sequencer, SUB MIX tenuto porta allo strumento. ⇒ On the mixer: hold LEVEL to open the sequencer, hold SUB MIX to go to the instrument.
'■ Ferma' : '▶ Avvia' ⇒ '■ Stop' : '▶ Start'
<h2>Tastiera</h2> ⇒ <h2>Keyboard</h2>
>Ottava −< ⇒ >Octave −<
>Ottava +< ⇒ >Octave +<
>Pedale< ⇒ >Pedal<
>Tutto spento< ⇒ >All off<
<label>Dinamica < ⇒ <label>Velocity <
'DO' + (n / 12 - 1) ⇒ 'C' + (n / 12 - 1)
`${inst.name} è spento` : !s.channel ? 'il canale MIDI è spento: scegline uno' : 'anche con i tasti del computer, da A in poi' ⇒ `${inst.name} is off` : !s.channel ? 'the MIDI channel is off: choose one' : 'also with the computer keys, from A on'
'Collega il mixer e premi Connetti.' : `Questo mixer non risponde per ${i.name}: serve il firmware Extended ${i.seq ? '1.7' : '1.29'} o più nuovo.` ⇒ 'Connect the mixer and press Connect.' : `This mixer does not answer for ${i.name}: firmware Extended ${i.seq ? '1.7' : '1.29'} or newer is needed.`
'non si legge con questo firmware' ⇒ 'cannot be read with this firmware'
'44,1 kHz' ⇒ '44.1 kHz'
'l6max-pad-per-scena.json' ⇒ 'l6max-pads-per-scene.json'
'Editor pronto. Premi Connetti (Chrome chiede il permesso per la SysEx).' ⇒ 'Editor ready. Press Connect (Chrome asks for permission to use SysEx).'
'''

# Come si chiamano sul mixer con il firmware italiano: appare tenendo il mouse sulla manopola.
MIXER = {
    'Voice 1': 'Voce 1', 'Voice 2': 'Voce 2', 'Voice 3': 'Voce 3', 'Voice 4': 'Voce 4', 'Shape': 'Forma', 'Filter': 'Filtro',
    'Distortion': 'Distorsione', 'Delay time': 'Tempo delay', 'Attack': 'Attacco', 'Release': 'Rilascio', 'Resonance': 'Risonanza',
    'Filter LFO': 'LFO filtro', 'MOD source': 'Sorgente MOD', 'Drift': 'Deriva', 'Width': 'Larghezza', 'Tune 1': 'Intona 1',
    'Tune 2': 'Intona 2', 'Tune 3': 'Intona 3', 'Tune 4': 'Intona 4', 'Rhythm': 'Ritmo', 'Chaos': 'Caos', 'Intervals': 'Intervalli',
    'Speed': 'Velocità', 'Blur': 'Sfocatura', 'Harmonics': 'Armonici', 'Formant': 'Formante', 'Breath': 'Respiro', 'Decay': 'Decadimento',
    'Timbre': 'Timbro', 'Dispersion': 'Dispersione', 'Rate': 'Velocità', 'Depth': 'Intensità', 'Destination': 'Destinazione',
    'Position': 'Posizione', 'Direction': 'Direzione', 'Size': 'Dimensione', 'Density': 'Densità', 'Engine': 'Motore', 'Window': 'Finestra',
    'Time': 'Tempo', 'Repeats': 'Ripetizioni', 'Tone': 'Tono', 'Wear': 'Usura', 'Saturation': 'Saturazione', 'Chorus': 'Coro',
    'Chorus rate': 'Velocità', 'Spin rate': 'Velocità', 'Damping': 'Smorzamento', 'Low cut': 'Taglio bassi', 'Modulation': 'Modulazione',
    'Echo tone': 'Tono eco', 'Echo > rev': 'Eco > riv', 'Direct chorus': 'Coro diretto', 'Mode': 'Modo',
    'Jump': 'Salto', 'Restart': 'Ripartenza', 'Start': 'Inizio',
}

LEFT = re.compile(r"\b(il|lo|gli|della|delle|dello|degli|nella|sulla|dalla|sono|questo|questa|scegli|premi|senza|quando|ogni|"
                  r"anche|solo|più|già|è|perché|finché|canale|strato|strati|banco|banchi|suono|suoni|scheda|spento|acceso|"
                  r"pagina|seconda|terza|passo|passi|accordo|accordi|durata|scala|collega|salva|copia|incolla|nome|voce|voci|motore|uscite|ingresso|posto|manca|nessun[oa]?)\b", re.I)


def main():
    text = SOURCE.read_text(encoding='utf-8')
    pairs = [line.split(' ⇒ ', 1) for line in PAIRS.strip('\n').split('\n')]
    # Le frasi si cercano nell'originale, tutte insieme: una traduzione non viene tradotta di nuovo.
    missing = [a for a, _ in pairs if a not in text]
    if missing:
        sys.exit('non trovate nell\'editor italiano:\n  ' + '\n  '.join(missing))
    table = dict(pairs)
    text = re.compile('|'.join(re.escape(a) for a in sorted(table, key=len, reverse=True))).sub(lambda m: table[m[0]], text)
    names = '{ ' + ', '.join(f"'{a}': '{b}'" for a, b in MIXER.items()) + ' }'
    text = text.replace("\nfunction makeKnob(o) {", f"\n// What the mixer calls them with the Italian firmware.\nconst ON_MIXER = {names};\n"
                        "const onMixer = (el, n) => { el.title = ON_MIXER[n] ? 'With the Italian firmware: ' + ON_MIXER[n] : ''; };\nfunction makeKnob(o) {", 1)
    text = text.replace("el.setAttribute('aria-label', n); } };", "el.setAttribute('aria-label', n); onMixer(el, n); } };", 1)
    text = text.replace("  const sel = $('select', el);\n  el.value = null;", "  onMixer(el, o.name);\n  const sel = $('select', el);\n  el.value = null;", 1)
    assert text.count('onMixer(') == 2 and 'const onMixer' in text
    OUT.write_text(text, encoding='utf-8')
    for n, line in enumerate(text.split('\n'), 1):
        code = re.sub(r'//.*|/\*.*?\*/|^\s*(\*|/\*).*', '', line)
        if 'READY_BANKS = {' in line or 'ON_MIXER = {' in line:
            continue
        for word in LEFT.findall(code):
            print(f'riga {n}, "{word}": {code.strip()[:150]}')
    print(f'{OUT.relative_to(ROOT)}: {len(pairs)} frasi')


main()
