//! SYX MIR `Expr::Call` Ident-callee lowering (bounded Call sub-face).
//! Extracted in S2-I173 (zero semantics; crate-private).

use crate::lower_expr;
use crate::mir_lower_ctx::LowerCtx;
use crate::mir_lower_type_members::merged_class_fields;
use crate::mir_module_index::FieldDefaultLit;
use crate::mir_types::{MirInstr, MirOp};
use crate::{
    expr_as_i32_literal, expr_is_string_like, infer_expr_init_type, service_resolve_type_name,
    simd_element_from_array_arg, simd_element_from_reduce_arg, simd_reduce_add_shape,
    type_arg_from_expr,
};
use smol_str::SmolStr;
use syx_ast::{CallArg, Expr};
use syx_mono::mangle_name;
use syx_stdlib::{
    from_type_name, host_fn_id_by_name, host_fn_index, host_fn_index_by_name, is_float, is_integer,
    resolve_alias, HostFnId,
};

/// Unqualified nested type constructor in the enclosing nominal type
/// (`Inner()` → `Outer_Inner`). A known top-level type or local keeps its name.
fn resolve_nested_ctor(name: &SmolStr, ctx: &LowerCtx) -> Option<SmolStr> {
    if ctx.locals.contains_key(name) || ident_names_known_type(name, ctx) {
        return None;
    }
    let outer = enclosing_nominal_type(ctx)?;
    let nested = SmolStr::new(format!("{outer}_{name}"));
    if ident_names_known_type(&nested, ctx) {
        Some(nested)
    } else {
        None
    }
}

fn ident_names_known_type(name: &SmolStr, ctx: &LowerCtx) -> bool {
    ctx.module.dataclass_names.contains(name)
        || ctx.module.class_types.contains_key(name)
        || ctx.module.actor_types.contains(name)
        || ctx.module.enum_classes.contains(name)
}

/// Pad an omitted field: foldable literal, else lower the stored default expr (`B()`).
pub(crate) fn emit_omitted_field_default(
    ctx: &mut LowerCtx,
    block: u32,
    type_name: &SmolStr,
    field: &SmolStr,
) {
    if let Some(lit) = ctx.module.lookup_field_default(type_name, field) {
        emit_field_default_lit(ctx, block, &lit);
        return;
    }
    if let Some(expr) = ctx.module.lookup_field_default_expr(type_name, field) {
        let r = ctx.fresh_reg();
        lower_expr(&expr, r, ctx, block);
        return;
    }
    crate::mir_nil::emit_nil(ctx, block, None);
}

/// Push a field-default literal onto the MIR stack (memberwise / empty-init pads).
pub(crate) fn emit_field_default_lit(ctx: &mut LowerCtx, block: u32, lit: &FieldDefaultLit) {
    match lit {
        FieldDefaultLit::Int(v) => {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstI32(*v as i32),
                    span: None,
                },
            );
        }
        FieldDefaultLit::Bool(b) => {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstBool(*b),
                    span: None,
                },
            );
        }
        FieldDefaultLit::Str(s) => {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(s.clone()),
                    span: None,
                },
            );
        }
        FieldDefaultLit::Num { kind, bits } => {
            let r = ctx.fresh_reg();
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(r),
                    op: MirOp::ConstNumeric {
                        kind: *kind,
                        bits: *bits,
                    },
                    span: None,
                },
            );
        }
        FieldDefaultLit::Array(elems) => {
            for el in elems {
                emit_field_default_lit(ctx, block, el);
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ArrayBuild(elems.len() as u32),
                    span: None,
                },
            );
        }
        FieldDefaultLit::Dict(entries) => {
            for (key, val) in entries {
                emit_field_default_lit(ctx, block, val);
                emit_field_default_lit(ctx, block, key);
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::DictBuild(entries.len() as u32),
                    span: None,
                },
            );
        }
    }
}

