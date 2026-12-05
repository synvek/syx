# Cross-axis thick-unlock convergence ledger

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** Axis-local four-bucket park-preps closed through **C-7d** (last `[~]` axis inventory).  
**Census:** [`c-0z-cross-axis-thick-unlock-convergence-ledger-census`](../../plan/harness/census-docs/c-0z-cross-axis-thick-unlock-convergence-ledger-census.md).  
**Mirror:** [`test-signal-thick-residual-park-prep`](test-signal-thick-residual-park-prep.md) / [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md).

## Decision

Axis-local thick residual inventories are **complete** (nine ADRs). This window adds a **single cross-axis ledger**: meta four buckets that **index** those ADRs, plus a **cross-axis Unlock checklist** for leaving product default 「park C-0e」. It does **not** redefine child buckets, does **not** unpark **C-0e**, does **not** install MethodId unlock#3, does **not** implement any thick GA, and does **not** change `type_checker` / CI / formatter / fuzz. Product default next remains **park C-0e**. **C-0e** remains **`[-]`**.

## Indexed thick park-preps (keep; reference only)

| Window | ADR |
|--------|-----|
| **C-0e-2** | [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) |
| **C-0v8g** | [`host-methodid-park-prep`](host-methodid-park-prep.md) |
| **C-1e** | [`managed-heap-thick-residual-park-prep`](managed-heap-thick-residual-park-prep.md) |
| **C-2e** | [`backend-residual-park-prep`](backend-residual-park-prep.md) |
| **C-3fy** | [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) |
| **C-4f** | [`manifest-lock-thick-residual-park-prep`](manifest-lock-thick-residual-park-prep.md) |
| **C-5i** | [`macro-embed-thick-residual-park-prep`](macro-embed-thick-residual-park-prep.md) |
| **C-7d** | [`test-signal-thick-residual-park-prep`](test-signal-thick-residual-park-prep.md) |
| **C-8g** | [`feedback-thick-residual-park-prep`](feedback-thick-residual-park-prep.md) |

## Meta buckets (index only; still park)

| Meta bucket | Indexes |
|-------------|---------|
| **1. 语义厚 unlock** | C-0e-2 四桶 + C-0v8g 四桶；**C-0e 仍 `[-]`** |
| **2. MIR 厚 unlock** | C-3fy 四桶；旁注 C-3fw/C-3fx 禁重开 |
| **3. `[~]` 运营轴厚 unlock** | C-5i + C-7d + C-8g |
| **4. `[x]` 轴仍 park 厚 GA** | C-1e + C-2e + C-4f；≠ 轴重开 `[~]` |

## Cross-axis Unlock checklist (change product default next)

Before product default next may leave **park C-0e**, a future ADR must:

1. Name the target axis and child-bucket ADR, and  
2. Gate on wasm **46/46**, browser **0**, and the matching contract floors (`c0e*` / `c0v8*` / `c1e*` / `c2e*` / `c3*` / `c4*` / `c5*` / `c7*` / `c8*`), and  
3. Explicitly non-reopen already-closed thin floors for that axis, and  
4. Ship a bounded census,

with SSOT update. Until then: keep all indexed floors; **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Index-only ledger; no child-bucket rewrite.  
- no `type_checker` / CI / formatter / fuzz behavior change this window.  
- Do **not** claim C-0e / C-3 / C-5 / C-7 / C-8 `[x]` / maturity bump.

## Non-claims

- ≠ C-0e unpark / ≠ MethodId unlock#3 实装 / ≠ any thick-bucket GA  
- ≠ redefine C-0e-2…C-8g child buckets / ≠ reopen thin floors  
- ≠ change product default next away from park C-0e this window  
- ≠ C-3/C-5/C-7/C-8 `[x]` / ≠ maturity bump

## Related

- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0 / C-0z  
- Matrix: [`docs/gates/backend-ci-matrix.md`](../gates/backend-ci-matrix.md)

## Historical path alias

- `c-0z-cross-axis-thick-unlock-convergence-ledger`

