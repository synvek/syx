//! SYX MIR host / collection / numeric-cast helpers.
//! Extracted in S2-I207 (zero semantics; crate-private).

use crate::lower_expr;
use crate::method_id_mir_op;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_type_infer_helpers::infer_expr_init_type;
use crate::mir_types::{MirInstr, MirOp};
use smol_str::SmolStr;
use syx_ast::{CallArg, Expr};
use syx_stdlib::{
    from_type_name, host_fn_index, host_fn_index_by_name, is_float, is_implicit_convertible,
    is_integer, is_integer_narrowing, is_unsigned, lookup_array_method, lookup_dict_method,
    lookup_float32_math_host, lookup_float64_math_host, lookup_set_method, lookup_type_method,
    manifest_host_name, resolve_alias, widen_for_binary, HostFnId, PLATFORM_INT,
};

pub(crate) fn resolve_host_call(
    object: &Expr,
    method: &str,
    ctx: &LowerCtx,
) -> Option<(HostFnId, bool)> {
    // ADR-236 / M2-S4-01: HTTPResponse MethodId accessors must not fall through to ObjectGet
    // (status is also a bag field — ObjectGet "works" by accident; text/ok do not).
    // Parity with codegen `resolve_call`: user enum/FinalClass case ctors (e.g. `WireStatus.ok(...)`)
    // and Result/BigInt statics must not be stolen by HttpResponse method-name shortcuts.
    if let Expr::Ident {
        name: type_name, ..
    } = object
    {
        if matches!(type_name.as_str(), "Result" | "BigInt") {
            return None;
        }
        if ctx.module.enum_classes.contains(type_name)
            || ctx.module.final_classes.contains(type_name)
        {
            return None;
        }
    }
    match method {
        "json" => return Some((HostFnId::HttpResponseJson, true)),
        "status" => return Some((HostFnId::HttpResponseStatus, true)),
        "text" | "body" => return Some((HostFnId::HttpResponseText, true)),
        "ok" => return Some((HostFnId::HttpResponseOk, true)),
        "header" => return Some((HostFnId::HttpResponseHeader, true)),
        "headers" => return Some((HostFnId::HttpResponseHeaders, true)),
        _ => {}
    }
    if let Expr::Ident {
        name: type_name, ..
    } = object
    {
        if let Some(tm) = lookup_type_method(type_name, method) {
            return tm.host.map(|h| (h, false));
        }
        if matches!(type_name.as_str(), "Float64" | "Double") {
            if let Some(h) = lookup_float64_math_host(method) {
                return Some((h, false));
            }
        }
        if matches!(type_name.as_str(), "Float32" | "Float") {
            if let Some(h) = lookup_float32_math_host(method) {
                return Some((h, false));
            }
        }
    }
    None
}

pub(crate) fn extension_call_op(type_name: &str, method: &str, ctx: &LowerCtx) -> MirOp {
    match method {
        // Runtime values (arrays from split, dict literals, etc.) are unwrapped VM
        // values; stdlib `{Type}_description` expects a MutRefCell wrapper.
        "description" => MirOp::CallHost(host_fn_index(HostFnId::ValueDescription)),
        "debugDescription" => MirOp::CallHost(host_fn_index(HostFnId::ValueDebugDescription)),
        _ => {
            let sym = SmolStr::new(format!("{type_name}_{method}"));
            if ctx.module.callable_extensions.contains(&sym) {
                MirOp::Call(sym)
            } else {
                MirOp::Call(sym)
            }
        }
    }
}

pub(crate) fn is_hosted_collection_method(type_base: &str, method: &str) -> bool {
    syx_stdlib::is_manifest_host_op(type_base, method)
        || matches!(method, "description" | "debugDescription")
}

