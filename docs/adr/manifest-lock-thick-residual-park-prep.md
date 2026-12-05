# Manifest↔lock thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** C-4a…**C-4e** ([matrix C-4e](../gates/backend-ci-matrix.md)).  
**Census:** [`c-4f-manifest-lock-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-4f-manifest-lock-thick-residual-park-prep-census.md).  
**Mirror:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) / [`macro-embed-thick-residual-park-prep`](macro-embed-thick-residual-park-prep.md).

## Decision

**C-4** remains **`[x]`** (C-4a…e closed). The residual named after C-4e — **manifest↔lock full reconcile** and **delete SyxLockfile infra fields** — is still **parked**. This window **inventories** those residuals as four buckets + Unlock checklist; it does **not** implement full reconcile, does **not** delete infra fields from schema, does **not** change `graph_to_lockfile` / Locked defaults, and does **not** reopen the C-4 axis to `[~]`. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Git rev pin | **C-4a** | Manifest git requires `rev` (**P043**); Locked Git from lock (**P014**) |
| Locked-by-default install | **C-4b** | Auto/Locked/Unlocked |
| Publish requires lock | **C-4c** | Missing lock → **P014**; `enforce_lock_v16` |
| Lock infra write-stop | **C-4d** | `graph_to_lockfile` omits CDN/farm/billing/marketplace stamps; schema retained |
| Path content hash | **C-4e** | `Path.checksum`; Locked missing/mismatch → **P014** |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Full manifest↔lock reconcile GA** | Bidirectional deps identity/rev/path checksum vs lock `packages` | C-4a git rev; C-4e path checksum; Locked **P014** subset |
| **2. Delete SyxLockfile infra fields GA** | Remove CDN/farm/billing/marketplace fields from schema | C-4d stop-write; `enforce_lock_v12…v16` still accepts old locks |
| **3. Cross-source pin honesty（git∪registry∪path）** | One drift policy across all sources | Per-source gates landed; ≠ unified reconcile story |
| **4. Locked install drift detection beyond P014 subset** | Drift matrix beyond missing/wrong pin·checksum | C-4b modes; C-4c publish lock |

## Unlock checklist (thick; not product default next)

Before any of the four buckets may land as product GA, a future ADR must define:

1. Fail-closed reconcile / schema policy for that bucket, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c4e_*` / `c4d_*`), and  
3. Explicit non-reopen of **C-4a…C-4e** thin floors,

with census. Until then: keep C-4a…e floors; **C-4 remains `[x]`** (residual park ≠ axis reopen); **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-4a…e floors; no `resolver` / `installer` default behavior change this window.  
- Do **not** implement full manifest↔lock reconcile.  
- Do **not** delete `SyxLockfile` infra fields.  
- Do **not** claim C-0e / C-3 / C-5 `[x]` / maturity bump.

## Non-claims

- ≠ full manifest↔lock reconcile GA / ≠ delete SyxLockfile infra fields  
- ≠ change `graph_to_lockfile` / Locked/Auto defaults / ≠ reopen C-4 as `[~]`  
- ≠ C-0e unpark / ≠ MethodId unlock#3 实装 / ≠ C-3/C-5 `[x]`  
- ≠ product default next = lock reconcile GA（default remains **park C-0e**）

## Related

- Matrix C-4e: [`docs/gates/backend-ci-matrix.md`](../gates/backend-ci-matrix.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-4 / C-4f

## Historical path alias

- `c-4f-manifest-lock-thick-residual-park-prep`

