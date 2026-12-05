# Test-signal thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** C-7a…**C-7c** ([C-7c Soft park](../../plan/harness/census-docs/c-7c-count-gate-census.md) / [matrix C-7c](../gates/backend-ci-matrix.md)).  
**Census:** [`c-7d-test-signal-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-7d-test-signal-thick-residual-park-prep-census.md).  
**Mirror:** [`feedback-thick-residual-park-prep`](feedback-thick-residual-park-prep.md) / [`managed-heap-thick-residual-park-prep`](managed-heap-thick-residual-park-prep.md).

## Decision

**C-7** remains **`[~]`** (C-7a…c thin floors closed; axis not exited). After C-7c, **C-7c+** still names Farm/CDN scaffold exit, multi-fuzz expansion, soft→required promotion, and giant-module / shard work with **no** prior four-bucket inventory. This window **inventories** those residuals as four buckets + Unlock checklist; it does **not** move scaffolds out of stable, does **not** add fuzz targets, does **not** promote soft jobs to required, does **not** change count-gate **3600/1700**, and does **not** claim C-7 `[x]`. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Fuzz honesty | **C-7a** | `syx_smoke` via lexer；required `fuzz-smoke` `-runs=1` |
| Soft-step fail-closed | **C-7b** | soft job 内吞错 → fail-closed；job 仍 soft |
| Count-gate align | **C-7c** | SSOT **3600/1700** anti-delete；≠ maturity KPI |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Farm/CDN scaffold 外移 stable GA** | 实验伞移出 stable | `01` 产品伞冻结；C-7c+ 表项 |
| **2. 多 fuzz target / benchmark 真信号扩面 GA** | 多 target / 真 benchmark 闸 | C-7a：`syx_smoke` + `-runs=1` |
| **3. soft CI job → required 晋升 GA** | soft→required | C-7b：job 内 fail-closed，job 仍 soft |
| **4. 巨型模块拆分 / 行为测矩阵 shard GA** | crate 拆分 / shard | C-7c count-gate **3600/1700** anti-delete |

## Unlock checklist (thick; not product default next)

Before any of the four buckets may land as product GA, a future ADR must define:

1. Strategy / fail-closed policy for that bucket, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c7a_*`…`c7c_*` nails), and  
3. Explicit non-reopen of **C-7a…C-7c** thin floors,

with census. Until then: keep C-7a…c floors; **C-7 remains `[~]`** (residual park ≠ axis exit); **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-7a…c floors; no CI soft→required / count-gate floor / fuzz-target expansion this window.  
- Do **not** claim Farm/CDN scaffold exit GA / multi-fuzz GA / soft→required / giant-module shard GA.  
- Do **not** claim C-7 `[x]` / C-0e / C-3 / C-5 / C-8 `[x]` / maturity bump.

## Non-claims

- ≠ Farm/CDN scaffold 外移 / ≠ 多 fuzz target 扩面 / ≠ soft→required  
- ≠ 巨型模块拆分 / shard GA / ≠ claim C-7 `[x]` / ≠ reopen C-7a…c  
- ≠ change 3600/1700 / ≠ C-0e unpark / ≠ MethodId unlock#3 实装  
- ≠ product default next = test-signal residual GA（default remains **park C-0e**）

## Related

- C-7c census: [`plan/harness/census-docs/c-7c-count-gate-census.md`](../../plan/harness/census-docs/c-7c-count-gate-census.md)  
- Matrix C-7c: [`docs/gates/backend-ci-matrix.md`](../gates/backend-ci-matrix.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-7 / C-7d

## Historical path alias

- `c-7d-test-signal-thick-residual-park-prep`