pub(crate) fn collection_method_mir_op(type_base: &str, method: &str, ctx: &LowerCtx) -> MirOp {
    let base = SmolStr::new(type_base);
    let name = SmolStr::new(method);
    if let Some(host) = manifest_host_name(type_base, method) {
        if let Some(idx) = host_fn_index_by_name(&host) {
            return MirOp::CallHost(idx);
        }
    }
    if ctx
        .module
        .extension_methods
        .contains(&(base.clone(), name.clone()))
    {
        if matches!(method, "description" | "debugDescription") {
            return extension_call_op(type_base, method, ctx);
        }
        return MirOp::Call(SmolStr::new(format!("{type_base}_{method}")));
    }
    if matches!(method, "description" | "debugDescription") {
        return extension_call_op(type_base, method, ctx);
    }
    MirOp::Call(SmolStr::new(format!("{type_base}_{method}")))
}

fn is_collection_mutating_method(method: &str) -> bool {
    matches!(
        method,
        "append" | "insert" | "remove" | "removeAll" | "removeFirst" | "removeLast" | "popLast"
    )
}

/// After a mutating call, store the uniquified / replaced receiver when the
/// callee returns it. Void methods (`append`, enum `self =`) then yield Nil
/// for the statement Pop.
fn emit_ident_receiver_store_after_mutate(
    object: &Expr,
    method: &SmolStr,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if !is_collection_mutating_method(method.as_str()) {
        return;
    }
    // popLast / remove / insert yield the element or Bool, not the collection.
    // Hosts write the mutated receiver back through the uniquified heap slot.
    if matches!(method.as_str(), "popLast" | "remove" | "insert") {
        return;
    }
    emit_ident_receiver_store_after_value_mutate(object, ctx, block);
}

fn collection_mutate_returns_non_collection(method: &str) -> bool {
    matches!(method, "popLast" | "remove" | "insert")
}

/// Split a shared HeapSlot and store the unique receiver back into the binding
/// before a mutating host call that returns Bool / the removed element.
fn emit_uniquify_and_store_collection_receiver(object: &Expr, ctx: &mut LowerCtx, block: u32) {
    let uniq = ctx.fresh_reg();
    ctx.emit(
        block,
        MirInstr {
            dest: Some(uniq),
            op: MirOp::CallHost(host_fn_index(HostFnId::HeapSlotUniquify)),
            span: None,
        },
    );
    emit_store_array_receiver_after_uniquify(object, ctx, block);
    lower_expr(object, ctx.fresh_reg(), ctx, block);
}

/// Write a value-type mutating Call result back into an Ident/`var` receiver.
pub(crate) fn emit_ident_receiver_store_after_value_mutate(
    object: &Expr,
    ctx: &mut LowerCtx,
    block: u32,
) {
    if let Expr::Ident { name, .. } = object {
        let resolved = ctx.resolve_binding_name(name).clone();
        if let Some(&slot) = ctx.locals.get(&resolved) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        } else if let Some(slot) = ctx.global_slot(&resolved) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreGlobal(slot),
                    span: None,
                },
            );
        } else if !ctx.lower_enclosing_field_store(name, block) {
            return;
        }
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstNil,
                span: None,
            },
        );
        return;
    }
    if let Expr::Member {
        object: base,
        name: field,
        ..
    } = object
    {
        let tmp = ctx.alloc_local(&SmolStr::new(format!("__syx_cow_{}", ctx.next_local_slot)));
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(tmp),
                span: None,
            },
        );
        lower_expr(base, ctx.fresh_reg(), ctx, block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(tmp),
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
                op: MirOp::ObjectSet,
                span: None,
            },
        );
        if let Expr::Ident { name, .. } = base.as_ref() {
            let resolved = ctx.resolve_binding_name(name).clone();
            if let Some(&slot) = ctx.locals.get(&resolved) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(slot),
                        span: None,
                    },
                );
            } else if let Some(slot) = ctx.global_slot(&resolved) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreGlobal(slot),
                        span: None,
                    },
                );
            }
        }
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstNil,
                span: None,
            },
        );
    }
}

