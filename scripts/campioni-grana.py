#!/usr/bin/env python3
"""Gli otto suoni dei preset di GRANA, sintetizzati qui (nessuna registrazione): WAV mono, 48 kHz, 16 bit.

  python3 scripts/campioni-grana.py CARTELLA     -> CARTELLA/GRANA VOCI.WAV, ...

Vanno in SOUND_PAD/COMUNE sulla microSD. Sono quelli di GRANA per FM-1 (tools/make_samples.py), a frequenza piena.
Autore: Mario (mongio), GPL-3.0-or-later.
"""
import sys
import wave
from pathlib import Path

import numpy as np

SR = 48000
DUR = 3.0
N = int(SR * DUR)
t = np.arange(N) / SR
rng = np.random.default_rng(7)


def norm(x, peak=0.89):
    x = x - np.mean(x)
    return x * (peak / (np.max(np.abs(x)) + 1e-9))


def fade(x, a=0.01, r=0.05):
    na, nr = int(a * SR), int(r * SR)
    x = x.copy()
    x[:na] *= np.linspace(0, 1, na)
    x[-nr:] *= np.linspace(1, 0, nr)
    return x


def biquad_bp(x, f, q):
    """band-pass, f may be an array (slow sweep)"""
    f = np.broadcast_to(np.asarray(f, float), x.shape)
    y = np.zeros_like(x)
    x1 = x2 = y1 = y2 = 0.0
    for i in range(len(x)):
        w = 2 * np.pi * f[i] / SR
        al = np.sin(w) / (2 * q)
        b0, a0, a1, a2 = al, 1 + al, -2 * np.cos(w), 1 - al
        yi = (b0 * x[i] - b0 * x2 - a1 * y1 - a2 * y2) / a0
        x2, x1, y2, y1 = x1, x[i], y1, yi
        y[i] = yi
    return y


def lowpass_res(x, f, q):
    f = np.broadcast_to(np.asarray(f, float), x.shape)
    y = np.zeros_like(x)
    x1 = x2 = y1 = y2 = 0.0
    for i in range(len(x)):
        w = 2 * np.pi * f[i] / SR
        al = np.sin(w) / (2 * q)
        c = np.cos(w)
        b0 = (1 - c) / 2
        b1 = 1 - c
        a0, a1, a2 = 1 + al, -2 * c, 1 - al
        yi = (b0 * x[i] + b1 * x1 + b0 * x2 - a1 * y1 - a2 * y2) / a0
        x2, x1, y2, y1 = x1, x[i], y1, yi
        y[i] = yi
    return y


def saw(f, ph0=0.0):
    ph = np.cumsum(np.broadcast_to(f, t.shape) / SR) + ph0
    return 2 * (ph % 1.0) - 1


# 1 VOCI: two sawtooth voices through vowel formants a-e-i-o-u, with vibrato
def voci():
    vib = 1 + 0.006 * np.sin(2 * np.pi * 5.2 * t)
    src = saw(110 * vib) + 0.7 * saw(164.8 * vib, 0.3) + 0.5 * saw(220.6 * vib, 0.6)
    vowels = np.array([[800, 1150, 2900], [400, 1600, 2700], [270, 2300, 3000], [450, 800, 2830], [325, 700, 2530]], float)
    k = np.linspace(0, len(vowels) - 1, N)
    i0 = np.floor(k).astype(int).clip(0, len(vowels) - 2)
    fr = k - i0
    fr = fr * fr * (3 - 2 * fr)
    F = vowels[i0] * (1 - fr[:, None]) + vowels[i0 + 1] * fr[:, None]
    y = biquad_bp(src, F[:, 0], 8) + 0.6 * biquad_bp(src, F[:, 1], 10) + 0.25 * biquad_bp(src, F[:, 2], 12)
    return fade(norm(y), 0.08, 0.3)


# 2 CAMPANA: inharmonic partials, two strikes
def campana():
    ratios = [0.56, 0.92, 1.19, 1.71, 2.0, 2.74, 3.0, 3.76, 4.07]
    amps = [1, 0.67, 1, 1.8, 2.67, 1.67, 1.46, 1.33, 1.33]
    decs = [1.6, 1.2, 0.9, 0.8, 0.7, 0.5, 0.45, 0.35, 0.3]
    y = np.zeros(N)
    for t0, f0, g in ((0.0, 392.0, 1.0), (1.35, 293.7, 0.8)):
        tt = t - t0
        on = tt >= 0
        for r, a, d in zip(ratios, amps, decs):
            y[on] += g * a * np.exp(-tt[on] / (d * 1.6)) * np.sin(2 * np.pi * f0 * r * tt[on])
    return fade(norm(y), 0.001, 0.1)


