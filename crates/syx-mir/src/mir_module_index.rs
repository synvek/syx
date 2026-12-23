//! SYX MIR module index (AST → ModuleIndex) + type-name helpers.
//! Extracted in S2-I170 (zero semantics; crate-private; used by lowering in lib.rs).

use indexmap::{IndexMap, IndexSet};
use smol_str::SmolStr;
use syx_ast::{Decl, Expr, Literal, Module, Param, Stmt, TypeExpr, UnaryOp};
use syx_diagnostics::SourceFile;
use syx_stdlib::{
    default_float_kind, float_literal_bits, from_suffix, from_type_name, is_float, resolve_alias,
    NumericKind,
};

fn is_subscript_accessor_method(name: &str) -> bool {
    name == "__subscript_get"
        || name == "__subscript_set"
        || name.starts_with("__subscript_get__a")
        || name.starts_with("__subscript_set__a")
}

pub(crate) fn resolve_subscript_get_method(
    module: &ModuleIndex,
    base: &SmolStr,
    index_arity: usize,
) -> Option<SmolStr> {
    let arity = SmolStr::new(format!("__subscript_get__a{index_arity}"));
    if module
        .extension_methods
        .contains(&(base.clone(), arity.clone()))
    {
        return Some(arity);
    }
    let plain = SmolStr::new("__subscript_get");
    if module
        .extension_methods
        .contains(&(base.clone(), plain.clone()))
    {
        return Some(plain);
    }
    None
}

pub(crate) fn resolve_subscript_set_method(
    module: &ModuleIndex,
    base: &SmolStr,
    index_arity: usize,
) -> Option<SmolStr> {
    let arity = SmolStr::new(format!("__subscript_set__a{index_arity}"));
    if module
        .extension_methods
        .contains(&(base.clone(), arity.clone()))
    {
        return Some(arity);
    }
    let plain = SmolStr::new("__subscript_set");
    if module
        .extension_methods
        .contains(&(base.clone(), plain.clone()))
    {
        return Some(plain);
    }
    None
}

/// U-33…U-39 + E20: stored field default literals for memberwise / empty-init pads.
/// Bare Integer / Bool / String / Double, unary Neg, one-layer Group peel,
/// Integer→float when the declared field type is Float/Double,
/// plus Array / Dict literals of foldable elements; other → ConstNil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FieldDefaultLit {
    Int(i128),
    Bool(bool),
    Str(String),
    /// U-35: float bits as ConstNumeric (kind byte + u64 bits; keeps Eq).
    Num {
        kind: u8,
        bits: u64,
    },
    /// E20: `[…]` default — elements must themselves be foldable literals.
    Array(Vec<FieldDefaultLit>),
    /// E20: `[k: v, …]` / `[:]` — keys and values foldable.
    Dict(Vec<(FieldDefaultLit, FieldDefaultLit)>),
}

/// U-37: `var x: Double = 1` / `= -1` → Num so pad emits ConstNumeric (not ConstI32).
pub(crate) fn promote_int_default_for_float_field(
    lit: FieldDefaultLit,
    field_ty_name: Option<&str>,
) -> FieldDefaultLit {
    match (&lit, field_ty_name.and_then(from_type_name)) {
        (FieldDefaultLit::Int(v), Some(kind)) if is_float(kind) => {
            let k = resolve_alias(kind);
            FieldDefaultLit::Num {
                kind: k.to_byte(),
                bits: float_literal_bits(k, *v as f64),
            }
        }
        _ => lit,
    }
}

pub(crate) fn field_default_from_literal(lit: &Literal) -> Option<FieldDefaultLit> {
    match lit {
        Literal::Integer { value, .. } => Some(FieldDefaultLit::Int(*value)),
        Literal::Bool(b) => Some(FieldDefaultLit::Bool(*b)),
        Literal::String(s) => Some(FieldDefaultLit::Str(s.clone())),
        Literal::Double { value, suffix } => {
            let kind = suffix
                .as_ref()
                .and_then(|s| from_suffix(s))
                .unwrap_or(default_float_kind());
            Some(FieldDefaultLit::Num {
                kind: kind.to_byte(),
                bits: float_literal_bits(kind, *value),
            })
        }
        _ => None,
    }
}

fn neg_operand_is_nested_neg(expr: &Expr) -> bool {
    match expr {
        Expr::Unary {
            op: UnaryOp::Neg, ..
        } => true,
        Expr::Group { expr, .. } => matches!(
            expr.as_ref(),
            Expr::Unary {
                op: UnaryOp::Neg,
                ..
            }
        ),
        _ => false,
    }
}

fn negate_int_or_num(lit: FieldDefaultLit) -> Option<FieldDefaultLit> {
    match lit {
        FieldDefaultLit::Int(v) => Some(FieldDefaultLit::Int(v.wrapping_neg())),
        FieldDefaultLit::Num { kind, bits } => {
            let k = resolve_alias(NumericKind::from_byte(kind)?);
            let value = match k {
                NumericKind::F32 => f32::from_bits(bits as u32) as f64,
                NumericKind::F64 => f64::from_bits(bits),
                _ => return None,
            };
            Some(FieldDefaultLit::Num {
                kind: k.to_byte(),
                bits: float_literal_bits(k, -value),
            })
        }
        FieldDefaultLit::Bool(_)
        | FieldDefaultLit::Str(_)
        | FieldDefaultLit::Array(_)
        | FieldDefaultLit::Dict(_) => None,
    }
}

/// U-34/U-36/U-39 + E20: bare Neg of Integer/Double, one-layer Group peel,
/// Array / Dict literals. `((7))` and `--1` stay None.
pub(crate) fn field_default_from_expr(expr: &Expr) -> Option<FieldDefaultLit> {
    // U-39: peel exactly one Group; nested `((7))` remains Group → None below.
    let expr = match expr {
        Expr::Group { expr, .. } => expr.as_ref(),
        other => other,
    };
    match expr {
        Expr::Literal { value, .. } => match value {
            Literal::Dict(entries) => {
                let mut out = Vec::with_capacity(entries.len());
                for (k, v) in entries {
                    out.push((field_default_from_expr(k)?, field_default_from_expr(v)?));
                }
                Some(FieldDefaultLit::Dict(out))
            }
            other => field_default_from_literal(other),
        },
        Expr::Array { elements, .. } => {
            let mut out = Vec::with_capacity(elements.len());
            for el in elements {
                out.push(field_default_from_expr(el)?);
            }
            Some(FieldDefaultLit::Array(out))
        }
        Expr::Unary {
            op: UnaryOp::Neg,
            expr: inner,
            ..
        } => {
            if neg_operand_is_nested_neg(inner) {
                return None;
            }
            negate_int_or_num(field_default_from_expr(inner)?)
        }
        _ => None,
    }
}

/// Callee binding copied from semantic analysis. Separate from span→type names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MirCallBinding {
    Free(SmolStr),
    Method { recv: SmolStr, method: SmolStr },
}

