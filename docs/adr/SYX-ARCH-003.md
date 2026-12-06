# SYX-ARCH-003 — Single MIR verifier (stack / CFG SSOT)

**Status:** **In progress** (P1-1a SSOT+facade; **P1-1b** merged stack floors; full ≤5k + cfg/succ thin = P1-1c).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) P1-1.  
**Analysis:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) §P1-1.

## Decision

1. **Stack Δ SSOT:** `syx_mir::mir_op_stack_effect(op, callees, by_index) -> Option<(pops, pushes)>` is the only authoritative per-op stack effect table.
2. **Underflow code SSOT:** `syx_mir::mir_op_underflow_code(op) -> Option<&'static str>` maps dedicated `MIR0xx` codes (else `MIR004`).
3. **Single stack pass:** `verify_mir_stack_floor` scans **every** basic block from height 0 (no φ); CallHost/non-pilot abandon; Return empty = Nil pad.
4. **Jump targets helper:** `mir_op_jump_target` / `mir_op_conditional_jump_target`.
5. **Facade:** `syx_mir::verify_mir` / `verify_mir_functions` are the only production sequencing call sites.
6. **ICE / diagnostics:** stack-path messages no longer embed `C-3x` window ids; codes remain `MIR0xx`. Full ICE tone / remaining floors = P1-1c / P1-4.
7. **Positive corpus:** verifier must not false-positive on tutorial/examples MIR.

## Inventory (P1-1b close)

| Family | Files | LOC (`wc -l`) |
|--------|------:|----:|
| `*floor*.rs` total | **32** | **~6 244** |
| stack | **1** (`mir_stack_floor.rs`) | **337** |
| other (cfg/succ/meta/…) | 31 | ~5 907 |

Deleted in P1-1b: 50 per-op `*_stack_floor.rs` (incl. build/pop/dup/…).

## Non-claims (P1-1b)

- ≠ floor related source ≤ 5k / M2 `[x]` (still ~6.2k)  
- ≠ merging 31 non-stack floors (P1-1c)  
- ≠ HostFn arity expand / façade batch / new `*_floor.rs`
