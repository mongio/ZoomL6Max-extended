#!/usr/bin/env python3
"""I testi del firmware in inglese: cambia quelli italiani nella copia delle patch dentro il toolkit.

    scripts/firmware-inglese.py .toolkit      (lo chiama build.sh con LINGUA=en)

Ogni testo che il display può mostrare sta qui sotto, con la traduzione o fra quelli che restano uguali.
Uno nuovo che manca ferma la costruzione. Restano come sono i nomi dei file e delle cartelle sulla microSD e i nomi
dei suoni e dei pattern di fabbrica: una scheda passa da una lingua all'altra senza cambiare niente.
"""
import re
import sys
from pathlib import Path

# Per tutti i file.
WORDS = r'''
Acceso ⇒ On
Spento ⇒ Off
ACCESO ⇒ ON
SPENTO ⇒ OFF
SI ⇒ YES
TUTTI ⇒ ALL
Tutti ⇒ All
Mixer da MIDI IN ⇒ Mixer by MIDI IN
Modo AUX ⇒ AUX mode
AUX stereo ⇒ Stereo AUX
AUX mono ⇒ Mono AUX
Effetto Room ⇒ Room effect
Effetto Spring ⇒ Spring effect
Room originale ⇒ Original Room
Spring originale ⇒ Original Spring
PAGINA ⇒ PAGE
CHIUSA ⇒ CLOSED
EFFETTO ⇒ EFFECT
EFFETTO ROOM ⇒ ROOM EFFECT
EFFETTO SPRING ⇒ SPRING EFFECT
COMPRESSORE ⇒ COMPRESSOR
IN PAUSA ⇒ PAUSED
RIPARTE ⇒ RESUMES
Pad per scena ⇒ Pads per scene
Pad al cambio ⇒ Pads on change
Ferma ⇒ Stop
Sfuma ⇒ Fade
Sfuma e riparti ⇒ Fade, restart
Pad EFX e fade ⇒ Pad EFX, fade
Pad insieme ⇒ Pads together
Normale ⇒ Normal
Uno alla volta ⇒ One at a time
Pausa ⇒ Pause
FADE DI ⇒ FADE OF
PAD INSIEME ⇒ PADS TOGETHER
UNO ALLA V. ⇒ ONE AT A T.
NORMALE ⇒ NORMAL
EFX E FADE ⇒ EFX AND FADE
NON COPIATI ⇒ NOT COPIED
FILE ASSENTE ⇒ FILE MISSING
IN CERCHIO ⇒ CIRCLE
OPPOSTI ⇒ OPPOSITE
IN FILA ⇒ IN A ROW
UNITI ⇒ TOGETHER
SENO ⇒ SINE
TRIANGOLO ⇒ TRIANGLE
RAMPA SU ⇒ RAMP UP
RAMPA GIU ⇒ RAMP DOWN
QUADRA ⇒ SQUARE
CASUALE ⇒ RANDOM
1 BATT. ⇒ 1 BAR
2 BATT. ⇒ 2 BARS
4 BATT. ⇒ 4 BARS
8 BATT. ⇒ 8 BARS
L1 DESTINAZIONE ⇒ L1 DESTINATION
L1 CANALE ⇒ L1 CHANNEL
L1 FORMA ⇒ L1 SHAPE
L1 VELOCITA ⇒ L1 RATE
L1 PROFONDITA ⇒ L1 DEPTH
L2 DESTINAZIONE ⇒ L2 DESTINATION
L2 CANALE ⇒ L2 CHANNEL
L2 FORMA ⇒ L2 SHAPE
L2 VELOCITA ⇒ L2 RATE
L2 PROFONDITA ⇒ L2 DEPTH
L1 STRATI ⇒ L1 LAYERS
L2 STRATI ⇒ L2 LAYERS
LIVELLO ⇒ LEVEL
ESA ⇒ HEX
SOLO EFFETTI NUOVI ⇒ NEW EFFECTS ONLY
ALTRO EFFETTO ⇒ OTHER EFFECT
ACCENDI GRANA ⇒ TURN GRANA ON
USCITE DI GRANA ⇒ GRANA OUTPUTS
METTI SUB-MIX ⇒ SET SUB-MIX
SOLO PAN O LIVELLO ⇒ PAN OR LEVEL ONLY
ALZA MID ⇒ RAISE MID
1/16 TERZ. ⇒ 1/16 TRIPL.
1/8 TERZ. ⇒ 1/8 TRIPL.
1/4 TERZ. ⇒ 1/4 TRIPL.
1/8 PUNT. ⇒ 1/8 DOT.
1/4 PUNT. ⇒ 1/4 DOT.
1 BATTUTA ⇒ 1 BAR
1/32 terzina ⇒ 1/32 triplet
1/16 terzina ⇒ 1/16 triplet
1 battuta ⇒ 1 bar
FILTRO SPENTO ⇒ FILTER OFF
FILTRO  ⇒ FILTER 
CHIUSO ⇒ CLOSED
APERTO ⇒ OPEN
USA I MUTE ⇒ USE MUTES
Filtro ⇒ Filter
Leggera ⇒ Light
Media ⇒ Medium
Forte ⇒ Strong
Risonanza ⇒ Resonance
Corsa ⇒ Travel
Rapida ⇒ Quick
Scattante ⇒ Snappy
SERVE AUX STEREO ⇒ NEEDS STEREO AUX
ALZA AUX 1 ⇒ RAISE AUX 1
ALZA SUB-MIX ⇒ RAISE SUB-MIX
CO CORO ⇒ CO CHORUS
CO VELOCITA ⇒ CO RATE
CO DECADIMENTO ⇒ CO DECAY
CO SMORZAMENTO ⇒ CO DAMPING
CO DIMENSIONE ⇒ CO SIZE
CO TAGLIO BASSI ⇒ CO LOW CUT
CO MODULAZIONE ⇒ CO MODULATION
CD CORO ⇒ CD CHORUS
CD VELOCITA ⇒ CD RATE
CD TEMPO ⇒ CD TIME
CD RIPETIZIONI ⇒ CD REPEATS
CD TONO ⇒ CD TONE
CD TAGLIO BASSI ⇒ CD LOW CUT
CD CORO DIRETTO ⇒ CD DRY CHORUS
DRITTO ⇒ STRAIGHT
OR MODO ⇒ OR MODE
OR VELOCITA ⇒ OR RATE
SC TEMPO ⇒ SC TIME
SC RIPETIZIONI ⇒ SC REPEATS
SC TONO ECO ⇒ SC ECHO TONE
SC DECADIMENTO ⇒ SC DECAY
SC SMORZAMENTO ⇒ SC DAMPING
SC DIMENSIONE ⇒ SC SIZE
SC MODULAZIONE ⇒ SC MODULATION
SC ECO > RIV ⇒ SC ECHO > REV
TL TEMPO ⇒ TL TIME
TL RIPETIZIONI ⇒ TL REPEATS
TL TONO ⇒ TL TONE
TL USURA ⇒ TL WEAR
TL SATURAZIONE ⇒ TL SATURATION
TL LARGHEZZA ⇒ TL WIDTH
BLOCCATO ⇒ LOCKED
LIBERO ⇒ FREE
PRESA  ⇒ TAKE 
PRESA PERSA ⇒ TAKE LOST
NON LETTO ⇒ NOT READ
SALVATO  ⇒ SAVED 
SALVATO ⇒ SAVED
NON SALVATO ⇒ NOT SAVED
ERRORE SD ⇒ SD ERROR
MANCA LA SD ⇒ NO SD CARD
CONGELATO ⇒ FROZEN
DAL VIVO ⇒ LIVE
STRATI 1/3 ⇒ LAYERS 1/3
INIZIO 3/3 ⇒ START 3/3
GRANI 1/2 ⇒ GRAINS 1/2
MOTORE 2/2 ⇒ ENGINE 2/2
FORMA 1/2 ⇒ SHAPE 1/2
USCITE ⇒ OUTPUTS
STRATI ⇒ LAYERS
PITCH E PAN ⇒ PITCH, PAN
INIZIO, AREA ⇒ START, AREA
GRANI ⇒ GRAINS
MOTORE ⇒ ENGINE
FORMA ⇒ SHAPE
LFO 1 E 2 ⇒ LFOS
USCITE, CPU ⇒ OUTPUTS, CPU
STRATO  ⇒ LAYER 
VIVO CAN  ⇒ LIVE CH 
NESSUNO ⇒ NONE
NON E' VIVO ⇒ NOT LIVE
CONGELA  ⇒ FREEZE 
PRENDI  ⇒ RECORD 
SALVA  ⇒ SAVE 
CONGELA TUTTI ⇒ FREEZE ALL
INGRESSO  ⇒ INPUT 
CANALE  ⇒ CHANNEL 
SEZIONE ⇒ SECTION
FILE CORTO ⇒ SHORT FILE
SEZIONE DA ⇒ SECTION FROM
SALVO PRESA ⇒ SAVING TAKE
ALLO STOP ⇒ AT STOP
NIENTE PRESA ⇒ NO TAKE
CONGELATI ⇒ FROZEN
VIVI ⇒ LIVE
PRENDO  ⇒ TAKING 
STEREO SU 8 ⇒ STEREO ON 8
NORMALI ⇒ NORMAL
LIVELLO INGR. ⇒ INPUT LEVEL
 SUONI ⇒  SOUNDS
1 SUONO ⇒ 1 SOUND
CARICO  ⇒ LOADING 
POSIZIONE ⇒ POSITION
DIREZIONE ⇒ DIRECTION
DIMENSIONE ⇒ SIZE
DENSITA' ⇒ DENSITY
FINESTRA ⇒ WINDOW
ATTACCO ⇒ ATTACK
RILASCIO ⇒ RELEASE
FILTRO ⇒ FILTER
RISONANZA ⇒ RESONANCE
SALTO ⇒ JUMP
RIPARTENZA ⇒ RESTART
LFO 1 FORMA ⇒ LFO 1 SHAPE
LFO 1 VELOCITA' ⇒ LFO 1 RATE
LFO 1 INTENS. ⇒ LFO 1 DEPTH
LFO 1 VERSO ⇒ LFO 1 TO
LFO 2 FORMA ⇒ LFO 2 SHAPE
LFO 2 VELOCITA' ⇒ LFO 2 RATE
LFO 2 INTENS. ⇒ LFO 2 DEPTH
LFO 2 VERSO ⇒ LFO 2 TO
INIZIO 1 ⇒ START 1
INIZIO 2 ⇒ START 2
INIZIO 3 ⇒ START 3
INIZIO 4 ⇒ START 4
AVANTI ⇒ FORWARD
INDIETRO ⇒ BACKWARD
ALTERNATO ⇒ BOTH WAYS
A CASO ⇒ RANDOM
CLASSICO ⇒ CLASSIC
STIRAMENTO ⇒ STRETCH
FORMANTI ⇒ FORMANTS
RISONATORE ⇒ RESONATOR
RITMO ⇒ RHYTHM
CAOS ⇒ CHAOS
INTERVALLI ⇒ INTERVALS
VELOCITA' ⇒ SPEED
SFOCATURA ⇒ BLUR
ARMONICI ⇒ HARMONICS
DERIVA ⇒ DRIFT
FORMANTE ⇒ FORMANT
LARGHEZZA ⇒ WIDTH
RESPIRO ⇒ BREATH
DECADIMENTO ⇒ DECAY
TIMBRO ⇒ TIMBRE
DISPERSIONE ⇒ DISPERSION
OTT.  ⇒ OCT. 
QUINTE  ⇒ FIFTHS 
SCALA  ⇒ SCALE 
MORBIDA ⇒ SOFT
PIATTA ⇒ FLAT
INVERSA ⇒ INVERSE
SINUSOIDE ⇒ SINE
DENTE SU ⇒ SAW UP
DENTE GIU' ⇒ SAW DOWN
A GRADINI ⇒ STEPS
STRATI 1-2 ⇒ LAYERS 1-2
GIRO STRATI ⇒ LAYER ROUND
MOTORE 1 ⇒ ENGINE 1
MOTORE 2 ⇒ ENGINE 2
MOTORE 3 ⇒ ENGINE 3
MOTORE 4 ⇒ ENGINE 4
VEL. LFO 1 ⇒ LFO 1 RATE
INT. LFO 1 ⇒ LFO 1 DEPTH
APERTO ⇒ OPEN
CENTRO ⇒ CENTRE
NESSUN SUONO ⇒ NO SOUND
NOME ⇒ NAME
CANALE MIDI ⇒ MIDI CHANNEL
COMPAGNA ⇒ PARTNER
ALTRA COPPIA ⇒ OTHER PAIR
TUTTE ⇒ ALL
VOCE 1 ⇒ VOICE 1
VOCE 2 ⇒ VOICE 2
VOCE 3 ⇒ VOICE 3
VOCE 4 ⇒ VOICE 4
DISTORSIONE ⇒ DISTORTION
TEMPO DELAY ⇒ DELAY TIME
LFO FILTRO ⇒ FILTER LFO
SORGENTE MOD ⇒ MOD SOURCE
VOCI ⇒ VOICES
TEMPO SPAZIO ⇒ TIME, SPACE
INTONA  ⇒ TUNE 
Canale MIDI ⇒ MIDI channel
Processore ⇒ Processor
Uscite, MIDI ⇒ Outputs, MIDI
Uscite ⇒ Outputs
Stereo su 8 ⇒ Stereo on 8
Pad ⇒ Pads
Normali ⇒ Normal
Strati ⇒ Layers
 IN PAUSA ⇒  PAUSED
CPU PIENA ⇒ CPU FULL
N.D. ⇒ N/A
PROCESSORE ⇒ PROCESSOR
MASSIMO ⇒ PEAK
AZZERATO ⇒ RESET
AZZERA MASSIMO ⇒ RESET PEAK
A DESTRA ⇒ TURN RIGHT
SUONO  ⇒ SOUND 
BANCO  ⇒ BANK 
- VUOTO - ⇒ - EMPTY -
VUOTO ⇒ EMPTY
GIRA A DESTRA ⇒ TURN RIGHT
ANCORA... ⇒ MORE...
CARICA  ⇒ LOAD 
SALVA SU  ⇒ SAVE TO 
SVUOTA  ⇒ CLEAR 
CARICATO ⇒ LOADED
SALVO ⇒ SAVING
PASSI  ⇒ STEPS 
PASSO  ⇒ STEP 
 PASSO ⇒  STEP
 PASSI ⇒  STEPS
MODULAZIONE ⇒ MODULATION
FIATO ⇒ BREATH
ESPRESSIONE ⇒ EXPRESSION
PEDALE ⇒ PEDAL
RIVERBERO ⇒ REVERB
NOTE ⇒ NOTES
ACCORDI ⇒ CHORDS
DURATA ⇒ GATE
PROBABILITA' ⇒ PROBABILITY
GENERALI ⇒ COMMON
ARP E CC ⇒ ARP, CC
SUONA ⇒ PLAYS
MUTO ⇒ MUTED
SALTATO ⇒ SKIPPED
LUNGHEZZA ⇒ LENGTH
DIVISIONE ⇒ DIVISION
SCALA ⇒ SCALE
TONICA ⇒ ROOT
RIVOLTI ⇒ INVERSIONS
TRASPOSTA ⇒ TRANSPOSE
VELOCITA' ARP ⇒ ARP RATE
USCITA ⇒ OUTPUT
CANALE MIDI OUT ⇒ MIDI OUT CH
INVIA CLOCK ⇒ SEND CLOCK
NOTE MIDI ⇒ MIDI NOTES
FERMI ⇒ FIXED
SU ⇒ UP
GIU' ⇒ DOWN
SU E GIU' ⇒ UP AND DOWN
A SCATTI ⇒ STEPPED
MORBIDI ⇒ SMOOTH
INTERNO ⇒ INTERNAL
ESTERNO ⇒ EXTERNAL
TUTTI E DUE ⇒ BOTH
 PATTERN ⇒  PATTERNS
NEL PASSO ⇒ IN THE STEP
COMUNE ⇒ COMMON
DEL PATTERN ⇒ PATTERN'S
SEGUI I PASSI ⇒ FOLLOW STEPS
MIXER SU MIDI ⇒ MIXER TO MIDI
DELAY A TEMPO ⇒ DELAYS IN TIME
1/8 PUNTATO ⇒ 1/8 DOTTED
1/4 PUNTATO ⇒ 1/4 DOTTED
Apri ⇒ Open
Comune ⇒ Common
Del pattern ⇒ Pattern's
Delay a tempo ⇒ Delays in time
1/8 terzina ⇒ 1/8 triplet
1/8 puntato ⇒ 1/8 dotted
1/4 terzina ⇒ 1/4 triplet
1/4 puntato ⇒ 1/4 dotted
Segui i passi ⇒ Follow steps
Mixer su MIDI OUT ⇒ Mixer to MIDI OUT
Si ⇒ Yes
Uscita ⇒ Output
Interno ⇒ Internal
Esterno ⇒ External
Tutti e due ⇒ Both
Invia clock ⇒ Send clock
Note MIDI ⇒ MIDI notes
Massimo 4 ⇒ 4 at most
Tutte ⇒ All
A scatti ⇒ Stepped
Morbidi ⇒ Smooth
NOTA ⇒ NOTE
OTTAVA ⇒ OCTAVE
QUINTA ⇒ FIFTH
MAGGIORE ⇒ MAJOR
MINORE ⇒ MINOR
DIMINUITO ⇒ DIM
AUMENTATO ⇒ AUG
QUARTE ⇒ FOURTHS
QUINTE ⇒ FIFTHS
TRISTANO ⇒ TRISTAN
MISTICO ⇒ MYSTIC
TONI INTERI ⇒ WHOLE TONE
TRIADE ⇒ TRIAD
SETTIMA ⇒ SEVENTH
NONA ⇒ NINTH
CROMATICA ⇒ CHROMATIC
DORICA ⇒ DORIAN
FRIGIA ⇒ PHRYGIAN
LIDIA ⇒ LYDIAN
MISOLIDIA ⇒ MIXOLYDIAN
LOCRIA ⇒ LOCRIAN
MINORE ARM ⇒ HARM MINOR
PENTA MAGG ⇒ PENTA MAJ
DIMINUITA ⇒ DIMINISHED
FRIGIA DOM ⇒ PHRYG DOM
DO ⇒ C
DO# ⇒ C#
RE ⇒ D
RE# ⇒ D#
MI ⇒ E
FA ⇒ F
FA# ⇒ F#
SOL ⇒ G
SOL# ⇒ G#
LA ⇒ A
'''

