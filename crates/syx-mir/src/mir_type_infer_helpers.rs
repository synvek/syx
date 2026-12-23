//! SYX MIR type-inference / expr-type helpers.
//! Extracted in S2-I208 (zero semantics; crate-private).

use crate::mir_lower_ctx::LowerCtx;
use crate::mir_module_index::{MirCallBinding, ModuleIndex};
use smol_str::SmolStr;
use syx_ast::{BinOp, CallArg, ClosureBody, Expr, Literal, Stmt, UnaryOp};
use syx_diagnostics::Span;
use syx_stdlib::{
    host_fn_id_by_name, host_fn_return_type, lookup_array_method, lookup_dict_method,
    lookup_set_method, lookup_type_method, method_return_type,
};

fn mir_expr_span(expr: &Expr) -> Span {
    match expr {
        Expr::Literal { span, .. }
        | Expr::Ident { span, .. }
        | Expr::Binary { span, .. }
        | Expr::Ternary { span, .. }
        | Expr::Unary { span, .. }
        | Expr::Call { span, .. }
        | Expr::Member { span, .. }
        | Expr::Index { span, .. }
        | Expr::Assign { span, .. }
        | Expr::CompoundAssign { span, .. }
        | Expr::MemberAssign { span, .. }
        | Expr::IndexAssign { span, .. }
        | Expr::Group { span, .. }
        | Expr::Tuple { span, .. }
        | Expr::Array { span, .. }
        | Expr::Await { span, .. }
        | Expr::OptionalChain { span, .. }
        | Expr::ForceUnwrap { span, .. }
        | Expr::HalfOpenRange { span, .. }
        | Expr::ClosedRange { span, .. }
        | Expr::RangeDyn { span, .. }
        | Expr::Closure { span, .. }
        | Expr::Borrow { span, .. }
        | Expr::OptionalCast { span, .. }
        | Expr::Cast { span, .. }
        | Expr::Is { span, .. }
        | Expr::Super { span, .. }
        | Expr::TypeSelf { span, .. }
        | Expr::TaskBlock { span, .. }
        | Expr::KeyPath { span, .. }
        | Expr::MacroInvoke { span, .. }
        | Expr::VariantPattern { span, .. }
        | Expr::TuplePattern { span, .. } => *span,
    }
}

pub(crate) fn type_name_is_array(name: &str) -> bool {
    name == "Array" || name.starts_with("Array<")
}

pub(crate) fn type_name_is_set(name: &str) -> bool {
    name == "Set" || name.starts_with("Set<")
}

/// Strip `Array<T>` / `Set<T>` → `T` when T is a single Named token.
fn array_element_named_type(ty: &SmolStr) -> Option<SmolStr> {
    for prefix in ["Array<", "Set<"] {
        if let Some(rest) = ty.strip_prefix(prefix) {
            if let Some(inner) = rest.strip_suffix('>') {
                // Only simple Named elements (no nested commas).
                if !inner.is_empty() && !inner.contains(',') && !inner.contains('<') {
                    return Some(SmolStr::new(inner));
                }
            }
        }
    }
    None
}

pub(crate) fn peel_optional_type_name(ty: &str) -> &str {
    if let Some(inner) = ty
        .strip_prefix("Optional<")
        .and_then(|rest| rest.strip_suffix('>'))
    {
        return inner;
    }
    ty.strip_suffix('?').unwrap_or(ty)
}

fn split_top_level_generic_args(inner: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (idx, ch) in inner.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                args.push(inner[start..idx].trim().to_string());
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        args.push(tail.to_string());
    }
    args
}

/// `Array<T>` / `Set<T>` / `Dictionary<K, V>` element or value type, including nested generics.
pub(crate) fn container_indexed_value_type(ty: &SmolStr) -> Option<SmolStr> {
    let peeled = peel_optional_type_name(ty.as_str());
    let peeled = peel_optional_type_name(peeled);
    if let Some(rest) = peeled
        .strip_prefix("Array<")
        .or_else(|| peeled.strip_prefix("Set<"))
    {
        let inner = rest.strip_suffix('>')?;
        let args = split_top_level_generic_args(inner);
        return args.first().map(|arg| SmolStr::new(arg.as_str()));
    }
    if let Some(rest) = peeled.strip_prefix("Dictionary<") {
        let inner = rest.strip_suffix('>')?;
        let args = split_top_level_generic_args(inner);
        return args.get(1).map(|arg| SmolStr::new(arg.as_str()));
    }
    None
}

/// Nested IndexAssign `outer[i][j] =`: inner slot is a Dictionary when the
/// outer element type says so, or when the element type is unknown and the
/// inner index is String-like (`d["k"]["x"]`, `rows[0]["k"]`).
pub(crate) fn nested_index_elem_is_dict(outer: &Expr, inner_idx: &Expr, ctx: &LowerCtx) -> bool {
    if let Some(outer_ty) =
        infer_object_type_name(outer, ctx).or_else(|| infer_expr_init_type(outer, ctx))
    {
        if let Some(elem) = container_indexed_value_type(&outer_ty) {
            if type_name_is_dict(elem.as_str())
                || type_name_is_dict(type_name_dispatch_base(&elem).as_str())
            {
                return true;
            }
            if type_name_is_array(elem.as_str())
                || type_name_is_set(elem.as_str())
                || elem.as_str() == "String"
            {
                return false;
            }
        }
    }
    expr_is_string_like(inner_idx, ctx)
}

/// R-22: `{T}.copy()` returns `T` for struct / data class receivers.
///
/// Without this, MIR binary ops see left-type `Unknown` for `p.copy() == p` and fall
/// through to `ValueEq` (identity), while `p == p.copy()` still calls `{T}_==`.
fn dataclass_shell_method_return_type(
    recv: &SmolStr,
    method: &SmolStr,
    ctx: &LowerCtx,
) -> Option<SmolStr> {
    if method.as_str() == "copy" && ctx.module.dataclass_names.contains(recv) {
        Some(recv.clone())
    } else {
        None
    }
}

