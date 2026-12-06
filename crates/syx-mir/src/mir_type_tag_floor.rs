//! Thin MIR value-stack type-tag floors: coarse ops (MIR005), JumpIfFalse (MIR006), JumpIfNil (MIR007).
//! Fail-closed; not a full type system / dominator / exception verifier.

use crate::mir_diag::mir_error;
use crate::mir_types::{is_suite1_pilot_mir_op, MirFunction, MirInstr, MirModule, MirOp};
use indexmap::IndexMap;
use smol_str::SmolStr;
use syx_diagnostics::SyxResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tag {
    I32,
    Str,
    Bool,
    Nil,
    Unknown,
}

fn op_label(op: &MirOp) -> &'static str {
    match op {
        MirOp::Add { .. } => "Add",
        MirOp::Sub { .. } => "Sub",
        MirOp::Mul { .. } => "Mul",
        MirOp::Div { .. } => "Div",
        _ => "Op",
    }
}

fn is_cmp_or_logic_bool_producer(op: &MirOp) -> bool {
    matches!(
        op,
        MirOp::Eq
            | MirOp::Ne
            | MirOp::Lt { .. }
            | MirOp::Le { .. }
            | MirOp::Gt { .. }
            | MirOp::Ge { .. }
            | MirOp::And
            | MirOp::Or
            | MirOp::Not
    )
}

fn pop2(tags: &mut Vec<Tag>) -> Option<(Tag, Tag)> {
    let rhs = tags.pop()?;
    let lhs = tags.pop()?;
    Some((lhs, rhs))
}

fn callee_param_counts<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> IndexMap<SmolStr, u32> {
    let mut map = IndexMap::new();
    for f in functions {
        map.entry(f.name.clone()).or_insert(f.param_count);
    }
    map
}

fn type_tag_error(func_name: &SmolStr, op: &MirOp, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!(
            "internal compiler error: type tag mismatch before {} in '{}': {detail}",
            op_label(op),
            func_name
        ),
        "MIR005",
    )
}

fn verify_type_instr_stream(
    func_name: &SmolStr,
    instructions: &[MirInstr],
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    let mut tags: Vec<Tag> = Vec::new();
    for instr in instructions {
        let op = &instr.op;
        if matches!(op, MirOp::CallHost(_)) {
            return Ok(());
        }
        if !is_suite1_pilot_mir_op(op) {
            return Ok(());
        }
        match op {
            MirOp::ConstI32(_) => tags.push(Tag::I32),
            MirOp::ConstStr(_) => tags.push(Tag::Str),
            MirOp::ConstBool(_) => tags.push(Tag::Bool),
            MirOp::ConstNil => tags.push(Tag::Nil),
            MirOp::LoadLocal(_) => tags.push(Tag::Unknown),
            MirOp::Call(name) => {
                let Some(&n) = callees.get(name) else {
                    return Ok(());
                };
                if tags.len() < n as usize {
                    return Ok(());
                }
                for _ in 0..n {
                    tags.pop();
                }
                tags.push(Tag::Unknown);
            }
            MirOp::StoreLocal(_) | MirOp::Print | MirOp::JumpIfFalse(_) => {
                if tags.is_empty() {
                    return Ok(());
                }
                tags.pop();
            }
            MirOp::Jump(_) => {}
            MirOp::Return => {
                if !tags.is_empty() {
                    tags.pop();
                }
            }
            MirOp::Add { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                if lhs == Tag::Nil || rhs == Tag::Nil {
                    return Err(type_tag_error(
                        func_name,
                        op,
                        "Nil cannot participate in Add",
                    ));
                }
                if lhs == Tag::Str || rhs == Tag::Str {
                    tags.push(Tag::Str);
                } else if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                for t in [lhs, rhs] {
                    if matches!(t, Tag::Str | Tag::Bool | Tag::Nil) {
                        return Err(type_tag_error(
                            func_name,
                            op,
                            "non-numeric concrete tag on numeric op",
                        ));
                    }
                }
                if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            _ => return Ok(()),
        }
    }
    Ok(())
}

fn branch_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!(
            "internal compiler error: branch condition tag mismatch before JumpIfFalse in '{func_name}': {detail}"
        ),
        "MIR006",
    )
}