pub(crate) fn lower_expr_call_ident(
    callee: &Expr,
    name: &SmolStr,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
    lower_args_early: bool,
    unbox_targets: Vec<(SmolStr, u32)>,
    call_key: (u32, u32),
) {
    // Semantic analysis accepts `Inner()` inside `Outer`, but the AST still
    // says `Inner`. Call-binding spans collide across imported modules, so
    // resolve the nested constructor from the enclosing type instead.
    let resolved_name = resolve_nested_ctor(name, ctx);
    let name = resolved_name.as_ref().unwrap_or(name);
    // Builtin `Set` is `Value::Set`, not a class instance.
    // Empty `Set()` must lower like `[]` under `: Set<T>` → SetBuild(0).
    if name.as_str() == "Set" && args.is_empty() {
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::SetBuild(0),
                span: None,
            },
        );
        return;
    }
    if name == "print" {
        // P0a: args like `??` / `!` / `?.` split CFG — continue from active_block.
        let mut block = block;
        if !lower_args_early {
            for arg in args {
                let r = ctx.fresh_reg();
                lower_expr(&arg.value, r, ctx, block);
                block = ctx.active_block;
                // Print each argument as it is evaluated so `print(a, b)` keeps
                // source order. Printing after every argument is lowered would
                // pop the stack in reverse.
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::Print,
                        span: None,
                    },
                );
            }
        } else {
            block = ctx.active_block;
            // ArgsEarly leaves arguments on the stack left-to-right, so the last
            // argument is on top. Spill, then print in source order.
            let slots = spill_prelowered_args(ctx, block, args.len());
            for slot in slots {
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
                        op: MirOp::Print,
                        span: None,
                    },
                );
            }
        }
        // Print consumes each argument and pushes nothing. The call is still an
        // expression, so yield Nil — otherwise `Stmt::Expr` Pop underflows (MIR024)
        // when `@Around` advice is a `print(...)` expression rather than `Stmt::Print`.
        crate::mir_nil::emit_nil(ctx, block, Some(dest));
        ctx.active_block = block;
        return;
    }
    // Free Int `min`/`max` → existing numeric hosts (`__syx_int_min` / `__syx_int_max`).
    if matches!(name.as_str(), "min" | "max")
        && args.len() == 2
        && !ctx.module.function_params.contains_key(name)
        && !ctx.module.generic_templates.contains(name)
    {
        let host = if name.as_str() == "min" {
            "__syx_int_min"
        } else {
            "__syx_int_max"
        };
        if let Some(idx) = host_fn_index_by_name(host) {
            if !lower_args_early {
                for arg in args {
                    lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
                }
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::CallHost(idx),
                    span: None,
                },
            );
            return;
        }
    }
    if name == "reflect" {
        if let Some(arg) = args.first() {
            if let Expr::TypeSelf { type_name, .. } = &arg.value {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr(type_name.to_string()),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::CallHost(host_fn_index(HostFnId::ReflectType)),
                        span: None,
                    },
                );
                return;
            }
        }
    }
    if let Some(host_id) = host_fn_id_by_name(name) {
        if host_id == HostFnId::SimdShuffle && args.len() == 2 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            let mode = expr_as_i32_literal(&args[1].value).unwrap_or(0);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdShuffle { mode },
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Shuffle && args.len() == 2 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            let mode = expr_as_i32_literal(&args[1].value).unwrap_or(0);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Shuffle { mode },
                    span: None,
                },
            );
            return;
        }
        if matches!(
            host_id,
            HostFnId::SimdAnd
                | HostFnId::SimdOr
                | HostFnId::SimdXor
                | HostFnId::SimdShl
                | HostFnId::SimdShr
                | HostFnId::SimdMin
                | HostFnId::SimdMax
                | HostFnId::SimdF32Add
                | HostFnId::SimdF32Sub
                | HostFnId::SimdF32Mul
                | HostFnId::SimdF32Div
                | HostFnId::SimdF64Add
                | HostFnId::SimdF64Sub
                | HostFnId::SimdF64Mul
                | HostFnId::SimdF64Div
                | HostFnId::SimdI16Add
                | HostFnId::SimdI16Sub
                | HostFnId::SimdI16Mul
                | HostFnId::SimdI8Add
                | HostFnId::SimdI8Sub
                | HostFnId::SimdI8Mul
                | HostFnId::SimdI8And
                | HostFnId::SimdI8Or
                | HostFnId::SimdI8Xor
                | HostFnId::SimdI8Min
                | HostFnId::SimdI8Max
                | HostFnId::SimdI8UMin
                | HostFnId::SimdI8UMax
                | HostFnId::SimdI8Eq
                | HostFnId::SimdI8Ne
                | HostFnId::SimdI8Le
                | HostFnId::SimdI8Ge
                | HostFnId::SimdI8AvgrU
                | HostFnId::SimdI8Popcnt
                | HostFnId::SimdI8Bitmask
                | HostFnId::SimdI8AllTrue
                | HostFnId::SimdI8AnyTrue
                | HostFnId::SimdI8Lt
                | HostFnId::SimdI8Gt
                | HostFnId::SimdI8AddSat
                | HostFnId::SimdI8SubSat
                | HostFnId::SimdI8Shl
                | HostFnId::SimdI8Shr
                | HostFnId::SimdI64Add
        ) && args.len() == 2
        {
            let v_reg = dest;
            if ctx.next_reg <= dest + 1 {
                ctx.next_reg = dest + 2;
            }
            let a_reg = dest + 1;
            lower_expr(&args[0].value, v_reg, ctx, block);
            if let Some(n) = expr_as_i32_literal(&args[1].value) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(a_reg),
                        op: MirOp::ConstI32(n),
                        span: None,
                    },
                );
            } else {
                lower_expr(&args[1].value, a_reg, ctx, block);
            }
            let mir_op = match host_id {
                HostFnId::SimdAnd => MirOp::SimdAnd,
                HostFnId::SimdOr => MirOp::SimdOr,
                HostFnId::SimdXor => MirOp::SimdXor,
                HostFnId::SimdShl => MirOp::SimdShl,
                HostFnId::SimdShr => MirOp::SimdShr,
                HostFnId::SimdMin => MirOp::SimdMin,
                HostFnId::SimdMax => MirOp::SimdMax,
                HostFnId::SimdF32Add => MirOp::SimdF32Add,
                HostFnId::SimdF32Sub => MirOp::SimdF32Sub,
                HostFnId::SimdF32Mul => MirOp::SimdF32Mul,
                HostFnId::SimdF32Div => MirOp::SimdF32Div,
                HostFnId::SimdF64Add => MirOp::SimdF64Add,
                HostFnId::SimdF64Sub => MirOp::SimdF64Sub,
                HostFnId::SimdF64Mul => MirOp::SimdF64Mul,
                HostFnId::SimdF64Div => MirOp::SimdF64Div,
                HostFnId::SimdI16Add => MirOp::SimdI16Add,
                HostFnId::SimdI16Sub => MirOp::SimdI16Sub,
                HostFnId::SimdI16Mul => MirOp::SimdI16Mul,
                HostFnId::SimdI8Add => MirOp::SimdI8Add,
                HostFnId::SimdI8Sub => MirOp::SimdI8Sub,
                HostFnId::SimdI8Mul => MirOp::SimdI8Mul,
                HostFnId::SimdI8And => MirOp::SimdI8And,
                HostFnId::SimdI8Or => MirOp::SimdI8Or,
                HostFnId::SimdI8Xor => MirOp::SimdI8Xor,
                HostFnId::SimdI8Min => MirOp::SimdI8Min,
                HostFnId::SimdI8Max => MirOp::SimdI8Max,
                HostFnId::SimdI8UMin => MirOp::SimdI8UMin,
                HostFnId::SimdI8UMax => MirOp::SimdI8UMax,
                HostFnId::SimdI8Eq => MirOp::SimdI8Eq,
                HostFnId::SimdI8Ne => MirOp::SimdI8Ne,
                HostFnId::SimdI8Le => MirOp::SimdI8Le,
                HostFnId::SimdI8Ge => MirOp::SimdI8Ge,
                HostFnId::SimdI8AvgrU => MirOp::SimdI8AvgrU,
                HostFnId::SimdI8Lt => MirOp::SimdI8Lt,
                HostFnId::SimdI8Gt => MirOp::SimdI8Gt,
                HostFnId::SimdI8AddSat => MirOp::SimdI8AddSat,
                HostFnId::SimdI8SubSat => MirOp::SimdI8SubSat,
                HostFnId::SimdI8Shl => MirOp::SimdI8Shl,
                HostFnId::SimdI8Shr => MirOp::SimdI8Shr,
                HostFnId::SimdI64Add => MirOp::SimdI64Add,
                _ => unreachable!(),
            };
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: mir_op,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Not && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Not,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Abs && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Abs,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Neg && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Neg,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Popcnt && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Popcnt,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Bitmask && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Bitmask,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8AllTrue && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8AllTrue,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8AnyTrue && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8AnyTrue,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Extract && args.len() == 2 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            if let Some(n) = expr_as_i32_literal(&args[1].value) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstI32(n),
                        span: None,
                    },
                );
            } else {
                lower_expr(&args[1].value, ctx.fresh_reg(), ctx, block);
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Extract,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdI8Replace && args.len() == 3 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            if let Some(n) = expr_as_i32_literal(&args[1].value) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstI32(n),
                        span: None,
                    },
                );
            } else {
                lower_expr(&args[1].value, ctx.fresh_reg(), ctx, block);
            }
            lower_expr(&args[2].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdI8Replace,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdNot && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdNot,
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdReduceAdd && args.len() == 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            let (lanes, mut element) = simd_reduce_add_shape(callee, ctx.func_name.as_str());
            if let Some(inferred) = simd_element_from_reduce_arg(&args[0].value, ctx) {
                element = inferred;
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdReduceAdd { lanes, element },
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdLoadFromArray && args.len() >= 1 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            let lanes = args
                .get(2)
                .and_then(|a| expr_as_i32_literal(&a.value))
                .unwrap_or(4) as u8;
            let element = simd_element_from_array_arg(args, ctx);
            let element = if lanes == 2 && element == syx_stdlib::NumericKind::I32.to_byte() {
                // Bare SIMD2 defaults to f64 when element cannot be inferred.
                syx_stdlib::NumericKind::F64.to_byte()
            } else if lanes == 8 {
                syx_stdlib::NumericKind::I16.to_byte()
            } else if lanes == 16 {
                // free-call `__syx_simd_load_from_array(..., 16)` → i8x16.
                syx_stdlib::NumericKind::I8.to_byte()
            } else {
                element
            };
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdLoad { lanes, element },
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::SimdStoreToArray && args.len() >= 3 {
            lower_expr(&args[0].value, ctx.fresh_reg(), ctx, block);
            lower_expr(&args[2].value, ctx.fresh_reg(), ctx, block);
            let lanes = args
                .get(3)
                .and_then(|a| expr_as_i32_literal(&a.value))
                .map(|n| n as u8)
                .unwrap_or(4);
            let element = if lanes == 2 {
                let inferred = simd_element_from_array_arg(args, ctx);
                if inferred == syx_stdlib::NumericKind::I32.to_byte() {
                    syx_stdlib::NumericKind::F64.to_byte()
                } else {
                    inferred
                }
            } else if lanes == 8 {
                syx_stdlib::NumericKind::I16.to_byte()
            } else if lanes == 16 {
                syx_stdlib::NumericKind::I8.to_byte()
            } else {
                simd_element_from_array_arg(args, ctx)
            };
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::SimdStore { lanes, element },
                    span: None,
                },
            );
            return;
        }
        if host_id == HostFnId::ServiceResolve
            || matches!(
                callee,
                Expr::Ident { name, .. } if name.as_str() == "resolve"
            )
        {
            if let Some(type_name) = service_resolve_type_name(callee, args, ctx, Some(call_key)) {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr(type_name.to_string()),
                        span: None,
                    },
                );
                let host = if matches!(
                    callee,
                    Expr::Ident { name, .. } if name.as_str() == "resolve"
                ) {
                    host_fn_index(HostFnId::ServiceResolveDynamic)
                } else {
                    host_fn_index(host_id)
                };
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::CallHost(host),
                        span: None,
                    },
                );
                return;
            }
        }
        for arg in args {
            lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
        }
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(host_fn_index(host_id)),
                span: None,
            },
        );
        return;
    }
    if let Some(idx) = host_fn_index_by_name(name) {
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(idx),
                span: None,
            },
        );
        return;
    }
    // R-32: `Int(String)` → CallHost(IntFromString); do not Call(Int_init).
    if name.as_str() == "Int" && args.len() == 1 && expr_is_string_like(&args[0].value, ctx) {
        if !lower_args_early {
            let r = ctx.fresh_reg();
            lower_expr(&args[0].value, r, ctx, block);
        }
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(host_fn_index(HostFnId::IntFromString)),
                span: None,
            },
        );
        return;
    }
    // M19: `String(format: fmt, …)` → CallHost(StringFormat) with args Array.
    if name.as_str() == "String" && args.first().and_then(|a| a.label.as_deref()) == Some("format")
    {
        let rest = args.len().saturating_sub(1);
        if !lower_args_early {
            for arg in args {
                let r = ctx.fresh_reg();
                lower_expr(&arg.value, r, ctx, block);
            }
        }
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ArrayBuild(rest as u32),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(host_fn_index(HostFnId::StringFormat)),
                span: None,
            },
        );
        return;
    }
    // `String(i)` / `String(1)` converts via value description. The String class
    // ctor installs a Comparable witness (`String_compare`) that is not a callee.
    if name.as_str() == "String" && args.len() == 1 {
        if !lower_args_early {
            let r = ctx.fresh_reg();
            lower_expr(&args[0].value, r, ctx, block);
        }
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::CallHost(host_fn_index(HostFnId::ValueDescription)),
                span: None,
            },
        );
        return;
    }
    // `Double(3)` / `Int(3.5)` are numeric conversions, not Comparable
    // witnesses (`Double_compare`) and not `{Type}_init` object ctors.
    if emit_numeric_ctor_cast(name, args, dest, ctx, block, lower_args_early) {
        return;
    }
    // A local closure named like a prelude type (`add`) is a value call, not `{Type}_init`.
    let local_value_call = ctx.locals.contains_key(name);
    if !local_value_call
        && (ctx.module.dataclass_names.contains(name)
            || ctx.module.actor_types.contains(name)
            || ctx.module.class_types.contains_key(name))
    {
        // R-35: Ident `Type(...)` is classified ArgsEarly (non-Member), which
        // skips the empty-args pre-pass — still pad memberwise defaults here.
        // P0c D7: synthetic class `_init` arity = merged_class_fields; call-site
        // must pad the same list via lookup_field_default (U-38). Explicit
        // `init() {}` stays 0-arg Call (body pads). Explicit designated init
        // keeps the prior own-field / labeled-arg path.
        let is_class_or_actor =
            ctx.module.class_types.contains_key(name) || ctx.module.actor_types.contains(name);
        let zero_arg_explicit = ctx.module.class_zero_arg_init.contains(name);
        let synthetic_memberwise =
            is_class_or_actor && !ctx.module.class_explicit_init.contains(name);

        if zero_arg_explicit {
            // `init() {}`: Call expects 0; defaults applied inside lower_class_init.
        } else if synthetic_memberwise {
            // P0c D7 / synthetic `_init`: pad merged fields.
            let fields = merged_class_fields(&ctx.module, name);
            if !fields.is_empty() {
                for field in &fields {
                    let arg = args
                        .iter()
                        .find(|a| a.label.as_deref() == Some(field.as_str()))
                        .or_else(|| {
                            let idx = fields.iter().position(|f| f == field)?;
                            args.get(idx).filter(|a| a.label.is_none())
                        });
                    if let Some(arg) = arg {
                        if !lower_args_early {
                            let r = ctx.fresh_reg();
                            lower_expr(&arg.value, r, ctx, block);
                        }
                    } else {
                        emit_omitted_field_default(ctx, block, name, field);
                    }
                }
            } else if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
                }
            }
        } else if (is_class_or_actor || ctx.module.dataclass_names.contains(name))
            && ctx.module.class_explicit_init.contains(name)
        {
            // P0d: designated `init(...)` arity = params, not stored fields.
            // Field-pad here drained the wrong stack top into locals (R003).
            // Structs with `init` use the same explicit arity; memberwise pad
            // would call the user initializer with the wrong argument list.
            if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
                }
            }
        } else {
            // Dataclass / memberwise: pad by fields.
            let mut fields = ctx
                .module
                .dataclass_fields
                .get(name)
                .cloned()
                .unwrap_or_default();
            if fields.is_empty() {
                for (ty, field) in ctx.module.dataclass_field_defaults.keys() {
                    if ty == name && !fields.iter().any(|f| f == field) {
                        fields.push(field.clone());
                    }
                }
                if let Some(m) = ctx.module.class_field_types.get(name) {
                    for field in m.keys() {
                        if !fields.iter().any(|f| f == field) {
                            fields.push(field.clone());
                        }
                    }
                }
            }
            if !fields.is_empty() {
                for field in &fields {
                    let arg = args
                        .iter()
                        .find(|a| a.label.as_deref() == Some(field.as_str()))
                        .or_else(|| {
                            let idx = fields.iter().position(|f| f == field)?;
                            args.get(idx).filter(|a| a.label.is_none())
                        });
                    if let Some(arg) = arg {
                        if !lower_args_early {
                            let r = ctx.fresh_reg();
                            lower_expr(&arg.value, r, ctx, block);
                        }
                    } else {
                        emit_omitted_field_default(ctx, block, name, field);
                    }
                }
            } else if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
                }
            }
        }
        let overloaded = ctx.module.init_overload_types.contains(name);
        let init_fn = syx_ast::type_init_fn_name(name.as_str(), args.len(), overloaded);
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
    if name.as_str() == "resolve" {
        if let Some(type_name) = service_resolve_type_name(callee, args, ctx, Some(call_key)) {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(type_name.to_string()),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::CallHost(host_fn_index(HostFnId::ServiceResolveDynamic)),
                    span: None,
                },
            );
            return;
        }
    }
    // S1-I4: `let f = { … }; f(x)` — value call, not named function.
    let not_named_fn = !ctx.module.function_params.contains_key(name)
        && !ctx.module.generic_templates.contains(name)
        && host_fn_id_by_name(name).is_none()
        && host_fn_index_by_name(name).is_none();
    if not_named_fn {
        if let Some(&slot) = ctx.locals.get(name) {
            if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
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
            let is_keypath = ctx
                .binding_type(name)
                .is_some_and(|t| crate::mir_lower_expr_keypath::is_keypath_type_name(t.as_str()));
            if is_keypath {
                crate::mir_lower_expr_keypath::emit_keypath_apply(ctx, block, dest);
            } else {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::CallClosure(args.len() as u32),
                        span: None,
                    },
                );
            }
            return;
        }
        if let Some(slot) = ctx.global_slot(name) {
            if !lower_args_early {
                for arg in args {
                    let r = ctx.fresh_reg();
                    lower_expr(&arg.value, r, ctx, block);
                }
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadGlobal(slot),
                    span: None,
                },
            );
            let is_keypath = ctx
                .binding_type(name)
                .is_some_and(|t| crate::mir_lower_expr_keypath::is_keypath_type_name(t.as_str()));
            if is_keypath {
                crate::mir_lower_expr_keypath::emit_keypath_apply(ctx, block, dest);
            } else {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::CallClosure(args.len() as u32),
                        span: None,
                    },
                );
            }
            return;
        }
        // `name()` inside a method is `self.name()`, not Call("name").
        // Protocol requirements dispatch through the witness slot; a copied
        // default on the concrete type calls `{Type}_{method}`.
        if try_lower_implicit_self_call(name, args, dest, ctx, block, lower_args_early) {
            return;
        }
    }
    if !local_value_call && ctx.module.enum_classes.contains(name) && args.len() == 1 {
        let raw_ok = args[0].label.as_deref() == Some("rawValue") || args[0].label.is_none();
        if raw_ok {
            lower_enum_raw_value_init(name, &args[0].value, dest, ctx, block, lower_args_early);
            return;
        }
    }
    // Custom enum `init(...)` (synthesized Extension): Call `{Type}_init`, not the type name.
    // Keep rawValue above so `Color(rawValue:)` does not become a missing `{Type}_init`.
    if !local_value_call
        && ctx.module.enum_classes.contains(name)
        && ctx.module.class_explicit_init.contains(name)
    {
        if !lower_args_early {
            for arg in args {
                let r = ctx.fresh_reg();
                lower_expr(&arg.value, r, ctx, block);
            }
        }
        let overloaded = ctx.module.init_overload_types.contains(name);
        let init_fn = syx_ast::type_init_fn_name(name.as_str(), args.len(), overloaded);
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
    let call_name = if ctx.module.generic_templates.contains(name) {
        // Prefer local binding types (ADR-324: Ident ≠ type name).
        let mut type_args: Vec<SmolStr> = args
            .iter()
            .map(|a| type_arg_from_expr(&a.value, ctx))
            .collect();
        // S1-I5: pad to declared arity (`compose<A,B,C>` + 2 closures).
        let arity = ctx
            .module
            .generic_template_arity
            .get(name)
            .copied()
            .unwrap_or(type_args.len().max(1));
        let fill = type_args
            .iter()
            .find(|t| t.as_str() != "Unknown")
            .cloned()
            .unwrap_or_else(|| SmolStr::new("Unknown"));
        while type_args.len() < arity {
            type_args.push(fill.clone());
        }
        if type_args.len() > arity {
            type_args.truncate(arity);
        }
        mangle_name(name.as_str(), &type_args)
    } else {
        name.clone()
    };
    ctx.emit(
        block,
        MirInstr {
            dest: Some(dest),
            op: MirOp::Call(call_name),
            span: None,
        },
    );
    for (target, cell_slot) in unbox_targets {
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(cell_slot),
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
        // Legitimate: read the value out of a mut-ref cell (`__syx_ref`).
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::FieldGet,
                span: None,
            },
        );
        let resolved = ctx.resolve_binding_name(&target).clone();
        if let Some(&slot) = ctx.locals.get(&resolved) {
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
}

