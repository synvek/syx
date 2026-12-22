//! SYX MIR `Expr::Index` lowering.
//! Extracted in S2-I181 (zero semantics; crate-private).

use crate::expr_is_dict_like;
use crate::expr_is_string_like;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::type_name_dispatch_base;
use smol_str::SmolStr;
use syx_ast::Expr;
use syx_stdlib::{host_fn_index, HostFnId};

pub(crate) fn lower_expr_index(
    object: &Box<Expr>,
    index: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // `p[keyPath: kp]` read: reuse KeyPathGet apply (not ArrayGet).
    if let Some(kp) = crate::mir_lower_expr_keypath::keypath_subscript_expr(index) {
        if let Expr::KeyPath {
            root_type,
            property,
            optional,
            ..
        } = kp
        {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            let block = ctx.continuation_block(block);
            if !*optional
                && crate::mir_lower_expr_keypath::try_emit_literal_computed_keypath_get(
                    root_type, property, dest, ctx, block,
                )
            {
                return;
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(root_type.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(property.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstBool(*optional),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::CallHost(host_fn_index(HostFnId::KeyPathGet)),
                    span: None,
                },
            );
            ctx.active_block = block;
            return;
        }
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(kp, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        crate::mir_lower_expr_keypath::emit_keypath_apply(ctx, block, dest);
        return;
    }
    if expr_is_string_like(object, ctx) {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(host_fn_index(HostFnId::StringCharAt)),
                span: None,
            },
        );
        ctx.active_block = block;
        return;
    }
    if expr_is_dict_like(object, ctx) {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        lower_expr(index, ctx.fresh_reg(), ctx, block);
        let block = ctx.continuation_block(block);
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                // Legal: dictionary index uses a runtime key, not a known field name.
                op: MirOp::ObjectGet,
                span: None,
            },
        );
        ctx.active_block = block;
        return;
    }
    if let Expr::Ident { name: recv, .. } = object.as_ref() {
        if let Some(type_name) = ctx.local_types.get(recv) {
            let base = type_name_dispatch_base(type_name);
            let index_arity = match index.as_ref() {
                Expr::Tuple { elements, .. } => elements.len().max(1),
                _ => 1,
            };
            if let Some(method) = crate::mir_module_index::resolve_subscript_get_method(
                &ctx.module,
                &base,
                index_arity,
            ) {
                let ext_name = SmolStr::new(format!("{base}_{method}"));
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                let block = ctx.continuation_block(block);
                // S1-I9: `m[a, b]` → Tuple indices lowered as separate args.
                if let Expr::Tuple { elements, .. } = index.as_ref() {
                    for (_, el) in elements {
                        lower_expr(el, ctx.fresh_reg(), ctx, block);
                    }
                } else {
                    lower_expr(index, ctx.fresh_reg(), ctx, block);
                }
                let block = ctx.continuation_block(block);
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(ext_name),
                        span: None,
                    },
                );
                ctx.active_block = block;
                return;
            }
        }
    }
    lower_expr(object, dest, ctx, block);
    let block = ctx.continuation_block(block);
    let idx = ctx.fresh_reg();
    lower_expr(index, idx, ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::ArrayGet,
            span: None,
        },
    );
    ctx.active_block = block;
}