fn verify_branch_instr_stream(
    func_name: &SmolStr,
    instructions: &[MirInstr],
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    let mut tags: Vec<Tag> = Vec::new();
    for instr in instructions {
        let op = &instr.op;
        if matches!(op, MirOp::CallHost(_)) {
            return Ok(());
        }
        if is_cmp_or_logic_bool_producer(op) {
            match op {
                MirOp::Not => {
                    if tags.pop().is_none() {
                        return Ok(());
                    }
                    tags.push(Tag::Bool);
                }
                _ => {
                    if pop2(&mut tags).is_none() {
                        return Ok(());
                    }
                    tags.push(Tag::Bool);
                }
            }
            continue;
        }
        if !is_suite1_pilot_mir_op(op) {
            return Ok(());
        }
        match op {
            MirOp::ConstI32(_) => tags.push(Tag::I32),
            MirOp::ConstStr(_) => tags.push(Tag::Str),
            MirOp::ConstBool(_) => tags.push(Tag::Bool),
            MirOp::ConstNil => tags.push(Tag::Nil),
            MirOp::LoadLocal(_) => tags.push(Tag::Unknown),
            MirOp::Call(name) => {
                let Some(&n) = callees.get(name) else {
                    return Ok(());
                };
                if tags.len() < n as usize {
                    return Ok(());
                }
                for _ in 0..n {
                    tags.pop();
                }
                tags.push(Tag::Unknown);
            }
            MirOp::StoreLocal(_) | MirOp::Print => {
                if tags.is_empty() {
                    return Ok(());
                }
                tags.pop();
            }
            MirOp::Jump(_) => {}
            MirOp::Return => {
                if !tags.is_empty() {
                    tags.pop();
                }
            }
            MirOp::JumpIfFalse(_) => {
                let Some(cond) = tags.pop() else {
                    return Ok(());
                };
                if matches!(cond, Tag::I32 | Tag::Str | Tag::Nil) {
                    return Err(branch_error(
                        func_name,
                        "condition must be Bool|Unknown",
                    ));
                }
            }
            MirOp::Add { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                if lhs == Tag::Str || rhs == Tag::Str {
                    tags.push(Tag::Str);
                } else if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            _ => return Ok(()),
        }
    }
    Ok(())
}

fn nil_branch_error(func_name: &SmolStr, detail: &str) -> syx_diagnostics::SyxDiagnostic {
    mir_error(
        format!(
            "internal compiler error: nil-branch condition tag mismatch before JumpIfNil in '{func_name}': {detail}"
        ),
        "MIR007",
    )
}

fn verify_nil_branch_instr_stream(
    func_name: &SmolStr,
    instructions: &[MirInstr],
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    let mut tags: Vec<Tag> = Vec::new();
    for instr in instructions {
        let op = &instr.op;
        if matches!(op, MirOp::CallHost(_)) {
            return Ok(());
        }
        if matches!(op, MirOp::JumpIfNil(_)) {
            let Some(&cond) = tags.last() else {
                return Ok(());
            };
            if matches!(cond, Tag::Bool | Tag::Str | Tag::I32) {
                return Err(nil_branch_error(
                    func_name,
                    "condition must be Nil|Unknown",
                ));
            }
            if cond == Tag::Nil {
                tags.pop();
            }
            continue;
        }
        if is_cmp_or_logic_bool_producer(op) {
            match op {
                MirOp::Not => {
                    if tags.pop().is_none() {
                        return Ok(());
                    }
                    tags.push(Tag::Bool);
                }
                _ => {
                    if pop2(&mut tags).is_none() {
                        return Ok(());
                    }
                    tags.push(Tag::Bool);
                }
            }
            continue;
        }
        if !is_suite1_pilot_mir_op(op) {
            return Ok(());
        }
        match op {
            MirOp::ConstI32(_) => tags.push(Tag::I32),
            MirOp::ConstStr(_) => tags.push(Tag::Str),
            MirOp::ConstBool(_) => tags.push(Tag::Bool),
            MirOp::ConstNil => tags.push(Tag::Nil),
            MirOp::LoadLocal(_) => tags.push(Tag::Unknown),
            MirOp::Call(name) => {
                let Some(&n) = callees.get(name) else {
                    return Ok(());
                };
                if tags.len() < n as usize {
                    return Ok(());
                }
                for _ in 0..n {
                    tags.pop();
                }
                tags.push(Tag::Unknown);
            }
            MirOp::StoreLocal(_) | MirOp::Print => {
                if tags.is_empty() {
                    return Ok(());
                }
                tags.pop();
            }
            MirOp::Jump(_) => {}
            MirOp::Return => {
                if !tags.is_empty() {
                    tags.pop();
                }
            }
            MirOp::JumpIfFalse(_) => {
                if tags.pop().is_none() {
                    return Ok(());
                }
            }
            MirOp::Add { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                if lhs == Tag::Str || rhs == Tag::Str {
                    tags.push(Tag::Str);
                } else if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            MirOp::Sub { .. } | MirOp::Mul { .. } | MirOp::Div { .. } => {
                let Some((lhs, rhs)) = pop2(&mut tags) else {
                    return Ok(());
                };
                if lhs == Tag::Unknown || rhs == Tag::Unknown {
                    tags.push(Tag::Unknown);
                } else {
                    tags.push(Tag::I32);
                }
            }
            _ => return Ok(()),
        }
    }
    Ok(())
}

fn verify_function_on_entry<F>(
    func: &MirFunction,
    callees: &IndexMap<SmolStr, u32>,
    check_stream: F,
) -> SyxResult<()>
where
    F: Fn(&SmolStr, &[MirInstr], &IndexMap<SmolStr, u32>) -> SyxResult<()>,
{
    if !func.blocks.is_empty() {
        for block in &func.blocks {
            if block.id != func.entry {
                continue;
            }
            check_stream(&func.name, &block.instructions, callees)?;
        }
        return Ok(());
    }
    check_stream(&func.name, &func.instructions, callees)
}

fn verify_function_type_tag_type_floor(
    func: &MirFunction,
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    verify_function_on_entry(func, callees, verify_type_instr_stream)
}

fn verify_function_type_tag_branch_floor(
    func: &MirFunction,
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    verify_function_on_entry(func, callees, verify_branch_instr_stream)
}

fn verify_function_type_tag_nil_branch_floor(
    func: &MirFunction,
    callees: &IndexMap<SmolStr, u32>,
) -> SyxResult<()> {
    verify_function_on_entry(func, callees, verify_nil_branch_instr_stream)
}

/// Type-tag floors: MIR005 coarse ops, MIR006 JumpIfFalse, MIR007 JumpIfNil (in order).
pub fn verify_mir_type_tag_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_type_tag_floor_functions(module.functions.iter())
}

/// Same as [`verify_mir_type_tag_floor`] over an explicit function list.
pub fn verify_mir_type_tag_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    let callees = callee_param_counts(funcs.iter().copied());
    for func in funcs {
        verify_function_type_tag_type_floor(func, &callees)?;
        verify_function_type_tag_branch_floor(func, &callees)?;
        verify_function_type_tag_nil_branch_floor(func, &callees)?;
    }
    Ok(())
}