#[derive(Debug, Default, Clone)]
pub(crate) struct ModuleIndex {
    pub(crate) class_types: IndexMap<SmolStr, Vec<SmolStr>>,
    /// stored property name → type for `self.field` method dispatch.
    pub(crate) class_field_types: IndexMap<SmolStr, IndexMap<SmolStr, SmolStr>>,
    /// /125: inheritance + vtable slot map (class → method → mangled fn).
    pub(crate) class_superclasses: IndexMap<SmolStr, SmolStr>,
    pub(crate) class_vtables: IndexMap<SmolStr, IndexMap<SmolStr, SmolStr>>,
    pub(crate) actor_types: IndexSet<SmolStr>,
    /// types that declare an explicit `deinit`.
    pub(crate) types_with_deinit: IndexSet<SmolStr>,
    /// P0c D7: class/actor declared any `init` (≠ synthetic memberwise `{T}_init`).
    pub(crate) class_explicit_init: IndexSet<SmolStr>,
    /// P0c D7: class/actor has `init()` with empty params (call site pushes 0; body pads).
    pub(crate) class_zero_arg_init: IndexSet<SmolStr>,
    /// Types that declare more than one `init`. Calls select `{Type}__a{arity}_init`.
    pub(crate) init_overload_types: IndexSet<SmolStr>,
    pub(crate) generic_templates: IndexSet<SmolStr>,
    /// S1-I5: type-parameter arity for mono mangling (`compose<A,B,C>` → 3).
    pub(crate) generic_template_arity: IndexMap<SmolStr, usize>,
    pub(crate) dataclass_names: IndexSet<SmolStr>,
    /// Field order for DataClass/Struct memberwise init (MIR pads missing args).
    pub(crate) dataclass_fields: IndexMap<SmolStr, Vec<SmolStr>>,
    /// `(type, field)` → default literal for omitted memberwise / empty-init args (U-33).
    pub(crate) dataclass_field_defaults: IndexMap<(SmolStr, SmolStr), FieldDefaultLit>,
    /// `(type, field)` → non-literal default (`B()`), lowered at init / memberwise pads.
    pub(crate) field_default_exprs: IndexMap<(SmolStr, SmolStr), Expr>,
    /// Free / mangled function → named tuple labels (`st` → `[sum, count]`).
    pub(crate) function_tuple_labels: IndexMap<SmolStr, Vec<Option<SmolStr>>>,
    pub(crate) enum_classes: IndexSet<SmolStr>,
    /// Declared string raw values (`enum Color: String { case r = "R" }`).
    pub(crate) enum_case_raw_str: IndexMap<(SmolStr, SmolStr), String>,
    /// Declared or implicit integer raw values.
    pub(crate) enum_case_raw_int: IndexMap<(SmolStr, SmolStr), i64>,
    pub(crate) final_classes: IndexSet<SmolStr>,
    pub(crate) enum_case_tags: IndexMap<(SmolStr, SmolStr), i64>,
    pub(crate) enum_associated_fields: IndexMap<(SmolStr, SmolStr), Vec<SmolStr>>,
    /// `(type, case)` → associated payload type names for narrowing.
    pub(crate) enum_associated_field_types: IndexMap<(SmolStr, SmolStr), Vec<SmolStr>>,
    pub(crate) function_params: IndexMap<SmolStr, Vec<Option<TypeExpr>>>,
    /// Free-function call-site labels + default exprs (pad omitted args before Call).
    pub(crate) function_param_defaults: IndexMap<SmolStr, Vec<(Option<SmolStr>, Option<Expr>)>>,
    /// Top-level / free function return type names (`make` → `Array<Int>`).
    pub(crate) function_returns: IndexMap<SmolStr, SmolStr>,
    pub(crate) opaque_functions: IndexSet<SmolStr>,
    pub(crate) extension_methods: IndexSet<(SmolStr, SmolStr)>,
    /// Extension method return type names for local inference (`Person.decode` → `Person`).
    pub(crate) extension_method_returns: IndexMap<(SmolStr, SmolStr), SmolStr>,
    /// `(Type, method)` marked `mutating` (enum/struct methods; value-type `self =` write-back).
    pub(crate) mutating_methods: IndexSet<(SmolStr, SmolStr)>,
    pub(crate) static_class_methods: IndexSet<(SmolStr, SmolStr)>,
    /// `(Type, method)` with multiple same-staticness bodies → arity-qualified MIR names.
    pub(crate) arity_overload_methods: IndexSet<(SmolStr, SmolStr)>,
    /// merged extension symbols available for `Call` (e.g. `Array_description`).
    pub(crate) callable_extensions: IndexSet<SmolStr>,
    /// declared protocol names for virtual instance dispatch on protocol-typed refs.
    pub(crate) protocol_names: IndexSet<SmolStr>,
    /// protocol name → method names (witness slot setup + dispatch).
    pub(crate) protocol_methods: IndexMap<SmolStr, Vec<SmolStr>>,
    /// Conforming type → protocol names (`struct Foo: P` / class protocol superclass /
    /// unconditional `extension Foo: P`).
    pub(crate) type_conformances: IndexMap<SmolStr, Vec<SmolStr>>,
    /// S1-I6: protocol default method bodies `(protocol, method)` → `(params, body)`.
    pub(crate) protocol_default_methods:
        IndexMap<(SmolStr, SmolStr), (Vec<syx_ast::Param>, Vec<Stmt>)>,
    pub(crate) property_observers:
        IndexMap<(SmolStr, SmolStr), (Option<Vec<Stmt>>, Option<Vec<Stmt>>)>,
    /// `(type, field)` with desugared `__get_{field}` accessor.
    pub(crate) property_getters: IndexSet<(SmolStr, SmolStr)>,
    /// `(type, field)` with desugared `__set_{field}` accessor.
    pub(crate) property_setters: IndexSet<(SmolStr, SmolStr)>,
    /// `(type, field)` → (global name, mutable).
    pub(crate) static_vars: IndexMap<(SmolStr, SmolStr), (SmolStr, bool)>,
    /// Span-start → NumericKind from semantic contextual typing
    /// (`let x: Int8 = 8`, `let y: Double = 1`). Empty when unused.
    pub(crate) contextual_numeric_kinds: IndexMap<u32, NumericKind>,
    /// Semantic type table: expr `(span.start, span.start+len)` → nominal type name.
    /// Inner and outer exprs that share a start offset stay distinct.
    pub(crate) expr_type_names: IndexMap<(u32, u32), SmolStr>,
    /// Semantic call resolution: callee `(span.start, span.start+len)` → binding.
    /// Member dispatch prefers this when `expr_type_names` misses the receiver.
    pub(crate) call_bindings: IndexMap<(u32, u32), MirCallBinding>,
    /// Top-level `let`/`var` annotated types (`arr: Array<Int>` → for mono mangling).
    pub(crate) global_types: IndexMap<SmolStr, SmolStr>,
    /// R-36: optional source for MIR001/C020 Display `file:line:col`.
    pub(crate) source: Option<SourceFile>,
}

