# Backend residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** C-2a…**C-2d** ([matrix Still park](../gates/backend-ci-matrix.md)).  
**Census:** [`c-2e-backend-residual-park-prep-census`](../../plan/harness/census-docs/c-2e-backend-residual-park-prep-census.md).  
**Mirror:** [`manifest-lock-thick-residual-park-prep`](manifest-lock-thick-residual-park-prep.md) / [`macro-embed-thick-residual-park-prep`](macro-embed-thick-residual-park-prep.md).

## Decision

**C-2** remains **`[x]`** (C-2a…d + paid raises C-2b-2…13 closed). After C-2d, matrix **Still park** still names **`net.tls.server` paid raise**, **macOS required full-native**, and **R-50**. This window **inventories** those residuals (plus capability/matrix honesty tension) as four buckets + Unlock checklist; it does **not** perform a C-2b-14-style paid raise, does **not** promote macOS to required full-native, does **not** change the **16×** `native=real` floor, does **not** alter yaml required surfaces, and does **not** reopen the C-2 axis to `[~]`. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Matrix SSOT | **C-2a** | Default hard = VM+MIR+Wasm+browser; native L006 / JIT soft |
| Mirror honesty | **C-2b** | Ban VM-mirror native GA |
| Unpaid demote | **C-2b-1** | unpaid `native=real`→`partial`; soft L006 ≠ exit 0 |
| Paid Linux floor | **C-2b-2** | required `full-native-linux` |
| Paid raises | **C-2b-3…13** | path/file/tcp/sql/http(+types/server/stream/timeout)/file×3/`net.tls.client` → `native=real` (**16**) |
| JIT label | **C-2c** | experimental-real-subset · default off |
| ci.job surface | **C-2d** | 8× `ci.job.*` surface ↔ live yaml ids; soft/hard unchanged |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. `net.tls.server` paid `native=real` raise** | C-2b-14-style entry into `full-native-linux` + capability raise to `native=real` | C-2b-13 tls.client paid; tls.server narrow slices / wasm=real; matrix ≠ paid raise |
| **2. macOS required full-native** | Required macOS LLVM AOT job as hard gate | `ci.job.native-macos` soft/surface (**C-2d**); Linux `full-native-linux` already required |
| **3. Capability / matrix honesty tension** | Unify `status=implemented` vs `native=partial` / unpaid narrative | capabilities.toml notes; C-2b+ unpaid ≠ full-native GA |
| **4. R-50 / daemon GA residual** | R-50 and tls daemon product GA | matrix Still park ≠ R-50；≠ daemon GA |

## Unlock checklist (thick; not product default next)

Before any of the four buckets may land as product GA, a future ADR must define:

1. Paid / required strategy for that bucket, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c2d_*` / paid-raise nails), and  
3. Explicit non-reopen of **C-2a…C-2d** / **C-2b-1…13** thin floors,

with census. Until then: keep C-2a…d floors; **C-2 remains `[x]`** (residual park ≠ axis reopen); **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-2a…d floors; no CI job / capability `native=` behavior change this window.  
- Do **not** raise `net.tls.server` → paid `native=real`.  
- Do **not** promote macOS required full-native.  
- Do **not** rewrite the **16×** `native=real` narrative.  
- Do **not** claim C-0e / C-3 / C-5 `[x]` / maturity bump.

## Non-claims

- ≠ `net.tls.server` paid `native=real` raise / ≠ macOS required full-native  
- ≠ change 16× `native=real` floor / ≠ reopen C-2 as `[~]` / ≠ yaml required-surface change  
- ≠ C-0e unpark / ≠ MethodId unlock#3 实装 / ≠ C-3/C-5 `[x]`  
- ≠ R-50 / ≠ daemon GA / ≠ product default next = Backend residual GA（default remains **park C-0e**）

## Related

- Matrix Still park: [`docs/gates/backend-ci-matrix.md`](../gates/backend-ci-matrix.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-2 / C-2e

## Historical path alias

- `c-2e-backend-residual-park-prep`

