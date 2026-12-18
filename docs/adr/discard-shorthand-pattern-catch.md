# ADR: `_ =`, closure `$0`, patterned `catch`

**Status:** Accepted (recovery-era P2-2; `_ =` Support-now)  
**Date:** 2026-12-18  
**Context:** Appendix-C / analysis listed three DX gaps: discard assignment `_ = expr`, anonymous closure shorthand `$0` in `forEach`, and patterned `catch E.case(let x)`. Living backlog: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md). Related: [sa-2-01-do-catch.md](sa-2-01-do-catch.md), [syntax-gap-decisions.md](syntax-gap-decisions.md).

## Decision

| Item | Decision | Notes |
|------|----------|--------|
| Closure shorthand `$0` / `$N` in statement-bodied closures | **Support-now** | Same binding idea as `{ $0 < $1 }` on `sorted(by:)`; `Array.forEach` invokes the closure. Appendix-C `nested_closure_capture` → promised. |
| Patterned `catch E.bad(let n)` | **Support-now** | Extends SA-2-01 catch forms with associated `let` payload bind; mismatch rethrows. Appendix-C `error_enum_payload` → promised. Bare `catch E.bad` / `catch let e` remain. |
| `_ = expr` discard | **Support-now** | Evaluates `expr` for side effects and does not bind or store a variable named `_`. |

## Non-claims

- ≠ `Set.forEach` / `Dictionary.forEach` GA in this window  
- ≠ inventing `$0` when the closure already names parameters  
- ≠ full Swift multi-pattern catch lists  
- ≠ language GA

## Consequences

1. Parser / semantic / MIR must keep `$N` shorthand and patterned catch on the Support-now path.  
2. `_ = expr` is Support-now: discard assignment evaluates the right-hand side and does not bind `_`.  
3. Update [syntax-gap-decisions.md](syntax-gap-decisions.md) row for patterned catch if it still says Support-now without payload `let` — payload `let` is now in scope.

## References

- [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P2-2  
- [sa-2-01-do-catch.md](sa-2-01-do-catch.md)  
- Appendix C: `tests/appendix_c/nested_closure_capture.sy`, `error_enum_payload.sy`  
