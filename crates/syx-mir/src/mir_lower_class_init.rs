//! SYX MIR class init / protocol witness / vtable lowering.
//! Extracted in S2-I206 (zero semantics; crate-private).

use crate::flatten_blocks;
use crate::lower_expr;
use crate::lower_stmt;
use crate::mir_local_names_for_slots;
use crate::mir_local_types_for_slots;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_lower_expr_call_ident::emit_field_default_lit;
use crate::mir_module_index::ModuleIndex;
use crate::mir_types::{MirFunction, MirInstr, MirModule, MirOp};
use crate::register_param_local_type;
use indexmap::IndexSet;
use smol_str::SmolStr;
use std::cell::Cell;
use std::rc::Rc;
use syx_ast::Stmt;
use syx_diagnostics::SyxResult;

pub(crate) fn emit_protocol_witnesses(
    ctx: &mut LowerCtx,
    block: u32,
    self_slot: u32,
    type_name: &SmolStr,
    conformances: &[SmolStr],
) {
    const PROTOCOL_METHODS: &[(&str, &[&str])] = &[
        ("Iterator", &["next"]),
        ("Comparable", &["compare"]),
        ("Equatable", &["equals"]),
    ];
    for protocol in conformances {
        let methods: Vec<SmolStr> = if let Some(user) = ctx.module.protocol_methods.get(protocol) {
            user.clone()
        } else {
            PROTOCOL_METHODS
                .iter()
                .find(|(proto_name, _)| protocol.as_str() == *proto_name)
                .map(|(_, ms)| ms.iter().map(|m| SmolStr::new(*m)).collect())
                .unwrap_or_default()
        };
        for method in &methods {
            let fn_name = ctx.module.protocol_witness_fn(type_name, method);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstFnIndex(fn_name.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(format!("__witness_{protocol}_{method}")),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ObjectSet,
                    span: None,
                },
            );
            // R-45: ObjectSet leaves the updated object on the stack; write back
            // self so subsequent ArrayBuild / ctors do not alias stack garbage.
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(self_slot),
                    span: None,
                },
            );
        }
    }
}

pub(crate) fn emit_class_vtable_slots_mir(
    ctx: &mut LowerCtx,
    block: u32,
    self_slot: u32,
    type_name: &SmolStr,
) {
    let Some(vtable) = ctx.module.class_vtables.get(type_name).cloned() else {
        return;
    };
    for (method, fn_name) in vtable {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(self_slot),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstFnIndex(fn_name.to_string()),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(format!("__vtable_{method}")),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ObjectSet,
                span: None,
            },
        );
        // R-45: same StoreLocal hygiene as protocol witnesses (vtable ObjectSet).
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(self_slot),
                span: None,
            },
        );
    }
}

pub(crate) fn mir_instruction_count(ctx: &LowerCtx) -> u32 {
    ctx.blocks.iter().map(|b| b.instructions.len() as u32).sum()
}

