//! SYX MIR type/dataclass/enum/varglobal shell lowering + merge helpers.
//! Extracted in S2-I204 (zero semantics; crate-private + public shell APIs).

use crate::emit_store_integer_narrow;
use crate::flatten_blocks;
use crate::lower_expr;
use crate::mir_local_names_for_slots;
use crate::mir_local_types_for_slots;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_module_index::{mir_type_expr_name, ModuleIndex};
use crate::mir_type_infer_helpers::type_name_is_set;
use crate::mir_types::{MirBlock, MirFunction, MirInstr, MirModule, MirOp};
use indexmap::IndexSet;
use smol_str::SmolStr;
use std::cell::Cell;
use std::rc::Rc;
use syx_ast::{Decl, Expr, Literal, Module};
use syx_diagnostics::SyxResult;
use syx_stdlib::{host_fn_index, HostFnId};

pub(crate) fn mir_op(op: MirOp) -> MirInstr {
    MirInstr {
        dest: None,
        op,
        span: None,
    }
}

pub(crate) fn mir_shell_fn(
    name: SmolStr,
    param_count: u32,
    local_count: u32,
    instructions: Vec<MirInstr>,
) -> MirFunction {
    MirFunction {
        name,
        param_count,
        local_count,
        entry: 0,
        blocks: vec![MirBlock {
            id: 0,
            instructions: instructions.clone(),
            successors: vec![],
        }],
        instructions,
        local_names: vec![],
        local_types: vec![],
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    }
}

