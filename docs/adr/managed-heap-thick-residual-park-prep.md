# ManagedHeap thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** C-1a…**C-1d** ([c-1a Non-claims](../../plan/harness/census-docs/c-1a-heap-default-degrade-census.md)).  
**Census:** [`c-1e-managed-heap-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-1e-managed-heap-thick-residual-park-prep-census.md).  
**Mirror:** [`backend-residual-park-prep`](backend-residual-park-prep.md) / [`manifest-lock-thick-residual-park-prep`](manifest-lock-thick-residual-park-prep.md).

## Decision

**C-1** remains **`[x]`** (C-1a…d closed). After C-1d, **C-1a+** still names thick algorithm residuals (promotion / card table / deep roots / opt-in stack narrative) with **no** prior four-bucket inventory. This window **inventories** those residuals as four buckets + Unlock checklist; it does **not** fix generational/compact algorithms, does **not** default-on opt-in layers, does **not** change `ManagedHeap` default collect / opt-in switch semantics, and does **not** reopen the C-1 axis to `[~]`. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Default degrade | **C-1a** | v9/v10/v11/v13/compact + churn stdout **opt-in**; mark-sweep baseline on |
| Weak identity | **C-1b** | live weak → canonical; dead / mark_dead → Nil |
| Immutable write | **C-1c** | `mutable=false` ObjectRef write refused |
| Churn narrative | **C-1d** | stdout / Host label echo **≠** GC KPI |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Opt-in generational / promotion 算法 GA** | young-gen promotion 真正确性产品 GA | C-1a 危险层默认 off + 钉测 |
| **2. Card table / young-gen 不变量 GA** | card table 不变量硬闸 | C-1a degrade；≠ 基线 mark-sweep 关 |
| **3. Deep roots / relocating compact 正确性 GA** | deep roots + relocating compact 正确性 | C-1a compact opt-in；C-1b/c identity/immutable |
| **4. Opt-in 层产品叙事统一（v9…v13 / bridge / GcChurn）** | 把 opt-in 栈标 supported / churn=GC 绿 | C-1d churn 叙事禁；Host label ≠ GC KPI |

## Unlock checklist (thick; not product default next)

Before any of the four buckets may land as product GA, a future ADR must define:

1. Algorithm / product-support strategy for that bucket, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c1a_*` / `c1d_*` nails), and  
3. Explicit non-reopen of **C-1a…C-1d** thin floors,

with census. Until then: keep C-1a…d floors; **C-1 remains `[x]`** (residual park ≠ axis reopen); **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-1a…d floors; no ManagedHeap default path / opt-in switch behavior change this window.  
- Do **not** claim promotion / card table / deep-roots / compact algorithm GA.  
- Do **not** default-on generational / v9…v13 / compact.  
- Do **not** mark GcChurn / opt-in stack as product-supported.  
- Do **not** claim C-0e / C-3 / C-5 `[x]` / maturity bump.

## Non-claims

- ≠ promotion / card table / deep roots / compact algorithm GA  
- ≠ default-on opt-in layers / ≠ reopen C-1 as `[~]` / ≠ C-1a+ GA claim  
- ≠ C-0e unpark / ≠ MethodId unlock#3 实装 / ≠ C-3/C-5 `[x]`  
- ≠ product default next = ManagedHeap algorithm GA（default remains **park C-0e**）

## Related

- C-1a census: [`plan/harness/census-docs/c-1a-heap-default-degrade-census.md`](../../plan/harness/census-docs/c-1a-heap-default-degrade-census.md)  
- C-1d census: [`plan/harness/census-docs/c-1d-churn-narrative-census.md`](../../plan/harness/census-docs/c-1d-churn-narrative-census.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-1 / C-1e

## Historical path alias

- `c-1e-managed-heap-thick-residual-park-prep`

