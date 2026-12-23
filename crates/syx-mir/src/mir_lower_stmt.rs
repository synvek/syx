//! SYX MIR statement lowering.
//! Extracted in S2-I203 (zero semantics; crate-private).

use crate::binop_operator_symbol;
use crate::bound_method_recv;
use crate::emit_store_integer_narrow;
use crate::extension_or_hosted_return_type;
use crate::infer_expr_init_type;
use crate::infer_for_in_elem_type;
use crate::infer_object_type_name;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_lower_switch_pattern::{bind_pattern, lower_switch_pattern_match};
use crate::mir_module_index::{canonical_nominal_type, mir_type_expr_name};
use crate::mir_types::{MirInstr, MirOp};
use crate::service_resolve_type_name;
use crate::span_type_key;
use crate::syx_host_method_return_type;
use crate::tuple_labels_for_expr;
use crate::type_name_is_set;
use smol_str::SmolStr;
use syx_ast::{Expr, Literal, Stmt};
use syx_diagnostics::Span;

/// Binding type for `if let` / `guard let` so method dispatch sees `Dog`, not unknown.
fn if_let_binding_type(pattern: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    match pattern {
        Expr::OptionalCast { target, .. } | Expr::Cast { target, .. } => mir_type_expr_name(target),
        Expr::Ident { name, .. } => {
            let ty = ctx
                .local_types
                .get(name)
                .or_else(|| ctx.module.global_types.get(name))?;
            let s = ty.as_str();
            if let Some(inner) = s
                .strip_prefix("Optional<")
                .and_then(|r| r.strip_suffix('>'))
            {
                Some(SmolStr::new(inner))
            } else if let Some(inner) = s.strip_suffix('?') {
                Some(SmolStr::new(inner))
            } else {
                Some(ty.clone())
            }
        }
        _ => infer_expr_init_type(pattern, ctx).map(|ty| {
            let s = ty.as_str();
            if let Some(inner) = s
                .strip_prefix("Optional<")
                .and_then(|r| r.strip_suffix('>'))
            {
                SmolStr::new(inner)
            } else if let Some(inner) = s.strip_suffix('?') {
                SmolStr::new(inner)
            } else {
                ty
            }
        }),
    }
}

/// `for (k, v) in dict` → one temp, then `for k in temp.keys() { let v = temp[k]; … }`.
fn lower_dict_entry_for(
    name: &SmolStr,
    value_name: &SmolStr,
    iterable: &Expr,
    body: &[Stmt],
    label: &Option<SmolStr>,
    span: Span,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let dict_tmp = SmolStr::new(format!("__de_{}", span.start));
    // Prefer init typing: a dict literal's object-name fallback is "Unknown",
    // which hides Dictionary and makes `.keys()` MIR090 under STRICT.
    // Both helpers are table-first; pick the first Dictionary/Object hit.
    let dict_ty = infer_expr_init_type(iterable, ctx)
        .into_iter()
        .chain(infer_object_type_name(iterable, ctx))
        .find(|ty| {
            let base = crate::type_name_dispatch_base(ty);
            base.as_str() == "Dictionary" || base.as_str() == "Object"
        })
        .unwrap_or_else(|| SmolStr::new("Dictionary"));
    ctx.local_types.insert(dict_tmp.clone(), dict_ty);
    let dict_ident = Expr::Ident {
        span,
        name: dict_tmp.clone(),
    };
    let keys = Expr::Call {
        span,
        callee: Box::new(Expr::Member {
            span,
            object: Box::new(dict_ident.clone()),
            name: SmolStr::new("keys"),
        }),
        args: Vec::new(),
        type_args: Vec::new(),
    };
    let value_init = Expr::Index {
        span,
        object: Box::new(dict_ident),
        index: Box::new(Expr::Ident {
            span,
            name: name.clone(),
        }),
    };
    let mut loop_body = vec![Stmt::VarDecl {
        span,
        mutable: false,
        name: value_name.clone(),
        ty: None,
        init: Some(value_init),
    }];
    loop_body.extend(body.iter().cloned());
    let seq = Stmt::Seq {
        span,
        stmts: vec![
            Stmt::VarDecl {
                span,
                mutable: false,
                name: dict_tmp,
                ty: None,
                init: Some(iterable.clone()),
            },
            Stmt::ForIn {
                span,
                name: name.clone(),
                value_name: None,
                iterable: keys,
                body: loop_body,
                is_async_iter: false,
                label: label.clone(),
            },
        ],
    };
    lower_stmt(&seq, ctx, block);
}

