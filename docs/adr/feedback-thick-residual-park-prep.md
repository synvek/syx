# Feedback quality thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** C-8a…**C-8f** ([C-8f Soft park](../../plan/harness/census-docs/c-8f-cst-residual-note-census.md) / [matrix C-8f](../gates/backend-ci-matrix.md)).  
**Census:** [`c-8g-feedback-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-8g-feedback-thick-residual-park-prep-census.md).  
**Mirror:** [`managed-heap-thick-residual-park-prep`](managed-heap-thick-residual-park-prep.md) / [`backend-residual-park-prep`](backend-residual-park-prep.md).

## Decision

**C-8** remains **`[~]`** (C-8a…f thin floors closed; axis not exited). After C-8f, Soft park still names **CST lossless**, **true CallSuper**, and **remove parser legacy** (plus `02` §3 CST postfix / codegen Break) with **no** prior four-bucket inventory. This window **inventories** those residuals as four buckets + Unlock checklist; it does **not** implement a lossless formatter, does **not** install true CallSuper, does **not** remove parser legacy accept, does **not** change formatter / parser / Ch15 behavior, and does **not** claim C-8 `[x]`. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Ch15 honesty | **C-8a** | omit `super.init` = U-38 field pad **≠ CallSuper** |
| Refuse-lossy | **C-8b** | CST001 → **F003**; `--allow-lossy` explicit |
| Book↔parser fork | **C-8c** | live inventory ≥20 rows + class |
| Book MD honesty | **C-8d** | clear F20–F23 `doc_debt` / `book_ahead` |
| Legacy compat notes | **C-8e** | F18/F19 Compatibility；`parked_honest` |
| CST residual note | **C-8f** | refuse-lossy **≠** format lossless GA |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Format / CST lossless GA** | 全语言 trivia 保真写盘 / lossless GA | C-8b F003；C-8f refuse-lossy ≠ lossless GA |
| **2. True CallSuper / Ch15 厚初始化语义 GA** | 真隐式 CallSuper | C-8a：省略 = U-38 字段垫 ≠ CallSuper |
| **3. Parser legacy_accept 移除 GA** | 去掉 F18/F19 parser accept | C-8e Compatibility；inventory parked_honest |
| **4. CST postfix 深刀 / codegen Break GA** | postfix / Break 厚刀 | `02` §3 显式 park；≠ C-8c fork 开账 |

## Unlock checklist (thick; not product default next)

Before any of the four buckets may land as product GA, a future ADR must define:

1. Strategy / fail-closed policy for that bucket, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c8a_*`…`c8f_*` nails), and  
3. Explicit non-reopen of **C-8a…C-8f** thin floors,

with census. Until then: keep C-8a…f floors; **C-8 remains `[~]`** (residual park ≠ axis exit); **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-8a…f floors; no formatter / parser accept / CallSuper behavior change this window.  
- Do **not** claim format lossless GA / true CallSuper / remove parser legacy / CST postfix GA.  
- Do **not** claim C-8 `[x]` / C-0e / C-3 / C-5 `[x]` / maturity bump.

## Non-claims

- ≠ Format / CST lossless GA / ≠ true CallSuper / ≠ parser legacy_accept 移除  
- ≠ CST postfix / codegen Break GA / ≠ claim C-8 `[x]` / ≠ reopen C-8a…f  
- ≠ C-0e unpark / ≠ MethodId unlock#3 实装 / ≠ C-3/C-5/C-7 `[x]`  
- ≠ product default next = feedback residual GA（default remains **park C-0e**）

## Related

- C-8f census: [`plan/harness/census-docs/c-8f-cst-residual-note-census.md`](../../plan/harness/census-docs/c-8f-cst-residual-note-census.md)  
- Matrix C-8f: [`docs/gates/backend-ci-matrix.md`](../gates/backend-ci-matrix.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-8 / C-8g

## Historical path alias

- `c-8g-feedback-thick-residual-park-prep`