/// `Double(3)` / `Int(3.5)`: one numeric argument → `NumericCast`.
/// Returns false for `Int(String)` and non-numeric callees so those keep their paths.
fn emit_numeric_ctor_cast(
    name: &str,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
    lower_args_early: bool,
) -> bool {
    if args.len() != 1 {
        return false;
    }
    let Some(to_k) = from_type_name(name) else {
        return false;
    };
    if !is_integer(to_k) && !is_float(to_k) {
        return false;
    }
    if expr_is_string_like(&args[0].value, ctx) {
        return false;
    }
    let Some(from_name) = infer_expr_init_type(&args[0].value, ctx) else {
        return false;
    };
    let Some(from_k) = from_type_name(from_name.as_str()) else {
        return false;
    };
    if !is_integer(from_k) && !is_float(from_k) {
        return false;
    }
    if !lower_args_early {
        let r = ctx.fresh_reg();
        lower_expr(&args[0].value, r, ctx, block);
    }
    let from_r = resolve_alias(from_k);
    let to_r = resolve_alias(to_k);
    if from_r != to_r {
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
    }
    true
}

enum ImplicitSelfTarget {
    /// Concrete `{Type}_{method}` (or a protocol default that has a real body).
    Direct(SmolStr),
    /// Requirement with no body: `__witness_{Protocol}_{method}` + CallIndirect.
    Witness { protocol: SmolStr, method: SmolStr },
}