/// `catch E.case`: compare the thrown enum tag; mismatch jumps to `rethrow`.
fn emit_enum_case_guard(
    pattern: &Expr,
    catch_slot: u32,
    ctx: &mut LowerCtx,
    block: u32,
    rethrow: u32,
) {
    let (enum_name, case) = match pattern {
        Expr::Member { object, name, .. } => match object.as_ref() {
            Expr::Ident {
                name: enum_name, ..
            } => (Some(enum_name.clone()), name.clone()),
            _ => {
                emit_always_rethrow(ctx, block, rethrow);
                return;
            }
        },
        // `catch E.bad(let n)` stores the case on VariantPattern (enum name is the catch type).
        Expr::VariantPattern { variant, .. } => (None, variant.clone()),
        _ => {
            emit_always_rethrow(ctx, block, rethrow);
            return;
        }
    };
    let tag = if let Some(enum_name) = enum_name {
        ctx.module.enum_case_tags.get(&(enum_name, case)).copied()
    } else {
        ctx.module
            .enum_case_tags
            .iter()
            .find_map(|((_, name), tag)| if name == &case { Some(*tag) } else { None })
    };
    let Some(tag) = tag else {
        emit_always_rethrow(ctx, block, rethrow);
        return;
    };
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(catch_slot),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr("tag".into()),
            span: None,
        },
    );
    // Legitimate: enum payload tag field, not an unresolved method.
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::FieldGet,
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstI32(tag as i32),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::Eq,
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::JumpIfFalse(rethrow),
            span: None,
        },
    );
    ctx.link(block, rethrow);
}

fn emit_always_rethrow(ctx: &mut LowerCtx, block: u32, rethrow: u32) {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstBool(false),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::JumpIfFalse(rethrow),
            span: None,
        },
    );
    ctx.link(block, rethrow);
}

pub(crate) fn lower_stmt(stmt: &Stmt, ctx: &mut LowerCtx, block: u32) {
    if ctx.block_hard_terminated(block) || ctx.block_hard_terminated(ctx.active_block) {
        return;
    }
    let prev_span = ctx.current_span;
    ctx.current_span = Some(stmt_span_tuple(stmt));
    lower_stmt_inner(stmt, ctx, block);
    ctx.current_span = prev_span;
}

pub(crate) fn stmt_span_tuple(stmt: &Stmt) -> (u32, u32) {
    let span = match stmt {
        Stmt::Print { span, .. }
        | Stmt::Expr { span, .. }
        | Stmt::VarDecl { span, .. }
        | Stmt::Return { span, .. }
        | Stmt::If { span, .. }
        | Stmt::While { span, .. }
        | Stmt::ForIn { span, .. }
        | Stmt::Block { span, .. }
        | Stmt::Seq { span, .. }
        | Stmt::Break { span, .. }
        | Stmt::Continue { span, .. }
        | Stmt::Try { span, .. }
        | Stmt::Throw { span, .. }
        | Stmt::Switch { span, .. }
        | Stmt::IfCase { span, .. }
        | Stmt::IfLet { span, .. }
        | Stmt::GuardLet { span, .. }
        | Stmt::RepeatWhile { span, .. }
        | Stmt::MacroInvoke { span, .. } => *span,
    };
    (span.start, span.len)
}

