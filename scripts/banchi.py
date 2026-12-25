#!/usr/bin/env python3
"""I banchi pronti di OCTO e GRANA (banco 2): `banchi/OCTO02.BIN` e `banchi/GRANA02.BIN`.

  python3 scripts/banchi.py [CARTELLA]        (di partenza `banchi/`)

Un banco è un file nella radice della microSD: 32 posti, scritto come lo scrive il mixer
(patches/strumenti/l6max/src/presets.rs). I suoni di GRANA usano i campioni di scripts/campioni-grana.py.
Gli stessi banchi vanno anche dentro editor/l6max-editor.html («Metti qui i 20 suoni pronti»).
Autore: Mario (mongio), GPL-3.0-or-later.
"""
import base64
import re
import struct
import sys
from pathlib import Path

# ------------------------------------------------------------------ OCTO
# Nome; livelli 1-4; MOD 1-2, MOD 3-4; FORMA, FILTRO, LFO, DISTORSIONE; TEMPO, DELAY, ATTACCO, RILASCIO;
# RISONANZA, LFO FILTRO, SORGENTE (0 compagna, 1 altra coppia, 2 tutte), DERIVA, LARGHEZZA, GLIDE;
# le quattro note in decimi di semitono (240 = DO1, 600 = DO4). Con HOLD acceso, salvo dove è scritto.
OCTO = [
    # Droni scuri.
    ("ABISSO", [70, 60, 55, 45], [14, 12], [60, 42, 12, 40], [70, 45, 70, 70], [35, 30, 2, 25, 60, 50], [260, 262, 381, 450]),
    ("NEBBIA", [55, 55, 50, 50], [6, 6], [5, 48, 10, 5], [75, 70, 75, 75], [10, 25, 0, 35, 100, 55], [500, 521, 570, 591]),
    ("TAMPURA", [60, 55, 60, 65], [4, 4], [85, 46, 9, 20], [45, 22, 45, 65], [82, 32, 0, 12, 55, 30], [480, 430, 481, 360]),
    ("MOTORE", [70, 70, 50, 50], [40, 34], [45, 48, 56, 62], [12, 28, 40, 50], [30, 26, 1, 16, 45, 25], [255, 262, 376, 384]),
    # Accordi larghi.
    ("ALBA", [65, 60, 50, 45], [4, 4], [40, 42, 8, 10], [60, 45, 65, 60], [20, 45, 0, 15, 90, 40], [360, 430, 520, 591]),
    ("MAREA", [65, 60, 55, 40], [8, 6], [55, 40, 14, 12], [55, 40, 60, 60], [55, 65, 0, 18, 80, 40], [330, 400, 480, 591]),
    ("VETRO", [50, 45, 40, 32], [16, 12], [0, 82, 16, 0], [66, 62, 58, 74], [12, 12, 1, 14, 100, 0], [720, 791, 861, 911]),
    ("VOCE", [60, 55, 50, 45], [3, 3], [58, 47, 22, 14], [48, 34, 48, 58], [84, 14, 0, 32, 72, 20], [480, 550, 600, 641]),
    # Metalli.
    ("GONG", [70, 2, 60, 2], [52, 46], [0, 74, 6, 12], [65, 50, 45, 80], [15, 15, 0, 12, 80, 0], [530, 672, 604, 761]),
    ("LAMIERA", [55, 55, 50, 45], [58, 52], [35, 72, 22, 50], [8, 75, 25, 50], [70, 40, 1, 22, 70, 0], [473, 568, 637, 709]),
    # Bassi.
    ("TUONO", [75, 70, 50, 35], [22, 28], [75, 42, 18, 80], [30, 15, 25, 40], [30, 20, 0, 12, 30, 25], [240, 241, 361, 431]),
    ("PULSAR", [62, 52, 46, 42], [6, 10], [80, 15, 64, 6], [48, 24, 20, 40], [62, 100, 0, 8, 65, 10], [360, 430, 480, 551]),
    # Da tastiera, con HOLD spento.
    ("ARCHI", [60, 60, 60, 60], [3, 3], [65, 50, 45, 8], [45, 22, 42, 52], [10, 8, 0, 15, 75, 8], [480, 550, 600, 640]),
    ("TASTIERA", [70, 70, 70, 70], [0, 0], [15, 62, 30, 15], [40, 28, 0, 38], [20, 6, 0, 6, 50, 0], [480, 550, 600, 640]),
    ("SOLISTA", [75, 75, 75, 75], [0, 0], [92, 60, 48, 24], [52, 34, 6, 32], [38, 10, 0, 8, 40, 46], [600, 670, 720, 760]),
    ("PIZZICA", [80, 80, 80, 80], [0, 0], [22, 58, 20, 10], [50, 40, 0, 22], [28, 6, 0, 4, 80, 0], [600, 670, 720, 760]),
    ("DUB", [65, 65, 60, 60], [4, 4], [60, 48, 14, 28], [62, 72, 0, 26], [42, 40, 0, 10, 85, 0], [480, 510, 550, 580]),
    # Rumori e caos.
    ("VENTO", [36, 36, 36, 36], [100, 100], [20, 62, 10, 8], [50, 35, 60, 60], [88, 34, 2, 60, 90, 60], [680, 743, 807, 861]),
    ("INSETTI", [42, 38, 2, 2], [55, 0], [10, 88, 28, 16], [28, 45, 40, 45], [30, 15, 1, 40, 100, 5], [840, 893, 247, 286]),
    ("RADIO", [40, 32, 38, 28], [68, 88], [60, 66, 40, 30], [12, 55, 10, 25], [60, 50, 1, 45, 85, 45], [430, 673, 315, 790]),
]

