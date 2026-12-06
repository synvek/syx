#!/usr/bin/env bash
# P2-3: public version SSOT gate — workspace semver vs banners / capability / manifest.
# Required CI (lint). Does not depend on relocated credibility-meta paths.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "== verify_version_ssot (P2-3) =="

python3 - <<'PY'
from pathlib import Path
import re
import json
import sys

cargo = Path("Cargo.toml").read_text(encoding="utf-8")
m = re.search(r'\[workspace\.package\][\s\S]*?^version\s*=\s*"([^"]+)"', cargo, re.M)
if not m:
    raise SystemExit("missing workspace.package version")
V = m.group(1)
print(f"workspace_semver={V}")

def must_contain(path: str, needle: str):
    t = Path(path).read_text(encoding="utf-8")
    if needle not in t:
        raise SystemExit(f"{path}: missing {needle!r}")

for p in (
    "docs/README.md",
    "docs/zh/README.zh-CN.md",
    "books/README.md",
    "docs/adr/current.md",
):
    must_contain(p, V)

p01 = Path("plan/01-project-status.md").read_text(encoding="utf-8")
if not re.search(rf"Crate / workspace \| \*\*{re.escape(V)}\*\*", p01):
    raise SystemExit(f"plan/01 must declare Crate/workspace {V}")

for toml_path in (
    "packages/internal/capabilities.toml",
    "packages/internal/host_fn_capabilities.toml",
    "packages/internal/mir_op_capabilities.toml",
):
    must_contain(toml_path, f'syx_version = "{V}"')

manifest = json.loads(Path("packages/internal/manifest.json").read_text(encoding="utf-8"))
if manifest.get("version") != V:
    raise SystemExit(f"manifest.json version {manifest.get('version')!r} != {V}")

for gj in (
    "packages/internal/capabilities.generated.json",
    "packages/internal/host_fn_capabilities.generated.json",
    "packages/internal/mir_op_capabilities.generated.json",
):
    d = json.loads(Path(gj).read_text(encoding="utf-8"))
    sv = None
    if isinstance(d.get("meta"), dict):
        sv = d["meta"].get("syx_version")
    if sv is None:
        meta = d.get("meta") or d
        if isinstance(meta, dict):
            sv = meta.get("syx_version")
        if sv is None and isinstance(d, dict):
            sv = d.get("syx_version")
    if sv != V:
        raise SystemExit(f"{gj}: syx_version {sv!r} != {V}")

pkg = json.loads(Path("editors/vscode-syx/package.json").read_text(encoding="utf-8"))
if pkg.get("version") != V:
    raise SystemExit(f"editors/vscode-syx/package.json version {pkg.get('version')!r} != {V}")

print("version_ssot_ok=1")
PY

echo "OK: version SSOT aligned to workspace"
