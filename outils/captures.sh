#!/usr/bin/env bash
# Captures de la vitrine (examples/vitrine.rs) pour chaque thème livré, dans
# docs/apercu/<famille>-<variante>.png (aperçus du README).
# Usage : outils/captures.sh [identifiant…]   (défaut : tous les thèmes livrés)
# Il faut Xvfb, xdotool et ImageMagick ; rien n'est écrit hors du dépôt.
set -eu
ROOT=$(realpath "$(dirname "$0")/..")
OUT=$ROOT/docs/apercu
cd "$ROOT"
cargo build --quiet --example vitrine
mkdir -p "$OUT"
ids=${*:-$(cd themes && for f in */*.css; do [ "${f##*/}" = style.css ] || echo "${f%.css}"; done)}
export DISPLAY=:${XNUM:-94}
Xvfb "$DISPLAY" -screen 0 1300x800x24 >/dev/null 2>&1 & X=$!
trap 'kill $X 2>/dev/null; wait 2>/dev/null' EXIT
sleep 1
for id in $ids; do
  "$ROOT/target/debug/examples/vitrine" "$id" & A=$!
  sleep 3
  W=$(xdotool search --name "^Tartan" | head -1)
  out="$OUT/${id//\//-}.png"
  import -window "$W" "$out"
  # PNG 8 bits : plus légers sur GitHub.
  convert "$out" -strip +dither -colors 256 -define png:compression-level=9 "PNG8:$out"
  echo "→ ${out#"$ROOT"/}"
  kill $A; wait $A 2>/dev/null || true
done