# Uguali nelle due lingue: nomi, sigle, misure, nomi degli effetti.
SAME = r'''
OFF| OFF| GRANA|ON|NO|AUTO|HP |LP | kHz|PAN|AUX|AUX 1|AUX 2|PAN AUX|QUAD|QUAD SUB|QUAD AUX|EQ FREQ|EQ MID|EQ HIGH|EQ LOW|EFX|MASTER|SUB OUT|GRANA|OCTO|LFO|LFO 1|LFO 2
L1 SYNC|L2 SYNC|CENTER|L |R |CORALE|TIMELAG|SCIA|ORBITAL|CORO DELAY|ROOM|SPRING|HALL|DELAY|ECHO|AI NOISE|EDIT|ENCODER|MIXER|CO PRE-DELAY|CD STEREO|TL STEREO|TL HOLD
PING-PONG|CORALE EDIT|CORO DELAY EDIT|SCIA EDIT|ORBITAL EDIT|TIMELAG EDIT|OR SPREAD|OR EQ AMT|OR MOTION|OR DEPTH|OR SWEEP|OR PEAK EQ
DEEP|ORBIT|GALAXY|QUANT|EQ WAVE|EQ RAND|DOPPLER|ROTARY|XPHASER|XFLANGE|XJET|PAD|PAD |EFX PAD |FADE IN |FADE OUT |TEMPO |TEMPO
HIGH|FREQ|MID|LOW|SUB MIX|LEVEL|MUTE|CH | S| MS| DB| HZ| KHZ| CENT| ST|/SEC| CLOCK| BPM| MHZ|% MAX |CPU |B|X | CC |CC |CC|EXT|EXT |EXT ---
PITCH 2/3|LFO 2/2|PRESET 1/2|SAMPLER 2/2|GRANA 1/3|GRANA 2/3|GRANA 3/3|GRANA 1/2|GRANA 2/2|PRESET|PRESET |SAMPLER|EDIT GRANA|EDIT OCTO|MASTER + AUX|MASTER + SUB|SUB MIX: ENCODER 1-4
AREA|SCAN|SPRAY|PITCH|REVERSE|JITTER|STEREO|VOLUME|GLISSANDO|VIBRATO|MIX|PERC|1/8T|1/16T|VOLUME 1|VOLUME 2|VOLUME 3|VOLUME 4|PITCH 1|PITCH 2|PITCH 3|PITCH 4|PAN 1|PAN 2|PAN 3|PAN 4|AREA 1|AREA 2|AREA 3|AREA 4
TAP|No|MIDI OUT|Clock|Tempo|SEQUENCER|PLAY|STOP|HOLD|MOD 1-2|MOD 3-4|GLIDE|HOLD MIDI CPU|Hold, MIDI|Hold|Master + Aux|Master + Sub|Sequencer|CUTOFF|CHORUS|VELOCITY|RATCHET|AUX 1:|LEGATO|SWING|ARPEGGIO|CLOCK|MIDI OUT|MAX 4|PATTERN |1 PATTERN
SUS2|SUS4|m6|MAJ7|m7|m MAJ7|m7 b5|DIM7|7 SUS4|ADD9|m ADD9|MAJ9|m9|m11|MAJ7 #11|MAJ13|m13|7 b9|7 #9|7 b5|7 #5|CLUSTER|PENTA MIN|BLUES|HIRAJOSHI|1/4 T|1/8 T|1/16 T|1/32 T
ms| ms| s| Hz
'''