pub(crate) fn extension_or_hosted_return_type(
    recv_ty: &SmolStr,
    method: &SmolStr,
    ctx: &LowerCtx,
) -> Option<SmolStr> {
    let base = type_name_dispatch_base(recv_ty);
    if let Some(ret) = ctx
        .module
        .extension_method_returns
        .get(&(base.clone(), method.clone()))
        .or_else(|| {
            ctx.module
                .extension_method_returns
                .get(&(recv_ty.clone(), method.clone()))
        })
    {
        // Preserve element params when the extension only declares bare `Set` / `Array`.
        if (ret.as_str() == "Set" && type_name_is_set(recv_ty.as_str()))
            || (ret.as_str() == "Array" && type_name_is_array(recv_ty.as_str()))
        {
            return Some(recv_ty.clone());
        }
        return Some(ret.clone());
    }
    // SA-4-04: name-only `enum SyxHost` inject has no Extension return map; MIR still
    // maps `SyxHost.f` → CallHost(`__syx_f`). Infer from the host registry.
    if base.as_str() == "SyxHost" {
        if let Some(ret) = syx_host_method_return_type(method.as_str()) {
            return Some(ret);
        }
    }
    // TYPE_METHODS (Crypto.sha512, DateTime.format, …) → host return type so
    // locals get String/Int and member dispatch (e.g. `.count`) works.
    if let Some(tm) = lookup_type_method(base.as_str(), method.as_str())
        .or_else(|| lookup_type_method(recv_ty.as_str(), method.as_str()))
    {
        if let Some(host) = tm.host {
            let ret = host_fn_return_type(host);
            if !ret.is_empty() && ret != "Nil" && ret != "Void" && ret != "Unknown" {
                return Some(SmolStr::new(ret));
            }
        }
    }
    let hosted = match base.as_str() {
        "Set" => lookup_set_method(method).map(method_return_type),
        "Array" => lookup_array_method(method).map(method_return_type),
        "Dictionary" => lookup_dict_method(method).map(method_return_type),
        _ => None,
    }?;
    if (hosted == "Set" && type_name_is_set(recv_ty.as_str()))
        || (hosted == "Array" && type_name_is_array(recv_ty.as_str()))
    {
        return Some(recv_ty.clone());
    }
    Some(SmolStr::new(hosted))
}

/// SA-4-04: `SyxHost.tcp_connect` → `__syx_tcp_connect` return type (`Int`, …).
pub(crate) fn syx_host_method_return_type(method: &str) -> Option<SmolStr> {
    let host_name = format!("__syx_{method}");
    let host_id = host_fn_id_by_name(&host_name)?;
    let ret = host_fn_return_type(host_id);
    if ret.is_empty() || ret == "Nil" || ret == "Void" {
        None
    } else {
        Some(SmolStr::new(ret))
    }
}

fn is_service_resolve_callee(callee: &Expr) -> bool {
    match callee {
        Expr::Ident { name, .. }
            if matches!(name.as_str(), "__syx_service_resolve" | "resolve") =>
        {
            true
        }
        Expr::Member { object, name, .. }
            if name.as_str() == "resolve"
                && matches!(
                    object.as_ref(),
                    Expr::Ident { name: m, .. } if m.as_str() == "Di"
                ) =>
        {
            true
        }
        _ => false,
    }
}

/// `Di.resolve("T")` / `resolve("T")`: semantic call type when it is a nominal
/// service, otherwise the string-literal or type-ident argument.
/// `call_key` is the call expression's `(start, end)` span, not the callee's.
pub(crate) fn service_resolve_type_name(
    callee: &Expr,
    args: &[CallArg],
    ctx: &LowerCtx,
    call_key: Option<(u32, u32)>,
) -> Option<SmolStr> {
    if !is_service_resolve_callee(callee) {
        return None;
    }
    if let Some(key) = call_key {
        if let Some(name) = concrete_table_type_at(key, ctx) {
            if name.as_str() != "Object" {
                return Some(name);
            }
        }
    }
    let arg = args.first()?;
    match &arg.value {
        Expr::Literal {
            value: Literal::String(type_name),
            ..
        } => Some(SmolStr::new(type_name.as_str())),
        Expr::Ident {
            name: type_name, ..
        } => Some(type_name.clone()),
        _ => None,
    }
}

fn normalize_dispatch_leaf(name: SmolStr) -> SmolStr {
    match name.as_str() {
        "Int" => SmolStr::new(if cfg!(target_pointer_width = "64") {
            "Int64"
        } else {
            "Int32"
        }),
        "UInt" => SmolStr::new(if cfg!(target_pointer_width = "64") {
            "UInt64"
        } else {
            "UInt32"
        }),
        _ => name,
    }
}

fn strip_outer_optional(s: &str) -> Option<&str> {
    if !s.ends_with('?') {
        return None;
    }
    let mut depth = 0i32;
    let mut last_q_depth = None;
    for c in s.chars() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            '?' => last_q_depth = Some(depth),
            _ => {}
        }
    }
    if last_q_depth == Some(0) {
        s.strip_suffix('?')
    } else {
        None
    }
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(s[start..].trim());
    parts
}

fn split_generic_args(s: &str) -> Option<(&str, &str)> {
    let start = s.find('<')?;
    if !s.ends_with('>') {
        return None;
    }
    let base = s[..start].trim();
    let args = s[start + 1..s.len() - 1].trim();
    if base.is_empty() {
        None
    } else {
        Some((base, args))
    }
}

fn strip_known_wrap(s: &str) -> Option<(&str, &str)> {
    for prefix in ["Optional", "Array", "Set", "Result", "Dictionary"] {
        let head = format!("{prefix}<");
        if let Some(rest) = s.strip_prefix(head.as_str()) {
            if let Some(inner) = rest.strip_suffix('>') {
                return Some((prefix, inner));
            }
        }
    }
    None
}

/// Semantic type-table name → MIR dispatch name (`Int` → platform int).
fn normalize_dispatch_type_name(name: SmolStr) -> SmolStr {
    let s = name.as_str();
    if let Some(inner) = strip_outer_optional(s) {
        if !inner.is_empty() {
            let n = normalize_dispatch_type_name(SmolStr::new(inner));
            return SmolStr::new(format!("{n}?"));
        }
    }
    if let Some(rest) = s.strip_prefix("any ") {
        let n = normalize_dispatch_type_name(SmolStr::new(rest.trim()));
        return SmolStr::new(format!("any {n}"));
    }
    if let Some(rest) = s.strip_prefix("some ") {
        let n = normalize_dispatch_type_name(SmolStr::new(rest.trim()));
        return SmolStr::new(format!("some {n}"));
    }
    if let Some((prefix, inner)) = strip_known_wrap(s) {
        let parts: Vec<String> = split_top_level_commas(inner)
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(|p| normalize_dispatch_type_name(SmolStr::new(p)).to_string())
            .collect();
        return SmolStr::new(format!("{prefix}<{}>", parts.join(", ")));
    }
    if let Some((base, args)) = split_generic_args(s) {
        let b = normalize_dispatch_leaf(SmolStr::new(base));
        let parts: Vec<String> = split_top_level_commas(args)
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(|p| normalize_dispatch_type_name(SmolStr::new(p)).to_string())
            .collect();
        return SmolStr::new(format!("{b}<{}>", parts.join(", ")));
    }
    normalize_dispatch_leaf(name)
}

