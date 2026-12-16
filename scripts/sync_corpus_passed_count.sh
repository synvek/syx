#!/usr/bin/env bash
# P2-5: write corpus `passed=` from verify_corpus.sh into corpus-passed.count.
# Docs must cite this file (or script output), never hand-copy a stale integer.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
OUT="${CORPUS_PASSED_COUNT_FILE:-corpus-passed.count}"
# Capture summary line even when gate fails (still record counted passes).
set +e
SUMMARY="$(bash scripts/verify_corpus.sh 2>&1 | tee /dev/stderr | grep -E '^passed=' | tail -n1)"
STATUS=$?
set -e
if [[ -z "$SUMMARY" ]]; then
  echo "sync_corpus_passed_count: no passed= line from verify_corpus.sh" >&2
  exit 1
fi
# passed=N failed=… → N
N="${SUMMARY#passed=}"
N="${N%% *}"
N="${N%%failed=*}"
printf '%s\n' "$N" >"$OUT"
echo "wrote $OUT=$N (from $SUMMARY)"
# Mirror into plan/01 marker comment for humans (single source still the count file).
if [[ -f plan/01-project-status.md ]]; then
  if grep -q '<!-- corpus-passed-count:' plan/01-project-status.md; then
    # portable in-place: rewrite the HTML comment line
    tmp="$(mktemp)"
    sed "s|<!-- corpus-passed-count:.*-->|<!-- corpus-passed-count: ${N} (scripts/sync_corpus_passed_count.sh) -->|" \
      plan/01-project-status.md >"$tmp"
    mv "$tmp" plan/01-project-status.md
  fi
fi
exit "$STATUS"