pub(crate) fn lower_stmt_inner(stmt: &Stmt, ctx: &mut LowerCtx, block: u32) {
    match stmt {
        Stmt::Return { value: Some(v), .. } => {
            let dest = ctx.fresh_reg();
            if let Expr::Ident { name, .. } = v {
                ctx.skip_deinit_on_return = Some(name.clone());
            }
            let ret_ty = ctx.module.function_returns.get(&ctx.func_name).cloned();
            let expected = crate::begin_expected_store_from_name(
                ctx,
                ret_ty.as_ref().map(|s| s.as_str()),
                None,
            );
            lower_expr(v, dest, ctx, block);
            crate::end_expected_store(ctx, expected);
            // After exprs that split blocks (e.g. `??`), continue from active_block.
            let cur = ctx.active_block;
            if let Some(ret_ty) = ctx.module.function_returns.get(&ctx.func_name).cloned() {
                crate::emit_store_integer_narrow(v, ret_ty.as_str(), dest, ctx, cur);
            }
            // Stash the return value, deinit unreturned class / actor locals, then
            // restore. Params stay caller-owned; a returned Ident is skipped.
            ctx.emit_leave_function_deinits(cur);
            ctx.skip_deinit_on_return = None;
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Return,
                    span: None,
                },
            );
        }
        Stmt::Return { value: None, .. } => {
            let nil_reg = ctx.fresh_reg();
            // Legitimate: bare `return` yields nil.
            crate::mir_nil::emit_nil(ctx, block, Some(nil_reg));
            ctx.emit_scope_exit_deinits(block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Return,
                    span: None,
                },
            );
        }
        Stmt::Print { expr, .. } => {
            let dest = ctx.fresh_reg();
            lower_expr(expr, dest, ctx, block);
            let cur = ctx.active_block;
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Print,
                    span: None,
                },
            );
        }
        Stmt::Expr { expr, .. } => {
            let dest = ctx.fresh_reg();
            lower_expr(expr, dest, ctx, block);
            // P0d: CompoundAssign (`+=`) is void like Assign — no value to Pop (MIR024).
            if !matches!(
                expr,
                Expr::Assign { .. }
                    | Expr::CompoundAssign { .. }
                    | Expr::MemberAssign { .. }
                    | Expr::IndexAssign { .. }
            ) {
                let cur = ctx.active_block;
                ctx.emit(
                    cur,
                    MirInstr {
                        dest: None,
                        op: MirOp::Pop,
                        span: None,
                    },
                );
            }
        }
        Stmt::VarDecl {
            name,
            init,
            ty,
            mutable,
            ..
        } => {
            let slot = ctx.alloc_local(name);
            ctx.local_mutable.insert(name.clone(), *mutable);
            if let Some(type_expr) = ty {
                if let Some(type_name) = mir_type_expr_name(type_expr) {
                    if type_name_is_set(type_name.as_str()) {
                        ctx.prefer_set_build = true;
                    }
                    ctx.local_types.insert(
                        name.clone(),
                        canonical_nominal_type(type_name.as_str(), &ctx.module),
                    );
                }
            }
            crate::record_local_store_types(ctx, name, ty.as_ref());
            if let Some(expr) = init {
                if let Expr::Borrow {
                    expr: inner,
                    mutable: true,
                    ..
                } = expr
                {
                    if let Expr::Ident { name: target, .. } = inner.as_ref() {
                        ctx.mut_ref_aliases.insert(name.clone(), target.clone());
                        return;
                    }
                }
                let dest = ctx.fresh_reg();
                let expected = crate::begin_expected_store_from_type(ctx, ty.as_ref());
                lower_expr(expr, dest, ctx, block);
                crate::end_expected_store(ctx, expected);
                if let Expr::Literal {
                    value: Literal::String(_),
                    ..
                } = expr
                {
                    ctx.local_types.insert(name.clone(), SmolStr::new("String"));
                }
                if let Expr::Literal {
                    value: Literal::Double { suffix, .. },
                    ..
                } = expr
                {
                    let s = suffix.as_deref().unwrap_or("");
                    let ty = if s == "f32" || s == "f" {
                        "Float32"
                    } else {
                        "Float64"
                    };
                    ctx.local_types.insert(name.clone(), SmolStr::new(ty));
                }
                if let Expr::Call {
                    callee, args, span, ..
                } = expr
                {
                    // Di.resolve("T") / resolve("T"): keep concrete T. Do not let
                    // Di.resolve's declared Object return overwrite it (else
                    // `g.hello()` falls through to ObjectGet / MIR090).
                    let service_bound = if let Some(type_name) =
                        service_resolve_type_name(callee, args, ctx, Some(span_type_key(*span)))
                    {
                        ctx.local_types.insert(name.clone(), type_name);
                        true
                    } else {
                        false
                    };
                    if !service_bound {
                        if let Expr::Member {
                            object,
                            name: method,
                            span: member_span,
                            ..
                        } = callee.as_ref()
                        {
                            let recv_ty = match object.as_ref() {
                                Expr::Ident {
                                    name: type_name, ..
                                } => {
                                    if ctx.module.class_types.contains_key(type_name)
                                        || ctx.module.enum_classes.contains(type_name)
                                        || ctx.module.dataclass_names.contains(type_name)
                                        || matches!(type_name.as_str(), "BigInt" | "Result")
                                    {
                                        Some(type_name.clone())
                                    } else {
                                        ctx.local_types.get(type_name).cloned()
                                    }
                                }
                                _ => infer_object_type_name(object, ctx).or_else(|| {
                                    bound_method_recv(*member_span, method.as_str(), ctx)
                                }),
                            };
                            if let Some(type_name) = recv_ty {
                                if matches!(type_name.as_str(), "BigInt" | "Result") {
                                    ctx.local_types.insert(name.clone(), type_name.clone());
                                }
                                // SA-4-04: caseless `SyxHost` is an enum namespace, not a
                                // value type — static host calls return Int/String/…, not SyxHost.
                                // Binding `let h = SyxHost.tcp_connect(...)` as SyxHost made
                                // `h < 0` lower to `Call SyxHost_<` (C020).
                                if type_name.as_str() == "SyxHost" {
                                    if let Some(ret) = syx_host_method_return_type(method.as_str())
                                    {
                                        ctx.local_types.insert(name.clone(), ret);
                                    } else if let Some(ret) =
                                        extension_or_hosted_return_type(&type_name, method, ctx)
                                    {
                                        ctx.local_types.insert(name.clone(), ret);
                                    }
                                } else {
                                    if ctx.module.enum_classes.contains(&type_name) {
                                        ctx.local_types.insert(name.clone(), type_name.clone());
                                    }
                                    if let Some(ret) =
                                        extension_or_hosted_return_type(&type_name, method, ctx)
                                    {
                                        ctx.local_types.insert(name.clone(), ret);
                                    }
                                }
                            }
                        }
                    }
                    if let Expr::Ident {
                        name: type_name, ..
                    } = callee.as_ref()
                    {
                        if ctx.module.dataclass_names.contains(type_name)
                            || ctx.module.actor_types.contains(type_name)
                            || ctx.module.class_types.contains_key(type_name)
                        {
                            ctx.local_types.insert(name.clone(), type_name.clone());
                        }
                    }
                }
                if let Expr::Binary { left, op, .. } = expr {
                    if let Some(sym) = binop_operator_symbol(*op) {
                        if let Some(left_ty) = infer_object_type_name(left, ctx) {
                            if let Some(ret) = ctx
                                .module
                                .extension_method_returns
                                .get(&(left_ty.clone(), SmolStr::new(sym)))
                            {
                                ctx.local_types.insert(name.clone(), ret.clone());
                            }
                        }
                    }
                }
                if !ctx.local_types.contains_key(name) {
                    if let Some(type_name) = infer_expr_init_type(expr, ctx) {
                        ctx.local_types.insert(name.clone(), type_name);
                    }
                }
                if let Some(labels) = ty
                    .as_ref()
                    .and_then(crate::mir_module_index::tuple_labels_from_type)
                    .or_else(|| tuple_labels_for_expr(expr, ctx))
                {
                    ctx.local_tuple_labels.insert(name.clone(), labels);
                }
                if let Some(to_name) = ty.as_ref().and_then(|t| mir_type_expr_name(t)) {
                    let cur = ctx.active_block;
                    emit_store_integer_narrow(expr, to_name.as_str(), dest, ctx, cur);
                }
            } else {
                let nil_reg = ctx.fresh_reg();
                // Legitimate: `var x` with no initializer is nil.
                crate::mir_nil::emit_nil(ctx, block, Some(nil_reg));
            }
            ctx.prefer_set_build = false;
            // `??` / other block-splitting inits leave the value in `active_block`.
            let cur = ctx.active_block;
            // R-31: `var q = p` for struct/dataclass must copy, not alias.
            // Skip copy when RHS is a fresh `{T}()` / `{T}_init` call — already unique,
            // and Call-dest register may not leave a stack value for `{T}_copy`.
            let rhs_is_fresh_init = matches!(
                init,
                Some(Expr::Call {
                    callee,
                    ..
                }) if match callee.as_ref() {
                    Expr::Ident { name: ty_name, .. } => {
                        ctx.module.dataclass_names.contains(ty_name)
                            || ctx.module.class_types.contains_key(ty_name)
                            || ctx.module.actor_types.contains(ty_name)
                    }
                    other => syx_ast::nested_type_ctor_mangled(other).is_some_and(|mangled| {
                        ctx.module.dataclass_names.contains(&mangled)
                            || ctx.module.class_types.contains_key(&mangled)
                            || ctx.module.actor_types.contains(&mangled)
                    }),
                }
            );
            if let Some(ty) = ctx.local_types.get(name).cloned() {
                ctx.local_types.insert(
                    name.clone(),
                    canonical_nominal_type(ty.as_str(), &ctx.module),
                );
            } else if let Some(expr) = init {
                if let Some(ty) = infer_expr_init_type(expr, ctx) {
                    ctx.local_types.insert(name.clone(), ty);
                }
            }
            let rhs_is_nil = matches!(
                init,
                Some(Expr::Literal {
                    value: Literal::Nil,
                    ..
                })
            );
            if !rhs_is_fresh_init && !rhs_is_nil {
                if let Some(ty) = ctx.local_types.get(name).cloned() {
                    let dest_is_protocol = ctx
                        .module
                        .protocol_names
                        .contains(crate::type_name_dispatch_base(&ty).as_str());
                    if dest_is_protocol {
                        if let Some(expr) = init {
                            ctx.emit_value_struct_copy_for_expr(expr, cur);
                        }
                    } else {
                        ctx.emit_dataclass_assign_copy_if_needed(&ty, cur);
                    }
                    if let Some(expr) = init {
                        ctx.emit_optional_wrap_copy_if_needed(&ty, expr, cur);
                    }
                }
            }
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        }
        Stmt::IfLet {
            name,
            pattern,
            body,
            else_branch,
            span,
            ..
        } => {
            // P0d: JumpIfNil floor Δ=(1,0) disagrees with VM non-nil preserve, so
            // StoreLocal-after-JumpIfNil underflows (MIR004). Store the optional
            // first, then ValueNe+JumpIfFalse (floor/VM agree on bool pop).
            let dest = ctx.fresh_reg();
            lower_expr(pattern, dest, ctx, block);
            let cur = ctx.active_block;
            let end_block = ctx.fresh_block();
            let then_block = ctx.fresh_block();
            let else_block = if else_branch.is_some() {
                ctx.fresh_block()
            } else {
                end_block
            };
            // Untyped temp holds the Optional. It is not a second class owner.
            let temp = ctx.alloc_local(&SmolStr::new(format!(
                "__syx_iflet_{}_{}",
                span.start, ctx.next_local_slot
            )));
            let alias_src = ctx.live_unwrap_source(pattern);
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(temp),
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(temp),
                    span: None,
                },
            );
            // Legitimate: nil sentinel for `if let` / `guard let` (ValueNe), not a missing value.
            crate::mir_nil::emit_nil(ctx, cur, None);
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::ValueNe,
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(else_block),
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(then_block),
                    span: None,
                },
            );
            ctx.link(cur, then_block);
            ctx.link(cur, else_block);
            ctx.active_block = then_block;
            ctx.push_scope();
            ctx.emit(
                then_block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(temp),
                    span: None,
                },
            );
            let slot = ctx.alloc_local(name);
            if let Some(ty) = if_let_binding_type(pattern, ctx) {
                ctx.local_types.insert(name.clone(), ty);
            }
            ctx.emit(
                then_block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
            if let Some(src) = alias_src.as_ref() {
                ctx.mark_unwrap_alias(name, src);
            }
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.pop_scope();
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
            if let Some(else_b) = else_branch {
                ctx.active_block = else_block;
                ctx.push_scope();
                for s in else_b {
                    let b = ctx.active_block;
                    lower_stmt(s, ctx, b);
                }
                ctx.pop_scope();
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
            }
            ctx.active_block = end_block;
        }
        Stmt::GuardLet {
            name,
            pattern,
            body,
            else_branch,
            ..
        } => {
            // P0d: same StoreLocal + ValueNe + JumpIfFalse shape as IfLet (MIR004).
            let dest = ctx.fresh_reg();
            lower_expr(pattern, dest, ctx, block);
            let cur = ctx.active_block;
            let end_block = ctx.fresh_block();
            let then_block = ctx.fresh_block();
            let else_block = ctx.fresh_block();
            let slot = ctx.alloc_local(name);
            if let Some(ty) = if_let_binding_type(pattern, ctx) {
                ctx.local_types.insert(name.clone(), ty);
            }
            let alias_src = ctx.live_unwrap_source(pattern);
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
            // Legitimate: nil sentinel for `if let` / `guard let` (ValueNe), not a missing value.
            crate::mir_nil::emit_nil(ctx, cur, None);
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::ValueNe,
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(else_block),
                    span: None,
                },
            );
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(then_block),
                    span: None,
                },
            );
            ctx.link(cur, then_block);
            ctx.link(cur, else_block);
            ctx.active_block = then_block;
            if let Some(src) = alias_src.as_ref() {
                ctx.mark_unwrap_alias(name, src);
            }
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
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
            // Failure binds nil; the else path must not deinit an unowned slot.
            let already_alias = ctx.skip_deinit_alias.contains(name);
            ctx.skip_deinit_alias.insert(name.clone());
            for s in else_branch {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            if !already_alias {
                ctx.skip_deinit_alias.remove(name);
            }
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
        Stmt::If {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            let cond_reg = ctx.fresh_reg();
            lower_expr(condition, cond_reg, ctx, block);
            // Condition may split blocks (e.g. nested `??`); emit branches from the
            // live block after lowering, not the stale entry `block`.
            let cond_block = ctx.active_block;
            let then_block = ctx.fresh_block();
            let merge_block = ctx.fresh_block();
            // Always emit an explicit Jump(then) after JumpIfFalse. While/ForIn
            // pre-allocate an exit block between the body and later then/merge
            // ids; without this jump, a true condition falls through into exit
            // and drops trailing body stmts (e.g. `j = j + 1`).
            let else_block = if else_branch.is_some() {
                let eb = ctx.fresh_block();
                ctx.emit(
                    cond_block,
                    MirInstr {
                        dest: None,
                        op: MirOp::JumpIfFalse(eb),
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
                ctx.link(cond_block, eb);
                Some(eb)
            } else {
                ctx.emit(
                    cond_block,
                    MirInstr {
                        dest: None,
                        op: MirOp::JumpIfFalse(merge_block),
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
                ctx.link(cond_block, merge_block);
                None
            };
            // Lower then/else from each branch entry; after nested control flow,
            // terminate from ctx.active_block (not the branch entry block).
            ctx.active_block = then_block;
            ctx.push_scope();
            for s in then_branch {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.pop_scope();
            let then_end = ctx.active_block;
            ctx.emit(
                then_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(merge_block),
                    span: None,
                },
            );
            ctx.link(then_end, merge_block);
            if let (Some(else_b), Some(eb)) = (else_branch, else_block) {
                ctx.active_block = eb;
                ctx.push_scope();
                for s in else_b {
                    let b = ctx.active_block;
                    lower_stmt(s, ctx, b);
                }
                ctx.pop_scope();
                let else_end = ctx.active_block;
                ctx.emit(
                    else_end,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(merge_block),
                        span: None,
                    },
                );
                ctx.link(else_end, merge_block);
            }
            ctx.active_block = merge_block;
        }
        Stmt::While {
            condition,
            body,
            label,
            ..
        } => {
            let loop_header = ctx.fresh_block();
            let body_block = ctx.fresh_block();
            let exit_block = ctx.fresh_block();
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(loop_header),
                    span: None,
                },
            );
            ctx.link(block, loop_header);
            let cond_reg = ctx.fresh_reg();
            // P0a: condition lowers must target the header (not stale entry active_block).
            ctx.active_block = loop_header;
            lower_expr(condition, cond_reg, ctx, loop_header);
            let cond_end = ctx.active_block;
            // After JumpIfFalse, emit explicit Jump(body). `&&`/`||` create
            // trailing cond blocks; fallthrough is not the pre-allocated body_block.
            ctx.emit(
                cond_end,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(exit_block),
                    span: None,
                },
            );
            ctx.emit(
                cond_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(body_block),
                    span: None,
                },
            );
            ctx.link(cond_end, body_block);
            ctx.link(cond_end, exit_block);
            // Same as If: body stmts must see active_block == body entry.
            // Otherwise VarDecl/Print (which store via active_block after ?? fix)
            // emit into the pre-loop block after Jump — dead code, loop locals stay nil.
            // U-7: continue → header, break → exit.
            ctx.enter_loop_body(loop_header, exit_block, label.clone());
            ctx.active_block = body_block;
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.leave_loop_body();
            let body_end = ctx.active_block;
            ctx.emit(
                body_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(loop_header),
                    span: None,
                },
            );
            ctx.link(body_end, loop_header);
            ctx.active_block = exit_block;
        }
        Stmt::ForIn {
            name,
            value_name: Some(value_name),
            iterable,
            body,
            label,
            span,
            ..
        } => {
            lower_dict_entry_for(name, value_name, iterable, body, label, *span, ctx, block);
        }
        Stmt::ForIn {
            name,
            iterable,
            body,
            label,
            ..
        } => {
            let dest = ctx.fresh_reg();
            lower_expr(iterable, dest, ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::MakeIterator,
                    span: None,
                },
            );
            let iter_slot = ctx.alloc_local(&SmolStr::new(format!("__iter_{name}")));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(iter_slot),
                    span: None,
                },
            );
            let loop_header = ctx.fresh_block();
            let body_block = ctx.fresh_block();
            let exit_block = ctx.fresh_block();
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(loop_header),
                    span: None,
                },
            );
            ctx.link(block, loop_header);
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(iter_slot),
                    span: None,
                },
            );
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::IteratorNext,
                    span: None,
                },
            );
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(exit_block),
                    span: None,
                },
            );
            let elem_slot = ctx.alloc_local(name);
            // R-34: bind for-in element type from Array/Set<T> so protocol
            // receivers (e.g. Shape) hit witness CallIndirect, not ObjectGet.
            if let Some(elem_ty) = infer_for_in_elem_type(iterable, ctx) {
                ctx.local_types.insert(name.clone(), elem_ty);
            }
            // Store elem/iter on the JumpIfFalse true continuation (same MIR
            // block), then Jump(body). Cranelift resets the operand stack per
            // block; keeping stores in the header matches VM [iter,elem,bool]
            // without cross-block stack params. Shape mirrors if/while:
            // JumpIfFalse + … + Jump(then) so the block ends in a terminator.
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(elem_slot),
                    span: None,
                },
            );
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(iter_slot),
                    span: None,
                },
            );
            ctx.emit(
                loop_header,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(body_block),
                    span: None,
                },
            );
            ctx.link(loop_header, body_block);
            ctx.link(loop_header, exit_block);
            // U-7: continue → header (next), break → exit.
            ctx.enter_loop_body(loop_header, exit_block, label.clone());
            ctx.active_block = body_block;
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.leave_loop_body();
            let body_end = ctx.active_block;
            ctx.emit(
                body_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(loop_header),
                    span: None,
                },
            );
            ctx.link(body_end, loop_header);
            ctx.active_block = exit_block;
        }
        Stmt::Block { stmts, .. } => {
            ctx.active_block = block;
            ctx.push_scope();
            for s in stmts {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.pop_scope();
        }
        Stmt::Seq { stmts, .. } => {
            ctx.active_block = block;
            for s in stmts {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
        }
        Stmt::Try {
            body,
            catch_name,
            catch_body,
            catch_pattern,
            ..
        } => {
            let catch_block = ctx.fresh_block();
            let after_block = ctx.fresh_block();
            let rethrow_block = if catch_pattern.is_some() {
                Some(ctx.fresh_block())
            } else {
                None
            };
            // SA-2-01: keep active_block aligned — Print/Expr emit to active_block, not only `block`.
            ctx.active_block = block;
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::BeginTry(catch_block),
                    span: None,
                },
            );
            // R-30: exception edge from BeginTry's block (align unary `?`).
            // Multi-block try bodies previously only linked body_end→catch.
            ctx.link(block, catch_block);
            for s in body {
                lower_stmt(s, ctx, ctx.active_block);
            }
            let body_end = ctx.active_block;
            let end_try = MirInstr {
                dest: None,
                op: MirOp::EndTry,
                span: None,
            };
            // `do { return … }` hard-terminates the body; EndTry must precede Return
            // so G10 keeps a single terminator and MIR009 still sees a closed try.
            if ctx.block_hard_terminated(body_end) {
                ctx.emit_before_hard_terminator(body_end, end_try);
            } else {
                ctx.emit(body_end, end_try);
                ctx.emit(
                    body_end,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(after_block),
                        span: None,
                    },
                );
            }
            ctx.link(body_end, catch_block);
            ctx.link(body_end, after_block);
            ctx.active_block = catch_block;
            ctx.emit(
                catch_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Catch,
                    span: None,
                },
            );
            let catch_slot = ctx.alloc_local(catch_name);
            ctx.emit(
                catch_block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(catch_slot),
                    span: None,
                },
            );
            if let (Some(pattern), Some(rethrow)) = (catch_pattern, rethrow_block) {
                emit_enum_case_guard(pattern, catch_slot, ctx, catch_block, rethrow);
                // Payload `let n` is in scope after the tag check (same bind as `switch`).
                bind_pattern(pattern, catch_slot, ctx, catch_block);
            }
            for s in catch_body {
                lower_stmt(s, ctx, ctx.active_block);
            }
            let catch_end = ctx.active_block;
            ctx.emit(
                catch_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(after_block),
                    span: None,
                },
            );
            ctx.link(catch_end, after_block);
            if let Some(rethrow) = rethrow_block {
                ctx.emit(
                    rethrow,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(catch_slot),
                        span: None,
                    },
                );
                ctx.emit(
                    rethrow,
                    MirInstr {
                        dest: None,
                        op: MirOp::Throw,
                        span: None,
                    },
                );
            }
            ctx.active_block = after_block;
        }
        Stmt::Throw { expr, .. } => {
            let dest = ctx.fresh_reg();
            lower_expr(expr, dest, ctx, block);
            let cur = ctx.active_block;
            // Stash the thrown payload, deinit current class / actor locals, then restore.
            ctx.emit_leave_function_deinits(cur);
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Throw,
                    span: None,
                },
            );
        }
        Stmt::Switch {
            subject,
            cases,
            default,
            ..
        } => {
            let subject_reg = ctx.fresh_reg();
            lower_expr(subject, subject_reg, ctx, block);
            // `Type(rawValue:)` splits CFG; StoreLocal on the pre-call block is
            // dropped once that block ends in Jump, leaving the join empty (MIR026).
            let block = ctx.continuation_block(block);
            ctx.active_block = block;
            let case_slot = ctx.alloc_local(&SmolStr::new("__switch_val"));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(case_slot),
                    span: None,
                },
            );
            let end_block = ctx.fresh_block();
            let mut current_block = block;
            for (i, case) in cases.iter().enumerate() {
                lower_switch_pattern_match(&case.pattern, case_slot, ctx, current_block);
                let next_block = if i + 1 < cases.len() || default.is_some() {
                    ctx.fresh_block()
                } else {
                    end_block
                };
                ctx.emit(
                    current_block,
                    MirInstr {
                        dest: None,
                        op: MirOp::JumpIfFalse(next_block),
                        span: None,
                    },
                );
                // P0d: JumpIfFalse target must be a successor (MIR084 / describeState).
                ctx.link(current_block, next_block);
                bind_pattern(&case.pattern, case_slot, ctx, current_block);
                // S1-I5: `where` guard after bindings so `case .err(let e) where e.count > 0` works.
                if let Some(guard) = &case.guard {
                    let guard_reg = ctx.fresh_reg();
                    lower_expr(guard, guard_reg, ctx, current_block);
                    let guard_block = ctx.active_block;
                    ctx.emit(
                        guard_block,
                        MirInstr {
                            dest: None,
                            op: MirOp::JumpIfFalse(next_block),
                            span: None,
                        },
                    );
                    current_block = guard_block;
                }
                // Print/Return emit the op on `active_block` but lower the operand
                // into the `block` argument. Passing the stale case entry after an
                // `if` puts `print(v)` / `return "ok"` in the merge with an empty
                // stack (JIT prints 0) while the VM shared stack leaks the previous
                // payload. Follow `active_block`, same as try/while bodies.
                ctx.active_block = current_block;
                ctx.push_scope();
                for s in &case.body {
                    lower_stmt(s, ctx, ctx.active_block);
                }
                ctx.pop_scope();
                let body_end = ctx.active_block;
                ctx.emit(
                    body_end,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(end_block),
                        span: None,
                    },
                );
                ctx.link(body_end, end_block);
                ctx.active_block = next_block;
                current_block = next_block;
            }
            if let Some(body) = default {
                ctx.active_block = current_block;
                ctx.push_scope();
                for s in body {
                    lower_stmt(s, ctx, ctx.active_block);
                }
                ctx.pop_scope();
                let body_end = ctx.active_block;
                ctx.emit(
                    body_end,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(end_block),
                        span: None,
                    },
                );
                ctx.link(body_end, end_block);
            } else if current_block != end_block {
                // No default: last case already uses `end_block` as its failure
                // target; do not emit Jump(end) on end itself (infinite loop).
                ctx.emit(
                    current_block,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(end_block),
                        span: None,
                    },
                );
                ctx.link(current_block, end_block);
            }
            ctx.active_block = end_block;
        }
        Stmt::IfCase {
            pattern,
            subject,
            body,
            else_branch,
            ..
        } => {
            let subject_reg = ctx.fresh_reg();
            lower_expr(subject, subject_reg, ctx, block);
            // Same join as `switch`: the subject value lives on the continuation
            // after a CFG-splitting call, not on the already-terminated entry.
            let block = ctx.continuation_block(block);
            ctx.active_block = block;
            let case_slot = ctx.alloc_local(&SmolStr::new("__ifcase_val"));
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(case_slot),
                    span: None,
                },
            );
            lower_switch_pattern_match(pattern, case_slot, ctx, block);
            let fail_block = ctx.fresh_block();
            let then_block = ctx.fresh_block();
            let match_block = ctx.active_block;
            ctx.emit(
                match_block,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(fail_block),
                    span: None,
                },
            );
            ctx.emit(
                match_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(then_block),
                    span: None,
                },
            );
            // P0d: both JumpIfFalse and fallthrough Jump are successors (MIR084);
            // fail path gets an explicit Jump so the block is non-empty (MIR026).
            ctx.link(match_block, fail_block);
            ctx.link(match_block, then_block);
            ctx.active_block = then_block;
            bind_pattern(pattern, case_slot, ctx, then_block);
            ctx.push_scope();
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.pop_scope();
            let end_block = ctx.fresh_block();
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
            if let Some(else_b) = else_branch {
                ctx.active_block = fail_block;
                ctx.push_scope();
                for s in else_b {
                    let b = ctx.active_block;
                    lower_stmt(s, ctx, b);
                }
                ctx.pop_scope();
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
            } else {
                ctx.emit(
                    fail_block,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(end_block),
                        span: None,
                    },
                );
                ctx.link(fail_block, end_block);
            }
            ctx.active_block = end_block;
        }
        // U-7: `repeat { body } while cond` — body runs at least once.
        // U-11: push label so `break outer` / `continue outer` resolve (same as while/for).
        Stmt::RepeatWhile {
            body,
            condition,
            label,
            ..
        } => {
            let body_block = ctx.fresh_block();
            let cond_block = ctx.fresh_block();
            let exit_block = ctx.fresh_block();
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(body_block),
                    span: None,
                },
            );
            ctx.link(block, body_block);
            // continue re-checks condition; break exits.
            ctx.enter_loop_body(cond_block, exit_block, label.clone());
            ctx.active_block = body_block;
            for s in body {
                let b = ctx.active_block;
                lower_stmt(s, ctx, b);
            }
            ctx.leave_loop_body();
            let body_end = ctx.active_block;
            ctx.emit(
                body_end,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(cond_block),
                    span: None,
                },
            );
            ctx.link(body_end, cond_block);
            let cond_reg = ctx.fresh_reg();
            lower_expr(condition, cond_reg, ctx, cond_block);
            ctx.emit(
                cond_block,
                MirInstr {
                    dest: None,
                    op: MirOp::JumpIfFalse(exit_block),
                    span: None,
                },
            );
            ctx.emit(
                cond_block,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(body_block),
                    span: None,
                },
            );
            ctx.link(cond_block, exit_block);
            ctx.link(cond_block, body_block);
            ctx.active_block = exit_block;
        }
        Stmt::Break { label, .. } => {
            match ctx.resolve_loop_exit(label.as_ref()) {
                Some((_, break_block, keep)) => {
                    let cur = ctx.active_block;
                    ctx.emit_loop_exit_deinits(&keep, cur);
                    ctx.emit(
                        cur,
                        MirInstr {
                            dest: None,
                            op: MirOp::Jump(break_block),
                            span: None,
                        },
                    );
                    ctx.link(cur, break_block);
                    // Dead continuation so fall-through after break does not rejoin.
                    ctx.active_block = ctx.fresh_block();
                }
                None => {
                    ctx.set_error_with_code(
                        Some("MIR001"),
                        if label.is_some() {
                            "break label does not match any enclosing loop"
                        } else {
                            "break outside of loop"
                        },
                    );
                }
            }
        }
        Stmt::Continue { label, .. } => match ctx.resolve_loop_exit(label.as_ref()) {
            Some((continue_block, _, keep)) => {
                let cur = ctx.active_block;
                ctx.emit_loop_exit_deinits(&keep, cur);
                ctx.emit(
                    cur,
                    MirInstr {
                        dest: None,
                        op: MirOp::Jump(continue_block),
                        span: None,
                    },
                );
                ctx.link(cur, continue_block);
                ctx.active_block = ctx.fresh_block();
            }
            None => {
                ctx.set_error_with_code(
                    Some("MIR001"),
                    if label.is_some() {
                        "continue label does not match any enclosing loop"
                    } else {
                        "continue outside of loop"
                    },
                );
            }
        },
        _ => {}
    }
}
