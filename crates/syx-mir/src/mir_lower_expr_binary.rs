//! SYX MIR `Expr::Binary` lowering.
//! Extracted in S2-I178 (zero semantics; crate-private).

use crate::binary_numeric_kind;
use crate::binop_operator_symbol;
use crate::expr_is_opaque_operand;
use crate::expr_is_string_like;
use crate::expr_simd_type;
use crate::literal_expr_type_name;
use crate::infer_object_type_name;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::unary_numeric_kind;
use smol_str::SmolStr;
use syx_ast::{BinOp, Expr};
use syx_stdlib::PLATFORM_INT;

pub(crate) fn lower_expr_binary(
    left: &Box<Expr>,
    op: &BinOp,
    right: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if *op == BinOp::NilCoalesce {
        // JumpIfNil pops on nil and preserves the value when non-nil —
        // no Dup/Pop pair (that left a stale stack slot on the Some path).
        // P0a/D3: continue from active_block after LHS; link both JumpIfNil and
        // fallthrough Jump targets (MIR084).
        lower_expr(left, dest, ctx, block);
        let cur = ctx.active_block;
        let right_block = ctx.fresh_block();
        let end_block = ctx.fresh_block();
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::JumpIfNil(right_block),
                span: None,
            },
        );
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(cur, right_block);
        ctx.link(cur, end_block);
        ctx.active_block = right_block;
        lower_expr(right, dest, ctx, right_block);
        let right_end = ctx.active_block;
        ctx.emit(
            right_end,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(right_end, end_block);
        ctx.active_block = end_block;
        return;
    }
    // Short-circuit `&&` / `||` (JumpIfFalse pops the condition).
    // Continue from `active_block` after LHS/RHS — nested splits must not
    // leave jumps on a stale block (MIR002).
    if *op == BinOp::And {
        lower_expr(left, dest, ctx, block);
        let cur = ctx.active_block;
        let rhs_block = ctx.fresh_block();
        let false_block = ctx.fresh_block();
        let end_block = ctx.fresh_block();
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::JumpIfFalse(false_block),
                span: None,
            },
        );
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::Jump(rhs_block),
                span: None,
            },
        );
        ctx.link(cur, false_block);
        ctx.link(cur, rhs_block);
        ctx.active_block = rhs_block;
        lower_expr(right, dest, ctx, rhs_block);
        let rhs_end = ctx.active_block;
        ctx.emit(
            rhs_end,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(rhs_end, end_block);
        ctx.emit(
            false_block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::ConstBool(false),
                span: None,
            },
        );
        ctx.emit(
            false_block,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(false_block, end_block);
        ctx.active_block = end_block;
        return;
    }
    if *op == BinOp::Or {
        lower_expr(left, dest, ctx, block);
        let cur = ctx.active_block;
        let rhs_block = ctx.fresh_block();
        let true_block = ctx.fresh_block();
        let end_block = ctx.fresh_block();
        // false → evaluate RHS; true → ConstBool(true)
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::JumpIfFalse(rhs_block),
                span: None,
            },
        );
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::Jump(true_block),
                span: None,
            },
        );
        ctx.link(cur, rhs_block);
        ctx.link(cur, true_block);
        ctx.emit(
            true_block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::ConstBool(true),
                span: None,
            },
        );
        ctx.emit(
            true_block,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(true_block, end_block);
        ctx.active_block = rhs_block;
        lower_expr(right, dest, ctx, rhs_block);
        let rhs_end = ctx.active_block;
        ctx.emit(
            rhs_end,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end_block),
                span: None,
            },
        );
        ctx.link(rhs_end, end_block);
        ctx.active_block = end_block;
        return;
    }
    // P0a: sync active_block to the intended emit block (while/if pass header ids
    // while active may still be the pre-jump block). LHS may then split CFG
    // (`!` / `?.` / nested `??`); continue from active_block after each side.
    ctx.active_block = block;
    lower_expr(left, dest, ctx, block);
    let after_left = ctx.active_block;
    lower_expr(right, dest + 1, ctx, after_left);
    let cur = ctx.active_block;
    let opaque_eq = expr_is_opaque_operand(left, ctx) || expr_is_opaque_operand(right, ctx);
    let left_ty = infer_object_type_name(left, ctx).unwrap_or_else(|| literal_expr_type_name(left));
    if let Some(op_sym) = binop_operator_symbol(*op) {
        let ty_smol = left_ty.clone();
        // Enum namespaces (e.g. SyxHost) may appear in `imported_class_types` →
        // `class_types`, but they are not class value types with operator shells.
        if (ctx.module.class_types.contains_key(&ty_smol)
            || ctx.module.dataclass_names.contains(&ty_smol))
            && !ctx.module.enum_classes.contains(&ty_smol)
            && !syx_stdlib::is_builtin_type(ty_smol.as_str())
            // Character is a class in the prelude but S044 forbids operator
            // overloads; `s[0] == "s"` must ValueEq, not Call `Character_==`.
            && !syx_stdlib::is_text_builtin_type(ty_smol.as_str())
            && ty_smol.as_str() != "Unknown"
        {
            let fn_name = SmolStr::new(format!("{left_ty}_{op_sym}"));
            ctx.emit(
                cur,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::Call(fn_name),
                    span: None,
                },
            );
            ctx.active_block = cur;
            return;
        }
    }
    if let (Some((la, ea)), Some((lb, eb))) = (
        expr_simd_type(left, ctx),
        expr_simd_type(right, ctx),
    ) {
        if la == lb && ea == eb {
            let mir_op = match op {
                BinOp::Add => MirOp::SimdAdd,
                BinOp::Sub => MirOp::SimdSub,
                BinOp::Mul => MirOp::SimdMul,
                BinOp::Div => MirOp::SimdDiv,
                BinOp::Mod => MirOp::SimdRem,
                BinOp::Eq => MirOp::SimdEq,
                BinOp::NotEq => MirOp::SimdNe,
                BinOp::Lt => MirOp::SimdLt,
                BinOp::LtEq => MirOp::SimdLe,
                BinOp::Gt => MirOp::SimdGt,
                BinOp::GtEq => MirOp::SimdGe,
                BinOp::And => MirOp::SimdAnd,
                BinOp::Or => MirOp::SimdOr,
                // No BinOp::Xor — SIMD xor is HostFn→SimdXor; never fall through to Add.
                _ => MirOp::Add {
                    kind: PLATFORM_INT.to_byte(),
                },
            };
            ctx.emit(
                cur,
                MirInstr {
                    dest: Some(dest),
                    op: mir_op,
                    span: None,
                },
            );
            ctx.active_block = cur;
            return;
        }
    }
    // R-44: shifts keep the left operand width (Swift/C); RHS is only the count —
    // do not widen Int8 << Int → platform Int (that prints 128 instead of -128).
    let arith_kind = if matches!(op, BinOp::Shl | BinOp::Shr) {
        unary_numeric_kind(left, ctx)
    } else {
        binary_numeric_kind(left, right, ctx)
    };
    let mir_op = match op {
        BinOp::Add if expr_is_string_like(left, ctx) || expr_is_string_like(right, ctx) => {
            MirOp::ConcatStr
        }
        BinOp::Add => MirOp::Add { kind: arith_kind },
        BinOp::Sub => MirOp::Sub { kind: arith_kind },
        BinOp::Mul => MirOp::Mul { kind: arith_kind },
        BinOp::Div => MirOp::Div { kind: arith_kind },
        BinOp::Eq if opaque_eq => MirOp::OpaqueValueEq,
        BinOp::Eq => MirOp::ValueEq,
        BinOp::NotEq if opaque_eq => MirOp::ValueNe,
        BinOp::NotEq => MirOp::ValueNe,
        BinOp::IdenticalEq => MirOp::RefEq,
        BinOp::IdenticalNe => MirOp::RefNe,
        BinOp::Lt => MirOp::Lt { kind: arith_kind },
        BinOp::LtEq => MirOp::Le { kind: arith_kind },
        BinOp::Gt => MirOp::Gt { kind: arith_kind },
        BinOp::GtEq => MirOp::Ge { kind: arith_kind },
        BinOp::And => MirOp::And,
        BinOp::Or => MirOp::Or,
        BinOp::Mod => MirOp::Mod { kind: arith_kind },
        BinOp::BitAnd => MirOp::BitAnd { kind: arith_kind },
        BinOp::BitOr => MirOp::BitOr { kind: arith_kind },
        BinOp::BitXor => MirOp::BitXor { kind: arith_kind },
        BinOp::Shl => MirOp::Shl { kind: arith_kind },
        BinOp::Shr => MirOp::Shr { kind: arith_kind },
        BinOp::NilCoalesce => unreachable!(),
    };
    ctx.emit(
        cur,
        MirInstr {
            dest: Some(dest),
            op: mir_op,
            span: None,
        },
    );
    ctx.active_block = cur;
}
