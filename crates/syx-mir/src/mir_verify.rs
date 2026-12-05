//! SYX-ARCH-003: `verify_mir` facade — single sequencing of existing floors (P1-1a).
//!
//! Does not change floor semantics; collapses dual call chains in driver + codegen.

use crate::mir_types::{MirFunction, MirModule};
use crate::{MirFnIndex, MirModIndex};
use syx_diagnostics::SyxResult;

/// Driver / unify path: verify a full [`MirModule`] after `finalize_unified_mir`.
pub fn verify_mir(mir: &MirModule) -> SyxResult<()> {
    crate::verify_mir_cfg_floor(mir)?;
    let fn_index = MirFnIndex::build(mir)?;
    crate::verify_mir_stack_floor(mir)?;
    crate::verify_mir_type_floor(mir)?;
    crate::verify_mir_branch_floor(mir)?;
    crate::verify_mir_nil_branch_floor(mir)?;
    let _mod_index = MirModIndex::build(mir)?;
    crate::verify_mir_try_floor(mir)?;
    crate::verify_mir_def_floor(mir)?;
    crate::verify_mir_local_floor(mir)?;
    crate::verify_mir_global_floor(mir)?;
    crate::verify_mir_call_host_floor(mir)?;
    crate::verify_mir_param_local_floor(mir)?;
    crate::verify_mir_fn_lit_floor(mir)?;
    crate::verify_mir_named_callee_floor_functions(&fn_index, mir.functions.iter())?;
    crate::verify_mir_build_stack_floor(mir)?;
    crate::verify_mir_local_debug_floor(mir)?;
    crate::verify_mir_aot_export_floor(mir)?;
    crate::verify_mir_init_pc_floor(mir)?;
    crate::verify_mir_block_id_floor(mir)?;
    crate::verify_mir_flat_blocks_floor(mir)?;
    crate::verify_mir_succ_term_floor(mir)?;
    crate::verify_mir_pop_stack_floor(mir)?;
    crate::verify_mir_fn_name_floor(mir)?;
    crate::verify_mir_block_instr_floor(mir)?;
    crate::verify_mir_module_names_floor(mir)?;
    crate::verify_mir_succ_unique_floor(mir)?;
    crate::verify_mir_aot_export_unique_floor(mir)?;
    crate::verify_mir_local_types_empty_floor(mir)?;
    crate::verify_mir_local_names_empty_floor(mir)?;
    crate::verify_mir_dup_stack_floor(mir)?;
    crate::verify_mir_tostr_stack_floor(mir)?;
    crate::verify_mir_not_stack_floor(mir)?;
    crate::verify_mir_neg_stack_floor(mir)?;
    crate::verify_mir_bitnot_stack_floor(mir)?;
    crate::verify_mir_numeric_cast_stack_floor(mir)?;
    crate::verify_mir_make_closure_stack_floor(mir)?;
    crate::verify_mir_bitand_stack_floor(mir)?;
    crate::verify_mir_bitor_stack_floor(mir)?;
    crate::verify_mir_bitxor_stack_floor(mir)?;
    crate::verify_mir_shl_stack_floor(mir)?;
    crate::verify_mir_shr_stack_floor(mir)?;
    crate::verify_mir_mod_stack_floor(mir)?;
    crate::verify_mir_eq_stack_floor(mir)?;
    crate::verify_mir_ne_stack_floor(mir)?;
    crate::verify_mir_lt_stack_floor(mir)?;
    crate::verify_mir_le_stack_floor(mir)?;
    crate::verify_mir_gt_stack_floor(mir)?;
    crate::verify_mir_ge_stack_floor(mir)?;
    crate::verify_mir_and_stack_floor(mir)?;
    crate::verify_mir_or_stack_floor(mir)?;
    crate::verify_mir_concat_str_stack_floor(mir)?;
    crate::verify_mir_value_eq_stack_floor(mir)?;
    crate::verify_mir_value_ne_stack_floor(mir)?;
    crate::verify_mir_ref_eq_stack_floor(mir)?;
    crate::verify_mir_ref_ne_stack_floor(mir)?;
    crate::verify_mir_array_get_stack_floor(mir)?;
    crate::verify_mir_object_get_stack_floor(mir)?;
    crate::verify_mir_array_set_stack_floor(mir)?;
    crate::verify_mir_object_set_stack_floor(mir)?;
    crate::verify_mir_opaque_value_eq_stack_floor(mir)?;
    crate::verify_mir_store_global_stack_floor(mir)?;
    crate::verify_mir_arr_sorted_stack_floor(mir)?;
    crate::verify_mir_call_indirect_stack_floor(mir)?;
    crate::verify_mir_actor_register_stack_floor(mir)?;
    crate::verify_mir_make_iterator_stack_floor(mir)?;
    crate::verify_mir_task_join_stack_floor(mir)?;
    crate::verify_mir_await_suspend_stack_floor(mir)?;
    crate::verify_mir_throw_stack_floor(mir)?;
    crate::verify_mir_return_err_stack_floor(mir)?;
    crate::verify_mir_actor_send_stack_floor(mir)?;
    crate::verify_mir_task_spawn_stack_floor(mir)?;
    crate::verify_mir_jump_if_nil_stack_floor(mir)?;
    crate::verify_mir_actor_call_stack_floor(mir)?;
    crate::verify_mir_iterator_next_stack_floor(mir)?;
    crate::verify_mir_call_witness_stack_floor(mir)?;
    crate::verify_mir_call_super_stack_floor(mir)?;
    crate::verify_mir_call_closure_stack_floor(mir)?;
    crate::verify_mir_const_fn_index_floor_functions(&fn_index, mir.functions.iter())?;
    crate::verify_mir_call_host_arity_floor(mir)?;
    crate::verify_mir_def_fn_consistency_floor_functions(
        &fn_index,
        mir.module_names.len(),
        mir.functions.iter(),
    )?;
    crate::verify_mir_bind_result_succ_floor(mir)?;
    crate::verify_mir_jump_if_succ_floor(mir)?;
    crate::verify_mir_begin_try_succ_floor(mir)?;
    Ok(())
}