/// Dataclass/Struct init/copy/describe/hash shells for native/WASM
/// (mirrors codegen type shells; W467 / ADR-811: Struct joined DataClass on MIR path).
pub fn lower_dataclass_shells(module: &Module) -> Vec<MirFunction> {
    // Use ModuleIndex so protocol-extension peer methods (e.g. `doubledFn`) are
    // included in witness install — a Decl::Protocol-only scan dropped them and
    // existential CallIndirect printed nil.
    let module_idx = ModuleIndex::from_module(module);
    let protocol_methods = module_idx.protocol_methods.clone();
    let mut out = Vec::new();
    fn push_struct_shells(
        out: &mut Vec<MirFunction>,
        name: &SmolStr,
        fields: &[(SmolStr, syx_ast::TypeExpr)],
        members: &[Decl],
        conformances: &[SmolStr],
        protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
        module_idx: &ModuleIndex,
    ) {
        let owned = struct_shell_fields(fields, members);
        // A declared `init` is lowered by `lower_class_init`. Replacing that
        // body with the memberwise shell drops field assignments (`self.cells = …`).
        let has_explicit_init = members.iter().any(|m| matches!(m, Decl::Init { .. }));
        if !has_explicit_init {
            out.push(lower_dataclass_init_shell(
                name,
                owned.as_slice(),
                conformances,
                protocol_methods,
            ));
        }
        out.push(lower_dataclass_copy_shell(
            name,
            owned.as_slice(),
            conformances,
            protocol_methods,
        ));
        out.push(lower_dataclass_describe_shell(name, owned.as_slice()));
        out.push(lower_dataclass_hash_into_shell(name, owned.as_slice()));
        out.push(lower_dataclass_eq_shell(name, owned.as_slice()));
        out.push(lower_dataclass_ne_shell(name, owned.as_slice()));
        for member in members {
            if let Decl::Struct {
                name: inner,
                fields,
                members,
                conformances,
                ..
            } = member
            {
                let qualified = SmolStr::new(format!("{name}_{inner}"));
                let nested = module_idx.merged_conformances(&qualified, conformances);
                push_struct_shells(
                    out,
                    &qualified,
                    fields,
                    members,
                    nested.as_slice(),
                    protocol_methods,
                    module_idx,
                );
            }
        }
    }
    for decl in &module.decls {
        match decl {
            Decl::DataClass { name, fields, .. } => {
                let merged = module_idx.merged_conformances(name, &[]);
                out.push(lower_dataclass_init_shell(
                    name,
                    fields.as_slice(),
                    merged.as_slice(),
                    &protocol_methods,
                ));
                out.push(lower_dataclass_copy_shell(
                    name,
                    fields,
                    merged.as_slice(),
                    &protocol_methods,
                ));
                out.push(lower_dataclass_describe_shell(name, fields));
                out.push(lower_dataclass_hash_into_shell(name, fields));
                // R-20: structural equality. MIR lowering emits `Call("{T}_==")` for any
                // struct / data class operand, so these shells are mandatory, not optional.
                out.push(lower_dataclass_eq_shell(name, fields));
                out.push(lower_dataclass_ne_shell(name, fields));
            }
            Decl::Struct {
                name,
                fields,
                members,
                conformances,
                ..
            } => {
                // Parser keeps unannotated `var n = 0` on `members`, not `fields`.
                // Memberwise shells must still store that slot (F16 / G13).
                let merged = module_idx.merged_conformances(name, conformances);
                push_struct_shells(
                    &mut out,
                    name,
                    fields,
                    members,
                    merged.as_slice(),
                    &protocol_methods,
                    &module_idx,
                );
            }
            Decl::Class { name, members, .. } | Decl::Actor { name, members, .. } => {
                for member in members {
                    if let Decl::Struct {
                        name: inner,
                        fields,
                        members,
                        conformances,
                        ..
                    } = member
                    {
                        let qualified = SmolStr::new(format!("{name}_{inner}"));
                        let nested = module_idx.merged_conformances(&qualified, conformances);
                        push_struct_shells(
                            &mut out,
                            &qualified,
                            fields,
                            members,
                            nested.as_slice(),
                            &protocol_methods,
                            &module_idx,
                        );
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Annotated struct fields plus stored `VarGlobal` members the parser left off `fields`.
fn struct_shell_fields(
    fields: &[(SmolStr, syx_ast::TypeExpr)],
    members: &[Decl],
) -> Vec<(SmolStr, syx_ast::TypeExpr)> {
    let mut out = fields.to_vec();
    for member in members {
        let Some(fname) = syx_ast::var_global_stored_field_name(member) else {
            continue;
        };
        if out.iter().any(|(f, _)| f == &fname) {
            continue;
        }
        let ty = match member {
            Decl::VarGlobal { ty: Some(t), .. } => t.clone(),
            _ => syx_ast::TypeExpr::Named {
                name: SmolStr::new("_"),
                generics: vec![],
            },
        };
        out.push((fname, ty));
    }
    out
}

/// FinalClass variant init shells for native/WASM (W468 / ADR-812).
/// Mirrors codegen `Decl::FinalClass` DictBuild (`value`/`variant`/`__type`); ≠ Enum `tag`/`case`.
pub fn lower_finalclass_shells(module: &Module) -> Vec<MirFunction> {
    let mut out = Vec::new();
    for decl in &module.decls {
        let Decl::FinalClass { name, variants, .. } = decl else {
            continue;
        };
        for (variant, fields) in variants {
            let init_name = SmolStr::new(format!("{name}_{variant}_init"));
            let mut ins = Vec::new();
            if fields.len() == 1 {
                ins.push(mir_op(MirOp::LoadLocal(0)));
                ins.push(mir_op(MirOp::ConstStr("value".into())));
            } else {
                for (slot, (field, _)) in fields.iter().enumerate() {
                    ins.push(mir_op(MirOp::LoadLocal(slot as u32)));
                    ins.push(mir_op(MirOp::ConstStr(field.to_string())));
                }
            }
            ins.push(mir_op(MirOp::ConstStr(variant.to_string())));
            ins.push(mir_op(MirOp::ConstStr("variant".into())));
            ins.push(mir_op(MirOp::ConstStr(name.to_string())));
            ins.push(mir_op(MirOp::ConstStr("__type".into())));
            let entry_count = if fields.is_empty() {
                2
            } else if fields.len() == 1 {
                3
            } else {
                fields.len() + 2
            };
            ins.push(mir_op(MirOp::DictBuild(entry_count as u32)));
            ins.push(mir_op(MirOp::Return));
            out.push(mir_shell_fn(
                init_name,
                fields.len() as u32,
                fields.len() as u32,
                ins,
            ));
        }
    }
    out
}

/// Top-level VarGlobal init for native/WASM (W469 / ADR-813).
/// Emits **one** combined `__init_global` (declaration-order slots) — equivalent to AST's
/// multiple same-named units, but survives `compile_from_mir` name-dedupe.
pub fn lower_varglobal_inits(module: &Module) -> SyxResult<Vec<MirFunction>> {
    let mut globals = Vec::new();
    let mut any_init = false;
    for decl in &module.decls {
        if let Decl::VarGlobal { name, init, .. } = decl {
            globals.push(name.clone());
            if init.is_some() {
                any_init = true;
            }
        }
    }
    if !any_init {
        return Ok(vec![]);
    }

    let module_idx = ModuleIndex::from_module(module);
    let mut imports = IndexSet::new();
    for decl in &module.decls {
        if let Some(sym) = decl.import_symbol() {
            imports.insert(sym.clone());
        }
    }

    let init_name = SmolStr::new("__init_global");
    // High water mark so `__mir_closure_N` from inits never collide with
    // per-function counters that also start at 0 (S1-I4 CallClosure).
    let mut ctx = LowerCtx::new(
        init_name.clone(),
        module_idx,
        imports,
        globals,
        Rc::new(Cell::new(100_000u32)),
    );
    let entry = ctx.fresh_block();
    ctx.active_block = entry;

    let mut slot = 0u32;
    for decl in &module.decls {
        let Decl::VarGlobal { name, ty, init, .. } = decl else {
            continue;
        };
        if let Some(expr) = init {
            let dest = ctx.fresh_reg();
            let prev_set = ctx.prefer_set_build;
            ctx.prefer_set_build = ty
                .as_ref()
                .and_then(mir_type_expr_name)
                .is_some_and(|n| type_name_is_set(n.as_str()));
            // `?.` / `!` / `??` split blocks; continue from active_block (≠ entry).
            let block = ctx.active_block;
            let expected = crate::begin_expected_store_from_type(&mut ctx, ty.as_ref());
            lower_expr(expr, dest, &mut ctx, block);
            crate::end_expected_store(&mut ctx, expected);
            ctx.prefer_set_build = prev_set;
            let cur = ctx.active_block;
            let dest_ty = ty
                .as_ref()
                .and_then(mir_type_expr_name)
                .or_else(|| ctx.module.global_types.get(name).cloned());
            let rhs_is_fresh_init = matches!(
                expr,
                Expr::Call { callee, .. } if match callee.as_ref() {
                    Expr::Ident { name: ty_name, .. } => {
                        ctx.module.dataclass_names.contains(ty_name)
                            || ctx.module.class_types.contains_key(ty_name)
                            || ctx.module.actor_types.contains(ty_name)
                    }
                    other => syx_ast::nested_type_ctor_mangled(other).is_some_and(|mangled| {
                        ctx.module.dataclass_names.contains(&mangled)
                            || ctx.module.class_types.contains_key(&mangled)
                            || ctx.module.actor_types.contains(&mangled)
                    }),
                }
            );
            let rhs_is_nil = matches!(
                expr,
                Expr::Literal {
                    value: Literal::Nil,
                    ..
                }
            );
            if !rhs_is_fresh_init && !rhs_is_nil {
                if let Some(dest_ty) = dest_ty {
                    let dest_is_protocol = ctx
                        .module
                        .protocol_names
                        .contains(crate::type_name_dispatch_base(&dest_ty).as_str());
                    if dest_is_protocol {
                        ctx.emit_value_struct_copy_for_expr(expr, cur);
                    } else {
                        ctx.emit_dataclass_assign_copy_if_needed(&dest_ty, cur);
                    }
                    ctx.emit_optional_wrap_copy_if_needed(&dest_ty, expr, cur);
                }
            }
            if let Some(dest_ty) = ty
                .as_ref()
                .and_then(mir_type_expr_name)
                .or_else(|| ctx.module.global_types.get(name).cloned())
            {
                emit_store_integer_narrow(expr, dest_ty.as_str(), dest, &mut ctx, cur);
            }
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreGlobal(slot),
                    span: None,
                },
            );
        }
        slot += 1;
    }
    let cur = ctx.active_block;
    ctx.emit(
        cur,
        MirInstr {
            dest: None,
            op: MirOp::Return,
            span: None,
        },
    );
    if let Some(d) = ctx.take_error_diagnostic() {
        return Err(d);
    }
    let mut out = std::mem::take(&mut ctx.pending_closures);
    let blocks = ctx.blocks;
    let instructions = flatten_blocks(&blocks);
    let local_count = ctx.locals.len() as u32;
    let local_names = mir_local_names_for_slots(&ctx.locals, local_count);
    let local_types = mir_local_types_for_slots(&ctx.locals, &ctx.local_types, local_count);
    out.push(MirFunction {
        name: init_name,
        param_count: 0,
        local_count,
        entry,
        blocks,
        instructions,
        local_names,
        local_types,
        init_body_pc: 0,
        init_wrap_pc: 0,
        owner_module: None,
    });
    Ok(out)
}

/// After DictBuild, install `__witness_P_m` so enum values boxed as `any P` /
/// protocol parameters CallIndirect the concrete `{Enum}_{method}` (same E3
/// pattern as `lower_dataclass_init_shell`). Without this, existential
/// FieldGet is nil and JIT prints `nil` / interp prints `0`.
fn emit_enum_witnesses(
    ins: &mut Vec<MirInstr>,
    name: &SmolStr,
    self_slot: u32,
    conformances: &[SmolStr],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
) -> u32 {
    if conformances.is_empty() {
        return 0;
    }
    ins.push(mir_op(MirOp::StoreLocal(self_slot)));
    for protocol in conformances {
        let methods = protocol_methods.get(protocol).cloned().unwrap_or_default();
        for method in methods {
            let fn_name = format!("{name}_{method}");
            ins.push(mir_op(MirOp::LoadLocal(self_slot)));
            ins.push(mir_op(MirOp::ConstFnIndex(fn_name)));
            ins.push(mir_op(MirOp::ConstStr(format!(
                "__witness_{protocol}_{method}"
            ))));
            ins.push(mir_op(MirOp::ObjectSet));
            ins.push(mir_op(MirOp::StoreLocal(self_slot)));
        }
    }
    ins.push(mir_op(MirOp::LoadLocal(self_slot)));
    self_slot + 1
}

/// Enum case init shells for native/WASM (mirrors codegen `{Enum}_{case}_init`).
fn push_enum_shells(
    out: &mut Vec<MirFunction>,
    name: &SmolStr,
    cases: &[(SmolStr, Option<Expr>, Vec<(SmolStr, syx_ast::TypeExpr)>)],
    conformances: &[SmolStr],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
    dataclass_names: &indexmap::IndexSet<SmolStr>,
) {
    let mut next_tag = 0i64;
    for (case, value, fields) in cases {
        let tag = if let Some(expr) = value {
            match expr {
                Expr::Literal {
                    value: Literal::Integer { value: v, .. },
                    ..
                } => Some(*v as i64),
                _ => None,
            }
        } else {
            None
        };
        let tag_val = tag.unwrap_or(next_tag);
        next_tag = tag_val + 1;
        let init_name = SmolStr::new(format!("{name}_{case}_init"));
        let raw_instrs = enum_raw_value_instrs(value.as_ref(), tag_val);
        if fields.is_empty() {
            let mut ins = vec![
                mir_op(MirOp::ConstI32(tag_val as i32)),
                mir_op(MirOp::ConstStr("tag".into())),
                mir_op(MirOp::ConstStr(case.to_string())),
                mir_op(MirOp::ConstStr("case".into())),
            ];
            ins.extend(raw_instrs);
            ins.push(mir_op(MirOp::ConstStr("rawValue".into())));
            ins.push(mir_op(MirOp::ConstStr(name.to_string())));
            ins.push(mir_op(MirOp::ConstStr("__type".into())));
            ins.push(mir_op(MirOp::DictBuild(4)));
            let local_count =
                emit_enum_witnesses(&mut ins, name, 0, conformances, protocol_methods);
            ins.push(mir_op(MirOp::Return));
            out.push(mir_shell_fn(init_name, 0, local_count, ins));
        } else {
            let mut ins = Vec::new();
            ins.push(mir_op(MirOp::ConstI32(tag_val as i32)));
            ins.push(mir_op(MirOp::ConstStr("tag".into())));
            ins.push(mir_op(MirOp::ConstStr(case.to_string())));
            ins.push(mir_op(MirOp::ConstStr("case".into())));
            ins.extend(raw_instrs);
            ins.push(mir_op(MirOp::ConstStr("rawValue".into())));
            for (slot, (field, _)) in fields.iter().enumerate() {
                ins.push(mir_op(MirOp::LoadLocal(slot as u32)));
                ins.push(mir_op(MirOp::ConstStr(field.to_string())));
            }
            ins.push(mir_op(MirOp::ConstStr(name.to_string())));
            ins.push(mir_op(MirOp::ConstStr("__type".into())));
            ins.push(mir_op(MirOp::DictBuild((fields.len() + 4) as u32)));
            let mut local_count = fields.len() as u32;
            let after = emit_enum_witnesses(
                &mut ins,
                name,
                fields.len() as u32,
                conformances,
                protocol_methods,
            );
            if after > 0 {
                local_count = after;
            }
            ins.push(mir_op(MirOp::Return));
            out.push(mir_shell_fn(
                init_name,
                fields.len() as u32,
                local_count,
                ins,
            ));
        }
    }
    out.push(lower_enum_copy_shell(
        name,
        cases,
        dataclass_names,
        conformances,
        protocol_methods,
    ));
}

fn enum_payload_needs_copy(
    ty: &syx_ast::TypeExpr,
    dataclass_names: &indexmap::IndexSet<SmolStr>,
) -> Option<SmolStr> {
    let name = mir_type_expr_name(ty)?;
    let base = SmolStr::new(name.split('<').next().unwrap_or(name.as_str()));
    if dataclass_names.contains(&base) {
        Some(base)
    } else {
        None
    }
}

fn lower_enum_copy_shell(
    name: &SmolStr,
    cases: &[(SmolStr, Option<Expr>, Vec<(SmolStr, syx_ast::TypeExpr)>)],
    dataclass_names: &indexmap::IndexSet<SmolStr>,
    conformances: &[SmolStr],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
) -> MirFunction {
    let mut payload: Vec<(SmolStr, Option<SmolStr>)> = Vec::new();
    for (_, _, fields) in cases {
        for (field, ty) in fields {
            if payload.iter().any(|(existing, _)| existing == field) {
                continue;
            }
            payload.push((field.clone(), enum_payload_needs_copy(ty, dataclass_names)));
        }
    }
    let mut ins = Vec::new();
    for key in ["tag", "case", "rawValue"] {
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(key.into())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::ConstStr(key.into())));
    }
    for (field, copy_ty) in &payload {
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        if let Some(ty) = copy_ty {
            ins.push(mir_op(MirOp::Call(SmolStr::new(format!("{ty}_copy")))));
        }
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
    }
    ins.push(mir_op(MirOp::ConstStr(name.to_string())));
    ins.push(mir_op(MirOp::ConstStr("__type".into())));
    ins.push(mir_op(MirOp::DictBuild((payload.len() + 4) as u32)));
    // Boxing a copied enum as `any P` needs the same `__witness_P_*` slots
    // the case init shells install. Stay single-block like `{T}_copy`.
    let mut local_count = 1u32;
    if !conformances.is_empty() {
        local_count = emit_enum_witnesses(&mut ins, name, 1, conformances, protocol_methods);
    }
    ins.push(mir_op(MirOp::Return));
    // Same single-block shell shape as `{T}_copy`. Interpreter / WASM `Call`
    // with no dest only leaves a stack result for that form; a multi-block
    // `{Enum}_copy` dropped the rebuilt enum on class field stores.
    // Optional `nil` stays nil because assignment copy skips Optional / nil RHS.
    mir_shell_fn(SmolStr::new(format!("{name}_copy")), 1, local_count, ins)
}

fn walk_nested_enum_shells(
    out: &mut Vec<MirFunction>,
    outer: &SmolStr,
    members: &[Decl],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
    module_idx: &ModuleIndex,
) {
    for member in members {
        match member {
            Decl::Enum {
                name,
                cases,
                conformances,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                let merged = module_idx.merged_conformances(&qualified, conformances);
                push_enum_shells(
                    out,
                    &qualified,
                    cases,
                    merged.as_slice(),
                    protocol_methods,
                    &module_idx.dataclass_names,
                );
            }
            Decl::Class { name, members, .. }
            | Decl::Actor { name, members, .. }
            | Decl::Struct { name, members, .. } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                walk_nested_enum_shells(out, &qualified, members, protocol_methods, module_idx);
            }
            _ => {}
        }
    }
}

/// Enum case init shells for native/WASM (mirrors codegen `{Enum}_{case}_init`).
pub fn lower_enum_shells(module: &Module) -> Vec<MirFunction> {
    let module_idx = ModuleIndex::from_module(module);
    let protocol_methods = module_idx.protocol_methods.clone();
    let mut out = Vec::new();
    for decl in &module.decls {
        match decl {
            Decl::Enum {
                name,
                cases,
                conformances,
                ..
            } => {
                let merged = module_idx.merged_conformances(name, conformances);
                push_enum_shells(
                    &mut out,
                    name,
                    cases,
                    merged.as_slice(),
                    &protocol_methods,
                    &module_idx.dataclass_names,
                );
            }
            Decl::Class { name, members, .. }
            | Decl::Actor { name, members, .. }
            | Decl::Struct { name, members, .. } => {
                walk_nested_enum_shells(&mut out, name, members, &protocol_methods, &module_idx);
            }
            _ => {}
        }
    }
    out
}

fn enum_raw_value_instrs(value: Option<&Expr>, tag_val: i64) -> Vec<MirInstr> {
    match value {
        Some(Expr::Literal {
            value: Literal::String(s),
            ..
        }) => vec![mir_op(MirOp::ConstStr(s.clone()))],
        Some(Expr::Literal {
            value: Literal::Integer { value, .. },
            ..
        }) => vec![mir_op(MirOp::ConstI32(*value as i32))],
        _ => vec![mir_op(MirOp::ConstI32(tag_val as i32))],
    }
}

fn integer_narrow_cast_op_for_type(ty: &syx_ast::TypeExpr) -> Option<MirOp> {
    let to_name = mir_type_expr_name(ty)?;
    let to_k = syx_stdlib::from_type_name(to_name.as_str())?;
    let from_k = if syx_stdlib::is_unsigned(to_k) {
        syx_stdlib::NumericKind::UInt
    } else {
        syx_stdlib::NumericKind::Int
    };
    if !syx_stdlib::is_integer_narrowing(from_k, to_k) {
        return None;
    }
    Some(MirOp::NumericCast {
        from: syx_stdlib::resolve_alias(from_k).to_byte(),
        to: syx_stdlib::resolve_alias(to_k).to_byte(),
    })
}

pub(crate) fn lower_dataclass_init_shell(
    name: &SmolStr,
    fields: &[(SmolStr, syx_ast::TypeExpr)],
    conformances: &[SmolStr],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
) -> MirFunction {
    let mut ins = Vec::new();
    for (slot, (field, ty)) in fields.iter().enumerate() {
        ins.push(mir_op(MirOp::LoadLocal(slot as u32)));
        if let Some(cast) = integer_narrow_cast_op_for_type(ty) {
            ins.push(mir_op(cast));
        }
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
    }
    ins.push(mir_op(MirOp::ConstStr(name.to_string())));
    ins.push(mir_op(MirOp::ConstStr("__type".to_string())));
    ins.push(mir_op(MirOp::DictBuild((fields.len() + 1) as u32)));
    // E3: `struct X: P` memberwise shell must install protocol witnesses; otherwise
    // `s.a()` on `[P]` does ObjectGet(`__witness_P_a`) → nil / wrong-value 0.
    let self_slot = fields.len() as u32;
    let mut local_count = fields.len() as u32;
    if !conformances.is_empty() {
        ins.push(mir_op(MirOp::StoreLocal(self_slot)));
        local_count = self_slot + 1;
        for protocol in conformances {
            let methods = protocol_methods.get(protocol).cloned().unwrap_or_default();
            for method in methods {
                let fn_name = format!("{name}_{method}");
                ins.push(mir_op(MirOp::LoadLocal(self_slot)));
                ins.push(mir_op(MirOp::ConstFnIndex(fn_name)));
                ins.push(mir_op(MirOp::ConstStr(format!(
                    "__witness_{protocol}_{method}"
                ))));
                ins.push(mir_op(MirOp::ObjectSet));
                ins.push(mir_op(MirOp::StoreLocal(self_slot)));
            }
        }
        ins.push(mir_op(MirOp::LoadLocal(self_slot)));
    }
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(
        SmolStr::new(format!("{name}_init")),
        fields.len() as u32,
        local_count,
        ins,
    )
}

pub(crate) fn lower_dataclass_copy_shell(
    name: &SmolStr,
    fields: &[(SmolStr, syx_ast::TypeExpr)],
    conformances: &[SmolStr],
    protocol_methods: &indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
) -> MirFunction {
    // R-35: rebuild the bag directly — do not Call `{T}_init` (0-arg defaulted
    // inits ignore stack field values and would drop the copy payload).
    let mut ins = Vec::new();
    for (field, _) in fields {
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
    }
    ins.push(mir_op(MirOp::ConstStr(name.to_string())));
    ins.push(mir_op(MirOp::ConstStr("__type".to_string())));
    ins.push(mir_op(MirOp::DictBuild((fields.len() + 1) as u32)));
    // Boxing a copied struct as `any P` needs the same `__witness_P_*` slots
    // the init shell installs. Keep this a single-block shell.
    let mut local_count = 1u32;
    if !conformances.is_empty() {
        ins.push(mir_op(MirOp::StoreLocal(1)));
        local_count = 2;
        for protocol in conformances {
            let methods = protocol_methods.get(protocol).cloned().unwrap_or_default();
            for method in methods {
                let fn_name = format!("{name}_{method}");
                ins.push(mir_op(MirOp::LoadLocal(1)));
                ins.push(mir_op(MirOp::ConstFnIndex(fn_name)));
                ins.push(mir_op(MirOp::ConstStr(format!(
                    "__witness_{protocol}_{method}"
                ))));
                ins.push(mir_op(MirOp::ObjectSet));
                ins.push(mir_op(MirOp::StoreLocal(1)));
            }
        }
        ins.push(mir_op(MirOp::LoadLocal(1)));
    }
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(SmolStr::new(format!("{name}_copy")), 1, local_count, ins)
}

/// R-20: structural equality shell `{T}_==`.
///
/// MIR lowering emits `Call("{T}_==")` for any struct / data class operand
/// (`mir_lower_expr_binary.rs`), but no shell was synthesized, so every comparison
/// failed at check time with `[C020] Unknown function 'Point_=='`.
///
/// Semantics: field-by-field structural equality over the runtime bag. Local 0 is the
/// left operand, local 1 the right operand, local 2 accumulates the running boolean.
pub(crate) fn lower_dataclass_eq_shell(
    name: &SmolStr,
    fields: &[(SmolStr, syx_ast::TypeExpr)],
) -> MirFunction {
    let mut ins = Vec::new();
    if fields.is_empty() {
        // No fields: same-type values are structurally equal.
        ins.push(mir_op(MirOp::ConstBool(true)));
        ins.push(mir_op(MirOp::Return));
        return mir_shell_fn(SmolStr::new(format!("{name}_==")), 2, 2, ins);
    }
    // acc = true
    ins.push(mir_op(MirOp::ConstBool(true)));
    ins.push(mir_op(MirOp::StoreLocal(2)));
    for (field, _) in fields {
        // acc = acc && (l[field] == r[field])
        ins.push(mir_op(MirOp::LoadLocal(2)));
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::LoadLocal(1)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::ValueEq));
        ins.push(mir_op(MirOp::And));
        ins.push(mir_op(MirOp::StoreLocal(2)));
    }
    ins.push(mir_op(MirOp::LoadLocal(2)));
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(SmolStr::new(format!("{name}_==")), 2, 3, ins)
}

