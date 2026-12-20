#!/usr/bin/env bash
# Language-book conformance matrix (tests/conformance).
# Status: pass | compile-diag | wrong-value | skip
# P0-5: exact stdout vs name.expected; gate requires wrong_value==0 and pass rate ≥ MIN_PCT.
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
DIR="${CONFORMANCE_DIR:-tests/conformance}"
MANIFEST="${CONFORMANCE_MANIFEST:-$DIR/manifest.txt}"
TIMEOUT="${CONFORMANCE_TIMEOUT_SECS:-90}"
MIN_PCT="${CONFORMANCE_MIN_PCT:-95}"
OUT_DIR="${CONFORMANCE_OUT:-$DIR/out}"
mkdir -p "$OUT_DIR"

python3 - "$SYX" "$DIR" "$MANIFEST" "$TIMEOUT" "$MIN_PCT" "$OUT_DIR" <<'PY'
import json, os, subprocess, sys, tempfile
from pathlib import Path

syx, directory, manifest_path, timeout_s, min_pct, out_dir = sys.argv[1:7]
timeout_s = int(timeout_s)
min_pct = int(min_pct)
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
    name, cat = parts[0], parts[1]
    rows.append((name, cat))

results = []
promised_total = promised_pass = wrong_value = compile_diag = 0


def normalize_stdout(s: str) -> str:
    # Strip trailing whitespace per line; ensure trailing newline if non-empty.
    lines = [ln.rstrip() for ln in s.replace("\r", "").splitlines()]
    while lines and lines[-1] == "":
        lines.pop()
    if not lines:
        return ""
    return "\n".join(lines) + "\n"


for name, cat in rows:
    src = directory / f"{name}.sy"
    expected_path = directory / f"{name}.expected"
    status = "skip"
    detail = ""
    got = ""
    ec = None
    if not src.is_file():
        status = "compile-diag"
        detail = "missing source"
        if cat == "promised":
            promised_total += 1
            compile_diag += 1
    else:
        with tempfile.NamedTemporaryFile(delete=False) as out_f, tempfile.NamedTemporaryFile(
            delete=False
        ) as err_f:
            out_path, err_path = out_f.name, err_f.name
        try:
            extra = os.environ.get("SYX_RUN_ARGS", "").split()
            proc = subprocess.run(
                ["perl", "-e", "alarm shift; exec @ARGV", str(timeout_s), syx, "run", *extra, str(src)],
                stdout=open(out_path, "wb"),
                stderr=open(err_path, "wb"),
                stdin=subprocess.DEVNULL,
            )
            ec = proc.returncode
            got = normalize_stdout(
                Path(out_path).read_text(encoding="utf-8", errors="replace")
            )
            err = Path(err_path).read_text(encoding="utf-8", errors="replace")
        finally:
            for p in (out_path, err_path):
                try:
                    os.unlink(p)
                except OSError:
                    pass

        if cat in ("unsupported", "gap", "disputed"):
            status = "skip"
            detail = cat
        else:
            promised_total += 1
            if not expected_path.is_file():
                status = "compile-diag"
                compile_diag += 1
                detail = "missing .expected"
            elif ec != 0:
                status = "compile-diag"
                compile_diag += 1
                detail = (err.strip().splitlines() or [f"exit {ec}"])[-1][:200]
            else:
                expect = normalize_stdout(
                    expected_path.read_text(encoding="utf-8", errors="replace")
                )
                if got == expect:
                    status = "pass"
                    promised_pass += 1
                else:
                    status = "wrong-value"
                    wrong_value += 1
                    detail = f"stdout mismatch (got {len(got)}B, expect {len(expect)}B)"

    print(f"{name:<24} {cat:<12} {status}")
    results.append(
        {
            "name": name,
            "category": cat,
            "status": status,
            "exit_code": ec,
            "detail": detail,
        }
    )

pct = (promised_pass * 100 // promised_total) if promised_total else 0
summary = {
    "promised_pass": promised_pass,
    "promised_total": promised_total,
    "pct": pct,
    "wrong_value": wrong_value,
    "compile_diag": compile_diag,
    "min_pct": min_pct,
    "syx": syx,
}
# P0-5: wrong_value must be 0 for gate_ok.
gate_ok = pct >= min_pct and wrong_value == 0
summary["conformance_gate_ok"] = 1 if gate_ok else 0

(out_dir / "matrix.json").write_text(
    json.dumps({"summary": summary, "cases": results}, indent=2) + "\n", encoding="utf-8"
)

md_lines = [
    "# Conformance matrix",
    "",
    f"- promised: **{promised_pass}/{promised_total}** ({pct}%)",
    f"- wrong-value: **{wrong_value}**",
    f"- compile-diag: **{compile_diag}**",
    f"- gate (≥{min_pct}% and wrong_value=0): **{'ok' if gate_ok else 'FAIL'}**",
    "",
    "| name | category | status | detail |",
    "|------|----------|--------|--------|",
]
for r in results:
    detail = (r.get("detail") or "").replace("|", "\\|")
    md_lines.append(f"| `{r['name']}` | {r['category']} | {r['status']} | {detail} |")
(out_dir / "matrix.md").write_text("\n".join(md_lines) + "\n", encoding="utf-8")

print(
    f"promised_pass={promised_pass} promised_total={promised_total} pct={pct} "
    f"wrong_value={wrong_value} compile_diag={compile_diag}"
)
print(f"conformance_gate_ok={1 if gate_ok else 0}")
sys.exit(0 if gate_ok else 1)
PY