fn enclosing_nominal_type(ctx: &LowerCtx) -> Option<SmolStr> {
    let type_name = crate::class_name_from_mangled(ctx.func_name.as_str())?;
    let known = ctx.module.protocol_names.contains(&type_name)
        || ctx.module.class_types.contains_key(&type_name)
        || ctx.module.dataclass_names.contains(&type_name)
        || ctx.module.actor_types.contains(&type_name)
        || ctx.module.enum_classes.contains(&type_name);
    if known {
        Some(type_name)
    } else {
        None
    }
}

fn concrete_declares_method(ctx: &LowerCtx, type_name: &SmolStr, method: &SmolStr) -> bool {
    let key = (type_name.clone(), method.clone());
    ctx.module.extension_method_returns.contains_key(&key)
        || ctx.module.extension_methods.contains(&key)
        || ctx
            .module
            .class_vtables
            .get(type_name)
            .is_some_and(|vt| vt.contains_key(method))
}

fn implicit_self_target(
    ctx: &LowerCtx,
    type_name: &SmolStr,
    method: &SmolStr,
) -> Option<ImplicitSelfTarget> {
    if ctx.module.protocol_names.contains(type_name) {
        let is_req = ctx
            .module
            .protocol_methods
            .get(type_name)
            .is_some_and(|ms| ms.iter().any(|m| m == method));
        if !is_req {
            return None;
        }
        let key = (type_name.clone(), method.clone());
        if ctx.module.protocol_default_methods.contains_key(&key) {
            return Some(ImplicitSelfTarget::Direct(SmolStr::new(format!(
                "{type_name}_{method}"
            ))));
        }
        return Some(ImplicitSelfTarget::Witness {
            protocol: type_name.clone(),
            method: method.clone(),
        });
    }
    if concrete_declares_method(ctx, type_name, method) {
        return Some(ImplicitSelfTarget::Direct(SmolStr::new(format!(
            "{type_name}_{method}"
        ))));
    }
    None
}

