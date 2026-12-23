//! SYX MIR `Expr::MemberAssign` lowering.
//! Extracted in S2-I176 (zero semantics; crate-private).

use crate::collection_method_mir_op;
use crate::emit_store_integer_narrow;
use crate::expr_is_array_like;
use crate::expr_is_dict_like;
use crate::expr_is_set_like;
use crate::infer_object_type_name;
use crate::is_static_type_member_call;
use crate::lower_expr;
use crate::lower_stmt;
use crate::member_field_type;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::type_name_dispatch_base;
use smol_str::SmolStr;
use syx_ast::{CallArg, Expr};
use syx_diagnostics::Span;
use syx_stdlib::{host_fn_index, HostFnId};

pub(crate) fn lower_expr_member_assign(
    object: &Box<Expr>,
    name: &SmolStr,
    value: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if let Expr::Ident {
        name: type_name, ..
    } = object.as_ref()
    {
        if is_static_type_member_call(object, ctx) {
            let set_method = syx_ast::var_global_setter_method(name);
            let setter_fn = SmolStr::new(format!("{type_name}_{set_method}"));
            let has_local = ctx
                .module
                .property_setters
                .contains(&(type_name.clone(), name.clone()));
            let has_static = ctx
                .module
                .static_class_methods
                .contains(&(type_name.clone(), set_method.clone()));
            let has_merged = ctx.module.callable_extensions.contains(&setter_fn);
            if has_local || has_static || has_merged {
                lower_expr(value, ctx.fresh_reg(), ctx, block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(setter_fn),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Some(type_name) = infer_object_type_name(object, ctx) {
        if let Some(setter) = ctx.module.property_setter_fn(&type_name, name) {
            if !is_static_type_member_call(object, ctx) {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                lower_expr(value, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(setter),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Expr::Ident {
        name: type_name, ..
    } = object.as_ref()
    {
        if let Some((global_name, mutable)) = ctx.module.static_var_global(type_name, name) {
            if mutable {
                if let Some(slot) = ctx.global_slot(&global_name) {
                    let observer = ctx.module.lookup_property_observer(type_name, name);
                    let saved_locals = ctx.locals.clone();
                    if let Some((will_set, did_set)) = observer {
                        let old_slot = ctx.alloc_local(&SmolStr::new("oldValue"));
                        let new_slot = ctx.alloc_local(&SmolStr::new("newValue"));
                        if did_set.is_some() {
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::LoadGlobal(slot),
                                    span: None,
                                },
                            );
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::StoreLocal(old_slot),
                                    span: None,
                                },
                            );
                        }
                        if let Some(stmts) = will_set {
                            ctx.lower_rhs_for_field_store(value, block);
                            emit_member_store_narrow(object, name, value, dest, ctx, block);
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::StoreLocal(new_slot),
                                    span: None,
                                },
                            );
                            for stmt in stmts {
                                lower_stmt(&stmt, ctx, block);
                            }
                        }
                        lower_expr(value, dest, ctx, block);
                        emit_member_store_narrow(object, name, value, dest, ctx, block);
                        ctx.emit(
                            block,
                            MirInstr {
                                dest: None,
                                op: MirOp::StoreGlobal(slot),
                                span: None,
                            },
                        );
                        if let Some(stmts) = did_set {
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::LoadGlobal(slot),
                                    span: None,
                                },
                            );
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::StoreLocal(new_slot),
                                    span: None,
                                },
                            );
                            let v_slot = ctx.alloc_local(&SmolStr::new("v"));
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::LoadLocal(new_slot),
                                    span: None,
                                },
                            );
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::StoreLocal(v_slot),
                                    span: None,
                                },
                            );
                            for stmt in stmts {
                                lower_stmt(&stmt, ctx, block);
                            }
                        }
                        ctx.locals = saved_locals;
                        return;
                    }
                    lower_expr(value, dest, ctx, block);
                    emit_member_store_narrow(object, name, value, dest, ctx, block);
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreGlobal(slot),
                            span: None,
                        },
                    );
                    return;
                }
            }
        }
    }
    if try_lower_nested_value_member_assign(object, name, value, ctx, block) {
        return;
    }
    let obj_type = if let Expr::Ident { name: obj_name, .. } = object.as_ref() {
        ctx.receiver_class_type(obj_name)
    } else {
        None
    };
    let obj_reg = ctx.fresh_reg();
    // Keep MutRefCell handles raw so write-back can update `__syx_ref`.
    // ForceUnwrap moves `active_block`; later ObjectSet / write-back must
    // emit on the join, matching member reads and method calls on `x!.n`.
    let mut block = block;
    if let Expr::Ident { name: obj_name, .. } = object.as_ref() {
        ctx.lower_load_binding_raw(obj_name, block);
    } else {
        lower_expr(object, obj_reg, ctx, block);
        block = ctx.continuation_block(block);
    }
    let tmp_slot = ctx.alloc_local(&SmolStr::new(format!("__obs_{obj_reg}")));
    let needs_writeback = if let Expr::Ident { name: obj_name, .. } = object.as_ref() {
        ctx.member_assign_unwraps_object(object) && ctx.is_class_instance_binding(obj_name)
    } else {
        false
    };
    let inner_write_slot =
        needs_writeback.then(|| ctx.alloc_local(&SmolStr::new(format!("__syx_inner_{obj_reg}"))));
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(tmp_slot),
            span: None,
        },
    );
    let observer = obj_type
        .as_ref()
        .and_then(|ty| ctx.module.lookup_property_observer(ty, name));
    let suppress_observers = ctx.in_class_init()
        && matches!(object.as_ref(), Expr::Ident { name: obj_name, .. } if obj_name.as_str() == "self");
    let saved_locals = ctx.locals.clone();
    let run_observers = observer.as_ref().filter(|_| !suppress_observers);
    if let Some((will_set, did_set)) = run_observers {
        let old_slot = ctx.alloc_local(&SmolStr::new("oldValue"));
        let new_slot = ctx.alloc_local(&SmolStr::new("newValue"));
        if did_set.is_some() {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(tmp_slot),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(name.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::FieldGet,
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(old_slot),
                    span: None,
                },
            );
        }
        if let Some(stmts) = will_set {
            ctx.lower_rhs_for_field_store(value, block);
            emit_member_store_narrow(object, name, value, dest, ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(new_slot),
                    span: None,
                },
            );
            for stmt in stmts {
                lower_stmt(stmt, ctx, block);
            }
        }
        ctx.emit(
            block,
            MirInstr {
                dest: Some(obj_reg),
                op: MirOp::LoadLocal(tmp_slot),
                span: None,
            },
        );
        if !(ctx.in_class_init()
            && matches!(object.as_ref(), Expr::Ident { name: obj_name, .. } if obj_name.as_str() == "self"))
            && !expr_is_dict_like(object, ctx)
        {
            ctx.emit_unwrap_syx_ref(block);
        }
        ctx.lower_rhs_for_field_store(value, block);
        emit_member_store_narrow(object, name, value, dest, ctx, block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(name.to_string()),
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
        if let Some(inner_slot) = inner_write_slot {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(inner_slot),
                    span: None,
                },
            );
        }
        if let Some(stmts) = did_set {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(tmp_slot),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(name.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::FieldGet,
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(new_slot),
                    span: None,
                },
            );
            let v_slot = ctx.alloc_local(&SmolStr::new("v"));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(new_slot),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(v_slot),
                    span: None,
                },
            );
            for stmt in stmts {
                lower_stmt(stmt, ctx, block);
            }
        }
    } else {
        ctx.emit(
            block,
            MirInstr {
                dest: Some(obj_reg),
                op: MirOp::LoadLocal(tmp_slot),
                span: None,
            },
        );
        if !(ctx.in_class_init()
            && matches!(object.as_ref(), Expr::Ident { name: obj_name, .. } if obj_name.as_str() == "self"))
            && !expr_is_dict_like(object, ctx)
        {
            ctx.emit_unwrap_syx_ref(block);
        }
        ctx.lower_rhs_for_field_store(value, block);
        emit_member_store_narrow(object, name, value, dest, ctx, block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(name.to_string()),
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
        if let Some(inner_slot) = inner_write_slot {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(inner_slot),
                    span: None,
                },
            );
        }
    }
    ctx.locals = saved_locals;
    if let Expr::Ident { name: obj_name, .. } = object.as_ref() {
        if let Some(inner_slot) = inner_write_slot {
            ctx.emit_mut_ref_cell_writeback_from_inner(obj_name, inner_slot, block);
        } else if ctx.should_unwrap_class_local(obj_name) && !ctx.in_class_init() {
            ctx.lower_store_binding(obj_name, block);
        } else if let Some(&slot) = ctx.locals.get(obj_name) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        }
    } else if let Expr::ForceUnwrap { expr: inner, .. } = object.as_ref() {
        // `o!.x = 9` / `d["k"]!.x = 9`: ObjectSet left the updated payload on
        // the stack. Write it back into the Optional binding or Dictionary slot.
        let updated = ctx.alloc_local(&SmolStr::new("__syx_unwrap_wb"));
        emit_store_local(updated, ctx, block);
        writeback_updated_place(inner, updated, ctx, block);
    }
}

