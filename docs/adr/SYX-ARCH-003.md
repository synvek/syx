# SYX-ARCH-003 — Single MIR verifier (stack / CFG SSOT)

**Status:** **In progress** (P1-1a landed SSOT + facade; full ≤5k floor merge = P1-1b).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) P1-1.  
**Analysis:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) §P1-1.

## Decision

1. **Stack Δ SSOT:** `syx_mir::mir_op_stack_effect(op, callees, by_index) -> Option<(pops, pushes)>` is the only authoritative per-op stack effect table for suite1/pilot + Build/Call* Δ. Floor modules must call it; do not copy the match.
2. **Jump targets helper:** `mir_op_jump_target` / `mir_op_conditional_jump_target` share terminator / mid-block JumpIf* target extraction.
3. **Facade:** `syx_mir::verify_mir(&MirModule)` (driver unify path) and `syx_mir::verify_mir_functions(...)` (codegen unique-body path) are the only call sites that sequence the existing floors. Do not duplicate the 80+ call chain.
4. **ICE / diagnostics (P1-1b+):** failures remain `MIR0xx` codes; strip user-visible `C-3x` window ids from messages progressively; eventually report as ICE with `--dump-mir` hint.
5. **Positive corpus:** verifier must not false-positive on tutorial/examples MIR (`scripts/verify_corpus.sh` + dedicated nails).

## Non-claims (P1-1a)

- ≠ floor file count ≤ 5k / M2 `[x]`  
- ≠ deleting the 51 per-op stack floors (P1-1b)  
- ≠ HostFn arity expand / façade batch / new `*_floor.rs`

## Inventory baseline (P1-1a open)

| Family | Files | LOC |
|--------|------:|----:|
| `*floor*.rs` total | 82 | ~30 318 |
| stack | 51 | ~24 404 |
| succ | 5 | ~1 059 |
| other (cfg/meta/…) | 26 | ~4 855 |

Dual hooks before facade: `crates/syx-driver/src/mir_unify.rs` + `crates/syx-codegen/src/lib.rs` (each ~82 `verify_mir_*` mentions).