/// R-20: `{T}_!=` — negation of `{T}_==`.
pub(crate) fn lower_dataclass_ne_shell(
    name: &SmolStr,
    _fields: &[(SmolStr, syx_ast::TypeExpr)],
) -> MirFunction {
    let eq_name = SmolStr::new(format!("{name}_=="));
    let mut ins = Vec::new();
    ins.push(mir_op(MirOp::LoadLocal(0)));
    ins.push(mir_op(MirOp::LoadLocal(1)));
    ins.push(mir_op(MirOp::Call(eq_name)));
    ins.push(mir_op(MirOp::Not));
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(SmolStr::new(format!("{name}_!=")), 2, 2, ins)
}

pub(crate) fn lower_dataclass_describe_shell(
    name: &SmolStr,
    fields: &[(SmolStr, syx_ast::TypeExpr)],
) -> MirFunction {
    // R-22: every field gets a `name: ` label, including the first. The previous version
    // only prefixed non-first fields, printing `Point(3, y: 4)`.
    let mut ins = vec![mir_op(MirOp::ConstStr(format!("{name}(")))];
    for (i, (field, _)) in fields.iter().enumerate() {
        let prefix = if i == 0 {
            format!("{field}: ")
        } else {
            format!(", {field}: ")
        };
        ins.push(mir_op(MirOp::ConstStr(prefix)));
        ins.push(mir_op(MirOp::ConcatStr));
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::ToStr));
        ins.push(mir_op(MirOp::ConcatStr));
    }
    ins.push(mir_op(MirOp::ConstStr(")".to_string())));
    ins.push(mir_op(MirOp::ConcatStr));
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(SmolStr::new(format!("{name}_describe")), 1, 1, ins)
}

