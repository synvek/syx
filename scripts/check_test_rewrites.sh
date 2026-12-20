#!/usr/bin/env bash
# P1-1: promised/diag test sources (and any other manifest row with a source) are locked by SHA-256.
# A hash mismatch fails. Updating a lock requires Test-Rewrite: in the commit
# message (or SYX_TEST_REWRITE=1 for a local lock refresh that is not a commit).
# Prints each locked source relative to its first landing commit when history exists.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

python3 - "$ROOT" <<'PY'
import hashlib, os, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1])
suites = [
    root / "tests" / "conformance",
    root / "tests" / "appendix_c",
]
locked_cats = {"promised", "diag"}

def sha256(path: Path) -> str:
    h = hashlib.sha256()
    h.update(path.read_bytes())
    return h.hexdigest()

def manifest_rows(directory: Path):
    rows = []
    for line in (directory / "manifest.txt").read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split("|")
        if len(parts) < 2:
            continue
        rows.append((parts[0], parts[1]))
    return rows

def read_lock(directory: Path):
    lock = directory / "manifest.lock"
    if not lock.is_file():
        raise SystemExit(f"missing {lock.relative_to(root)}")
    entries = {}
    for line in lock.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, digest = line.split()
        entries[name] = digest
    return entries

def git_ok():
    try:
        subprocess.check_output(["git", "rev-parse", "--is-inside-work-tree"], cwd=root, stderr=subprocess.DEVNULL)
        return True
    except (subprocess.CalledProcessError, FileNotFoundError):
        return False

def first_land(rel: str):
    try:
        out = subprocess.check_output(
            ["git", "log", "--diff-filter=A", "--follow", "--format=%H", "--", rel],
            cwd=root,
            text=True,
            stderr=subprocess.DEVNULL,
        ).strip().splitlines()
    except subprocess.CalledProcessError:
        return None
    return out[-1] if out else None

def commit_messages_since_base():
    base = os.environ.get("SYX_REWRITE_BASE", "")
    if not base:
        # PR base if present; otherwise the previous commit.
        base = os.environ.get("GITHUB_BASE_REF", "")
        if base:
            base = f"origin/{base}"
        else:
            base = "HEAD~1"
    try:
        return subprocess.check_output(
            ["git", "log", "--format=%B", f"{base}..HEAD"],
            cwd=root,
            text=True,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        try:
            return subprocess.check_output(
                ["git", "log", "-1", "--format=%B"],
                cwd=root,
                text=True,
                stderr=subprocess.DEVNULL,
            )
        except subprocess.CalledProcessError:
            return ""

failed = 0
rewritten = []
in_git = git_ok()

for directory in suites:
    rows = manifest_rows(directory)
    lock = read_lock(directory)
    expected_names = []
    for name, cat in rows:
        src = directory / f"{name}.sy"
        # Skipped categories stay locked when a source exists, so a restored
        # original cannot be silently swapped while parked as gap/unsupported.
        if cat not in locked_cats and not src.is_file():
            continue
        expected_names.append(name)
        if not src.is_file():
            print(f"MISSING {src.relative_to(root)}")
            failed = 1
            continue
        digest = sha256(src)
        locked = lock.get(name)
        if locked is None:
            print(f"UNLOCKED {src.relative_to(root)}")
            failed = 1
            continue
        if locked != digest:
            print(f"HASH_MISMATCH {src.relative_to(root)}")
            print(f"  lock {locked}")
            print(f"  file {digest}")
            failed = 1
            rewritten.append(src.relative_to(root).as_posix())
        if in_git:
            rel = src.relative_to(root).as_posix()
            land = first_land(rel)
            if land:
                diff = subprocess.run(
                    ["git", "diff", "--no-ext-diff", land, "--", rel],
                    cwd=root,
                    text=True,
                    capture_output=True,
                )
                if diff.stdout.strip():
                    print(f"REWRITE_VS_FIRST_LAND {rel} first={land[:12]}")
                    sys.stdout.write(diff.stdout)
                    if not diff.stdout.endswith("\n"):
                        sys.stdout.write("\n")
    extra = sorted(set(lock) - set(expected_names))
    for name in extra:
        print(f"LOCK_EXTRA {directory.relative_to(root)}/{name}")
        failed = 1
    awaiting = directory / "awaiting-original.txt"
    if awaiting.is_file():
        print(f"AWAITING_ORIGINAL {awaiting.relative_to(root)}")

# Lock updates and source rewrites both need an explicit rewrite note.
if in_git and os.environ.get("SYX_TEST_REWRITE") != "1":
    try:
        changed = subprocess.check_output(
            ["git", "diff", "--name-only", "HEAD"],
            cwd=root,
            text=True,
            stderr=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError:
        changed = ""
    lock_dirty = any(
        line.strip().endswith("manifest.lock") for line in changed.splitlines()
    )
    # Also inspect commits not yet compared when the tree is clean but HEAD rewrote a lock.
    messages = commit_messages_since_base()
    head_msg = ""
    try:
        head_msg = subprocess.check_output(
            ["git", "log", "-1", "--format=%B"], cwd=root, text=True, stderr=subprocess.DEVNULL
        )
    except subprocess.CalledProcessError:
        pass
    noted = "Test-Rewrite:" in messages or "Test-Rewrite:" in head_msg
    if lock_dirty and not noted:
        print("LOCK_CHANGED_WITHOUT_Test-Rewrite")
        failed = 1
    if rewritten and not noted:
        print("SOURCE_CHANGED_WITHOUT_Test-Rewrite")
        failed = 1

if failed:
    print("test_rewrite_ok=0")
    sys.exit(1)
print("test_rewrite_ok=1")
PY
