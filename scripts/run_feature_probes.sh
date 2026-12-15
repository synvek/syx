#!/usr/bin/env bash
# Compatibility wrapper: feature probes live under tests/conformance.
# Prefer: bash scripts/run_conformance.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export CONFORMANCE_DIR="${CONFORMANCE_DIR:-$ROOT/tests/conformance}"
export CONFORMANCE_MANIFEST="${CONFORMANCE_MANIFEST:-$CONFORMANCE_DIR/manifest.txt}"
exec bash "$ROOT/scripts/run_conformance.sh"