# ------------------------------------------------------------------ GRANA
CLASSICO, STIRAMENTO, FORMANTI, RISONATORE = range(4)
VERSI = "avanti", "indietro", "avanti e indietro", "a caso"
# Cosa muove un LFO (grana/engine.rs, da TO_CUTOFF in giù).
(L_POSIZIONE, L_AREA, L_SCANSIONE, L_GRANO, L_DENSITA, L_SPARGE, L_TONO, L_FILTRO, L_RISONANZA, L_VOLUME, L_LARGHEZZA,
 L_INCROCIO, L_GIRO, L_M1, L_M2, L_M3, L_M4) = range(17)
L_PAN = 21
SENO, TRIANGOLO, SALE, SCENDE, QUADRA, A_CASO, SCIVOLA = range(7)
OTTAVA, QUINTA = 72, 52  # passi di INTONA di uno strato

BASE = dict(posizione=0, area=200, scansione=0, verso=0, grano=40, densita=44, sparge=10, tono=0, motore=CLASSICO,
            manopole=(0, 0, 0, 50), finestra=0, rovescio=0, incerto=0, attacco=10, rilascio=40, filtro=200, risonanza=0,
            larghezza=50, salto=0, riparte=0, bpm=120, lfo1=(SENO, 40, 0, 0), lfo2=(SENO, 40, 0, 0),
            volumi=(100,) * 4, intona=(0,) * 4, pan=(0,) * 4, inizio=(0,) * 4, aree=(100,) * 4)


def G(nome, suoni, **come):
    """`suoni`: fino a quattro, il nome di un campione o ("canale", n)."""
    assert not set(come) - set(BASE), (nome, set(come) - set(BASE))
    p = BASE | come
    quattro = lambda x, riposo: (list(x) + [riposo] * 4)[:4]
    valori = [p["posizione"], p["area"], p["scansione"], p["verso"], p["grano"], p["densita"], p["sparge"], p["tono"] + 24,
              p["motore"], *p["manopole"], p["finestra"], p["rovescio"], p["incerto"],
              p["attacco"], p["rilascio"], p["filtro"], p["risonanza"], p["larghezza"], p["salto"], p["riparte"], p["bpm"] - 20]
    for onda, corsa, quanto, dove in (p["lfo1"], p["lfo2"]):
        valori += [onda, corsa, quanto + 100, dove]
    valori += quattro(p["volumi"], 100) + [v + 120 for v in quattro(p["intona"], 0)]
    valori += [v + 100 for v in quattro(p["pan"], 0)] + [v + 100 for v in quattro(p["inizio"], 0)] + quattro(p["aree"], 100)
    return nome, valori, list(suoni)


