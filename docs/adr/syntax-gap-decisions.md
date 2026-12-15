# ADR: §2.3 syntax-gap decisions

**Status:** Accepted · roadmap P2-1 / M7  
**Date:** 2026-12-15  
**Context:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md) §2.3 lists syntax gaps that need an explicit **support / unsupported / defer** decision, written into [`books/language-guide`](../../books/language-guide) and aligned with [`tests/conformance/manifest.txt`](../../tests/conformance/manifest.txt) (`promised` / `unsupported` / `gap`). Related prior slice: [stage2-s2-04-cst-subset-if-case](stage2-s2-04-cst-subset-if-case.md) (basic `if case .Ident`, **not** `_` wildcards). Overflow operators already scoped in [integer-overflow](integer-overflow.md).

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
| `if case .x(let c, _)` (`_` wildcard in associated pattern) | **Deferred** | Ch06 honesty; no new promised row | Bind unused: `if case .x(let c, let _u) = …` or `switch` with `default` |
| `for (k, v) in dict` | **Deferred** | Ch05; manifest `dict_iter` = **gap** | `for k in d.keys() { let v = d[k]! }` |
| `reduce(0, +)` (operator-as-function) | **Deferred** | Ch05/Ch08; manifest `reduce` = **gap** | `reduce(0, { $0 + $1 })` / `{ acc, x in acc + x }` |
| `catch E.bad` (patterned catch) / `rethrows` | **Deferred** | Ch17; manifest `throws_rethrow` = **gap** | `catch err { switch err { case .bad { … } … } }`; no `rethrows` |
| Nested / local `func` | **Deferred** | Ch07 (correct prior over-claim); manifest `nested_fn` = **gap** | File-level `private` / package-private helpers |
| Type-body `;` member separator | **Unsupported** | Ch10 | Newline-separated members only |
| `@escaping` / `@autoclosure` | **Unsupported** | Ch07 / Ch08 | Closures escape by default; no attribute |
| Wrapping ops `&+` / `&-` / `&*` | **Unsupported** (this era) | Ch03 / Ch30; cites P1-6 | Default `+`/`-`/`*` already wrap; P3-5 park |
| `Array.popLast` | **Support-now** | Ch05 table; promised `generic_stack` | — |
| Free `min` / `max` | **Support-now** | Ch05 note; promised `tuple` | — |
| `Array.min` / `Array.max` instance methods | **Unsupported** | Ch05 | Use free `min`/`max`, or reduce |
| `defer` | **Unsupported** | Ch07 / Ch15; manifest `defer` = **unsupported** | Explicit cleanup before `return` / `throw` (dedicated diagnostic) |
| `inout` | **Unsupported** | Ch07 / Ch12; manifest `inout` = **unsupported** | Borrow with `&mut T` (dedicated diagnostic) |

## Consequences

1. §2.3 has **no undecided** rows after this ADR.
2. Manifest `gap` rows (`dict_iter`, `reduce`, `throws_rethrow`, `nested_fn`) stay skip-denom until an M8 (or later) implementation window promotes them to `promised` with expectations.
3. `unsupported` rows keep skip; Dedicated diagnostics replace bare `S002`/`P001` with dedicated “SYX does not support …” diagnostics for `defer` / `inout` (and other keyword-shaped Unsupported items as needed).
4. Language guide chapters listed above must match this table (no “Implemented” claim for nested functions until the gap closes).
5. Default next after book/manifest sync: dedicated unsupported diagnostics, then divergences / `infer_*` / book≥95% / **0.5.0**.

## References

- Analysis §2.3 · [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P2-1  
- [stage2-s2-04-cst-subset-if-case.md](stage2-s2-04-cst-subset-if-case.md)  
- [integer-overflow.md](integer-overflow.md) · P3-5 park for `&+` family  
- Conformance: [`tests/conformance/manifest.txt`](../../tests/conformance/manifest.txt)
