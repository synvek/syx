//! SYX MIR `Expr::Call` shell lowering (ArgsEarly + Ident/Member dispatch + keypath fallback).
//! Extracted in S2-I189 (zero semantics; crate-private).

use crate::classify_member_call;
use crate::host_simd_lowers_own_args;
use crate::infer_object_type_name;
use crate::is_static_type_member_call;
use crate::keypath_from_callee;
use crate::lower_expr;
use crate::member_host_simd_lowers_own_args;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_lower_expr_call_ident::lower_expr_call_ident;
use crate::mir_lower_expr_call_member::lower_expr_call_member;
use crate::mir_module_index::mir_type_expr_name;
use crate::mir_types::{MirInstr, MirOp};
use crate::span_type_key;
use crate::type_name_dispatch_base;
use crate::type_name_is_set;
use crate::MemberCallKind;
use smol_str::SmolStr;
use syx_ast::{CallArg, Expr, TypeExpr};
use syx_diagnostics::Span;
use syx_stdlib::{host_fn_index, HostFnId};

fn enum_case_ctor_names(callee: &Expr, ctx: &LowerCtx) -> Option<(SmolStr, SmolStr)> {
    let Expr::Member { object, name, .. } = callee else {
        return None;
    };
    let Expr::Ident { name: ty, .. } = object.as_ref() else {
        return None;
    };
    if (ctx.module.enum_classes.contains(ty) || ctx.module.final_classes.contains(ty))
        && ctx
            .module
            .enum_case_tags
            .contains_key(&(ty.clone(), name.clone()))
    {
        Some((ty.clone(), name.clone()))
    } else {
        None
    }
}

/// Match labeled / positional call args onto declared params; fill omitted defaults.
fn pad_call_args_with_defaults(
    args: &[CallArg],
    params: &[(Option<SmolStr>, Option<Expr>)],
) -> Vec<Expr> {
    let mut slots: Vec<Option<Expr>> = vec![None; params.len()];
    let mut next_pos = 0usize;
    for arg in args {
        if let Some(label) = arg.label.as_ref() {
            if let Some(idx) = params.iter().position(|(l, _)| l.as_ref() == Some(label)) {
                slots[idx] = Some(arg.value.clone());
            }
        } else {
            while next_pos < slots.len() && slots[next_pos].is_some() {
                next_pos += 1;
            }
            if next_pos < slots.len() {
                slots[next_pos] = Some(arg.value.clone());
                next_pos += 1;
            }
        }
    }
    let mut out = Vec::with_capacity(params.len());
    for (i, (_, default)) in params.iter().enumerate() {
        match (&slots[i], default) {
            (Some(v), _) => out.push(v.clone()),
            (None, Some(d)) => out.push(d.clone()),
            (None, None) => {
                // Required arg missing — keep call-site order so Call still MIR004s.
                return args.iter().map(|a| a.value.clone()).collect();
            }
        }
    }
    out
}

/// Pad omitted method-call defaults using `{Type}_{method}` (and ancestors).
/// Keep original args when the callee is hosted or a required slot is missing.
fn pad_member_call_args(callee: &Expr, args: &[CallArg], ctx: &LowerCtx) -> Option<Vec<CallArg>> {
    let (object, name) = match callee {
        Expr::Member { object, name, .. } | Expr::OptionalChain { object, name, .. } => {
            (object.as_ref(), name)
        }
        _ => return None,
    };
    let ty = if is_static_type_member_call(object, ctx) {
        match object {
            Expr::Ident {
                name: type_name, ..
            } => type_name.clone(),
            _ => return None,
        }
    } else {
        infer_object_type_name(object, ctx)?
    };
    let ty = type_name_dispatch_base(&ty);
    let defaults = ctx.module.method_param_defaults(&ty, name)?;
    if defaults.is_empty() || args.len() > defaults.len() {
        return None;
    }
    let needs_default_pad = defaults.iter().any(|(_, d)| d.is_some())
        && (args.len() < defaults.len() || defaults.iter().any(|(label, _)| label.is_some()));
    if !needs_default_pad && args.len() == defaults.len() {
        return None;
    }
    if !needs_default_pad {
        return None;
    }
    let ordered = pad_call_args_with_defaults(args, &defaults);
    if ordered.len() != defaults.len() {
        return None;
    }
    Some(
        ordered
            .into_iter()
            .zip(defaults.iter())
            .map(|(value, (label, _))| CallArg {
                label: label.clone(),
                value,
            })
            .collect(),
    )
}