enum PlaceStep {
    Field(SmolStr),
    Index(Box<Expr>),
    Unwrap,
}

fn value_struct_base(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    let ty = infer_object_type_name(expr, ctx)?;
    let base = type_name_dispatch_base(&ty);
    let base = crate::mir_module_index::canonical_nominal_type(base.as_str(), &ctx.module);
    if ctx.module.dataclass_names.contains(&base) && !ctx.module.actor_types.contains(&base) {
        Some(base)
    } else {
        None
    }
}

fn ident_expr(name: SmolStr) -> Expr {
    Expr::Ident {
        name,
        span: Span::DUMMY,
    }
}

fn collect_place(expr: &Expr, ctx: &LowerCtx) -> Option<(Expr, Vec<(PlaceStep, Expr)>)> {
    match expr {
        Expr::Ident { name, .. } => {
            if ctx.locals.contains_key(name) || ctx.global_slot(name).is_some() {
                Some((ident_expr(name.clone()), Vec::new()))
            } else if ctx.is_enclosing_stored_field(name) {
                let root = ident_expr(SmolStr::new("self"));
                Some((root, vec![(PlaceStep::Field(name.clone()), expr.clone())]))
            } else {
                Some((ident_expr(name.clone()), Vec::new()))
            }
        }
        Expr::Member { object, name, .. } => {
            let (root, mut steps) = collect_place(object, ctx)?;
            steps.push((PlaceStep::Field(name.clone()), expr.clone()));
            Some((root, steps))
        }
        Expr::Index { object, index, .. } => {
            let (root, mut steps) = collect_place(object, ctx)?;
            steps.push((PlaceStep::Index(index.clone()), expr.clone()));
            Some((root, steps))
        }
        Expr::ForceUnwrap { expr: inner, .. } => {
            let (root, mut steps) = collect_place(inner, ctx)?;
            steps.push((PlaceStep::Unwrap, expr.clone()));
            Some((root, steps))
        }
        _ => None,
    }
}

