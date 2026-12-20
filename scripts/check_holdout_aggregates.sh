#!/usr/bin/env bash
# P1-2: independent holdout results are aggregates only.
# Maintainer held-out scores must not be published as the independent result.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

python3 - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
doc = (root / "docs" / "holdout-aggregates.md").read_text(encoding="utf-8")
required = [
    "has been delivered",
    "150/201",
    "149/201",
    "148/201 (73.6%) | 14 | 12 | 27",
    "150/201 (74.6%) | 12 | 12 | 27",
    "149/201 (74.1%) | 13 | 12 | 27",
    "127/177 (71.8%)",
    "not met",
    "not an independent holdout result",
    "200/200",
    "198/200",
]
missing = [item for item in required if item not in doc]
if missing:
    print("holdout aggregate doc missing:", ", ".join(missing))
    sys.exit(1)

if "has **not** been delivered" in doc:
    print("holdout aggregate doc still says the set was not delivered")
    sys.exit(1)

# Aggregates only: no case sources, expected files, or per-case dumps.
for needle in ("plan/holdout/cases", ".expected", "per-case"):
    if needle in doc and needle != "per-case":
        print(f"holdout aggregate doc publishes a forbidden detail: {needle}")
        sys.exit(1)
if "per-case results" not in doc:
    print("holdout aggregate doc must say per-case results are not published")
    sys.exit(1)

public = [
    root / "STATUS.md",
    root / "CHANGELOG.md",
    root / "docs" / "holdout-aggregates.md",
    root / "plan" / "01-project-status.md",
    root / "plan" / "02-improvement-roadmap.md",
    root / "plan" / "03-maintainer-harness-governance.md",
]
banned = [
    "独立留出达标",
    "独立留出集达标",
    "independent holdout passed",
    "independent holdout result: pass",
]
failed = 0
for path in public:
    if not path.exists():
        continue
    text = path.read_text(encoding="utf-8")
    for phrase in banned:
        if phrase in text and "不宣称" not in text and "not an independent" not in text and "不得" not in text:
            print(f"IMPERSONATION {path.relative_to(root)}: {phrase}")
            failed = 1
    if "held-out" in text.lower() or "heldout" in text:
        if "independent holdout" in text.lower() and "not" not in text.lower() and "不得" not in text:
            print(f"IMPERSONATION {path.relative_to(root)}: held-out equated with independent holdout")
            failed = 1
    if "plan/holdout/cases" in text:
        print(f"CASE LEAK {path.relative_to(root)}")
        failed = 1

if failed:
    print("holdout_aggregates_ok=0")
    sys.exit(1)
print("holdout_aggregates_ok=1")
PY