pub(crate) fn emit_hosted_collection_call(
    type_base: &str,
    method: &SmolStr,
    object: &Expr,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // ForceUnwrap moves `active_block`; host calls must emit on the join.
    let mut block = block;
    if matches!(method.as_str(), "append" | "popLast" | "remove" | "insert")
        && crate::mir_lower_expr_member_assign::try_lower_nested_place_collection_mutate(
            type_base, object, method, args, dest, ctx, block,
        )
    {
        return;
    }
    lower_expr(object, ctx.fresh_reg(), ctx, block);
    block = ctx.active_block;
    if collection_mutate_returns_non_collection(method.as_str())
        && (type_base == "Array" && matches!(method.as_str(), "popLast" | "remove")
            || type_base == "Set" && matches!(method.as_str(), "insert" | "remove")
            || type_base == "Dictionary" && method.as_str() == "remove")
    {
        // Split a shared HeapSlot before the host mutates the collection in place.
        emit_uniquify_and_store_collection_receiver(object, ctx, block);
        block = ctx.active_block;
    }
    for arg in args {
        let r = ctx.fresh_reg();
        lower_expr(&arg.value, r, ctx, block);
        block = ctx.active_block;
        if matches!(
            (type_base, method.as_str()),
            ("Array", "append") | ("Set", "insert")
        ) {
            emit_container_indexed_integer_narrow(object, &arg.value, r, ctx, block);
        }
        if type_base == "Array"
            && method.as_str() == "append"
            && matches!(&arg.value, Expr::Ident { .. })
        {
            ctx.emit_value_struct_copy_for_expr(&arg.value, block);
        }
        if type_base == "Set"
            && method.as_str() == "insert"
            && matches!(&arg.value, Expr::Ident { .. })
        {
            ctx.emit_value_struct_copy_for_expr(&arg.value, block);
        }
    }
    let contains_where = type_base == "Array"
        && method.as_str() == "contains"
        && args.iter().any(|a| a.label.as_deref() == Some("where"));
    let op = if contains_where {
        host_fn_index_by_name("__syx_array_contains_where")
            .map(MirOp::CallHost)
            .unwrap_or_else(|| collection_method_mir_op(type_base, method.as_str(), ctx))
    } else if is_hosted_collection_method(type_base, method.as_str()) {
        collection_method_mir_op(type_base, method.as_str(), ctx)
    } else if type_base == "Array" {
        if let Some(m) = lookup_array_method(method) {
            method_id_mir_op(m, "Array", method.as_str(), ctx)
        } else {
            collection_method_mir_op(type_base, method.as_str(), ctx)
        }
    } else if type_base == "Set" {
        if let Some(m) = lookup_set_method(method) {
            method_id_mir_op(m, "Set", method.as_str(), ctx)
        } else {
            collection_method_mir_op(type_base, method.as_str(), ctx)
        }
    } else if type_base == "Dictionary" {
        if let Some(m) = lookup_dict_method(method) {
            method_id_mir_op(m, "Dictionary", method.as_str(), ctx)
        } else {
            collection_method_mir_op(type_base, method.as_str(), ctx)
        }
    } else {
        collection_method_mir_op(type_base, method.as_str(), ctx)
    };
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op,
            span: None,
        },
    );
    emit_ident_receiver_store_after_mutate(object, method, ctx, block);
}

fn emit_store_array_receiver_after_uniquify(object: &Expr, ctx: &mut LowerCtx, block: u32) {
    if let Expr::Ident { name, .. } = object {
        let resolved = ctx.resolve_binding_name(name).clone();
        if let Some(&slot) = ctx.locals.get(&resolved) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        } else if let Some(slot) = ctx.global_slot(&resolved) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreGlobal(slot),
                    span: None,
                },
            );
        } else {
            let _ = ctx.lower_enclosing_field_store(name, block);
        }
    }
}

/// Dictionary index get with a runtime key. Kept out of `mir_lower*.rs` so the
/// ObjectGet ratchet stays at the two remaining dictionary-index sites.
pub(crate) fn emit_dict_index_get(index: &Expr, ctx: &mut LowerCtx, block: u32) -> u32 {
    lower_expr(index, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ObjectGet,
            span: None,
        },
    );
    block
}

/// Dictionary index set. Stack: dict, updated value, key.
pub(crate) fn emit_dict_index_set_slot(
    index: &Expr,
    updated_slot: u32,
    ctx: &mut LowerCtx,
    block: u32,
) -> u32 {
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::LoadLocal(updated_slot),
            span: None,
        },
    );
    lower_expr(index, ctx.fresh_reg(), ctx, block);
    let block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ObjectSet,
            span: None,
        },
    );
    block
}

