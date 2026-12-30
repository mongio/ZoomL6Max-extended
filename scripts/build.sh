#!/usr/bin/env bash
# Costruisce il firmware L6max Extended partendo dal firmware Zoom originale 1.10.
#
#   scripts/build.sh /percorso/L6max.bin [cartella-uscita]
#
# Scarica (una volta) il toolkit di derekstavis/zoom-l6-hacks alla versione
# provata, ci copia dentro gli effetti di questo repository, prova il DSP sul
# computer e scrive L6max.bin pronto per l'aggiornamento.
# Variabili utili: ROOM=banco-room SPRING=banco (banco-room = TIMELAG / CORALE / Room originale; banco = SCIA / ORBITAL / Spring originale
# scelti da menu; anche scia, orbital, nebbia; stock = effetto di serie),
# VERSION=0132 (versione mostrata dal mixer), PATCHES="midi-in-mixer sysex-lunghi pad-per-scena aux-stereo looper strumenti rate-44k1hz+selectable-native" (patch
# in più, separate da spazi), TOOLKIT=cartella del toolkit, LINGUA=en (menu e
# display in inglese; senza, in italiano).
set -euo pipefail

FIRMWARE=${1:?"uso: scripts/build.sh /percorso/L6max.bin [uscita]"}
OUT=${2:-out}
ROOM=${ROOM:-banco-room}
SPRING=${SPRING:-banco}
VERSION=${VERSION:-0147}
PATCHES=${PATCHES-midi-in-mixer sysex-lunghi pad-per-scena aux-stereo looper strumenti rate-44k1hz+selectable-native}
LINGUA=${LINGUA:-it}
TOOLKIT_COMMIT=9f60c2ba183df54aead33cd74e7abc7d7e58ecba
HERE=$(cd "$(dirname "$0")/.." && pwd)
TOOLKIT=${TOOLKIT:-$HERE/.toolkit}
STOCK_SHA=4e20f92c9c5131ed082c0feec2b2d7d0445fb576296f11f6dace56a4fc0c9b47

sha=$( (sha256sum "$FIRMWARE" 2>/dev/null || shasum -a 256 "$FIRMWARE") | cut -d' ' -f1)
if [ "$sha" != "$STOCK_SHA" ]; then
  echo "Attenzione: $FIRMWARE non è il L6max.bin 1.10 originale (SHA-256 $sha)." >&2
  echo "Serve il file del sito Zoom: L6max_v1.10_E.zip → L6max.bin" >&2
  exit 1
fi

if [ ! -d "$TOOLKIT/.git" ]; then
  git clone https://github.com/derekstavis/zoom-l6-hacks "$TOOLKIT"
fi
git -C "$TOOLKIT" fetch -q origin "$TOOLKIT_COMMIT" 2>/dev/null || true
git -C "$TOOLKIT" checkout -q -f "$TOOLKIT_COMMIT"
# File nuovi di una costruzione precedente (toolkit.patch li ricrea).
git -C "$TOOLKIT" clean -fdq -- patches tests tools
# Modifiche al toolkit (efx-loader: lo stato degli effetti resta all'uscita
# dall'editor con TAP, area di lavoro ripulita prima di un effetto di serie,
# slot con più effetti e parametri a scelta; dichiarazioni firmware per i pad
# per scena; AUX stereo; 192 testi di menu invece di 128; 41 preferenze
# invece di 20; finestra dei valori anche per la pagina degli LFO).
git -C "$TOOLKIT" apply --whitespace=nowarn "$HERE/scripts/toolkit.patch" 2>/dev/null \
  || git -C "$TOOLKIT" apply --check -R "$HERE/scripts/toolkit.patch" 2>/dev/null \
  || { echo "toolkit.patch non si applica" >&2; exit 1; }
# I file nuovi della patch restano visibili a `git diff` (per rigenerarla).
new_files=$(git -C "$TOOLKIT" ls-files --others --exclude-standard -- patches tests tools)
[ -z "$new_files" ] || git -C "$TOOLKIT" add -N $new_files

# Gli effetti di questo repository dentro il toolkit.
for p in "$HERE"/patches/*/; do
  name=$(basename "$p")
  rm -rf "$TOOLKIT/patches/$name"
  cp -R "$p" "$TOOLKIT/patches/$name"
done

case $LINGUA in
  it) ;;
  en) python3 "$HERE/scripts/firmware-inglese.py" "$TOOLKIT" ;;
  *) echo "LINGUA=$LINGUA: c'è it o en" >&2; exit 1 ;;
esac

cd "$TOOLKIT"
# Il toolkit chiede una nightly precisa; con la stable basta RUSTC_BOOTSTRAP.
if ! rustup run nightly-2026-08-05 rustc --version >/dev/null 2>&1; then
  export RUSTUP_TOOLCHAIN=stable RUSTC_BOOTSTRAP=1
fi

echo "== Prove del DSP sul computer"
cargo test --release -q --manifest-path patches/efx-mario-tests/Cargo.toml

echo "== Strumenti"
cargo build --release -q -p l6fw -p l6patch
BIN=${CARGO_TARGET_DIR:-$TOOLKIT/target}/release

WORK=$(mktemp -d)
"$BIN/l6fw" unpack "$FIRMWARE" "$WORK/stock" >/dev/null
args=()
[ "$ROOM" != stock ] && args+=(--effect "room=$ROOM")
[ "$SPRING" != stock ] && args+=(--effect "spring=$SPRING")
for p in $PATCHES; do args+=(--patch "$p"); done
"$BIN/l6patch" firmware "$WORK/stock" "$WORK/fw" "${args[@]}" --version "$VERSION"

cd "$HERE"
mkdir -p "$OUT"
cp "$WORK/fw/L6max.bin" "$OUT/L6max.bin"
cp "$WORK/fw/patch.json" "$OUT/patch.json"
rm -rf "$WORK"
echo "== Fatto: $OUT/L6max.bin (Room=$ROOM, Spring=$SPRING, patch: ${PATCHES:-nessuna}, versione $VERSION)"
( sha256sum "$OUT/L6max.bin" 2>/dev/null || shasum -a 256 "$OUT/L6max.bin" )
