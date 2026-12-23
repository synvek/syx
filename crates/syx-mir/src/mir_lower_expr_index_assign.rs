//! SYX MIR `Expr::IndexAssign` lowering.
//! Extracted in S2-I177 (zero semantics; crate-private).

use crate::expr_is_dict_like;
use crate::infer_object_type_name;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::type_name_dispatch_base;
use smol_str::SmolStr;
use syx_ast::Expr;

fn type_is_dict(ty: &SmolStr) -> bool {
    let base = type_name_dispatch_base(ty);
    let s = ty.as_str();
    s == "Object"
        || s == "Dictionary"
        || s.starts_with("Dictionary<")
        || base.as_str() == "Dictionary"
        || base.as_str() == "Object"
}

fn emit_dict_index_set(index: &Expr, value: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    emit_dict_index_set_for(None, index, value, ctx, block)
}

fn emit_dict_index_set_for(
    object: Option<&Expr>,
    index: &Expr,
    value: &Expr,
    ctx: &mut LowerCtx,
    block: u32,
) -> u32 {
    // ObjectSet stack: obj, val, key.
    let r = ctx.fresh_reg();
    lower_expr(value, r, ctx, block);
    let block = ctx.continuation_block(block);
    if let Some(object) = object {
        crate::emit_container_indexed_integer_narrow(object, value, r, ctx, block);
    }
    ctx.emit_value_struct_copy_for_expr(value, block);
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
    block
}

fn emit_array_index_set(index: &Expr, value: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    emit_array_index_set_for(None, index, value, ctx, block)
}

fn emit_array_index_set_for(
    object: Option<&Expr>,
    index: &Expr,
    value: &Expr,
    ctx: &mut LowerCtx,
    block: u32,
) -> u32 {
    // ArraySet stack: arr, idx, val.
    lower_expr(index, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    let r = ctx.fresh_reg();
    lower_expr(value, r, ctx, block);
    let block = ctx.continuation_block(block);
    if let Some(object) = object {
        crate::emit_container_indexed_integer_narrow(object, value, r, ctx, block);
    }
    ctx.emit_value_struct_copy_for_expr(value, block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ArraySet,
            span: None,
        },
    );
    block
}

/// Write stack-top updated collection back into `target` (Ident / Member / Index).
fn writeback_updated_collection(target: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    match target {
        Expr::Ident { name: recv, .. } => {
            if let Some(&slot) = ctx.locals.get(recv) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(slot),
                        span: None,
                    },
                );
                block
            } else if let Some(slot) = ctx.global_slot(recv) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreGlobal(slot),
                        span: None,
                    },
                );
                block
            } else if ctx.is_enclosing_stored_field(recv) {
                let _ = ctx.lower_enclosing_field_store(recv, block);
                block
            } else {
                block
            }
        }
        Expr::Member {
            object: base,
            name: field,
            ..
        } => {
            let updated = ctx.alloc_local(&SmolStr::new(format!("__syx_wb_{field}")));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(updated),
                    span: None,
                },
            );
            lower_expr(base, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(updated),
                    span: None,
                },
            );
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
            let block = ctx.continuation_block(block);
            if let Expr::Ident { name: recv, .. } = base.as_ref() {
                if let Some(&slot) = ctx.locals.get(recv) {
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreLocal(slot),
                            span: None,
                        },
                    );
                }
            }
            block
        }
        Expr::Index {
            object: outer,
            index: outer_idx,
            ..
        } => {
            // `a[i][j][k] = v`: updated inner collection must be stored at outer[i].
            let updated = ctx.alloc_local(&SmolStr::new("__syx_wb_idx"));
            let oi = ctx.alloc_local(&SmolStr::new("__syx_wb_oi"));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(updated),
                    span: None,
                },
            );
            lower_expr(outer_idx, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(oi),
                    span: None,
                },
            );
            lower_expr(outer, ctx.fresh_reg(), ctx, block);
            let outer_is_dict = expr_is_dict_like(outer, ctx)
                || infer_object_type_name(outer, ctx)
                    .as_ref()
                    .is_some_and(type_is_dict);
            if outer_is_dict {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(updated),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(oi),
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
            } else {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(oi),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(updated),
                        span: None,
                    },
                );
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
            writeback_updated_collection(outer, ctx, block)
        }
        _ => block,
    }
}