/// Peel `T?` so wrapping / returning / assigning into `Int8?` still range-checks `Int8`.
/// Collection dest types are left intact: the whole `Array<Int8>` value is not an `Int8`.
fn integer_narrow_dest_type(to_ty: &str) -> &str {
    crate::peel_optional_type_name(to_ty)
}

pub(crate) fn emit_integer_narrow_cast_if_needed(
    from_ty: &str,
    to_ty: &str,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let to_ty = integer_narrow_dest_type(to_ty);
    let Some(from_k) = from_type_name(from_ty) else {
        return;
    };
    let Some(to_k) = from_type_name(to_ty) else {
        return;
    };
    if !is_integer_narrowing(from_k, to_k) {
        return;
    }
    let from = resolve_alias(from_k).to_byte();
    let to = resolve_alias(to_k).to_byte();
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::NumericCast { from, to },
            span: None,
        },
    );
}

/// Narrow a stack value to `to_ty`. Uses `from_ty` when known; otherwise the
/// platform `Int` / `UInt` that matches the destination signedness.
pub(crate) fn emit_integer_narrow_to_type_if_needed(
    from_ty: Option<&str>,
    to_ty: &str,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let to_ty = integer_narrow_dest_type(to_ty);
    if let Some(from_ty) = from_ty {
        emit_integer_narrow_cast_if_needed(from_ty, to_ty, dest, ctx, block);
        return;
    }
    let Some(to_k) = from_type_name(to_ty) else {
        return;
    };
    let fallback = if is_unsigned(to_k) { "UInt" } else { "Int" };
    emit_integer_narrow_cast_if_needed(fallback, to_ty, dest, ctx, block);
}

pub(crate) fn emit_store_integer_narrow(
    value: &Expr,
    to_ty: &str,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let from = infer_expr_init_type(value, ctx);
    emit_integer_narrow_to_type_if_needed(from.as_deref(), to_ty, dest, ctx, block);
}

/// Range-check a collection write against the receiver's element / value type.
pub(crate) fn emit_container_indexed_integer_narrow(
    object: &Expr,
    value: &Expr,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    let Some(recv_ty) = crate::infer_object_type_name(object, ctx) else {
        return;
    };
    let Some(elem_ty) = crate::container_indexed_value_type(&recv_ty) else {
        return;
    };
    emit_store_integer_narrow(value, elem_ty.as_str(), dest, ctx, block);
}

pub(crate) struct ExpectedStoreSave {
    collection: Option<SmolStr>,
    tuple: Option<Vec<SmolStr>>,
}

pub(crate) fn begin_expected_store_from_type(
    ctx: &mut LowerCtx,
    ty: Option<&syx_ast::TypeExpr>,
) -> ExpectedStoreSave {
    let save = ExpectedStoreSave {
        collection: ctx.expected_collection_ty.clone(),
        tuple: ctx.expected_tuple_elem_tys.clone(),
    };
    if let Some(ty) = ty {
        if let Some(name) = crate::mir_module_index::mir_type_expr_name(ty) {
            if crate::mir_module_index::type_name_is_collection(name.as_str()) {
                ctx.expected_collection_ty = Some(name);
            }
        }
        if let Some(elems) = crate::mir_module_index::tuple_elem_type_names(ty) {
            ctx.expected_tuple_elem_tys = Some(elems);
        }
    }
    save
}

pub(crate) fn begin_expected_store_from_name(
    ctx: &mut LowerCtx,
    name: Option<&str>,
    tuple_elems: Option<Vec<SmolStr>>,
) -> ExpectedStoreSave {
    let save = ExpectedStoreSave {
        collection: ctx.expected_collection_ty.clone(),
        tuple: ctx.expected_tuple_elem_tys.clone(),
    };
    if let Some(name) = name {
        if crate::mir_module_index::type_name_is_collection(name) {
            ctx.expected_collection_ty = Some(SmolStr::new(name));
        }
    }
    if tuple_elems.is_some() {
        ctx.expected_tuple_elem_tys = tuple_elems;
    }
    save
}

