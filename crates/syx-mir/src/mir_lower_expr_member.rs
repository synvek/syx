//! SYX MIR top-level `Expr::Member` lowering.
//! Extracted in S2-I175 (zero semantics; crate-private).

use crate::class_name_from_mangled;
use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_types::{MirInstr, MirOp};
use crate::{
    collection_method_mir_op, expr_is_array_like, expr_is_dict_like, expr_is_set_like,
    expr_is_string_like, extension_call_op, infer_object_type_name, is_hosted_collection_method,
    is_static_type_member_call, method_id_mir_op, tuple_labels_for_expr, type_name_dispatch_base,
};
use smol_str::SmolStr;
use syx_ast::Expr;
use syx_stdlib::{
    lookup_array_method, lookup_dict_method, lookup_set_method, lookup_string_method,
};

fn expr_type_path(expr: &Expr) -> Option<SmolStr> {
    match expr {
        Expr::Ident { name, .. } => Some(name.clone()),
        Expr::Member { object, name, .. }
            if name.chars().next().is_some_and(|c| c.is_uppercase()) =>
        {
            let base = expr_type_path(object)?;
            Some(SmolStr::new(format!("{base}_{name}")))
        }
        _ => None,
    }
}

/// Resolve bare nested enum names inside `Outer` methods (`Kind` → `Outer_Kind`).
fn resolve_enum_type_name(name: &SmolStr, ctx: &LowerCtx) -> SmolStr {
    if ctx.module.enum_classes.contains(name) || ctx.module.final_classes.contains(name) {
        return name.clone();
    }
    if let Some(outer) = class_name_from_mangled(ctx.func_name.as_str()) {
        let nested = SmolStr::new(format!("{outer}_{name}"));
        if ctx.module.enum_classes.contains(&nested) || ctx.module.final_classes.contains(&nested)
        {
            return nested;
        }
    }
    name.clone()
}