fn emit_load_root(root: &Expr, ctx: &mut LowerCtx, block: u32) {
    if let Expr::Ident { name, .. } = root {
        ctx.lower_load_binding_raw(name, block);
    } else {
        lower_expr(root, ctx.fresh_reg(), ctx, block);
    }
}

fn expr_is_optional_typed(expr: &Expr, ctx: &LowerCtx) -> bool {
    infer_object_type_name(expr, ctx).is_some_and(|ty| {
        let s = ty.as_str();
        s.ends_with('?') || s.starts_with("Optional<")
    })
}

fn emit_copy_value_struct(expr: &Expr, ctx: &mut LowerCtx, block: u32) {
    if expr_is_optional_typed(expr, ctx) {
        return;
    }
    if let Some(base) = value_struct_base(expr, ctx) {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::Call(SmolStr::new(format!("{base}_copy"))),
                span: None,
            },
        );
    }
}

fn uniquify_collection_on_stack(expr: &Expr, ctx: &mut LowerCtx, block: u32) {
    if expr_is_optional_typed(expr, ctx) {
        return;
    }
    if !(expr_is_array_like(expr, ctx)
        || expr_is_set_like(expr, ctx)
        || expr_is_dict_like(expr, ctx))
    {
        return;
    }
    let uniq = ctx.fresh_reg();
    ctx.emit(
        block,
        MirInstr {
            dest: Some(uniq),
            op: MirOp::CallHost(host_fn_index(HostFnId::HeapSlotUniquify)),
            span: None,
        },
    );
}