/// Codegen path: floors over unique-by-name function bodies + module-level checks.
///
/// Call after `cfg_floor` is **not** required — this includes `verify_mir_cfg_floor(mir)`.
/// `fn_index` must be built from the same unique function set. `fn_lit_bound` is the
/// full module function count (indices relative to `mir`, not the unique set).
pub fn verify_mir_functions<'a>(
    mir: &MirModule,
    fn_index: &MirFnIndex,
    fn_lit_bound: u32,
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    crate::verify_mir_cfg_floor(mir)?;
    crate::verify_mir_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_type_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_branch_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_nil_branch_floor_functions(funcs.iter().copied())?;
    let _mod_index = MirModIndex::build(mir)?;
    crate::verify_mir_try_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_def_floor_functions(mir.module_names.len(), funcs.iter().copied())?;
    crate::verify_mir_local_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_global_floor_functions(mir.global_count, funcs.iter().copied())?;
    crate::verify_mir_call_host_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_param_local_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_fn_lit_floor_functions(fn_lit_bound, funcs.iter().copied())?;
    crate::verify_mir_named_callee_floor_functions(fn_index, funcs.iter().copied())?;
    crate::verify_mir_build_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_local_debug_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_aot_export_floor(mir)?;
    crate::verify_mir_init_pc_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_block_id_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_flat_blocks_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_succ_term_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_pop_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_fn_name_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_block_instr_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_module_names_floor(mir)?;
    crate::verify_mir_succ_unique_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_aot_export_unique_floor(mir)?;
    crate::verify_mir_local_types_empty_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_local_names_empty_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_dup_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_tostr_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_not_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_neg_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_bitnot_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_numeric_cast_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_make_closure_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_bitand_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_bitor_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_bitxor_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_shl_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_shr_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_mod_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_eq_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_ne_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_lt_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_le_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_gt_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_ge_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_and_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_or_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_concat_str_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_value_eq_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_value_ne_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_ref_eq_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_ref_ne_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_array_get_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_object_get_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_array_set_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_object_set_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_opaque_value_eq_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_store_global_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_arr_sorted_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_call_indirect_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_actor_register_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_make_iterator_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_task_join_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_await_suspend_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_throw_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_return_err_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_actor_send_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_task_spawn_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_jump_if_nil_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_actor_call_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_iterator_next_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_call_witness_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_call_super_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_call_closure_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_const_fn_index_floor_functions(fn_index, funcs.iter().copied())?;
    crate::verify_mir_call_host_arity_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_def_fn_consistency_floor_functions(
        fn_index,
        mir.module_names.len(),
        funcs.iter().copied(),
    )?;
    crate::verify_mir_bind_result_succ_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_jump_if_succ_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_begin_try_succ_floor_functions(funcs.iter().copied())?;
    Ok(())
}