/// `container[i][j] = v`: mutate the temporary element, then write it back.
fn lower_nested_index_assign(
    outer: &Expr,
    outer_idx: &Expr,
    inner_idx: &Expr,
    value: &Expr,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let outer_tmp = ctx.alloc_local(&SmolStr::new("__syx_nest_outer"));
    let oi_tmp = ctx.alloc_local(&SmolStr::new("__syx_nest_oi"));
    let elem_tmp = ctx.alloc_local(&SmolStr::new("__syx_nest_elem"));

    lower_expr(outer, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(outer_tmp),
            span: None,
        },
    );
    lower_expr(outer_idx, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(oi_tmp),
            span: None,
        },
    );

    let outer_is_dict = expr_is_dict_like(outer, ctx)
        || infer_object_type_name(outer, ctx)
            .as_ref()
            .is_some_and(type_is_dict);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(outer_tmp),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(oi_tmp),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: if outer_is_dict {
                MirOp::ObjectGet
            } else {
                MirOp::ArrayGet
            },
            span: None,
        },
    );

    // Dummy-span Index misses the type table, so classify from the outer
    // container element type, then from a String-like inner index.
    let elem_is_dict = crate::nested_index_elem_is_dict(outer, inner_idx, ctx)
        || infer_object_type_name(outer, ctx)
            .as_ref()
            .and_then(crate::container_indexed_value_type)
            .as_ref()
            .is_some_and(type_is_dict);

    let block = if elem_is_dict {
        emit_dict_index_set(inner_idx, value, ctx, block)
    } else {
        emit_array_index_set(inner_idx, value, ctx, block)
    };

    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(elem_tmp),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(outer_tmp),
            span: None,
        },
    );
    if outer_is_dict {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(elem_tmp),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(oi_tmp),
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
    } else {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(oi_tmp),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(elem_tmp),
                span: None,
            },
        );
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
    let _ = writeback_updated_collection(outer, ctx, block);
}

