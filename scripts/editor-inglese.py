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
per firmware Extended 1.5 (il mixer mostra 1.33; base Zoom 1.10); va anche con 1.3 e 1.4 ⇒ for firmware Extended 1.5 (the mixer shows 1.33; based on Zoom 1.10); also works with 1.3 and 1.4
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
<h2>Sound pad</h2> ⇒ <h2>Sound pads</h2>
I file vengono dalle cartelle <b>SOUND_PAD/COMUNE</b> e <b>PAD1…PAD4</b> della microSD: con Extended sono un elenco solo per tutti i pad. Servono WAV a <b class="wavRate">48 kHz</b>, come il mixer. ⇒ The files come from the folders <b>SOUND_PAD/COMUNE</b> and <b>PAD1…PAD4</b> of the microSD card: with Extended they are one list for all the pads. They must be WAV files at <b class="wavRate">48 kHz</b>, like the mixer.
<th>File</th><th>Modo</th><th>Livello</th><th>Nota MIDI</th><th>Sync clock</th> ⇒ <th>File</th><th>Mode</th><th>Level</th><th>MIDI note</th><th>Clock sync</th>
>Rileggi i file della SD< ⇒ >Read the card's files again<
<h2>Pad diversi per ogni scena</h2> ⇒ <h2>Different pads for every scene</h2>
<b>Dal firmware Extended 0.3 i pad per scena li fa il mixer da solo</b>: salvi la scena tenendo premuto SCENE e i pad la seguono. Con la 0.4 il fade dei pad e il modo Pausa si regolano dal menu del mixer (Sound Pad); dalla 0.6 fade e mandata EFX anche per singolo pad (dalla 0.9 Sound Pad → Pad EFX e fade, con gli encoder), salvati con la scena; un pad in Pausa resta in Pausa anche se qui gli cambi modo, finché non scegli un altro Play Mode dal mixer. ⇒ <b>From firmware Extended 0.3 the mixer does pads per scene by itself</b>: hold SCENE to save the scene and the pads follow it. From 0.4 the pads' fades and the Pausa mode are set in the mixer's menu (Sound Pad); from 0.6 fades and EFX send are per pad too (from 0.9 Sound Pad → Pad EFX e fade, with the encoders) and saved with the scene. A pad in Pausa stays in Pausa even if you change its mode here, until you choose another Play Mode on the mixer.
Questa scheda serve solo con il firmware di serie: sceglie i campioni per ogni scena e li riassegna quando cambi scena dall'editor. ⇒ This tab is only useful with the stock firmware: it chooses the samples for every scene and assigns them again when you change scene from the editor.
<th>Scena</th> ⇒ <th>Scene</th>
Riassegna i pad al cambio scena (solo firmware di serie) ⇒ Assign the pads again when the scene changes (stock firmware only)
Segui i cambi scena fatti sul mixer ⇒ Follow scene changes made on the mixer
>Esporta (.json)< ⇒ >Export (.json)<
style="cursor:pointer">Importa <input ⇒ style="cursor:pointer">Import <input
<h2>Parametri degli effetti di serie</h2> ⇒ <h2>Parameters of the stock effects</h2>
Due parametri per effetto, come nell'editor Zoom. Con il firmware Extended, <b>Room</b> e <b>Spring</b> sono sostituiti da due banchi (Room: TIMELAG, CORALE, Room originale; Spring: SCIA, ORBITAL, CORO DELAY, Spring originale), scelti da Menu → Mixer e salvati con la scena: i loro parametri si regolano dal mixer (sotto). ⇒ Two parameters per effect, as in the Zoom editor. With the Extended firmware <b>Room</b> and <b>Spring</b> are replaced by two banks (Room: TIMELAG, CORALE, original Room; Spring: SCIA, ORBITAL, CORO DELAY, original Spring), chosen in Menu → Mixer and saved with the scene: their parameters are set on the mixer (below). The names are the ones the mixer shows, in Italian.
<h2>TIMELAG (slot Room)</h2> ⇒ <h2>TIMELAG (Room slot)</h2>
Seleziona Room, premi <b>TAP</b>: gli 8 encoder dei canali diventano i parametri. TAP di nuovo per uscire. ⇒ Select Room and press <b>TAP</b>: the 8 channel encoders become the parameters. TAP again to leave.
<td>0–100 % (100 = il loop non si spegne)</td> ⇒ <td>repeats, 0–100 % (100 = the loop never dies)</td>
<tr><td>1</td><td>TEMPO</td><td>20–3400 ms</td></tr> ⇒ <tr><td>1</td><td>TEMPO</td><td>time, 20–3400 ms</td></tr>
<tr><td>3</td><td>TONO</td><td>scuro → brillante</td></tr> ⇒ <tr><td>3</td><td>TONO</td><td>tone, dark → bright</td></tr>
<td>wow, flutter, fruscio</td> ⇒ <td>wear: wow, flutter, hiss</td>
<td>spinta sul nastro</td> ⇒ <td>how hard the tape is driven</td>
<tr><td>6</td><td>STEREO</td><td>DRITTO / PING-PONG</td></tr> ⇒ <tr><td>6</td><td>STEREO</td><td>DRITTO (straight) / PING-PONG</td></tr>
<td>loop destro più corto (0–50 %)</td> ⇒ <td>width: shorter right loop (0–50 %)</td>
<td>LIBERO / BLOCCATO</td> ⇒ <td>LIBERO (free) / BLOCCATO (held)</td>
<h2>SCIA (Banco Spring)</h2> ⇒ <h2>SCIA (Spring bank)</h2>
Delay che entra nel riverbero. Menu → Mixer → Effetto Spring → SCIA, poi seleziona Spring e premi <b>TAP</b>. ⇒ A delay that runs into a reverb. Menu → Mixer → Effetto Spring → SCIA, then select Spring and press <b>TAP</b>.
<td>TEMPO</td><td>20–2000 ms</td> ⇒ <td>TEMPO</td><td>time, 20–2000 ms</td>
<tr><td>2</td><td>RIPETIZIONI</td><td>0–100 %</td></tr> ⇒ <tr><td>2</td><td>RIPETIZIONI</td><td>repeats, 0–100 %</td></tr>
<td>TONO ECO</td><td>scuro → brillante</td> ⇒ <td>TONO ECO</td><td>echo tone, dark → bright</td>
<tr><td>4</td><td>DECADIMENTO</td><td>coda del riverbero</td></tr> ⇒ <tr><td>4</td><td>DECADIMENTO</td><td>decay of the reverb</td></tr>
<tr><td>5</td><td>SMORZAMENTO</td><td>brillante → scuro</td></tr> ⇒ <tr><td>5</td><td>SMORZAMENTO</td><td>damping, bright → dark</td></tr>
<tr><td>6</td><td>DIMENSIONE</td><td>50–150 %</td></tr> ⇒ <tr><td>6</td><td>DIMENSIONE</td><td>size, 50–150 %</td></tr>
<td>MODULAZIONE</td><td>0–100 %</td> ⇒ <td>MODULAZIONE</td><td>modulation, 0–100 %</td>
<td>0 = solo delay, metà = echi nel riverbero, 100 = solo riverbero</td> ⇒ <td>0 = delay only, half = echoes into the reverb, 100 = reverb only</td>
<h2>ORBITAL (Banco Spring)</h2> ⇒ <h2>ORBITAL (Spring bank)</h2>
SUPERORBITAL di Mario Texture. Menu → Mixer → Effetto Spring → ORBITAL, poi seleziona Spring e premi <b>TAP</b>. MIX fisso al 100%, Q fisso a 650. ⇒ SUPERORBITAL by Mario Texture. Menu → Mixer → Effetto Spring → ORBITAL, then select Spring and press <b>TAP</b>. MIX is fixed at 100%, Q at 650.
<td>0,012–32 Hz (ROTARY: sotto il 50% lento, sopra veloce)</td> ⇒ <td>speed, 0.012–32 Hz (ROTARY: slow below 50%, fast above)</td>
<td>ampiezza stereo</td> ⇒ <td>stereo width</td>
<td>guadagno di bande e campane (modi X: risonanza)</td> ⇒ <td>gain of bands and bells (X modes: resonance)</td>
<td>ampiezza del movimento (modi X: escursione dello sweep)</td> ⇒ <td>amount of movement (X modes: sweep range)</td>
<td>respiro delle bande, Doppler; XPHASER: stadi 4–16</td> ⇒ <td>breathing of the bands, Doppler; XPHASER: 4–16 stages</td>
<td>escursione delle campane (modi X: centro o ritardo)</td> ⇒ <td>range of the bells (X modes: centre or delay)</td>
<td>quantità delle campane EQ</td> ⇒ <td>amount of the EQ bells</td>
<h2>CORO DELAY (Banco Spring)</h2> ⇒ <h2>CORO DELAY (Spring bank)</h2>
Chorus tipo Roland/Boss davanti a un delay digitale. Menu → Mixer → Effetto Spring → CORO DELAY, poi seleziona Spring e premi <b>TAP</b>. ⇒ Roland/Boss-style chorus in front of a digital delay. Menu → Mixer → Effetto Spring → CORO DELAY, then select Spring and press <b>TAP</b>.
<tr><td>1</td><td>CORO</td><td>0–100 %</td></tr> ⇒ <tr><td>1</td><td>CORO</td><td>chorus, 0–100 %</td></tr>
<td>coro, 0,1–3 Hz</td> ⇒ <td>chorus speed, 0.1–3 Hz</td>
<td>20–3000 ms</td> ⇒ <td>time, 20–3000 ms</td>
<tr><td>4</td><td>RIPETIZIONI</td><td>0–100 %</td></tr> ⇒ <tr><td>4</td><td>RIPETIZIONI</td><td>repeats, 0–100 %</td></tr>
<tr><td>5</td><td>TONO</td><td>scuro → brillante</td></tr> ⇒ <tr><td>5</td><td>TONO</td><td>tone, dark → bright</td></tr>
<td>delle ripetizioni</td> ⇒ <td>low cut on the repeats</td>
<tr><td>7</td><td>STEREO</td><td>DRITTO / PING-PONG</td></tr> ⇒ <tr><td>7</td><td>STEREO</td><td>DRITTO (straight) / PING-PONG</td></tr>
<td>0 = solo echi</td> ⇒ <td>direct chorus, 0 = echoes only</td>
<h2>CORALE (Banco Room)</h2> ⇒ <h2>CORALE (Room bank)</h2>
Chorus leggero, poi riverbero. Menu → Mixer → Effetto Room → CORALE, poi seleziona Room e premi <b>TAP</b>. ⇒ A light chorus, then a reverb. Menu → Mixer → Effetto Room → CORALE, then select Room and press <b>TAP</b>.
<td>0 = riverbero puro</td> ⇒ <td>chorus, 0 = reverb only</td>
<tr><td>3</td><td>DECADIMENTO</td><td>coda del riverbero</td></tr> ⇒ <tr><td>3</td><td>DECADIMENTO</td><td>decay of the reverb</td></tr>
<tr><td>4</td><td>SMORZAMENTO</td><td>brillante → scuro</td></tr> ⇒ <tr><td>4</td><td>SMORZAMENTO</td><td>damping, bright → dark</td></tr>
<tr><td>5</td><td>DIMENSIONE</td><td>50–150 %</td></tr> ⇒ <tr><td>5</td><td>DIMENSIONE</td><td>size, 50–150 %</td></tr>
<td>prima del riverbero</td> ⇒ <td>low cut before the reverb</td>
<td>della coda</td> ⇒ <td>modulation of the tail</td>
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
>Canali 7 e 8, uno strato per lato< ⇒ >Channels 7 and 8, a layer per side<
>MASTER e SUB, uno strato per lato< ⇒ >MASTER and SUB, a layer per side<
title="Un tocco accende o spegne lo strato, tenendo premuto congela o registra">Pad = strati< ⇒ title="A tap turns the layer on or off, holding freezes or records">Pads = layers<
Livello d'ingresso <select ⇒ Input level <select
`Spegni ${inst.name}` : `Accendi ${inst.name}` ⇒ `Turn ${inst.name} off` : `Turn ${inst.name} on`
'tolto il delay' : 'metà grani', 'due voci', 'in pausa: processore pieno' ⇒ 'delay removed' : 'half the grains', 'two voices', 'paused: processor full'
`processore: ${inst.name} ⇒ `processor: ${inst.name}
· tutto <b> ⇒ · all <b>
· massimo ${ ⇒ · peak ${
<h2>Preset</h2> ⇒ <h2>Presets</h2>
<label>Banco</label><select class="bank" aria-label="Banco"> ⇒ <label>Bank</label><select class="bank" aria-label="Bank">
<label>Nome</label> ⇒ <label>Name</label>
aria-label="Nome del suono" ⇒ aria-label="Name of the sound"
title="Rimette il banco com'era prima dell'ultima scrittura">Annulla< ⇒ title="Puts the bank back as it was before the last write">Undo<
class="copy">Copia< ⇒ class="copy">Copy<
class="paste">Incolla< ⇒ class="paste">Paste<
class="empty">Svuota< ⇒ class="empty">Clear<
>Esporta il banco< ⇒ >Export the bank<
>Importa…< ⇒ >Import…<
title="Vanno in un banco vuoto: scegline uno qui sopra">Metti qui i 20 suoni pronti< ⇒ title="They go into an empty bank: choose one above">Put the 20 ready sounds here<
Un clic carica il suono. Trascinando un posto su un altro si scambiano; con Alt si copia. Ogni banco è un file della microSD ( ⇒ A click loads the sound. Drag a slot onto another to swap them, with Alt to copy. Every bank is a file on the microSD card (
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
`${count} suon${count === 1 ? 'o' : 'i'}` : 'vuoto' ⇒ `${count} sound${count === 1 ? '' : 's'}` : 'empty'
'SENZA NOME' ⇒ 'NO NAME'
`Salva nel posto ${ ⇒ `Save in slot ${
? 'modificato' : ⇒ ? 'changed' :
<h2>Tastiera</h2> ⇒ <h2>Keyboard</h2>
>Ottava −< ⇒ >Octave −<
>Ottava +< ⇒ >Octave +<
>Pedale< ⇒ >Pedal<
>Tutto spento< ⇒ >All off<
<label>Dinamica < ⇒ <label>Velocity <
'DO' + (n / 12 - 1) ⇒ 'C' + (n / 12 - 1)
`${inst.name} è spento` : !s.channel ? 'il canale MIDI è spento: scegline uno' : 'anche con i tasti del computer, da A in poi' ⇒ `${inst.name} is off` : !s.channel ? 'the MIDI channel is off: choose one' : 'also with the computer keys, from A on'
'Collega il mixer e premi Connetti.' : `Questo mixer non risponde per ${i.name}: serve il firmware Extended 1.29 o più nuovo.` ⇒ 'Connect the mixer and press Connect.' : `This mixer does not answer for ${i.name}: firmware Extended 1.29 or newer is needed.`
'non si legge con questo firmware' ⇒ 'cannot be read with this firmware'
'44,1 kHz' ⇒ '44.1 kHz'
'l6max-pad-per-scena.json' ⇒ 'l6max-pads-per-scene.json'
'Editor pronto. Premi Connetti (Chrome chiede il permesso per la SysEx).' ⇒ 'Editor ready. Press Connect (Chrome asks for permission to use SysEx).'
'''

# Come si chiamano sul mixer, che resta in italiano: appare tenendo il mouse sulla manopola.
MIXER = {
    'Voice 1': 'Voce 1', 'Voice 2': 'Voce 2', 'Voice 3': 'Voce 3', 'Voice 4': 'Voce 4', 'Shape': 'Forma', 'Filter': 'Filtro',
    'Distortion': 'Distorsione', 'Delay time': 'Tempo delay', 'Attack': 'Attacco', 'Release': 'Rilascio', 'Resonance': 'Risonanza',
    'Filter LFO': 'LFO filtro', 'MOD source': 'Sorgente MOD', 'Drift': 'Deriva', 'Width': 'Larghezza', 'Tune 1': 'Intona 1',
    'Tune 2': 'Intona 2', 'Tune 3': 'Intona 3', 'Tune 4': 'Intona 4', 'Rhythm': 'Ritmo', 'Chaos': 'Caos', 'Intervals': 'Intervalli',
    'Speed': 'Velocità', 'Blur': 'Sfocatura', 'Harmonics': 'Armonici', 'Formant': 'Formante', 'Breath': 'Respiro', 'Decay': 'Decadimento',
    'Timbre': 'Timbro', 'Dispersion': 'Dispersione', 'Rate': 'Velocità', 'Depth': 'Intensità', 'Destination': 'Destinazione',
    'Position': 'Posizione', 'Direction': 'Direzione', 'Size': 'Dimensione', 'Density': 'Densità', 'Engine': 'Motore', 'Window': 'Finestra',
    'Jump': 'Salto', 'Restart': 'Ripartenza', 'Start': 'Inizio',
}

LEFT = re.compile(r"\b(il|lo|gli|della|delle|dello|degli|nella|sulla|dalla|sono|questo|questa|scegli|premi|senza|quando|ogni|"
                  r"anche|solo|più|già|è|perché|finché|canale|strato|strati|banco|banchi|suono|suoni|scheda|spento|acceso|"
                  r"collega|salva|copia|incolla|nome|voce|voci|motore|uscite|ingresso|posto|manca|nessun[oa]?)\b", re.I)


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
    text = text.replace("\nfunction makeKnob(o) {", f"\n// What the mixer's display, which is in Italian, calls them.\nconst ON_MIXER = {names};\n"
                        "const onMixer = (el, n) => { el.title = ON_MIXER[n] ? 'On the mixer: ' + ON_MIXER[n] : ''; };\nfunction makeKnob(o) {", 1)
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