# Dove la stessa parola vuol dire un'altra cosa: file, com'è scritta, come diventa.
SPECIAL = [
    ('strumenti/l6max/src/seq/mod.rs', 'b"LA#", b"SI"]', 'b"A#", b"B"]'),
    ('strumenti/l6max/src/octo/mod.rs', 'b"LA#", b"SI"]', 'b"A#", b"B"]'),
    ('strumenti/l6max/src/grana/mod.rs', 'dialog(b"DAL VIVO", if right', 'dialog(b"LIVE LAYERS", if right'),
    # Il nome nel file della microSD.
    ('efx-loader/l6max/src/kept.rs', 'b"FILTRO"];', 'b"FILTRO"];'),
    ('pad-per-scena/l6max/src/payload.rs', "b'S', b'C', b'E', b'N', b'A', b' '", "b'S', b'C', b'E', b'N', b'E', b' '"),
]

# Non arrivano al display: file della microSD, sigle, nomi interni.
INSIDE = re.compile(r'''^(\.data\..*|\.\..*|.*\.rs|A:\\\\.*|COMUNE/|\#\ L6max.*|[0-9a-f]{64}|.*\.WAV|\.(BIN|BAK|SET)|RIFF|WAVE|PRESA\ \ \ |fmt\ |data|GRNA|SEQ1?|C|T\ |ROOM=|SPRING=|NABCD|ZOOM
    |NO\ ASSIGN|REMOVE\ ASSIGN|octo|efx-banco(-room)?|aux-stereo|midi-in-mixer|pad-per-scena|PadScena|MixLfo|Strumenti|Effetti|grana_outputs
    |\ ABC.*|.*0123456789.*|(\\[rn])+)$''', re.X)
