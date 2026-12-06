# CI soft-fail registry (P1-5 / SYX-QUAL-002)

> **计量口径（默认 PR 路径）：**  
> `rg -c 'continue-on-error:\s*true' .github/workflows/ci.yml`  
> **Job 级 soft 配额：** 仅计 **job** 上的 `continue-on-error: true`（目标 **≤5**）。  
> Nested **step** soft（如 `windows-smoke` → Host plugin）单列登记，**不**占 job 配额。  
> Nightly 迁出 job **不**计入默认 PR soft 配额。

**Owner 默认：** SYX maintainers · **轴：** P1-5 / M3 soft half · **≠** M3 全勾（仍欠 P1-3 driver &lt;15k）

---

## Default PR (`.github/workflows/ci.yml`) — job soft ≤5

| ID | Kind | Root cause | Expiry | Exit / retire condition |
|----|------|------------|--------|-------------------------|
| `windows-smoke` | job soft | Windows prelude + evergreen smoke unpaid vs Linux required matrix | 2027-03-01 | Promote when Windows prelude embed + smoke stable green 30d; or fold into required Windows shard |
| `windows-smoke` / Host plugin load | **step** soft | `.dll` plugin load flaky / empty plugin list advisory | 2027-03-01 | Fold into job fail-closed when plugin_smoke always enumerated + green |
| `native-linux` | job soft | Default CLI unpaid native (L006); paid floor is `full-native-linux` | 2027-06-01 | Keep soft while unpaid; do **not** soft→required without full-native on this job |
| `native-macos` | job soft | Same L006 unpaid; park-prep contract requires soft | 2027-06-01 | Keep soft; ≠ macOS required full-native (park) |
| `extended-suites` | job soft | Thick driver megagate (hang walls); unpaid vs Core shards | 2027-06-01 | Split/stabilize modules before any soft→required |
| `jit` | job soft | Cranelift Suite-1 experimental; JIT expand frozen | 2027-06-01 | Stay advisory; ≠ production JIT GA / ≠ Suite-1 expand |

**Current job-level soft count:** **5** (`windows-smoke` · `native-linux` · `native-macos` · `extended-suites` · `jit`).

---

## Migrated to nightly (`.github/workflows/nightly.yml`) — not PR soft quota

| ID | Nightly job | Root cause | Notes |
|----|-------------|------------|-------|
| `book-doctest` | `book-doctest` | Full language-guide pass-rate too slow/flaky for merge | R-37 book-pass; hard Format/build stay trunk |
| `browser-e2e` | `browser-e2e` | Playwright / Chromium wall; overlaps hard `browser_failed=0` | Nightly also has `browser-compile` |
| `gui-xvfb` | `gui-xvfb` | SynUI/GUI xvfb unpaid; product SynUI frozen | ≠ SynUI GA |

---

## Required jobs (unchanged P1-5 minimum)

`fmt` · `lint` (clippy) · `test-driver-lang` · `test-corpus` · `test-driver-mir-floor` · `fuzz-smoke`  
(+ other hard jobs: Core driver shards, `full-native-linux`, wasm, …)

---

## Non-claims

- ≠ language GA · ≠ M3 `[x]` · ≠ soft→required for extended / jit / unpaid native  
- ≠ new MIR floor / façade / HostFn arity / MethodId GA
