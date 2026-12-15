#!/usr/bin/env bash
# P0a / SYX-QUAL-001: tutorial + examples corpus gate.
# Known-failures may only shrink (unexpected fail OR stale listed pass → red).
# Hygiene: bounded loops only.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ -n "${CORPUS_UPDATE_EXPECTED:-}" ]]; then
  echo "FAIL: CORPUS_UPDATE_EXPECTED is forbidden; update .expected via explicit review" >&2
  exit 1
fi

# Prefer explicit SYX=. CI should `cargo build -p syx-cli --release` then SYX=./target/release/syx.
# Do not auto-pick a stale release binary over a newer debug build.
SYX="${SYX:-}"
if [[ -z "$SYX" ]]; then
  if [[ "${CORPUS_RELEASE:-}" == "1" ]]; then
    cargo build -p syx-cli --release
    SYX=./target/release/syx
  else
    cargo build -p syx-cli
    SYX=./target/debug/syx
  fi
fi

KNOWN="${CORPUS_KNOWN_FAILURES:-corpus-known-failures.txt}"
SKIP="${CORPUS_SKIP:-corpus-skip.txt}"
BASELINE_COUNT_FILE="${CORPUS_BASELINE_COUNT:-corpus-known-failures.count}"

echo "== SYX corpus gate (P0a) =="
echo "syx=$SYX"

# Workspace version must match syx --version.
ws_ver=$(python3 - <<'PY'
import re
from pathlib import Path
text = Path("Cargo.toml").read_text(encoding="utf-8")
# [workspace.package] version
m = re.search(r"\[workspace\.package\]\s*\n(?:[^\n]*\n)*?version\s*=\s*\"([^\"]+)\"", text)
if not m:
    raise SystemExit("workspace.package version missing")
print(m.group(1))
PY
)
ver_line=$("$SYX" --version 2>&1 | head -1)
echo "workspace=$ws_ver syx_version_line=$ver_line"
echo "$ver_line" | grep -q "$ws_ver" || {
  echo "FAIL: syx --version must contain workspace $ws_ver" >&2
  exit 1
}

is_skipped() {
  local rel="$1"
  [[ -f "$SKIP" ]] || return 1
  grep -Fxq "$rel" "$SKIP" || grep -E "^${rel}([[:space:]]|#|$)" "$SKIP" >/dev/null 2>&1
}

read_args() {
  # First // syx-run-args: line in file → extra args for syx run.
  local f="$1"
  local line
  line=$(grep -m1 -E '^[[:space:]]*//[[:space:]]*syx-run-args:' "$f" 2>/dev/null || true)
  if [[ -z "$line" ]]; then
    echo ""
    return
  fi
  # Trim leading/trailing IFS so zsh/bash both pass clean argv tokens.
  local args="${line#*:}"
  args="${args#"${args%%[![:space:]]*}"}"
  args="${args%"${args##*[![:space:]]}"}"
  echo "$args"
}

fail=0
unexpected=0
stale=0
passed=0
failed=0
stdout_mismatch=0
declare -a actual_fails=()

# Opt-in sidecar gold: "$src.expected". Missing → exit-code only (unchanged).
# Normalize like book doctest: CRLF→LF + strip trailing newlines.
normalize_stdout_file() {
  local f="$1"
  python3 - "$f" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1])
data = p.read_bytes().replace(b"\r\n", b"\n").replace(b"\r", b"\n")
text = data.decode("utf-8", errors="replace")
# Allow `# audited-by:` headers in *.expected (strip #-comment lines only from gold).
if p.name.endswith(".expected"):
    lines = [ln for ln in text.split("\n") if not ln.startswith("#")]
    text = "\n".join(lines)
text = text.rstrip("\n")
print(text, end="")
PY
}

compare_expected() {
  local rel="$1"
  local src="$2"
  local gold="${src}.expected"
  [[ -f "$gold" ]] || return 0
  local got exp
  got=$(normalize_stdout_file /tmp/syx-corpus-out.txt)
  exp=$(normalize_stdout_file "$gold")
  if [[ "$got" == "$exp" ]]; then
    return 0
  fi
  echo "STDOUT_MISMATCH $rel" >&2
  stdout_mismatch=$((stdout_mismatch + 1))
  fail=1
  return 1
}

