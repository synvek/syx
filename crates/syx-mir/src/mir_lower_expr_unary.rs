//! SYX MIR `Expr::Unary` lowering.
//! Extracted in S2-I179 (zero semantics; crate-private).

use crate::expr_simd_type;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::unary_numeric_kind;
use syx_ast::{Expr, Literal, UnaryOp};
use syx_stdlib::{float_literal_bits, from_suffix, is_float, PLATFORM_INT};

pub(crate) fn lower_expr_unary(
    op: &UnaryOp,
    expr: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if matches!(
        *op,
        UnaryOp::Try | UnaryOp::TryForce | UnaryOp::TryPropagate
    ) {
        let propagate = *op == UnaryOp::TryPropagate;
        let force = *op == UnaryOp::TryForce;
        let err_block = ctx.fresh_block();
        let after_block = ctx.fresh_block();
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::BeginTry(err_block),
                span: None,
            },
        );
        lower_expr(expr, dest, ctx, block);
        let body_end = ctx.active_block;
        ctx.emit(
            body_end,
            MirInstr {
                dest: None,
                op: MirOp::EndTry,
                span: None,
            },
        );
        ctx.emit(
            body_end,
            MirInstr {
                dest: None,
                op: MirOp::Jump(after_block),
                span: None,
            },
        );
        ctx.link(block, err_block);
        ctx.link(body_end, err_block);
        ctx.link(body_end, after_block);
        ctx.active_block = err_block;
        ctx.emit(
            err_block,
            MirInstr {
                dest: None,
                op: MirOp::Catch,
                span: None,
            },
        );
        if propagate {
            // Bare `try` rethrows into an enclosing `do`/`catch`.
            ctx.emit(
                err_block,
                MirInstr {
                    dest: None,
                    op: MirOp::ReturnErr,
                    span: None,
                },
            );
        } else if force {
            // `try!` failure is uncatchable R007, matching chapter 17.
            ctx.emit(
                err_block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(syx_ast::TRY_BANG_FAIL.into()),
                    span: None,
                },
            );
            ctx.emit(
                err_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Throw,
                    span: None,
                },
            );
        } else {
            crate::mir_nil::emit_nil(ctx, err_block, Some(dest));
            ctx.emit(
                err_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(after_block),
                    span: None,
                },
            );
            ctx.link(err_block, after_block);
        }
        ctx.active_block = after_block;
        return;
    }
    // fold `-literal` so ArrayBuild lane counts stay exact.
    if *op == UnaryOp::Neg {
        if let Expr::Literal {
            value: Literal::Integer { value, suffix },
            span: lit_span,
        } = expr.as_ref()
        {
            if suffix.as_deref() != Some("n") {
                let kind = suffix
                    .as_ref()
                    .and_then(|s| from_suffix(s))
                    .or_else(|| {
                        ctx.module
                            .contextual_numeric_kinds
                            .get(&(lit_span.start as u32))
                            .copied()
                    })
                    .unwrap_or(PLATFORM_INT);
                let resolved = syx_stdlib::resolve_alias(kind);
                let bits = if is_float(resolved) {
                    float_literal_bits(resolved, -(*value as f64))
                } else {
                    (*value as i128).wrapping_neg() as u64
                };
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::ConstNumeric {
                            kind: resolved.to_byte(),
                            bits,
                        },
                        span: None,
                    },
                );
                return;
            }
        }
    }
    lower_expr(expr, dest, ctx, block);
    let unary_kind = unary_numeric_kind(expr, ctx);
    let mir_op = if matches!(op, UnaryOp::Not) && expr_simd_type(expr, ctx).is_some() {
        MirOp::SimdNot
    } else {
        match op {
            UnaryOp::Neg => MirOp::Neg { kind: unary_kind },
            UnaryOp::Not => MirOp::Not,
            UnaryOp::BitNot => MirOp::BitNot { kind: unary_kind },
            UnaryOp::Try | UnaryOp::TryForce | UnaryOp::TryPropagate => {
                unreachable!("Try handled above")
            }
        }
    };
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: mir_op,
            span: None,
        },
    );
}