fn spill_prelowered_args(ctx: &mut LowerCtx, block: u32, argc: usize) -> Vec<u32> {
    let mut slots = Vec::with_capacity(argc);
    for i in (0..argc).rev() {
        let slot = ctx.alloc_local(&SmolStr::new(format!(
            "__syx_iself_arg_{}_{i}",
            ctx.next_reg
        )));
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(slot),
                span: None,
            },
        );
        slots.push(slot);
    }
    slots.reverse();
    slots
}

/// Bare `method()` in an instance method → load `self` and call the method.
fn try_lower_implicit_self_call(
    name: &SmolStr,
    args: &[CallArg],
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
    lower_args_early: bool,
) -> bool {
    let Some(type_name) = enclosing_nominal_type(ctx) else {
        return false;
    };
    let Some(&self_slot) = ctx.locals.get(&SmolStr::new("self")) else {
        return false;
    };
    let Some(target) = implicit_self_target(ctx, &type_name, name) else {
        return false;
    };
    match target {
        ImplicitSelfTarget::Direct(call_name) => {
            let spilled = if lower_args_early && !args.is_empty() {
                spill_prelowered_args(ctx, block, args.len())
            } else {
                Vec::new()
            };
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            if lower_args_early {
                for slot in spilled {
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::LoadLocal(slot),
                            span: None,
                        },
                    );
                }
            } else {
                for arg in args {
                    lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
                }
            }
            // G1: implicit `self.s()` must use the same vtable slot as `self.s()`
            // so subclass overrides dispatch on JIT/WASM (VM already re-resolves Call).
            let use_vtable = ctx.module.class_types.contains_key(&type_name)
                && ctx
                    .module
                    .class_vtables
                    .get(&type_name)
                    .is_some_and(|vt| vt.contains_key(name));
            if use_vtable {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(self_slot),
                        span: None,
                    },
                );
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr(format!("__vtable_{name}")),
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
                        op: MirOp::CallIndirect((1 + args.len()) as u32),
                        span: None,
                    },
                );
            } else {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::Call(call_name),
                        span: None,
                    },
                );
            }
        }
        ImplicitSelfTarget::Witness { protocol, method } => {
            let arg_slots = if lower_args_early {
                spill_prelowered_args(ctx, block, args.len())
            } else {
                let mut slots = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let slot = ctx.alloc_local(&SmolStr::new(format!(
                        "__syx_iself_arg_{}_{i}",
                        ctx.next_reg
                    )));
                    lower_expr(&arg.value, ctx.fresh_reg(), ctx, block);
                    ctx.emit(
                        block,
                        MirInstr {
                            dest: None,
                            op: MirOp::StoreLocal(slot),
                            span: None,
                        },
                    );
                    slots.push(slot);
                }
                slots
            };
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            for slot in &arg_slots {
                ctx.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(*slot),
                        span: None,
                    },
                );
            }
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(format!("__witness_{protocol}_{method}")),
                    span: None,
                },
            );
            // Legitimate: load the protocol witness slot, then CallIndirect.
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
                    op: MirOp::CallIndirect((1 + args.len()) as u32),
                    span: None,
                },
            );
        }
    }
    true
}

