//! SYX MIR expression lower dispatch shell.
//! Extracted in S2-I213 (zero semantics; crate-private).

use crate::mir_lower_ctx::LowerCtx;
use crate::mir_lower_expr_array::lower_expr_array;
use crate::mir_lower_expr_assign::lower_expr_assign;
use crate::mir_lower_expr_await::lower_expr_await;
use crate::mir_lower_expr_binary::lower_expr_binary;
use crate::mir_lower_expr_borrow::lower_expr_borrow;
use crate::mir_lower_expr_call::lower_expr_call;
use crate::mir_lower_expr_cast::lower_expr_cast;
use crate::mir_lower_expr_closure::lower_expr_closure;
use crate::mir_lower_expr_compound_assign::lower_expr_compound_assign;
use crate::mir_lower_expr_group::lower_expr_group;
use crate::mir_lower_expr_ident::lower_expr_ident;
use crate::mir_lower_expr_index::lower_expr_index;
use crate::mir_lower_expr_index_assign::lower_expr_index_assign;
use crate::mir_lower_expr_is::lower_expr_is;
use crate::mir_lower_expr_keypath::lower_expr_keypath;
use crate::mir_lower_expr_literal::lower_expr_literal;
use crate::mir_lower_expr_macro_invoke::lower_expr_macro_invoke;
use crate::mir_lower_expr_member::lower_expr_member;
use crate::mir_lower_expr_member_assign::lower_expr_member_assign;
use crate::mir_lower_expr_optional_cast::lower_expr_optional_cast;
use crate::mir_lower_expr_range::{
    lower_expr_closed_range, lower_expr_half_open_range, lower_expr_range_dyn,
};
use crate::mir_lower_expr_super::lower_expr_super;
use crate::mir_lower_expr_task_block::lower_expr_task_block;
use crate::mir_lower_expr_ternary::lower_expr_ternary;
use crate::mir_lower_expr_tuple::lower_expr_tuple;
use crate::mir_lower_expr_type_self::lower_expr_type_self;
use crate::mir_lower_expr_unary::lower_expr_unary;
use crate::mir_types::{MirInstr, MirOp};
use syx_ast::Expr;

