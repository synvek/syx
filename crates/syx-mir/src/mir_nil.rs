//! Legal nil emission for MIR lowering.
//!
//! These are the only nil values lowering still produces:
//! - the `nil` literal
//! - bare `return` and `main` falling off the end
//! - `var x` with no initializer
//! - `if let` / `guard let` nil tests
//! - optional chain / `try?` / `opt.map` on nil
//! - void call expressions (`print`, `hash(into:)`)
//! - a missing field default, which is the language nil
//! - a protocol requirement stub with no default body
//! - a host conversion that is unavailable in this build
//! - a macro invoke, which expands before lowering and has no runtime value here

use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};

pub(crate) fn nil_instr(dest: Option<u32>) -> MirInstr {
    MirInstr {
        dest,
        op: MirOp::ConstNil,
        span: None,
    }
}

pub(crate) fn emit_nil(ctx: &mut LowerCtx, block: u32, dest: Option<u32>) {
    ctx.emit(block, nil_instr(dest));
}