fn emit_force_unwrap_stack(ctx: &mut LowerCtx, block: u32) -> u32 {
    let trap = ctx.fresh_block();
    let end = ctx.fresh_block();
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::JumpIfNil(trap),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::Jump(end),
            span: None,
        },
    );
    ctx.link(block, trap);
    ctx.link(block, end);
    ctx.emit(
        trap,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("Unexpectedly found nil while unwrapping an Optional value".into()),
            span: None,
        },
    );
    ctx.emit(
        trap,
        MirInstr {
            dest: None,
            op: MirOp::Throw,
            span: None,
        },
    );
    ctx.active_block = end;
    end
}

fn writeback_updated_place(place: &Expr, updated_slot: u32, ctx: &mut LowerCtx, block: u32) {
    match place {
        Expr::Ident { name, .. } => {
            emit_load_local(updated_slot, ctx, block);
            if let Some(&slot) = ctx.locals.get(name) {
                emit_store_local(slot, ctx, block);
            } else if let Some(slot) = ctx.global_slot(name) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreGlobal(slot),
                        span: None,
                    },
                );
            } else if ctx.is_enclosing_stored_field(name) {
                let _ = ctx.lower_enclosing_field_store(name, block);
            }
        }
        Expr::Index { object, index, .. } => {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            let block = ctx.continuation_block(block);
            if parent_is_dict(object, ctx) || expr_is_dict_like(object, ctx) {
                emit_load_local(updated_slot, ctx, block);
                lower_expr(index, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ObjectSet,
                        span: None,
                    },
                );
            } else {
                lower_expr(index, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                emit_load_local(updated_slot, ctx, block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ArraySet,
                        span: None,
                    },
                );
            }
            let block = ctx.continuation_block(block);
            writeback_updated_place(
                object,
                updated_slot_for_parent(object, ctx, block),
                ctx,
                block,
            );
        }
        Expr::Member { object, name, .. } => {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            let block = ctx.continuation_block(block);
            emit_load_local(updated_slot, ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(name.to_string()),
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
            let parent_slot = ctx.alloc_local(&SmolStr::new("__syx_wb_parent"));
            emit_store_local(parent_slot, ctx, block);
            writeback_updated_place(object, parent_slot, ctx, block);
        }
        Expr::ForceUnwrap { expr: inner, .. } => {
            writeback_updated_place(inner, updated_slot, ctx, block);
        }
        _ => {}
    }
}

fn updated_slot_for_parent(_object: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    let slot = ctx.alloc_local(&SmolStr::new("__syx_wb_parent"));
    // After ArraySet / ObjectSet the updated parent collection is on the stack.
    emit_store_local(slot, ctx, block);
    slot
}

fn alloc_unique_local(ctx: &mut LowerCtx, prefix: &str) -> u32 {
    ctx.alloc_local(&SmolStr::new(format!("{prefix}_{}", ctx.next_local_slot)))
}

fn emit_store_local(slot: u32, ctx: &mut LowerCtx, block: u32) {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(slot),
            span: None,
        },
    );
}

fn emit_load_local(slot: u32, ctx: &mut LowerCtx, block: u32) {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(slot),
            span: None,
        },
    );
}

fn parent_is_dict(parent: &Expr, ctx: &LowerCtx) -> bool {
    expr_is_dict_like(parent, ctx)
        || infer_object_type_name(parent, ctx)
            .as_ref()
            .is_some_and(|ty| {
                let base = type_name_dispatch_base(ty);
                base.as_str() == "Dictionary"
                    || base.as_str() == "Object"
                    || ty.starts_with("Dictionary<")
            })
}

fn parent_needs_unwrap(parent: &Expr, ctx: &LowerCtx) -> bool {
    !parent_is_dict(parent, ctx) && !expr_is_array_like(parent, ctx)
}