fn type_leaves(name: &str, out: &mut Vec<String>) {
    let s = name.trim();
    if s.is_empty() {
        return;
    }
    if let Some(inner) = strip_outer_optional(s) {
        type_leaves(inner, out);
        return;
    }
    if let Some(rest) = s.strip_prefix("any ").or_else(|| s.strip_prefix("some ")) {
        type_leaves(rest.trim(), out);
        return;
    }
    if let Some((_, inner)) = strip_known_wrap(s) {
        for part in split_top_level_commas(inner) {
            type_leaves(part, out);
        }
        return;
    }
    if let Some((base, args)) = split_generic_args(s) {
        type_leaves(base, out);
        for part in split_top_level_commas(args) {
            type_leaves(part, out);
        }
        return;
    }
    out.push(s.to_string());
}

fn leaf_is_hole(leaf: &str) -> bool {
    matches!(leaf, "_" | "Unknown" | "InferenceVar" | "ErrorType" | "")
}

fn leaf_is_known(leaf: &str, ctx: &LowerCtx) -> bool {
    if leaf_is_hole(leaf)
        || is_platform_value_type(leaf)
        || syx_stdlib::is_builtin_type(leaf)
        || matches!(leaf, "Character" | "Closure" | "Metatype" | "Never")
    {
        return !leaf_is_hole(leaf);
    }
    ctx.module.class_types.contains_key(leaf)
        || ctx.module.actor_types.contains(leaf)
        || ctx.module.dataclass_names.contains(leaf)
        || ctx.module.enum_classes.contains(leaf)
        || ctx.module.final_classes.contains(leaf)
        || ctx.module.protocol_names.contains(leaf)
}

fn type_contains_hole(name: &str) -> bool {
    let mut leaves = Vec::new();
    type_leaves(name, &mut leaves);
    leaves.is_empty() || leaves.iter().any(|leaf| leaf_is_hole(leaf))
}

/// Open generic parameter (`T` in a cloned template body). Known nominals are concrete.
fn contains_open_param(name: &str, ctx: &LowerCtx) -> bool {
    let mut leaves = Vec::new();
    type_leaves(name, &mut leaves);
    leaves.into_iter().any(|leaf| {
        if leaf_is_known(&leaf, ctx) || leaf_is_hole(&leaf) {
            return false;
        }
        leaf.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            && leaf.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

pub(crate) fn span_type_key(span: Span) -> (u32, u32) {
    (span.start, span.start.saturating_add(span.len))
}

/// Receiver type from the semantic call-resolution table, keyed by the member callee span.
/// Used when `expr_type_names` has no usable entry for the receiver expression.
pub(crate) fn bound_method_recv(
    callee_span: Span,
    method: &str,
    ctx: &LowerCtx,
) -> Option<SmolStr> {
    let MirCallBinding::Method {
        recv,
        method: bound,
    } = ctx.module.call_bindings.get(&span_type_key(callee_span))?
    else {
        return None;
    };
    if bound.as_str() != method {
        return None;
    }
    let name = normalize_dispatch_type_name(recv.clone());
    if name.is_empty()
        || matches!(
            name.as_str(),
            "_" | "Unknown" | "Void" | "InferenceVar" | "ErrorType"
        )
    {
        return None;
    }
    Some(name)
}

fn expr_type_key(expr: &Expr) -> (u32, u32) {
    span_type_key(mir_expr_span(expr))
}

fn filtered_table_type_at(key: (u32, u32), ctx: &LowerCtx) -> Option<SmolStr> {
    let raw = ctx.module.expr_type_names.get(&key)?.clone();
    let name = normalize_dispatch_type_name(raw);
    if !type_contains_hole(name.as_str()) && name.as_str() != "Void" {
        Some(name)
    } else {
        None
    }
}

fn filtered_table_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    filtered_table_type_at(expr_type_key(expr), ctx)
}

/// Semantic span→type when every leaf is a known nominal or builtin.
fn concrete_table_type_at(key: (u32, u32), ctx: &LowerCtx) -> Option<SmolStr> {
    let name = filtered_table_type_at(key, ctx)?;
    if contains_open_param(name.as_str(), ctx) {
        None
    } else {
        Some(name)
    }
}

fn concrete_table_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    concrete_table_type_at(expr_type_key(expr), ctx)
}

fn usable_table_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    filtered_table_type(expr, ctx)
}

/// Prefer concrete span→type, then any usable (non-hole) table entry.
fn prefer_table_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    concrete_table_type(expr, ctx).or_else(|| usable_table_type(expr, ctx))
}

/// Ident locals, literals, and enum cases. These stay ahead of the type table
/// so monomorphized parameter types are not replaced by the template's `T`.
fn trivial_receiver_type(object: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    match object {
        Expr::Ident { name, .. } => ctx
            .local_types
            .get(name)
            .cloned()
            .or_else(|| ctx.module.global_types.get(name).cloned())
            .or_else(|| ctx.receiver_class_type(name))
            .or_else(|| enclosing_field_type(name, ctx))
            .or_else(|| {
                if ctx.module.dataclass_names.contains(name)
                    || ctx.module.class_types.contains_key(name)
                    || ctx.module.actor_types.contains(name)
                    || ctx.module.enum_classes.contains(name)
                {
                    Some(name.clone())
                } else {
                    None
                }
            }),
        Expr::Literal { .. } => Some(literal_expr_type_name(object)),
        Expr::Member { object, name, .. } => {
            if let Expr::Ident {
                name: type_name, ..
            } = object.as_ref()
            {
                if ctx.module.enum_classes.contains(type_name)
                    && ctx
                        .module
                        .enum_case_tags
                        .contains_key(&(type_name.clone(), name.clone()))
                {
                    return Some(type_name.clone());
                }
            }
            None
        }
        _ => None,
    }
}

/// Peel nested `Expr::Group` (align semantic multilayer peel; ≠ field_default one-layer).
fn peel_expr_groups(expr: &Expr) -> &Expr {
    let mut cur = expr;
    while let Expr::Group { expr: inner, .. } = cur {
        cur = inner.as_ref();
    }
    cur
}

/// Integer literal → MIR type name (suffix / platform default). Shared by bare + -9 fold.
fn integer_literal_init_type_name(suffix: &Option<SmolStr>) -> SmolStr {
    if suffix.as_deref() == Some("n") {
        return SmolStr::new("BigInt");
    }
    SmolStr::new(
        suffix
            .as_deref()
            .map(|s| s.trim_end_matches('i').trim_end_matches('u'))
            .unwrap_or(if cfg!(target_pointer_width = "64") {
                "Int64"
            } else {
                "Int32"
            }),
    )
}