pub(crate) fn lower_expr_call(
    callee: &Box<Expr>,
    args: &[CallArg],
    call_span: Span,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let padded_member_args = pad_member_call_args(callee.as_ref(), args, ctx);
    let args: &[CallArg] = padded_member_args.as_deref().unwrap_or(args);
    let member_kind = classify_member_call(callee, ctx);
    let lower_args_early = member_kind == MemberCallKind::ArgsEarly;
    let mut unbox_targets: Vec<(SmolStr, u32)> = Vec::new();
    // Track live block across args that split CFG (`&&`/`||`/`??`/ternary).
    let mut block = block;
    ctx.active_block = block;
    if lower_args_early {
        let skip_early = matches!(
            callee.as_ref(),
            Expr::Ident { name, .. } if host_simd_lowers_own_args(name)
        ) || matches!(
            callee.as_ref(),
            Expr::Member { object, name, .. }
                if member_host_simd_lowers_own_args(object, name, ctx)
        );
        if !skip_early {
            let callee_ident = match callee.as_ref() {
                Expr::Ident { name, .. } => Some(name.clone()),
                _ => None,
            };
            let defaults_key = callee_ident.as_ref().map(|n| {
                let is_type_ctor = ctx.module.class_types.contains_key(n)
                    || ctx.module.dataclass_names.contains(n)
                    || ctx.module.actor_types.contains(n)
                    || (ctx.module.enum_classes.contains(n)
                        && ctx.module.class_explicit_init.contains(n));
                if is_type_ctor {
                    // Prefer the designated `{Type}_init` defaults bag (partial
                    // calls still pad against the full parameter list).
                    let full = SmolStr::new(format!("{n}_init"));
                    if ctx.module.function_param_defaults.contains_key(&full) {
                        full
                    } else {
                        let overloaded = ctx.module.init_overload_types.contains(n);
                        syx_ast::type_init_fn_name(n.as_str(), args.len().max(1), overloaded)
                    }
                } else {
                    n.clone()
                }
            });
            let param_types = defaults_key
                .as_ref()
                .and_then(|n| ctx.module.function_params.get(n))
                .cloned()
                .or_else(|| {
                    callee_ident
                        .as_ref()
                        .and_then(|n| ctx.module.function_params.get(n))
                        .cloned()
                })
                .unwrap_or_default();
            let param_defaults = defaults_key
                .as_ref()
                .and_then(|n| ctx.module.function_param_defaults.get(n))
                .cloned()
                .unwrap_or_default();
            let is_type_ctor_defaults = defaults_key
                .as_ref()
                .is_some_and(|k| k.as_str().ends_with("_init"));
            let needs_default_pad = param_defaults.iter().any(|(_, d)| d.is_some())
                && (args.len() < param_defaults.len()
                    || (!is_type_ctor_defaults
                        && param_defaults.iter().any(|(label, _)| label.is_some())));
            let ordered_args: Vec<Expr> = if needs_default_pad && !param_defaults.is_empty() {
                pad_call_args_with_defaults(args, &param_defaults)
            } else {
                args.iter().map(|a| a.value.clone()).collect()
            };
            for (i, arg_value) in ordered_args.iter().enumerate() {
                let is_mut_param = param_types
                    .get(i)
                    .is_some_and(|t| matches!(t, Some(TypeExpr::Reference(_, true, _))));
                if is_mut_param {
                    if let Expr::Borrow {
                        expr,
                        mutable: true,
                        ..
                    } = arg_value
                    {
                        if let Expr::Ident { name: target, .. } = expr.as_ref() {
                            let cell_slot =
                                ctx.alloc_local(&SmolStr::new(format!("__syx_cell_{i}")));
                            let r = ctx.fresh_reg();
                            ctx.lower_mut_ref_cell(r, target, block);
                            block = ctx.active_block;
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::StoreLocal(cell_slot),
                                    span: None,
                                },
                            );
                            ctx.emit(
                                block,
                                MirInstr {
                                    dest: None,
                                    op: MirOp::LoadLocal(cell_slot),
                                    span: None,
                                },
                            );
                            unbox_targets.push((target.clone(), cell_slot));
                            continue;
                        }
                    }
                }
                let r = ctx.fresh_reg();
                let prev_set = ctx.prefer_set_build;
                let param_is_set = param_types
                    .get(i)
                    .and_then(|t| t.as_ref())
                    .and_then(mir_type_expr_name)
                    .is_some_and(|name| type_name_is_set(name.as_str()))
                    || callee_ident.as_ref().is_some_and(|ty| {
                        ctx.module
                            .dataclass_fields
                            .get(ty)
                            .and_then(|fields| fields.get(i))
                            .and_then(|field| {
                                ctx.module
                                    .class_field_types
                                    .get(ty)
                                    .and_then(|m| m.get(field))
                            })
                            .is_some_and(|name| type_name_is_set(name.as_str()))
                    });
                if param_is_set {
                    ctx.prefer_set_build = true;
                }
                let param_ty_expr = param_types.get(i).and_then(|t| t.as_ref());
                let closure_param_ty = callee_ident.as_ref().and_then(|n| {
                    ctx.local_fn_param_types
                        .get(n)
                        .and_then(|tys| tys.get(i))
                        .filter(|ty| !ty.is_empty())
                        .cloned()
                });
                let expected = if param_ty_expr.is_some() {
                    crate::begin_expected_store_from_type(ctx, param_ty_expr)
                } else {
                    crate::begin_expected_store_from_name(
                        ctx,
                        closure_param_ty.as_ref().map(|s| s.as_str()),
                        None,
                    )
                };
                lower_expr(arg_value, r, ctx, block);
                crate::end_expected_store(ctx, expected);
                ctx.prefer_set_build = prev_set;
                block = ctx.active_block;
                if let Some(to_ty) = param_ty_expr.and_then(mir_type_expr_name) {
                    crate::emit_store_integer_narrow(arg_value, to_ty.as_str(), r, ctx, block);
                } else if let Some(to_ty) = closure_param_ty.as_ref() {
                    crate::emit_store_integer_narrow(arg_value, to_ty.as_str(), r, ctx, block);
                } else if let Some((enum_name, case_name)) =
                    enum_case_ctor_names(callee.as_ref(), ctx)
                {
                    let to_ty = ctx
                        .module
                        .enum_associated_field_types
                        .get(&(enum_name, case_name))
                        .and_then(|tys| tys.get(i))
                        .filter(|ty| !ty.is_empty())
                        .cloned();
                    if let Some(to_ty) = to_ty {
                        crate::emit_store_integer_narrow(arg_value, to_ty.as_str(), r, ctx, block);
                    }
                }
                let enum_case_ctor = matches!(
                    callee.as_ref(),
                    Expr::Member { object, name, .. }
                        if match object.as_ref() {
                            Expr::Ident { name: ty, .. } => {
                                (ctx.module.enum_classes.contains(ty)
                                    || ctx.module.final_classes.contains(ty))
                                    && ctx
                                        .module
                                        .enum_case_tags
                                        .contains_key(&(ty.clone(), name.clone()))
                            }
                            _ => false,
                        }
                );
                if callee_ident.as_ref().is_some_and(|n| {
                    ctx.module.dataclass_names.contains(n) || ctx.module.class_types.contains_key(n)
                }) || matches!(
                    callee.as_ref(),
                    Expr::Member { .. } if syx_ast::nested_type_ctor_mangled(callee.as_ref()).is_some()
                ) || enum_case_ctor
                {
                    ctx.emit_value_struct_copy_for_expr(arg_value, block);
                }
            }
        }
    }
    match callee.as_ref() {
        Expr::Ident { name, .. } => {
            lower_expr_call_ident(
                callee.as_ref(),
                name,
                args,
                dest,
                ctx,
                block,
                lower_args_early,
                unbox_targets,
                span_type_key(call_span),
            );
        }
        Expr::Member {
            object, name, span, ..
        } => {
            lower_expr_call_member(
                object,
                name,
                *span,
                args,
                dest,
                ctx,
                block,
                member_kind,
                lower_args_early,
            );
        }
        // E4: `a?.f()` is Call(OptionalChain) — must method-dispatch, not field ObjectGet.
        Expr::OptionalChain {
            object, name, span, ..
        } => {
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
            // Non-nil: JumpIfNil restored the receiver; member call re-lowers `object`.
            ctx.emit(
                cur,
                MirInstr {
                    dest: None,
                    op: MirOp::Pop,
                    span: None,
                },
            );
            lower_expr_call_member(
                object,
                name,
                *span,
                args,
                dest,
                ctx,
                cur,
                MemberCallKind::InstanceMethod,
                false,
            );
            let after = ctx.active_block;
            ctx.emit(
                after,
                MirInstr {
                    dest: None,
                    op: MirOp::Jump(end),
                    span: None,
                },
            );
            ctx.link(cur, nil_block);
            ctx.link(cur, end);
            ctx.link(after, end);
            // Legitimate: `a?.f()` on nil yields nil. Not an unresolved callee.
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
        // `fs[1](10)` — subscript yields a closure; invoke it.
        Expr::Index { .. } => {
            if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
                    block = ctx.active_block;
                }
            }
            lower_expr(callee, dest, ctx, block);
            let cur = ctx.active_block;
            ctx.emit(
                cur,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::CallClosure(args.len() as u32),
                    span: None,
                },
            );
        }
        _ => {
            if let Some((root_type, property, optional)) = keypath_from_callee(callee) {
                if let Some(arg) = args.first() {
                    lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
                    let cur = ctx.active_block;
                    if !optional
                        && crate::mir_lower_expr_keypath::try_emit_literal_computed_keypath_get(
                            root_type, property, dest, ctx, cur,
                        )
                    {
                        return;
                    }
                    ctx.emit(
                        cur,
                        MirInstr {
                            dest: None,
                            op: MirOp::ConstStr(root_type.to_string()),
                            span: None,
                        },
                    );
                    ctx.emit(
                        cur,
                        MirInstr {
                            dest: None,
                            op: MirOp::ConstStr(property.to_string()),
                            span: None,
                        },
                    );
                    ctx.emit(
                        cur,
                        MirInstr {
                            dest: None,
                            op: MirOp::ConstBool(optional),
                            span: None,
                        },
                    );
                    ctx.emit(
                        cur,
                        MirInstr {
                            dest: Some(dest),
                            op: MirOp::CallHost(host_fn_index(HostFnId::KeyPathGet)),
                            span: None,
                        },
                    );
                    ctx.active_block = cur;
                    return;
                }
            }
            lower_expr(callee, dest, ctx, block);
        }
    }
}