pub(crate) fn lower_dataclass_hash_into_shell(
    name: &SmolStr,
    fields: &[(SmolStr, syx_ast::TypeExpr)],
) -> MirFunction {
    let mut ins = Vec::new();
    for (field, _) in fields {
        ins.push(mir_op(MirOp::LoadLocal(1)));
        ins.push(mir_op(MirOp::LoadLocal(0)));
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
        ins.push(mir_op(MirOp::FieldGet));
        ins.push(mir_op(MirOp::CallHost(host_fn_index(
            HostFnId::HasherCombine,
        ))));
        ins.push(mir_op(MirOp::StoreLocal(1)));
    }
    ins.push(mir_op(MirOp::LoadLocal(1)));
    ins.push(mir_op(MirOp::Return));
    mir_shell_fn(SmolStr::new(format!("{name}_hash_into")), 2, 2, ins)
}

pub fn merge_mir_functions(mir: &mut MirModule, extra: Vec<MirFunction>) {
    for func in extra {
        if !mir.functions.iter().any(|f| f.name == func.name) {
            mir.functions.push(func);
        }
    }
}

/// R-21: merge synthesized dataclass/enum/finalclass shells, **replacing** any existing
/// function with the same name.
///
/// Why this differs from [`merge_mir_functions`]: `lower_class_init` runs first and emits a
/// generic `{Type}_init` with `param_count = 0` that builds only `{__type: "Type"}`. For a
/// struct or data class the memberwise shell from `lower_dataclass_init_shell` is the
/// correct one (`param_count = fields.len()`, builds every field). Plain name-presence
/// merging silently kept the generic zero-arg version, so every struct instance was
/// constructed with empty fields — which is why `p.x` read back `nil` on this path and
/// `p == r` compared `nil == nil` into `true`.
pub fn merge_mir_shell_functions(mir: &mut MirModule, extra: Vec<MirFunction>) {
    for func in extra {
        match mir.functions.iter_mut().find(|f| f.name == func.name) {
            Some(existing) => {
                // R-21: memberwise `{Type}_init` must replace the generic zero-arg init.
                // User methods such as `describe()` keep their own body (G5).
                if func.name.ends_with("_init") {
                    *existing = func;
                }
            }
            None => mir.functions.push(func),
        }
    }
}

