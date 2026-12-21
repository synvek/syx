//! SYX semantic collect_decls face (S2-I250).
//! Zero-semantics peel from semantic_analyzer.rs.

use crate::semantic_analyzer::SemanticAnalyzer;
use crate::{
    has_attr, is_forbidden_internal_import, mark_generic_params, type_expr_to_id,
    type_expr_to_id_with_aliases, type_expr_to_id_with_type_params, Symbol, TypeId,
};
use indexmap::{IndexMap, IndexSet};
use smol_str::SmolStr;
use std::collections::HashSet;
use syx_ast::{AccessLevel, Decl, Expr, Literal, ParamLabel, Stmt, TypeExpr};

fn literal_init_type(expr: &Expr) -> Option<TypeId> {
    let Expr::Literal { value, .. } = expr else {
        return None;
    };
    Some(match value {
        Literal::Integer { .. } | Literal::BigInt(_) => TypeId::platform_int(),
        Literal::Double { .. } => TypeId::Numeric(syx_stdlib::NumericKind::Double),
        Literal::String(_) | Literal::Interpolated(_) => TypeId::String,
        Literal::Bool(_) => TypeId::Bool,
        Literal::Nil | Literal::Regex(_) | Literal::Dict(_) => return None,
    })
}

fn is_subscript_get_method(name: &str) -> bool {
    name == "__subscript_get" || name.starts_with("__subscript_get__a")
}

fn is_subscript_set_method(name: &str) -> bool {
    name == "__subscript_set" || name.starts_with("__subscript_set__a")
}

use syx_diagnostics::SyxResult;

impl SemanticAnalyzer {
    pub(crate) fn register_nested_type_path(
        &mut self,
        outer: &SmolStr,
        inner: &SmolStr,
        mangled: &SmolStr,
    ) {
        let dotted = syx_ast::nested_type_dotted_path(outer.as_str(), inner.as_str());
        self.nested_type_dotted
            .insert(dotted.clone(), mangled.clone());
        self.type_aliases.insert(
            dotted,
            TypeExpr::Named {
                name: mangled.clone(),
                generics: vec![],
            },
        );
    }

    /// Aliases for resolving bare nested names inside `outer` (`Kind` → `Outer_Kind`).
    pub(crate) fn nested_short_aliases_for(&self, outer: &SmolStr) -> IndexMap<SmolStr, TypeExpr> {
        let mut aliases = self.type_aliases.clone();
        let outer_dotted = outer.as_str().replace('_', ".");
        let prefix = format!("{outer_dotted}.");
        for (dotted, mangled) in &self.nested_type_dotted {
            let Some(short) = dotted.strip_prefix(&prefix) else {
                continue;
            };
            if short.contains('.') {
                continue;
            }
            let short = SmolStr::new(short);
            // Do not clobber a top-level type or existing typealias.
            if self.class_names.contains(&short)
                || self.dataclass_names.contains(&short)
                || self.enum_cases.contains_key(&short)
                || aliases.contains_key(&short)
            {
                continue;
            }
            aliases.insert(
                short,
                TypeExpr::Named {
                    name: mangled.clone(),
                    generics: vec![],
                },
            );
        }
        aliases
    }

    /// TypeExpr → TypeId in the lexical scope of `outer` (nested short names expand).
    pub(crate) fn type_expr_to_id_in_outer(
        &self,
        ty: &TypeExpr,
        outer: &SmolStr,
        type_params: &[SmolStr],
    ) -> TypeId {
        let aliases = self.nested_short_aliases_for(outer);
        let id = type_expr_to_id_with_aliases(ty, &aliases);
        mark_generic_params(id, type_params)
    }

    /// Enum/final-class case payload → function_params for Ident/Member Call sink.
    fn register_enum_case_payload_params(
        &mut self,
        enum_name: &SmolStr,
        case: &SmolStr,
        fields: &[(SmolStr, TypeExpr)],
        type_params: &[SmolStr],
    ) {
        if fields.is_empty() {
            return;
        }
        let tys: Vec<TypeId> = fields
            .iter()
            .map(|(_, te)| type_expr_to_id_with_type_params(te, type_params))
            .collect();
        let labels: Vec<(ParamLabel, SmolStr)> = fields
            .iter()
            .map(|(f, _)| (ParamLabel::Same, f.clone()))
            .collect();
        let qual = SmolStr::new(format!("{enum_name}_{case}"));
        self.function_params.insert(qual.clone(), tys.clone());
        self.function_param_labels.insert(qual, labels.clone());
        // Bare case for Ident Call — skip if key already taken (cross-enum collision park).
        if !self.function_params.contains_key(case) {
            self.function_params.insert(case.clone(), tys);
            self.function_param_labels.insert(case.clone(), labels);
        }
    }

    /// Record one `init` and keep the last signature on `{Type}_init` for
    /// single-initializer lookup. Overload selection uses `init_overloads`.
    fn register_type_init_params(
        &mut self,
        type_name: &SmolStr,
        params: &[syx_ast::Param],
        type_params: &[SmolStr],
        failable: bool,
    ) {
        let labels: Vec<(ParamLabel, SmolStr)> = params
            .iter()
            .map(|p| (p.external_label.clone(), p.name.clone()))
            .collect();
        let tys: Vec<TypeId> = params
            .iter()
            .map(|p| {
                p.ty.as_ref()
                    .map(|ty| self.type_expr_to_id_in_outer(ty, type_name, type_params))
                    .unwrap_or(TypeId::InferenceVar)
            })
            .collect();
        let has_default: Vec<bool> = params.iter().map(|p| p.default.is_some()).collect();
        self.init_overloads
            .entry(type_name.clone())
            .or_default()
            .push(crate::semantic_analyzer::InitOverload {
                params: tys.clone(),
                labels: labels.clone(),
                has_default: has_default.clone(),
            });
        let init_name = SmolStr::new(format!("{type_name}_init"));
        self.function_param_labels.insert(init_name.clone(), labels);
        self.function_params.insert(init_name.clone(), tys);
        // Single-init types read defaults from this table (select_init_overload
        // only fires when there are 2+ overloads).
        self.function_param_has_default
            .insert(init_name, has_default);
        if failable {
            self.failable_inits.insert(type_name.clone());
        }
    }

