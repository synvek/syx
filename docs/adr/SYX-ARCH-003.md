# SYX-ARCH-003 — Single MIR verifier (stack / CFG SSOT)

**Status:** **Accepted for P1-1 MIR DoD**; **M2 `[x]`** (verifier + floor ≤5k + semantic ≥300 + user diags scrubbed).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) P1-1 / P1-4 / M2.  
**Analysis:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) §P1-1.

## Decision

1. **Stack Δ SSOT:** `mir_op_stack_effect` — only authoritative per-op stack effect table.
2. **Underflow code SSOT:** `mir_op_underflow_code` — dedicated `MIR0xx` (else `MIR004`).
3. **Single stack pass:** `verify_mir_stack_floor` — entry block from height 0 (join blocks without φ not false-positive).
4. **Jump helpers:** `mir_op_jump_target` / `mir_op_conditional_jump_target`.
5. **Merged non-stack clusters (P1-1c):**
   - `verify_mir_type_tag_floor` — type + branch + nil-branch
   - `verify_mir_layout_floor` — block_id / instr / flat / init_pc / fn_name / module_names
   - `verify_mir_local_meta_floor` — local_debug / names_empty / types_empty / param_local
   - `verify_mir_succ_floor` — succ_term / unique / JumpIf* / BindResult / BeginTry
6. **Facade:** `verify_mir` / `verify_mir_functions` are the only production sequencing call sites.
7. **Diagnostics (P1-4):** floor / index / product messages use **internal compiler error** tone; no embedded `C-*` window ids or `Phase NNN` stamps; codes remain `MIR0xx` / product codes. Lint: `internal_id_leak` (Display + product string-literal gate).
8. **Positive corpus:** verifier must not false-positive on tutorial/examples MIR.

## Inventory (P1-1c close · P1-4 user-visible)

| Metric | Value |
|--------|------:|
| `*floor*.rs` files | **18** |
| Floor LOC (`wc -l`) | **~4 484** (≤ 5 000) |
| User-visible `C-*` / embedded `Phase NNN` | **0** (lint-gated) |
| Full comment / fingerprint-salt scrub | residual (P1-4 `[~]`) |

## Non-claims

- ≠ language GA  
- ≠ P1-4 full src comment/`phase` salt → 0 (residual)  
- ≠ HostFn arity expand / façade batch / new per-op floors