pub(crate) fn end_expected_store(ctx: &mut LowerCtx, save: ExpectedStoreSave) {
    ctx.expected_collection_ty = save.collection;
    ctx.expected_tuple_elem_tys = save.tuple;
}

pub(crate) fn record_local_store_types(
    ctx: &mut LowerCtx,
    name: &SmolStr,
    ty: Option<&syx_ast::TypeExpr>,
) {
    let Some(ty) = ty else {
        return;
    };
    if let Some(elems) = crate::mir_module_index::tuple_elem_type_names(ty) {
        ctx.local_tuple_elem_types.insert(name.clone(), elems);
    }
    if let Some(params) = crate::mir_module_index::function_param_type_names(ty) {
        ctx.local_fn_param_types.insert(name.clone(), params);
    }
}

pub(crate) fn emit_param_integer_narrows(
    params: &[syx_ast::Param],
    ctx: &mut LowerCtx,
    block: u32,
) {
    for param in params {
        let Some(to_ty) = param
            .ty
            .as_ref()
            .and_then(crate::mir_module_index::mir_type_expr_name)
        else {
            continue;
        };
        let Some(to_k) = from_type_name(to_ty.as_str()) else {
            continue;
        };
        let fallback = if is_unsigned(to_k) {
            syx_stdlib::NumericKind::UInt
        } else {
            syx_stdlib::NumericKind::Int
        };
        if !is_integer_narrowing(fallback, to_k) {
            continue;
        }
        let Some(&slot) = ctx.locals.get(&param.name) else {
            continue;
        };
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(slot),
                span: None,
            },
        );
        emit_integer_narrow_to_type_if_needed(None, to_ty.as_str(), slot, ctx, block);
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(slot),
                span: None,
            },
        );
    }
}

pub(crate) fn emit_integer_numeric_cast_if_needed(
    from_ty: &str,
    to_ty: &str,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    let Some(from_k) = from_type_name(from_ty) else {
        return false;
    };
    let Some(to_k) = from_type_name(to_ty) else {
        return false;
    };
    if !is_integer(from_k) || !is_integer(to_k) {
        return false;
    }
    let from_r = resolve_alias(from_k);
    let to_r = resolve_alias(to_k);
    if from_r == to_r {
        return false;
    }
    if !is_integer_narrowing(from_k, to_k) && !is_implicit_convertible(from_k, to_k) {
        return false;
    }
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::NumericCast {
                from: from_r.to_byte(),
                to: to_r.to_byte(),
            },
            span: None,
        },
    );
    true
}

pub(crate) fn binary_numeric_kind(left: &Expr, right: &Expr, ctx: &LowerCtx) -> u8 {
    let lk = infer_expr_init_type(left, ctx).and_then(|n| from_type_name(n.as_str()));
    let rk = infer_expr_init_type(right, ctx).and_then(|n| from_type_name(n.as_str()));
    match (lk, rk) {
        (Some(a), Some(b)) => widen_for_binary(a, b).unwrap_or(PLATFORM_INT).to_byte(),
        (Some(a), None) => resolve_alias(a).to_byte(),
        (None, Some(b)) => resolve_alias(b).to_byte(),
        (None, None) => PLATFORM_INT.to_byte(),
    }
}

pub(crate) fn unary_numeric_kind(expr: &Expr, ctx: &LowerCtx) -> u8 {
    infer_expr_init_type(expr, ctx)
        .and_then(|n| from_type_name(n.as_str()))
        .map(|k| resolve_alias(k).to_byte())
        .unwrap_or(PLATFORM_INT.to_byte())
}

pub(crate) fn emit_float_to_int_numeric_cast_if_needed(
    from_ty: &str,
    to_ty: &str,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) -> bool {
    let Some(from_k) = from_type_name(from_ty) else {
        return false;
    };
    let Some(to_k) = from_type_name(to_ty) else {
        return false;
    };
    if !is_float(from_k) || !is_integer(to_k) {
        return false;
    }
    let from_r = resolve_alias(from_k);
    let to_r = resolve_alias(to_k);
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::NumericCast {
                from: from_r.to_byte(),
                to: to_r.to_byte(),
            },
            span: None,
        },
    );
    true
}
