//! SYX semantic analyze_stmt face (S2-I252).
//! Zero-semantics peel from semantic_analyzer.rs.

use crate::semantic_analyzer::SemanticAnalyzer;
use crate::semantic_helpers::{block_definitely_exits, stmt_span};
use crate::{
    borrow_regions_v7_enabled, expr_span, type_expr_to_id, Scope, Symbol, TypeId,
    MAX_COLLECTED_DIAGNOSTICS,
};
use smol_str::SmolStr;
use std::collections::HashSet;
use syx_ast::{is_pattern_wildcard, AccessLevel, Expr, Literal, Stmt};
use syx_diagnostics::SyxResult;

impl SemanticAnalyzer {
    /// Associated-value binding type for `case .c(let r)` from the enum payload.
    fn enum_variant_binding_type(
        &self,
        subject_ty: &TypeId,
        variant: &SmolStr,
        label: &Option<SmolStr>,
        index: usize,
    ) -> TypeId {
        let TypeId::Named(enum_name) = subject_ty else {
            return TypeId::InferenceVar;
        };
        let Some(fields) = self
            .enum_case_field_types
            .get(&(enum_name.clone(), variant.clone()))
        else {
            return TypeId::InferenceVar;
        };
        let te = if let Some(label) = label {
            fields
                .iter()
                .find(|(name, _)| name == label)
                .map(|(_, ty)| ty)
        } else {
            fields.get(index).map(|(_, ty)| ty)
        };
        te.map(type_expr_to_id).unwrap_or(TypeId::InferenceVar)
    }

    /// Record the inferred result of a desugared `static let` / computed getter.
    fn note_synthesized_getter_return(&mut self, fn_name: &SmolStr, ty: TypeId) {
        self.function_return_types
            .insert(fn_name.clone(), ty.clone());
        for (type_name, methods) in self.class_methods.iter_mut() {
            for (method, slot) in methods.iter_mut() {
                if fn_name.as_str() == format!("{type_name}_{method}") {
                    *slot = ty.clone();
                }
            }
        }
    }

    pub(crate) fn analyze_block(&mut self, stmts: &[Stmt]) -> SyxResult<()> {
        let mut child = Scope {
            parent: Some(Box::new(std::mem::take(&mut self.scope))),
            ..Default::default()
        };
        std::mem::swap(&mut self.scope, &mut child);
        let mut seen_exit = false;
        for stmt in stmts {
            if self.errors.len() >= MAX_COLLECTED_DIAGNOSTICS {
                break;
            }
            if seen_exit {
                let mut warn = self.error_at(
                    "unreachable statement after return / throw / break / continue",
                    stmt_span(stmt),
                    "S004",
                );
                warn.severity = syx_diagnostics::Severity::Warning;
                self.errors.push(warn);
            }
            // Keep analyzing later statements so LSP can show multiple errors at once.
            if let Err(e) = self.analyze_stmt(stmt) {
                self.push_diagnostic(e);
            }
            if matches!(
                stmt,
                Stmt::Return { .. }
                    | Stmt::Throw { .. }
                    | Stmt::Break { .. }
                    | Stmt::Continue { .. }
            ) {
                seen_exit = true;
            }
        }
        self.scope = *self.scope.parent.take().unwrap_or_default();
        Ok(())
    }

