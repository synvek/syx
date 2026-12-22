//! SYX MIR `Expr::Assign` lowering.
//! Extracted in S2-I192 (zero semantics; crate-private).

use crate::emit_integer_narrow_cast_if_needed;
use crate::infer_expr_init_type;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use smol_str::SmolStr;
use syx_ast::{is_pattern_wildcard, Expr};

pub(crate) fn lower_expr_assign(
    name: &SmolStr,
    value: &Box<Expr>,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    lower_expr(value, dest, ctx, block);
    let block = ctx.continuation_block(block);
    // Discard assignment: pop the value. Never `StoreLocal`/`StoreGlobal` a `_` slot.
    if is_pattern_wildcard(name) {
        let cur = ctx.active_block;
        ctx.emit(
            cur,
            MirInstr {
                dest: None,
                op: MirOp::Pop,
                span: None,
            },
        );
        return;
    }
    if let Some(to_name) = ctx.local_types.get(name).cloned() {
        if let Some(from_name) = infer_expr_init_type(value, ctx) {
            emit_integer_narrow_cast_if_needed(
                from_name.as_str(),
                to_name.as_str(),
                dest,
                ctx,
                block,
            );
        }
    }
    if let Some(ty) = ctx.local_types.get(name).cloned() {
        let dest_is_protocol = ctx
            .module
            .protocol_names
            .contains(crate::type_name_dispatch_base(&ty).as_str());
        if dest_is_protocol {
            ctx.emit_value_struct_copy_for_expr(value, block);
        }
        ctx.emit_optional_wrap_copy_if_needed(&ty, value, block);
    }
    ctx.lower_store_binding(name, block);
}