    /// Nested type Init → `{Outer}_{Inner}_init` for Module.Type / Outer.Inner Call sink.
    fn register_nested_type_init_params(&mut self, qualified: &SmolStr, members: &[Decl]) {
        for member in members {
            if let Decl::Init {
                params, failable, ..
            } = member
            {
                self.register_type_init_params(qualified, params, &[], *failable);
            }
        }
    }

    fn collect_nested_type_decl(&mut self, outer: &SmolStr, decl: &Decl) {
        match decl {
            Decl::Class {
                name,
                span,
                access,
                members,
                conformances,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.register_nested_type_path(outer, name, &qualified);
                self.class_names.insert(qualified.clone());
                self.type_decl_spans.insert(qualified.clone(), *span);
                let mut methods = Vec::new();
                for member in members {
                    if let Decl::Function {
                        name: method,
                        return_type,
                        ..
                    } = member
                    {
                        let ret = return_type
                            .as_ref()
                            .map(type_expr_to_id)
                            .unwrap_or(TypeId::Void);
                        methods.push((method.clone(), ret.clone()));
                        self.function_return_types
                            .insert(SmolStr::new(format!("{qualified}_{method}")), ret);
                    }
                }
                if !methods.is_empty() {
                    self.class_methods.insert(qualified.clone(), methods);
                }
                if !conformances.is_empty() {
                    self.type_conformances
                        .insert(qualified.clone(), conformances.clone());
                }
                // Nested Module.Type / Outer.Inner Init → `{Outer}_{Inner}_init` params.
                self.register_nested_type_init_params(&qualified, members);
                self.record_member_typealias_bindings(&qualified, members);
                self.globals.insert(
                    qualified.clone(),
                    Symbol {
                        name: qualified.clone(),
                        ty: TypeId::Named(qualified.clone()),
                        mutable: false,
                        access: *access,
                    },
                );
                for member in members {
                    if matches!(
                        member,
                        Decl::Class { .. }
                            | Decl::Struct { .. }
                            | Decl::Enum { .. }
                            | Decl::FinalClass { .. }
                    ) {
                        self.collect_nested_type_decl(&qualified, member);
                    }
                }
            }
            Decl::Struct {
                name,
                span,
                access,
                conformances,
                fields,
                members,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.register_nested_type_path(outer, name, &qualified);
                self.class_names.insert(qualified.clone());
                self.dataclass_names.insert(qualified.clone());
                self.type_decl_spans.insert(qualified.clone(), *span);
                if !conformances.is_empty() {
                    self.type_conformances
                        .insert(qualified.clone(), conformances.clone());
                }
                let mut field_types: Vec<(SmolStr, TypeId)> = fields
                    .iter()
                    .map(|(n, t)| (n.clone(), type_expr_to_id(t)))
                    .collect();
                for member in members {
                    if let Decl::VarGlobal {
                        name: field,
                        ty,
                        computed_getter,
                        attrs,
                        ..
                    } = member
                    {
                        if computed_getter.is_some() || syx_ast::var_global_is_static(attrs) {
                            continue;
                        }
                        let field_ty = ty
                            .as_ref()
                            .map(type_expr_to_id)
                            .unwrap_or(TypeId::InferenceVar);
                        if !field_types.iter().any(|(f, _)| f == field) {
                            field_types.push((field.clone(), field_ty));
                        }
                    }
                }
                if !field_types.is_empty() {
                    self.dataclass_fields.insert(qualified.clone(), field_types);
                }
                // Nested struct Init → `{Outer}_{Inner}_init` params (≠).
                self.register_nested_type_init_params(&qualified, members);
                self.globals.insert(
                    qualified.clone(),
                    Symbol {
                        name: qualified.clone(),
                        ty: TypeId::Named(qualified.clone()),
                        mutable: false,
                        access: *access,
                    },
                );
                for member in members {
                    if matches!(
                        member,
                        Decl::Class { .. }
                            | Decl::Struct { .. }
                            | Decl::Enum { .. }
                            | Decl::FinalClass { .. }
                    ) {
                        self.collect_nested_type_decl(&qualified, member);
                    }
                }
            }
            Decl::Enum {
                name,
                access,
                type_params,
                cases,
                conformances,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.register_nested_type_path(outer, name, &qualified);
                if !type_params.is_empty() {
                    self.generic_enums
                        .insert(qualified.clone(), (type_params.clone(), vec![]));
                }
                let case_names: Vec<SmolStr> = cases.iter().map(|(c, _, _)| c.clone()).collect();
                for (case, _, fields) in cases {
                    if !fields.is_empty() {
                        self.enum_case_field_types
                            .insert((qualified.clone(), case.clone()), fields.clone());
                        self.register_enum_case_payload_params(
                            &qualified,
                            case,
                            fields,
                            type_params,
                        );
                    }
                }
                self.enum_cases.insert(qualified.clone(), case_names);
                if !conformances.is_empty() {
                    self.type_conformances
                        .insert(qualified.clone(), conformances.clone());
                }
                self.globals.insert(
                    qualified.clone(),
                    Symbol {
                        name: qualified.clone(),
                        ty: TypeId::Named(qualified.clone()),
                        mutable: false,
                        access: *access,
                    },
                );
            }
            Decl::FinalClass {
                name,
                access,
                type_params,
                variants,
                ..
            } => {
                let qualified = SmolStr::new(format!("{outer}_{name}"));
                self.register_nested_type_path(outer, name, &qualified);
                if !type_params.is_empty() {
                    self.generic_final_classes
                        .insert(qualified.clone(), (type_params.clone(), vec![]));
                }
                let variant_names: Vec<SmolStr> = variants.iter().map(|(v, _)| v.clone()).collect();
                for (variant, fields) in variants {
                    if !fields.is_empty() {
                        self.enum_case_field_types
                            .insert((qualified.clone(), variant.clone()), fields.clone());
                        self.register_enum_case_payload_params(
                            &qualified,
                            variant,
                            fields,
                            type_params,
                        );
                    }
                }
                self.enum_cases.insert(qualified.clone(), variant_names);
                self.globals.insert(
                    qualified.clone(),
                    Symbol {
                        name: qualified.clone(),
                        ty: TypeId::Named(qualified.clone()),
                        mutable: false,
                        access: *access,
                    },
                );
            }
            _ => {}
        }
    }

