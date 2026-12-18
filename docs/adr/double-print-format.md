# ADR: Double / Float print format

**Status:** Accepted (recovery-era P2-1)  
**Date:** 2026-12-18  
**Context:** Whole-valued floats currently print like integers (`print(100.0)` → `100`). Analysis and appendix-C `computed_setter` noted the Swift-facing expectation `100.0`. Living backlog: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).

## Decision

1. **Keep current display for 0.6.1:** whole-valued `Double`/`Float` print without a fractional suffix when the fractional part is zero (same as existing interpreter / WASM / JIT printers).
2. **Document as intentional for this era** in the language guide numeric / print notes; do not treat appendix-C probes that expect `100` as wrong-value.
3. **Future (post-M13):** a separate change may align with Swift (`100.0`) **only** with a dedicated commit, three-backend conformance updates, and an explicit changelog — see P2-3 release discipline.

## Non-claims

- ≠ changing print format in this window  
- ≠ claiming Swift print parity  
- ≠ language GA

## Consequences

- P2-1 is **decided** (retain current); implementation work is deferred.  
- Books / STATUS must not claim `100.0` output until a follow-up ADR flips this decision.

## References

- [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P2-1  
- [`syntax-gap-decisions.md`](syntax-gap-decisions.md)  
