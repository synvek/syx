#!/usr/bin/env bash
# S3-I54: generate crates/syx-driver/assets/prelude_snapshot.bin (+ prelude_vm_image.rkyv
# + prelude_stdlib_mir.bin) from a release syx run. Does not compile .sy inside
# build.rs — run after (or this script will trigger) `cargo build -p syx-cli --release`.
#
# Chicken-egg: a tag-matching embed short-circuits ensure_prelude and writes no
# prelude_*.bin. This script zeros the assets and rebuilds tip syx first so cold
# store always runs, then rebuilds again so include_bytes picks up the new blobs.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

HELLO_SRC="$ROOT/examples/hello.sy"
if [[ ! -f "$HELLO_SRC" ]]; then
  echo "error: missing $HELLO_SRC" >&2
  exit 1
fi

OUT_DIR="$ROOT/crates/syx-driver/assets"
mkdir -p "$OUT_DIR"
OUT_BIN="$OUT_DIR/prelude_snapshot.bin"
OUT_RKYV="$OUT_DIR/prelude_vm_image.rkyv"
OUT_MIR="$OUT_DIR/prelude_stdlib_mir.bin"

# Backup before truncate so a failed cold-store cannot leave 0-byte assets.
BAK="$(mktemp -d "${TMPDIR:-/tmp}/syx-prelude-bak.XXXXXX")"
restore_assets() {
  if [[ -s "$BAK/prelude_snapshot.bin" ]]; then
    cp "$BAK/prelude_snapshot.bin" "$OUT_BIN"
    echo "warn: restored $OUT_BIN from pre-gen backup" >&2
  fi
  if [[ -s "$BAK/prelude_vm_image.rkyv" ]]; then
    cp "$BAK/prelude_vm_image.rkyv" "$OUT_RKYV"
    echo "warn: restored $OUT_RKYV from pre-gen backup" >&2
  fi
  if [[ -s "$BAK/prelude_stdlib_mir.bin" ]]; then
    cp "$BAK/prelude_stdlib_mir.bin" "$OUT_MIR"
    echo "warn: restored $OUT_MIR from pre-gen backup" >&2
  fi
}
[[ -s "$OUT_BIN" ]] && cp "$OUT_BIN" "$BAK/prelude_snapshot.bin"
[[ -s "$OUT_RKYV" ]] && cp "$OUT_RKYV" "$BAK/prelude_vm_image.rkyv"
[[ -s "$OUT_MIR" ]] && cp "$OUT_MIR" "$BAK/prelude_stdlib_mir.bin"

WORK="$(mktemp -d "${TMPDIR:-/tmp}/syx-gen-prelude.XXXXXX")"
cleanup() {
  local code=$?
  if [[ $code -ne 0 ]]; then
    restore_assets
  fi
  rm -rf "$WORK" "$BAK"
}
trap cleanup EXIT

echo "invalidating embed assets so cold store can run…"
: > "$OUT_BIN"
: > "$OUT_RKYV"
: > "$OUT_MIR"
echo "building tip syx (empty embed)…"
cargo build -p syx-cli --release

SYX_BIN="$ROOT/target/release/syx"
if [[ ! -x "$SYX_BIN" ]]; then
  echo "error: missing $SYX_BIN after build" >&2
  exit 1
fi

cp "$HELLO_SRC" "$WORK/hello.sy"
# C-5h: permission sandbox default-on; prelude/stdlib includes env HostFns → S024
# without opt-out. Trusted embed generation opts out (≠ claiming OS sandbox).
echo "cold-compiling prelude via $SYX_BIN run --no-permission-sandbox --with-cache…"
"$SYX_BIN" run --no-permission-sandbox --with-cache "$WORK/hello.sy" >/dev/null

PRELUDE="$(find "$WORK/target/cache" -type f -name 'prelude_*.bin' 2>/dev/null | head -n 1 || true)"
if [[ -z "$PRELUDE" || ! -s "$PRELUDE" ]]; then
  echo "error: no prelude_*.bin produced under $WORK/target/cache" >&2
  find "$WORK" -type f 2>/dev/null | head -50 >&2 || true
  exit 1
fi

cp "$PRELUDE" "$OUT_BIN"
echo "wrote $OUT_BIN ($(wc -c <"$OUT_BIN" | tr -d ' ') bytes) from $PRELUDE"

RKYV="$(find "$WORK/target/cache" -type f -name 'prelude_*.rkyv' 2>/dev/null | head -n 1 || true)"
if [[ -z "$RKYV" || ! -s "$RKYV" ]]; then
  echo "error: no prelude_*.rkyv produced under $WORK/target/cache" >&2
  echo "  empty rkyv embed falls back to ~2MB bincode deserialize (noticeable stall on Windows)" >&2
  find "$WORK/target/cache" -type f 2>/dev/null | head -50 >&2 || true
  exit 1
fi
cp "$RKYV" "$OUT_RKYV"
echo "wrote $OUT_RKYV ($(wc -c <"$OUT_RKYV" | tr -d ' ') bytes) from $RKYV"

echo "cold-compiling stdlib MIR via $SYX_BIN run --no-permission-sandbox --wasm --with-cache…"
"$SYX_BIN" run --no-permission-sandbox --wasm --with-cache "$WORK/hello.sy" >/dev/null
STDLIB_MIR="$(find "$WORK/target/cache" -type f -name 'stdlib_mir_*.bin' 2>/dev/null | head -n 1 || true)"
if [[ -z "$STDLIB_MIR" || ! -s "$STDLIB_MIR" ]]; then
  echo "error: no stdlib_mir_*.bin produced under $WORK/target/cache" >&2
  find "$WORK/target/cache" -type f 2>/dev/null | head -50 >&2 || true
  exit 1
fi
cp "$STDLIB_MIR" "$OUT_MIR"
echo "wrote $OUT_MIR ($(wc -c <"$OUT_MIR" | tr -d ' ') bytes) from $STDLIB_MIR"

# Release CI sets SYX_GEN_PRELUDE_SKIP_REBUILD=1: assets are enough for the
# subsequent full-native build's include_bytes; skip a redundant tip rebuild.
if [[ "${SYX_GEN_PRELUDE_SKIP_REBUILD:-}" == "1" ]]; then
  echo "skipping tip rebuild (SYX_GEN_PRELUDE_SKIP_REBUILD=1) — caller must full-native build + check_prelude_embed"
  echo "done — assets ready at $OUT_BIN / $OUT_RKYV / $OUT_MIR"
  exit 0
fi

echo "rebuilding syx so include_bytes picks up the assets…"
cargo build -p syx-cli --release
echo "verifying embed hit…"
bash "$ROOT/scripts/check_prelude_embed.sh" "$ROOT/target/release/syx"
echo "done — assets ready at $OUT_BIN / $OUT_RKYV / $OUT_MIR (gitignored; do not commit)"
echo "note: Windows — use powershell -File scripts/gen_prelude_snapshot.ps1"
