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
    "has **not** been delivered",
    "not published",
    "not an independent holdout result",
    "200/200",
    "198/200",
]
missing = [item for item in required if item not in doc]
if missing:
    print("holdout aggregate doc missing:", ", ".join(missing))
    sys.exit(1)

public = [
    root / "STATUS.md",
    root / "CHANGELOG.md",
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
    text = path.read_text(encoding="utf-8")
    for phrase in banned:
        if phrase in text and "不宣称" not in text and "not an independent" not in text and "不得" not in text:
            print(f"IMPERSONATION {path.relative_to(root)}: {phrase}")
            failed = 1
    # A sentence that equates held-out 200/200 with the independent set.
    if "heldout" in text and "独立留出" in text and "不得" not in text and "不能替代" not in text and "不是" not in text:
        # Allow honest blocked wording; the check below is the hard ban.
        pass
    if "held-out" in text.lower() or "heldout" in text:
        if "independent holdout" in text.lower() and "not" not in text.lower() and "不得" not in text:
            print(f"IMPERSONATION {path.relative_to(root)}: held-out equated with independent holdout")
            failed = 1

if failed:
    print("holdout_aggregates_ok=0")
    sys.exit(1)
print("holdout_aggregates_ok=1")
PY