    fn analyze_stmt(&mut self, stmt: &Stmt) -> SyxResult<()> {
        match stmt {
            Stmt::VarDecl {
                name,
                mutable,
                ty,
                init,
                span,
                ..
            } => {
                let annotated = ty.as_ref().map(|t| {
                    self.validate_type_expr(t, *span);
                    self.resolve_type_expr(t)
                });
                let (inferred, expr_ty) = if let Some(expr) = init {
                    let ty = self.analyze_expr_with_expected(expr, annotated.as_ref())?;
                    // Closure expr analyze returns body result (for Array.map U);
                    // stored bindings must remain callable (`inc(1)`).
                    if matches!(expr, Expr::Closure { .. }) {
                        let clos = TypeId::Named(SmolStr::new("Closure"));
                        (clos.clone(), clos)
                    } else {
                        (ty.clone(), ty)
                    }
                } else {
                    // Bare let with no init/annotation is an inference hole.
                    (TypeId::InferenceVar, TypeId::InferenceVar)
                };
                let has_annotation = annotated.is_some();
                let final_ty = annotated.unwrap_or(inferred);
                if matches!(final_ty, TypeId::Void) {
                    self.errors.push(self.error_at(
                        "Type 'Void' cannot be used for variables; it is only valid as a return type",
                        *span,
                        "S024",
                    ));
                }
                if let Some(init_expr) = init.as_ref() {
                    self.check_assignable_with_literal(
                        final_ty.clone(),
                        expr_ty.clone(),
                        name,
                        Some(init_expr),
                        *span,
                    )?;
                    // Annotated ground sink — reject Unknown from
                    // untyped params / missing members (is_compatible still soft).
                    if has_annotation {
                        self.check_unknown_to_ground_sink(
                            &final_ty, &expr_ty, init_expr, name, *span,
                        )?;
                    }
                }
                self.define_symbol(
                    Symbol {
                        name: name.clone(),
                        ty: final_ty.clone(),
                        mutable: *mutable,
                        access: AccessLevel::Internal,
                    },
                    *span,
                )?;
                self.track_binding(name.clone(), final_ty.clone(), span.start);
                let mut recorded_args = None;
                if let Some(syx_ast::TypeExpr::Named { generics, .. }) = ty.as_ref() {
                    if !generics.is_empty() {
                        recorded_args = Some(
                            generics
                                .iter()
                                .map(|g| crate::type_id_to_name(&self.resolve_type_expr(g)))
                                .collect::<Vec<_>>(),
                        );
                    }
                }
                if recorded_args.is_none() {
                    if let Some(init_expr) = init.as_ref() {
                        recorded_args = self.generic_args_of_expr(init_expr);
                    }
                }
                if let Some(args) = recorded_args {
                    self.binding_generic_args.insert(name.clone(), args);
                } else {
                    self.binding_generic_args.shift_remove(name);
                }
                if self.current_function_is_async
                    && matches!(final_ty, TypeId::Reference(_) | TypeId::MutReference(_))
                {
                    self.local_ref_bindings.insert(name.clone());
                }
                if let Some(init_expr) = init {
                    if let Expr::Borrow { expr, mutable, .. } = init_expr {
                        if *mutable {
                            if let Expr::Ident { name: src, .. } = expr.as_ref() {
                                if self.borrow_region_depth > 0
                                    && self.immutable_ref_bindings.contains(src)
                                {
                                    self.errors.push(self.error_at(
                                        format!(
                                            "Cannot borrow '{src}' as mutable while an immutable borrow is active in this region"
                                        ),
                                        *span,
                                        "S011",
                                    ));
                                }
                            }
                        } else if let Expr::Ident { name: src, .. } = expr.as_ref() {
                            if borrow_regions_v7_enabled()
                                && self.current_function_is_async
                                && self.borrow_region_depth >= 2
                            {
                                self.errors.push(self.error_at(
                                    format!(
                                        "Nested async borrow region cannot reborrow '{src}' immutably"
                                    ),
                                    *span,
                                    "S011",
                                ));
                            }
                            if self.borrow_region_depth > 1 {
                                if let Some(lt) =
                                    ty.as_ref().and_then(|t| Self::infer_elided_lifetime(t))
                                {
                                    if !self.active_lifetime_labels.is_empty()
                                        && !self.active_lifetime_labels.contains(&lt)
                                    {
                                        self.errors.push(self.error_at(
                                            format!(
                                                "Conflicting borrow regions '{lt}' vs active {:?}",
                                                self.active_lifetime_labels
                                            ),
                                            *span,
                                            "S011",
                                        ));
                                    }
                                    self.active_lifetime_labels.insert(lt);
                                }
                            }
                            self.immutable_ref_bindings.insert(src.clone());
                        }
                    }
                }
                // R-35: async state-machine hoist rewrites cross-await `let` as
                // `var name` with no initializer — those are not user MainActor
                // shared mutable state and must not seed S020 freeze sets.
                let is_async_hoist_placeholder = *mutable && init.is_none();
                if self.current_function_is_async
                    && *mutable
                    && !is_async_hoist_placeholder
                    && !name.starts_with("__")
                    && !self.skip_main_actor_await_check
                    && self
                        .caller_global_actor(self.current_function.as_ref().unwrap())
                        .as_deref()
                        == Some("MainActor")
                {
                    self.main_actor_mutable_locals.insert(name.clone());
                }
                Ok(())
            }
            Stmt::Return { value, span } => {
                // Declared return type must accept the returned expression (S004).
                if let Some(v) = value {
                    // Closure expr analyze returns body result (HOF); return sites need
                    // the callable surface type (P0b D6 — mirror let/global remap).
                    let expected_ret = self.current_return_type.clone().or_else(|| {
                        self.current_function
                            .as_ref()
                            .and_then(|fn_name| self.function_return_types.get(fn_name).cloned())
                    });
                    let found = if matches!(v, Expr::Closure { .. }) {
                        let _ = self.analyze_expr(v)?;
                        TypeId::Named(SmolStr::new("Closure"))
                    } else {
                        // Contextual integer/float literals (`return 0` in `-> UInt`).
                        self.analyze_expr_with_expected(v, expected_ret.as_ref())?
                    };
                    self.check_return_lifetime(v);
                    if let Expr::Borrow { expr, .. } = v {
                        if let Expr::Ident { name, .. } = expr.as_ref() {
                            if self.scope.lookup(name).is_some() {
                                self.errors.push(self.error_at(
                                    format!("Cannot return reference to local binding '{name}'"),
                                    expr_span(v),
                                    "S011",
                                ));
                            }
                        }
                    }
                    if let Some(fn_name) = self.current_function.clone() {
                        if let Some(mut expected) = self
                            .current_return_type
                            .clone()
                            .or_else(|| self.function_return_types.get(&fn_name).cloned())
                        {
                            // `static let k = 1` desugars to `__get_k` with no return
                            // annotation, which collect records as Void.
                            if matches!(expected, TypeId::Void)
                                && fn_name.contains("__get_")
                                && !found.is_inference_hole()
                                && !matches!(found, TypeId::Void | TypeId::ErrorType)
                            {
                                self.note_synthesized_getter_return(&fn_name, found.clone());
                                expected = found.clone();
                            }
                            self.check_assignable_with_literal(
                                expected.clone(),
                                found.clone(),
                                "return",
                                Some(v),
                                *span,
                            )?;
                            // Unknown from untyped param / missing member → ground.
                            self.check_unknown_to_ground_sink(
                                &expected,
                                &found,
                                v,
                                "return",
                                expr_span(v),
                            )?;
                        }
                    }
                } else if let Some(fn_name) = self.current_function.clone() {
                    if let Some(expected) = self
                        .current_return_type
                        .clone()
                        .or_else(|| self.function_return_types.get(&fn_name).cloned())
                    {
                        if !matches!(expected, TypeId::Void) {
                            self.check_assignable_with_literal(
                                expected,
                                TypeId::Void,
                                "return",
                                None,
                                *span,
                            )?;
                        }
                    }
                }
                Ok(())
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => {
                self.analyze_expr(condition)?;
                let saved_borrows = self.mut_borrows.clone();
                self.analyze_block(then_branch)?;
                self.mut_borrows = saved_borrows.clone();
                if let Some(else_b) = else_branch {
                    self.analyze_block(else_b)?;
                }
                self.mut_borrows = saved_borrows;
                Ok(())
            }
            Stmt::While {
                condition, body, ..
            } => {
                let saved_borrows = self.mut_borrows.clone();
                self.analyze_expr(condition)?;
                self.analyze_block(body)?;
                self.mut_borrows = saved_borrows;
                Ok(())
            }
            Stmt::ForIn {
                name,
                value_name,
                iterable,
                body,
                span,
                ..
            } => {
                let iter_ty = self.analyze_expr(iterable)?;
                let (elem_ty, value_ty) = if value_name.is_some() {
                    match &iter_ty {
                        TypeId::Dictionary { key, value } => {
                            (key.as_ref().clone(), Some(value.as_ref().clone()))
                        }
                        TypeId::Named(n) if n.as_str() == "Object" => {
                            (TypeId::String, Some(TypeId::Named(SmolStr::new("Object"))))
                        }
                        _ => {
                            self.errors.push(self.error_at(
                                "for (k, v) requires a Dictionary",
                                *span,
                                "S012",
                            ));
                            (TypeId::Unknown, Some(TypeId::Unknown))
                        }
                    }
                } else {
                    let elem_ty = match &iter_ty {
                        TypeId::Array(inner) => inner.as_ref().clone(),
                        TypeId::Set(inner) => inner.as_ref().clone(),
                        TypeId::String => TypeId::String,
                        TypeId::Named(n) if n.as_str() == "Range" => TypeId::platform_int(),
                        TypeId::Named(n) if n.as_str() == "String" => TypeId::String,
                        TypeId::Named(n) => {
                            if !self.type_satisfies_protocol(n.as_str(), "Iterator") {
                                self.errors.push(self.error_at(
                                    format!(
                                        "Type '{n}' is not iterable; conform to Iterator or use Array/Set/Range"
                                    ),
                                    *span,
                                    "S012",
                                ));
                                TypeId::Unknown
                            } else {
                                TypeId::platform_int()
                            }
                        }
                        _ => {
                            self.errors.push(self.error_at(
                                "for-in requires an iterable type (Iterator, Array, Set, or Range)",
                                *span,
                                "S012",
                            ));
                            TypeId::Unknown
                        }
                    };
                    (elem_ty, None)
                };
                // E11: loop binding lives in a for-in child scope (not the
                // enclosing function), so a later `for i in …` can reuse `i`.
                let mut child = Scope {
                    parent: Some(Box::new(std::mem::take(&mut self.scope))),
                    ..Default::default()
                };
                std::mem::swap(&mut self.scope, &mut child);
                let define_res = self.define_symbol(
                    Symbol {
                        name: name.clone(),
                        ty: elem_ty,
                        mutable: false,
                        access: AccessLevel::Internal,
                    },
                    *span,
                );
                let define_val = if define_res.is_ok() {
                    if let Some(vname) = value_name {
                        self.define_symbol(
                            Symbol {
                                name: vname.clone(),
                                ty: value_ty.unwrap_or(TypeId::Unknown),
                                mutable: false,
                                access: AccessLevel::Internal,
                            },
                            *span,
                        )
                    } else {
                        Ok(())
                    }
                } else {
                    Ok(())
                };
                let body_res = if define_res.is_ok() && define_val.is_ok() {
                    self.analyze_block(body)
                } else {
                    Ok(())
                };
                self.scope = *self.scope.parent.take().unwrap_or_default();
                define_res?;
                define_val?;
                body_res?;
                Ok(())
            }
            Stmt::Block { stmts, .. } => {
                let saved_borrows = self.mut_borrows.clone();
                let saved_immutable = self.immutable_ref_bindings.clone();
                let saved_lifetime_labels = self.active_lifetime_labels.clone();
                self.borrow_region_depth = self.borrow_region_depth.saturating_add(1);
                let mut child = Scope {
                    parent: Some(Box::new(std::mem::take(&mut self.scope))),
                    ..Default::default()
                };
                std::mem::swap(&mut self.scope, &mut child);
                for stmt in stmts {
                    if self.errors.len() >= MAX_COLLECTED_DIAGNOSTICS {
                        break;
                    }
                    if let Err(e) = self.analyze_stmt(stmt) {
                        self.push_diagnostic(e);
                    }
                }
                self.scope = *self.scope.parent.take().unwrap_or_default();
                self.mut_borrows = saved_borrows;
                self.immutable_ref_bindings = saved_immutable;
                self.active_lifetime_labels = saved_lifetime_labels;
                self.borrow_region_depth = self.borrow_region_depth.saturating_sub(1);
                Ok(())
            }
            Stmt::Seq { stmts, .. } => {
                for stmt in stmts {
                    if self.errors.len() >= MAX_COLLECTED_DIAGNOSTICS {
                        break;
                    }
                    if let Err(e) = self.analyze_stmt(stmt) {
                        self.push_diagnostic(e);
                    }
                }
                Ok(())
            }
            Stmt::Expr { expr, .. } | Stmt::Print { expr, .. } => {
                self.analyze_expr(expr)?;
                Ok(())
            }
            Stmt::Break { .. } | Stmt::Continue { .. } => Ok(()),
            Stmt::Try {
                span,
                body,
                catch_name,
                catch_type,
                catch_body,
                catch_pattern,
            } => {
                self.try_depth += 1;
                self.analyze_block(body)?;
                self.try_depth = self.try_depth.saturating_sub(1);
                let catch_ty = catch_type
                    .as_ref()
                    .map(|t| self.resolve_type_expr(t))
                    .unwrap_or(TypeId::String);
                // Catch binding is scoped to the catch block only, so multiple
                // `catch (e)` in the same function do not collide (S001).
                let mut catch_scope = Scope {
                    parent: Some(Box::new(std::mem::take(&mut self.scope))),
                    ..Default::default()
                };
                self.define_in_scope(
                    &mut catch_scope,
                    Symbol {
                        name: catch_name.clone(),
                        ty: catch_ty.clone(),
                        mutable: false,
                        access: AccessLevel::Internal,
                    },
                    *span,
                )?;
                // Persist for IDE hover after the catch scope is popped (locals
                // must beat host globals such as Math constant host `e`).
                self.track_binding(catch_name.clone(), catch_ty.clone(), span.start);
                // `catch E.bad(let n)` — payload names are in scope for the catch body.
                if let Some(Expr::VariantPattern {
                    variant, bindings, ..
                }) = catch_pattern
                {
                    for (i, (label, bind)) in bindings.iter().enumerate() {
                        if is_pattern_wildcard(bind) {
                            continue;
                        }
                        let ty = self.enum_variant_binding_type(&catch_ty, variant, label, i);
                        self.define_in_scope(
                            &mut catch_scope,
                            Symbol {
                                name: bind.clone(),
                                ty: ty.clone(),
                                mutable: false,
                                access: AccessLevel::Internal,
                            },
                            *span,
                        )?;
                        self.track_binding(bind.clone(), ty, span.start);
                    }
                }
                std::mem::swap(&mut self.scope, &mut catch_scope);
                self.analyze_block(catch_body)?;
                self.scope = *self.scope.parent.take().unwrap_or_default();
                Ok(())
            }
            Stmt::Switch {
                span,
                subject,
                cases,
                default,
                ..
            } => {
                let subject_ty = self.analyze_expr(subject)?;
                if let TypeId::Named(ref enum_name) = subject_ty {
                    if default.is_none() {
                        if let Some(all) = self.enum_cases.get(enum_name) {
                            let covered: HashSet<SmolStr> = cases
                                .iter()
                                .filter_map(|c| Self::switch_pattern_case_name(&c.pattern))
                                .collect();
                            let missing: Vec<_> = all
                                .iter()
                                .filter(|c| !covered.contains(*c))
                                .cloned()
                                .collect();
                            if !missing.is_empty() {
                                self.errors.push(self.error_at(
                                    format!(
                                        "Switch on enum '{enum_name}' is not exhaustive; missing case(s): {}",
                                        missing
                                            .iter()
                                            .map(|c| c.as_str())
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    ),
                                    expr_span(subject),
                                    "S007",
                                ));
                            }
                        }
                    }
                }
                let has_tuple_pattern = cases
                    .iter()
                    .any(|c| matches!(c.pattern, Expr::TuplePattern { .. }));
                if has_tuple_pattern
                    && !matches!(
                        subject_ty,
                        TypeId::Array(_)
                            | TypeId::Tuple { .. }
                            | TypeId::Unknown
                            | TypeId::InferenceVar
                    )
                {
                    self.errors.push(self.error_at(
                        "Tuple pattern requires an array/tuple subject",
                        expr_span(subject),
                        "S015",
                    ));
                }
                for case in cases {
                    let pattern = &case.pattern;
                    let body = &case.body;
                    let mut case_scope = Scope {
                        parent: Some(Box::new(std::mem::take(&mut self.scope))),
                        ..Default::default()
                    };
                    if let Expr::VariantPattern {
                        variant, bindings, ..
                    } = pattern
                    {
                        for (i, (label, bind)) in bindings.iter().enumerate() {
                            if is_pattern_wildcard(bind) {
                                continue;
                            }
                            let ty = self.enum_variant_binding_type(&subject_ty, variant, label, i);
                            self.define_in_scope(
                                &mut case_scope,
                                Symbol {
                                    name: bind.clone(),
                                    ty,
                                    mutable: false,
                                    access: AccessLevel::Internal,
                                },
                                *span,
                            )?;
                        }
                    }
                    if let Expr::TuplePattern { bindings, .. } = pattern {
                        for bind in bindings {
                            self.define_in_scope(
                                &mut case_scope,
                                Symbol {
                                    name: bind.clone(),
                                    ty: TypeId::InferenceVar,
                                    mutable: false,
                                    access: AccessLevel::Internal,
                                },
                                *span,
                            )?;
                        }
                    }
                    std::mem::swap(&mut self.scope, &mut case_scope);
                    if let Some(guard) = &case.guard {
                        let guard_ty = self.analyze_expr(guard)?;
                        if guard_ty != TypeId::Bool {
                            self.errors.push(self.error_at(
                                "Switch case 'where' guard must be a Bool expression",
                                expr_span(guard),
                                "S013",
                            ));
                        }
                    }
                    self.analyze_block(body)?;
                    self.scope = *self.scope.parent.take().unwrap_or_default();
                }
                if default.is_none() {
                    let all_have_where =
                        !cases.is_empty() && cases.iter().all(|c| c.guard.is_some());
                    let has_plain_literal = cases.iter().any(|c| {
                        c.guard.is_none()
                            && matches!(
                                c.pattern,
                                Expr::Literal {
                                    value: Literal::Integer { .. },
                                    ..
                                }
                            )
                    });
                    if all_have_where && !has_plain_literal {
                        self.errors.push(self.error_at(
                            "Switch with only 'where' guards requires a default case for exhaustiveness",
                            expr_span(subject),
                            "S013",
                        ));
                    }
                }
                if let Some(body) = default {
                    self.analyze_block(body)?;
                }
                Ok(())
            }
            Stmt::IfCase {
                span,
                pattern,
                subject,
                body,
                else_branch,
                ..
            } => {
                let subject_ty = self.analyze_expr(subject)?;
                if matches!(pattern, Expr::TuplePattern { .. })
                    && !matches!(
                        subject_ty,
                        TypeId::Array(_)
                            | TypeId::Tuple { .. }
                            | TypeId::Unknown
                            | TypeId::InferenceVar
                    )
                {
                    self.errors.push(self.error_at(
                        "Tuple pattern requires an array/tuple subject",
                        expr_span(subject),
                        "S015",
                    ));
                }
                // Bindings are visible in the success body only (same child-scope
                // pattern as for-in). The else branch stays in the parent.
                let mut child = Scope {
                    parent: Some(Box::new(std::mem::take(&mut self.scope))),
                    ..Default::default()
                };
                std::mem::swap(&mut self.scope, &mut child);
                let mut bind_err = Ok(());
                if let Expr::VariantPattern { bindings, .. } = pattern {
                    for (_label, bind) in bindings {
                        if is_pattern_wildcard(bind) {
                            continue;
                        }
                        if let Err(err) = self.define_symbol(
                            Symbol {
                                name: bind.clone(),
                                ty: TypeId::InferenceVar,
                                mutable: false,
                                access: AccessLevel::Internal,
                            },
                            *span,
                        ) {
                            bind_err = Err(err);
                            break;
                        }
                    }
                }
                if bind_err.is_ok() {
                    if let Expr::TuplePattern { bindings, .. } = pattern {
                        for bind in bindings {
                            if let Err(err) = self.define_symbol(
                                Symbol {
                                    name: bind.clone(),
                                    ty: TypeId::InferenceVar,
                                    mutable: false,
                                    access: AccessLevel::Internal,
                                },
                                *span,
                            ) {
                                bind_err = Err(err);
                                break;
                            }
                        }
                    }
                }
                let body_res = if bind_err.is_ok() {
                    self.analyze_block(body)
                } else {
                    Ok(())
                };
                self.scope = *self.scope.parent.take().unwrap_or_default();
                bind_err?;
                body_res?;
                if let Some(else_b) = else_branch {
                    self.analyze_block(else_b)?;
                }
                Ok(())
            }
            Stmt::IfLet {
                span,
                name,
                pattern,
                body,
                else_branch,
                ..
            } => {
                let bind_ty = self.infer_pattern_type(pattern)?;
                self.analyze_expr(pattern)?;
                // `if let` binding is scoped to the success body, so a later
                // `if let x` in the same function does not S001.
                let mut child = Scope {
                    parent: Some(Box::new(std::mem::take(&mut self.scope))),
                    ..Default::default()
                };
                std::mem::swap(&mut self.scope, &mut child);
                let define_res = self.define_symbol(
                    Symbol {
                        name: name.clone(),
                        ty: bind_ty,
                        mutable: false,
                        access: AccessLevel::Internal,
                    },
                    *span,
                );
                let body_res = if define_res.is_ok() {
                    self.analyze_block(body)
                } else {
                    Ok(())
                };
                self.scope = *self.scope.parent.take().unwrap_or_default();
                define_res?;
                body_res?;
                if let Some(else_b) = else_branch {
                    self.analyze_block(else_b)?;
                }
                Ok(())
            }
            Stmt::GuardLet {
                span,
                name,
                pattern,
                body,
                else_branch,
                ..
            } => {
                let bind_ty = self.infer_pattern_type(pattern)?;
                self.analyze_expr(pattern)?;
                // Else runs when the binding failed, so it must not see `name`.
                // The success continuation (body / following statements) does.
                self.analyze_block(else_branch)?;
                // U-18: `guard let` else must exit (S027; ≠ MainActor S020).
                if !block_definitely_exits(else_branch) {
                    return Err(self.error_at(
                        "`guard let` else must exit with `return` / `throw` / `break` / `continue`",
                        *span,
                        "S027",
                    ));
                }
                self.define_symbol(
                    Symbol {
                        name: name.clone(),
                        ty: bind_ty,
                        mutable: false,
                        access: AccessLevel::Internal,
                    },
                    *span,
                )?;
                self.analyze_block(body)?;
                Ok(())
            }
            Stmt::Throw { expr, span } => {
                // U-19: `throw` is only legal inside a `throws` function (≠ MainActor S020).
                if !self.current_function_is_throws {
                    return Err(self.error_at(
                        "`throw` is only legal inside a `throws` function",
                        *span,
                        "S028",
                    ));
                }
                let ty = self.analyze_expr(expr)?;
                // SA-2-02: thrown values must be String (MVP) or conform to `Error`.
                let ok = match &ty {
                    TypeId::String => true,
                    TypeId::Named(n) if matches!(n.as_str(), "String" | "Unknown" | "Any") => true,
                    TypeId::Named(n) => self.type_satisfies_protocol(n.as_str(), "Error"),
                    _ => false,
                };
                if !ok {
                    return Err(self.error_at(
                        format!(
                            "thrown type must be String or conform to Error (SA-2-02); got {ty:?}"
                        ),
                        *span,
                        "S002",
                    ));
                }
                Ok(())
            }
            Stmt::RepeatWhile {
                body, condition, ..
            } => {
                self.analyze_block(body)?;
                self.analyze_expr(condition)?;
                Ok(())
            }
            Stmt::MacroInvoke { args, .. } => {
                for arg in args {
                    self.analyze_expr(arg)?;
                }
                Ok(())
            }
        }
    }
}
