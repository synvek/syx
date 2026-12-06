//! Thin MIR layout/metadata floors: block ids, instructions, flat↔blocks, init PCs, fn names, module names.

use crate::mir_diag::mir_error;
use crate::mir_types::{MirFunction, MirModule};
use indexmap::IndexSet;
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

fn block_id_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("internal compiler error: {detail} in '{func_name}'"),
        "MIR021",
    )
}

fn verify_function_block_id_floor(func: &MirFunction) -> SyxResult<()> {
    if func.blocks.is_empty() {
        return Ok(());
    }
    let ids: IndexSet<u32> = func.blocks.iter().map(|b| b.id).collect();
    if ids.len() != func.blocks.len() {
        return Err(block_id_error(
            &func.name,
            &format!(
                "duplicate MirBlock.id (unique {}, blocks {})",
                ids.len(),
                func.blocks.len()
            ),
        ));
    }
    Ok(())
}

fn block_instr_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("internal compiler error: {detail} in '{func_name}'"),
        "MIR026",
    )
}

fn verify_function_block_instr_floor(func: &MirFunction) -> SyxResult<()> {
    if func.blocks.is_empty() {
        return Ok(());
    }
    for block in &func.blocks {
        if block.instructions.is_empty() {
            return Err(block_instr_error(
                &func.name,
                &format!("empty instructions in MirBlock.id={}", block.id),
            ));
        }
    }
    Ok(())
}

fn flat_blocks_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("internal compiler error: {detail} in '{func_name}'"),
        "MIR022",
    )
}

fn verify_function_flat_blocks_floor(func: &MirFunction) -> SyxResult<()> {
    if func.blocks.is_empty() || func.instructions.is_empty() {
        return Ok(());
    }
    let block_sum: usize = func.blocks.iter().map(|b| b.instructions.len()).sum();
    let flat_len = func.instructions.len();
    if block_sum != flat_len {
        return Err(flat_blocks_error(
            &func.name,
            &format!(
                "sum(block.instructions) ({block_sum}) != instructions.len() ({flat_len})"
            ),
        ));
    }
    Ok(())
}

fn init_pc_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!("internal compiler error: {detail} in '{func_name}'"),
        "MIR020",
    )
}

fn verify_function_init_pc_floor(func: &MirFunction) -> SyxResult<()> {
    let body = func.init_body_pc;
    let wrap = func.init_wrap_pc;
    if body == 0 && wrap == 0 {
        return Ok(());
    }
    let len = func.instructions.len() as u32;
    if body > wrap {
        return Err(init_pc_error(
            &func.name,
            &format!("init_body_pc ({body}) > init_wrap_pc ({wrap})"),
        ));
    }
    if wrap > len {
        return Err(init_pc_error(
            &func.name,
            &format!("init_wrap_pc ({wrap}) > instructions.len() ({len})"),
        ));
    }
    Ok(())
}

fn fn_name_error(detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(format!("internal compiler error: {detail}"), "MIR025")
}

fn verify_function_fn_name_floor(index: usize, func: &MirFunction) -> SyxResult<()> {
    if func.name.is_empty() {
        return Err(fn_name_error(&format!(
            "empty functions[{index}].name"
        )));
    }
    Ok(())
}

fn module_names_error(detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(format!("internal compiler error: {detail}"), "MIR027")
}

fn verify_module_module_names_floor(module: &MirModule) -> SyxResult<()> {
    for (index, name) in module.module_names.iter().enumerate() {
        if name.is_empty() {
            return Err(module_names_error(&format!(
                "empty module_names[{index}]"
            )));
        }
    }
    Ok(())
}

fn verify_function_layout_floor(func: &MirFunction, index: usize) -> SyxResult<()> {
    verify_function_block_id_floor(func)?;
    verify_function_block_instr_floor(func)?;
    verify_function_flat_blocks_floor(func)?;
    verify_function_init_pc_floor(func)?;
    verify_function_fn_name_floor(index, func)?;
    Ok(())
}

/// Layout floors: MIR020–MIR022, MIR025–MIR027 (per-function then module_names).
pub fn verify_mir_layout_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_layout_floor_functions(module.functions.iter())?;
    verify_module_module_names_floor(module)
}

/// Same as [`verify_mir_layout_floor`] over an explicit function list (module_names still from caller module if needed).
pub fn verify_mir_layout_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for (index, func) in functions.into_iter().enumerate() {
        verify_function_layout_floor(func, index)?;
    }
    Ok(())
}


pub fn verify_mir_block_id_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_block_id_floor_functions(module.functions.iter())
}
pub fn verify_mir_block_id_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_block_id_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_block_instr_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_block_instr_floor_functions(module.functions.iter())
}
pub fn verify_mir_block_instr_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_block_instr_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_flat_blocks_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_flat_blocks_floor_functions(module.functions.iter())
}
pub fn verify_mir_flat_blocks_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_flat_blocks_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_init_pc_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_init_pc_floor_functions(module.functions.iter())
}
pub fn verify_mir_init_pc_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for func in functions {
        verify_function_init_pc_floor(func)?;
    }
    Ok(())
}

pub fn verify_mir_fn_name_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_fn_name_floor_functions(module.functions.iter())
}
pub fn verify_mir_fn_name_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    for (index, func) in functions.into_iter().enumerate() {
        verify_function_fn_name_floor(index, func)?;
    }
    Ok(())
}

pub fn verify_mir_module_names_floor(module: &MirModule) -> SyxResult<()> {
    verify_module_module_names_floor(module)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::{MirBlock, MirInstr, MirOp};

    fn ret() -> MirInstr {
        MirInstr {
            dest: None,
            op: MirOp::Return,
            span: None,
        }
    }

    fn flat_fn(name: &str) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![],
            instructions: vec![ret()],
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    #[test]
    fn duplicate_block_id_mir021() {
        let mir = MirModule {
            functions: vec![MirFunction {
                blocks: vec![
                    MirBlock {
                        id: 7,
                        instructions: vec![ret()],
                        successors: vec![],
                    },
                    MirBlock {
                        id: 7,
                        instructions: vec![ret()],
                        successors: vec![],
                    },
                ],
                ..flat_fn("bad")
            }],
            ..Default::default()
        };
        let err = verify_mir_layout_floor(&mir).expect_err("dup id");
        assert_eq!(err.code.as_deref(), Some("MIR021"));
    }

    #[test]
    fn init_pc_order_mir020() {
        let mir = MirModule {
            functions: vec![MirFunction {
                init_body_pc: 3,
                init_wrap_pc: 2,
                instructions: vec![ret(); 5],
                ..flat_fn("bad")
            }],
            ..Default::default()
        };
        let err = verify_mir_layout_floor(&mir).expect_err("init pc");
        assert_eq!(err.code.as_deref(), Some("MIR020"));
    }

    #[test]
    fn empty_module_name_mir027() {
        let mir = MirModule {
            module_names: vec![SmolStr::new("")],
            ..Default::default()
        };
        let err = verify_mir_layout_floor(&mir).expect_err("module name");
        assert_eq!(err.code.as_deref(), Some("MIR027"));
    }
}