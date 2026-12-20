#!/usr/bin/env bash
# Public appendix-C regression (tests/appendix_c). Exact stdout for promised.
# P0-7: unset SYX_JIT_TIER2 uses the product default (JIT on). Set SYX_JIT_TIER2=0 for the interpreter leg.
# Optional SYX_RUN_ARGS (e.g. --wasm) is appended to `syx run`.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

SYX="${SYX:-}"
if [[ -z "$SYX" ]]; then
  if [[ -x ./target/release/syx ]]; then
    SYX=./target/release/syx
  else
    cargo build -p syx-cli --release
    SYX=./target/release/syx
  fi
fi
DIR="${APPENDIX_C_DIR:-tests/appendix_c}"
MANIFEST="${APPENDIX_C_MANIFEST:-$DIR/manifest.txt}"
TIMEOUT="${APPENDIX_C_TIMEOUT_SECS:-60}"
OUT_DIR="${APPENDIX_C_OUT:-$DIR/out}"
mkdir -p "$OUT_DIR"

python3 - "$SYX" "$DIR" "$MANIFEST" "$TIMEOUT" "$OUT_DIR" <<'PY'
import json, os, subprocess, sys, tempfile
from pathlib import Path

syx, directory, manifest_path, timeout_s, out_dir = sys.argv[1:6]
timeout_s = int(timeout_s)
directory = Path(directory)
out_dir = Path(out_dir)

rows = []
for line in Path(manifest_path).read_text(encoding="utf-8").splitlines():
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    parts = line.split("|", 2)
    if len(parts) < 2:
        continue
    rows.append((parts[0], parts[1]))


def normalize_stdout(s: str) -> str:
    lines = [ln.rstrip() for ln in s.replace("\r", "").splitlines()]
    while lines and lines[-1] == "":
        lines.pop()
    if not lines:
        return ""
    return "\n".join(lines) + "\n"


promised_total = promised_pass = wrong_value = compile_diag = gap_skip = disputed_skip = 0
results = []

for name, cat in rows:
    src = directory / f"{name}.sy"
    exp_path = directory / f"{name}.expected"
    if not src.exists():
        results.append({"name": name, "category": cat, "status": "missing"})
        continue
    if cat == "gap":
        gap_skip += 1
        results.append({"name": name, "category": cat, "status": "skip"})
        continue
    if cat == "disputed":
        disputed_skip += 1
        results.append({"name": name, "category": cat, "status": "skip"})
        continue
    if cat == "diag":
        promised_total += 1
        extra = os.environ.get("SYX_RUN_ARGS", "").split()
        proc = subprocess.run(
            [syx, "run", "--no-permission-sandbox", *extra, str(src)],
            capture_output=True,
            text=True,
            timeout=timeout_s,
            env=os.environ.copy(),
        )
        needle = exp_path.read_text(encoding="utf-8").strip() if exp_path.exists() else ""
        err = (proc.stderr or "") + (proc.stdout or "")
        if proc.returncode != 0 and needle and needle in err and not (proc.stdout or "").strip():
            promised_pass += 1
            results.append({"name": name, "category": cat, "status": "pass"})
        else:
            compile_diag += 1
            results.append({"name": name, "category": cat, "status": "compile-diag", "detail": err[-400:]})
        continue
    promised_total += 1
    with tempfile.NamedTemporaryFile(mode="w", suffix=".out", delete=False) as tf:
        out_path = tf.name
    try:
        extra = os.environ.get("SYX_RUN_ARGS", "").split()
        proc = subprocess.run(
            [syx, "run", "--no-permission-sandbox", *extra, str(src)],
            capture_output=True,
            text=True,
            timeout=timeout_s,
            env=os.environ.copy(),
        )
    except subprocess.TimeoutExpired:
        results.append({"name": name, "category": cat, "status": "timeout"})
        compile_diag += 1
        continue
    got = normalize_stdout(proc.stdout or "")
    Path(out_path).write_text(got, encoding="utf-8")
    if proc.returncode != 0:
        compile_diag += 1
        err = (proc.stderr or proc.stdout or "")[-400:]
        results.append({"name": name, "category": cat, "status": "compile-diag", "detail": err})
        continue
    if not exp_path.exists():
        wrong_value += 1
        results.append({"name": name, "category": cat, "status": "missing-expected"})
        continue
    expected = normalize_stdout(exp_path.read_text(encoding="utf-8"))
    if got == expected:
        promised_pass += 1
        results.append({"name": name, "category": cat, "status": "pass"})
    else:
        wrong_value += 1
        results.append({
            "name": name,
            "category": cat,
            "status": "wrong-value",
            "got": got,
            "expected": expected,
        })

summary = {
    "promised_total": promised_total,
    "promised_pass": promised_pass,
    "wrong_value": wrong_value,
    "compile_diag": compile_diag,
    "gap_skip": gap_skip,
    "disputed_skip": disputed_skip,
    "pass_rate": (promised_pass / promised_total) if promised_total else 1.0,
    "results": results,
}
(out_dir / "matrix.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
lines = [
    f"# appendix-C matrix",
    f"",
    f"- promised: {promised_pass}/{promised_total}",
    f"- wrong_value: {wrong_value}",
    f"- compile_diag: {compile_diag}",
    f"- gap_skip: {gap_skip}",
    f"- disputed_skip: {disputed_skip}",
    f"",
    "| name | status |",
    "|------|--------|",
]
for r in results:
    lines.append(f"| {r['name']} | {r['status']} |")
(out_dir / "matrix.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"appendix_c_ok={1 if wrong_value == 0 and compile_diag == 0 else 0}")
print(f"promised={promised_pass}/{promised_total} wrong_value={wrong_value} compile_diag={compile_diag} gap_skip={gap_skip} disputed_skip={disputed_skip}")
sys.exit(0 if wrong_value == 0 and compile_diag == 0 else 1)
PY
