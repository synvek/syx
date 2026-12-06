# ADR: P1-6 = integer overflow wrap SSOT (recovery era · scoped)

**Status:** Accepted (P1-6)  
**Date:** 2026-12-06  
**Context:** Availability-recovery roadmap item **P1-6** was worded as “建议 Swift：默认 trap，`&+` 回绕；三后端一致.” Engineering reality, the language guide (Ch03 / Ch30), gate A-04 overflow nails, and [S1-07 scoped wrap SSOT](stage1-s1-07-overflow-wrap-scope.md) already document and pin **two's-complement wrapping** on default VM / MIR / WASM paths. Closing P1-6 by implementing trap would supersede S1-07, break `edge_overflow` nails, and contradict “make claimed behavior true.”

## Decision

1. **P1-6 acceptance is scoped to wrap ratification.** Completing P1-6 means:
   - Default integer arithmetic (`+` / `-` / `*`) **wraps** (two's complement) on documented default paths;
   - Language-guide honesty matches that behavior;
   - Permanent nails (`crates/syx-driver/tests/stdlib/edge_overflow.rs`) assert `Int` add/sub/mul wrap on **native MIR** and **WASM AOT** and do **not** trap;
   - Recovery-era `plan/02` marks **P1-6 `[x]` (scoped)** with narrative **≠ trap GA**.
2. **Out / defer (not required for P1-6 `[x]`):**
   - Swift-default overflow **trap** on `+` / `-` / `*`;
   - Wrapping operators **`&+` / `&-` / `&*`**;
   - Debug **R011** overflow Display / panic;
   - Unary **`-Int.min` trap GA**;
   - LLVM **`native_strict`** large-literal / i64 overflow parity (same park as gate A-04).
3. **Honesty.** **Wrap SSOT ≠ trap GA ≠ language GA ≠ M4.** Flipping default `+` to checked/trap requires a **superseding** ADR and book KPI revalidation.

## Consequences

- Inherits and cites [S1-07](stage1-s1-07-overflow-wrap-scope.md); does not reopen Stage-1 exit claims.
- `plan/02` P1-6 row must describe **default wrap**, not “建议默认 trap.”
- Trap / `&+` / R011 remain eligible for a later unpark window (e.g. toward M4), not this ADR.

## References

- [`stage1-s1-07-overflow-wrap-scope.md`](stage1-s1-07-overflow-wrap-scope.md)
- [`books/language-guide/03-basic-operators.md`](../../books/language-guide/03-basic-operators.md)
- [`books/language-guide/30-advanced-operators.md`](../../books/language-guide/30-advanced-operators.md)
- [`docs/gates/gate-a04-edge-semantics.md`](../gates/gate-a04-edge-semantics.md)
- [`crates/syx-driver/tests/stdlib/edge_overflow.rs`](../../crates/syx-driver/tests/stdlib/edge_overflow.rs)
- [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P1-6
