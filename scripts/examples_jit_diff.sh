#!/usr/bin/env bash
# J8/J11/J15/J19/J23/J27: allowlist examples — SYX_JIT_TIER2=1 stdout must match SYX_JIT_TIER2=0 on stable markers.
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
echo "== J8/J11 examples JIT differential =="

run_diff() {
  local src="$1"
  local filter="$2"
  local tmp_on tmp_off
  tmp_on=$(mktemp)
  tmp_off=$(mktemp)
  if ! SYX_JIT_TIER2=1 "$SYX" run "$src" >"$tmp_on" 2>&1; then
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

run_comp_strict() {
  local only="$1"
  local label="$2"
  local tmp
  tmp=$(mktemp)
  if ! SYX_JIT_TIER2=1 "$SYX" run --allow-fs --allow-env --allow-net --allow-process \
    examples/comprehensive_demo -- --only "$only" --strict \
    >"$tmp" 2>&1; then
    echo "FAIL: comprehensive_demo $label (JIT on)"
    tail -40 "$tmp" || true
    rm -f "$tmp"
    return 1
  fi
  if ! SYX_JIT_TIER2=0 "$SYX" run --allow-fs --allow-env --allow-net --allow-process \
    examples/comprehensive_demo -- --only "$only" --strict \
    >/dev/null 2>&1; then
    echo "FAIL: comprehensive_demo $label (JIT off)"
    rm -f "$tmp"
    return 1
  fi
  echo "PASS: comprehensive_demo $label"
  rm -f "$tmp"
  return 0
}

echo "-- examples/hello.sy --"
run_diff examples/hello.sy filter_hello || fail=1

echo "-- examples/basic_demo.sy (stable markers) --"
run_diff examples/basic_demo.sy filter_basic || fail=1

echo "-- examples/class_demo.sy (stable markers) --"
run_diff examples/class_demo.sy filter_class || fail=1

echo "-- comprehensive_demo --only basics,strings --strict --"
run_comp_strict "basics,strings" "basics,strings" || fail=1

# J11: expand allowlist with sync, non-async lang suites.
echo "-- comprehensive_demo --only operators,collections --strict --"
run_comp_strict "operators,collections" "operators,collections" || fail=1

# J15: functions suite (no async; closures/HOF may deopt honestly, --strict still green).
echo "-- comprehensive_demo --only functions --strict --"
run_comp_strict "functions" "functions" || fail=1

# J19: control_flow + enums (sync; overlaps for-in / switch; Witness/CallIndirect may native).
echo "-- comprehensive_demo --only control_flow,enums --strict --"
run_comp_strict "control_flow,enums" "control_flow,enums" || fail=1

# J23: structs_classes + protocols (CallIndirect/Closure surface after J17–J22).
echo "-- comprehensive_demo --only structs_classes,protocols --strict --"
run_comp_strict "structs_classes,protocols" "structs_classes,protocols" || fail=1

# J27: properties + inheritance + extensions (CallWitness; CallSuper may honest-deopt).
echo "-- comprehensive_demo --only properties,inheritance,extensions --strict --"
run_comp_strict "properties,inheritance,extensions" "properties,inheritance,extensions" || fail=1

# J31: generics + macros + access_control (sync; CallSuper native after J29).
echo "-- comprehensive_demo --only generics,macros,access_control --strict --"
run_comp_strict "generics,macros,access_control" "generics,macros,access_control" || fail=1

# J35: memory suite (sync; ValueEq native after J33 — not errors/Throw).
echo "-- comprehensive_demo --only memory --strict --"
run_comp_strict "memory" "memory" || fail=1

# J42: stdlib.math (Int Host / numeric CallHost; not errors/host.*).
echo "-- comprehensive_demo --only stdlib.math --strict --"
run_comp_strict "stdlib.math" "stdlib.math" || fail=1

# J45: stdlib.text_json (JSON/codec/hasher CallHost; not errors/host.*).
echo "-- comprehensive_demo --only stdlib.text_json --strict --"
run_comp_strict "stdlib.text_json" "stdlib.text_json" || fail=1

# J47: stdlib.time_path (Time/Instant/DateTime/FilePath CallHost; not File/Http).
echo "-- comprehensive_demo --only stdlib.time_path --strict --"
run_comp_strict "stdlib.time_path" "stdlib.time_path" || fail=1

# J50: host.io (File/Env/Process/sleep CallHost; not Http/net).
echo "-- comprehensive_demo --only host.io --strict --"
run_comp_strict "host.io" "host.io" || fail=1

# J53: lang.errors harness-only (all SKIP / MIR084); honest deopt — no Throw native / ≠ errors GA.
echo "-- comprehensive_demo --only errors --strict --"
run_comp_strict "errors" "errors" || fail=1

if [[ $fail -ne 0 ]]; then
  echo "RESULT: FAIL"
  exit 1
fi
echo "RESULT: OK"