pub(crate) fn lower_expr_member(
    object: &Box<Expr>,
    name: &SmolStr,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
) {
    // ForceUnwrap / optional joins move `active_block`; emits must follow.
    let mut block = block;
    if let Some(raw_enum_name) = expr_type_path(object) {
        let enum_name = resolve_enum_type_name(&raw_enum_name, ctx);
        if (ctx.module.enum_classes.contains(&enum_name)
            || ctx.module.final_classes.contains(&enum_name))
            && ctx
                .module
                .enum_case_tags
                .contains_key(&(enum_name.clone(), name.clone()))
        {
            let init_fn = SmolStr::new(format!("{enum_name}_{name}_init"));
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::Call(init_fn),
                    span: None,
                },
            );
            return;
        }
    }
    // G2: `return .green` parses as `Self.green`; resolve Self from the function return type.
    if matches!(object.as_ref(), Expr::Ident { name, .. } if name.as_str() == "Self") {
        let resolved = ctx
            .module
            .function_returns
            .get(&ctx.func_name)
            .cloned()
            .or_else(|| class_name_from_mangled(ctx.func_name.as_str()));
        if let Some(type_name) = resolved {
            if ctx
                .module
                .enum_case_tags
                .contains_key(&(type_name.clone(), name.clone()))
            {
                let init_fn = SmolStr::new(format!("{type_name}_{name}_init"));
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(init_fn),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Expr::Ident {
        name: type_name, ..
    } = object.as_ref()
    {
        if let Some((global_name, _)) = ctx.module.static_var_global(type_name, name) {
            if let Some(slot) = ctx.global_slot(&global_name) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::LoadGlobal(slot),
                        span: None,
                    },
                );
                return;
            }
        }
        // Type-level `Type.prop` for `@static __get_prop` (static let / computed get).
        // Do not lower `Type` as a value — that yields Unknown variable.
        if is_static_type_member_call(object, ctx) {
            let get_method = syx_ast::var_global_getter_method(name);
            let getter_fn = SmolStr::new(format!("{type_name}_{get_method}"));
            let has_local_getter = ctx
                .module
                .property_getters
                .contains(&(type_name.clone(), name.clone()));
            let has_static_getter = ctx
                .module
                .static_class_methods
                .contains(&(type_name.clone(), get_method.clone()));
            let has_merged_getter = ctx.module.callable_extensions.contains(&getter_fn);
            if has_local_getter || has_static_getter || has_merged_getter {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(getter_fn),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    // G4: `st().sum` — unlabeled `(6, 3)` stores index keys; map the declared label.
    if let Some(labels) = tuple_labels_for_expr(object, ctx) {
        if let Some(idx) = labels.iter().position(|label| label.as_ref() == Some(name)) {
            lower_expr(object, dest, ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(idx.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::FieldGet,
                    span: None,
                },
            );
            return;
        }
    }
    // Class methods keep untyped `self`; recover the owning type from the mangled name
    // so stored fields like `Counter.count` win over `Object.count` / Array.count.
    let member_type_name = infer_object_type_name(object, ctx).or_else(|| {
        matches!(object.as_ref(), Expr::Ident { name, .. } if name.as_str() == "self")
            .then(|| class_name_from_mangled(ctx.func_name.as_str()))
            .flatten()
    });
    if let Some(type_name) = member_type_name.as_ref() {
        if let Some(getter) = ctx.module.property_getter_fn(type_name, name) {
            // Instance computed get needs the receiver; type-level handled above.
            if !is_static_type_member_call(object, ctx) {
                let method = syx_ast::var_global_getter_method(name);
                let base = type_name_dispatch_base(type_name);
                // VM Call re-resolves `Base___get_label`; JIT/WASM need the
                // instance vtable slot so `let b: Base = Derived()` prints the override.
                if ctx
                    .module
                    .class_vtables
                    .get(&base)
                    .is_some_and(|vt| vt.contains_key(&method))
                {
                    // Keep the receiver on the stack. A StoreLocal here is inlined
                    // into `main` without raising `local_count` (MIR011).
                    lower_expr(object, ctx.fresh_reg(), ctx, block);
                    block = ctx.active_block;
                    if !matches!(object.as_ref(), Expr::Ident { .. }) {
                        ctx.emit_unwrap_syx_ref(block);
                    }
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::Dup,
                            span: None,
                        },
                    );
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::ConstStr(format!("__vtable_{method}")),
                            span: None,
                        },
                    );
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: Some(dest),
                            op: MirOp::FieldGet,
                            span: None,
                        },
                    );
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: Some(dest),
                            op: MirOp::CallIndirect(1),
                            span: None,
                        },
                    );
                    return;
                }
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(getter),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Expr::Ident {
        name: type_name, ..
    } = object.as_ref()
    {
        if ctx
            .module
            .extension_methods
            .contains(&(type_name.clone(), name.clone()))
        {
            let ext_fn = SmolStr::new(format!("{type_name}_{name}"));
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::Call(ext_fn),
                    span: None,
                },
            );
            return;
        }
        let nested_ty = SmolStr::new(format!("{type_name}_{name}"));
        if ctx.module.class_types.contains_key(&nested_ty)
            && !ctx.module.enum_classes.contains(&nested_ty)
            && !ctx.module.final_classes.contains(&nested_ty)
        {
            let init_fn = SmolStr::new(format!("{nested_ty}_init"));
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::Call(init_fn),
                    span: None,
                },
            );
            return;
        }
        if ctx.module.enum_classes.contains(type_name)
            || ctx.module.final_classes.contains(type_name)
        {
            let init_fn = SmolStr::new(format!("{type_name}_{name}_init"));
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::Call(init_fn),
                    span: None,
                },
            );
            return;
        }
    }
    if name == "description" {
        if let Some(type_name) = infer_object_type_name(object, ctx) {
            if ctx.module.dataclass_names.contains(&type_name) {
                lower_expr(object, dest, ctx, block);
                block = ctx.active_block;
                // Protocol / user `description` wins over structural `{T}_describe`.
                let desc_fn = if ctx.module.prefers_description_method(&type_name) {
                    SmolStr::new(format!("{type_name}_description"))
                } else {
                    SmolStr::new(format!("{type_name}_describe"))
                };
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(desc_fn),
                        span: None,
                    },
                );
                return;
            }
            let base = type_name_dispatch_base(&type_name);
            if ctx
                .module
                .extension_methods
                .contains(&(base.clone(), SmolStr::new("description")))
            {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: extension_call_op(&base, "description", ctx),
                        span: None,
                    },
                );
                return;
            }
            // description requires Core extension for builtins (dataclass unchanged above).
        }
    }
    if name == "description" && expr_is_array_like(object, ctx) {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        block = ctx.active_block;
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: collection_method_mir_op("Array", "description", ctx),
                span: None,
            },
        );
        return;
    }
    if name == "debugDescription" && expr_is_array_like(object, ctx) {
        lower_expr(object, ctx.fresh_reg(), ctx, block);
        block = ctx.active_block;
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: collection_method_mir_op("Array", "debugDescription", ctx),
                span: None,
            },
        );
        return;
    }
    if name == "debugDescription" {
        if let Some(type_name) = infer_object_type_name(object, ctx) {
            let base = type_name_dispatch_base(&type_name);
            if ctx
                .module
                .extension_methods
                .contains(&(base.clone(), SmolStr::new("debugDescription")))
            {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: extension_call_op(&base, "debugDescription", ctx),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if name == "copy" {
        if let Some(type_name) = infer_object_type_name(object, ctx) {
            if ctx.module.dataclass_names.contains(&type_name) {
                lower_expr(object, dest, ctx, block);
                block = ctx.active_block;
                let copy_fn = SmolStr::new(format!("{type_name}_copy"));
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(copy_fn),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if expr_is_string_like(object, ctx) {
        if let Some(method) = lookup_string_method(name) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: method_id_mir_op(method, "String", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
    }
    if expr_is_array_like(object, ctx) {
        if is_hosted_collection_method("Array", name.as_str()) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: collection_method_mir_op("Array", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
        if let Some(method) = lookup_array_method(name) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: method_id_mir_op(method, "Array", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
    }
    if expr_is_set_like(object, ctx) {
        if is_hosted_collection_method("Set", name.as_str()) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: collection_method_mir_op("Set", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
        if let Some(method) = lookup_set_method(name) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: method_id_mir_op(method, "Set", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
    }
    if expr_is_dict_like(object, ctx) {
        let is_object = infer_object_type_name(object, ctx)
            .is_some_and(|t| type_name_dispatch_base(&t).as_str() == "Object");
        let shared_bag_op = lookup_dict_method(name).is_some()
            || is_hosted_collection_method("Dictionary", name.as_str())
            || matches!(name.as_str(), "description" | "debugDescription");
        if !is_object || shared_bag_op {
            if name == "description" || name == "debugDescription" {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: collection_method_mir_op("Dictionary", name.as_str(), ctx),
                        span: None,
                    },
                );
                return;
            }
            if is_hosted_collection_method("Dictionary", name.as_str()) {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: collection_method_mir_op("Dictionary", name.as_str(), ctx),
                        span: None,
                    },
                );
                return;
            }
            if let Some(method) = lookup_dict_method(name) {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: method_id_mir_op(method, "Dictionary", name.as_str(), ctx),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Some(type_name) = infer_object_type_name(object, ctx) {
        let base = type_name_dispatch_base(&type_name);
        if ctx.module.protocol_names.contains(&base) {
            let getter = SmolStr::new(format!("__get_{name}"));
            let method = if ctx
                .module
                .protocol_methods
                .get(&base)
                .is_some_and(|ms| ms.iter().any(|m| m == name))
            {
                Some(name.clone())
            } else if ctx
                .module
                .protocol_methods
                .get(&base)
                .is_some_and(|ms| ms.iter().any(|m| m == &getter))
            {
                Some(getter)
            } else {
                None
            };
            if let Some(method) = method {
                // Existential property/method: load `__witness_P_m` and call it.
                // The `{P}_{m}` stub returns nil and drops the requirement.
                let recv_slot =
                    ctx.alloc_local(&SmolStr::new(format!("__witness_recv_{}", ctx.next_reg)));
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(recv_slot),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(recv_slot),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(recv_slot),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr(format!("__witness_{base}_{method}")),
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
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::CallIndirect(1),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    // R-35: do not steal stored fields like `Counter.count` via Array/String
    // method-name fallbacks (those only apply to collection-typed receivers).
    let stored_field_shadow = member_type_name
        .as_ref()
        .is_some_and(|t| ctx.module.has_own_stored_field(t, name));
    if !stored_field_shadow {
        let typed_non_array = expr_is_string_like(object, ctx)
            || member_type_name.as_ref().is_some_and(|t| {
                let base = type_name_dispatch_base(t);
                base.as_str() != "Array" && !base.as_str().starts_with("Array<")
            });
        if !typed_non_array {
            if let Some(method) = lookup_array_method(name) {
                lower_expr(object, ctx.fresh_reg(), ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: method_id_mir_op(method, "Array", name.as_str(), ctx),
                        span: None,
                    },
                );
                return;
            }
        }
        if let Some(method) = lookup_string_method(name) {
            lower_expr(object, ctx.fresh_reg(), ctx, block);
            block = ctx.active_block;
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: method_id_mir_op(method, "String", name.as_str(), ctx),
                    span: None,
                },
            );
            return;
        }
    }
    // Enum `.rawValue` is the declared raw literal (`"R"` / `1`), stored beside `tag`.
    if name == "rawValue" {
        if let Some(type_name) = infer_object_type_name(object, ctx) {
            if ctx.module.enum_classes.contains(&type_name) {
                lower_expr(object, dest, ctx, block);
                block = ctx.active_block;
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr("rawValue".into()),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::FieldGet,
                        span: None,
                    },
                );
                return;
            }
        }
    }
    lower_expr(object, dest, ctx, block);
    block = ctx.active_block;
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::ConstStr(name.to_string()),
            span: None,
        },
    );
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::FieldGet,
            span: None,
        },
    );
}