pub(crate) fn lower_expr_index_assign(
    object: &Box<Expr>,
    index: &Box<Expr>,
    value: &Box<Expr>,
    _dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // `p[keyPath: \T.prop] = v` / bound KeyPath: setter or ObjectSet + write-back.
    // Without this branch IndexAssign falls through to ArraySet, which is a
    // silent no-op for non-Array receivers (struct/class).
    if let Some(kp) = crate::mir_lower_expr_keypath::keypath_subscript_expr(index) {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        let value_reg = ctx.fresh_reg();
        lower_expr(value, value_reg, ctx, block);
        let block = ctx.continuation_block(block);
        if let Expr::KeyPath {
            root_type,
            property,
            ..
        } = kp
        {
            if let Some(to_ty) = ctx
                .module
                .class_field_types
                .get(root_type)
                .and_then(|fields| fields.get(property))
                .cloned()
            {
                crate::emit_store_integer_narrow(value, to_ty.as_str(), value_reg, ctx, block);
            }
        }
        if let Expr::KeyPath {
            root_type,
            property,
            ..
        } = kp
        {
            if crate::mir_lower_expr_keypath::try_emit_literal_computed_keypath_set(
                root_type,
                property,
                ctx.fresh_reg(),
                ctx,
                block,
            ) {
                // Setter mutates the receiver in place. Write-back would
                // StoreLocal the setter return and clobber the instance.
                return;
            }
        }
        // Bound / stored: KeyPathSet tries a runtime setter, else ObjectSet.
        let block = crate::mir_lower_expr_keypath::emit_keypath_root_name(kp, ctx, block);
        let block = ctx.continuation_block(block);
        let block = crate::mir_lower_expr_keypath::emit_keypath_property_name(kp, ctx, block);
        let block = ctx.continuation_block(block);
        let set_dest = ctx.fresh_reg();
        ctx.emit(
            block,
            MirInstr {
                dest: Some(set_dest),
                op: MirOp::CallHost(syx_stdlib::host_fn_index(syx_stdlib::HostFnId::KeyPathSet)),
                span: None,
            },
        );
        let block = ctx.continuation_block(block);
        let _ = writeback_updated_collection(object, ctx, block);
        return;
    }
    if let Expr::Index {
        object: outer,
        index: outer_idx,
        ..
    } = object.as_ref()
    {
        lower_nested_index_assign(outer, outer_idx, index, value, ctx, block);
        return;
    }
    if crate::mir_lower_expr_member_assign::try_lower_nested_place_index_assign(
        object, index, value, ctx, block,
    ) {
        return;
    }
    if let Expr::Member {
        object: base,
        name: field,
        ..
    } = object.as_ref()
    {
        if let Expr::Ident { name: recv, .. } = base.as_ref() {
            if ctx.locals.contains_key(recv) {
                let field_is_dict = infer_object_type_name(object, ctx)
                    .as_ref()
                    .is_some_and(type_is_dict)
                    || expr_is_dict_like(object, ctx);
                lower_expr(base, ctx.fresh_reg(), ctx, block);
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
                let block = if field_is_dict {
                    emit_dict_index_set_for(Some(object), index, value, ctx, block)
                } else {
                    lower_expr(index, ctx.fresh_reg(), ctx, block);
                    let block = ctx.continuation_block(block);
                    let r = ctx.fresh_reg();
                    lower_expr(value, r, ctx, block);
                    let block = ctx.continuation_block(block);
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
                    block
                };
                let updated = ctx.alloc_local(&SmolStr::new(format!("__syx_idx_{field}")));
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(updated),
                        span: None,
                    },
                );
                lower_expr(base, ctx.fresh_reg(), ctx, block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(updated),
                        span: None,
                    },
                );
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
                let block = ctx.continuation_block(block);
                if let Some(&slot) = ctx.locals.get(recv) {
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreLocal(slot),
                            span: None,
                        },
                    );
                }
                return;
            }
        }
    }
    if let Expr::Ident { name: recv, .. } = object.as_ref() {
        if let Some(type_name) = ctx.binding_type(recv) {
            let base = type_name_dispatch_base(&type_name);
            let index_arity = match index.as_ref() {
                Expr::Tuple { elements, .. } => elements.len().max(1),
                _ => 1,
            };
            if let Some(method) = crate::mir_module_index::resolve_subscript_set_method(
                &ctx.module,
                &base,
                index_arity,
            ) {
                let ext_name = SmolStr::new(format!("{base}_{method}"));
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                if let Expr::Tuple { elements, .. } = index.as_ref() {
                    for (_, el) in elements {
                        lower_expr(el, ctx.fresh_reg(), ctx, block);
                    }
                } else {
                    lower_expr(index, ctx.fresh_reg(), ctx, block);
                }
                lower_expr(value, ctx.fresh_reg(), ctx, block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::Call(ext_name),
                        span: None,
                    },
                );
                if let Some(&slot) = ctx.locals.get(recv) {
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreLocal(slot),
                            span: None,
                        },
                    );
                } else if let Some(slot) = ctx.global_slot(recv) {
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreGlobal(slot),
                            span: None,
                        },
                    );
                }
                return;
            }
        }
    }
    let use_object_set = expr_is_dict_like(object, ctx);
    let block = if use_object_set {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        emit_dict_index_set_for(Some(object), index, value, ctx, block)
    } else {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        let r = ctx.fresh_reg();
        lower_expr(value, r, ctx, block);
        let block = ctx.continuation_block(block);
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
        block
    };
    if let Expr::Ident { name: recv, .. } = object.as_ref() {
        if let Some(&slot) = ctx.locals.get(recv) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        } else if let Some(slot) = ctx.global_slot(recv) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreGlobal(slot),
                    span: None,
                },
            );
        } else if ctx.is_enclosing_stored_field(recv) {
            // G7: implicit `cache[k] = v` writes the updated dict back to `self.cache`.
            let _ = ctx.lower_enclosing_field_store(recv, block);
        }
    }
}
