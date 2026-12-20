#!/usr/bin/env bash
# P1-6: ConstNil / ObjectGet sites in mir_lower*.rs may only decrease.
# Known-key loads are FieldGet. Remaining sites are listed in this script's comments
# via the allow file scripts/mir_fallback_ratchet.allow.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

python3 - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
allow_path = root / "scripts" / "mir_fallback_ratchet.allow"
limit = None
for line in allow_path.read_text(encoding="utf-8").splitlines():
    line = line.strip()
    if line.startswith("max_total="):
        limit = int(line.split("=", 1)[1])
if limit is None:
    raise SystemExit("missing max_total in scripts/mir_fallback_ratchet.allow")

nil = 0
obj = 0
sites = []
for path in sorted((root / "crates" / "syx-mir" / "src").glob("mir_lower*.rs")):
    for i, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if "MirOp::ConstNil" in line:
            nil += 1
            sites.append(f"{path.relative_to(root)}:{i}:ConstNil")
        if "MirOp::ObjectGet" in line:
            obj += 1
            sites.append(f"{path.relative_to(root)}:{i}:ObjectGet")

total = nil + obj
print(f"const_nil={nil} object_get={obj} total={total} max_total={limit}")
for site in sites:
    print(site)
if total > limit:
    print("mir_fallback_ratchet_ok=0")
    sys.exit(1)
if total >= 10:
    print("mir_fallback_ratchet_ok=0 need total < 10")
    sys.exit(1)
print("mir_fallback_ratchet_ok=1")
PY
