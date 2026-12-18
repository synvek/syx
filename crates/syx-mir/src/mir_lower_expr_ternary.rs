//! SYX MIR `Expr::Ternary` lowering.
//! Extracted in S2-I184 (zero semantics; crate-private).

use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use syx_ast::Expr;

pub(crate) fn lower_expr_ternary(
    condition: &Box<Expr>,
    then_branch: &Box<Expr>,
    else_branch: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // Emit branches from the live block after condition (nested `?:` / `&&`
    // may split blocks). Always JumpIfFalse + Jump(then).
    lower_expr(condition, dest, ctx, block);
    let cond_block = ctx.active_block;
    let then_block = ctx.fresh_block();
    let else_block = ctx.fresh_block();
    let end_block = ctx.fresh_block();
    ctx.emit(
        cond_block,
        MirInstr {
            dest: None,
            op: MirOp::JumpIfFalse(else_block),
            span: None,
        },
    );
    ctx.emit(
        cond_block,
        MirInstr {
            dest: None,
            op: MirOp::Jump(then_block),
            span: None,
        },
    );
    ctx.link(cond_block, then_block);
    ctx.link(cond_block, else_block);
    // Literals/idents emit into the `block` arg but do not set active_block —
    // force it so the merge Jump lands on the then/else arm, not cond_block.
    ctx.active_block = then_block;
    lower_expr(then_branch, dest, ctx, then_block);
    let then_end = ctx.active_block;
    ctx.emit(
        then_end,
        MirInstr {
            dest: None,
            op: MirOp::Jump(end_block),
            span: None,
        },
    );
    ctx.link(then_end, end_block);
    ctx.active_block = else_block;
    lower_expr(else_branch, dest, ctx, else_block);
    let else_end = ctx.active_block;
    ctx.emit(
        else_end,
        MirInstr {
            dest: None,
            op: MirOp::Jump(end_block),
            span: None,
        },
    );
    ctx.link(else_end, end_block);
    ctx.active_block = end_block;
}
