//! SYX MIR `Expr::Closure` lowering.
//! Extracted in S2-I180 (zero semantics; crate-private).

use crate::lower_function_with_params;
use crate::mir_collect_closure_free_vars::collect_closure_free_vars_detailed;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirFunction, MirInstr, MirOp};
use smol_str::SmolStr;
use std::rc::Rc;
use syx_ast::{ClosureBody, Expr, Param, Stmt};

fn rewrite_block_trailing_value_return(stmts: &[Stmt]) -> Vec<Stmt> {
    let mut out = stmts.to_vec();
    if let Some(Stmt::Expr { expr, span }) = out.last().cloned() {
        let is_assign = matches!(
            expr,
            Expr::Assign { .. }
                | Expr::CompoundAssign { .. }
                | Expr::MemberAssign { .. }
                | Expr::IndexAssign { .. }
        );
        if !is_assign {
            out.pop();
            out.push(Stmt::Return {
                span,
                value: Some(expr),
            });
        }
    }
    out
}

pub(crate) fn lower_expr_closure(
    params: &[Param],
    body: &ClosureBody,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let closure_name = SmolStr::new(format!("__mir_closure_{}", ctx.next_closure_id()));
    let closure_stmts = match body {
        ClosureBody::Expr(e) => vec![Stmt::Return {
            span: syx_diagnostics::Span::DUMMY,
            value: Some(e.as_ref().clone()),
        }],
        // E17: trailing value Expr in a block closure is an implicit return
        // (book `{ n = n + 1; n }`); Assign/CompoundAssign stay void.
        ClosureBody::Block(stmts) => rewrite_block_trailing_value_return(stmts),
    };
    let detailed = collect_closure_free_vars_detailed(params, body, &ctx.locals);
    let free_vars = detailed.free;
    let mut_caps: Vec<SmolStr> = free_vars
        .iter()
        .filter(|n| {
            detailed.mutated.contains(*n) || ctx.local_mutable.get(*n).copied().unwrap_or(false)
        })
        .cloned()
        .collect();
    for name in &free_vars {
        // R-35: wrap when the closure assigns the free var *or* the outer binding is `var`
        // (Swift-style mutable capture by reference).
        let is_mut = detailed.mutated.contains(name)
            || ctx.local_mutable.get(name).copied().unwrap_or(false);
        if let Some(&slot) = ctx.locals.get(name) {
            if is_mut {
                // Outer frame must share the cell: wrap once, then treat as mut-ref
                // so later `captured = …` writes `__syx_ref` (not ReplaceLocal).
                if !ctx.mut_ref_params.contains(name) {
                    emit_wrap_local_mut_ref_cell(ctx, block, slot);
                    ctx.mut_ref_params.insert(name.clone());
                }
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
        } else if let Some(slot) = ctx.global_slot(name) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadGlobal(slot),
                    span: None,
                },
            );
        }
    }
    let (mir_fn, nested) = lower_function_with_params(
        &closure_name,
        params,
        &closure_stmts,
        &ctx.module,
        false,
        &ctx.imports,
        &ctx.globals,
        &free_vars,
        &mut_caps,
        Rc::clone(&ctx.closure_ids),
    )
    .unwrap_or_else(|e| {
        ctx.set_error(e.to_string());
        (
            MirFunction {
                name: closure_name.clone(),
                param_count: params.len() as u32,
                local_count: 0,
                entry: 0,
                blocks: vec![],
                instructions: vec![],
                local_names: vec![],
                local_types: vec![],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            },
            vec![],
        )
    });
    ctx.pending_closures.push(mir_fn);
    ctx.pending_closures.extend(nested);
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::MakeClosure(closure_name, free_vars.len() as u32),
            span: None,
        },
    );
}

/// Stack: (empty) → wrap locals[slot] as `{__syx_ref: old, __type: MutRefCell}` and store back.
fn emit_wrap_local_mut_ref_cell(ctx: &mut LowerCtx, block: u32, slot: u32) {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(slot),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("__syx_ref".into()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("MutRefCell".into()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("__type".into()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::DictBuild(2),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(slot),
            span: None,
        },
    );
}