# Nomi dei suoni e dei pattern di fabbrica: restano quelli.
FACTORY = {'INIZIO', 'QUATTRO', 'NEBBIA', 'PENTA', 'IN SCALA'}

FILES = '''
midi-in-mixer/l6max/src/payload.rs aux-stereo/l6max/src/payload.rs aux-stereo/l6max/src/lfo.rs comune/page.rs
pad-per-scena/l6max/src/payload.rs pad-per-scena/l6max/src/table.rs pad-per-scena/l6max/src/play_mode.rs pad-per-scena/l6max/src/files.rs
efx-banco/l6max/src/payload.rs efx-banco/l6max/src/corodelay_controls.rs efx-banco-room/l6max/src/payload.rs efx-banco-room/l6max/src/corale_controls.rs
efx-timelag/l6max/src/controls.rs efx-scia/l6max/src/controls.rs efx-orbital/l6max/src/controls.rs efx-orbital/l6max/src/orbital.rs
efx-loader/l6max/src/keeper.rs efx-loader/l6max/src/kept.rs efx-loader/l6max/src/said.rs efx-loader/l6max/src/variants.rs efx-loader/l6max/src/payload.rs
efx-loader/l6max/src/controls.rs
strumenti/l6max/src/payload.rs strumenti/l6max/src/edit.rs strumenti/l6max/src/link.rs strumenti/l6max/src/presets.rs strumenti/l6max/src/text.rs
strumenti/l6max/src/octo/mod.rs strumenti/l6max/src/octo/keys.rs strumenti/l6max/src/octo/screen.rs strumenti/l6max/src/octo/view.rs
strumenti/l6max/src/grana/mod.rs strumenti/l6max/src/grana/show.rs strumenti/l6max/src/grana/screen.rs strumenti/l6max/src/grana/view.rs
strumenti/l6max/src/grana/slots.rs strumenti/l6max/src/grana/keys.rs strumenti/l6max/src/filter/mod.rs strumenti/l6max/src/lfo/mod.rs strumenti/l6max/src/lfo/view.rs
strumenti/l6max/src/seq/mod.rs strumenti/l6max/src/seq/chords.rs strumenti/l6max/src/seq/player.rs strumenti/l6max/src/seq/screen.rs strumenti/l6max/src/seq/view.rs
'''.split()
# Una riga di commento, o un testo.
PIECE = re.compile(r'//[^\n]*|(b?c?)"((?:[^"\\]|\\.)*)"', re.S)
ASM = re.compile(r'[{}]|^\d+:$|^arm$|^bne |^v[a-z0-9.]+ s\d|^s\d+$')