CANALE_1 = ("canale", 1)
GRANA = [
    # Nuvole.
    G("NUBE", ["VOCI", "ORGANO"], posizione=60, area=150, grano=55, densita=42, sparge=45, incerto=5, attacco=44, rilascio=54,
      larghezza=100, salto=60, lfo1=(SENO, 24, 45, L_POSIZIONE), volumi=(100, 70), pan=(-30, 30)),
    G("AURORA", ["VOCI", "VETRO"], motore=STIRAMENTO, manopole=(22, 35, 45, 12), grano=50, attacco=46, rilascio=56, larghezza=90,
      filtro=150, lfo1=(SENO, 22, 40, L_FILTRO), volumi=(100, 45), intona=(0, OTTAVA)),
    G("GHIACCIO", ["VETRO"], area=180, grano=30, densita=46, sparge=50, tono=12, manopole=(0, 70, 85, 50), finestra=1, incerto=0,
      attacco=20, rilascio=50, larghezza=100, salto=70),
    G("SCIAME", ["PIOGGIA", "VETRO"], area=200, grano=22, densita=61, sparge=100, manopole=(0, 100, 40, 62), finestra=2, incerto=40,
      attacco=30, rilascio=44, larghezza=100, volumi=(90, 80), lfo1=(SCIVOLA, 60, 55, L_TONO)),
    # A tempo: 120 BPM o il clock MIDI.
    G("CARILLON", ["CAMPANA"], area=120, grano=44, manopole=(24, 25, 100, 50), finestra=1, attacco=2, rilascio=48, tono=12,
      sparge=0, larghezza=70, riparte=1),
    G("TELAIO", ["ARPA"], area=200, scansione=30, grano=24, manopole=(56, 35, 20, 50), finestra=1, attacco=1, rilascio=36, sparge=0,
      larghezza=60, riparte=1, lfo1=(TRIANGOLO, 127, 50, L_FILTRO), filtro=130, risonanza=30),
    G("ROTTAMI", ["RITMO", "MOTORE"], area=200, scansione=60, verso=3, grano=20, manopole=(86, 60, 60, 36), finestra=1, rovescio=45,
      attacco=0, rilascio=24, sparge=20, larghezza=80, riparte=1, volumi=(100, 60)),
    G("OROLOGIO", ["VETRO", "RITMO"], area=30, grano=20, manopole=(40, 10, 0, 50), finestra=1, attacco=0, rilascio=30, sparge=4,
      larghezza=30, riparte=1, volumi=(100, 80), pan=(-45, 45), tono=5, lfo1=(QUADRA, 129, 60, L_TONO)),
    # Bassi e droni.
    G("FONDALE", ["ORGANO", "MOTORE"], motore=STIRAMENTO, manopole=(14, 25, 10, 8), grano=58, tono=-24, attacco=46, rilascio=56,
      filtro=96, risonanza=30, larghezza=60, volumi=(100, 70), lfo1=(SENO, 18, 40, L_FILTRO)),
    G("TURBINA", ["MOTORE"], posizione=30, area=60, scansione=10, grano=30, densita=56, sparge=15, tono=-12, attacco=34, rilascio=44,
      filtro=110, risonanza=55, larghezza=70, incerto=3, lfo1=(SENO, 34, 35, L_FILTRO), lfo2=(SCIVOLA, 30, 30, L_TONO)),
    # Voci.
    G("CORO ALTO", ["VOCI"], motore=FORMANTI, manopole=(58, 40, 12, 30), area=40, posizione=50, attacco=30, rilascio=44, larghezza=70,
      lfo1=(SENO, 26, 30, L_M1)),
    G("FLAUTO", ["ORGANO"], motore=FORMANTI, manopole=(50, 26, 34, 34), area=20, posizione=60, tono=12, attacco=22, rilascio=34,
      filtro=140, larghezza=30),
    # Corde.
    G("SITAR", ["RITMO"], motore=RISONATORE, manopole=(88, 88, 45, 92), area=60, grano=5, densita=6, sparge=5, finestra=1, attacco=0,
      rilascio=50, riparte=1, larghezza=20),
    G("TETTO", ["PIOGGIA"], motore=RISONATORE, manopole=(80, 62, 0, 90), grano=8, densita=26, sparge=100, finestra=2, attacco=16,
      rilascio=54, larghezza=100),
    G("GAMELAN", ["RITMO", "CAMPANA"], motore=RISONATORE, manopole=(92, 78, 78, 85), grano=10, densita=8, sparge=40, finestra=1,
      attacco=0, rilascio=56, larghezza=80, volumi=(100, 50), tono=12),
    # Quattro strati.
    G("STAGIONI", ["PIOGGIA", "VOCI", "VETRO", "MOTORE"], area=140, grano=52, densita=50, sparge=35, attacco=36, rilascio=52, larghezza=40,
      lfo1=(SENO, 20, 100, L_GIRO), lfo2=(SENO, 30, 30, L_POSIZIONE), pan=(-60, -20, 20, 60), volumi=(90, 100, 90, 80)),
    # Dal vivo, canale 1.
    G("ECO DI GRANI", [CANALE_1], posizione=44, area=16, grano=46, densita=44, sparge=12, attacco=16, rilascio=44, larghezza=80,
      finestra=1),
    G("SPECCHIO", [CANALE_1, CANALE_1], area=26, grano=50, densita=36, sparge=16, rovescio=100, attacco=18, rilascio=46, larghezza=60,
      intona=(0, OTTAVA), volumi=(100, 65), pan=(-40, 40)),
    G("NEVE VIVA", [CANALE_1], area=60, grano=22, densita=50, sparge=50, tono=12, manopole=(0, 80, 45, 50), attacco=18, rilascio=46,
      larghezza=100),
    G("ROBOT", [CANALE_1], motore=FORMANTI, manopole=(50, 45, 0, 0), area=10, attacco=6, rilascio=24, larghezza=10),
]