pub(crate) fn emit_mut_ref_cell_wrap_mir(ctx: &mut LowerCtx, block: u32, self_slot: u32) {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(self_slot),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("__syx_ref".to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("MutRefCell".to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("__type".to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::DictBuild(2),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(self_slot),
            span: None,
        },
    );
}

pub(crate) fn lower_class_init(
    mir: &mut MirModule,
    type_name: &SmolStr,
    fields: &[SmolStr],
    params: &[syx_ast::Param],
    body: &[Stmt],
    is_actor: bool,
    conformances: &[SmolStr],
    module_idx: &ModuleIndex,
    imports: &IndexSet<SmolStr>,
    globals: &[SmolStr],
    closure_ids: Rc<Cell<u32>>,
) -> SyxResult<()> {
    let overloaded = module_idx.init_overload_types.contains(type_name);
    let init_name = syx_ast::type_init_fn_name(type_name.as_str(), params.len(), overloaded);
    let mut ctx = LowerCtx::new(
        init_name.clone(),
        module_idx.clone(),
        imports.clone(),
        globals.to_vec(),
        closure_ids,
    );
    // parity with codegen — init builds raw dict then wraps MutRefCell after body.
    ctx.mut_ref_params.clear();
    ctx.mut_ref_aliases.clear();
    for param in params {
        ctx.alloc_local(&param.name);
        register_param_local_type(&mut ctx, param);
    }
    let self_slot = ctx.alloc_local(&SmolStr::new("self"));
    let entry = ctx.fresh_block();
    ctx.active_block = entry;
    crate::emit_param_integer_narrows(params, &mut ctx, entry);
    for field in fields {
        let param_slot = params
            .iter()
            .find(|p| p.name == *field)
            .and_then(|p| ctx.locals.get(&p.name).copied());
        if let Some(slot) = param_slot {
            ctx.emit(
                entry,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
        } else if let Some(lit) = module_idx.lookup_field_default(type_name, field) {
            // R-35 / U-33…U-38 + E20: own or ancestor FieldDefaultLit when init omits the field.
            emit_field_default_lit(&mut ctx, entry, &lit);
        } else if let Some(expr) = module_idx.lookup_field_default_expr(type_name, field) {
            // G18: `var b: B? = B()` constructs instead of padding ConstNil.
            let r = ctx.fresh_reg();
            lower_expr(&expr, r, &mut ctx, entry);
        } else {
            crate::mir_nil::emit_nil(&mut ctx, entry, None);
        }
        let padded_nil = param_slot.is_none()
            && module_idx.lookup_field_default(type_name, field).is_none()
            && module_idx
                .lookup_field_default_expr(type_name, field)
                .is_none();
        if !padded_nil {
            if let Some(field_ty) = module_idx
                .class_field_types
                .get(type_name)
                .and_then(|fields| fields.get(field))
            {
                let from_ty = params
                    .iter()
                    .find(|p| p.name == *field)
                    .and_then(|p| p.ty.as_ref())
                    .and_then(crate::mir_module_index::mir_type_expr_name);
                crate::emit_integer_narrow_to_type_if_needed(
                    from_ty.as_deref(),
                    field_ty.as_str(),
                    ctx.fresh_reg(),
                    &mut ctx,
                    entry,
                );
            }
        }
        ctx.emit(
            entry,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(field.to_string()),
                span: None,
            },
        );
    }
    ctx.emit(
        entry,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr(type_name.to_string()),
            span: None,
        },
    );
    ctx.emit(
        entry,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("__type".to_string()),
            span: None,
        },
    );
    ctx.emit(
        entry,
        MirInstr {
            dest: None,
            op: MirOp::DictBuild((fields.len() + 1) as u32),
            span: None,
        },
    );
    ctx.emit(
        entry,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(self_slot),
            span: None,
        },
    );
    ctx.local_types
        .insert(SmolStr::new("self"), type_name.clone());
    emit_class_vtable_slots_mir(&mut ctx, entry, self_slot, type_name);
    if is_actor {
        ctx.emit(
            entry,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(self_slot),
                span: None,
            },
        );
        ctx.emit(
            entry,
            MirInstr {
                dest: None,
                op: MirOp::ActorRegister,
                span: None,
            },
        );
        ctx.emit(
            entry,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(self_slot),
                span: None,
            },
        );
    }
    emit_protocol_witnesses(&mut ctx, entry, self_slot, type_name, conformances);
    let init_body_pc = mir_instruction_count(&ctx);
    // Match lower_function: after if/for/return the live block is active_block.
    // Always lowering into `entry` skips trailing stmts once entry ends in Jump
    // (hard-terminated), leaving the merge block empty → MIR026 / MIR011.
    for stmt in body {
        if ctx.block_hard_terminated(ctx.active_block) {
            break;
        }
        let block = ctx.active_block;
        lower_stmt(stmt, &mut ctx, block);
    }
    let init_wrap_pc = mir_instruction_count(&ctx);
    let cont = ctx.active_block;
    // Struct/dataclass values stay bare dicts; class/actor instances use MutRefCell.
    // Skip wrap/Return when every path already returned (e.g. only `return nil`).
    if !ctx.block_hard_terminated(cont) {
        if is_actor || module_idx.class_types.contains_key(type_name) {
            emit_mut_ref_cell_wrap_mir(&mut ctx, cont, self_slot);
        }
        emit_protocol_witnesses(&mut ctx, cont, self_slot, type_name, conformances);
        ctx.emit(
            cont,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(self_slot),
                span: None,
            },
        );
        ctx.emit(
            cont,
            MirInstr {
                dest: None,
                op: MirOp::Return,
                span: None,
            },
        );
    }
    if let Some(d) = ctx.take_error_diagnostic() {
        return Err(d);
    }
    let blocks = ctx.blocks;
    let instructions = flatten_blocks(&blocks);
    // Match lower_function: slot high-water mark, not locals.len(). If/else
    // push_scope+pop_scope drops temp names from the map while StoreLocal
    // indices from member-assign temps remain → MIR011 when using len().
    let local_count = ctx.next_local_slot;
    let local_names = mir_local_names_for_slots(&ctx.locals, local_count);
    let local_types = mir_local_types_for_slots(&ctx.locals, &ctx.local_types, local_count);
    let closures = std::mem::take(&mut ctx.pending_closures);
    mir.functions.push(MirFunction {
        name: init_name,
        param_count: params.len() as u32,
        local_count,
        entry,
        blocks,
        instructions,
        local_names,
        local_types,
        init_body_pc,
        init_wrap_pc,
        owner_module: None,
    });
    mir.functions.extend(closures);
    Ok(())
}
