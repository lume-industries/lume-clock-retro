#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "Building clock_retro_slide.wasm..."
cargo build --target wasm32-wasip1 --release

SRC="target/wasm32-wasip1/release/clock_retro_slide.wasm"
DST="clock_retro_slide.wasm"
cp "$SRC" "$DST"
ln -sfn clock_retro_slide.wasm slide.wasm
ln -sfn clock_retro_slide.json manifest.json

SIZE=$(wc -c < "$DST")
echo "Done: $DST (${SIZE} bytes)"

echo "Packing clock-retro.vzglyd..."
rm -f clock-retro.vzglyd
zip -X -0 -r clock-retro.vzglyd manifest.json slide.wasm
VZGLYD_SIZE=$(wc -c < clock-retro.vzglyd)
echo "Done: clock-retro.vzglyd (${VZGLYD_SIZE} bytes)"
echo "Run with:"
echo "  cargo run --manifest-path ../lume/Cargo.toml -- --scene ../lume-clock-retro"