# ------------------------------------------------------------------ file
def somma(parole):
    s = 0x811C9DC5
    for w in parole:
        s = ((s ^ w) * 0x01000193) & 0xFFFFFFFF
        s = ((s << 5) | (s >> 27)) & 0xFFFFFFFF
    return s


def parole(b):
    return list(struct.unpack(f"<{len(b) // 4}I", b))


def banco(magico, misura, impostazioni, posti):
    """`posti`: le parole di ogni suono, senza l'ultima che dice «c'è»."""
    assert len(posti) <= 32 and all(len(p) == misura - 1 for p in posti)
    resto = [0, *impostazioni]  # il primo suono; poi le impostazioni, lette solo in un banco 1 senza .SET
    for p in posti:
        resto += [*p, 1]
    resto += [0] * (misura * (32 - len(posti)))
    return struct.pack(f"<{8 + 32 * misura}I", parole(magico)[0], 1, somma(resto), *resto)


def nome(testo, lettere):
    assert len(testo) <= lettere and all(c in " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-+." for c in testo), testo
    return parole(testo.ljust(lettere).encode())


def octo():
    posti = []
    for n, livelli, mod, timbro, tempo, resto, note in OCTO:
        v = [*livelli, *mod, *timbro, *tempo, *resto]
        assert len(v) == 20 and max(v) <= 100 and v[16] <= 2 and all(240 <= x <= 960 for x in note), n
        posti.append(nome(n, 8) + parole(bytes(v)) + parole(struct.pack("<4H", *note)))
    return banco(b"OCTO", 10, [1, 8, 0, 0], posti)


def numero(file):
    h = 0x811C9DC5
    for c in file.lower().encode():
        h = ((h ^ c) * 0x01000193) & 0xFFFFFFFF
    return h


def grana():
    alto = [200, 200, 200, 3, 63, 63, 100, 48, 3, 100, 100, 100, 100, 3, 100, 100, 63, 63, 200, 100, 100, 100, 1, 220,
            6, 133, 200, 26, 6, 133, 200, 26, *[100] * 4, *[240] * 4, *[200] * 8, *[100] * 4]
    posti = []
    for n, valori, suoni in GRANA:
        assert len(valori) == 52 and all(0 <= v <= a for v, a in zip(valori, alto)), (n, valori)
        fonti = []
        for s in (suoni + [None] * 4)[:4]:
            if s is None:
                fonti += [0, 0]
            elif isinstance(s, tuple):
                fonti += [1 | (s[1] - 1) << 4, 0]
            else:
                fonti += [3 | 4 << 8, numero(f"GRANA {s}.WAV")]
        posti.append(nome(n, 12) + parole(bytes(valori)) + fonti)
    return banco(b"GRNA", 25, [1, 8, 18 << 16, 0], posti)


if __name__ == "__main__":
    dove = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent / "banchi"
    dove.mkdir(parents=True, exist_ok=True)
    for file, dati, quanti in (("OCTO02.BIN", octo(), len(OCTO)), ("GRANA02.BIN", grana(), len(GRANA))):
        (dove / file).write_bytes(dati)
        print(f"{dove / file}: {quanti} suoni, {len(dati)} byte")
    editor = Path(__file__).resolve().parent.parent / "editor" / "l6max-editor.html"
    pronti = "const READY_BANKS = {{ 1: '{}', 2: '{}' }}; // BANCHI".format(*(base64.b64encode(d()).decode() for d in (octo, grana)))
    pagina, volte = re.subn(r"const READY_BANKS = .*// BANCHI", lambda _: pronti, editor.read_text())
    assert volte == 1
    editor.write_text(pagina)