/// Prefix merged user-dependency MIR symbols and relink internal calls (SYX 39.0).
pub fn prefix_user_dep_mir_batch(functions: &mut [MirFunction], module_stem: &str) {
    let prefix = format!("{module_stem}_");
    let mut rename = indexmap::IndexMap::new();
    for f in functions.iter() {
        if f.name.as_str() == "main" || f.name.starts_with(prefix.as_str()) {
            continue;
        }
        rename.insert(f.name.clone(), SmolStr::new(format!("{prefix}{}", f.name)));
    }
    fn relink_instr(instr: &mut MirInstr, rename: &indexmap::IndexMap<SmolStr, SmolStr>) {
        match &mut instr.op {
            MirOp::Call(name) | MirOp::ActorCall(name) | MirOp::TaskSpawn(name) => {
                if let Some(new_name) = rename.get(name) {
                    *name = new_name.clone();
                }
            }
            MirOp::MakeClosure(name, _) => {
                if let Some(new_name) = rename.get(name) {
                    *name = new_name.clone();
                }
            }
            _ => {}
        }
    }
    for f in functions.iter_mut() {
        if let Some(new_name) = rename.get(&f.name) {
            f.name = new_name.clone();
        }
        for instr in &mut f.instructions {
            relink_instr(instr, &rename);
        }
        for block in &mut f.blocks {
            for instr in &mut block.instructions {
                relink_instr(instr, &rename);
            }
        }
    }
}
