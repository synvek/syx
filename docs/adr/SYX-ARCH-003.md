# SYX-ARCH-003 — Single MIR verifier (stack / CFG SSOT)

**Status:** **Accepted for P1-1 MIR DoD** (P1-1a/b/c landed; M2 still needs semantic ≥300 + full P1-4).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) P1-1.  
**Analysis:** [`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](../../plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) §P1-1.

## Decision

1. **Stack Δ SSOT:** `mir_op_stack_effect` — only authoritative per-op stack effect table.
2. **Underflow code SSOT:** `mir_op_underflow_code` — dedicated `MIR0xx` (else `MIR004`).
3. **Single stack pass:** `verify_mir_stack_floor` — every block from height 0.
4. **Jump helpers:** `mir_op_jump_target` / `mir_op_conditional_jump_target`.
5. **Merged non-stack clusters (P1-1c):**
   - `verify_mir_type_tag_floor` — type + branch + nil-branch
   - `verify_mir_layout_floor` — block_id / instr / flat / init_pc / fn_name / module_names
   - `verify_mir_local_meta_floor` — local_debug / names_empty / types_empty / param_local
   - `verify_mir_succ_floor` — succ_term / unique / JumpIf* / BindResult / BeginTry
6. **Facade:** `verify_mir` / `verify_mir_functions` are the only production sequencing call sites.
7. **Diagnostics:** floor / index messages no longer embed `C-3*` window ids; codes remain `MIR0xx`.
8. **Positive corpus:** verifier must not false-positive on tutorial/examples MIR.

## Inventory (P1-1c close)

| Metric | Value |
|--------|------:|
| `*floor*.rs` files | **18** |
| Floor LOC (`wc -l`) | **~4 484** (≤ 5 000) |

## Non-claims

- ≠ M2 `[x]` (needs P1-2 semantic ≥300 + broader P1-4 / CI)  
- ≠ HostFn arity expand / façade batch / new per-op floors