/// `Color(rawValue: "R")` → matching case, otherwise nil.
fn lower_enum_raw_value_init(
    enum_name: &SmolStr,
    raw: &Expr,
    dest: u32,
    ctx: &mut LowerCtx,
    block: u32,
    lower_args_early: bool,
) {
    let raw_slot = ctx.alloc_local(&SmolStr::new(format!("__raw_{}", ctx.next_reg)));
    // Ident calls already lower args (ArgsEarly). Lowering the raw value again
    // leaves a leftover stack slot; Cranelift JumpIfFalse then drops it on the
    // first mismatch and later cases / miss reload as 0.
    if !lower_args_early {
        lower_expr(raw, ctx.fresh_reg(), ctx, block);
    }
    let mut block = ctx.continuation_block(block);
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::StoreLocal(raw_slot),
            span: None,
        },
    );
    let end = ctx.fresh_block();
    let cases: Vec<SmolStr> = ctx
        .module
        .enum_case_tags
        .keys()
        .filter(|(e, _)| e == enum_name)
        .map(|(_, case)| case.clone())
        .collect();
    for case in cases {
        let next = ctx.fresh_block();
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(raw_slot),
                span: None,
            },
        );
        if let Some(s) = ctx
            .module
            .enum_case_raw_str
            .get(&(enum_name.clone(), case.clone()))
        {
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(s.clone()),
                    span: None,
                },
            );
        } else {
            let raw_int = ctx
                .module
                .enum_case_raw_int
                .get(&(enum_name.clone(), case.clone()))
                .copied()
                .unwrap_or(0);
            ctx.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstI32(raw_int as i32),
                    span: None,
                },
            );
        }
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ValueEq,
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::JumpIfFalse(next),
                span: None,
            },
        );
        let init_fn = SmolStr::new(format!("{enum_name}_{case}_init"));
        ctx.emit(
            block,
            MirInstr {
                dest: Some(dest),
                op: MirOp::Call(init_fn),
                span: None,
            },
        );
        ctx.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::Jump(end),
                span: None,
            },
        );
        ctx.link(block, next);
        ctx.link(block, end);
        block = next;
        ctx.active_block = block;
    }
    crate::mir_nil::emit_nil(ctx, block, Some(dest));
    ctx.emit(
        block,
        MirInstr {
            dest: None,
            op: MirOp::Jump(end),
            span: None,
        },
    );
    ctx.link(block, end);
    ctx.active_block = end;
}