run_one() {
  local rel="$1"
  local src="$2"
  if is_skipped "$rel"; then
    echo "SKIP $rel"
    return 0
  fi
  local extra
  extra=$(read_args "$src")
  # P0c D10: default-on permission sandbox is the corpus口径 again.
  # Files that need grants declare `// syx-run-args: --allow-*` (or project
  # `[permissions]`); do not grow known-failures for missing grants.
  # Per-file wall clock (hangs ≠ pass). macOS has no GNU timeout; use perl alarm.
  local ec=0
  # shellcheck disable=SC2086
  perl -e 'alarm shift; exec @ARGV' "${CORPUS_TIMEOUT_SECS:-30}" \
    "$SYX" run $extra "$src" >/tmp/syx-corpus-out.txt 2>/tmp/syx-corpus-err.txt </dev/null \
    || ec=$?
  if [[ "$ec" -eq 0 ]]; then
    if compare_expected "$rel" "$src"; then
      echo "PASS $rel"
      passed=$((passed + 1))
      if [[ -f "$KNOWN" ]] && grep -Fxq "$rel" "$KNOWN"; then
        echo "STALE_KNOWN_FAILURE (now passes; remove from $KNOWN): $rel" >&2
        stale=$((stale + 1))
        fail=1
      fi
    else
      echo "FAIL $rel"
      failed=$((failed + 1))
      actual_fails+=("$rel")
    fi
  else
    if [[ "$ec" -eq 142 ]]; then
      echo "TIMEOUT (${CORPUS_TIMEOUT_SECS:-30}s) $rel" >&2
      echo "TIMEOUT after ${CORPUS_TIMEOUT_SECS:-30}s" >/tmp/syx-corpus-err.txt
    fi
    echo "FAIL $rel"
    failed=$((failed + 1))
    actual_fails+=("$rel")
    if [[ -f "$KNOWN" ]] && grep -Fxq "$rel" "$KNOWN"; then
      :
    else
      echo "UNEXPECTED_FAILURE (add only by shrinking other debt first): $rel" >&2
      head -5 /tmp/syx-corpus-err.txt >&2 || true
      unexpected=$((unexpected + 1))
      fail=1
    fi
  fi
}

echo "-- tutorial --"
shopt -s nullglob
for src in tutorial/*.sy; do
  rel="${src#tutorial/}"
  # Store as tutorial/name for disambiguation
  run_one "tutorial/$rel" "$src"
done

echo "-- examples (entrypoint) --"
# Top-level *.sy and **/main.sy; skip harness helpers without main.
while IFS= read -r -d '' src; do
  rel="${src#./}"
  if is_skipped "$rel"; then
    echo "SKIP $rel"
    continue
  fi
  if ! grep -Eq '(^|[[:space:]])func[[:space:]]+main[[:space:]]*\(' "$src"; then
    echo "SKIP_NO_MAIN $rel"
    continue
  fi
  run_one "$rel" "$src"
done < <(find examples \( -name '*.sy' \) -print0 | sort -z)

# Monotonic known-failures: committed count file is the ceiling (list may only shrink).
if [[ -f "$KNOWN" ]]; then
  known_n=$(grep -Evc '^(#|[[:space:]]*$)' "$KNOWN" || true)
  if [[ -f "$BASELINE_COUNT_FILE" ]]; then
    base_n=$(tr -d '[:space:]' < "$BASELINE_COUNT_FILE")
    echo "known_failures=$known_n baseline_count=$base_n"
    if [[ "$known_n" -gt "$base_n" ]]; then
      echo "FAIL: known-failures grew ($known_n > $base_n); list may only shrink" >&2
      fail=1
    fi
  else
    echo "WARN: missing $BASELINE_COUNT_FILE (write on first land)"
  fi
fi

# E10: optional dual-backend compare (VM vs `syx run --wasm`); divergences list may only shrink.
DIVERGENCES="${CORPUS_BACKEND_DIVERGENCES:-corpus-backend-divergences.txt}"
backend_diverge=0
backend_unlisted=0
if [[ "${CORPUS_DUAL_BACKEND:-1}" == "1" ]]; then
  echo "-- dual-backend (VM vs --wasm) --"
  while IFS= read -r -d '' src; do
    rel="${src#./}"
    gold="${src}.expected"
    [[ -f "$gold" ]] || continue
    if is_skipped "$rel"; then
      continue
    fi
    extra=$(read_args "$src")
    perl -e 'alarm shift; exec @ARGV' "${CORPUS_TIMEOUT_SECS:-30}" \
      "$SYX" run $extra "$src" >/tmp/syx-corpus-vm.txt 2>/dev/null </dev/null || true
    perl -e 'alarm shift; exec @ARGV' "${CORPUS_TIMEOUT_SECS:-30}" \
      "$SYX" run --wasm $extra "$src" >/tmp/syx-corpus-wasm.txt 2>/dev/null </dev/null || true
    vm_out=$(normalize_stdout_file /tmp/syx-corpus-vm.txt)
    wasm_out=$(normalize_stdout_file /tmp/syx-corpus-wasm.txt)
    if [[ "$vm_out" == "$wasm_out" ]]; then
      if [[ -f "$DIVERGENCES" ]] && grep -Fxq "$rel" "$DIVERGENCES"; then
        echo "STALE_BACKEND_DIVERGENCE (now aligned; remove from $DIVERGENCES): $rel" >&2
        fail=1
      fi
      continue
    fi
    backend_diverge=$((backend_diverge + 1))
    if [[ -f "$DIVERGENCES" ]] && grep -Fxq "$rel" "$DIVERGENCES"; then
      echo "REGISTERED_DIVERGENCE $rel"
    else
      echo "UNLISTED_BACKEND_DIVERGENCE $rel" >&2
      backend_unlisted=$((backend_unlisted + 1))
      fail=1
    fi
  done < <(find tutorial examples -name '*.sy' -print0 2>/dev/null | sort -z)
fi

echo "passed=$passed failed=$failed unexpected=$unexpected stale=$stale stdout_mismatch=$stdout_mismatch backend_diverge=$backend_diverge backend_unlisted=$backend_unlisted"
if [[ "$fail" -ne 0 || "$unexpected" -ne 0 || "$stale" -ne 0 ]]; then
  echo "corpus_gate_ok=0"
  exit 1
fi
echo "corpus_gate_ok=1"
exit 0
