#!/usr/bin/env bash
# Builds the browser version into dist/web: the page, the game as WebAssembly and the maps it
# downloads as they are played. Serve that folder over HTTP(S), e.g.
#   python3 -m http.server -d dist/web 8000
# Needs the wasm32-unknown-unknown target (rustup target add wasm32-unknown-unknown) and
# wasm-bindgen of the version Cargo.lock names (cargo install wasm-bindgen-cli --version ...).
# With wasm-opt (binaryen) on the PATH the download gets smaller.
#
# G2_WEB_PROFILE=release builds with that cargo profile instead: a bigger game, much sooner.
#
# Usage: scripts/build-web.sh [--no-maps]
set -euo pipefail
cd "$(dirname "$0")/.."

OUT=dist/web
PROFILE=${G2_WEB_PROFILE:-web}
want=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[^0-9.]/, ""); print }' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | awk '{ print $2 }' || true)
[ "$have" = "$want" ] || { echo "needs wasm-bindgen $want (found: ${have:-none}): cargo install wasm-bindgen-cli --version $want" >&2; exit 1; }

cargo build --profile "$PROFILE" --target wasm32-unknown-unknown -p g2-client
rm -rf "$OUT"
mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/$PROFILE/g2-client.wasm"
if [ "$PROFILE" = web ] && command -v wasm-opt >/dev/null; then
    # Only what rustc's own output uses, which every browser with WebGL 2 of the last years runs:
    # --all-features would let it write what browsers can't read yet.
    wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
        --enable-reference-types --enable-multivalue -o "$OUT/opt.wasm" "$OUT/g2-client_bg.wasm"
    mv "$OUT/opt.wasm" "$OUT/g2-client_bg.wasm"
else
    echo "without wasm-opt's size pass" >&2
fi
size=$(wc -c < "$OUT/g2-client_bg.wasm")
sed "s/<html lang=\"en\">/<html lang=\"en\" data-size=\"$size\">/" web/index.html > "$OUT/index.html"

mkdir -p "$OUT/maps"
if [ "${1:-}" != --no-maps ]; then
    scripts/copy-maps.sh "$OUT/maps"
    cargo run --release -p g2-tools -- map-index > "$OUT/maps/index.txt"
fi
echo "$OUT: $(du -sh "$OUT" | cut -f1), the game $((size / 1024 / 1024)) MB"