fn emit_step_get(parent_expr: &Expr, step: &PlaceStep, ctx: &mut LowerCtx, block: u32) -> u32 {
    match step {
        PlaceStep::Field(field) => {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(field.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::FieldGet,
                    span: None,
                },
            );
            block
        }
        PlaceStep::Index(index) => {
            if parent_is_dict(parent_expr, ctx) {
                crate::mir_host_cast_helpers::emit_dict_index_get(index, ctx, block)
            } else {
                lower_expr(index, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ArrayGet,
                        span: None,
                    },
                );
                block
            }
        }
        PlaceStep::Unwrap => emit_force_unwrap_stack(ctx, block),
    }
}

fn emit_step_set(
    parent_expr: &Expr,
    step: &PlaceStep,
    updated_slot: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    match step {
        PlaceStep::Field(field) => {
            emit_load_local(updated_slot, ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(field.to_string()),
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
        }
        PlaceStep::Index(index) => {
            if parent_is_dict(parent_expr, ctx) {
                let _ = crate::mir_host_cast_helpers::emit_dict_index_set_slot(
                    index,
                    updated_slot,
                    ctx,
                    block,
                );
            } else {
                lower_expr(index, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                emit_load_local(updated_slot, ctx, block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ArraySet,
                        span: None,
                    },
                );
            }
        }
        PlaceStep::Unwrap => {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Pop,
                    span: None,
                },
            );
            emit_load_local(updated_slot, ctx, block);
        }
    }
}

fn tuple_elem_store_type(object: &Expr, field: &SmolStr, ctx: &LowerCtx) -> Option<SmolStr> {
    let Expr::Ident { name, .. } = object else {
        return None;
    };
    let resolved = ctx.resolve_binding_name(name);
    let elems = ctx.local_tuple_elem_types.get(resolved)?;
    if let Ok(idx) = field.as_str().parse::<usize>() {
        return elems.get(idx).filter(|ty| !ty.is_empty()).cloned();
    }
    let labels = ctx.local_tuple_labels.get(resolved)?;
    let idx = labels
        .iter()
        .position(|label| label.as_ref() == Some(field))?;
    elems.get(idx).filter(|ty| !ty.is_empty()).cloned()
}

fn field_store_dest_type(object: &Expr, field: &SmolStr, ctx: &LowerCtx) -> Option<SmolStr> {
    if let Some(ty) = tuple_elem_store_type(object, field, ctx) {
        return Some(ty);
    }
    if is_static_type_member_call(object, ctx) {
        if let Expr::Ident {
            name: type_name, ..
        } = object
        {
            if let Some((global_name, _)) = ctx.module.static_var_global(type_name, field) {
                if let Some(ty) = ctx.module.global_types.get(&global_name) {
                    return Some(ty.clone());
                }
            }
            return ctx
                .module
                .class_field_types
                .get(type_name)
                .and_then(|fields| fields.get(field))
                .cloned();
        }
    }
    member_field_type(object, field, ctx)
}

fn emit_member_store_narrow(
    object: &Expr,
    field: &SmolStr,
    value: &Expr,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if let Some(to_ty) = field_store_dest_type(object, field, ctx) {
        emit_store_integer_narrow(value, to_ty.as_str(), dest, ctx, block);
    }
}

fn emit_store_root(root: &Expr, ctx: &mut LowerCtx, block: u32) {
    let Expr::Ident { name, .. } = root else {
        return;
    };
    if let Some(&slot) = ctx.locals.get(name) {
        emit_store_local(slot, ctx, block);
    } else if let Some(slot) = ctx.global_slot(name) {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreGlobal(slot),
                span: None,
            },
        );
    } else if ctx.is_enclosing_stored_field(name) {
        let _ = ctx.lower_enclosing_field_store(name, block);
    }
}

