#!/usr/bin/env bash
# J8: allowlist examples — default JIT stdout must match SYX_JIT_TIER2=0 on stable markers.
# Usage: scripts/examples_jit_diff.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
SYX="${SYX:-./target/debug/syx}"
if [[ ! -x "$SYX" ]]; then
  cargo build -p syx-cli
  SYX=./target/debug/syx
fi

normalize() {
  # Strip trailing whitespace; ensure final newline for stable diff.
  sed -e 's/[[:space:]]*$//' | awk 'NF{print} END{if(NR) print ""}' | sed '/^$/d'
}

# Stable markers: exclude Int.random / Hasher debug / other nondeterministic lines.
filter_hello() { normalize; }

filter_basic() {
  # Keep labels and known fixed values from basic_demo.sy (skip random/hasher dumps).
  grep -E '^(Hello,|Greeter$|3\.14$|3\.141592653589793$|\[a, b, c\]$|^[abc]$|^[123]$|Begin$|Sync$|End$|Test func$|os-info-test-exception$|3a6eb0790f39ac87c94f3856b2dd2c5d110e6811602261a9a923d3bb23adc8b7$|110$)' \
    | normalize || true
}

filter_class() {
  grep -E '^(Hello,|Greeter$|Hello, Greeter!$|^[0-9]+$)' | normalize || true
}

fail=0
echo "== J8 examples JIT differential =="

run_diff() {
  local src="$1"
  local filter="$2"
  local tmp_on tmp_off
  tmp_on=$(mktemp)
  tmp_off=$(mktemp)
  if ! "$SYX" run "$src" >"$tmp_on" 2>&1; then
    echo "RUN FAIL (JIT on): $src"
    head -20 "$tmp_on"
    rm -f "$tmp_on" "$tmp_off"
    return 1
  fi
  if ! SYX_JIT_TIER2=0 "$SYX" run "$src" >"$tmp_off" 2>&1; then
    echo "RUN FAIL (JIT off): $src"
    head -20 "$tmp_off"
    rm -f "$tmp_on" "$tmp_off"
    return 1
  fi
  if ! diff -u <("$filter" <"$tmp_off") <("$filter" <"$tmp_on"); then
    echo "DIFF FAIL: $src"
    rm -f "$tmp_on" "$tmp_off"
    return 1
  fi
  echo "PASS: $src"
  rm -f "$tmp_on" "$tmp_off"
  return 0
}

echo "-- examples/hello.sy --"
run_diff examples/hello.sy filter_hello || fail=1

echo "-- examples/basic_demo.sy (stable markers) --"
run_diff examples/basic_demo.sy filter_basic || fail=1

echo "-- examples/class_demo.sy (stable markers) --"
run_diff examples/class_demo.sy filter_class || fail=1

echo "-- comprehensive_demo --only basics,strings --strict --"
if ! "$SYX" run --allow-fs --allow-env --allow-net --allow-process \
  examples/comprehensive_demo -- --only basics,strings --strict \
  >/tmp/syx-comp-jit-$$.txt 2>&1; then
  echo "FAIL: comprehensive_demo basics,strings"
  tail -40 /tmp/syx-comp-jit-$$.txt || true
  fail=1
else
  echo "PASS: comprehensive_demo basics,strings"
fi
rm -f /tmp/syx-comp-jit-$$.txt

if [[ $fail -ne 0 ]]; then
  echo "RESULT: FAIL"
  exit 1
fi
echo "RESULT: OK"
