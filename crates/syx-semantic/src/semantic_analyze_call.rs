//! SYX semantic analyze_call face (S2-I254).
//! Zero-semantics peel from semantic_analyzer.rs.

use crate::import_resolver::{
    check_import_member_access as check_import_access, ImportAccessError,
};
use crate::semantic_analyzer::{CallBinding, SemanticAnalyzer};
use crate::type_checker::check_assignable;
use crate::{
    expr_span, expr_span_start, is_compatible, is_retired_collection_methodcall,
    reflect_type_lower, simd_lanes_from_type_name, type_collection_surface, type_expr_to_id,
    type_expr_to_id_with_aliases, type_id_to_diag_name, type_id_to_ir_name, type_id_to_name,
    type_name_to_id, Scope,
    ScopeError, Symbol, TypeId,
};
use smol_str::SmolStr;
use syx_ast::{CallArg, Expr, Literal, ParamLabel, UnaryOp};
use syx_diagnostics::{SyxDiagnostic, SyxResult};
use syx_stdlib::{
    from_suffix, host_fn_id_by_name, host_fn_index_by_name, host_fn_return_type,
    host_return_type_by_name, is_float, is_implicit_convertible, is_integer, lookup_array_method,
    lookup_dict_method, lookup_type_method, plugin_host_return_type, MethodId, NumericKind,
};

impl SemanticAnalyzer {
    /// True if `ty` contains any formal from `type_params` (Named or GenericParam).
    pub(crate) fn type_id_mentions_type_param(ty: &TypeId, type_params: &[SmolStr]) -> bool {
        match ty {
            TypeId::GenericParam(n) | TypeId::Named(n) => type_params.iter().any(|p| p == n),
            TypeId::Optional(inner)
            | TypeId::Array(inner)
            | TypeId::Set(inner)
            | TypeId::Reference(inner)
            | TypeId::MutReference(inner) => Self::type_id_mentions_type_param(inner, type_params),
            TypeId::Dictionary { key, value } => {
                Self::type_id_mentions_type_param(key, type_params)
                    || Self::type_id_mentions_type_param(value, type_params)
            }
            _ => false,
        }
    }

    /// Bind type-ctor formals from init param shapes vs found arg types (P0b2 D5).
    pub(crate) fn infer_type_ctor_args(
        &self,
        type_params: &[SmolStr],
        param_tys: &[TypeId],
        found_tys: &[TypeId],
    ) -> Vec<SmolStr> {
        let mut out: Vec<SmolStr> = type_params
            .iter()
            .map(|_| SmolStr::new("Unknown"))
            .collect();
        for (expected, found) in param_tys.iter().zip(found_tys.iter()) {
            Self::bind_type_ctor_arg(expected, found, type_params, &mut out);
        }
        out
    }

    fn bind_type_ctor_arg(
        expected: &TypeId,
        found: &TypeId,
        type_params: &[SmolStr],
        out: &mut [SmolStr],
    ) {
        match expected {
            TypeId::GenericParam(n) | TypeId::Named(n) if type_params.iter().any(|p| p == n) => {
                if let Some(idx) = type_params.iter().position(|p| p == n) {
                    if out[idx].as_str() == "Unknown" && !found.is_inference_hole() {
                        out[idx] = type_id_to_name(found);
                    }
                }
            }
            TypeId::Optional(inner) => {
                if let TypeId::Optional(f) = found {
                    Self::bind_type_ctor_arg(inner, f, type_params, out);
                } else {
                    Self::bind_type_ctor_arg(inner, found, type_params, out);
                }
            }
            TypeId::Array(inner) => {
                if let TypeId::Array(f) = found {
                    Self::bind_type_ctor_arg(inner, f, type_params, out);
                }
            }
            TypeId::Set(inner) => {
                if let TypeId::Set(f) = found {
                    Self::bind_type_ctor_arg(inner, f, type_params, out);
                }
            }
            TypeId::Dictionary { key, value } => {
                if let TypeId::Dictionary { key: fk, value: fv } = found {
                    Self::bind_type_ctor_arg(key, fk, type_params, out);
                    Self::bind_type_ctor_arg(value, fv, type_params, out);
                }
            }
            _ => {}
        }
    }

    fn span_key(span: syx_diagnostics::Span) -> (u32, u32) {
        (span.start, span.start.saturating_add(span.len))
    }

    pub(crate) fn record_expr_generic_args(
        &mut self,
        span: syx_diagnostics::Span,
        args: Vec<SmolStr>,
    ) {
        if !args.is_empty() {
            self.expr_generic_args.insert(Self::span_key(span), args);
        }
    }

    pub(crate) fn generic_args_of_expr(&self, expr: &Expr) -> Option<Vec<SmolStr>> {
        if let Expr::Ident { name, .. } = expr {
            if let Some(args) = self.binding_generic_args.get(name) {
                return Some(args.clone());
            }
        }
        self.expr_generic_args
            .get(&Self::span_key(expr_span(expr)))
            .cloned()
    }

    fn explicit_type_arg_names(&self, type_args: &[syx_ast::TypeExpr]) -> Vec<SmolStr> {
        type_args
            .iter()
            .map(|ty| type_id_to_name(&self.resolve_type_expr(ty)))
            .collect()
    }

    pub(crate) fn substitute_receiver_type(
        &self,
        object: &Expr,
        obj_ty: &TypeId,
        ty: &TypeId,
    ) -> TypeId {
        let TypeId::Named(type_name) = obj_ty else {
            return ty.clone();
        };
        let Some(formals) = self.generic_type_ctors.get(type_name) else {
            return ty.clone();
        };
        let Some(args) = self.generic_args_of_expr(object) else {
            return ty.clone();
        };
        Self::subst_type_id(ty, formals, &args)
    }

    pub(crate) fn check_import_member_access(
        &self,
        module: &str,
        member: &str,
        span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        check_import_access(&self.imported_modules, &self.import_exports, module, member).map_err(
            |e| match e {
                ImportAccessError::NonPublic { module, member } => self.error_at(
                    format!("Cannot access non-public symbol '{module}.{member}'"),
                    span,
                    "S005",
                ),
            },
        )
    }

    /// Same-package `private` / `fileprivate`: decl and use must share a merge-unit file.
    pub(crate) fn check_private_same_file(
        &self,
        name: &str,
        use_span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        if self.package_file_ranges.is_empty() {
            return Ok(());
        }
        let Some(sym) = self.globals.get(name) else {
            return Ok(());
        };
        if !matches!(
            sym.access,
            syx_ast::AccessLevel::Private | syx_ast::AccessLevel::FilePrivate
        ) {
            return Ok(());
        }
        let Some(&decl_start) = self.symbol_decl_spans.get(name) else {
            return Ok(());
        };
        let file_at = |offset: u32| -> Option<&SmolStr> {
            let o = offset as usize;
            self.package_file_ranges
                .iter()
                .find(|(_, range)| range.contains(&o))
                .map(|(path, _)| path)
        };
        let Some(decl_file) = file_at(decl_start) else {
            return Ok(());
        };
        let Some(use_file) = file_at(use_span.start) else {
            return Ok(());
        };
        if decl_file != use_file {
            return Err(self.error_at(
                format!("Cannot access private symbol '{name}' from another file in the package"),
                use_span,
                "S005",
            ));
        }
        Ok(())
    }

    pub(crate) fn define_in_scope(
        &mut self,
        scope: &mut Scope,
        symbol: Symbol,
        span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        scope.define(symbol).map_err(|e| match e {
            ScopeError::Duplicate(name) => self.error_at(
                format!("Symbol '{name}' already defined in this scope"),
                span,
                "S001",
            ),
        })
    }

    pub(crate) fn define_symbol(
        &mut self,
        symbol: Symbol,
        span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        let name = symbol.name.clone();
        if self.scope.symbols.contains_key(&name) {
            return Err(self.error_at(
                format!("Symbol '{name}' already defined in this scope"),
                span,
                "S001",
            ));
        }
        self.scope.symbols.insert(name, symbol);
        Ok(())
    }

    fn lookup_binding_type(&self, name: &SmolStr) -> TypeId {
        self.scope
            .lookup(name)
            .or_else(|| self.globals.get(name))
            .map(|s| s.ty.clone())
            .unwrap_or(TypeId::Unknown)
    }

    /// Locals first, then a top-level value binding. Type names stay in `globals`
    /// (`struct Id`, `class Counter`) and must not be treated as immutable instances:
    /// `Id.next += 1` is a static write, not S060.
    fn s060_binding(&self, name: &SmolStr) -> Option<&Symbol> {
        if let Some(sym) = self.scope.lookup(name) {
            return Some(sym);
        }
        if self.class_names.contains(name)
            || self.dataclass_names.contains(name)
            || self.actor_types.contains(name)
            || self.enum_cases.contains_key(name)
            || self.protocol_names.contains(name)
        {
            return None;
        }
        self.globals.get(name)
    }

    fn param_consumes_value(&self, ty: &TypeId) -> bool {
        !matches!(ty, TypeId::Reference(_) | TypeId::MutReference(_))
    }

    fn is_move_type(&self, ty: &TypeId) -> bool {
        !matches!(ty, TypeId::Reference(_) | TypeId::MutReference(_))
            && matches!(ty, TypeId::String | TypeId::Named(_))
    }