    pub(crate) fn collect_decls(&mut self, decls: &[Decl]) -> SyxResult<()> {
        for decl in decls {
            match decl {
                Decl::Import { span, path, .. } => {
                    if let Some(first) = path.first() {
                        if is_forbidden_internal_import(first.as_str()) {
                            self.errors.push(self.error_at(
                                format!(
                                    "Module '{}' is internal to the compiler and cannot be imported",
                                    path.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(".")
                                ),
                                *span,
                                "M003",
                            ));
                        }
                    }
                    if let Some(path) = decl.import_path_str() {
                        self.imported_modules
                            .push(SmolStr::new(path.split('.').next().unwrap_or(&path)));
                    }
                }
                Decl::Function {
                    name,
                    span,
                    access,
                    attrs,
                    type_params,
                    where_clause,
                    throws_type,
                    return_type,
                    params,
                    ..
                } => {
                    if !self.defined_functions.insert(name.clone()) {
                        self.errors.push(self.error_at(
                            format!("Function '{name}' is already defined"),
                            *span,
                            "S001",
                        ));
                    }
                    self.check_prelude_name_shadow(name, *span, "function");
                    self.symbol_decl_spans.insert(name.clone(), span.start);
                    self.collect_function_isolation(name, attrs);
                    if throws_type.is_some() {
                        self.throwing_functions
                            .insert(name.clone(), throws_type.as_ref().map(type_expr_to_id));
                    }
                    if type_params.is_empty() {
                        self.function_params.insert(
                            name.clone(),
                            params
                                .iter()
                                .map(|p| {
                                    p.ty.as_ref()
                                        .map(type_expr_to_id)
                                        .unwrap_or(TypeId::InferenceVar)
                                })
                                .collect(),
                        );
                        // Keep default flags so arity can omit trailing defaults.
                        self.function_param_has_default.insert(
                            name.clone(),
                            params.iter().map(|p| p.default.is_some()).collect(),
                        );
                        self.function_param_labels.insert(
                            name.clone(),
                            params
                                .iter()
                                .map(|p| (p.external_label.clone(), p.name.clone()))
                                .collect(),
                        );
                        self.function_sending_params
                            .insert(name.clone(), params.iter().map(|p| p.sending).collect());
                        if let Some(rt) = return_type {
                            self.function_return_types
                                .insert(name.clone(), type_expr_to_id(rt));
                        }
                        self.globals.insert(
                            name.clone(),
                            Symbol {
                                name: name.clone(),
                                ty: TypeId::Void,
                                mutable: false,
                                access: *access,
                            },
                        );
                    } else {
                        self.generic_functions
                            .insert(name.clone(), (type_params.clone(), where_clause.clone()));
                        if let Some(rt) = return_type {
                            self.function_return_types
                                .insert(name.clone(), type_expr_to_id(rt));
                        }
                        self.function_param_labels.insert(
                            name.clone(),
                            params
                                .iter()
                                .map(|p| (p.external_label.clone(), p.name.clone()))
                                .collect(),
                        );
                        self.globals.insert(
                            name.clone(),
                            Symbol {
                                name: name.clone(),
                                ty: TypeId::GenericFn {
                                    name: name.clone(),
                                    type_params: type_params.clone(),
                                },
                                mutable: false,
                                access: *access,
                            },
                        );
                    }
                }
                Decl::VarGlobal {
                    name,
                    mutable,
                    ty,
                    init,
                    access,
                    ..
                } => {
                    let inferred = if matches!(init, Some(Expr::Closure { .. })) {
                        TypeId::Named(SmolStr::new("Closure"))
                    } else if let Some(expr) = init {
                        literal_init_type(expr).unwrap_or(TypeId::Unknown)
                    } else {
                        TypeId::Unknown
                    };
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: ty.as_ref().map(type_expr_to_id).unwrap_or(inferred),
                            mutable: *mutable,
                            access: *access,
                        },
                    );
                }
                Decl::Class {
                    name,
                    span,
                    access,
                    attrs,
                    superclass,
                    conformances,
                    type_params,
                    members,
                    ..
                } => {
                    self.check_prelude_name_shadow(name, *span, "class");
                    if attrs.iter().any(|a| {
                        matches!(
                            a.name.as_str(),
                            "Service" | "Component" | "service" | "component"
                        )
                    }) {
                        self.service_class_names.insert(name.clone());
                    }
                    if let Some(base) = superclass {
                        // Parser may put a lone `: Proto` in `superclass`; protocols are
                        // also in `class_names` for binding — do not treat them as bases.
                        if self.protocol_names.contains(base) {
                            // `class T: P` is parsed as a superclass when P is a local protocol.
                            self.type_conformances
                                .entry(name.clone())
                                .or_default()
                                .push(base.clone());
                        } else if !self.class_names.contains(base) {
                            self.errors.push(self.error_at(
                                format!("Unknown superclass '{base}' for class '{name}'"),
                                *span,
                                "S050",
                            ));
                        } else {
                            self.class_superclasses.insert(name.clone(), base.clone());
                        }
                    }
                    self.class_names.insert(name.clone());
                    self.type_decl_spans.insert(name.clone(), *span);
                    // `class Box<T>` init args infer like data-class / struct ctors.
                    if !type_params.is_empty() {
                        self.generic_type_ctors
                            .insert(name.clone(), type_params.clone());
                    }
                    // Nested types first so field/init annotations can resolve `Kind` → `Outer_Kind`.
                    for member in members {
                        if matches!(
                            member,
                            Decl::Class { .. }
                                | Decl::Struct { .. }
                                | Decl::Enum { .. }
                                | Decl::FinalClass { .. }
                        ) {
                            self.collect_nested_type_decl(name, member);
                        }
                    }
                    let mut methods = Vec::new();
                    let mut fields: Vec<(SmolStr, TypeId)> = Vec::new();
                    let mut prop_getters: IndexMap<SmolStr, TypeId> = IndexMap::new();
                    let mut prop_setters: HashSet<SmolStr> = HashSet::new();
                    for member in members {
                        if let Decl::VarGlobal {
                            name: field,
                            ty,
                            computed_getter,
                            computed_setter,
                            ..
                        } = member
                        {
                            let field_ty = ty
                                .as_ref()
                                .map(|t| self.type_expr_to_id_in_outer(t, name, type_params))
                                .unwrap_or(TypeId::InferenceVar);
                            fields.push((field.clone(), field_ty));
                            if computed_getter.is_some() && computed_setter.is_none() {
                                self.getter_only_properties
                                    .insert((name.clone(), field.clone()));
                            }
                        }
                        if let Decl::Function {
                            name: method,
                            return_type,
                            is_override,
                            is_final,
                            span: mspan,
                            params,
                            ..
                        } = member
                        {
                            // Desugared accessors → surface property name for completion / assign checks.
                            if let Some(field) = method.strip_prefix("__get_") {
                                let field = SmolStr::new(field);
                                let ret = return_type
                                    .as_ref()
                                    .map(type_expr_to_id)
                                    .unwrap_or(TypeId::InferenceVar);
                                prop_getters.insert(field, ret);
                                continue;
                            }
                            if let Some(field) = method.strip_prefix("__set_") {
                                prop_setters.insert(SmolStr::new(field));
                                continue;
                            }
                            let ret = return_type
                                .as_ref()
                                .map(type_expr_to_id)
                                .unwrap_or(TypeId::Void);
                            // Class-body desugared subscript (≠ extension-only registration).
                            // Arity-mangled `__subscript_get__aN` when multiple subscripts.
                            if is_subscript_get_method(method.as_str()) {
                                self.subscript_types.insert(name.clone());
                                self.subscript_return_types
                                    .insert(name.clone(), ret.clone());
                            }
                            if is_subscript_set_method(method.as_str()) {
                                self.subscript_set_types.insert(name.clone());
                            }
                            methods.push((method.clone(), ret.clone()));
                            // G19: class method bodies look up `{Type}_{method}` for S004.
                            self.function_return_types
                                .insert(SmolStr::new(format!("{name}_{method}")), ret.clone());
                            if *is_final {
                                self.final_methods.insert((name.clone(), method.clone()));
                            }
                            // Protocol names are also registered in `class_methods` so
                            // `: Proto` binding works; fulfilling a protocol requirement
                            // is not a class `override` (Swift-aligned).
                            if let Some(base) = superclass {
                                let base_is_protocol = self.protocol_names.contains(base);
                                if !base_is_protocol {
                                    if let Some(base_methods) = self.class_methods.get(base) {
                                        if let Some((_, base_ret)) =
                                            base_methods.iter().find(|(m, _)| m == method)
                                        {
                                            if !*is_override {
                                                self.errors.push(self.error_at(
                                                    format!(
                                                        "Method '{method}' overrides '{base}.{method}' but is missing 'override'"
                                                    ),
                                                    *mspan,
                                                    "S052",
                                                ));
                                            }
                                            if &ret != base_ret {
                                                self.errors.push(self.error_at(
                                                    format!(
                                                        "Override of '{base}.{method}' has incompatible return type"
                                                    ),
                                                    *mspan,
                                                    "S053",
                                                ));
                                            }
                                            if self
                                                .final_methods
                                                .contains(&(base.clone(), method.clone()))
                                            {
                                                self.errors.push(self.error_at(
                                                    format!(
                                                        "Method '{base}.{method}' is final and cannot be overridden"
                                                    ),
                                                    *mspan,
                                                    "S054",
                                                ));
                                            }
                                        } else if *is_override {
                                            self.errors.push(self.error_at(
                                                format!(
                                                    "'override' method '{method}' does not override any method in '{base}'"
                                                ),
                                                *mspan,
                                                "S051",
                                            ));
                                        }
                                    } else if *is_override {
                                        self.errors.push(self.error_at(
                                            format!(
                                                "'override' method '{method}' does not override any method in '{base}'"
                                            ),
                                            *mspan,
                                            "S051",
                                        ));
                                    }
                                } else if *is_override {
                                    // `: Protocol` is not a superclass; `override` is invalid.
                                    self.errors.push(self.error_at(
                                        format!(
                                            "'override' method '{method}' in '{name}' has no superclass"
                                        ),
                                        *mspan,
                                        "S051",
                                    ));
                                }
                            } else if *is_override {
                                self.errors.push(self.error_at(
                                    format!(
                                        "'override' method '{method}' in '{name}' has no superclass"
                                    ),
                                    *mspan,
                                    "S051",
                                ));
                            }
                            let _ = params;
                        }
                    }
                    for (field, field_ty) in &prop_getters {
                        if !fields.iter().any(|(f, _)| f == field) {
                            fields.push((field.clone(), field_ty.clone()));
                        }
                        if !prop_setters.contains(field) {
                            self.getter_only_properties
                                .insert((name.clone(), field.clone()));
                        }
                    }
                    if !fields.is_empty() {
                        self.dataclass_fields.insert(name.clone(), fields);
                    }
                    for member in members {
                        if let Decl::Init {
                            params, failable, ..
                        } = member
                        {
                            self.register_type_init_params(name, params, type_params, *failable);
                        }
                        if let Decl::Function {
                            name: method,
                            params,
                            type_params: method_type_params,
                            where_clause,
                            attrs,
                            ..
                        } = member
                        {
                            let method_name = SmolStr::new(format!("{name}_{method}"));
                            self.function_param_labels.insert(
                                method_name.clone(),
                                params
                                    .iter()
                                    .map(|p| (p.external_label.clone(), p.name.clone()))
                                    .collect(),
                            );
                            // Mangled method params for Member Unknown→ground sink.
                            if method_type_params.is_empty() {
                                self.function_params.insert(
                                    method_name.clone(),
                                    params
                                        .iter()
                                        .map(|p| {
                                            p.ty.as_ref()
                                                .map(|t| {
                                                    self.type_expr_to_id_in_outer(t, name, type_params)
                                                })
                                                .unwrap_or(TypeId::InferenceVar)
                                        })
                                        .collect(),
                                );
                            }
                            if !method_type_params.is_empty()
                                && attrs.iter().any(|a| a.name.as_str() == "static")
                            {
                                self.generic_functions.insert(
                                    method_name,
                                    (method_type_params.clone(), where_clause.clone()),
                                );
                            }
                        }
                    }
                    if !methods.is_empty() {
                        self.class_methods.insert(name.clone(), methods);
                    }
                    if !conformances.is_empty() {
                        // `class C: A, B` is parsed as superclass A plus conformance B
                        // when A is a user protocol. Keep the protocol pushed above.
                        let entry = self.type_conformances.entry(name.clone()).or_default();
                        for protocol in conformances {
                            if !entry.iter().any(|p| p == protocol) {
                                entry.push(protocol.clone());
                            }
                        }
                    }
                    self.record_member_typealias_bindings(name, members);
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::Actor {
                    name,
                    span,
                    access,
                    conformances,
                    members,
                    ..
                } => {
                    self.check_prelude_name_shadow(name, *span, "actor");
                    self.actor_types.insert(name.clone());
                    // Instance calls (`c.current()`) resolve via class_methods /
                    // function_return_types — same tables as class/struct (else InferenceVar → S016).
                    self.class_names.insert(name.clone());
                    let fields: HashSet<SmolStr> = members
                        .iter()
                        .filter_map(|m| {
                            if let Decl::VarGlobal { name: field, .. } = m {
                                Some(field.clone())
                            } else {
                                None
                            }
                        })
                        .collect();
                    self.actor_fields.insert(name.clone(), fields);
                    // Stored field types for `self.value` (same table class/struct use).
                    let field_types: Vec<(SmolStr, TypeId)> = members
                        .iter()
                        .filter_map(|m| {
                            if let Decl::VarGlobal {
                                name: field, ty, ..
                            } = m
                            {
                                let field_ty = ty
                                    .as_ref()
                                    .map(type_expr_to_id)
                                    .unwrap_or(TypeId::InferenceVar);
                                Some((field.clone(), field_ty))
                            } else {
                                None
                            }
                        })
                        .collect();
                    if !field_types.is_empty() {
                        self.dataclass_fields.insert(name.clone(), field_types);
                    }
                    let mut methods: Vec<(SmolStr, TypeId)> = Vec::new();
                    for member in members {
                        if let Decl::Init {
                            params, failable, ..
                        } = member
                        {
                            self.register_type_init_params(name, params, &[], *failable);
                        }
                        if let Decl::Function {
                            name: method,
                            params,
                            return_type,
                            type_params,
                            ..
                        } = member
                        {
                            self.actor_method_sending.insert(
                                (name.clone(), method.clone()),
                                params.iter().map(|p| p.sending).collect(),
                            );
                            let ret = return_type
                                .as_ref()
                                .map(type_expr_to_id)
                                .unwrap_or(TypeId::Void);
                            methods.push((method.clone(), ret.clone()));
                            let method_name = SmolStr::new(format!("{name}_{method}"));
                            self.function_param_labels.insert(
                                method_name.clone(),
                                params
                                    .iter()
                                    .map(|p| (p.external_label.clone(), p.name.clone()))
                                    .collect(),
                            );
                            if type_params.is_empty() {
                                self.function_params.insert(
                                    method_name.clone(),
                                    params
                                        .iter()
                                        .map(|p| {
                                            p.ty.as_ref()
                                                .map(type_expr_to_id)
                                                .unwrap_or(TypeId::InferenceVar)
                                        })
                                        .collect(),
                                );
                            }
                            self.function_return_types.insert(method_name, ret);
                        }
                    }
                    if !methods.is_empty() {
                        self.class_methods.insert(name.clone(), methods);
                    }
                    if !conformances.is_empty() {
                        let entry = self.type_conformances.entry(name.clone()).or_default();
                        for protocol in conformances {
                            if !entry.iter().any(|p| p == protocol) {
                                entry.push(protocol.clone());
                            }
                        }
                    }
                    self.record_member_typealias_bindings(name, members);
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::GlobalActor { name, access, .. } => {
                    self.global_actor_names.insert(name.clone());
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::DataClass {
                    name,
                    span,
                    access,
                    attrs,
                    type_params,
                    where_clause,
                    fields,
                    ..
                } => {
                    self.check_dataclass_codable_witness(
                        name,
                        *span,
                        attrs,
                        type_params,
                        where_clause,
                        fields,
                    );
                    self.dataclass_names.insert(name.clone());
                    self.type_decl_spans.insert(name.clone(), *span);
                    // P0b2 D5: field / init params use GenericParam for type formals.
                    if !type_params.is_empty() {
                        self.generic_type_ctors
                            .insert(name.clone(), type_params.clone());
                    }
                    let field_types: Vec<(SmolStr, TypeId)> = fields
                        .iter()
                        .map(|(f, ty)| {
                            (f.clone(), type_expr_to_id_with_type_params(ty, type_params))
                        })
                        .collect();
                    self.dataclass_fields
                        .insert(name.clone(), field_types.clone());
                    // DataClass memberwise ctor labels match Struct / book `Point(x:y:)`.
                    // (Was Omitted → labeled calls S042; P0b D4 restores Same.)
                    let init_name = SmolStr::new(format!("{name}_init"));
                    self.function_param_labels.insert(
                        init_name.clone(),
                        field_types
                            .iter()
                            .map(|(f, _)| (ParamLabel::Same, f.clone()))
                            .collect(),
                    );
                    self.function_params.insert(
                        init_name,
                        field_types.iter().map(|(_, ty)| ty.clone()).collect(),
                    );
                    if has_attr(attrs, "MainActor") {
                        self.main_actor_types.insert(name.clone());
                    }
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::Struct {
                    name,
                    span,
                    access,
                    type_params,
                    conformances,
                    fields,
                    members,
                    ..
                } => {
                    // S1-I2: Struct joins DataClass construction / field lookup path.
                    self.dataclass_names.insert(name.clone());
                    self.type_decl_spans.insert(name.clone(), *span);
                    if !type_params.is_empty() {
                        self.generic_type_ctors
                            .insert(name.clone(), type_params.clone());
                    }
                    // P0b2 D8: struct `: Proto` → same conformance table as class.
                    if !conformances.is_empty() {
                        self.type_conformances
                            .insert(name.clone(), conformances.clone());
                    }
                    let mut field_types: Vec<(SmolStr, TypeId)> = fields
                        .iter()
                        .map(|(f, ty)| {
                            (f.clone(), type_expr_to_id_with_type_params(ty, type_params))
                        })
                        .collect();
                    // Parallel to field_types: true when memberwise arg may be omitted.
                    let mut field_has_default: Vec<bool> = fields.iter().map(|_| false).collect();
                    let mut methods: Vec<(SmolStr, TypeId)> = Vec::new();
                    for member in members {
                        // E12: skip computed properties in memberwise field_types.
                        if syx_ast::var_global_is_computed(member) {
                            if let Decl::VarGlobal { name: field, .. } = member {
                                if let Some(idx) = field_types.iter().position(|(f, _)| f == field)
                                {
                                    field_types.remove(idx);
                                    if idx < field_has_default.len() {
                                        field_has_default.remove(idx);
                                    }
                                }
                            }
                            // Getter/setter registration happens in analyze; not here.
                        } else if let Decl::VarGlobal {
                            name: field,
                            ty,
                            init,
                            computed_getter,
                            attrs,
                            ..
                        } = member
                        {
                            if computed_getter.is_some() || syx_ast::var_global_is_static(attrs) {
                                // Computed and static members are not stored instance fields.
                            } else {
                                let field_ty = ty
                                    .as_ref()
                                    .map(|t| type_expr_to_id_with_type_params(t, type_params))
                                    .unwrap_or(TypeId::InferenceVar);
                                let has_default = init.is_some();
                                if let Some((idx, slot)) = field_types
                                    .iter_mut()
                                    .enumerate()
                                    .find(|(_, (f, _))| f == field)
                                {
                                    slot.1 = field_ty;
                                    if let Some(flag) = field_has_default.get_mut(idx) {
                                        *flag = has_default;
                                    }
                                } else {
                                    field_types.push((field.clone(), field_ty));
                                    field_has_default.push(has_default);
                                }
                            }
                        }
                        if let Decl::Function {
                            name: method,
                            return_type,
                            params,
                            type_params: method_type_params,
                            attrs,
                            ..
                        } = member
                        {
                            // P0e: struct type formals must mark method returns/params as
                            // GenericParam (fields already use type_expr_to_id_with_type_params).
                            let ret = return_type
                                .as_ref()
                                .map(|ty| type_expr_to_id_with_type_params(ty, type_params))
                                .unwrap_or(TypeId::Void);
                            // Struct-body desugared subscript (≠ extension-only registration).
                            if is_subscript_get_method(method.as_str()) {
                                self.subscript_types.insert(name.clone());
                                self.subscript_return_types
                                    .insert(name.clone(), ret.clone());
                            }
                            if is_subscript_set_method(method.as_str()) {
                                self.subscript_set_types.insert(name.clone());
                            }
                            methods.push((method.clone(), ret.clone()));
                            if attrs.iter().any(|a| a.name.as_str() == "mutating") {
                                self.mutating_methods.insert((name.clone(), method.clone()));
                            }
                            let method_name = SmolStr::new(format!("{name}_{method}"));
                            self.function_param_labels.insert(
                                method_name.clone(),
                                params
                                    .iter()
                                    .map(|p| (p.external_label.clone(), p.name.clone()))
                                    .collect(),
                            );
                            // Mangled method params for Member Unknown→ground sink.
                            if method_type_params.is_empty() {
                                self.function_params.insert(
                                    method_name.clone(),
                                    params
                                        .iter()
                                        .map(|p| {
                                            p.ty.as_ref()
                                                .map(|ty| {
                                                    type_expr_to_id_with_type_params(
                                                        ty,
                                                        type_params,
                                                    )
                                                })
                                                .unwrap_or(TypeId::InferenceVar)
                                        })
                                        .collect(),
                                );
                            }
                            self.function_return_types.insert(method_name, ret);
                        }
                        if let Decl::Init { params, .. } = member {
                            self.register_type_init_params(name, params, &[], false);
                        }
                    }
                    if !field_types.is_empty() {
                        self.dataclass_fields
                            .insert(name.clone(), field_types.clone());
                    }
                    // Memberwise init labels (book `Point(x:y:)` / positional).
                    if !self
                        .function_param_labels
                        .contains_key(&SmolStr::new(format!("{name}_init")))
                    {
                        let init_name = SmolStr::new(format!("{name}_init"));
                        self.function_param_labels.insert(
                            init_name.clone(),
                            field_types
                                .iter()
                                .map(|(f, _)| (ParamLabel::Same, f.clone()))
                                .collect(),
                        );
                        // Memberwise ctor params for Unknown→ground sink.
                        self.function_params.insert(
                            init_name.clone(),
                            field_types.iter().map(|(_, ty)| ty.clone()).collect(),
                        );
                        // Field defaults (`var n: Int = 0`) → omit from Cell() arity.
                        self.function_param_has_default
                            .insert(init_name, field_has_default);
                    }
                    if !methods.is_empty() {
                        self.class_methods.insert(name.clone(), methods);
                    }
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                    for member in members {
                        if matches!(
                            member,
                            Decl::Class { .. }
                                | Decl::Struct { .. }
                                | Decl::Enum { .. }
                                | Decl::FinalClass { .. }
                        ) {
                            self.collect_nested_type_decl(name, member);
                        }
                    }
                }
                Decl::FinalClass {
                    name,
                    access,
                    type_params,
                    variants,
                    ..
                } => {
                    if !type_params.is_empty() {
                        self.generic_final_classes
                            .insert(name.clone(), (type_params.clone(), vec![]));
                    }
                    let variant_names: Vec<SmolStr> =
                        variants.iter().map(|(v, _)| v.clone()).collect();
                    for (variant, fields) in variants {
                        if !fields.is_empty() {
                            self.enum_case_field_types
                                .insert((name.clone(), variant.clone()), fields.clone());
                            self.register_enum_case_payload_params(
                                name,
                                variant,
                                fields,
                                type_params,
                            );
                        }
                    }
                    self.enum_cases.insert(name.clone(), variant_names);
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::TypeAlias {
                    name, ty, access, ..
                } => {
                    self.type_aliases.insert(name.clone(), ty.clone());
                    let resolved = self.resolve_type_expr(ty);
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: resolved,
                            mutable: false,
                            access: *access,
                        },
                    );
                }
                Decl::Extension {
                    type_name,
                    conformances,
                    where_clause,
                    methods,
                    ..
                } => {
                    // ADR-324: where-gated protocol extensions are conditional, not unconditional.
                    if !conformances.is_empty() {
                        if where_clause.is_empty() {
                            self.type_conformances
                                .entry(type_name.clone())
                                .or_default()
                                .extend(conformances.iter().cloned());
                        } else {
                            for protocol in conformances {
                                self.conditional_conformances.push((
                                    type_name.clone(),
                                    protocol.clone(),
                                    where_clause.clone(),
                                ));
                            }
                        }
                    }
                    let mut ext_methods = Vec::new();
                    let mut ext_prop_getters: IndexMap<SmolStr, TypeId> = IndexMap::new();
                    let mut ext_prop_setters: IndexSet<SmolStr> = IndexSet::new();
                    for method in methods {
                        // S1-I12: nested types declared inside `extension Outer { struct Inner … }`.
                        if matches!(
                            method,
                            Decl::Class { .. }
                                | Decl::Struct { .. }
                                | Decl::Enum { .. }
                                | Decl::FinalClass { .. }
                        ) {
                            self.collect_nested_type_decl(type_name, method);
                            continue;
                        }
                        if let Decl::Function {
                            name,
                            access,
                            return_type,
                            params,
                            type_params,
                            attrs,
                            body,
                            ..
                        } = method
                        {
                            let ret = return_type
                                .as_ref()
                                .map(type_expr_to_id)
                                .unwrap_or(TypeId::Void);
                            if attrs.iter().any(|a| a.name.as_str() == "mutating") {
                                self.mutating_methods
                                    .insert((type_name.clone(), name.clone()));
                            }
                            // SyxHost façades `return __syx_*`; those host calls are
                            // otherwise inference holes and fail G19 return checks.
                            if type_name.as_str() == "SyxHost" {
                                if let Some(host) = syx_host_intrinsic_return(body) {
                                    self.function_return_types.insert(host, ret.clone());
                                }
                            }
                            // Desugared accessors → surface property name (completion / assign).
                            if let Some(field) = name.as_str().strip_prefix("__get_") {
                                let field = SmolStr::new(field);
                                ext_prop_getters.insert(field.clone(), ret.clone());
                                ext_methods.push((field.clone(), ret.clone()));
                                if !where_clause.is_empty() {
                                    self.extension_method_where
                                        .insert((type_name.clone(), field), where_clause.clone());
                                }
                            } else if let Some(field) = name.as_str().strip_prefix("__set_") {
                                ext_prop_setters.insert(SmolStr::new(field));
                            } else {
                                ext_methods.push((name.clone(), ret.clone()));
                                if !where_clause.is_empty() {
                                    self.extension_method_where.insert(
                                        (type_name.clone(), name.clone()),
                                        where_clause.clone(),
                                    );
                                }
                            }
                            if is_subscript_get_method(name.as_str()) {
                                self.subscript_types.insert(type_name.clone());
                                self.subscript_return_types
                                    .insert(type_name.clone(), ret.clone());
                            }
                            if is_subscript_set_method(name.as_str()) {
                                self.subscript_set_types.insert(type_name.clone());
                            }
                            // Keep mangled `__get_`/`__set_` symbols for Call resolution.
                            let mangled = SmolStr::new(format!("{type_name}_{name}"));
                            let is_prop_accessor = name.as_str().starts_with("__get_")
                                || name.as_str().starts_with("__set_");
                            // SyxHost façades land as pending Extension (SA-4-04); do not
                            // Attach param sinks — host Object/Any honesty is façade-only
                            // (≠ MethodId GA; keeps Hashable scalars calling hasher_combine).
                            let is_host_facade = type_name.as_str() == "SyxHost";
                            // Extension subscript index params.
                            // Ordinary extension method params for Member Unknown→ground
                            // sink (≠ host MethodId GA / generic extension / close soft arm).
                            // Type sink only. Do not attach function_param_labels here —
                            // stdlib extension label tables are incomplete vs call sites (S042).
                            if !is_prop_accessor && !is_host_facade && type_params.is_empty() {
                                self.function_params.insert(
                                    mangled.clone(),
                                    params
                                        .iter()
                                        .map(|p| {
                                            p.ty.as_ref()
                                                .map(type_expr_to_id)
                                                .unwrap_or(TypeId::InferenceVar)
                                        })
                                        .collect(),
                                );
                            }
                            self.function_return_types
                                .insert(mangled.clone(), ret.clone());
                            self.globals.insert(
                                mangled,
                                Symbol {
                                    name: SmolStr::new(format!("{type_name}_{name}")),
                                    ty: ret,
                                    mutable: false,
                                    access: *access,
                                },
                            );
                        }
                        // `extension Point { init() { self.init(x:0,y:0) } }` — allow
                        // `Point()` by treating memberwise fields as defaulted.
                        if let Decl::Init { params, .. } = method {
                            if params.is_empty() {
                                let init_name = SmolStr::new(format!("{type_name}_init"));
                                if let Some(flags) =
                                    self.function_param_has_default.get_mut(&init_name)
                                {
                                    for flag in flags.iter_mut() {
                                        *flag = true;
                                    }
                                } else if let Some(params) = self.function_params.get(&init_name) {
                                    let n = params.len();
                                    self.function_param_has_default
                                        .insert(init_name, vec![true; n]);
                                }
                            } else {
                                self.register_type_init_params(type_name, params, &[], false);
                            }
                        }
                    }
                    if !ext_prop_getters.is_empty() {
                        let fields = self.dataclass_fields.entry(type_name.clone()).or_default();
                        for (field, field_ty) in &ext_prop_getters {
                            if !fields.iter().any(|(f, _)| f == field) {
                                fields.push((field.clone(), field_ty.clone()));
                            }
                            if !ext_prop_setters.contains(field) {
                                self.getter_only_properties
                                    .insert((type_name.clone(), field.clone()));
                            }
                        }
                    }
                    if !ext_methods.is_empty() {
                        self.type_extension_methods
                            .entry(type_name.clone())
                            .or_default()
                            .extend(ext_methods);
                    }
                }
                Decl::Enum {
                    name,
                    access,
                    attrs,
                    type_params,
                    cases,
                    conformances,
                    ..
                } => {
                    if !type_params.is_empty() {
                        self.generic_enums
                            .insert(name.clone(), (type_params.clone(), vec![]));
                    }
                    let case_names: Vec<SmolStr> =
                        cases.iter().map(|(c, _, _)| c.clone()).collect();
                    for (case, _, fields) in cases {
                        if !fields.is_empty() {
                            self.enum_case_field_types
                                .insert((name.clone(), case.clone()), fields.clone());
                            // Enum case payload params (≠ Module.Type /).
                            self.register_enum_case_payload_params(
                                name,
                                case,
                                fields,
                                type_params,
                            );
                        }
                    }
                    self.enum_cases.insert(name.clone(), case_names.clone());
                    // S1-I4: `@Equatable enum` → protocol table (tag/case `==`).
                    if attrs.iter().any(|a| a.name.as_str() == "Equatable") {
                        self.type_conformances
                            .entry(name.clone())
                            .or_default()
                            .push(SmolStr::new("Equatable"));
                    }
                    // SA-2-02: `enum E: Error` (and other protocol lists) → conformance table.
                    if !conformances.is_empty() {
                        self.type_conformances
                            .entry(name.clone())
                            .or_default()
                            .extend(conformances.iter().cloned());
                    }
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: *access,
                        },
                    );
                    for case in case_names {
                        self.globals.insert(
                            case.clone(),
                            Symbol {
                                name: case.clone(),
                                ty: TypeId::Named(name.clone()),
                                mutable: false,
                                access: AccessLevel::Public,
                            },
                        );
                    }
                }
                Decl::Init { .. } | Decl::Deinit { .. } | Decl::TopLevelStmt { .. } => {}
                Decl::MacroDecl { .. }
                | Decl::MacroSiteInvoke { .. }
                | Decl::Subscript { .. }
                | Decl::OperatorFunc { .. } => {}
                Decl::Export { item, .. } => {
                    self.collect_decls(std::slice::from_ref(item.as_ref()))?;
                }
                Decl::ExportList { .. } => {}
                Decl::Protocol {
                    name,
                    span,
                    methods,
                    ..
                } => {
                    // Local protocols used as `: Protocol` superclass syntax (protocol binding).
                    self.class_names.insert(name.clone());
                    self.protocol_names.insert(name.clone());
                    self.type_decl_spans.insert(name.clone(), *span);
                    self.globals.insert(
                        name.clone(),
                        Symbol {
                            name: name.clone(),
                            ty: TypeId::Named(name.clone()),
                            mutable: false,
                            access: AccessLevel::Internal,
                        },
                    );
                    // Requirements must be visible before later extension bodies
                    // (`extension P { func f() { req() } }`) even if the protocol
                    // decl is analyzed after the extension.
                    let mut proto_methods: Vec<(SmolStr, TypeId)> = Vec::new();
                    for m in methods {
                        if let Decl::Function {
                            name: method,
                            return_type,
                            ..
                        } = m
                        {
                            let ret = return_type
                                .as_ref()
                                .map(type_expr_to_id)
                                .unwrap_or(TypeId::Void);
                            proto_methods.push((method.clone(), ret));
                        }
                    }
                    if !proto_methods.is_empty() && !self.class_methods.contains_key(name) {
                        self.class_methods.insert(name.clone(), proto_methods);
                    }
                }
            }
        }
        Ok(())
    }
}

/// `__syx_*` callee of a SyxHost façade that is a single `return host(...)`.
fn syx_host_intrinsic_return(body: &[Stmt]) -> Option<SmolStr> {
    for stmt in body {
        let Stmt::Return {
            value: Some(Expr::Call { callee, .. }),
            ..
        } = stmt
        else {
            continue;
        };
        if let Expr::Ident { name, .. } = callee.as_ref() {
            if name.as_str().starts_with("__syx_") {
                return Some(name.clone());
            }
        }
    }
    None
}