# 3 ARPA: Karplus-Strong arpeggio
def arpa():
    y = np.zeros(N)
    notes = [130.81, 164.81, 196.0, 246.94, 293.66, 329.63, 392.0, 493.88]
    for i, f in enumerate(notes):
        start = int(i * 0.3 * SR)
        L = int(SR / f)
        buf = rng.uniform(-1, 1, L)
        buf = np.convolve(buf, [0.5, 0.5], "same")
        n = N - start
        out = np.zeros(n)
        b = buf.copy()
        for j in range(n):
            out[j] = b[j % L]
            b[j % L] = 0.996 * 0.5 * (b[j % L] + b[(j + 1) % L])
        y[start:] += out * 0.6
    return fade(norm(y), 0.001, 0.1)


# 4 PIOGGIA: drops: noise grains through resonant band-passes
def pioggia():
    y = np.zeros(N)
    bed = biquad_bp(rng.normal(0, 1, N), 3000, 0.7) * 0.05
    y += bed
    for _ in range(140):
        s = rng.integers(0, N - 3000)
        L = int(rng.uniform(0.004, 0.03) * SR)
        burst = rng.normal(0, 1, L) * np.exp(-np.arange(L) / (L / 4))
        f = rng.uniform(800, 5000)
        seg = np.zeros(3000)
        seg[:L] = burst
        seg = biquad_bp(seg, f, rng.uniform(6, 30))
        y[s:s + 3000] += seg * rng.uniform(0.3, 1.0)
    return fade(norm(y), 0.05, 0.2)


# 5 ORGANO: drawbars on a Dm9 chord with a slow leslie
def organo():
    chord = [146.83, 174.61, 220.0, 261.63, 329.63]
    bars = [(0.5, 0.6), (1, 1.0), (1.5, 0.5), (2, 0.7), (3, 0.4), (4, 0.3), (6, 0.15)]
    y = np.zeros(N)
    for f in chord:
        for h, a in bars:
            y += a * np.sin(2 * np.pi * f * h * t + rng.uniform(0, 6.28))
    y *= 1 + 0.25 * np.sin(2 * np.pi * 5.8 * t)
    return fade(norm(y), 0.03, 0.15)


# 6 RITMO: one bar and a half of drums at 120 BPM: kick, snare, hats
def ritmo():
    y = np.zeros(N)
    step = 0.125  # sixteenths at 120 BPM
    kick = [0, 6, 8, 11, 16, 22]
    snare = [4, 12, 20]
    for s in range(24):
        i = int(s * step * SR)
        n = N - i
        tt = np.arange(n) / SR
        if s in kick:
            f = 45 + 110 * np.exp(-tt / 0.03)
            y[i:] += np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-tt / 0.25)
        if s in snare:
            y[i:] += 0.7 * rng.normal(0, 1, n) * np.exp(-tt / 0.08) + 0.5 * np.sin(2 * np.pi * 190 * tt) * np.exp(-tt / 0.06)
        hat = biquad_bp(rng.normal(0, 1, 2000), 8000, 1.5) * np.exp(-np.arange(2000) / (300 if s % 2 else 120))
        m = min(2000, n)
        y[i:i + m] += 0.35 * hat[:m]
    return fade(norm(np.tanh(1.3 * y)), 0.001, 0.05)


# 7 VETRO: FM glass tones, a slow sequence
def vetro():
    y = np.zeros(N)
    seq = [659.26, 783.99, 987.77, 880.0, 1174.66, 987.77]
    for i, f in enumerate(seq):
        t0 = i * 0.5
        tt = t - t0
        on = tt >= 0
        e = np.exp(-tt[on] / 0.9)
        idx = 2.5 * np.exp(-tt[on] / 0.25)
        y[on] += e * np.sin(2 * np.pi * f * tt[on] + idx * np.sin(2 * np.pi * f * 3.5 * tt[on]))
    return fade(norm(y), 0.001, 0.1)


# 8 MOTORE: detuned saws, resonant low-pass sweeping
def motore():
    src = saw(55.0) + saw(55.4, 0.2) + saw(82.5, 0.5) * 0.6 + saw(110.3, 0.7) * 0.4
    fc = 200 + 2600 * (0.5 - 0.5 * np.cos(2 * np.pi * t / DUR))
    y = lowpass_res(src, fc, 6)
    return fade(norm(np.tanh(0.8 * y)), 0.05, 0.2)


SOUNDS = [("VOCI", voci), ("CAMPANA", campana), ("ARPA", arpa), ("PIOGGIA", pioggia),
          ("ORGANO", organo), ("RITMO", ritmo), ("VETRO", vetro), ("MOTORE", motore)]

# ---- IMA ADPCM


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    out.mkdir(parents=True, exist_ok=True)
    global rng
    for name, make in SOUNDS:
        rng = np.random.default_rng(7)
        pcm = np.clip(np.round(np.asarray(make(), float) * 32767), -32768, 32767).astype("<i2")
        with wave.open(str(out / f"GRANA {name}.WAV"), "wb") as f:
            f.setnchannels(1)
            f.setsampwidth(2)
            f.setframerate(SR)
            f.writeframes(pcm.tobytes())


if __name__ == "__main__":
    main()