pub(crate) fn infer_expr_init_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    // -9: peel Groups so `(128)` / `(-128)` reach Literal / Unary arms (≠ TypeCast R003).
    let expr = peel_expr_groups(expr);
    if let Expr::Unary {
        op: UnaryOp::Neg,
        expr: inner,
        ..
    } = expr
    {
        let inner = peel_expr_groups(inner);
        if let Expr::Literal {
            value: Literal::Integer { value, suffix },
            ..
        } = inner
        {
            // Fold only when representable; else keep None (status quo).
            return value
                .checked_neg()
                .map(|_| integer_literal_init_type_name(suffix));
        }
    }
    // Nested constructors keep the mangled value type (`Outer.Inner` → `Outer_Inner`)
    // even when the semantic table names the outer class.
    if let Some(mangled) = nested_ctor_known_type(expr, ctx) {
        return Some(mangled);
    }
    // Locals stay ahead of the type table (mono param protection).
    if let Expr::Ident { name, .. } = expr {
        return ctx
            .local_types
            .get(name)
            .cloned()
            .or_else(|| ctx.module.global_types.get(name).cloned())
            .or_else(|| prefer_table_type(expr, ctx))
            .map(|ty| canonicalize_inferred(ty, ctx));
    }
    // Table-first: semantic span→type wins; shape peels only fill table holes.
    if let Some(name) = prefer_table_type(expr, ctx) {
        return Some(canonicalize_inferred(name, ctx));
    }
    match expr {
        Expr::Array { elements, .. } => {
            // `let xs = [S(...), …]` → Array<S> so `xs[i].m()` resolves (E2).
            let elem = elements.first().and_then(|el| match el {
                Expr::Call { callee, .. } => match callee.as_ref() {
                    Expr::Ident { name, .. }
                        if ctx.module.dataclass_names.contains(name)
                            || ctx.module.class_types.contains_key(name)
                            || ctx.module.actor_types.contains(name) =>
                    {
                        Some(name.clone())
                    }
                    _ => None,
                },
                _ => infer_object_type_name(el, ctx),
            });
            Some(match elem {
                Some(t) => SmolStr::new(format!("Array<{t}>")),
                None => SmolStr::new("Array"),
            })
        }
        Expr::Await { expr: inner, .. } => infer_object_type_name(inner, ctx),
        // `let t = Task { … }` / `Task.detached { … }` — typed so `t.join()` → TaskJoin.
        Expr::TaskBlock { .. } => Some(SmolStr::new("Task")),
        // `let kp = \Root.prop` — typed so `kp(recv)` applies KeyPathGet.
        Expr::KeyPath { .. } => Some(SmolStr::new("KeyPath")),
        Expr::Literal {
            value: Literal::String(_) | Literal::Interpolated(_),
            ..
        } => Some(SmolStr::new("String")),
        Expr::Literal {
            value: Literal::BigInt(_),
            ..
        } => Some(SmolStr::new("BigInt")),
        // S1-I7: `let x = 3; x.doubled()` — bind platform int so extension Call resolves.
        Expr::Literal {
            value: Literal::Integer { suffix, .. },
            ..
        } => Some(integer_literal_init_type_name(suffix)),
        Expr::Literal {
            value: Literal::Dict(_),
            ..
        } => Some(SmolStr::new("Dictionary")),
        Expr::Literal {
            value: Literal::Double { suffix, .. },
            ..
        } => {
            let s = suffix.as_deref().unwrap_or("");
            Some(SmolStr::new(if s == "f32" || s == "f" {
                "Float32"
            } else {
                "Float64"
            }))
        }
        Expr::Call { callee, args, .. } => {
            if let Some(type_name) =
                service_resolve_type_name(callee, args, ctx, Some(expr_type_key(expr)))
            {
                return Some(type_name);
            }
            if let Expr::Ident { name, .. } = callee.as_ref() {
                if let Some(ret) = ctx.module.function_returns.get(name) {
                    return Some(ret.clone());
                }
                if let Some(host_id) = host_fn_id_by_name(name.as_str()) {
                    let ret = host_fn_return_type(host_id);
                    if ret == "Array" {
                        return Some(SmolStr::new("Array"));
                    }
                    if ret == "String" {
                        return Some(SmolStr::new("String"));
                    }
                    if !ret.is_empty() && ret != "Nil" && ret != "Void" {
                        return Some(SmolStr::new(ret));
                    }
                }
            }
            if let Some(mangled) = syx_ast::nested_type_ctor_mangled(callee) {
                return Some(mangled);
            }
            if let Expr::Member { object, .. } = callee.as_ref() {
                if let Expr::Ident { name: mod_name, .. } = object.as_ref() {
                    if matches!(mod_name.as_str(), "BigInt" | "Result") {
                        return Some(mod_name.clone());
                    }
                }
            }
            if let Expr::Member { object, name, .. } = callee.as_ref() {
                if matches!(
                    name.as_str(),
                    "split" | "matches" | "readLines" | "map" | "filter" | "sorted" | "reverse"
                ) {
                    return Some(SmolStr::new("Array"));
                }
                if let Some(recv) = infer_object_type_name(object, ctx) {
                    if let Some(ret) = dataclass_shell_method_return_type(&recv, name, ctx) {
                        return Some(ret);
                    }
                    if let Some(ret) = extension_or_hosted_return_type(&recv, name, ctx) {
                        return Some(ret);
                    }
                }
            }
            None
        }
        _ => None,
    }
    .map(|ty| canonicalize_inferred(ty, ctx))
}

fn nested_ctor_known_type(expr: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    let Expr::Call { callee, .. } = expr else {
        return None;
    };
    let mangled = syx_ast::nested_type_ctor_mangled(callee)?;
    if ctx.module.dataclass_names.contains(&mangled)
        || ctx.module.class_types.contains_key(&mangled)
        || ctx.module.actor_types.contains(&mangled)
        || ctx.module.enum_classes.contains(&mangled)
    {
        Some(mangled)
    } else {
        None
    }
}

fn canonicalize_inferred(name: SmolStr, ctx: &LowerCtx) -> SmolStr {
    crate::mir_module_index::canonical_nominal_type(name.as_str(), &ctx.module)
}

pub(crate) fn expr_is_float64_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if let Expr::Literal {
        value: Literal::Double { suffix, .. },
        ..
    } = expr
    {
        // bare / f64 → Float64; f32 / f → Float32 (not this helper)
        let s = suffix.as_deref().unwrap_or("");
        return s.is_empty() || s == "f64" || s == "d";
    }
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .is_some_and(|t| matches!(type_name_dispatch_base(t).as_str(), "Float64" | "Double"))
        {
            return true;
        }
    }
    infer_object_type_name(expr, ctx)
        .is_some_and(|t| matches!(type_name_dispatch_base(&t).as_str(), "Float64" | "Double"))
}