    /// Peel `Expr::Group` layers so `bump((&mut n))` still counts as a mut borrow.
    pub(crate) fn peel_expr_groups<'a>(&self, expr: &'a Expr) -> &'a Expr {
        let mut cur = expr;
        while let Expr::Group { expr: inner, .. } = cur {
            cur = inner.as_ref();
        }
        cur
    }

    /// `&mut T` params require an explicit `&mut` borrow AST (not a bare value).
    fn is_explicit_mut_borrow(&self, expr: &Expr) -> bool {
        matches!(
            self.peel_expr_groups(expr),
            Expr::Borrow { mutable: true, .. }
        )
    }

    /// Concrete ground types that must not silently accept Unknown sinks.
    pub(crate) fn is_ground_concrete_type(&self, ty: &TypeId) -> bool {
        match ty {
            TypeId::Numeric(_) | TypeId::Bool | TypeId::String => true,
            TypeId::Named(n) => {
                let s = n.as_str();
                s != "Any" && s != "Object"
            }
            _ => false,
        }
    }

    /// Source is an untyped param Ident or a Member (missing → Unknown).
    pub(crate) fn is_unknown_sink_source(&self, expr: &Expr) -> bool {
        match self.peel_expr_groups(expr) {
            Expr::Ident { name, .. } => self.current_untyped_params.contains(name),
            Expr::Member { .. } => true,
            _ => false,
        }
    }

    /// Sink gate: Unknown → ground concrete from untyped param / missing member.
    pub(crate) fn check_unknown_to_ground_sink(
        &self,
        expected: &TypeId,
        found: &TypeId,
        source: &Expr,
        name: &str,
        span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        if !self.is_ground_concrete_type(expected) {
            return Ok(());
        }
        // InferenceVar is also a sink hole; ErrorType is not (poison ≠ hole).
        if !found.is_inference_hole() {
            return Ok(());
        }
        if !self.is_unknown_sink_source(source) {
            return Ok(());
        }
        Err(self.error_at(
            format!(
                "Type mismatch for '{name}': expected {}, found {}",
                type_id_to_diag_name(expected),
                type_id_to_diag_name(found)
            ),
            span,
            "S004",
        ))
    }

    pub(crate) fn check_prelude_name_shadow(
        &mut self,
        name: &SmolStr,
        span: syx_diagnostics::Span,
        kind: &str,
    ) {
        if self.skip_prelude_name_shadow {
            return;
        }
        if syx_config::CORE_PRELUDE_MODULES
            .iter()
            .any(|m| *m == name.as_str())
        {
            self.errors.push(self.error_at(
                format!(
                    "{kind} '{name}' shadows a core prelude module; rename or use a qualified import"
                ),
                span,
                "S023",
            ));
        } else if syx_stdlib::is_builtin_type(name.as_str()) {
            // Host types owned by an importable module (HTTPResponse → Net) may
            // be declared in that module's source without counting as a shadow.
            let owned = syx_stdlib::lookup_manifest_entry(name.as_str())
                .is_some_and(|e| e.owner_module.is_some());
            if !owned {
                self.errors.push(self.error_at(
                    format!("{kind} '{name}' shadows a builtin type name"),
                    span,
                    "S023",
                ));
            }
        }
    }

    pub(crate) fn error_at(
        &self,
        message: impl Into<String>,
        span: syx_diagnostics::Span,
        code: &str,
    ) -> SyxDiagnostic {
        let mut diag = SyxDiagnostic {
            message: message.into(),
            severity: syx_diagnostics::Severity::Error,
            code: Some(code.to_string()),
            source: None,
            primary_span: None,
            label: None,
            help: None,
        };
        if span != syx_diagnostics::Span::DUMMY {
            if let Some(ref src) = self.source {
                diag = diag.with_span(src, span, "");
            }
        }
        diag
    }

    /// Fill an unannotated stored property once its initializer has a ground type.
    pub(crate) fn note_inferred_stored_field(
        &mut self,
        type_name: &SmolStr,
        field: &SmolStr,
        ty: TypeId,
    ) {
        let fields = self.dataclass_fields.entry(type_name.clone()).or_default();
        if let Some(slot) = fields.iter_mut().find(|(f, _)| f == field) {
            if slot.1.is_inference_hole() {
                slot.1 = ty;
            }
        } else {
            fields.push((field.clone(), ty));
        }
    }

    /// `name()` inside an instance method is `self.name()`, not a free function.
    fn implicit_enclosing_method_type(&self, name: &SmolStr) -> Option<TypeId> {
        if self.scope.lookup(&SmolStr::new("self")).is_none() {
            return None;
        }
        if self.scope.lookup(name).is_some() {
            return None;
        }
        let type_name = self.current_class_context.as_ref()?;
        if let Some(ty) = self.method_return_on_type(type_name, name) {
            return Some(ty);
        }
        let protos = self.type_conformances.get(type_name)?;
        for proto in protos {
            if let Some(ty) = self.method_return_on_type(proto, name) {
                return Some(ty);
            }
        }
        None
    }

    pub(crate) fn method_return_on_type(
        &self,
        type_name: &SmolStr,
        name: &SmolStr,
    ) -> Option<TypeId> {
        if let Some(methods) = self.class_methods.get(type_name) {
            if let Some((_, ty)) = methods.iter().find(|(m, _)| m == name) {
                return Some(ty.clone());
            }
        }
        if let Some(methods) = self.type_extension_methods.get(type_name) {
            if let Some((_, ty)) = methods.iter().find(|(m, _)| m == name) {
                return Some(ty.clone());
            }
        }
        None
    }

    /// Bare stored property of the enclosing struct/class (book `value = value + 1`).
    pub(crate) fn lookup_enclosing_type_field(&self, name: &SmolStr) -> Option<TypeId> {
        let type_name = self.current_class_context.as_ref()?;
        self.dataclass_fields.get(type_name).and_then(|fields| {
            fields
                .iter()
                .find(|(f, _)| f == name)
                .map(|(_, ty)| ty.clone())
        })
    }

    /// True when `name` is a getter-only / `let` property on the enclosing type.
    pub(crate) fn enclosing_field_is_getter_only(&self, name: &SmolStr) -> bool {
        let Some(type_name) = self.current_class_context.as_ref() else {
            return false;
        };
        self.getter_only_properties
            .contains(&(type_name.clone(), name.clone()))
    }

    /// Assign / CompoundAssign target: locals first, then enclosing `var` field
    /// (before globals — Core surfaces like `count` must not shadow `self.count`).
    pub(crate) fn resolve_assign_target(
        &self,
        name: &SmolStr,
    ) -> Result<(bool, TypeId, bool), (String, &'static str)> {
        if let Some(sym) = self.scope.lookup(name) {
            if sym.mutable {
                return Ok((true, sym.ty.clone(), false));
            }
            // U-30: immutable `self` → S060 (non-mutating value-type method).
            if name.as_str() == "self" {
                return Err((
                    "Cannot assign to 'self' outside a mutating method".into(),
                    "S060",
                ));
            }
            // Immutable local/param: still allow enclosing stored `var` field
            // when the current value-type method is `mutating`.
            if let Some(field_ty) = self.lookup_enclosing_type_field(name) {
                if !self.enclosing_field_is_getter_only(name) {
                    if self.enclosing_value_field_assign_blocked() {
                        return Err((
                            format!("Cannot assign to member '{name}' outside a mutating method"),
                            "S060",
                        ));
                    }
                    return Ok((true, field_ty, true));
                }
            }
            if matches!(sym.ty, TypeId::Reference(_)) {
                return Err((
                    format!("Cannot mutate through read-only borrow parameter '{name}'"),
                    "S011",
                ));
            }
            return Err((format!("Cannot assign to immutable '{name}'"), "S003"));
        }
        if let Some(field_ty) = self.lookup_enclosing_type_field(name) {
            if self.enclosing_field_is_getter_only(name) {
                let type_name = self.current_class_context.as_ref().unwrap();
                return Err((
                    format!("Cannot assign to read-only property '{type_name}.{name}'"),
                    "S057",
                ));
            }
            // U-30: implicit field write in non-mutating struct/enum method → S060.
            if self.enclosing_value_field_assign_blocked() {
                return Err((
                    format!("Cannot assign to member '{name}' outside a mutating method"),
                    "S060",
                ));
            }
            return Ok((true, field_ty, true));
        }
        if let Some(sym) = self.globals.get(name) {
            if !sym.mutable {
                return Err((format!("Cannot assign to immutable '{name}'"), "S003"));
            }
            return Ok((true, sym.ty.clone(), false));
        }
        Err((format!("Undefined identifier '{name}'"), "S002"))
    }

    /// U-30: value-type (dataclass/enum) method body without `mutating` cannot write fields.
    fn enclosing_value_field_assign_blocked(&self) -> bool {
        if self.current_function_is_mutating {
            return false;
        }
        let Some(type_name) = self.current_class_context.as_ref() else {
            return false;
        };
        self.dataclass_names.contains(type_name) || self.enum_cases.contains_key(type_name)
    }

    /// S1-06 / U-25 / S060: `let` bindings cannot invoke mutating methods (incl. `Array.append`),
    /// including through value-type Member paths (`s.arr.append`). Distinct from MainActor `S020`.
    fn check_mutating_call_on_immutable(
        &mut self,
        object: &Expr,
        obj_ty: &TypeId,
        method: &str,
        span: syx_diagnostics::Span,
    ) {
        // Keep this list to in-place mutators. Do NOT include Core copy-returning
        // facades like `Array.reverse()` / `sorted()` (packages/core … array.sy).
        let known_collection_mutating = matches!(
            method,
            "append" | "insert" | "remove" | "removeAll" | "removeFirst" | "removeLast" | "popLast"
        );
        let marked_mutating = match obj_ty {
            TypeId::Named(type_name) => self
                .mutating_methods
                .contains(&(type_name.clone(), SmolStr::new(method))),
            _ => false,
        };
        if !known_collection_mutating && !marked_mutating {
            return;
        }
        let Some(binding) = self.immutable_value_mut_root(object) else {
            return;
        };
        self.errors.push(self.error_at(
            format!("Cannot call mutating method '{method}' on immutable binding '{binding}'"),
            span,
            "S060",
        ));
    }

    /// U-22 / U-25: `let` bindings cannot be written through subscript (`a[i] = …` / `s.arr[i] = …`).
    /// Same S060 family as mutating method calls; value-type Member paths included.
    pub(crate) fn check_index_assign_on_immutable(
        &mut self,
        object: &Expr,
        span: syx_diagnostics::Span,
    ) {
        let Some(binding) = self.immutable_value_mut_root(object) else {
            return;
        };
        self.errors.push(self.error_at(
            format!("Cannot assign through subscript on immutable binding '{binding}'"),
            span,
            "S060",
        ));
    }

    /// U-25: root Ident when mutating `object` would mutate an immutable value binding.
    /// Ident-only keeps U-22 / S1-06; Member chains walk dataclass fields; class/actor hops bail.
    fn immutable_value_mut_root(&self, object: &Expr) -> Option<SmolStr> {
        let mut fields: Vec<&SmolStr> = Vec::new();
        let mut cur = object;
        let root_name = loop {
            match cur {
                Expr::Ident { name, .. } => break name.clone(),
                Expr::Member { object, name, .. } => {
                    fields.push(name);
                    cur = object.as_ref();
                }
                // Nested `a[i][j] = v` still mutates through the root binding.
                Expr::Index { object, .. } => {
                    cur = object.as_ref();
                }
                _ => return None,
            }
        };
        let Some(sym) = self.s060_binding(&root_name) else {
            return None;
        };
        if sym.mutable {
            return None;
        }
        if fields.is_empty() {
            return Some(root_name);
        }
        let TypeId::Named(mut ty_name) = sym.ty.clone() else {
            return None;
        };
        if self.class_names.contains(&ty_name) || self.actor_types.contains(&ty_name) {
            return None;
        }
        if !self.dataclass_names.contains(&ty_name) {
            return None;
        }
        for (idx, field) in fields.iter().rev().enumerate() {
            let is_last = idx + 1 == fields.len();
            let field_ty = self
                .dataclass_fields
                .get(&ty_name)?
                .iter()
                .find(|(n, _)| n == *field)
                .map(|(_, t)| t.clone())?;
            match field_ty {
                TypeId::Array(_) | TypeId::Dictionary { .. } | TypeId::Set(_) => {
                    if is_last {
                        return Some(root_name);
                    }
                    return None;
                }
                TypeId::Named(next) => {
                    if self.class_names.contains(&next) || self.actor_types.contains(&next) {
                        return None;
                    }
                    if !self.dataclass_names.contains(&next) {
                        // Bare Named("Array") etc. as last hop still mutates through let.
                        if is_last && matches!(next.as_str(), "Array" | "Dictionary" | "Set") {
                            return Some(root_name);
                        }
                        return None;
                    }
                    ty_name = next;
                }
                _ => return None,
            }
        }
        // Path ends on nested dataclass (e.g. marked mutating on nested value).
        Some(root_name)
    }

    /// U-23/U-24: `let` value-type bindings cannot assign fields (`p.x = …` / `o.inner.x = …`).
    /// Class/actor roots or any class/actor hop in the Member chain stay legal (reference semantics).
    pub(crate) fn check_member_assign_on_immutable(
        &mut self,
        object: &Expr,
        span: syx_diagnostics::Span,
    ) {
        let Some(binding) = self.value_member_assign_immutable_root(object) else {
            return;
        };
        self.errors.push(self.error_at(
            format!("Cannot assign to member through immutable binding '{binding}'"),
            span,
            "S060",
        ));
    }

    /// Walk Ident / Member chain as value-type path. Returns root when immutable and the
    /// whole object path stays in dataclass / enum / Tuple (class/actor hop → allow).
    /// U-27/U-28 Ident + dataclass hops; U-29 enum↔enum / enum↔tuple nested hops.
    fn value_member_assign_immutable_root(&self, object: &Expr) -> Option<SmolStr> {
        let mut fields: Vec<&SmolStr> = Vec::new();
        let mut cur = object;
        let root_name = loop {
            match cur {
                Expr::Ident { name, .. } => break name.clone(),
                Expr::Member { object, name, .. } => {
                    fields.push(name);
                    cur = object.as_ref();
                }
                _ => return None,
            }
        };
        let Some(sym) = self.s060_binding(&root_name) else {
            return None;
        };
        if sym.mutable {
            return None;
        }
        if self.is_ref_named(&sym.ty) {
            return None;
        }
        if !self.is_value_product_ty(&sym.ty) {
            return None;
        }
        // Ident-only object: `let t; t.0=` / `let e; e.payload=` / `let p; p.x=`.
        if fields.is_empty() {
            return Some(root_name);
        }
        let mut cur_ty = sym.ty.clone();
        for field in fields.iter().rev() {
            let next = self.value_product_field_ty(&cur_ty, field)?;
            if self.is_ref_named(&next) {
                return None;
            }
            if !self.is_value_product_ty(&next) {
                return None;
            }
            cur_ty = next;
        }
        Some(root_name)
    }

    fn is_ref_named(&self, ty: &TypeId) -> bool {
        match ty {
            TypeId::Named(n) => self.class_names.contains(n) || self.actor_types.contains(n),
            _ => false,
        }
    }

    fn is_value_product_ty(&self, ty: &TypeId) -> bool {
        match ty {
            TypeId::Tuple { .. } => true,
            TypeId::Named(n) => self.dataclass_names.contains(n) || self.enum_cases.contains_key(n),
            _ => false,
        }
    }

    fn value_product_field_ty(&self, ty: &TypeId, field: &SmolStr) -> Option<TypeId> {
        match ty {
            TypeId::Tuple { elements } => {
                if let Ok(idx) = field.parse::<usize>() {
                    return elements.get(idx).map(|(_, t)| t.clone());
                }
                elements
                    .iter()
                    .find(|(label, _)| label.as_ref().is_some_and(|l| l == field))
                    .map(|(_, t)| t.clone())
            }
            TypeId::Named(n) if self.dataclass_names.contains(n) => self
                .dataclass_fields
                .get(n)?
                .iter()
                .find(|(fname, _)| fname == field)
                .map(|(_, t)| t.clone()),
            TypeId::Named(n) if self.enum_cases.contains_key(n) => {
                for case in self.enum_cases.get(n)? {
                    if let Some(fields) = self.enum_case_field_types.get(&(n.clone(), case.clone()))
                    {
                        if let Some((_, te)) = fields.iter().find(|(fname, _)| fname == field) {
                            return Some(type_expr_to_id(te));
                        }
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn is_callable_function(&self, name: &SmolStr) -> bool {
        if self.function_return_types.contains_key(name) || self.function_params.contains_key(name)
        {
            return true;
        }
        if host_fn_id_by_name(name.as_str()).is_some() {
            return true;
        }
        if host_fn_index_by_name(name.as_str()).is_some() {
            return true;
        }
        if matches!(
            name.as_str(),
            "print" | "readLine" | "Ok" | "Err" | "reflect" | "min" | "max"
        ) {
            return true;
        }
        if self.class_names.contains(name)
            || self.dataclass_names.contains(name)
            || self.actor_types.contains(name)
        {
            return true;
        }
        if self.enum_cases.contains_key(name) {
            return true;
        }
        if self
            .enum_cases
            .values()
            .any(|cases| cases.iter().any(|c| c == name))
        {
            return true;
        }
        if self
            .import_exports
            .values()
            .any(|exports| exports.contains_key(name))
        {
            return true;
        }
        if let Some((mod_name, member)) = name.split_once('_') {
            if member.chars().next().is_some_and(|c| c.is_uppercase())
                && self
                    .import_exports
                    .get(mod_name)
                    .is_some_and(|exports| exports.contains_key(member))
            {
                return true;
            }
        }
        if self.globals.contains_key(name) && name.as_str().starts_with("__syx_") {
            return true;
        }
        false
    }

    fn check_call_argument_labels(
        &mut self,
        callee_name: &SmolStr,
        args: &[CallArg],
        span: syx_diagnostics::Span,
    ) {
        let Some(param_labels) = self.function_param_labels.get(callee_name).cloned() else {
            return;
        };
        self.check_call_argument_labels_owned(&param_labels, callee_name, args, span);
    }

    fn check_call_argument_labels_owned(
        &mut self,
        param_labels: &[(ParamLabel, SmolStr)],
        callee_name: &SmolStr,
        args: &[CallArg],
        span: syx_diagnostics::Span,
    ) {
        if param_labels.is_empty() {
            return;
        }

        let all_omitted = param_labels
            .iter()
            .all(|(ext, _)| matches!(ext, ParamLabel::Omitted));
        let all_positional = args.iter().all(|a| a.label.is_none());

        if all_positional {
            if all_omitted {
                return;
            }
            for (ext, internal) in param_labels {
                if let Some(expected) = ext.call_site_label(internal) {
                    self.errors.push(self.error_at(
                        format!("Missing argument label '{expected}:' in call to '{callee_name}'"),
                        span,
                        "S042",
                    ));
                }
            }
            return;
        }

        for (i, arg) in args.iter().enumerate() {
            let Some((ext, internal)) = param_labels.get(i) else {
                continue;
            };
            match (&arg.label, ext) {
                (None, ParamLabel::Omitted) => {}
                (None, _) => {
                    if let Some(expected) = ext.call_site_label(internal) {
                        self.errors.push(self.error_at(
                            format!(
                                "Missing argument label '{expected}:' in call to '{callee_name}'"
                            ),
                            span,
                            "S042",
                        ));
                    }
                }
                (Some(_label), ParamLabel::Omitted) => {
                    self.errors.push(self.error_at(
                        format!("Argument #{i} to '{callee_name}' must be positional (no label)"),
                        span,
                        "S042",
                    ));
                }
                (Some(label), ext) => {
                    let expected = ext.call_site_label(internal);
                    if expected != Some(label) {
                        let expected = expected.map(|s| s.as_str()).unwrap_or("<none>");
                        self.errors.push(
                            self.error_at(
                                format!(
                                    "Unknown argument label '{label}' in call to '{callee_name}' (expected '{expected}')"
                                ),
                                span,
                                "S042",
                            ),
                        );
                    }
                }
            }
        }
    }

    /// Pick the initializer whose argument count fits. `None` when the type has
    /// at most one recorded init, so the existing `{Type}_init` tables stay in charge.
    fn select_init_overload(
        &self,
        type_name: &SmolStr,
        argc: usize,
    ) -> Option<crate::semantic_analyzer::InitOverload> {
        let overloads = self.init_overloads.get(type_name)?;
        if overloads.len() < 2 {
            return None;
        }
        let mut ranged = None;
        for overload in overloads {
            let max = overload.params.len();
            let required = if overload.has_default.len() == max {
                overload.has_default.iter().filter(|flag| !**flag).count()
            } else {
                max
            };
            if argc < required || argc > max {
                continue;
            }
            if argc == max {
                return Some(overload.clone());
            }
            if ranged.is_none() {
                ranged = Some(overload.clone());
            }
        }
        ranged
    }

    fn call_span_key(span: syx_diagnostics::Span) -> (u32, u32) {
        (span.start, span.start.saturating_add(span.len))
    }

    fn binding_type_usable(name: &str) -> bool {
        !name.is_empty()
            && !matches!(
                name,
                "_" | "Unknown" | "Void" | "InferenceVar" | "ErrorType"
            )
    }

    pub(crate) fn note_free_call(&mut self, span: syx_diagnostics::Span, name: &SmolStr) {
        if name.is_empty() {
            return;
        }
        self.call_resolutions
            .insert(Self::call_span_key(span), CallBinding::Free(name.clone()));
    }

    pub(crate) fn note_method_call(
        &mut self,
        span: syx_diagnostics::Span,
        recv: &TypeId,
        method: &SmolStr,
    ) {
        // Call bindings feed MIR dispatch, which keys nested types as `Outer_Inner`.
        self.note_method_named(span, type_id_to_ir_name(recv).as_str(), method);
    }

    pub(crate) fn note_method_named(
        &mut self,
        span: syx_diagnostics::Span,
        recv: &str,
        method: &SmolStr,
    ) {
        if !Self::binding_type_usable(recv) || method.is_empty() {
            return;
        }
        self.call_resolutions.insert(
            Self::call_span_key(span),
            CallBinding::Method {
                recv: SmolStr::new(recv),
                method: method.clone(),
            },
        );
    }

    /// Copy the callee binding onto the `Call` span so either identity resolves.
    pub(crate) fn alias_call_resolution(
        &mut self,
        callee: &Expr,
        call_span: syx_diagnostics::Span,
    ) {
        let from = Self::call_span_key(expr_span(callee));
        let to = Self::call_span_key(call_span);
        if from == to {
            return;
        }
        if let Some(binding) = self.call_resolutions.get(&from).cloned() {
            self.call_resolutions.entry(to).or_insert(binding);
        }
    }

    pub(crate) fn analyze_call(
        &mut self,
        callee: &Expr,
        args: &[CallArg],
        call_span: syx_diagnostics::Span,
        explicit_type_args: &[syx_ast::TypeExpr],
    ) -> SyxResult<TypeId> {
        match callee {
            Expr::Ident { name, span, .. } => {
                let nested_name = self.current_class_context.as_ref().and_then(|outer| {
                    let nested = SmolStr::new(format!("{outer}_{name}"));
                    if self.class_names.contains(&nested)
                        || self.dataclass_names.contains(&nested)
                        || self.enum_cases.contains_key(&nested)
                    {
                        Some(nested)
                    } else {
                        None
                    }
                });
                let name = nested_name.as_ref().unwrap_or(name);
                self.note_free_call(*span, name);
                if name.as_str() == "reflect" {
                    if let Some(arg) = args.first() {
                        if let Expr::TypeSelf { type_name, .. } = &arg.value {
                            let _ = reflect_type_lower(type_name.as_str());
                            return Ok(TypeId::Named(SmolStr::new("Object")));
                        }
                    }
                    return Err(self.error_at(
                        "reflect() expects a type metatype (e.g. reflect(Point.self))",
                        *span,
                        "S002",
                    ));
                }
                if name.as_str() == "__syx_reflect_specialization" {
                    self.validate_reflect_specialization_call(args, *span)?;
                    return Ok(TypeId::Named(SmolStr::new("Object")));
                }
                if name.as_str() == "__syx_service_resolve" {
                    return self.analyze_service_resolve(args, *span);
                }
                // P0e: `@Lazy` field Autowired injects `__syx_service_lazy_proxy("T")`;
                // type as Named(T) like typed resolve (≠ Object → MemberAssign S004).
                if name.as_str() == "__syx_service_lazy_proxy" {
                    return self.analyze_service_resolve(args, *span);
                }
                if name.as_str() == "__syx_service_resolve_dynamic" {
                    if let Some(arg) = args.first() {
                        self.analyze_expr(&arg.value)?;
                    }
                    // Host registry + `Di.resolve` surface are `Object`.
                    return Ok(self
                        .function_return_types
                        .get(name)
                        .cloned()
                        .unwrap_or(TypeId::Named(SmolStr::new("Object"))));
                }
                if name.as_str() == "resolve" {
                    if let Some(arg) = args.first() {
                        self.analyze_expr(&arg.value)?;
                        if let Some(type_name) = self.service_resolve_type_name_from_arg(&arg.value)
                        {
                            if self.service_class_names.contains(&type_name) {
                                return Ok(TypeId::Named(type_name));
                            }
                        }
                    }
                    return Ok(TypeId::Named(SmolStr::new("Object")));
                }
                if name.as_str() == "__syx_channel_send" {
                    for arg in args {
                        self.analyze_expr(&arg.value)?;
                    }
                    if let Some(arg) = args.get(1) {
                        let non_sendable = match &arg.value {
                            Expr::Ident { name: var, .. } => self.is_non_sendable_binding(var),
                            other => self
                                .analyze_expr(other)
                                .map(|ty| self.is_non_sendable_type(&ty))
                                .unwrap_or(false),
                        };
                        if non_sendable {
                            self.errors.push(self.error_at(
                                "Non-Sendable value cannot be sent on a channel",
                                *span,
                                "S019",
                            ));
                        }
                    }
                    // Host registry `ChannelSend` is Bool (send succeeded).
                    return Ok(self
                        .function_return_types
                        .get(name)
                        .cloned()
                        .unwrap_or(TypeId::Bool));
                }
                if self.throwing_functions.contains_key(name) && self.try_depth == 0 {
                    self.errors.push(self.error_at(
                        format!(
                            "Call to throwing function '{name}' must use try or appear inside a try block"
                        ),
                        *span,
                        "S018",
                    ));
                }
                // R-34: pass param types as contextual expected so
                // `total([Circle(), Square()])` under `Array<Shape>` uses
                // protocol-element checking (not homogeneous unify → S014).
                // Untyped params are stored as Unknown — do not assign-check
                // against Unknown (breaks `func id(x) -> Int { … }` / parity).
                // Ctor params keyed as {Type}_init (class / dataclass·struct / actor).
                // A type with several inits selects the signature whose arity matches.
                let is_type_ctor = self.class_names.contains(name)
                    || self.dataclass_names.contains(name)
                    || self.actor_types.contains(name);
                let init_overloaded = is_type_ctor
                    && self
                        .init_overloads
                        .get(name)
                        .is_some_and(|overloads| overloads.len() > 1);
                let selected_init = if init_overloaded {
                    self.select_init_overload(name, args.len())
                } else {
                    None
                };
                let params = if let Some(sig) = &selected_init {
                    Some(sig.params.clone())
                } else if init_overloaded {
                    None
                } else if is_type_ctor {
                    self.function_params
                        .get(&SmolStr::new(format!("{name}_init")))
                        .cloned()
                } else {
                    self.function_params.get(name).cloned()
                };
                let ctor_type_params = self.generic_type_ctors.get(name).cloned();
                let mut found_tys: Vec<TypeId> = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let raw = params.as_ref().and_then(|p| p.get(i));
                    // P0b2 D5: do not use open GenericParam as expected before subst.
                    let expected = raw.filter(|t| {
                        if t.is_inference_hole() {
                            return false;
                        }
                        if let Some(ref tps) = ctor_type_params {
                            !Self::type_id_mentions_type_param(t, tps)
                        } else {
                            true
                        }
                    });
                    let found = self.analyze_expr_with_expected(&arg.value, expected)?;
                    found_tys.push(found.clone());
                    if let Some(param_ty) = expected {
                        // Reject bare values for `&mut T` (is_compatible would
                        // accept them via MutReference(_, found) — do not change that arm).
                        if matches!(param_ty, TypeId::MutReference(_))
                            && !self.is_explicit_mut_borrow(&arg.value)
                        {
                            return Err(self.error_at(
                                format!(
                                    "Type mismatch for '{name}': expected {}, found {}",
                                    type_id_to_diag_name(&param_ty),
                                    type_id_to_diag_name(&found)
                                ),
                                expr_span(&arg.value),
                                "S004",
                            ));
                        }
                        // Unknown from untyped param / missing member → ground param.
                        // Do not close is_compatible(_, Unknown); callee Unknown params still skipped above.
                        self.check_unknown_to_ground_sink(
                            param_ty,
                            &found,
                            &arg.value,
                            name.as_str(),
                            expr_span(&arg.value),
                        )?;
                        self.check_assignable_with_literal(
                            param_ty.clone(),
                            found,
                            name.as_str(),
                            Some(&arg.value),
                            *span,
                        )?;
                    }
                    if let Some(param_ty) = raw {
                        if let Expr::Ident { name: var, .. } = &arg.value {
                            if self.param_consumes_value(param_ty)
                                && self.is_move_type(&self.lookup_binding_type(var))
                            {
                                self.moved_bindings.insert(var.clone());
                            }
                        }
                    }
                }
                // P0b2 D5: infer type-ctor args and assign-check against substituted params.
                if let (Some(tps), Some(param_tys)) = (ctor_type_params.as_ref(), params.as_ref()) {
                    let type_args = self.infer_type_ctor_args(tps, param_tys, &found_tys);
                    for (i, arg) in args.iter().enumerate() {
                        let Some(raw) = param_tys.get(i) else {
                            continue;
                        };
                        if !Self::type_id_mentions_type_param(raw, tps) {
                            continue;
                        }
                        let expected = Self::subst_type_id(raw, tps, &type_args);
                        if expected.is_inference_hole()
                            || matches!(&expected, TypeId::GenericParam(_))
                        {
                            continue;
                        }
                        let found = &found_tys[i];
                        self.check_unknown_to_ground_sink(
                            &expected,
                            found,
                            &arg.value,
                            name.as_str(),
                            expr_span(&arg.value),
                        )?;
                        self.check_assignable_with_literal(
                            expected,
                            found.clone(),
                            name.as_str(),
                            Some(&arg.value),
                            *span,
                        )?;
                    }
                }
                if self.function_param_labels.contains_key(name) {
                    self.check_call_argument_labels(name, args, *span);
                }
                // Non-generic free-function arity (S061). After labels so
                // Same-label all-positional still surfaces S042 first. Defaults
                // may be omitted; trailing closures already sit in `args`.
                // Type ctors key defaults as `{name}_init` (memberwise).
                if init_overloaded && selected_init.is_none() {
                    self.errors.push(self.error_at(
                        format!(
                            "Call to '{name}' matches no initializer, found {} argument(s)",
                            args.len()
                        ),
                        *span,
                        "S061",
                    ));
                } else if let Some(ref param_tys) = params {
                    let defaults = if let Some(sig) = &selected_init {
                        sig.has_default.clone()
                    } else {
                        let defaults_key = if is_type_ctor {
                            SmolStr::new(format!("{name}_init"))
                        } else {
                            name.clone()
                        };
                        self.function_param_has_default
                            .get(&defaults_key)
                            .cloned()
                            .unwrap_or_else(|| vec![false; param_tys.len()])
                    };
                    let max = param_tys.len();
                    let required = defaults.iter().take(max).filter(|d| !**d).count();
                    let argc = args.len();
                    if argc < required || argc > max {
                        self.errors.push(self.error_at(
                            format!(
                                "Call to '{name}' expects {required}..={max} argument(s), found {argc}"
                            ),
                            *span,
                            "S061",
                        ));
                    }
                }
                if let Some(sig) = &selected_init {
                    if self.class_names.contains(name)
                        || (self.dataclass_names.contains(name) && !args.is_empty())
                        || self.actor_types.contains(name)
                    {
                        self.check_call_argument_labels_owned(&sig.labels, name, args, *span);
                    }
                } else if !init_overloaded && self.class_names.contains(name) {
                    let init_name = SmolStr::new(format!("{name}_init"));
                    self.check_call_argument_labels(&init_name, args, *span);
                } else if !init_overloaded && self.dataclass_names.contains(name) {
                    // Struct/DataClass: empty call uses memberwise defaults (Counter());
                    // labeled/partial calls still check labels when args present.
                    if !args.is_empty() {
                        let init_name = SmolStr::new(format!("{name}_init"));
                        self.check_call_argument_labels(&init_name, args, *span);
                    }
                } else if !init_overloaded && self.actor_types.contains(name) {
                    // Actor ctor labels keyed {Actor}_init.
                    let init_name = SmolStr::new(format!("{name}_init"));
                    self.check_call_argument_labels(&init_name, args, *span);
                }
                if let Some(TypeId::GenericFn {
                    name: fn_name,
                    type_params,
                }) = self.globals.get(name).map(|s| s.ty.clone())
                {
                    let type_args = self.infer_call_type_args(type_params.len(), args);
                    self.validate_generic_instantiation(&fn_name, &type_args, *span);
                    let ret = self.instantiate_generic_return(&fn_name, &type_params, &type_args);
                    self.record_instantiation(fn_name, type_args);
                    return Ok(ret);
                }
                // Implicit `self` method: protocol requirements and instance methods
                // beat prelude statics exported under the bare name (`Bool.name`).
                if let Some(ret) = self.implicit_enclosing_method_type(name) {
                    return Ok(ret);
                }
                if let Some(rt) = self.function_return_types.get(name) {
                    return Ok(rt.clone());
                }
                // Free `min`/`max` (Int). User functions with the same name win above.
                // Host is the existing `__syx_int_min` / `__syx_int_max` numeric path.
                if matches!(name.as_str(), "min" | "max")
                    && args.len() == 2
                    && !self.function_params.contains_key(name)
                {
                    return Ok(TypeId::Numeric(NumericKind::Int));
                }
                if let Some((mod_name, member)) = name.split_once('_') {
                    if member.chars().next().is_some_and(|c| c.is_uppercase())
                        && self.import_exports.contains_key(&SmolStr::new(mod_name))
                    {
                        return Ok(TypeId::Named(SmolStr::new(member)));
                    }
                }
                if name.as_str().starts_with("__syx_plugin_") {
                    let cfg = syx_config::runtime_config();
                    if let Err(msg) = syx_config::check_permission_grants(
                        &cfg.permission,
                        syx_config::PermissionDomain::Plugin,
                    ) {
                        return Err(self.error_at(msg, *span, "S024"));
                    }
                }
                // Local / param / global holding a closure or KeyPath: `f(1)` / `kp(root)`.
                if !self.is_callable_function(name) {
                    let binding_ty = self
                        .scope
                        .lookup(name)
                        .or_else(|| self.globals.get(name))
                        .map(|s| &s.ty);
                    if binding_ty.is_some_and(|ty| {
                        matches!(
                            ty,
                            TypeId::Named(n) if matches!(n.as_str(), "Closure" | "KeyPath")
                        )
                    }) {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                        // Closure/KeyPath call result is an inference hole (≠ Unknown sink).
                        return Ok(TypeId::InferenceVar);
                    }
                    return Err(self.error_at(
                        format!("Undefined function '{name}'"),
                        *span,
                        "S002",
                    ));
                }
                // R-32: `Int(String)` → `Int?` (success = Numeric Int, failure = nil).
                if name.as_str() == "Int" && args.len() == 1 {
                    let arg_ty = self.analyze_expr(&args[0].value)?;
                    let is_string = matches!(arg_ty, TypeId::String)
                        || matches!(&arg_ty, TypeId::Named(n) if n.as_str() == "String");
                    if is_string {
                        return Ok(TypeId::Optional(Box::new(TypeId::Numeric(
                            NumericKind::Int,
                        ))));
                    }
                }
                // M19: `String(format: …)` → String (narrow printf subset via CallHost).
                if name.as_str() == "String"
                    && args.first().and_then(|a| a.label.as_deref()) == Some("format")
                {
                    for arg in args {
                        self.analyze_expr(&arg.value)?;
                    }
                    return Ok(TypeId::String);
                }
                // `String(1)` / `String(i)` is text conversion, not the String class ctor
                // (that ctor returns Named("String"), which disagrees with TypeId::String).
                if name.as_str() == "String" && args.len() == 1 {
                    return Ok(TypeId::String);
                }
                // S1-I10: `init?` / `init!` → `Type(...)` yields Optional<Type>.
                if self.class_names.contains(name) || self.actor_types.contains(name) {
                    let named = TypeId::Named(name.clone());
                    if self.failable_inits.contains(name) {
                        return Ok(TypeId::Optional(Box::new(named)));
                    }
                    return Ok(named);
                }
                if self.dataclass_names.contains(name) {
                    if let Some(formals) = self.generic_type_ctors.get(name).cloned() {
                        let recorded = if !explicit_type_args.is_empty() {
                            self.explicit_type_arg_names(explicit_type_args)
                        } else if let Some(param_tys) = params.as_ref() {
                            self.infer_type_ctor_args(&formals, param_tys, &found_tys)
                        } else {
                            formals.iter().map(|_| SmolStr::new("Unknown")).collect()
                        };
                        self.record_expr_generic_args(call_span, recorded);
                    }
                    return Ok(TypeId::Named(name.clone()));
                }
                // `Color(rawValue: "R")` is a failable enum initializer.
                if self.enum_cases.contains_key(name) {
                    for arg in args {
                        self.analyze_expr(&arg.value)?;
                    }
                    return Ok(TypeId::Optional(Box::new(TypeId::Named(name.clone()))));
                }
                let global_ty = self.globals.get(name).map(|sym| sym.ty.clone());
                if let Some(ty) = global_ty {
                    if let Some(id) = host_fn_id_by_name(name.as_str()) {
                        self.check_host_fn_allowed(id, *span);
                    }
                    Ok(ty)
                } else if let Some(id) = host_fn_id_by_name(name.as_str()) {
                    self.check_host_fn_allowed(id, *span);
                    Ok(type_name_to_id(host_fn_return_type(id)))
                } else if host_fn_index_by_name(name.as_str()).is_some() {
                    let ty = host_return_type_by_name(name.as_str())
                        .or_else(|| plugin_host_return_type(name.as_str()))
                        .unwrap_or("Void");
                    Ok(type_name_to_id(ty))
                } else {
                    Ok(TypeId::Void)
                }
            }
            Expr::Member {
                object, name, span, ..
            } => {
                // Book ch20: `Int.fromString(s)` → `Int?`, same parse as `Int(String)`.
                if name.as_str() == "fromString"
                    && args.len() == 1
                    && matches!(
                        object.as_ref(),
                        Expr::Ident { name: module, .. } if module.as_str() == "Int"
                    )
                {
                    let arg_ty = self.analyze_expr(&args[0].value)?;
                    let is_string = matches!(arg_ty, TypeId::String)
                        || matches!(&arg_ty, TypeId::Named(n) if n.as_str() == "String");
                    if !is_string && !arg_ty.is_inference_hole() {
                        return Err(self.error_at(
                            format!(
                                "Int.fromString expects String, found {}",
                                type_id_to_diag_name(&arg_ty)
                            ),
                            *span,
                            "S004",
                        ));
                    }
                    return Ok(TypeId::Optional(Box::new(TypeId::Numeric(
                        NumericKind::Int,
                    ))));
                }
                if name.as_str() == "resolve"
                    && matches!(
                        object.as_ref(),
                        Expr::Ident { name: module, .. } if module.as_str() == "Di"
                    )
                {
                    self.note_method_named(*span, "Di", name);
                    if let Some(arg) = args.first() {
                        self.analyze_expr(&arg.value)?;
                        if let Some(type_name) = self.service_resolve_type_name_from_arg(&arg.value)
                        {
                            if self.service_class_names.contains(&type_name) {
                                return Ok(TypeId::Named(type_name));
                            }
                        }
                    }
                    return Ok(TypeId::Named(SmolStr::new("Object")));
                }
                let obj_ty = self.analyze_expr(object)?;
                self.note_method_call(*span, &obj_ty, name);
                self.check_retired_size_alias(&obj_ty, name.as_str(), *span)?;
                if let Expr::Ident { name: module, .. } = object.as_ref() {
                    self.check_import_member_access(module.as_str(), name.as_str(), *span)?;
                    if name.chars().next().is_some_and(|c| c.is_uppercase()) {
                        // Module.Type / Outer.Inner ctor — Unknown→ground via `{mod}_{Type}_init`.
                        let init_name = SmolStr::new(format!("{module}_{name}_init"));
                        let params = self.function_params.get(&init_name).cloned();
                        for (i, arg) in args.iter().enumerate() {
                            let raw = params.as_ref().and_then(|p| p.get(i));
                            let expected = raw.filter(|t| !t.is_inference_hole());
                            let found = self.analyze_expr_with_expected(&arg.value, expected)?;
                            if let Some(param_ty) = expected {
                                self.check_unknown_to_ground_sink(
                                    param_ty,
                                    &found,
                                    &arg.value,
                                    name.as_str(),
                                    expr_span(&arg.value),
                                )?;
                                self.check_assignable_with_literal(
                                    param_ty.clone(),
                                    found,
                                    name.as_str(),
                                    Some(&arg.value),
                                    *span,
                                )?;
                            }
                        }
                        self.check_call_argument_labels(&init_name, args, *span);
                        let named = TypeId::Named(name.clone());
                        if self
                            .failable_inits
                            .contains(&SmolStr::new(format!("{module}_{name}")))
                        {
                            return Ok(TypeId::Optional(Box::new(named)));
                        }
                        return Ok(named);
                    }
                    if module.as_str() == "Crypto" {
                        if let Some(tm) = lookup_type_method("Crypto", name.as_str()) {
                            if let Some(id) = tm.host {
                                self.check_host_fn_allowed(id, *span);
                            }
                        }
                    }
                    let qualified = SmolStr::new(format!("{module}_{name}"));
                    let imported_ctor = name.chars().next().is_some_and(|c| c.is_uppercase())
                        && self.import_exports.contains_key(module);
                    if !imported_ctor {
                        if let Some((type_params, where_clause)) =
                            self.generic_functions.get(&qualified).cloned()
                        {
                            for arg in args {
                                self.analyze_expr(&arg.value)?;
                            }
                            let type_args =
                                self.infer_class_method_type_args(type_params.len(), args);
                            self.validate_generic_instantiation_with(
                                &qualified,
                                &type_params,
                                &where_clause,
                                &type_args,
                                *span,
                            );
                            self.record_instantiation(qualified, type_args);
                            return Ok(TypeId::Void);
                        }
                    }
                }
                let collection_elem = match (&obj_ty, name.as_str(), args.len()) {
                    (TypeId::Set(elem), "insert" | "remove" | "contains", 1)
                        if !self.is_open_generic_elem(elem.as_ref()) =>
                    {
                        Some((elem.as_ref().clone(), "item"))
                    }
                    (TypeId::Array(elem), "append" | "contains", 1)
                        if !self.is_open_generic_elem(elem.as_ref())
                            && !(name.as_str() == "contains"
                                && args.iter().any(|a| a.label.as_deref() == Some("where"))) =>
                    {
                        Some((elem.as_ref().clone(), "item"))
                    }
                    (TypeId::Array(_), "remove", 1) => {
                        Some((TypeId::Numeric(NumericKind::Int), "at"))
                    }
                    (TypeId::Dictionary { key, .. }, "containsKey" | "remove", 1)
                        if !self.is_open_generic_elem(key.as_ref()) =>
                    {
                        Some((key.as_ref().clone(), "key"))
                    }
                    _ => None,
                };
                // S1-06: reject mutating methods / Array.append on `let` bindings.
                self.check_mutating_call_on_immutable(object, &obj_ty, name.as_str(), *span);
                // P0d: Array HOF before mangled `Array_map`/`Array_reduce` façade params
                // (those expect opaque Function and skip element contextualization).
                let dict_for_each =
                    name.as_str() == "forEach" && matches!(obj_ty, TypeId::Dictionary { .. });
                let set_for_each = name.as_str() == "forEach" && matches!(obj_ty, TypeId::Set(_));
                let array_hof = matches!(
                    lookup_array_method(name.as_str()),
                    Some(MethodId::ArrMap | MethodId::ArrFilter | MethodId::ArrReduce)
                ) || name.as_str() == "flatMap"
                    || (name.as_str() == "forEach" && !dict_for_each && !set_for_each)
                    || (name.as_str() == "contains"
                        && args.iter().any(|a| a.label.as_deref() == Some("where")));
                let dict_map_values = matches!(
                    lookup_dict_method(name.as_str()),
                    Some(MethodId::DictMapValues)
                );
                let dict_merge =
                    matches!(lookup_dict_method(name.as_str()), Some(MethodId::DictMerge));
                if let Some((elem, role)) = collection_elem {
                    let found = self.analyze_expr_with_expected(&args[0].value, Some(&elem))?;
                    // Unknown → ground collection element (same sink as free-fn args).
                    self.check_unknown_to_ground_sink(
                        &elem,
                        &found,
                        &args[0].value,
                        role,
                        expr_span(&args[0].value),
                    )?;
                    self.check_assignable_with_literal(
                        elem,
                        found,
                        role,
                        Some(&args[0].value),
                        *span,
                    )?;
                } else if dict_for_each {
                    if let TypeId::Dictionary { key, value } = &obj_ty {
                        for arg in args {
                            let prev = self.closure_param_tys.take();
                            if matches!(arg.value, Expr::Closure { .. }) {
                                self.closure_param_tys =
                                    Some(vec![key.as_ref().clone(), value.as_ref().clone()]);
                            }
                            let t = self.analyze_expr(&arg.value);
                            self.closure_param_tys = prev;
                            t?;
                        }
                    } else {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                    }
                } else if set_for_each {
                    if let TypeId::Set(elem) = &obj_ty {
                        for arg in args {
                            let prev = self.closure_param_tys.take();
                            if matches!(arg.value, Expr::Closure { .. }) {
                                self.closure_param_tys = Some(vec![elem.as_ref().clone()]);
                            }
                            let t = self.analyze_expr(&arg.value);
                            self.closure_param_tys = prev;
                            t?;
                        }
                    } else {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                    }
                } else if array_hof {
                    if let TypeId::Array(elem) = &obj_ty {
                        match lookup_array_method(name.as_str()) {
                            Some(MethodId::ArrReduce) => {
                                if let Some(init) = args.first() {
                                    let _ = self.analyze_expr(&init.value)?;
                                }
                                if let Some(clos) = args.get(1) {
                                    let acc = args
                                        .first()
                                        .and_then(|a| {
                                            self.expr_types.get(&expr_span_start(&a.value)).cloned()
                                        })
                                        .unwrap_or(TypeId::Unknown);
                                    let prev = self.closure_param_tys.take();
                                    if matches!(clos.value, Expr::Closure { .. }) {
                                        self.closure_param_tys =
                                            Some(vec![acc, elem.as_ref().clone()]);
                                    }
                                    let t = self.analyze_expr(&clos.value);
                                    self.closure_param_tys = prev;
                                    t?;
                                }
                            }
                            _ => {
                                for arg in args {
                                    let prev = self.closure_param_tys.take();
                                    if matches!(arg.value, Expr::Closure { .. }) {
                                        self.closure_param_tys = Some(vec![elem.as_ref().clone()]);
                                    }
                                    let t = self.analyze_expr(&arg.value);
                                    self.closure_param_tys = prev;
                                    t?;
                                }
                            }
                        }
                    } else {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                    }
                } else if dict_map_values {
                    if let TypeId::Dictionary { value, .. } = &obj_ty {
                        for arg in args {
                            let prev = self.closure_param_tys.take();
                            if matches!(arg.value, Expr::Closure { .. }) {
                                self.closure_param_tys = Some(vec![value.as_ref().clone()]);
                            }
                            let t = self.analyze_expr(&arg.value);
                            self.closure_param_tys = prev;
                            t?;
                        }
                    } else {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                    }
                } else if dict_merge {
                    if let TypeId::Dictionary { key, value } = &obj_ty {
                        let expected = TypeId::Dictionary {
                            key: key.clone(),
                            value: value.clone(),
                        };
                        for arg in args {
                            let found =
                                self.analyze_expr_with_expected(&arg.value, Some(&expected))?;
                            self.check_unknown_to_ground_sink(
                                &expected,
                                &found,
                                &arg.value,
                                "other",
                                expr_span(&arg.value),
                            )?;
                            self.check_assignable_with_literal(
                                expected.clone(),
                                found,
                                "other",
                                Some(&arg.value),
                                *span,
                            )?;
                        }
                    } else {
                        for arg in args {
                            self.analyze_expr(&arg.value)?;
                        }
                    }
                } else {
                    let mangled = match &obj_ty {
                        TypeId::Named(t) => Some(SmolStr::new(format!("{t}_{name}"))),
                        _ => None,
                    };
                    let init_sig = if name.as_str() == "init" {
                        match &obj_ty {
                            TypeId::Named(t) => self.select_init_overload(t, args.len()),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    let params = if let Some(sig) = &init_sig {
                        Some(sig.params.clone())
                    } else {
                        mangled
                            .as_ref()
                            .and_then(|m| self.function_params.get(m).cloned())
                    };
                    if let Some(params) = params {
                        for (i, arg) in args.iter().enumerate() {
                            let raw = params.get(i).map(|t| {
                                let substituted =
                                    self.substitute_receiver_type(object, &obj_ty, t);
                                if let TypeId::Named(enum_name) = &obj_ty {
                                    if let Some((type_params, _)) =
                                        self.generic_enums.get(enum_name).cloned()
                                    {
                                        let type_args = if !explicit_type_args.is_empty() {
                                            self.explicit_type_arg_names(explicit_type_args)
                                        } else {
                                            self.infer_enum_case_type_args(
                                                &type_params,
                                                enum_name,
                                                name,
                                                args,
                                            )
                                        };
                                        return Self::subst_type_id(
                                            &substituted,
                                            &type_params,
                                            &type_args,
                                        );
                                    }
                                }
                                substituted
                            });
                            let expected = raw.as_ref().filter(|t| !t.is_inference_hole());
                            let found = self.analyze_expr_with_expected(&arg.value, expected)?;
                            if let Some(param_ty) = expected {
                                if matches!(param_ty, TypeId::MutReference(_))
                                    && !self.is_explicit_mut_borrow(&arg.value)
                                {
                                    return Err(self.error_at(
                                        format!(
                                            "Type mismatch for '{name}': expected {}, found {}",
                                            type_id_to_diag_name(param_ty),
                                            type_id_to_diag_name(&found)
                                        ),
                                        expr_span(&arg.value),
                                        "S004",
                                    ));
                                }
                                // Method-arg Unknown→ground sink (≠ close soft arm /).
                                self.check_unknown_to_ground_sink(
                                    param_ty,
                                    &found,
                                    &arg.value,
                                    name.as_str(),
                                    expr_span(&arg.value),
                                )?;
                                self.check_assignable_with_literal(
                                    param_ty.clone(),
                                    found,
                                    name.as_str(),
                                    Some(&arg.value),
                                    *span,
                                )?;
                            }
                        }
                    } else {
                        // `sorted(by:)` closure params are (Element, Element) so `$0.n` resolves.
                        let sorted_elem = if name.as_str() == "sorted" {
                            match &obj_ty {
                                TypeId::Array(elem) => Some(elem.as_ref().clone()),
                                _ => None,
                            }
                        } else {
                            None
                        };
                        for arg in args {
                            let prev = self.closure_param_tys.take();
                            if let Some(elem_ty) = sorted_elem.as_ref() {
                                if matches!(arg.value, Expr::Closure { .. }) {
                                    self.closure_param_tys =
                                        Some(vec![elem_ty.clone(), elem_ty.clone()]);
                                }
                            }
                            let t = self.analyze_expr(&arg.value);
                            self.closure_param_tys = prev;
                            t?;
                        }
                    }
                }
                if name.as_str() == "sorted" {
                    // `by:` / any comparator argument supplies the order.
                    // Default `sorted()` still requires Comparable.
                    let has_comparator = !args.is_empty();
                    if !has_comparator {
                        if let TypeId::Array(elem) = &obj_ty {
                            match elem.as_ref() {
                                TypeId::Unknown
                                | TypeId::InferenceVar
                                | TypeId::GenericParam(_) => {}
                                _ => {
                                    let elem_name = type_id_to_name(elem);
                                    if elem_name == "T" || elem_name == "Unknown" {
                                        // generic Array.sorted<T>() in Core extension
                                    } else if !self
                                        .type_satisfies_protocol(elem_name.as_str(), "Comparable")
                                    {
                                        self.errors.push(self.error_at(
                                            format!(
                                                "Array.sorted() requires element type '{elem_name}' to conform to Comparable"
                                            ),
                                            *span,
                                            "S057",
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(surface) = type_collection_surface(&obj_ty) {
                    if is_retired_collection_methodcall(surface, name.as_str()) {
                        return Err(self.error_at(
                            format!(
                                "MethodCall on '{surface}.{name}' is retired; use manifest host_ops or an extension (S025)"
                            ),
                            *span,
                            "S025",
                        ));
                    }
                }
                if let Expr::Ident {
                    name: type_name, ..
                } = object.as_ref()
                {
                    if matches!(name.as_str(), "fromArray" | "loadFromArray") {
                        if let Some(lanes) = simd_lanes_from_type_name(type_name.as_str()) {
                            if !syx_config::simd_enabled() {
                                self.errors.push(self.error_at(
                                    "SIMD types require SIMD to be enabled",
                                    *span,
                                    "S022",
                                ));
                            }
                            let element = self
                                .infer_simd_element_from_args(args)
                                .unwrap_or(NumericKind::I32);
                            return Ok(TypeId::Simd { lanes, element });
                        }
                    }
                    if name.as_str() == "storeToArray" {
                        if simd_lanes_from_type_name(type_name.as_str()).is_some() {
                            return Ok(TypeId::Array(Box::new(TypeId::Unknown)));
                        }
                    }
                }
                if let TypeId::Named(type_name) = &obj_ty {
                    if self.class_names.contains(type_name) {
                        if name.as_str() == "init" {
                            if let Some(sig) = self.select_init_overload(type_name, args.len()) {
                                self.check_call_argument_labels_owned(
                                    &sig.labels,
                                    type_name,
                                    args,
                                    *span,
                                );
                            } else {
                                let method_name = SmolStr::new(format!("{type_name}_{name}"));
                                self.check_call_argument_labels(&method_name, args, *span);
                            }
                        } else {
                            let method_name = SmolStr::new(format!("{type_name}_{name}"));
                            self.check_call_argument_labels(&method_name, args, *span);
                        }
                    }
                }
                self.check_extension_member_where(&obj_ty, name, *span);
                self.check_known_collection_member(&obj_ty, name.as_str(), *span);
                if let Expr::Ident { name: module, .. } = object.as_ref() {
                    if let Some(exports) = self.import_exports.get(module) {
                        if let Some(ty) = exports.get(name) {
                            return Ok(ty.clone());
                        }
                    }
                }
                // Dictionary.merge: same Dictionary<K, V>; `other` overwrites keys.
                if dict_merge {
                    if let TypeId::Dictionary { key, value } = &obj_ty {
                        return Ok(TypeId::Dictionary {
                            key: key.clone(),
                            value: value.clone(),
                        });
                    }
                }
                // Dictionary.mapValues: Dictionary<K, U> from the transform result.
                if dict_map_values {
                    if let TypeId::Dictionary { key, .. } = &obj_ty {
                        let u = match args.first() {
                            Some(arg) => {
                                let t = self
                                    .expr_types
                                    .get(&expr_span_start(&arg.value))
                                    .cloned()
                                    .unwrap_or(TypeId::Unknown);
                                match t {
                                    TypeId::Named(ref n) if n.as_str() == "Closure" => {
                                        TypeId::InferenceVar
                                    }
                                    other => other,
                                }
                            }
                            None => TypeId::Unknown,
                        };
                        return Ok(TypeId::Dictionary {
                            key: key.clone(),
                            value: Box::new(u),
                        });
                    }
                }
                // Array.map: result Array<U> from transform closure result type.
                // Args already analyzed above (P0d contextual params for closures).
                if matches!(lookup_array_method(name.as_str()), Some(MethodId::ArrMap)) {
                    if matches!(obj_ty, TypeId::Array(_)) {
                        let u = match args.first() {
                            Some(arg) => {
                                let t = self
                                    .expr_types
                                    .get(&expr_span_start(&arg.value))
                                    .cloned()
                                    .unwrap_or(TypeId::Unknown);
                                match t {
                                    TypeId::Named(ref n) if n.as_str() == "Closure" => {
                                        TypeId::InferenceVar
                                    }
                                    other => other,
                                }
                            }
                            None => TypeId::Unknown,
                        };
                        return Ok(TypeId::Array(Box::new(u)));
                    }
                }
                // Array.flatMap: unwrap one Array layer from transform result (else map-like).
                if name.as_str() == "flatMap" {
                    if matches!(obj_ty, TypeId::Array(_)) {
                        let r = match args.first() {
                            Some(arg) => self
                                .expr_types
                                .get(&expr_span_start(&arg.value))
                                .cloned()
                                .unwrap_or(TypeId::Unknown),
                            None => TypeId::Unknown,
                        };
                        return Ok(match r {
                            TypeId::Array(inner) => TypeId::Array(inner),
                            other => TypeId::Array(Box::new(other)),
                        });
                    }
                }
                // Array.reduce: result U from initial (args[0]); facade still Int/Function.
                if matches!(
                    lookup_array_method(name.as_str()),
                    Some(MethodId::ArrReduce)
                ) {
                    if matches!(obj_ty, TypeId::Array(_)) {
                        let u = match args.first() {
                            Some(arg) => self
                                .expr_types
                                .get(&expr_span_start(&arg.value))
                                .cloned()
                                .unwrap_or(TypeId::Unknown),
                            None => TypeId::Unknown,
                        };
                        return Ok(u);
                    }
                }
                // Array.zip: runtime pairs are Array<[left, right]>; same elem → Array<Array<T>>.
                // Heterogeneous → Array<Array<Object>> (not Unknown; Unknown would assign to Array<T>).
                if name.as_str() == "zip" {
                    if let TypeId::Array(elem) = &obj_ty {
                        let other = match args.first() {
                            Some(arg) => self.analyze_expr(&arg.value)?,
                            None => TypeId::Unknown,
                        };
                        let pair_elem = match other {
                            TypeId::Array(elem2)
                                if is_compatible(elem.as_ref(), elem2.as_ref())
                                    && is_compatible(elem2.as_ref(), elem.as_ref()) =>
                            {
                                TypeId::Array(elem.clone())
                            }
                            _ => TypeId::Array(Box::new(TypeId::Named(SmolStr::new("Object")))),
                        };
                        return Ok(TypeId::Array(Box::new(pair_elem)));
                    }
                }
                let ret = self.infer_member_type(&obj_ty, name);
                Ok(self.substitute_receiver_type(object, &obj_ty, &ret))
            }
            _ => {
                self.analyze_expr(callee)?;
                if let Expr::OptionalChain {
                    object, name, span, ..
                } = callee
                {
                    let obj_span = expr_span(object);
                    let key = (obj_span.start, obj_span.start.saturating_add(obj_span.len));
                    if let Some(obj_ty) = self.expr_span_types.get(&key).cloned() {
                        self.note_method_call(*span, &obj_ty, name);
                    }
                }
                for arg in args {
                    self.analyze_expr(&arg.value)?;
                }
                if let Expr::Member {
                    object,
                    name: member,
                    ..
                } = callee
                {
                    if let Expr::Ident {
                        name: enum_name, ..
                    } = object.as_ref()
                    {
                        if let Some((type_params, where_clause)) =
                            self.generic_enums.get(enum_name).cloned()
                        {
                            let type_args = self.infer_enum_case_type_args(
                                &type_params,
                                enum_name,
                                member,
                                args,
                            );
                            self.validate_generic_instantiation_with(
                                enum_name,
                                &type_params,
                                &where_clause,
                                &type_args,
                                expr_span(callee),
                            );
                            self.record_instantiation(enum_name.clone(), type_args);
                        } else if let Some((type_params, where_clause)) =
                            self.generic_final_classes.get(enum_name).cloned()
                        {
                            let type_args = self.infer_enum_case_type_args(
                                &type_params,
                                enum_name,
                                member,
                                args,
                            );
                            self.validate_generic_instantiation_with(
                                enum_name,
                                &type_params,
                                &where_clause,
                                &type_args,
                                expr_span(callee),
                            );
                            self.record_instantiation(enum_name.clone(), type_args);
                        }
                    }
                }
                Ok(TypeId::Void)
            }
        }
    }

    pub(crate) fn infer_pattern_type(&self, pattern: &Expr) -> SyxResult<TypeId> {
        match pattern {
            // P0d: `if let v = x` / `guard let` bind the unwrapped Optional payload.
            Expr::Ident { name, .. } => {
                let ty = self
                    .scope
                    .lookup(name)
                    .or_else(|| self.globals.get(name))
                    .map(|s| s.ty.clone())
                    .unwrap_or(TypeId::Unknown);
                Ok(match ty {
                    TypeId::Optional(inner) => *inner,
                    other => other,
                })
            }
            Expr::Member { object, name, .. } => {
                if let Expr::Ident { name: obj_name, .. } = object.as_ref() {
                    if let Some(sym) = self
                        .scope
                        .lookup(obj_name)
                        .or_else(|| self.globals.get(obj_name))
                    {
                        if let TypeId::Optional(inner) = &sym.ty {
                            return Ok(inner.as_ref().clone());
                        }
                        if let TypeId::Named(type_name) = &sym.ty {
                            if let Some(exports) = self.globals.get(type_name) {
                                let _ = exports;
                            }
                        }
                    }
                }
                let obj_ty = match object.as_ref() {
                    Expr::Ident { name, .. } => self
                        .scope
                        .lookup(name)
                        .or_else(|| self.globals.get(name))
                        .map(|s| s.ty.clone())
                        .unwrap_or(TypeId::Unknown),
                    _ => TypeId::Unknown,
                };
                if matches!(obj_ty, TypeId::Optional(_)) {
                    Ok(self.infer_member_type(&obj_ty, name))
                } else {
                    Ok(TypeId::Unknown)
                }
            }
            // `if let d = a as? Dog` binds `Dog`, not `Dog?`.
            Expr::OptionalCast { target, .. } => Ok(self.resolve_type_expr(target)),
            _ => Ok(TypeId::Unknown),
        }
    }

    pub(crate) fn check_assignable(
        &self,
        expected: TypeId,
        found: TypeId,
        name: &str,
        span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        let expected = self.expand_type_aliases(&expected);
        let found = self.expand_type_aliases(&found);
        if let (TypeId::Named(base), TypeId::Named(sub)) = (&expected, &found) {
            if self.is_subclass_of(sub.as_str(), base.as_str()) {
                return Ok(());
            }
        }
        // S1-I8: bare protocol type as annotation (`Array<Shape>`, `Shape`).
        if self.type_satisfies_as_protocol_bound(&expected, &found) {
            return Ok(());
        }
        if self.extension_formal_satisfies(&expected, &found) {
            return Ok(());
        }
        if let (TypeId::Array(exp_e), TypeId::Array(found_e)) = (&expected, &found) {
            if self.type_satisfies_as_protocol_bound(exp_e, found_e) {
                return Ok(());
            }
        }
        match check_assignable(expected, found, name) {
            Ok(()) => Ok(()),
            Err(err) => Err(self.error_at(err.message, span, err.code)),
        }
    }

    /// `found` may be used where `expected` is a (local) protocol requirement
    /// or `any`/`some` existential of that protocol.
    pub(crate) fn type_satisfies_as_protocol_bound(
        &self,
        expected: &TypeId,
        found: &TypeId,
    ) -> bool {
        let proto_name = match expected {
            TypeId::Named(proto) if self.protocol_names.contains(proto) => proto.as_str(),
            TypeId::OpaqueAny(inner) | TypeId::OpaqueSome(inner) => match inner.as_ref() {
                TypeId::Named(proto) if self.protocol_names.contains(proto) => proto.as_str(),
                _ => return false,
            },
            _ => return false,
        };
        // `any P` / `some P` already carry the protocol; a parameter of type `P` accepts them.
        let found = match found {
            TypeId::OpaqueAny(inner) | TypeId::OpaqueSome(inner) => inner.as_ref(),
            other => other,
        };
        self.type_id_satisfies_protocol(found, proto_name)
    }

    /// `Element` inside `extension Array where Element: User` may be returned as `User`.
    fn extension_formal_satisfies(&self, expected: &TypeId, found: &TypeId) -> bool {
        let found_name = match found {
            TypeId::Named(n) | TypeId::GenericParam(n) => n,
            _ => return false,
        };
        let Some(bound) = self.current_extension_bounds.get(found_name) else {
            return false;
        };
        let bound_ty = crate::type_name_to_id(bound.as_str());
        if crate::type_checker::is_compatible(expected, &bound_ty) {
            return true;
        }
        matches!(expected, TypeId::Optional(inner) if crate::type_checker::is_compatible(inner, &bound_ty) || inner.as_ref() == &bound_ty)
    }

    pub(crate) fn is_subclass_of(&self, sub: &str, base: &str) -> bool {
        if sub == base {
            return true;
        }
        self.class_superclasses
            .get(&SmolStr::new(sub))
            .map(|parent| self.is_subclass_of(parent.as_str(), base))
            .unwrap_or(false)
    }

    pub(crate) fn check_assignable_with_literal(
        &mut self,
        expected: TypeId,
        found: TypeId,
        name: &str,
        init: Option<&Expr>,
        decl_span: syx_diagnostics::Span,
    ) -> SyxResult<()> {
        let diag_span = init.map(expr_span).unwrap_or(decl_span);
        if matches!(expected, TypeId::OpaqueAny(_) | TypeId::OpaqueSome(_)) {
            if self.check_opaque_protocol_assignable(&expected, &found, name, diag_span) {
                return Ok(());
            }
        }
        // Peel nested Group so `(128)` / `(8i16)` match bare-literal S011/S004.
        // After peel, fold one Unary Neg + Integer (`checked_neg`) → same S011/S004.
        // After peel, Double → integer annotation → S004 (mirror cast).
        // ≠ as? · ≠ change is_integer_narrowing · ≠ Cast · ≠ MIR R003.
        if let Some(init_expr) = init {
            let peeled = self.peel_expr_groups(init_expr);
            let folded_owned: Option<Literal> = if let Expr::Unary {
                op: UnaryOp::Neg,
                expr: inner,
                ..
            } = peeled
            {
                if let Expr::Literal {
                    value: Literal::Integer { value, suffix },
                    ..
                } = inner.as_ref()
                {
                    value.checked_neg().map(|negated| Literal::Integer {
                        value: negated,
                        suffix: suffix.clone(),
                    })
                } else {
                    None
                }
            } else {
                None
            };
            let value: Option<&Literal> = if let Some(ref owned) = folded_owned {
                Some(owned)
            } else if let Expr::Literal { value, .. } = peeled {
                Some(value)
            } else {
                None
            };
            if let Some(value) = value {
                // Float literal → integer target (mirror cast S004).
                if let Literal::Double { suffix, .. } = value {
                    if let TypeId::Numeric(exp) = &expected {
                        if is_integer(*exp) {
                            let found_kind = suffix
                                .as_deref()
                                .and_then(from_suffix)
                                .unwrap_or(NumericKind::Double);
                            self.errors.push(self.error_at(
                                format!(
                                    "Type mismatch for '{name}': expected {}, found {}",
                                    type_id_to_diag_name(&expected),
                                    type_id_to_diag_name(&TypeId::numeric(found_kind))
                                ),
                                diag_span,
                                "S004",
                            ));
                            return Ok(());
                        }
                    }
                }
                self.check_literal_in_range(value, &expected, diag_span);
                if matches!(expected, TypeId::Named(ref n) if n.as_str() == "Character") {
                    if let Literal::String(s) = value {
                        if s.chars().count() != 1 {
                            self.errors.push(self.error_at(
                                format!(
                                    "Type mismatch for '{name}': expected Character, found multi-scalar String literal"
                                ),
                                diag_span,
                                "S004",
                            ));
                            return Ok(());
                        }
                        return Ok(());
                    }
                }
                // Integer suffix under a float annotation is not contextual (`1i16` → Float).
                // Suffixed integers also must not use assign-site narrowing (`8i16` → Int8 → S004).
                if let (
                    TypeId::Numeric(exp),
                    Literal::Integer {
                        suffix: Some(suf), ..
                    },
                ) = (&expected, value)
                {
                    if let Some(found_kind) = from_suffix(suf) {
                        if is_float(*exp) && is_integer(found_kind) {
                            self.errors.push(self.error_at(
                                format!(
                                    "Type mismatch for '{name}': expected {}, found {}",
                                    type_id_to_diag_name(&expected),
                                    type_id_to_diag_name(&TypeId::numeric(found_kind))
                                ),
                                diag_span,
                                "S004",
                            ));
                            return Ok(());
                        }
                        if is_integer(*exp)
                            && is_integer(found_kind)
                            && !is_implicit_convertible(found_kind, *exp)
                        {
                            self.errors.push(self.error_at(
                                format!(
                                    "Type mismatch for '{name}': expected {}, found {}",
                                    type_id_to_diag_name(&expected),
                                    type_id_to_diag_name(&TypeId::numeric(found_kind))
                                ),
                                diag_span,
                                "S004",
                            ));
                            return Ok(());
                        }
                    }
                }
            }
        }
        if matches!(expected, TypeId::Set(_)) {
            if let TypeId::Array(elem) = &found {
                let TypeId::Set(set_elem) = &expected else {
                    return self.check_assignable(expected, found, name, diag_span);
                };
                if !self.is_compatible(set_elem, elem) && !elem.is_inference_hole() {
                    return self.check_assignable(expected, found, name, diag_span);
                }
                self.validate_set_elem_hashable(set_elem, diag_span);
                return Ok(());
            }
            if matches!(&found, TypeId::Named(n) if n.as_str() == "Set") {
                let TypeId::Set(set_elem) = &expected else {
                    return self.check_assignable(expected, found, name, diag_span);
                };
                self.validate_set_elem_hashable(set_elem, diag_span);
                return Ok(());
            }
        }
        // Explicit `: Object` + dict literal (possibly heterogeneous).
        if matches!(&expected, TypeId::Named(n) if n.as_str() == "Object") {
            if let Some(Expr::Literal {
                value: Literal::Dict(_),
                ..
            }) = init
            {
                return Ok(());
            }
        }
        // Annotated `Dictionary`/`[K:V]` ← dict literal: check key/value vs declared.
        if let TypeId::Dictionary {
            key: exp_key,
            value: exp_val,
        } = &expected
        {
            if let Some(Expr::Literal {
                value: Literal::Dict(entries),
                ..
            }) = init
            {
                if matches!(&found, TypeId::Dictionary { .. }) {
                    self.validate_dict_key_hashable(exp_key, diag_span);
                    for (k, v) in entries {
                        let kt = self.type_of_expr(k);
                        let vt = self.type_of_expr(v);
                        if !kt.is_inference_hole()
                            && kt != **exp_key
                            && !self.is_compatible(exp_key, &kt)
                            && !self.is_compatible(&kt, exp_key)
                        {
                            self.errors.push(self.error_at(
                                format!(
                                    "Collection elements have inconsistent types: expected {}, found {}",
                                    type_id_to_diag_name(exp_key),
                                    type_id_to_diag_name(&kt)
                                ),
                                expr_span(k),
                                "S014",
                            ));
                        }
                        if !vt.is_inference_hole()
                            && vt != **exp_val
                            && !self.is_compatible(exp_val, &vt)
                            && !self.is_compatible(&vt, exp_val)
                        {
                            self.errors.push(self.error_at(
                                format!(
                                    "Collection elements have inconsistent types: expected {}, found {}",
                                    type_id_to_diag_name(exp_val),
                                    type_id_to_diag_name(&vt)
                                ),
                                expr_span(v),
                                "S014",
                            ));
                        }
                    }
                    return Ok(());
                }
            }
        }
        self.check_assignable(expected, found, name, diag_span)
    }

    /// Analyze `expr`, applying contextual typing when `expected` is known.
    /// Dict literals become `Object` only under an explicit `Object` expectation.
    pub(crate) fn analyze_expr_with_expected(
        &mut self,
        expr: &Expr,
        expected: Option<&TypeId>,
    ) -> SyxResult<TypeId> {
        // P0b D6: under `: Closure` / `(T)->U` (encoded as Named("Closure")), a
        // closure literal is the callable itself — not its body result / Unknown.
        if let Some(TypeId::Named(n)) = expected {
            if n.as_str() == "Closure" {
                if matches!(expr, Expr::Closure { .. }) {
                    let _ = self.analyze_expr(expr)?;
                    let ty = TypeId::Named(SmolStr::new("Closure"));
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        // G2: `return .green` parses as `Self.green`; resolve against the expected enum.
        if let Some(TypeId::Named(exp)) = expected {
            if let Expr::Member { object, name, .. } = expr {
                if matches!(object.as_ref(), Expr::Ident { name: obj, .. } if obj.as_str() == "Self")
                    && self
                        .enum_cases
                        .get(exp)
                        .is_some_and(|cases| cases.iter().any(|c| c == name))
                {
                    let ty = TypeId::Named(exp.clone());
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        if let Some(TypeId::Named(n)) = expected {
            if n.as_str() == "Object" {
                if let Expr::Literal {
                    value: Literal::Dict(entries),
                    ..
                } = expr
                {
                    for (k, v) in entries {
                        self.analyze_expr(k)?;
                        self.analyze_expr(v)?;
                    }
                    let ty = TypeId::Named(SmolStr::new("Object"));
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        // `Set()` under `: Set<T>` → `Set<T>` (bare ctor is `Named("Set")`).
        if let Some(TypeId::Set(elem)) = expected {
            if let Expr::Call { callee, args, .. } = expr {
                if args.is_empty() {
                    if let Expr::Ident { name, .. } = callee.as_ref() {
                        if name.as_str() == "Set" {
                            let _ = self.analyze_expr(expr)?;
                            let ty = TypeId::Set(elem.clone());
                            self.record_expr_type(expr, ty.clone());
                            return Ok(ty);
                        }
                    }
                }
            }
        }
        // Empty `{}` / `[:]` under `: Dictionary<K, V>` → Dictionary<K, V>
        // (same idea as empty `[]` under Array/Set annotations).
        if let Some(TypeId::Dictionary { key, value }) = expected {
            if let Expr::Literal {
                value: Literal::Dict(entries),
                ..
            } = expr
            {
                if entries.is_empty() {
                    self.validate_dict_key_hashable(key, expr_span(expr));
                    let ty = TypeId::Dictionary {
                        key: key.clone(),
                        value: value.clone(),
                    };
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        // S1-I8/I10: `[Circle(), Square()]` under `: Array<Shape>` (protocol or class).
        if let Some(TypeId::Array(elem_expected)) = expected {
            if let Expr::Array { elements, span, .. } = expr {
                let is_proto_elem = match elem_expected.as_ref() {
                    TypeId::Named(n) if self.protocol_names.contains(n) => true,
                    TypeId::OpaqueAny(inner) | TypeId::OpaqueSome(inner) => {
                        matches!(inner.as_ref(), TypeId::Named(n) if self.protocol_names.contains(n))
                    }
                    _ => false,
                };
                let is_class_elem = matches!(
                    elem_expected.as_ref(),
                    TypeId::Named(n) if self.class_names.contains(n)
                );
                // S1-I12: `Array<Any>` / `Array<Object>` mixed literals (book Ch05).
                let is_erasure_elem = matches!(
                    elem_expected.as_ref(),
                    TypeId::Named(n) if matches!(n.as_str(), "Any" | "Object")
                );
                if is_proto_elem || is_class_elem || is_erasure_elem || elements.is_empty() {
                    for el in elements {
                        let found = self.analyze_expr(el)?;
                        if is_erasure_elem || found.is_inference_hole() {
                            continue;
                        }
                        let ok = found == **elem_expected
                            || is_compatible(elem_expected, &found)
                            || self.type_satisfies_as_protocol_bound(elem_expected, &found)
                            || matches!(
                                (elem_expected.as_ref(), &found),
                                (TypeId::Named(base), TypeId::Named(sub))
                                    if self.is_subclass_of(sub.as_str(), base.as_str())
                            );
                        if !ok {
                            self.errors.push(self.error_at(
                                format!(
                                    "Collection elements have inconsistent types: expected {}, found {}",
                                    type_id_to_diag_name(elem_expected),
                                    type_id_to_diag_name(&found)
                                ),
                                *span,
                                "S014",
                            ));
                        }
                    }
                    let ty = TypeId::Array(elem_expected.clone());
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        // Unsuffixed integer literal under an integer or float annotation → contextual type
        // (e.g. `let x: Int8 = 8`, `let y: Double = 1`). Suffixed literals keep literal_numeric_type.
        if let Some(TypeId::Numeric(kind)) = expected {
            if is_integer(*kind) || is_float(*kind) {
                if let Expr::Literal {
                    value: Literal::Integer { suffix: None, .. },
                    ..
                } = expr
                {
                    let ty = expected.cloned().unwrap();
                    self.record_expr_type(expr, ty.clone());
                    return Ok(ty);
                }
            }
        }
        self.analyze_expr(expr)
    }

    /// P0d D13: expand top-level `typealias` names before compatibility.
    pub(crate) fn expand_type_aliases(&self, ty: &TypeId) -> TypeId {
        match ty {
            TypeId::Named(n) => {
                if let Some(alias) = self.type_aliases.get(n) {
                    return self.expand_type_aliases(&type_expr_to_id_with_aliases(
                        alias,
                        &self.type_aliases,
                    ));
                }
                ty.clone()
            }
            TypeId::Optional(inner) => TypeId::Optional(Box::new(self.expand_type_aliases(inner))),
            TypeId::Array(inner) => TypeId::Array(Box::new(self.expand_type_aliases(inner))),
            TypeId::Set(inner) => TypeId::Set(Box::new(self.expand_type_aliases(inner))),
            TypeId::Reference(inner) => {
                TypeId::Reference(Box::new(self.expand_type_aliases(inner)))
            }
            TypeId::MutReference(inner) => {
                TypeId::MutReference(Box::new(self.expand_type_aliases(inner)))
            }
            TypeId::Dictionary { key, value } => TypeId::Dictionary {
                key: Box::new(self.expand_type_aliases(key)),
                value: Box::new(self.expand_type_aliases(value)),
            },
            other => other.clone(),
        }
    }

    /// `Kind` ≡ `Outer_Kind` ≡ `Outer.Kind` for nested types.
    pub(crate) fn nested_type_names_equivalent(&self, a: &str, b: &str) -> bool {
        if a == b {
            return true;
        }
        for (dotted, mangled) in &self.nested_type_dotted {
            let short = dotted.rsplit('.').next().unwrap_or("");
            if (mangled.as_str() == a && short == b) || (mangled.as_str() == b && short == a) {
                return true;
            }
        }
        false
    }

    pub(crate) fn is_compatible(&self, expected: &TypeId, found: &TypeId) -> bool {
        let expected = self.expand_type_aliases(expected);
        let found = self.expand_type_aliases(found);
        if is_compatible(&expected, &found) {
            return true;
        }
        if let (TypeId::Named(a), TypeId::Named(b)) = (&expected, &found) {
            if self.nested_type_names_equivalent(a.as_str(), b.as_str()) {
                return true;
            }
        }
        if self.extension_formal_satisfies(&expected, &found) {
            return true;
        }
        if self.type_satisfies_as_protocol_bound(&expected, &found) {
            return true;
        }
        if let (TypeId::Named(base), TypeId::Named(sub)) = (&expected, &found) {
            if self.is_subclass_of(sub.as_str(), base.as_str()) {
                return true;
            }
        }
        if let (TypeId::Array(a), TypeId::Array(b)) = (&expected, &found) {
            return self.is_compatible(a, b) || self.type_satisfies_as_protocol_bound(a, b);
        }
        false
    }
}
