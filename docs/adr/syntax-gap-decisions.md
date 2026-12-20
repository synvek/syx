# ADR: §2.3 syntax-gap decisions

**Status:** Accepted · roadmap P2-1 / M7  
**Date:** 2026-12-15  
**Context:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md) §2.3 lists syntax gaps that need an explicit **support / unsupported / defer** decision, written into [`books/language-guide`](../../books/language-guide) and aligned with [`tests/conformance/manifest.txt`](../../tests/conformance/manifest.txt) (`promised` / `unsupported` / `gap`). Related prior slice: [stage2-s2-04-cst-subset-if-case](stage2-s2-04-cst-subset-if-case.md) (basic `if case .Ident`; associated `_` is in scope here). Overflow operators already scoped in [integer-overflow](integer-overflow.md).

## Decision rule

Each §2.3 item is one of:

| Code | Meaning |
|------|---------|
| **Support-now** | Behavior already true; book + promised probe (or existing promised row) |
| **Unsupported** | Will not land this era; book **Not implemented**; manifest `unsupported` (or book-only when no probe); dedicated diagnostic when keyword-shaped (dedicated diagnostic) |
| **Deferred** | Intended later (post-0.5.0); book honesty + alternative; manifest stays `gap` until implemented |

**Non-claims:** ≠ language GA; ≠ implementing every Deferred item in this release; ≠ trap GA / `&+` GA.

## Per-item table

| Item | Decision | Book / manifest | Alternative (when not Support-now) |
|------|----------|-----------------|--------------------------------------|
| `if case .x(let c, _)` (`_` wildcard in associated pattern) | **Support-now** | Ch06; manifest `if_case_wild` = **promised** (`79`) | — |
| `for (k, v) in dict` | **Support-now** | Ch05; manifest `dict_iter` = **promised** (`1`) | — |
| `reduce(0, +)` (operator-as-function) | **Support-now** | Ch05/Ch08; manifest `reduce` = **promised** (`6`) | — |
| `catch E.bad` (patterned catch) | **Support-now** | Ch17; manifest `throws_rethrow` = **promised** (`c`); fallback `catch { }` after a patterned catch is `g15` | — |
| Tuple patterns in `switch` (`case (0, _):`) | **Unsupported** (this track) | dedicated **S073**; appendix `g17_tuple_pat` = **diag** | Bind the tuple and compare fields |
| Tuple assignment `(a, b) = (b, a)` | **Unsupported** (this track) | dedicated **S074**; appendix `g17_tuple_assign` = **diag** | Assign each field separately |
| Operator declarations (`func +`) | **Unsupported** (this track) | dedicated **S075**; appendix `g17_op` = **diag** | Use a named function. `reduce(0, +)` remains Support-now |
| `rethrows` | **Unsupported** | Ch17 | no `rethrows` |
| Nested / local `func` | **Support-now** | Ch07; manifest `nested_fn` = **promised** (`4`) | — |
| Type-body `;` member separator | **Unsupported** | Ch10 | Newline-separated members only |
| `@escaping` / `@autoclosure` | **Unsupported** | Ch07 / Ch08; dedicated **S072**; appendix `g17_escaping` = **diag** | Closures escape by default; no attribute |
| Wrapping ops `&+` / `&-` / `&*` | **Unsupported** (this era) | Ch03 / Ch30; cites P1-6 | Default `+`/`-`/`*` already wrap; P3-5 park |
| `Array.popLast` | **Support-now** | Ch05 table; promised `generic_stack` | — |
| Free `min` / `max` | **Support-now** | Ch05 note; promised `tuple` | — |
| `Array.min` / `Array.max` instance methods | **Unsupported** | Ch05 | Use free `min`/`max`, or reduce |
| `defer` | **Unsupported** | Ch07 / Ch15; manifest `defer` = **unsupported** | Explicit cleanup before `return` / `throw` (dedicated diagnostic) |
| `inout` | **Unsupported** | Ch07 / Ch12; manifest `inout` = **unsupported** | Borrow with `&mut T` (dedicated diagnostic) |

## Consequences

1. §2.3 has **no undecided** rows after this ADR.
2. No §2.3 manifest `gap` rows remain. `dict_iter`, `nested_fn`, `reduce`, `throws_rethrow`, and `if_case_wild` are **promised**. `rethrows` is **Unsupported** (book-only).
3. `unsupported` rows keep skip; Dedicated diagnostics replace bare `S002`/`P001` with dedicated “SYX does not support …” diagnostics for `defer` / `inout`, and for this track’s G17 items (`S072` `@escaping`, `S073` tuple `switch` patterns, `S074` tuple assignment, `S075` operator declarations).
4. Language guide chapters listed above must match this table. `for (k, v)`, nested `func`, `reduce(0, +)`, patterned `catch`, and `if case` associated `_` are **Implemented** / Support-now. `rethrows` stays **Unsupported**.
5. The five former Deferred syntax items are Support-now. Default next: divergences / `infer_*` hold / book≥95% / **0.5.0**.

## References

- Analysis §2.3 · [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P2-1  
- [stage2-s2-04-cst-subset-if-case.md](stage2-s2-04-cst-subset-if-case.md)  
- [integer-overflow.md](integer-overflow.md) · P3-5 park for `&+` family  
- Conformance: [`tests/conformance/manifest.txt`](../../tests/conformance/manifest.txt)