pub(crate) fn expr_is_float32_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if let Expr::Literal {
        value: Literal::Double { suffix, .. },
        ..
    } = expr
    {
        let s = suffix.as_deref().unwrap_or("");
        return s == "f32" || s == "f";
    }
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .is_some_and(|t| matches!(type_name_dispatch_base(t).as_str(), "Float32" | "Float"))
        {
            return true;
        }
    }
    infer_object_type_name(expr, ctx)
        .is_some_and(|t| matches!(type_name_dispatch_base(&t).as_str(), "Float32" | "Float"))
}

pub(crate) fn expr_is_array_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if matches!(expr, Expr::Array { .. }) {
        return true;
    }
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .is_some_and(|t| type_name_is_array(t.as_str()))
        {
            return true;
        }
    }
    infer_expr_init_type(expr, ctx).is_some_and(|t| type_name_is_array(t.as_str()))
}

pub(crate) fn type_name_is_dict(name: &str) -> bool {
    let base = name.split('<').next().unwrap_or(name);
    base == "Dictionary" || base == "Object" || name.starts_with("Dictionary<")
}

pub(crate) fn expr_is_set_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .is_some_and(|t| type_name_is_set(t.as_str()))
        {
            return true;
        }
    }
    infer_expr_init_type(expr, ctx)
        .or_else(|| infer_object_type_name(expr, ctx))
        .is_some_and(|t| type_name_is_set(t.as_str()))
}

pub(crate) fn expr_is_dict_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if matches!(
        expr,
        Expr::Literal {
            value: Literal::Dict(_),
            ..
        }
    ) {
        return true;
    }
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .or_else(|| ctx.module.global_types.get(name))
            .is_some_and(|t| {
                let base = type_name_dispatch_base(t);
                base.as_str() == "Dictionary" || base.as_str() == "Object"
            })
        {
            return true;
        }
    }
    infer_expr_init_type(expr, ctx)
        .or_else(|| infer_object_type_name(expr, ctx))
        .is_some_and(|t| {
            type_name_is_dict(t.as_str()) || type_name_is_dict(type_name_dispatch_base(&t).as_str())
        })
}

/// Named tuple labels for `st().sum` / `r.sum`.
pub(crate) fn tuple_labels_for_expr(expr: &Expr, ctx: &LowerCtx) -> Option<Vec<Option<SmolStr>>> {
    match expr {
        Expr::Tuple { elements, .. } => {
            Some(elements.iter().map(|(label, _)| label.clone()).collect())
        }
        Expr::Group { expr, .. } => tuple_labels_for_expr(expr, ctx),
        Expr::Ident { name, .. } => ctx.local_tuple_labels.get(name).cloned(),
        Expr::Call { callee, .. } => {
            if let Expr::Ident { name, .. } = callee.as_ref() {
                if let Some(labels) = ctx.module.function_tuple_labels.get(name) {
                    return Some(labels.clone());
                }
            }
            if let Expr::Member { object, name, .. } = callee.as_ref() {
                if let Some(recv) = infer_object_type_name(object, ctx) {
                    let mangled = SmolStr::new(format!("{recv}_{name}"));
                    if let Some(labels) = ctx.module.function_tuple_labels.get(&mangled) {
                        return Some(labels.clone());
                    }
                }
            }
            labels_from_type_table(expr, ctx)
        }
        _ => labels_from_type_table(expr, ctx),
    }
}

/// Tuple labels recorded on the call/result type, e.g. `(sum: Int, n: Int)`.
fn labels_from_type_table(expr: &Expr, ctx: &LowerCtx) -> Option<Vec<Option<SmolStr>>> {
    let name = prefer_table_type(expr, ctx)?;
    parse_tuple_labels(name.as_str())
}

