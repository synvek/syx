//! SYX-ARCH-003: `verify_mir` facade — sequencing of floors (P1-1a/b/c).
//!
//! P1-1c: succ / type-tag / layout / local-meta each one call.

use crate::mir_types::{MirFunction, MirModule};
use crate::{MirFnIndex, MirModIndex};
use syx_diagnostics::SyxResult;

/// Driver / unify path: verify a full [`MirModule`] after `finalize_unified_mir`.
pub fn verify_mir(mir: &MirModule) -> SyxResult<()> {
    crate::verify_mir_cfg_floor(mir)?;
    let fn_index = MirFnIndex::build(mir)?;
    crate::verify_mir_stack_floor(mir)?;
    crate::verify_mir_type_tag_floor(mir)?;
    let _mod_index = MirModIndex::build(mir)?;
    crate::verify_mir_try_floor(mir)?;
    crate::verify_mir_def_floor(mir)?;
    crate::verify_mir_local_floor(mir)?;
    crate::verify_mir_global_floor(mir)?;
    crate::verify_mir_call_host_floor(mir)?;
    crate::verify_mir_local_meta_floor(mir)?;
    crate::verify_mir_fn_lit_floor(mir)?;
    crate::verify_mir_named_callee_floor_functions(&fn_index, mir.functions.iter())?;
    crate::verify_mir_aot_export_floor(mir)?;
    crate::verify_mir_layout_floor(mir)?;
    crate::verify_mir_succ_floor(mir)?;
    crate::verify_mir_aot_export_unique_floor(mir)?;
    crate::verify_mir_const_fn_index_floor_functions(&fn_index, mir.functions.iter())?;
    crate::verify_mir_call_host_arity_floor(mir)?;
    crate::verify_mir_def_fn_consistency_floor_functions(
        &fn_index,
        mir.module_names.len(),
        mir.functions.iter(),
    )?;
    Ok(())
}

/// Codegen path: floors over unique-by-name function bodies + module-level checks.
pub fn verify_mir_functions<'a>(
    mir: &MirModule,
    fn_index: &MirFnIndex,
    fn_lit_bound: u32,
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    crate::verify_mir_cfg_floor(mir)?;
    crate::verify_mir_stack_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_type_tag_floor_functions(funcs.iter().copied())?;
    let _mod_index = MirModIndex::build(mir)?;
    crate::verify_mir_try_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_def_floor_functions(mir.module_names.len(), funcs.iter().copied())?;
    crate::verify_mir_local_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_global_floor_functions(mir.global_count, funcs.iter().copied())?;
    crate::verify_mir_call_host_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_local_meta_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_fn_lit_floor_functions(fn_lit_bound, funcs.iter().copied())?;
    crate::verify_mir_named_callee_floor_functions(fn_index, funcs.iter().copied())?;
    crate::verify_mir_aot_export_floor(mir)?;
    crate::verify_mir_layout_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_module_names_floor(mir)?;
    crate::verify_mir_succ_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_aot_export_unique_floor(mir)?;
    crate::verify_mir_const_fn_index_floor_functions(fn_index, funcs.iter().copied())?;
    crate::verify_mir_call_host_arity_floor_functions(funcs.iter().copied())?;
    crate::verify_mir_def_fn_consistency_floor_functions(
        fn_index,
        mir.module_names.len(),
        funcs.iter().copied(),
    )?;
    Ok(())
}
