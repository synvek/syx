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
    // ObjectSet stack: obj, val, key.
    lower_expr(value, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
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

pub(crate) fn lower_expr_index_assign(
    object: &Box<Expr>,
    index: &Box<Expr>,
    value: &Box<Expr>,
    _dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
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
                    emit_dict_index_set(index, value, ctx, block)
                } else {
                    lower_expr(index, ctx.fresh_reg(), ctx, block);
                    let block = ctx.continuation_block(block);
                    lower_expr(value, ctx.fresh_reg(), ctx, block);
                    let block = ctx.continuation_block(block);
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
        if let Some(type_name) = ctx.local_types.get(recv) {
            let base = type_name_dispatch_base(type_name);
            let index_arity = match index.as_ref() {
                Expr::Tuple { elements, .. } => elements.len().max(1),
                _ => 1,
            };
            if let Some(method) =
                crate::mir_module_index::resolve_subscript_set_method(&ctx.module, &base, index_arity)
            {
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
                }
                return;
            }
        }
    }
    let use_object_set = expr_is_dict_like(object, ctx);
    let block = if use_object_set {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        emit_dict_index_set(index, value, ctx, block)
    } else {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(value, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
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