fn try_lower_nested_value_member_assign(
    object: &Box<Expr>,
    name: &SmolStr,
    value: &Box<Expr>,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    if value_struct_base(object, ctx).is_none() {
        return false;
    }
    let Some((root, steps)) = collect_place(object, ctx) else {
        return false;
    };
    if steps.is_empty() {
        return false;
    }

    let mut slots = Vec::with_capacity(steps.len() + 1);
    emit_load_root(&root, ctx, block);
    // Mutating methods share `self` through a MutRefCell. Copying `self` would
    // detach the callee local from the caller's binding.
    let root_is_self = matches!(&root, Expr::Ident { name, .. } if name.as_str() == "self");
    if !root_is_self {
        emit_copy_value_struct(&root, ctx, block);
    }
    uniquify_collection_on_stack(&root, ctx, block);
    let root_slot = ctx.alloc_local(&SmolStr::new("__syx_nc_root"));
    emit_store_local(root_slot, ctx, block);
    slots.push(root_slot);

    let mut parent_expr = root.clone();
    let mut block = block;
    for (step, stepped) in &steps {
        emit_load_local(*slots.last().unwrap(), ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        block = emit_step_get(&parent_expr, step, ctx, block);
        emit_copy_value_struct(stepped, ctx, block);
        uniquify_collection_on_stack(stepped, ctx, block);
        let slot = alloc_unique_local(ctx, "__syx_nc_step");
        emit_store_local(slot, ctx, block);
        slots.push(slot);
        parent_expr = stepped.clone();
    }

    let recv_slot = *slots.last().unwrap();
    emit_load_local(recv_slot, ctx, block);
    if !expr_is_dict_like(object, ctx) {
        ctx.emit_unwrap_syx_ref(block);
    }
    ctx.lower_rhs_for_field_store(value, block);
    emit_member_store_narrow(object, name, value, ctx.fresh_reg(), ctx, block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr(name.to_string()),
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
    emit_store_local(recv_slot, ctx, block);

    for i in (0..steps.len()).rev() {
        let parent_slot = slots[i];
        let child_slot = slots[i + 1];
        let parent_expr = if i == 0 {
            root.clone()
        } else {
            steps[i - 1].1.clone()
        };
        emit_load_local(parent_slot, ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        emit_step_set(&parent_expr, &steps[i].0, child_slot, ctx, block);
        emit_store_local(parent_slot, ctx, block);
    }

    emit_load_local(root_slot, ctx, block);
    emit_store_root(&root, ctx, block);
    true
}

/// Nested / indexed mutating calls (`c.inner.bump()`, `b[0].bump()`, `inner.bump()`)
/// uniquify the value-struct receiver, invoke the method, then write the place back.
pub(crate) fn try_lower_nested_value_mutating_call(
    object: &Expr,
    name: &SmolStr,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    let Some(base) = value_struct_base(object, ctx) else {
        return false;
    };
    if !ctx
        .module
        .mutating_methods
        .contains(&(base.clone(), name.clone()))
    {
        return false;
    }
    let Some((root, steps)) = collect_place(object, ctx) else {
        return false;
    };
    if steps.is_empty() {
        return false;
    }
    let mut slots = Vec::with_capacity(steps.len() + 1);
    emit_load_root(&root, ctx, block);
    let root_is_self = matches!(&root, Expr::Ident { name, .. } if name.as_str() == "self");
    if !root_is_self {
        emit_copy_value_struct(&root, ctx, block);
    }
    uniquify_collection_on_stack(&root, ctx, block);
    let root_slot = ctx.alloc_local(&SmolStr::new("__syx_nm_root"));
    emit_store_local(root_slot, ctx, block);
    slots.push(root_slot);

    let mut parent_expr = root.clone();
    let mut block = block;
    for (step, stepped) in &steps {
        emit_load_local(*slots.last().unwrap(), ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        block = emit_step_get(&parent_expr, step, ctx, block);
        emit_copy_value_struct(stepped, ctx, block);
        uniquify_collection_on_stack(stepped, ctx, block);
        let slot = alloc_unique_local(ctx, "__syx_nm_step");
        emit_store_local(slot, ctx, block);
        slots.push(slot);
        parent_expr = stepped.clone();
    }

    let recv_slot = *slots.last().unwrap();
    emit_load_local(recv_slot, ctx, block);
    for arg in args {
        lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
    }
    let arity = args.len().saturating_add(1);
    let instance_twin = ctx
        .module
        .static_class_methods
        .contains(&(base.clone(), name.clone()));
    let is_overload = ctx
        .module
        .arity_overload_methods
        .contains(&(base.clone(), name.clone()));
    let mut call_name = crate::mir_lower_type_members::resolve_type_method_call_name(
        &base,
        name,
        arity,
        instance_twin,
        is_overload,
        &ctx.module.callable_extensions,
    );
    if !ctx.module.callable_extensions.contains(&call_name) {
        for imp in &ctx.imports {
            let prefixed_a = SmolStr::new(format!("{imp}_{base}_{name}__a{arity}"));
            if ctx.module.callable_extensions.contains(&prefixed_a) {
                call_name = prefixed_a;
                break;
            }
            let prefixed = SmolStr::new(format!("{imp}_{base}_{name}"));
            if ctx.module.callable_extensions.contains(&prefixed) {
                call_name = prefixed;
                break;
            }
        }
    }
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::Call(call_name),
            span: None,
        },
    );
    // Struct mutating writes through the uniquified receiver handle already
    // stored in `recv_slot`. The Call result stays in `dest` for the statement.

    for i in (0..steps.len()).rev() {
        let parent_slot = slots[i];
        let child_slot = slots[i + 1];
        let parent_expr = if i == 0 {
            root.clone()
        } else {
            steps[i - 1].1.clone()
        };
        emit_load_local(parent_slot, ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        emit_step_set(&parent_expr, &steps[i].0, child_slot, ctx, block);
        emit_store_local(parent_slot, ctx, block);
    }

    emit_load_local(root_slot, ctx, block);
    emit_store_root(&root, ctx, block);
    true
}

/// Nested member-base index write (`y.inner.items[0] = 9`) uniquifies the
/// value-struct place, updates the collection, then writes every field back.
pub(crate) fn try_lower_nested_place_index_assign(
    object: &Expr,
    index: &Expr,
    value: &Expr,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    if !matches!(
        object,
        Expr::Member { .. } | Expr::Index { .. } | Expr::ForceUnwrap { .. }
    ) {
        return false;
    }
    let Some((root, steps)) = collect_place(object, ctx) else {
        return false;
    };
    if steps.is_empty() {
        return false;
    }

    let mut slots = Vec::with_capacity(steps.len() + 1);
    emit_load_root(&root, ctx, block);
    let root_is_self = matches!(&root, Expr::Ident { name, .. } if name.as_str() == "self");
    if !root_is_self {
        emit_copy_value_struct(&root, ctx, block);
    }
    uniquify_collection_on_stack(&root, ctx, block);
    let root_slot = ctx.alloc_local(&SmolStr::new("__syx_ni_root"));
    emit_store_local(root_slot, ctx, block);
    slots.push(root_slot);

    let mut parent_expr = root.clone();
    let mut block = block;
    for (step, stepped) in &steps {
        emit_load_local(*slots.last().unwrap(), ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        block = emit_step_get(&parent_expr, step, ctx, block);
        emit_copy_value_struct(stepped, ctx, block);
        uniquify_collection_on_stack(stepped, ctx, block);
        let slot = alloc_unique_local(ctx, "__syx_ni_step");
        emit_store_local(slot, ctx, block);
        slots.push(slot);
        parent_expr = stepped.clone();
    }

    let recv_slot = *slots.last().unwrap();
    emit_load_local(recv_slot, ctx, block);
    let field_is_dict = parent_is_dict(object, ctx) || expr_is_dict_like(object, ctx);
    if field_is_dict {
        let r = ctx.fresh_reg();
        lower_expr(value, r, ctx, block);
        block = ctx.continuation_block(block);
        crate::emit_container_indexed_integer_narrow(object, value, r, ctx, block);
        ctx.emit_value_struct_copy_for_expr(value, block);
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        block = ctx.continuation_block(block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ObjectSet,
                span: None,
            },
        );
    } else {
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        block = ctx.continuation_block(block);
        let r = ctx.fresh_reg();
        lower_expr(value, r, ctx, block);
        block = ctx.continuation_block(block);
        crate::emit_container_indexed_integer_narrow(object, value, r, ctx, block);
        ctx.emit_value_struct_copy_for_expr(value, block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ArraySet,
                span: None,
            },
        );
    }
    emit_store_local(recv_slot, ctx, block);

    for i in (0..steps.len()).rev() {
        let parent_slot = slots[i];
        let child_slot = slots[i + 1];
        let parent_expr = if i == 0 {
            root.clone()
        } else {
            steps[i - 1].1.clone()
        };
        emit_load_local(parent_slot, ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        emit_step_set(&parent_expr, &steps[i].0, child_slot, ctx, block);
        emit_store_local(parent_slot, ctx, block);
    }

    emit_load_local(root_slot, ctx, block);
    emit_store_root(&root, ctx, block);
    true
}

/// Nested / indexed / force-unwrapped collection mutations uniquify the place,
/// mutate the collection, then write every field back to the outer binding.
pub(crate) fn try_lower_nested_place_collection_mutate(
    type_base: &str,
    object: &Expr,
    method: &SmolStr,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    let method_ok = match type_base {
        "Array" => matches!(method.as_str(), "append" | "popLast" | "remove"),
        "Set" => matches!(method.as_str(), "insert" | "remove"),
        "Dictionary" => method.as_str() == "remove",
        _ => false,
    };
    if !method_ok {
        return false;
    }
    let collection_ok = match type_base {
        "Array" => expr_is_array_like(object, ctx),
        "Set" => expr_is_set_like(object, ctx),
        "Dictionary" => expr_is_dict_like(object, ctx),
        _ => false,
    };
    if !collection_ok {
        return false;
    }
    let Some((root, steps)) = collect_place(object, ctx) else {
        return false;
    };
    if steps.is_empty() {
        return false;
    }

    let mut slots = Vec::with_capacity(steps.len() + 1);
    emit_load_root(&root, ctx, block);
    let root_is_self = matches!(&root, Expr::Ident { name, .. } if name.as_str() == "self");
    if !root_is_self {
        emit_copy_value_struct(&root, ctx, block);
    }
    uniquify_collection_on_stack(&root, ctx, block);
    let root_slot = ctx.alloc_local(&SmolStr::new("__syx_ncm_root"));
    emit_store_local(root_slot, ctx, block);
    slots.push(root_slot);

    let mut parent_expr = root.clone();
    let mut block = block;
    for (step, stepped) in &steps {
        emit_load_local(*slots.last().unwrap(), ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        block = emit_step_get(&parent_expr, step, ctx, block);
        emit_copy_value_struct(stepped, ctx, block);
        uniquify_collection_on_stack(stepped, ctx, block);
        let slot = alloc_unique_local(ctx, "__syx_ncm_step");
        emit_store_local(slot, ctx, block);
        slots.push(slot);
        parent_expr = stepped.clone();
    }

    let recv_slot = *slots.last().unwrap();
    emit_load_local(recv_slot, ctx, block);
    if matches!(method.as_str(), "popLast" | "remove" | "insert") {
        let uniq = ctx.fresh_reg();
        ctx.emit(
            block,
            MirInstr {
                dest: Some(uniq),
                op: MirOp::CallHost(host_fn_index(HostFnId::HeapSlotUniquify)),
                span: None,
            },
        );
        emit_store_local(recv_slot, ctx, block);
        emit_load_local(recv_slot, ctx, block);
    }
    for arg in args {
        let r = ctx.fresh_reg();
        lower_expr(&arg.value, r, ctx, block);
        block = ctx.continuation_block(block);
        if matches!(method.as_str(), "append" | "insert") {
            crate::emit_container_indexed_integer_narrow(object, &arg.value, r, ctx, block);
            ctx.emit_value_struct_copy_for_expr(&arg.value, block);
        }
    }
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: collection_method_mir_op(type_base, method.as_str(), ctx),
            span: None,
        },
    );
    if method.as_str() == "append" {
        emit_store_local(recv_slot, ctx, block);
    }

    for i in (0..steps.len()).rev() {
        let parent_slot = slots[i];
        let child_slot = slots[i + 1];
        let parent_expr = if i == 0 {
            root.clone()
        } else {
            steps[i - 1].1.clone()
        };
        emit_load_local(parent_slot, ctx, block);
        if parent_needs_unwrap(&parent_expr, ctx) {
            ctx.emit_unwrap_syx_ref(block);
        }
        emit_step_set(&parent_expr, &steps[i].0, child_slot, ctx, block);
        emit_store_local(parent_slot, ctx, block);
    }

    emit_load_local(root_slot, ctx, block);
    emit_store_root(&root, ctx, block);
    true
}
