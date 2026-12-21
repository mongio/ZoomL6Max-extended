# efx-scia – note di sviluppo

Effetto per il router `efx-loader` (L6max MAIN 1.10), slot Spring.

- DSP: `l6max/src/scia.rs`. Delay stereo i16 fino a 2 s (feedback con tono e
  saturazione morbida) → riverbero Dattorro a 48 kHz (4 diffusori d'ingresso,
  due rami con allpass modulati, smorzamento, uscite a prese), DIMENSIONE 0,5–1,5.
- Legge del crossfade (x = ECO > RIV): uscita = cos(x·π/2)·delay + sin(x·π/2)·riverbero;
  ingresso del riverbero = echi × clamp(2 − 2x) + segnale diretto × clamp(2x − 1).
- Stato: 718.024 byte su 767.744 del workspace.
- Costo sul computer: come il Plateau (circa 82 ns/frame).
- Prove: `patches/efx-mario-tests` (solo delay a 0, solo riverbero a 1, a metà
  niente prima del primo eco e coda densa, limiti con tutto al massimo) e il
  caso emulatore `tests/emulator/cases/l6max/fw-scia-effects.toml` (PASS il 21/12/2026).