impl ModuleIndex {
    pub(crate) fn lookup_property_observer(
        &self,
        ty: &SmolStr,
        field: &SmolStr,
    ) -> Option<(Option<Vec<Stmt>>, Option<Vec<Stmt>>)> {
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if let Some(obs) = self.property_observers.get(&(t.clone(), field.clone())) {
                return Some(obs.clone());
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    /// U-38: field default literal on `ty` or an ancestor via `class_superclasses`.
    /// First hit wins (subclass literal overrides superclass). ≠ implicit CallSuper.
    pub(crate) fn lookup_field_default(
        &self,
        ty: &SmolStr,
        field: &SmolStr,
    ) -> Option<FieldDefaultLit> {
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if let Some(lit) = self
                .dataclass_field_defaults
                .get(&(t.clone(), field.clone()))
            {
                return Some(lit.clone());
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    /// Non-literal stored default (`var b: B? = B()`) on `ty` or an ancestor.
    pub(crate) fn lookup_field_default_expr(&self, ty: &SmolStr, field: &SmolStr) -> Option<Expr> {
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if let Some(expr) = self.field_default_exprs.get(&(t.clone(), field.clone())) {
                return Some(expr.clone());
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    /// Stored property declared on `ty` itself (not inherited).
    pub(crate) fn has_own_stored_field(&self, ty: &SmolStr, field: &SmolStr) -> bool {
        self.dataclass_fields
            .get(ty)
            .is_some_and(|fs| fs.iter().any(|f| f == field))
            || self
                .class_types
                .get(ty)
                .is_some_and(|fs| fs.iter().any(|f| f == field))
            || self
                .class_field_types
                .get(ty)
                .is_some_and(|m| m.contains_key(field))
    }

    /// Stored property on `ty` or an ancestor class.
    pub(crate) fn has_stored_field(&self, ty: &SmolStr, field: &SmolStr) -> bool {
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if self.has_own_stored_field(&t, field) {
                return true;
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        false
    }

    /// Function installed as `__witness_P_method` for `type_name`.
    /// A subclass that redeclares `P` and inherits the body must point at the
    /// resolved vtable / ancestor getter, not a missing `{Subclass}_{method}`.
    pub(crate) fn protocol_witness_fn(&self, type_name: &SmolStr, method: &SmolStr) -> SmolStr {
        if let Some(vtable) = self.class_vtables.get(type_name) {
            if let Some(fn_name) = vtable.get(method) {
                return fn_name.clone();
            }
        }
        if let Some(field) = method.as_str().strip_prefix("__get_") {
            let field = SmolStr::new(field);
            // Stored `{ get }` uses a FieldGet shell on this type, including
            // when the field itself is inherited from a superclass.
            if self.has_stored_field(type_name, &field) {
                return SmolStr::new(format!(
                    "{type_name}_{}",
                    syx_ast::var_global_getter_method(&field)
                ));
            }
            // Computed getter declared on an ancestor. The subclass vtable
            // already copies that slot; this walk covers a miss.
            let mut cur = self.class_superclasses.get(type_name).cloned();
            while let Some(parent) = cur {
                if self
                    .property_getters
                    .contains(&(parent.clone(), field.clone()))
                    && !self.protocol_names.contains(&parent)
                {
                    return SmolStr::new(format!(
                        "{parent}_{}",
                        syx_ast::var_global_getter_method(&field)
                    ));
                }
                cur = self.class_superclasses.get(&parent).cloned();
            }
            if let Some(getter) = self.property_getter_fn(type_name, &field) {
                return getter;
            }
        }
        SmolStr::new(format!("{type_name}_{method}"))
    }

    /// Declaration conformances plus unconditional extension conformances.
    pub(crate) fn merged_conformances(
        &self,
        type_name: &SmolStr,
        declared: &[SmolStr],
    ) -> Vec<SmolStr> {
        let mut out = declared.to_vec();
        if let Some(extra) = self.type_conformances.get(type_name) {
            for protocol in extra {
                if !out.iter().any(|existing| existing == protocol) {
                    out.push(protocol.clone());
                }
            }
        }
        out
    }

    /// True when `ty` has a user / protocol-default `description` that must win
    /// over the structural `{T}_describe` shell (`"Foo()"`).
    pub(crate) fn prefers_description_method(&self, ty: &SmolStr) -> bool {
        let method = SmolStr::new("description");
        if self
            .extension_method_returns
            .contains_key(&(ty.clone(), method.clone()))
            || self
                .extension_methods
                .contains(&(ty.clone(), method.clone()))
        {
            return true;
        }
        if let Some(protocols) = self.type_conformances.get(ty) {
            for protocol in protocols {
                if self
                    .protocol_default_methods
                    .contains_key(&(protocol.clone(), method.clone()))
                {
                    return true;
                }
            }
        }
        false
    }

    pub(crate) fn property_getter_fn(&self, ty: &SmolStr, field: &SmolStr) -> Option<SmolStr> {
        // R-35: `class C { var count }` must not resolve to `Object.count` getter.
        if self.has_own_stored_field(ty, field)
            && !self.property_getters.contains(&(ty.clone(), field.clone()))
        {
            return None;
        }
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if self.property_getters.contains(&(t.clone(), field.clone())) {
                // Prefer the concrete type mangling when the hit is a protocol
                // superclass/extension default (`Bar___get_label`, not `Labeled___get_`).
                // Inherited bodies are emitted as `{Concrete}___get_{field}`.
                let mangled_ty = if self.protocol_names.contains(&t) && t != *ty {
                    ty.clone()
                } else {
                    t.clone()
                };
                // S1-I8: `4.isEven` types as Int64 but getter mangles as `Int___get_isEven`.
                let raw = SmolStr::new(format!(
                    "{mangled_ty}_{}",
                    syx_ast::var_global_getter_method(field)
                ));
                return Some(remap_platform_int_extension_call(&raw));
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    pub(crate) fn property_setter_fn(&self, ty: &SmolStr, field: &SmolStr) -> Option<SmolStr> {
        if self.has_own_stored_field(ty, field)
            && !self.property_setters.contains(&(ty.clone(), field.clone()))
        {
            return None;
        }
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            if self.property_setters.contains(&(t.clone(), field.clone())) {
                let mangled_ty = if self.protocol_names.contains(&t) && t != *ty {
                    ty.clone()
                } else {
                    t.clone()
                };
                let raw = SmolStr::new(format!(
                    "{mangled_ty}_{}",
                    syx_ast::var_global_setter_method(field)
                ));
                return Some(remap_platform_int_extension_call(&raw));
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    pub(crate) fn static_var_global(
        &self,
        ty: &SmolStr,
        field: &SmolStr,
    ) -> Option<(SmolStr, bool)> {
        self.static_vars.get(&(ty.clone(), field.clone())).cloned()
    }

    pub(crate) fn has_deinit(&self, type_name: &SmolStr) -> bool {
        self.types_with_deinit.contains(type_name)
    }

    /// A subclass runs an ancestor `deinit` even when it declares none.
    /// Scope-exit looks up `{StaticType}_deinit`, so inherited deinits count here.
    pub(crate) fn propagate_inherited_deinits(&mut self) {
        let declared = self.types_with_deinit.clone();
        let classes: Vec<SmolStr> = self.class_types.keys().cloned().collect();
        for ty in classes {
            if declared.contains(&ty) {
                continue;
            }
            let mut cur = self.class_superclasses.get(&ty).cloned();
            while let Some(parent) = cur {
                if declared.contains(&parent) {
                    self.types_with_deinit.insert(ty);
                    break;
                }
                cur = self.class_superclasses.get(&parent).cloned();
            }
        }
    }

    /// Nearest ancestor that declares `deinit`. Synthesized subclass deinits call this.
    pub(crate) fn nearest_declared_deinit_ancestor(
        &self,
        type_name: &SmolStr,
        declared: &IndexSet<SmolStr>,
    ) -> Option<SmolStr> {
        let mut cur = self.class_superclasses.get(type_name).cloned();
        while let Some(parent) = cur {
            if declared.contains(&parent) {
                return Some(parent);
            }
            cur = self.class_superclasses.get(&parent).cloned();
        }
        None
    }

    /// mark `(type, method)` pairs that have multiple same-staticness bodies.
    pub(crate) fn register_arity_overloads(&mut self, type_name: &SmolStr, members: &[Decl]) {
        let mut counts: IndexMap<(bool, SmolStr), usize> = IndexMap::new();
        for member in members {
            if let Decl::Function { name, attrs, .. } = member {
                let is_static = attrs.iter().any(|a| a.name.as_str() == "static");
                *counts.entry((is_static, name.clone())).or_insert(0) += 1;
            }
        }
        for ((_, method), n) in counts {
            if n > 1 {
                self.arity_overload_methods
                    .insert((type_name.clone(), method));
            }
        }
    }

    fn note_explicit_init(&mut self, type_name: &SmolStr, members: &[Decl]) {
        let mut init_count = 0usize;
        let mut inits: Vec<&[syx_ast::Param]> = Vec::new();
        for member in members {
            if let Decl::Init { params, .. } = member {
                init_count += 1;
                self.class_explicit_init.insert(type_name.clone());
                if params.is_empty() {
                    self.class_zero_arg_init.insert(type_name.clone());
                }
                inits.push(params.as_slice());
            }
        }
        if init_count > 1 {
            self.init_overload_types.insert(type_name.clone());
        }
        // Call-site default padding keys `{Type}_init` / `{Type}__aN_init`.
        let overloaded = init_count > 1;
        for params in inits {
            let init_name =
                syx_ast::type_init_fn_name(type_name.as_str(), params.len(), overloaded);
            self.function_param_defaults.insert(
                init_name,
                params
                    .iter()
                    .map(|p| (p.call_site_label().cloned(), p.default.clone()))
                    .collect(),
            );
        }
    }

    /// Register `{Type}_{method}` labels and default expressions for call-site pad.
    fn register_method_param_defaults(
        &mut self,
        type_name: &SmolStr,
        method: &SmolStr,
        params: &[Param],
    ) {
        if method.as_str().starts_with("__get_")
            || method.as_str().starts_with("__set_")
            || is_subscript_accessor_method(method.as_str())
        {
            return;
        }
        let mangled = SmolStr::new(format!("{type_name}_{method}"));
        self.function_params.insert(
            mangled.clone(),
            params.iter().map(|p| p.ty.clone()).collect(),
        );
        self.function_param_defaults.insert(
            mangled,
            params
                .iter()
                .map(|p| (p.call_site_label().cloned(), p.default.clone()))
                .collect(),
        );
    }

    /// Labels and defaults for `{ty}_{method}`, walking `class_superclasses`.
    pub(crate) fn method_param_defaults(
        &self,
        ty: &SmolStr,
        method: &SmolStr,
    ) -> Option<Vec<(Option<SmolStr>, Option<Expr>)>> {
        let mut cur = Some(ty.clone());
        while let Some(t) = cur {
            let raw = SmolStr::new(format!("{t}_{method}"));
            let remapped = remap_platform_int_extension_call(&raw);
            if let Some(d) = self.function_param_defaults.get(&remapped) {
                return Some(d.clone());
            }
            if remapped != raw {
                if let Some(d) = self.function_param_defaults.get(&raw) {
                    return Some(d.clone());
                }
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    /// Declaring type of an inherited extension method. Class-body methods stay
    /// on the receiver (vtable / own mangling). `B().tag()` Calls `A_tag` when
    /// `tag` is declared in `extension A`.
    pub(crate) fn inherited_extension_method_type(
        &self,
        ty: &SmolStr,
        method: &SmolStr,
    ) -> Option<SmolStr> {
        if self
            .class_vtables
            .get(ty)
            .is_some_and(|vt| vt.contains_key(method))
        {
            return None;
        }
        if self
            .extension_methods
            .contains(&(ty.clone(), method.clone()))
        {
            return Some(ty.clone());
        }
        let mut cur = self.class_superclasses.get(ty).cloned();
        while let Some(t) = cur {
            if self
                .extension_methods
                .contains(&(t.clone(), method.clone()))
            {
                return Some(t);
            }
            cur = self.class_superclasses.get(&t).cloned();
        }
        None
    }

    /// Nested class/struct stored defaults must use the mangled `Outer_Inner`
    /// key. Call sites pad omitted fields from this table; missing keys become
    /// `ConstNil` (`Outer.Inner().n` printed `nil` instead of `4`).
    fn register_member_field_defaults(
        &mut self,
        type_name: &SmolStr,
        members: &[Decl],
        class_keys: bool,
    ) {
        for member in members {
            if let Decl::VarGlobal {
                name: field,
                ty,
                init: Some(init_expr),
                ..
            } = member
            {
                let key = if class_keys {
                    syx_ast::var_global_stored_field_name(member).unwrap_or_else(|| field.clone())
                } else {
                    field.clone()
                };
                if let Some(lit) = field_default_from_expr(init_expr) {
                    let ty_name = ty.as_ref().and_then(mir_type_expr_name);
                    let lit = promote_int_default_for_float_field(
                        lit,
                        ty_name.as_ref().map(|s| s.as_str()),
                    );
                    self.dataclass_field_defaults
                        .insert((type_name.clone(), key), lit);
                } else {
                    self.field_default_exprs
                        .insert((type_name.clone(), key), init_expr.clone());
                }
            }
        }
    }

    fn register_nested_type(&mut self, outer: &SmolStr, decl: &Decl) {
        match decl {
            Decl::Class { name, members, .. } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                let fields: Vec<SmolStr> = members
                    .iter()
                    .filter_map(|m| syx_ast::var_global_stored_field_name(m))
                    .collect();
                self.class_types.insert(qualified.clone(), fields);
                for member in members {
                    if let Decl::VarGlobal {
                        name: field, ty, ..
                    } = member
                    {
                        let key = syx_ast::var_global_stored_field_name(member)
                            .unwrap_or_else(|| field.clone());
                        if let Some(field_ty) = ty {
                            if let Some(ty_name) = mir_type_expr_name(field_ty) {
                                self.class_field_types
                                    .entry(qualified.clone())
                                    .or_default()
                                    .insert(key, ty_name);
                            }
                        }
                    }
                    if matches!(
                        member,
                        Decl::Class { .. }
                            | Decl::Struct { .. }
                            | Decl::Enum { .. }
                            | Decl::FinalClass { .. }
                    ) {
                        self.register_nested_type(&qualified, member);
                    }
                }
                self.register_member_field_defaults(&qualified, members, true);
                // Nested designated `init(x:)` must win over synthetic memberwise
                // padding by field name `n`; otherwise `Outer.Inner(x: 5)` drops `5`.
                self.note_explicit_init(&qualified, members);
            }
            Decl::Struct {
                name,
                fields,
                members,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                let mut field_names: Vec<SmolStr> = fields.iter().map(|(f, _)| f.clone()).collect();
                for member in members {
                    if let Some(fname) = syx_ast::var_global_stored_field_name(member) {
                        if !field_names.iter().any(|f| f == &fname) {
                            field_names.push(fname);
                        }
                    }
                    if matches!(
                        member,
                        Decl::Class { .. }
                            | Decl::Struct { .. }
                            | Decl::Enum { .. }
                            | Decl::FinalClass { .. }
                    ) {
                        self.register_nested_type(&qualified, member);
                    }
                }
                self.dataclass_names.insert(qualified.clone());
                self.dataclass_fields
                    .insert(qualified.clone(), field_names.clone());
                self.register_member_field_defaults(&qualified, members, false);
                self.note_explicit_init(&qualified, members);
                self.class_types.insert(qualified, field_names);
            }
            Decl::Enum { name, cases, .. } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.enum_classes.insert(qualified.clone());
                self.class_types.insert(qualified.clone(), vec![]);
                let mut next_tag = 0i64;
                for (case, value, fields) in cases {
                    let tag = if let Some(expr) = value {
                        match expr {
                            Expr::Literal {
                                value: Literal::Integer { value: v, .. },
                                ..
                            } => Some(*v as i64),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    let tag_val = tag.unwrap_or(next_tag);
                    next_tag = tag_val + 1;
                    self.enum_case_tags
                        .insert((qualified.clone(), case.clone()), tag_val);
                    if !fields.is_empty() {
                        self.enum_associated_fields.insert(
                            (qualified.clone(), case.clone()),
                            fields.iter().map(|(f, _)| f.clone()).collect(),
                        );
                        self.enum_associated_field_types.insert(
                            (qualified.clone(), case.clone()),
                            payload_type_names(fields),
                        );
                    }
                }
            }
            Decl::FinalClass { name, variants, .. } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.final_classes.insert(qualified.clone());
                self.class_types.insert(qualified.clone(), vec![]);
                let mut next_tag = 0i64;
                for (variant, fields) in variants {
                    let tag_val = next_tag;
                    next_tag += 1;
                    self.enum_case_tags
                        .insert((qualified.clone(), variant.clone()), tag_val);
                    if !fields.is_empty() {
                        self.enum_associated_fields.insert(
                            (qualified.clone(), variant.clone()),
                            fields.iter().map(|(f, _)| f.clone()).collect(),
                        );
                        self.enum_associated_field_types.insert(
                            (qualified.clone(), variant.clone()),
                            payload_type_names(fields),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn from_module(module: &Module) -> Self {
        let mut idx = Self {
            dataclass_names: IndexSet::new(),
            ..Self::default()
        };
        for decl in &module.decls {
            match decl {
                Decl::DataClass { name, fields, .. } => {
                    idx.dataclass_names.insert(name.clone());
                    idx.dataclass_fields.insert(
                        name.clone(),
                        fields.iter().map(|(f, _)| f.clone()).collect(),
                    );
                    for (field, ty) in fields {
                        if let Some(ty_name) = mir_type_expr_name(ty) {
                            idx.class_field_types
                                .entry(name.clone())
                                .or_default()
                                .insert(field.clone(), ty_name);
                        }
                    }
                }
                Decl::Struct {
                    name,
                    fields,
                    members,
                    ..
                } => {
                    // U-0: register instance method return types so
                    // `let p = x.joining(...); p.normalized()` keeps recv typed
                    // (else MIR falls through to ObjectGet of the method name).
                    idx.dataclass_names.insert(name.clone());
                    for (field, ty) in fields {
                        if let Some(ty_name) = mir_type_expr_name(ty) {
                            idx.class_field_types
                                .entry(name.clone())
                                .or_default()
                                .insert(field.clone(), ty_name);
                        }
                    }
                    let mut field_names: Vec<SmolStr> =
                        fields.iter().map(|(f, _)| f.clone()).collect();
                    for member in members {
                        if let Some(fname) = syx_ast::var_global_stored_field_name(member) {
                            if !field_names.iter().any(|f| f == &fname) {
                                field_names.push(fname);
                            }
                        }
                        if let Decl::VarGlobal {
                            name: field, ty, ..
                        } = member
                        {
                            if ty.as_ref().and_then(mir_type_expr_name).as_deref()
                                == Some("Closure")
                            {
                                idx.class_field_types
                                    .entry(name.clone())
                                    .or_default()
                                    .insert(field.clone(), SmolStr::new("Closure"));
                            }
                        }
                        if let Decl::VarGlobal {
                            name: field,
                            ty,
                            init: Some(init_expr),
                            ..
                        } = member
                        {
                            // U-33…U-37: Integer / Bool / String / Double / unary Neg + Int→float.
                            if let Some(lit) = field_default_from_expr(init_expr) {
                                let ty_name = ty.as_ref().and_then(mir_type_expr_name);
                                let lit = promote_int_default_for_float_field(
                                    lit,
                                    ty_name.as_ref().map(|s| s.as_str()),
                                );
                                idx.dataclass_field_defaults
                                    .insert((name.clone(), field.clone()), lit);
                            } else {
                                idx.field_default_exprs
                                    .insert((name.clone(), field.clone()), init_expr.clone());
                            }
                        }
                        if let Decl::Function {
                            name: method,
                            params,
                            return_type,
                            attrs,
                            ..
                        } = member
                        {
                            idx.register_method_param_defaults(name, method, params);
                            // E12: struct computed `{ get }` desugars to `__get_` —
                            // index like Class so `r.area` → Call(__get_area).
                            if let Some(field) = method.as_str().strip_prefix("__get_") {
                                idx.property_getters
                                    .insert((name.clone(), SmolStr::new(field)));
                            }
                            if let Some(field) = method.as_str().strip_prefix("__set_") {
                                idx.property_setters
                                    .insert((name.clone(), SmolStr::new(field)));
                            }
                            if attrs.iter().any(|a| a.name.as_str() == "static") {
                                idx.static_class_methods
                                    .insert((name.clone(), method.clone()));
                            }
                            if attrs.iter().any(|a| a.name.as_str() == "mutating") {
                                idx.mutating_methods.insert((name.clone(), method.clone()));
                            }
                            // Struct `subscript` desugars to `__subscript_get` / `__subscript_set`
                            // (or arity-mangled `__subscript_get__aN`). Index lowering dispatches
                            // through `extension_methods`.
                            if is_subscript_accessor_method(method.as_str()) {
                                idx.extension_methods.insert((name.clone(), method.clone()));
                            }
                            if let Some(ret) = return_type.as_ref().and_then(mir_type_expr_name) {
                                idx.extension_method_returns
                                    .insert((name.clone(), method.clone()), ret.clone());
                                let mangled = SmolStr::new(format!("{name}_{method}"));
                                idx.function_returns.insert(mangled, ret);
                            }
                            if let Some(labels) =
                                return_type.as_ref().and_then(tuple_labels_from_type)
                            {
                                let mangled = SmolStr::new(format!("{name}_{method}"));
                                idx.function_tuple_labels.insert(mangled, labels);
                            }
                        }
                    }
                    idx.dataclass_fields.insert(name.clone(), field_names);
                    // Explicit `init` must win over memberwise field padding.
                    // Otherwise `Grid()` pads `cells` with nil and the memberwise
                    // shell replaces the body that fills the stored array.
                    idx.note_explicit_init(name, members);
                    for member in members {
                        if matches!(
                            member,
                            Decl::Class { .. }
                                | Decl::Struct { .. }
                                | Decl::Enum { .. }
                                | Decl::FinalClass { .. }
                        ) {
                            idx.register_nested_type(name, member);
                        }
                    }
                    idx.register_arity_overloads(name, members);
                }
                Decl::VarGlobal {
                    attrs,
                    name,
                    mutable,
                    will_set,
                    did_set,
                    ty,
                    ..
                } => {
                    if let Some(type_name) = ty.as_ref().and_then(mir_type_expr_name) {
                        idx.global_types.insert(name.clone(), type_name);
                    }
                    if let Some(attr) = attrs.iter().find(|a| a.name.as_str() == "syx_static_var") {
                        if attr.args.len() >= 2 {
                            let type_key = match &attr.args[0] {
                                syx_ast::AttributeArg::Ident(s) => s.clone(),
                                syx_ast::AttributeArg::String(s) => SmolStr::new(s.as_str()),
                            };
                            let field_key = match &attr.args[1] {
                                syx_ast::AttributeArg::Ident(s) => s.clone(),
                                syx_ast::AttributeArg::String(s) => SmolStr::new(s.as_str()),
                            };
                            idx.static_vars.insert(
                                (type_key.clone(), field_key.clone()),
                                (name.clone(), *mutable),
                            );
                            if will_set.is_some() || did_set.is_some() {
                                idx.property_observers.insert(
                                    (type_key, field_key),
                                    (will_set.clone(), did_set.clone()),
                                );
                            }
                        }
                    }
                }
                Decl::Function {
                    name,
                    params,
                    type_params,
                    return_type,
                    ..
                } if type_params.is_empty() => {
                    idx.function_params
                        .insert(name.clone(), params.iter().map(|p| p.ty.clone()).collect());
                    idx.function_param_defaults.insert(
                        name.clone(),
                        params
                            .iter()
                            .map(|p| (p.call_site_label().cloned(), p.default.clone()))
                            .collect(),
                    );
                    if let Some(ret) = return_type.as_ref().and_then(mir_type_expr_name) {
                        idx.function_returns.insert(name.clone(), ret);
                    }
                    if let Some(labels) = return_type.as_ref().and_then(tuple_labels_from_type) {
                        idx.function_tuple_labels.insert(name.clone(), labels);
                    }
                    if matches!(return_type, Some(TypeExpr::OpaqueSome(_))) {
                        idx.opaque_functions.insert(name.clone());
                    }
                }
                Decl::Function {
                    name, type_params, ..
                } if !type_params.is_empty() => {
                    idx.generic_templates.insert(name.clone());
                    idx.generic_template_arity
                        .insert(name.clone(), type_params.len());
                }
                Decl::Protocol { name, methods, .. } => {
                    idx.protocol_names.insert(name.clone());
                    let mut method_names: Vec<SmolStr> = Vec::new();
                    for m in methods {
                        if let Decl::VarGlobal {
                            name: field,
                            computed_getter,
                            computed_setter,
                            ..
                        } = m
                        {
                            if computed_getter.is_some() {
                                let getter = SmolStr::new(format!("__get_{field}"));
                                if !method_names.iter().any(|n| n == &getter) {
                                    method_names.push(getter);
                                }
                            }
                            if computed_setter.is_some() {
                                let setter = SmolStr::new(format!("__set_{field}"));
                                if !method_names.iter().any(|n| n == &setter) {
                                    method_names.push(setter);
                                }
                            }
                        }
                        if let Decl::Function {
                            name: method,
                            params,
                            body,
                            ..
                        } = m
                        {
                            idx.register_method_param_defaults(name, method, params);
                            if !method_names.iter().any(|n| n == method) {
                                method_names.push(method.clone());
                            }
                            // Prefer the declaration that carries a default body.
                            if !body.is_empty() {
                                idx.protocol_default_methods.insert(
                                    (name.clone(), method.clone()),
                                    (params.clone(), body.clone()),
                                );
                            }
                        }
                    }
                    idx.protocol_methods.insert(name.clone(), method_names);
                }
                Decl::Class { name, members, .. } | Decl::Actor { name, members, .. } => {
                    let fields: Vec<SmolStr> = members
                        .iter()
                        .filter_map(syx_ast::var_global_stored_field_name)
                        .collect();
                    idx.class_types.insert(name.clone(), fields);
                    for member in members {
                        if let Decl::VarGlobal {
                            name: field,
                            ty,
                            init,
                            ..
                        } = member
                        {
                            let key = syx_ast::var_global_stored_field_name(member)
                                .unwrap_or_else(|| field.clone());
                            if let Some(field_ty) = ty {
                                if let Some(ty_name) = mir_type_expr_name(field_ty) {
                                    idx.class_field_types
                                        .entry(name.clone())
                                        .or_default()
                                        .insert(key.clone(), ty_name);
                                }
                            }
                            // R-35 / U-33…U-37: Int / Bool / String / Double / unary Neg + Int→float.
                            // Untyped `var n = 0` still pads the synthetic init (else Nil).
                            if let Some(init_expr) = init {
                                if let Some(lit) = field_default_from_expr(init_expr) {
                                    let ty_name = ty.as_ref().and_then(mir_type_expr_name);
                                    let lit = promote_int_default_for_float_field(
                                        lit,
                                        ty_name.as_ref().map(|s| s.as_str()),
                                    );
                                    idx.dataclass_field_defaults
                                        .insert((name.clone(), key), lit);
                                } else {
                                    // G18: `B()` and other non-foldable defaults must construct.
                                    idx.field_default_exprs
                                        .insert((name.clone(), key), init_expr.clone());
                                }
                            }
                        }
                    }
                    if members.iter().any(|m| matches!(m, Decl::Deinit { .. })) {
                        idx.types_with_deinit.insert(name.clone());
                    }
                    idx.note_explicit_init(name, members);
                    for member in members {
                        if let Decl::VarGlobal {
                            name: field,
                            will_set,
                            did_set,
                            ..
                        } = member
                        {
                            if will_set.is_some() || did_set.is_some() {
                                idx.property_observers.insert(
                                    (name.clone(), field.clone()),
                                    (will_set.clone(), did_set.clone()),
                                );
                            }
                        }
                        if let Decl::Function {
                            name: method,
                            params,
                            type_params,
                            attrs,
                            return_type,
                            ..
                        } = member
                        {
                            idx.register_method_param_defaults(name, method, params);
                            if let Some(field) = method.as_str().strip_prefix("__get_") {
                                idx.property_getters
                                    .insert((name.clone(), SmolStr::new(field)));
                            }
                            if let Some(field) = method.as_str().strip_prefix("__set_") {
                                idx.property_setters
                                    .insert((name.clone(), SmolStr::new(field)));
                            }
                            if attrs.iter().any(|a| a.name.as_str() == "static") {
                                idx.static_class_methods
                                    .insert((name.clone(), method.clone()));
                            }
                            // Custom `subscript` desugars to a class method. Index
                            // lowering dispatches through `extension_methods`.
                            if is_subscript_accessor_method(method.as_str()) {
                                idx.extension_methods.insert((name.clone(), method.clone()));
                            }
                            if let Some(ret) = return_type.as_ref().and_then(mir_type_expr_name) {
                                idx.extension_method_returns
                                    .insert((name.clone(), method.clone()), ret.clone());
                                let mangled = SmolStr::new(format!("{name}_{method}"));
                                idx.function_returns.insert(mangled, ret);
                            }
                            if let Some(labels) =
                                return_type.as_ref().and_then(tuple_labels_from_type)
                            {
                                let mangled = SmolStr::new(format!("{name}_{method}"));
                                idx.function_tuple_labels.insert(mangled, labels);
                            }
                            if !type_params.is_empty()
                                && attrs.iter().any(|a| a.name.as_str() == "static")
                            {
                                idx.generic_templates
                                    .insert(SmolStr::new(format!("{name}_{method}")));
                            }
                        }
                        if let Decl::OperatorFunc {
                            op, return_type, ..
                        } = member
                        {
                            if let Some(ret) = return_type.as_ref().and_then(mir_type_expr_name) {
                                idx.extension_method_returns
                                    .insert((name.clone(), op.clone()), ret);
                            }
                        }
                    }
                    if matches!(decl, Decl::Actor { .. }) {
                        idx.actor_types.insert(name.clone());
                    }
                    for member in members {
                        if matches!(
                            member,
                            Decl::Class { .. }
                                | Decl::Struct { .. }
                                | Decl::Enum { .. }
                                | Decl::FinalClass { .. }
                        ) {
                            idx.register_nested_type(name, member);
                        }
                    }
                    idx.register_arity_overloads(name, members);
                }
                Decl::Enum { name, cases, .. } => {
                    idx.enum_classes.insert(name.clone());
                    let mut next_tag = 0i64;
                    for (case, value, fields) in cases {
                        let tag = if let Some(expr) = value {
                            match expr {
                                Expr::Literal {
                                    value: Literal::Integer { value: v, .. },
                                    ..
                                } => Some(*v as i64),
                                _ => None,
                            }
                        } else {
                            None
                        };
                        let tag_val = tag.unwrap_or(next_tag);
                        next_tag = tag_val + 1;
                        idx.enum_case_tags
                            .insert((name.clone(), case.clone()), tag_val);
                        match value {
                            Some(Expr::Literal {
                                value: Literal::String(s),
                                ..
                            }) => {
                                idx.enum_case_raw_str
                                    .insert((name.clone(), case.clone()), s.clone());
                            }
                            _ => {
                                idx.enum_case_raw_int
                                    .insert((name.clone(), case.clone()), tag_val);
                            }
                        }
                        if !fields.is_empty() {
                            idx.enum_associated_fields.insert(
                                (name.clone(), case.clone()),
                                fields.iter().map(|(f, _)| f.clone()).collect(),
                            );
                            idx.enum_associated_field_types
                                .insert((name.clone(), case.clone()), payload_type_names(fields));
                        }
                    }
                }
                Decl::FinalClass { name, variants, .. } => {
                    idx.final_classes.insert(name.clone());
                    for (variant, fields) in variants {
                        if !fields.is_empty() {
                            idx.enum_associated_fields.insert(
                                (name.clone(), variant.clone()),
                                fields.iter().map(|(f, _)| f.clone()).collect(),
                            );
                            idx.enum_associated_field_types.insert(
                                (name.clone(), variant.clone()),
                                payload_type_names(fields),
                            );
                        }
                    }
                }
                Decl::Extension {
                    type_name, methods, ..
                } => {
                    // Enum methods/`init` are synthesized as Extension. Register
                    // custom enum `init` so `Port(value:)` → `Port_init`. Do not
                    // mark dataclass/class extension `init()` the same way —
                    // that breaks `Point()` memberwise/default padding (MIR004).
                    if idx.enum_classes.contains(type_name) {
                        idx.note_explicit_init(type_name, methods);
                    }
                    for method in methods {
                        if let Decl::Function {
                            name,
                            return_type,
                            attrs,
                            params,
                            body,
                            ..
                        } = method
                        {
                            if attrs.iter().any(|a| a.name.as_str() == "mutating") {
                                idx.mutating_methods
                                    .insert((type_name.clone(), name.clone()));
                            }
                            for ty_alias in platform_int_extension_aliases(type_name) {
                                idx.register_method_param_defaults(&ty_alias, name, params);
                            }
                            // E13: `extension P { func f() { … } }` is a protocol default body.
                            if idx.protocol_names.contains(type_name) && !body.is_empty() {
                                idx.protocol_default_methods.insert(
                                    (type_name.clone(), name.clone()),
                                    (params.clone(), body.clone()),
                                );
                                if !idx
                                    .protocol_methods
                                    .entry(type_name.clone())
                                    .or_default()
                                    .iter()
                                    .any(|m| m == name)
                                {
                                    idx.protocol_methods
                                        .entry(type_name.clone())
                                        .or_default()
                                        .push(name.clone());
                                }
                            }
                            // S1-I7: `extension Int` also answers `Int64`/`Int32` receivers.
                            for ty_alias in platform_int_extension_aliases(type_name) {
                                idx.extension_methods
                                    .insert((ty_alias.clone(), name.clone()));
                                if let Some(ret) = return_type.as_ref().and_then(mir_type_expr_name)
                                {
                                    idx.extension_method_returns
                                        .insert((ty_alias.clone(), name.clone()), ret);
                                }
                                if attrs.iter().any(|a| a.name.as_str() == "static") {
                                    idx.static_class_methods
                                        .insert((ty_alias.clone(), name.clone()));
                                }
                                if let Some(field) = name.as_str().strip_prefix("__get_") {
                                    idx.property_getters
                                        .insert((ty_alias.clone(), SmolStr::new(field)));
                                }
                                if let Some(field) = name.as_str().strip_prefix("__set_") {
                                    idx.property_setters
                                        .insert((ty_alias.clone(), SmolStr::new(field)));
                                }
                            }
                        }
                        // S1-I7: `extension Point { init() { self.init(x: 0, y: 0) } }`
                        // → memberwise defaults so `Point()` pads 0,0 (shell init stays).
                        if let Decl::Init { params, body, .. } = method {
                            if params.is_empty() {
                                register_extension_init_literal_defaults(&mut idx, type_name, body);
                            }
                        }
                    }
                    for ty_alias in platform_int_extension_aliases(type_name) {
                        idx.register_arity_overloads(&ty_alias, methods);
                    }
                }
                _ => {}
            }
        }
        for decl in &module.decls {
            let Decl::Class {
                name,
                members,
                superclass,
                ..
            } = decl
            else {
                continue;
            };
            if let Some(base) = superclass {
                idx.class_superclasses.insert(name.clone(), base.clone());
            }
            let mut vtable = idx
                .class_superclasses
                .get(name)
                .and_then(|base| idx.class_vtables.get(base))
                .cloned()
                .unwrap_or_default();
            for member in members {
                let Decl::Function {
                    name: method,
                    type_params,
                    attrs,
                    ..
                } = member
                else {
                    continue;
                };
                if !type_params.is_empty() || attrs.iter().any(|a| a.name.as_str() == "static") {
                    continue;
                }
                vtable.insert(method.clone(), SmolStr::new(format!("{name}_{method}")));
            }
            idx.class_vtables.insert(name.clone(), vtable);
        }
        // Protocol extension computed `{ get }` / `{ set }` accessors are indexed
        // under the protocol name. Conforming structs do not walk `class_superclasses`,
        // so without a second pass `Foo().label` falls through to FieldGet → nil even
        // though `emit_inherited_protocol_defaults` already emitted `Foo___get_label`.
        idx.propagate_protocol_extension_property_accessors(module);
        idx.propagate_protocol_default_method_params();
        idx.fill_unannotated_global_types(module);
        idx
    }

    /// Unannotated top-level `let` / `var` inits, after every type is registered.
    /// Declaration order lets a later binding copy an earlier global's type.
    fn fill_unannotated_global_types(&mut self, module: &Module) {
        for decl in &module.decls {
            let Decl::VarGlobal {
                name,
                ty,
                init: Some(init),
                ..
            } = decl
            else {
                continue;
            };
            if ty.is_some() || self.global_types.contains_key(name) {
                continue;
            }
            if let Some(type_name) = varglobal_init_type(init, self) {
                self.global_types.insert(name.clone(), type_name);
            }
        }
    }

    /// Conforming types that inherit a protocol default method also inherit its
    /// call-site labels and default expressions (`C().f(a: 1)` pads `b`).
    fn propagate_protocol_default_method_params(&mut self) {
        let type_conformances = self.type_conformances.clone();
        for (ty, protocols) in &type_conformances {
            for protocol in protocols {
                let Some(methods) = self.protocol_methods.get(protocol).cloned() else {
                    continue;
                };
                for method in methods {
                    let dest = SmolStr::new(format!("{ty}_{method}"));
                    if self.function_param_defaults.contains_key(&dest) {
                        continue;
                    }
                    let src = SmolStr::new(format!("{protocol}_{method}"));
                    if let Some(defaults) = self.function_param_defaults.get(&src).cloned() {
                        self.function_param_defaults.insert(dest.clone(), defaults);
                    }
                    if let Some(params) = self.function_params.get(&src).cloned() {
                        self.function_params.insert(dest, params);
                    }
                }
            }
        }
    }

    /// Register `(ConformingType, field)` for protocol-extension `__get_`/`__set_`
    /// defaults so concrete receivers Call `{Type}___get_{field}` instead of FieldGet.
    fn propagate_protocol_extension_property_accessors(&mut self, module: &Module) {
        for decl in &module.decls {
            match decl {
                Decl::Struct {
                    name, conformances, ..
                }
                | Decl::Actor {
                    name, conformances, ..
                }
                | Decl::Enum {
                    name, conformances, ..
                } => {
                    if !conformances.is_empty() {
                        self.type_conformances
                            .insert(name.clone(), conformances.clone());
                    }
                }
                Decl::Class {
                    name,
                    conformances,
                    superclass,
                    ..
                } => {
                    let mut merged = conformances.clone();
                    if let Some(base) = superclass {
                        if self.protocol_names.contains(base) && !merged.iter().any(|c| c == base) {
                            merged.push(base.clone());
                        }
                    }
                    if !merged.is_empty() {
                        self.type_conformances.insert(name.clone(), merged);
                    }
                }
                _ => {}
            }
        }
        // Unconditional `extension T: P` is a conformance even when `T` omitted
        // `: P` on the type declaration. Init shells read this table to install
        // `__witness_P_*`; a declaration-only scan left param / `Array<P>` empty.
        for decl in &module.decls {
            let Decl::Extension {
                type_name,
                conformances,
                where_clause,
                ..
            } = decl
            else {
                continue;
            };
            if conformances.is_empty() || !where_clause.is_empty() {
                continue;
            }
            let entry = self.type_conformances.entry(type_name.clone()).or_default();
            for protocol in conformances {
                if !entry.iter().any(|existing| existing == protocol) {
                    entry.push(protocol.clone());
                }
            }
        }
        let type_conformances = self.type_conformances.clone();
        let mut proto_getters: Vec<(SmolStr, SmolStr)> = self
            .property_getters
            .iter()
            .filter(|(ty, _)| self.protocol_names.contains(ty))
            .cloned()
            .collect();
        let mut proto_setters: Vec<(SmolStr, SmolStr)> = self
            .property_setters
            .iter()
            .filter(|(ty, _)| self.protocol_names.contains(ty))
            .cloned()
            .collect();
        for ((protocol, method), _) in &self.protocol_default_methods {
            if !self.protocol_names.contains(protocol) {
                continue;
            }
            if let Some(field) = method.as_str().strip_prefix("__get_") {
                let key = (protocol.clone(), SmolStr::new(field));
                if !proto_getters.iter().any(|e| e == &key) {
                    proto_getters.push(key);
                }
            }
            if let Some(field) = method.as_str().strip_prefix("__set_") {
                let key = (protocol.clone(), SmolStr::new(field));
                if !proto_setters.iter().any(|e| e == &key) {
                    proto_setters.push(key);
                }
            }
        }
        for (ty, protocols) in &type_conformances {
            for protocol in protocols {
                for (proto, field) in &proto_getters {
                    if proto != protocol {
                        continue;
                    }
                    // Stored fields keep FieldGet / synthesized FieldGet shells.
                    if self.has_own_stored_field(ty, field) {
                        continue;
                    }
                    self.property_getters.insert((ty.clone(), field.clone()));
                }
                for (proto, field) in &proto_setters {
                    if proto != protocol {
                        continue;
                    }
                    if self.has_own_stored_field(ty, field) {
                        continue;
                    }
                    self.property_setters.insert((ty.clone(), field.clone()));
                }
            }
        }
    }
}

/// S1-I7 / U-40: `self.init(x: 0, y: 1.5, …)` → ordered `(field, FieldDefaultLit)` pairs.
/// All-or-nothing: any arg that `field_default_from_expr` rejects drops the whole call.
pub(crate) fn extension_init_literal_fields(
    body: &[Stmt],
) -> Option<Vec<(SmolStr, FieldDefaultLit)>> {
    for stmt in body {
        let Stmt::Expr { expr, .. } = stmt else {
            continue;
        };
        let Expr::Call { callee, args, .. } = expr else {
            continue;
        };
        let Expr::Member { object, name, .. } = callee.as_ref() else {
            continue;
        };
        if name.as_str() != "init" {
            continue;
        }
        let is_self = matches!(
            object.as_ref(),
            Expr::Ident { name, .. } if name.as_str() == "self"
        );
        if !is_self {
            continue;
        }
        let mut out = Vec::new();
        for arg in args {
            let label = arg.label.as_ref()?;
            let lit = field_default_from_expr(&arg.value)?;
            out.push((label.clone(), lit));
        }
        if !out.is_empty() {
            return Some(out);
        }
    }
    None
}

/// S1-I7 / U-40: pull `self.init(...)` literals into memberwise default pad table.
pub(crate) fn register_extension_init_literal_defaults(
    idx: &mut ModuleIndex,
    type_name: &SmolStr,
    body: &[Stmt],
) {
    if let Some(fields) = extension_init_literal_fields(body) {
        for (field, lit) in fields {
            idx.dataclass_field_defaults
                .insert((type_name.clone(), field), lit);
        }
    }
}

/// S1-I7: `extension Int` method tables also key under platform Int64/Int32.
pub(crate) fn platform_int_extension_aliases(type_name: &SmolStr) -> Vec<SmolStr> {
    match type_name.as_str() {
        "Int" => vec![
            type_name.clone(),
            SmolStr::new("Int64"),
            SmolStr::new("Int32"),
        ],
        "Int64" | "Int32" => vec![type_name.clone(), SmolStr::new("Int")],
        _ => vec![type_name.clone()],
    }
}

/// Literal receivers type as Int64/Int32; `extension Int` mangles as `Int_*`.
pub(crate) fn remap_platform_int_extension_call(name: &SmolStr) -> SmolStr {
    for (from, to) in [("Int64_", "Int_"), ("Int32_", "Int_")] {
        if let Some(rest) = name.as_str().strip_prefix(from) {
            return SmolStr::new(format!("{to}{rest}"));
        }
    }
    name.clone()
}

fn varglobal_init_type(init: &Expr, idx: &ModuleIndex) -> Option<SmolStr> {
    let init = peel_varglobal_groups(init);
    match init {
        Expr::Literal {
            value: Literal::String(_) | Literal::Interpolated(_),
            ..
        } => Some(SmolStr::new("String")),
        Expr::Literal {
            value: Literal::Dict(_),
            ..
        } => Some(SmolStr::new("Object")),
        Expr::Literal {
            value: Literal::Bool(_),
            ..
        } => Some(SmolStr::new("Bool")),
        Expr::Literal {
            value: Literal::Integer { suffix, .. },
            ..
        } => Some(varglobal_integer_type(suffix)),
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
        Expr::Array { .. } => Some(SmolStr::new("Array")),
        Expr::KeyPath { .. } => Some(SmolStr::new("KeyPath")),
        Expr::Ident { name, .. } => idx.global_types.get(name).cloned(),
        Expr::Call { callee, .. } => {
            if let Some(mangled) = syx_ast::nested_type_ctor_mangled(callee) {
                return Some(mangled);
            }
            if let Expr::Ident { name, .. } = callee.as_ref() {
                if idx.dataclass_names.contains(name)
                    || idx.class_types.contains_key(name)
                    || idx.actor_types.contains(name)
                    || idx.enum_classes.contains(name)
                {
                    return Some(name.clone());
                }
                return idx.function_returns.get(name).cloned();
            }
            None
        }
        Expr::Member { object, name, .. } => {
            if let Expr::Ident {
                name: type_name, ..
            } = object.as_ref()
            {
                if idx.enum_classes.contains(type_name)
                    && idx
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

fn peel_varglobal_groups(expr: &Expr) -> &Expr {
    match expr {
        Expr::Group { expr, .. } => peel_varglobal_groups(expr),
        other => other,
    }
}

fn varglobal_integer_type(suffix: &Option<SmolStr>) -> SmolStr {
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

/// Map a source type name onto the MIR nominal (`Outer.Inner` → `Outer_Inner`).
pub(crate) fn canonical_nominal_type(name: &str, module: &ModuleIndex) -> SmolStr {
    if module.dataclass_names.contains(name)
        || module.class_types.contains_key(name)
        || module.actor_types.contains(name)
        || module.enum_classes.contains(name)
    {
        return SmolStr::new(name);
    }
    if let Some(inner) = name
        .strip_prefix("Array<")
        .and_then(|s| s.strip_suffix('>'))
    {
        let inner_c = canonical_nominal_type(inner, module);
        return SmolStr::new(format!("Array<{inner_c}>"));
    }
    if let Some(inner) = name.strip_prefix("Set<").and_then(|s| s.strip_suffix('>')) {
        let inner_c = canonical_nominal_type(inner, module);
        return SmolStr::new(format!("Set<{inner_c}>"));
    }
    if let Some(inner) = name.strip_suffix('?') {
        let inner_c = canonical_nominal_type(inner, module);
        return SmolStr::new(format!("{inner_c}?"));
    }
    if let Some(inner) = name
        .strip_prefix("Optional<")
        .and_then(|s| s.strip_suffix('>'))
    {
        let inner_c = canonical_nominal_type(inner, module);
        return SmolStr::new(format!("Optional<{inner_c}>"));
    }
    if name.contains('.') {
        let mangled = name.replace('.', "_");
        if module.dataclass_names.contains(mangled.as_str())
            || module.class_types.contains_key(mangled.as_str())
            || module.actor_types.contains(mangled.as_str())
            || module.enum_classes.contains(mangled.as_str())
        {
            return SmolStr::new(mangled);
        }
    }
    SmolStr::new(name)
}

pub(crate) fn mir_type_expr_name(ty: &TypeExpr) -> Option<SmolStr> {
    match ty {
        TypeExpr::Named { name, generics } if !generics.is_empty() => {
            let mut parts = Vec::with_capacity(generics.len());
            for arg in generics {
                parts.push(mir_type_expr_name(arg)?.to_string());
            }
            Some(SmolStr::new(format!(
                "{}<{}>",
                name.as_str(),
                parts.join(", ")
            )))
        }
        TypeExpr::Named { name, .. } => Some(name.clone()),
        TypeExpr::Array(inner) => Some(SmolStr::new(format!(
            "Array<{}>",
            mir_type_expr_name(inner)?.as_str()
        ))),
        TypeExpr::Optional(inner) => {
            let inner_name = mir_type_expr_name(inner)?;
            Some(SmolStr::new(format!("{inner_name}?")))
        }
        TypeExpr::Dictionary { key, value } => {
            match (mir_type_expr_name(key), mir_type_expr_name(value)) {
                (Some(key_name), Some(value_name)) => Some(SmolStr::new(format!(
                    "Dictionary<{key_name}, {value_name}>"
                ))),
                _ => Some(SmolStr::new("Dictionary")),
            }
        }
        // S1-I7: `(Int) -> Void` stored properties dispatch via CallClosure.
        TypeExpr::Function { .. } => Some(SmolStr::new("Closure")),
        TypeExpr::Tuple { .. } => Some(SmolStr::new("Tuple")),
        // `some P` / `any P`: callers see protocol `P` for witness method dispatch.
        TypeExpr::OpaqueSome(inner) | TypeExpr::OpaqueAny(inner) => mir_type_expr_name(inner),
        _ => None,
    }
}

pub(crate) fn tuple_labels_from_type(ty: &TypeExpr) -> Option<Vec<Option<SmolStr>>> {
    match ty {
        TypeExpr::Tuple { elements } => {
            Some(elements.iter().map(|(label, _)| label.clone()).collect())
        }
        _ => None,
    }
}

pub(crate) fn tuple_elem_type_names(ty: &TypeExpr) -> Option<Vec<SmolStr>> {
    match ty {
        TypeExpr::Tuple { elements } => Some(
            elements
                .iter()
                .map(|(_, elem)| mir_type_expr_name(elem).unwrap_or_else(|| SmolStr::new("")))
                .collect(),
        ),
        _ => None,
    }
}

pub(crate) fn function_param_type_names(ty: &TypeExpr) -> Option<Vec<SmolStr>> {
    match ty {
        TypeExpr::Function { params, .. } => Some(
            params
                .iter()
                .map(|param| mir_type_expr_name(param).unwrap_or_else(|| SmolStr::new("")))
                .collect(),
        ),
        _ => None,
    }
}

fn payload_type_names(fields: &[(SmolStr, TypeExpr)]) -> Vec<SmolStr> {
    fields
        .iter()
        .map(|(_, ty)| mir_type_expr_name(ty).unwrap_or_else(|| SmolStr::new("")))
        .collect()
}

pub(crate) fn type_name_is_dictionary(name: &str) -> bool {
    name == "Dictionary" || name.starts_with("Dictionary<")
}

pub(crate) fn type_name_is_collection(name: &str) -> bool {
    crate::type_name_is_array(name)
        || crate::type_name_is_set(name)
        || type_name_is_dictionary(name)
}