fn parse_tuple_labels(name: &str) -> Option<Vec<Option<SmolStr>>> {
    let inner = name.strip_prefix('(')?.strip_suffix(')')?;
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut labels = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, b) in inner.as_bytes().iter().enumerate() {
        match b {
            b'(' | b'<' | b'[' => depth += 1,
            b')' | b'>' | b']' => depth -= 1,
            b',' if depth == 0 => {
                labels.push(tuple_label_of(&inner[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    labels.push(tuple_label_of(&inner[start..]));
    Some(labels)
}

fn tuple_label_of(part: &str) -> Option<SmolStr> {
    let part = part.trim();
    let (label, _) = part.split_once(':')?;
    let label = label.trim();
    if label.is_empty() || label.contains(' ') {
        None
    } else {
        Some(SmolStr::new(label))
    }
}

pub(crate) fn expr_is_string_like(expr: &Expr, ctx: &LowerCtx) -> bool {
    if matches!(
        expr,
        Expr::Literal {
            value: Literal::String(_) | Literal::Interpolated(_),
            ..
        }
    ) {
        return true;
    }
    if let Expr::Ident { name, .. } = expr {
        if ctx
            .local_types
            .get(name)
            .or_else(|| ctx.module.global_types.get(name))
            .is_some_and(|t| t.as_str() == "String")
        {
            return true;
        }
    }
    // Chained `a + b + c`: the left of the outer Add is itself a string Concat.
    // Without this, the second `+` lowers to numeric Add → 0 (breaks SynUI handle CSVs).
    if let Expr::Binary {
        left, op, right, ..
    } = expr
    {
        if matches!(op, BinOp::Add)
            && (expr_is_string_like(left, ctx) || expr_is_string_like(right, ctx))
        {
            return true;
        }
    }
    infer_expr_init_type(expr, ctx).is_some_and(|t| t.as_str() == "String")
        || infer_object_type_name(expr, ctx).is_some_and(|t| t.as_str() == "String")
}

fn normalize_type_arg(name: SmolStr) -> SmolStr {
    match name.as_str() {
        "Int" => SmolStr::new(if cfg!(target_pointer_width = "64") {
            "Int64"
        } else {
            "Int32"
        }),
        "UInt" => SmolStr::new(if cfg!(target_pointer_width = "64") {
            "UInt64"
        } else {
            "UInt32"
        }),
        // Bare float literals lower as "Float"; semantic mono uses Float64 (`type_name_with_alias`).
        "Float" | "Double" => SmolStr::new("Float64"),
        other => SmolStr::new(other),
    }
}

/// Element type arg for `Module.staticMethod(array)`. Local ident, then the type table.
pub(crate) fn static_method_type_args(args: &[CallArg], ctx: &LowerCtx) -> Vec<SmolStr> {
    for arg in args {
        let ty = match &arg.value {
            Expr::Ident { name, .. } => ctx.local_types.get(name.as_str()).cloned(),
            _ => None,
        }
        .or_else(|| concrete_table_type(&arg.value, ctx));
        if let Some(ty) = ty {
            if let Some(elem) = unwrap_collection_elem_type_arg(&ty) {
                return vec![elem];
            }
        }
    }
    vec![SmolStr::new("Unknown")]
}

pub(crate) fn is_platform_value_type(name: &str) -> bool {
    matches!(
        name,
        "Array"
            | "Set"
            | "Dictionary"
            | "String"
            | "Character"
            | "Object"
            | "OrderedSet"
            | "Deque"
            | "Result"
            | "BigInt"
            | "Int"
            | "Int8"
            | "Int16"
            | "Int32"
            | "Int64"
            | "UInt"
            | "UInt8"
            | "UInt16"
            | "UInt32"
            | "UInt64"
            | "Float"
            | "Float32"
            | "Float64"
            | "Double"
            | "Bool"
    )
}

pub(crate) fn instance_self_mut_ref_method(name: &SmolStr, module: &ModuleIndex) -> bool {
    let Some((type_name, rest)) = syx_ast::parse_mangled_instance_method(name.as_str()) else {
        return false;
    };
    if rest.as_str() == "init" || rest.as_str() == "deinit" {
        return false;
    }
    // Core value / bag surfaces are not MutRefCell-wrapped class instances.
    // Treating them as such ObjectGet(`__syx_ref`)→Nil and breaks `array.count` / hosts.
    // S1-I7: platform ints in `extension Int` must keep bare numeric `self`.
    if is_platform_value_type(type_name.as_str()) {
        return false;
    }
    if module.dataclass_names.contains(&type_name) {
        return false;
    }
    module.class_types.contains_key(&type_name) || module.actor_types.contains(&type_name)
}

pub(crate) fn type_name_dispatch_base(name: &SmolStr) -> SmolStr {
    // Peel `Optional<T>` / `T?`, `some P` / `any P`, and generic args so method
    // dispatch sees the nominal / protocol type.
    let mut s = name.as_str();
    if let Some(inner) = s
        .strip_prefix("Optional<")
        .and_then(|r| r.strip_suffix('>'))
    {
        s = inner;
    }
    s = s.trim_end_matches('?');
    if let Some(rest) = s.strip_prefix("some ") {
        s = rest.trim();
    } else if let Some(rest) = s.strip_prefix("any ") {
        s = rest.trim();
    }
    SmolStr::new(s.split('<').next().unwrap_or(s))
}

pub(crate) fn is_static_type_member_call(object: &Expr, ctx: &LowerCtx) -> bool {
    let Expr::Ident { name, .. } = object else {
        return false;
    };
    ctx.imports.contains(name)
        || ctx.module.class_types.contains_key(name)
        || ctx.module.enum_classes.contains(name)
        || ctx.module.final_classes.contains(name)
        || ctx.module.dataclass_names.contains(name)
        || syx_stdlib::is_builtin_type(name.as_str())
}

pub(crate) fn class_name_from_mangled(func_name: &str) -> Option<SmolStr> {
    if let Some(base) = syx_ast::type_name_from_init_fn(func_name) {
        return Some(SmolStr::new(base));
    }
    syx_ast::parse_mangled_instance_method(func_name).map(|(class, _)| class)
}

fn enclosing_field_type(name: &SmolStr, ctx: &LowerCtx) -> Option<SmolStr> {
    if ctx.locals.contains_key(name) {
        return None;
    }
    let class_name = class_name_from_mangled(ctx.func_name.as_str())?;
    ctx.module
        .class_field_types
        .get(&class_name)?
        .get(name)
        .cloned()
}

pub(crate) fn member_field_type(object: &Expr, field: &SmolStr, ctx: &LowerCtx) -> Option<SmolStr> {
    let class_name = match object {
        Expr::Ident { name, .. } if name == "self" => {
            class_name_from_mangled(ctx.func_name.as_str())?
        }
        Expr::Ident { name, .. } => ctx
            .local_types
            .get(name)
            .cloned()
            .or_else(|| ctx.module.global_types.get(name).cloned())?,
        _ => infer_object_type_name(object, ctx)?,
    };
    ctx.module
        .class_field_types
        .get(&class_name)?
        .get(field)
        .cloned()
}

pub(crate) fn infer_object_type_name(object: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    if let Some(mangled) = nested_ctor_known_type(object, ctx) {
        return Some(mangled);
    }
    if let Some(name) = trivial_receiver_type(object, ctx) {
        return Some(canonicalize_inferred(name, ctx));
    }
    // Table-first: semantic span→type wins over Member/Ident/Index/Call shape.
    if let Some(name) = prefer_table_type(object, ctx) {
        return Some(canonicalize_inferred(name, ctx));
    }
    if let Expr::Await { expr, .. } = object {
        return infer_object_type_name(expr, ctx);
    }
    if let Expr::TaskBlock { .. } = object {
        return Some(SmolStr::new("Task"));
    }
    if let Expr::Call { callee, args, .. } = object {
        if let Some(name) =
            service_resolve_type_name(callee, args, ctx, Some(expr_type_key(object)))
        {
            return Some(name);
        }
    }
    match object {
        Expr::Member { object, name, .. } => {
            // E9: `E.case` is an enum value of type `E` (not a class field).
            if let Expr::Ident {
                name: type_name, ..
            } = object.as_ref()
            {
                if ctx.module.enum_classes.contains(type_name)
                    && ctx
                        .module
                        .enum_case_tags
                        .contains_key(&(type_name.clone(), name.clone()))
                {
                    return Some(type_name.clone());
                }
            }
            member_field_type(object, name, ctx)
        }
        Expr::Ident { name, .. } => ctx
            .local_types
            .get(name)
            .cloned()
            .or_else(|| ctx.module.global_types.get(name).cloned())
            .or_else(|| ctx.receiver_class_type(name))
            .or_else(|| enclosing_field_type(name, ctx))
            .or_else(|| {
                if ctx.module.dataclass_names.contains(name)
                    || ctx.module.class_types.contains_key(name)
                    || ctx.module.actor_types.contains(name)
                    || ctx.module.enum_classes.contains(name)
                {
                    Some(name.clone())
                } else {
                    None
                }
            }),
        // `xs[i].m()` — recover element Named type from local Array annotations.
        Expr::Index { object, .. } => match object.as_ref() {
            Expr::Ident { name, .. } => ctx
                .local_types
                .get(name)
                .cloned()
                .or_else(|| ctx.module.global_types.get(name).cloned())
                .and_then(|ty| array_element_named_type(&ty)),
            Expr::Array { elements, .. } => elements
                .first()
                .and_then(|el| infer_object_type_name(el, ctx)),
            _ => infer_object_type_name(object, ctx).and_then(|ty| array_element_named_type(&ty)),
        },
        Expr::OptionalChain { object, name, .. } => {
            // `a?.f` field access; method calls go through call_member.
            member_field_type(object, name, ctx).or_else(|| infer_object_type_name(object, ctx))
        }
        // `s!.count` — peel one Optional layer so hosted String/Array members
        // dispatch (and do not fall through to untyped Array.count).
        Expr::ForceUnwrap { expr, .. } => {
            infer_object_type_name(expr, ctx).map(|t| type_name_dispatch_base(&t))
        }
        Expr::Literal { value: _, .. } => Some(literal_expr_type_name(object)),
        Expr::Call { callee, args, .. } => {
            if let Some(type_name) =
                service_resolve_type_name(callee, args, ctx, Some(expr_type_key(object)))
            {
                return Some(type_name);
            }
            if let Expr::Ident { name, .. } = callee.as_ref() {
                if let Some(host_id) = host_fn_id_by_name(name.as_str()) {
                    let ret = host_fn_return_type(host_id);
                    if ret == "String" {
                        return Some(SmolStr::new("String"));
                    }
                    if ret == "Array" {
                        return Some(SmolStr::new("Array"));
                    }
                    if !ret.is_empty() && ret != "Nil" && ret != "Void" {
                        return Some(SmolStr::new(ret));
                    }
                }
                if ctx.module.dataclass_names.contains(name)
                    || ctx.module.class_types.contains_key(name)
                    || ctx.module.actor_types.contains(name)
                {
                    return Some(name.clone());
                }
            }
            if let Expr::Member { object, name, .. } = callee.as_ref() {
                if let Expr::Ident {
                    name: type_name, ..
                } = object.as_ref()
                {
                    if let Some(ret) = dataclass_shell_method_return_type(type_name, name, ctx) {
                        return Some(ret);
                    }
                    if let Some(ret) = extension_or_hosted_return_type(type_name, name, ctx) {
                        return Some(ret);
                    }
                }
                if let Some(recv) = infer_object_type_name(object, ctx) {
                    if let Some(ret) = dataclass_shell_method_return_type(&recv, name, ctx) {
                        return Some(ret);
                    }
                    if let Some(ret) = extension_or_hosted_return_type(&recv, name, ctx) {
                        return Some(ret);
                    }
                }
            }
            if let Some(mangled) = syx_ast::nested_type_ctor_mangled(callee) {
                if ctx.module.class_types.contains_key(&mangled) {
                    return Some(mangled);
                }
            }
            None
        }
        _ => None,
    }
    .map(|ty| canonicalize_inferred(ty, ctx))
}

pub(crate) fn binop_operator_symbol(op: BinOp) -> Option<&'static str> {
    match op {
        BinOp::Add => Some("+"),
        BinOp::Sub => Some("-"),
        BinOp::Mul => Some("*"),
        BinOp::Div => Some("/"),
        BinOp::Eq => Some("=="),
        BinOp::NotEq => Some("!="),
        BinOp::Lt => Some("<"),
        BinOp::LtEq => Some("<="),
        BinOp::Gt => Some(">"),
        BinOp::GtEq => Some(">="),
        BinOp::BitAnd => Some("&"),
        BinOp::BitOr => Some("|"),
        BinOp::BitXor => Some("^"),
        BinOp::Shl => Some("<<"),
        BinOp::Shr => Some(">>"),
        _ => None,
    }
}

pub(crate) fn literal_expr_type_name(expr: &Expr) -> SmolStr {
    match expr {
        Expr::Literal { value, .. } => match value {
            Literal::Integer { suffix, .. } if suffix.as_deref() == Some("n") => {
                SmolStr::new("BigInt")
            }
            Literal::Integer { suffix, .. } => SmolStr::new(
                suffix
                    .as_deref()
                    .map(|s| s.trim_end_matches('i').trim_end_matches('u'))
                    .unwrap_or(if cfg!(target_pointer_width = "64") {
                        "Int64"
                    } else {
                        "Int32"
                    }),
            ),
            Literal::Double { suffix, .. } => SmolStr::new(
                suffix
                    .as_deref()
                    .map(|s| s.trim_end_matches('f'))
                    .unwrap_or("Float"),
            ),
            Literal::Bool(_) => SmolStr::new("Bool"),
            Literal::String(_) | Literal::Interpolated(_) => SmolStr::new("String"),
            Literal::BigInt(_) => SmolStr::new("BigInt"),
            _ => SmolStr::new("Unknown"),
        },
        // Uncontexted Ident fallback (binop / host paths): keep historical name-as-type.
        Expr::Ident { name, .. } => name.clone(),
        Expr::Array { elements, .. } => {
            let elem = elements
                .first()
                .map(literal_expr_type_name)
                .unwrap_or_else(|| SmolStr::new("Unknown"));
            SmolStr::new(format!("Array<{elem}>"))
        }
        _ => SmolStr::new("Unknown"),
    }
}

pub(crate) fn unwrap_collection_elem_type_arg(ty: &SmolStr) -> Option<SmolStr> {
    ty.as_str()
        .strip_prefix("Array<")
        .and_then(|s| s.strip_suffix('>'))
        .or_else(|| {
            ty.as_str()
                .strip_prefix("Set<")
                .and_then(|s| s.strip_suffix('>'))
        })
        .map(|inner| normalize_type_arg(SmolStr::new(inner)))
}

/// R-34: `for s in shapes` where `shapes: Array<Shape>` → bind `s` as `Shape`
/// so member calls lower via protocol witness + CallIndirect (not ObjectGet name).
pub(crate) fn infer_for_in_elem_type(iterable: &Expr, ctx: &LowerCtx) -> Option<SmolStr> {
    // Table-first on concrete span→type only (skip open-param usable rows so mono
    // locals are not replaced by template `Array<T>`). Shape peels fill holes.
    let coll = concrete_table_type(iterable, ctx)
        .or_else(|| infer_object_type_name(iterable, ctx))
        .or_else(|| infer_expr_init_type(iterable, ctx))?;
    unwrap_collection_elem_type_arg(&coll)
}

fn closure_result_type_name(body: &ClosureBody, ctx: &LowerCtx) -> SmolStr {
    match body {
        ClosureBody::Expr(e) => type_arg_from_expr(e, ctx),
        ClosureBody::Block(stmts) => stmts
            .iter()
            .rev()
            .find_map(|s| match s {
                Stmt::Return { value: Some(v), .. } | Stmt::Expr { expr: v, .. } => {
                    Some(type_arg_from_expr(v, ctx))
                }
                _ => None,
            })
            .unwrap_or_else(|| SmolStr::new("Unknown")),
    }
}

fn type_arg_from_table(name: SmolStr) -> SmolStr {
    if let Some(elem) = unwrap_collection_elem_type_arg(&name) {
        return elem;
    }
    normalize_nested_type_arg(name)
}

/// Generic call type argument. Local/literal shape, then the exact semantic span.
pub(crate) fn type_arg_from_expr(expr: &Expr, ctx: &LowerCtx) -> SmolStr {
    if let Expr::Closure { body, .. } = expr {
        let inferred = closure_result_type_name(body, ctx);
        if inferred.as_str() != "Unknown" {
            return normalize_type_arg(inferred);
        }
        if let Some(n) = concrete_table_type(expr, ctx) {
            if n.as_str() != "Closure" {
                return normalize_nested_type_arg(n);
            }
        }
        return SmolStr::new(if cfg!(target_pointer_width = "64") {
            "Int64"
        } else {
            "Int32"
        });
    }
    let shaped = match expr {
        Expr::Ident { name, .. } => {
            let ty = ctx
                .local_types
                .get(name)
                .or_else(|| ctx.module.global_types.get(name));
            if let Some(ty) = ty {
                // `first(arr)` with `arr: Array<Int>` → type arg Int, not Array<…>.
                if let Some(elem) = unwrap_collection_elem_type_arg(ty) {
                    elem
                } else {
                    normalize_nested_type_arg(ty.clone())
                }
            } else {
                SmolStr::new("Unknown")
            }
        }
        Expr::Array { elements, .. } => {
            // `func f<T>(items: Array<T>)` — type arg is the element, not `Array<…>`.
            let elem = elements
                .first()
                .map(|e| type_arg_from_expr(e, ctx))
                .unwrap_or_else(|| SmolStr::new("Unknown"));
            normalize_type_arg(elem)
        }
        other => normalize_nested_type_arg(literal_expr_type_name(other)),
    };
    if shaped.as_str() != "Unknown" {
        return shaped;
    }
    if let Some(n) = usable_table_type(expr, ctx) {
        if n.as_str() != "Closure" {
            return type_arg_from_table(n);
        }
    }
    shaped
}

fn normalize_nested_type_arg(name: SmolStr) -> SmolStr {
    if let Some(inner) = name
        .as_str()
        .strip_prefix("Array<")
        .and_then(|s| s.strip_suffix('>'))
    {
        let inner_n = normalize_nested_type_arg(SmolStr::new(inner));
        return SmolStr::new(format!("Array<{inner_n}>"));
    }
    normalize_type_arg(name)
}

#[cfg(test)]
mod table_first_tests {
    use super::*;
    use indexmap::IndexSet;
    use std::cell::Cell;
    use std::rc::Rc;

    fn sp(start: u32, len: u32) -> Span {
        Span { start, len }
    }

    fn ctx_seeded(entries: &[((u32, u32), &str)], known: &[&str]) -> LowerCtx {
        let mut module = ModuleIndex::default();
        for name in known {
            module.class_types.insert(SmolStr::new(*name), Vec::new());
            module.dataclass_names.insert(SmolStr::new(*name));
        }
        for &((start, end), ty) in entries {
            module
                .expr_type_names
                .insert((start, end), SmolStr::new(ty));
        }
        LowerCtx::new(
            SmolStr::new("test"),
            module,
            IndexSet::new(),
            Vec::new(),
            Rc::new(Cell::new(0)),
        )
    }

    #[test]
    fn object_index_uses_table_over_array_shape() {
        let mut ctx = ctx_seeded(&[((10, 20), "Bar")], &["Foo", "Bar"]);
        ctx.local_types
            .insert(SmolStr::new("xs"), SmolStr::new("Array<Foo>"));
        let index = Expr::Index {
            span: sp(10, 10),
            object: Box::new(Expr::Ident {
                span: sp(10, 2),
                name: SmolStr::new("xs"),
            }),
            index: Box::new(Expr::Literal {
                span: sp(13, 1),
                value: Literal::Integer {
                    value: 0,
                    suffix: None,
                },
            }),
        };
        assert_eq!(
            infer_object_type_name(&index, &ctx).as_deref(),
            Some("Bar"),
            "table hit must beat Array<Foo> element shape"
        );
    }

    #[test]
    fn init_array_literal_uses_table_over_ctor_shape() {
        let ctx = ctx_seeded(&[((0, 12), "Array<Bar>")], &["Foo", "Bar"]);
        let arr = Expr::Array {
            span: sp(0, 12),
            elements: vec![Expr::Call {
                span: sp(1, 5),
                callee: Box::new(Expr::Ident {
                    span: sp(1, 3),
                    name: SmolStr::new("Foo"),
                }),
                args: Vec::new(),
                type_args: Vec::new(),
            }],
        };
        assert_eq!(
            infer_expr_init_type(&arr, &ctx).as_deref(),
            Some("Array<Bar>"),
            "table hit must beat Array<Foo> ctor-shape peel"
        );
    }

    #[test]
    fn init_untyped_array_literal_still_peels_ctor() {
        let ctx = ctx_seeded(&[], &["Foo"]);
        let arr = Expr::Array {
            span: sp(0, 12),
            elements: vec![Expr::Call {
                span: sp(1, 5),
                callee: Box::new(Expr::Ident {
                    span: sp(1, 3),
                    name: SmolStr::new("Foo"),
                }),
                args: Vec::new(),
                type_args: Vec::new(),
            }],
        };
        assert_eq!(
            infer_expr_init_type(&arr, &ctx).as_deref(),
            Some("Array<Foo>"),
            "without a table entry, ctor-shape peel remains"
        );
    }

    #[test]
    fn for_in_elem_uses_table_array_over_shape() {
        let mut ctx = ctx_seeded(&[((5, 11), "Array<Shape>")], &["Shape", "Other"]);
        ctx.local_types
            .insert(SmolStr::new("xs"), SmolStr::new("Array<Other>"));
        let iter = Expr::Ident {
            span: sp(5, 6),
            name: SmolStr::new("xs"),
        };
        // Ident local_types beat table in init/object; for-in uses prefer_table first.
        assert_eq!(
            infer_for_in_elem_type(&iter, &ctx).as_deref(),
            Some("Shape"),
            "for-in must prefer table Array<Shape> over local Array<Other>"
        );
    }

    #[test]
    fn for_in_elem_literal_array_without_table() {
        let ctx = ctx_seeded(&[], &["Shape"]);
        let iter = Expr::Array {
            span: sp(0, 10),
            elements: vec![Expr::Call {
                span: sp(1, 5),
                callee: Box::new(Expr::Ident {
                    span: sp(1, 5),
                    name: SmolStr::new("Shape"),
                }),
                args: Vec::new(),
                type_args: Vec::new(),
            }],
        };
        assert_eq!(
            infer_for_in_elem_type(&iter, &ctx).as_deref(),
            Some("Shape"),
            "literal array peel still binds element type when table is empty"
        );
    }
}
