//! Thin MIR local metadata floors: debug vector lengths, empty name/type slots, param vs local count.

use crate::mir_diag::mir_error;
use crate::mir_types::{MirFunction, MirModule};
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

fn debug_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("MIR local-debug floor: {detail} in '{func_name}'"),
        "MIR018",
    )
}

fn verify_function_local_debug_floor(func: &MirFunction) -> SyxResult<()> {
    if !func.local_names.is_empty() && func.local_names.len() as u32 != func.local_count {
        return Err(debug_error(
            &func.name,
            &format!(
                "local_names.len() ({}) != local_count ({})",
                func.local_names.len(),
                func.local_count
            ),
        ));
    }
    if !func.local_types.is_empty() && func.local_types.len() as u32 != func.local_count {
        return Err(debug_error(
            &func.name,
            &format!(
                "local_types.len() ({}) != local_count ({})",
                func.local_types.len(),
                func.local_count
            ),
        ));
    }
    Ok(())
}

fn local_names_empty_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("MIR local-names-empty floor: {detail} in '{func_name}'"),
        "MIR031",
    )
}

fn verify_function_local_names_empty_floor(func: &MirFunction) -> SyxResult<()> {
    if func.local_names.is_empty() {
        return Ok(());
    }
    for (index, name) in func.local_names.iter().enumerate() {
        if name.is_empty() {
            return Err(local_names_empty_error(
                &func.name,
                &format!("empty local_names[{index}]"),
            ));
        }
    }
    Ok(())
}

fn local_types_empty_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("MIR local-types-empty floor: {detail} in '{func_name}'"),
        "MIR030",
    )
}

fn verify_function_local_types_empty_floor(func: &MirFunction) -> SyxResult<()> {
    if func.local_types.is_empty() {
        return Ok(());
    }
    for (index, ty) in func.local_types.iter().enumerate() {
        if ty.is_empty() {
            return Err(local_types_empty_error(
                &func.name,
                &format!("empty local_types[{index}]"),
            ));
        }
    }
    Ok(())
}

fn param_local_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("MIR param-local floor: {detail} in '{func_name}'"),
        "MIR014",
    )
}

fn verify_function_param_local_floor(func: &MirFunction) -> SyxResult<()> {
    if func.param_count > func.local_count {
        return Err(param_local_error(
            &func.name,
            &format!(
                "param_count ({}) > local_count ({})",
                func.param_count, func.local_count
            ),
        ));
    }
    Ok(())
}

fn verify_function_local_meta_floor(func: &MirFunction) -> SyxResult<()> {
    verify_function_local_debug_floor(func)?;
    verify_function_local_names_empty_floor(func)?;
    verify_function_local_types_empty_floor(func)?;
    verify_function_param_local_floor(func)?;
    Ok(())
}

/// Local metadata floors: MIR014, MIR018, MIR030, MIR031 (in order).
pub fn verify_mir_local_meta_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_local_meta_floor_functions(module.functions.iter())
}

/// Same as [`verify_mir_local_meta_floor`] over an explicit function list.
pub fn verify_mir_local_meta_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_local_meta_floor(func)?;
    }
    Ok(())
}


pub fn verify_mir_local_debug_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_local_debug_floor_functions(module.functions.iter())
}
pub fn verify_mir_local_debug_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_local_debug_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_local_names_empty_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_local_names_empty_floor_functions(module.functions.iter())
}
pub fn verify_mir_local_names_empty_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_local_names_empty_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_local_types_empty_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_local_types_empty_floor_functions(module.functions.iter())
}
pub fn verify_mir_local_types_empty_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_local_types_empty_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_param_local_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_param_local_floor_functions(module.functions.iter())
}
pub fn verify_mir_param_local_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_param_local_floor(func)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::{MirInstr, MirOp};

    fn flat_fn(
        name: &str,
        param_count: u32,
        local_count: u32,
        local_names: Vec<SmolStr>,
        local_types: Vec<SmolStr>,
    ) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count,
            local_count,
            entry: 0,
            blocks: vec![],
            instructions: vec![MirInstr {
                dest: None,
                op: MirOp::Return,
                span: None,
            }],
            local_names,
            local_types,
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    #[test]
    fn param_gt_local_mir014() {
        let mir = MirModule {
            functions: vec![flat_fn("bad", 2, 1, vec![], vec![])],
            ..Default::default()
        };
        let err = verify_mir_local_meta_floor(&mir).expect_err("param");
        assert_eq!(err.code.as_deref(), Some("MIR014"));
    }

    #[test]
    fn local_names_len_mir018() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad",
                0,
                2,
                vec![SmolStr::new("only")],
                vec![],
            )],
            ..Default::default()
        };
        let err = verify_mir_local_meta_floor(&mir).expect_err("names len");
        assert_eq!(err.code.as_deref(), Some("MIR018"));
    }

    #[test]
    fn empty_local_type_slot_mir030() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad",
                0,
                2,
                vec![],
                vec![SmolStr::new("Unknown"), SmolStr::new("")],
            )],
            ..Default::default()
        };
        let err = verify_mir_local_meta_floor(&mir).expect_err("type slot");
        assert_eq!(err.code.as_deref(), Some("MIR030"));
    }
}