pub fn verify_mir_type_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_type_floor_functions(module.functions.iter())
}

pub fn verify_mir_type_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    let callees = callee_param_counts(funcs.iter().copied());
    for func in funcs {
        verify_function_type_tag_type_floor(func, &callees)?;
    }
    Ok(())
}

pub fn verify_mir_branch_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_branch_floor_functions(module.functions.iter())
}

pub fn verify_mir_branch_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    let callees = callee_param_counts(funcs.iter().copied());
    for func in funcs {
        verify_function_type_tag_branch_floor(func, &callees)?;
    }
    Ok(())
}

pub fn verify_mir_nil_branch_floor(module: &MirModule) -> SyxResult<()> {
    verify_mir_nil_branch_floor_functions(module.functions.iter())
}

pub fn verify_mir_nil_branch_floor_functions<'a>(
    functions: impl IntoIterator<Item = &'a MirFunction>,
) -> SyxResult<()> {
    let funcs: Vec<&MirFunction> = functions.into_iter().collect();
    let callees = callee_param_counts(funcs.iter().copied());
    for func in funcs {
        verify_function_type_tag_nil_branch_floor(func, &callees)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mir_types::MirInstr;

    fn instr(op: MirOp) -> MirInstr {
        MirInstr {
            dest: None,
            op,
            span: None,
        }
    }

    fn flat_fn(name: &str, ops: Vec<MirOp>) -> MirFunction {
        MirFunction {
            name: SmolStr::new(name),
            param_count: 0,
            local_count: 0,
            entry: 0,
            blocks: vec![],
            instructions: ops.into_iter().map(instr).collect(),
            local_names: vec![],
            local_types: vec![],
            init_body_pc: 0,
            init_wrap_pc: 0,
            owner_module: None,
        }
    }

    #[test]
    fn rejects_nil_add_mir005() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad",
                vec![
                    MirOp::ConstNil,
                    MirOp::ConstI32(1),
                    MirOp::Add { kind: 2 },
                    MirOp::Return,
                ],
            )],
            ..Default::default()
        };
        let err = verify_mir_type_tag_floor(&mir).expect_err("Nil Add");
        assert_eq!(err.code.as_deref(), Some("MIR005"));
    }

    #[test]
    fn rejects_i32_jump_if_false_mir006() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad",
                vec![MirOp::ConstI32(1), MirOp::JumpIfFalse(0), MirOp::Return],
            )],
            ..Default::default()
        };
        let err = verify_mir_type_tag_floor(&mir).expect_err("I32 cond");
        assert_eq!(err.code.as_deref(), Some("MIR006"));
    }

    #[test]
    fn rejects_i32_jump_if_nil_mir007() {
        let mir = MirModule {
            functions: vec![flat_fn(
                "bad",
                vec![MirOp::ConstI32(1), MirOp::JumpIfNil(0), MirOp::Return],
            )],
            ..Default::default()
        };
        let err = verify_mir_type_tag_floor(&mir).expect_err("I32 nil");
        assert_eq!(err.code.as_deref(), Some("MIR007"));
    }
}