pub(crate) fn lower_expr(expr: &Expr, dest: u32, ctx: &mut LowerCtx, block: u32) {
    match expr {
        Expr::Literal { .. } => lower_expr_literal(expr, dest, ctx, block),
        Expr::Ident { name, .. } => {
            lower_expr_ident(name, dest, ctx, block);
        }
        Expr::Ternary {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            lower_expr_ternary(condition, then_branch, else_branch, dest, ctx, block);
        }
        Expr::Binary {
            left, op, right, ..
        } => {
            lower_expr_binary(left, op, right, dest, ctx, block);
        }
        Expr::Unary { op, expr, .. } => {
            lower_expr_unary(op, expr, dest, ctx, block);
        }
        Expr::Call {
            callee, args, span, ..
        } => {
            lower_expr_call(callee, args, *span, dest, ctx, block);
        }
        Expr::Array { elements, .. } => {
            lower_expr_array(elements, dest, ctx, block);
        }
        Expr::Tuple { elements, .. } => {
            lower_expr_tuple(elements, dest, ctx, block);
        }
        Expr::Index { object, index, .. } => {
            lower_expr_index(object, index, dest, ctx, block);
        }
        Expr::Member { object, name, .. } => {
            lower_expr_member(object, name, dest, ctx, block);
        }
        Expr::Await { expr, .. } => {
            lower_expr_await(expr, dest, ctx, block);
        }
        Expr::Closure { params, body, .. } => {
            lower_expr_closure(params, body, dest, ctx, block);
        }
        Expr::TaskBlock { body, detached, .. } => {
            lower_expr_task_block(body, *detached, dest, ctx, block);
        }
        Expr::Assign { name, value, .. } => {
            lower_expr_assign(name, value, dest, ctx, block);
        }
        Expr::CompoundAssign {
            name,
            op,
            value,
            span,
        } => {
            lower_expr_compound_assign(name, op, value, span, dest, ctx, block);
        }
        Expr::Group { expr, .. } => lower_expr_group(expr, dest, ctx, block),
        Expr::Borrow { expr, .. } => lower_expr_borrow(expr, dest, ctx, block),
        Expr::KeyPath {
            root_type,
            property,
            optional,
            ..
        } => lower_expr_keypath(root_type, property, *optional, dest, ctx, block),
        Expr::MacroInvoke { args, .. } => {
            lower_expr_macro_invoke(args, dest, ctx, block);
        }
        Expr::OptionalCast { expr, target, .. } => {
            lower_expr_optional_cast(expr, target, dest, ctx, block);
        }
        Expr::Is { expr, target, .. } => {
            lower_expr_is(expr, target, dest, ctx, block);
        }
        Expr::Cast { expr, target, .. } => {
            lower_expr_cast(expr, target, dest, ctx, block);
        }
        Expr::TypeSelf { type_name, .. } => {
            lower_expr_type_self(type_name, dest, ctx, block);
        }
        Expr::MemberAssign {
            object,
            name,
            value,
            ..
        } => {
            lower_expr_member_assign(object, name, value, dest, ctx, block);
        }
        Expr::IndexAssign {
            object,
            index,
            value,
            ..
        } => {
            lower_expr_index_assign(object, index, value, dest, ctx, block);
        }
        Expr::HalfOpenRange { start, end, .. } => {
            lower_expr_half_open_range(*start, *end, dest, ctx, block);
        }
        Expr::ClosedRange { start, end, .. } => {
            lower_expr_closed_range(*start, *end, dest, ctx, block);
        }
        Expr::RangeDyn {
            start,
            end,
            inclusive,
            ..
        } => {
            lower_expr_range_dyn(start, end, *inclusive, dest, ctx, block);
        }
        Expr::Super { .. } => {
            lower_expr_super(dest, ctx, block);
        }
        // P0a/D1: force-unwrap — nil → R007 via Throw (align legacy codegen).
        Expr::ForceUnwrap { expr: inner, .. } => {
            lower_expr(inner, dest, ctx, block);
            let cur = ctx.active_block;
            let trap = ctx.fresh_block();
            let end = ctx.fresh_block();
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfNil(trap),
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(end),
                    span: None,
                },
            );
            ctx.link(cur, trap);
            ctx.link(cur, end);
            // JumpIfNil already popped nil; Throw needs a payload → R007.
            ctx.emit(
                trap,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(
                        "Unexpectedly found nil while unwrapping an Optional value".into(),
                    ),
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
        }
        // P0a/D2: optional chain `obj?.name` — nil object → nil; else member
        // on the restored receiver (hosted `.count`, else FieldGet). Always
        // FieldGet broke `String?.count` into a silent wrong nil. Do not
        // Pop+re-lower (breaks deep `a?.b?.c` CFG / MIR023).
        // JumpIfNil restores the receiver on the non-nil path (same as `??`).
        // Both joins leave one value so JIT spill/reload does not pad a 0.
        Expr::OptionalChain { object, name, .. } => {
            lower_expr(object, dest, ctx, block);
            let cur = ctx.active_block;
            let nil_block = ctx.fresh_block();
            let end = ctx.fresh_block();
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfNil(nil_block),
                    span: None,
                },
            );
            // Non-nil: receiver is on the stack. Hosted members consume it;
            // otherwise FieldGet.
            let peeled = crate::infer_object_type_name(object, ctx)
                .map(|t| crate::type_name_dispatch_base(&t));
            let hosted = if peeled.as_ref().is_some_and(|t| t.as_str() == "String")
                || (peeled.is_none() && crate::expr_is_string_like(object, ctx))
            {
                syx_stdlib::lookup_string_method(name).map(|m| ("String", m))
            } else if peeled.as_ref().is_some_and(|t| {
                t.as_str() == "Array" || t.as_str().starts_with("Array<")
            }) || (peeled.is_none() && crate::expr_is_array_like(object, ctx))
            {
                syx_stdlib::lookup_array_method(name).map(|m| ("Array", m))
            } else {
                None
            };
            if let Some((surface, method)) = hosted {
                ctx.emit(
                    cur,
                    MirInstr {
                        dest: Some(dest),
                        op: crate::method_id_mir_op(method, surface, name.as_str(), ctx),
                        span: None,
                    },
                );
            } else {
                ctx.emit(
                    cur,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr(name.to_string()),
                        span: None,
                    },
                );
                ctx.emit(
                    cur,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::FieldGet,
                        span: None,
                    },
                );
            }
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(end),
                    span: None,
                },
            );
            ctx.link(cur, nil_block);
            ctx.link(cur, end);
            crate::mir_nil::emit_nil(ctx, nil_block, Some(dest));
            ctx.emit(
                nil_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(end),
                    span: None,
                },
            );
            ctx.link(nil_block, end);
            ctx.active_block = end;
        }
        // Patterns are not expression values; frontend must not reach here.
        Expr::TuplePattern { .. } | Expr::VariantPattern { .. } => {
            unreachable!("MIR lower_expr: pattern expr must not appear in value position");
        }
    }
}
