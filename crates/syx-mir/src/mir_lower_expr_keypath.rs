//! SYX MIR `Expr::KeyPath` lowering.
//! Materializes `\Root.prop` as a KeyPath dict so `let kp = \…; kp(recv)` can apply.

use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use smol_str::SmolStr;
use syx_ast::Expr;
use syx_stdlib::{host_fn_index, HostFnId};

/// `p[keyPath: kp]` index is a one-element labeled tuple from the parser.
pub(crate) fn keypath_subscript_expr(index: &Expr) -> Option<&Expr> {
    match index {
        Expr::Tuple { elements, .. } if elements.len() == 1 => {
            let (label, expr) = &elements[0];
            (label.as_deref() == Some("keyPath")).then_some(expr)
        }
        _ => None,
    }
}

/// Push the KeyPath property name string for ObjectSet / FieldGet.
/// Literal `\T.prop` → ConstStr; bound `kp` → FieldGet `"property"`.
pub(crate) fn emit_keypath_property_name(kp: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    if let Expr::KeyPath { property, .. } = kp {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(property.to_string()),
                span: None,
            },
        );
        return block;
    }
    lower_expr(kp, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("property".to_string()),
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

pub(crate) fn is_keypath_type_name(name: &str) -> bool {
    name == "KeyPath" || name.starts_with("KeyPath<")
}

/// Build a KeyPath value: `{ __type: KeyPath, root, property, optional }`.
pub(crate) fn lower_expr_keypath(
    root_type: &SmolStr,
    property: &SmolStr,
    optional: bool,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // DictBuild expects (value, key) pairs.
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
            op: MirOp::ConstStr("root".to_string()),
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
            op: MirOp::ConstStr("property".to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstBool(optional),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("optional".to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("KeyPath".to_string()),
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
            dest: Some(dest),
            op: MirOp::DictBuild(4),
            span: None,
        },
    );
    ctx.active_block = block;
}

/// Stack top is a KeyPath dict; receiver (and only the apply arg) sits below.
/// Rewrites to `KeyPathGet(recv, root, property, optional)`.
pub(crate) fn emit_keypath_apply(ctx: &mut LowerCtx, block: u32, dest: u32) {
    let kp_slot = ctx.alloc_local(&SmolStr::new(format!("__syx_kp_{}", ctx.next_reg)));
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(kp_slot),
            span: None,
        },
    );
    for field in ["root", "property", "optional"] {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(kp_slot),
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
                op: MirOp::FieldGet,
                span: None,
            },
        );
    }
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::CallHost(host_fn_index(HostFnId::KeyPathGet)),
            span: None,
        },
    );
    ctx.active_block = block;
}