def main():
    root = Path(sys.argv[1]) / 'patches'
    table = dict(line.split(' ⇒ ', 1) for line in WORDS.strip('\n').split('\n'))
    same = {w for line in SAME.strip('\n').split('\n') for w in line.split('|')}
    done, unknown, long_, used = 0, [], [], set()
    for name in FILES:
        path = root / name
        text = path.read_text(encoding='utf-8')
        marks = {}
        for file, a, b in SPECIAL:
            if file == name:
                if text.count(a) != 1:
                    sys.exit(f'{name}: {a!r} non c\'è una volta sola')
                text = text.replace(a, mark := f'\0{len(marks)}\0')
                marks[mark] = b

        def one(m):
            nonlocal done
            words = m[2]
            if words is None or not re.search(r'[A-Za-z]', words):
                return m[0]
            if words in FACTORY:
                return m[0]
            if words in table:
                used.add(words)
                done += 1
                if len(table[words]) > max(len(words), 14):
                    long_.append(f'{table[words]!r} al posto di {words!r}')
                return f'{m[1]}"{table[words]}"'
            if words not in same and not INSIDE.match(words) and not ASM.search(words):
                unknown.append(f'{name}: {words!r}')
            return m[0]

        text = PIECE.sub(one, text)
        for mark, b in marks.items():
            text = text.replace(mark, b)
        path.write_text(text, encoding='utf-8')
    unused = [w for w in table if w not in used]
    for title, rows in (('testi senza traduzione', unknown), ('traduzioni di testi che non ci sono più', unused), ('traduzioni troppo lunghe', long_)):
        if rows:
            sys.exit(f'{title}:\n  ' + '\n  '.join(rows))
    # Nessun altro file mostra niente: chi usa `dialog` o le voci di menu deve stare nell'elenco.
    for path in root.glob('*/l6max/src/**/*.rs'):
        name = str(path.relative_to(root))
        if name.split('/')[0] in {p.split('/')[0] for p in FILES} and name not in FILES:
            if re.search(r'\bdialog\(|=> *"', re.sub(r'//[^\n]*', '', path.read_text(encoding='utf-8'))):
                sys.exit(f'{name}: ha dei testi ma non è fra i file da tradurre')
    print(f'firmware in inglese: {done} testi')


main()
