//! SYX MIR lowering context (`LowerCtx`).
//! Extracted in S2-I171 (zero semantics; crate-private; used by lowering in lib.rs).

use crate::class_name_from_mangled;
use crate::lower_expr;
use crate::mir_module_index::ModuleIndex;
use crate::mir_types::{MirBlock, MirFunction, MirInstr, MirOp};
use indexmap::{IndexMap, IndexSet};
use smol_str::SmolStr;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use syx_ast::Expr;
use syx_diagnostics::{Span, SyxDiagnostic};

#[derive(Debug, Default, Clone)]
pub(crate) struct LowerCtx {
    pub(crate) func_name: SmolStr,
    pub(crate) blocks: Vec<MirBlock>,
    pub(crate) next_block: u32,
    pub(crate) next_reg: u32,
    pub(crate) locals: indexmap::IndexMap<SmolStr, u32>,
    /// `true` when the binding was introduced with `var` (mutable capture / R-35).
    pub(crate) local_mutable: indexmap::IndexMap<SmolStr, bool>,
    /// Snapshots of `locals` / `local_mutable` / `local_types` for nested blocks.
    pub(crate) scope_stack: Vec<(
        indexmap::IndexMap<SmolStr, u32>,
        indexmap::IndexMap<SmolStr, bool>,
        indexmap::IndexMap<SmolStr, SmolStr>,
    )>,
    /// Monotonic local slot allocator (survives scope pop so shadow slots stay live).
    pub(crate) next_local_slot: u32,
    pub(crate) globals: Vec<SmolStr>,
    pub(crate) imports: IndexSet<SmolStr>,
    pub(crate) module: ModuleIndex,
    /// Module-wide id source so `__mir_closure_N` / `__task_body_N` stay unique across
    /// functions (per-`LowerCtx` counters collide and codegen/MIR dedupe by name).
    pub(crate) closure_ids: Rc<Cell<u32>>,
    pub(crate) pending_closures: Vec<MirFunction>,
    pub(crate) in_async: bool,
    pub(crate) await_segment: u32,
    pub(crate) active_block: u32,
    pub(crate) local_types: indexmap::IndexMap<SmolStr, SmolStr>,
    /// Named tuple labels for locals (`r.sum` → index `0`).
    pub(crate) local_tuple_labels: indexmap::IndexMap<SmolStr, Vec<Option<SmolStr>>>,
    /// Tuple element type names for locals (`t.0` → `Int8`).
    pub(crate) local_tuple_elem_types: indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
    /// Typed closure parameter type names for locals (`f` → `[Int8]`).
    pub(crate) local_fn_param_types: indexmap::IndexMap<SmolStr, Vec<SmolStr>>,
    /// Destination collection type while lowering an array / set / dict literal.
    pub(crate) expected_collection_ty: Option<SmolStr>,
    /// Destination tuple element types while lowering a tuple literal.
    pub(crate) expected_tuple_elem_tys: Option<Vec<SmolStr>>,
    pub(crate) prefer_set_build: bool,
    /// Lowering soft-fail: `(optional diagnostic code, message, optional span)`.
    pub(crate) error: Option<(Option<&'static str>, String, Option<Span>)>,
    pub(crate) mut_ref_aliases: IndexMap<SmolStr, SmolStr>,
    pub(crate) mut_ref_params: HashSet<SmolStr>,
    /// Function parameters: caller still holds these; skip scope-exit deinit.
    pub(crate) param_names: HashSet<SmolStr>,
    /// Local skipped on this return (Ident return of a newly built object).
    pub(crate) skip_deinit_on_return: Option<SmolStr>,
    /// `if let` / `guard let` bindings that alias a still-live Optional / class owner.
    pub(crate) skip_deinit_alias: HashSet<SmolStr>,
    /// Unwrap binding → live source ident that still owns the instance.
    pub(crate) unwrap_alias_src: IndexMap<SmolStr, SmolStr>,
    /// Active source span stamped onto emitted instructions (DAP breakpoints).
    pub(crate) current_span: Option<(u32, u32)>,
    /// U-7: nested loop targets for `break` / `continue`
    /// (continue_block, break_block, label, slots live before the loop body scope).
    pub(crate) loop_stack: Vec<(u32, u32, Option<SmolStr>, HashSet<u32>)>,
}

impl LowerCtx {
    pub(crate) fn new(
        func_name: SmolStr,
        module: ModuleIndex,
        imports: IndexSet<SmolStr>,
        globals: Vec<SmolStr>,
        closure_ids: Rc<Cell<u32>>,
    ) -> Self {
        Self {
            func_name,
            blocks: Vec::new(),
            next_block: 0,
            next_reg: 0,
            locals: indexmap::IndexMap::new(),
            local_mutable: indexmap::IndexMap::new(),
            scope_stack: Vec::new(),
            next_local_slot: 0,
            globals,
            imports,
            module,
            closure_ids,
            pending_closures: Vec::new(),
            in_async: false,
            await_segment: 0,
            active_block: 0,
            local_types: indexmap::IndexMap::new(),
            local_tuple_labels: indexmap::IndexMap::new(),
            local_tuple_elem_types: indexmap::IndexMap::new(),
            local_fn_param_types: indexmap::IndexMap::new(),
            expected_collection_ty: None,
            expected_tuple_elem_tys: None,
            prefer_set_build: false,
            error: None,
            mut_ref_aliases: IndexMap::new(),
            mut_ref_params: HashSet::new(),
            param_names: HashSet::new(),
            skip_deinit_on_return: None,
            skip_deinit_alias: HashSet::new(),
            unwrap_alias_src: IndexMap::new(),
            current_span: None,
            loop_stack: Vec::new(),
        }
    }

    /// Loop jump targets plus the slot set that must stay live after `break` / `continue`.
    pub(crate) fn resolve_loop_exit(
        &self,
        label: Option<&SmolStr>,
    ) -> Option<(u32, u32, HashSet<u32>)> {
        match label {
            None => self
                .loop_stack
                .last()
                .map(|(c, b, _, keep)| (*c, *b, keep.clone())),
            Some(want) => self
                .loop_stack
                .iter()
                .rev()
                .find(|(_, _, lab, _)| lab.as_ref() == Some(want))
                .map(|(c, b, _, keep)| (*c, *b, keep.clone())),
        }
    }

    /// Enter a loop body scope so each iteration deinits its own class / actor locals.
    pub(crate) fn enter_loop_body(
        &mut self,
        continue_block: u32,
        break_block: u32,
        label: Option<SmolStr>,
    ) {
        self.push_scope();
        let keep: HashSet<u32> = self.locals.values().copied().collect();
        self.loop_stack
            .push((continue_block, break_block, label, keep));
    }

    pub(crate) fn leave_loop_body(&mut self) {
        self.pop_scope();
        self.loop_stack.pop();
    }

    fn error_span(&self) -> Option<Span> {
        self.current_span.map(|(start, len)| Span { start, len })
    }

    pub(crate) fn next_closure_id(&self) -> u32 {
        let id = self.closure_ids.get();
        self.closure_ids.set(id + 1);
        id
    }

    pub(crate) fn resolve_binding_name<'a>(&'a self, name: &'a SmolStr) -> &'a SmolStr {
        self.mut_ref_aliases.get(name).unwrap_or(name)
    }

    pub(crate) fn is_class_instance_binding(&self, name: &SmolStr) -> bool {
        if name == "self" {
            return true;
        }
        self.binding_type(name).is_some_and(|t| {
            let t = crate::mir_module_index::canonical_nominal_type(t.as_str(), &self.module);
            // Nested structs are registered in `class_types` for field lookup, but
            // they stay value types. Treating them as class instances skipped
            // assignment copy and wrote through a missing MutRefCell.
            (self.module.class_types.contains_key(&t) || self.module.actor_types.contains(&t))
                && !self.module.dataclass_names.contains(&t)
        })
    }

    pub(crate) fn uses_mut_ref_cell(&self, name: &SmolStr) -> bool {
        self.mut_ref_params.contains(name)
    }

    pub(crate) fn in_class_init(&self) -> bool {
        self.func_name.ends_with("_init")
    }

    pub(crate) fn enclosing_class(&self) -> Option<SmolStr> {
        class_name_from_mangled(self.func_name.as_str())
    }

    pub(crate) fn receiver_class_type(&self, obj_name: &SmolStr) -> Option<SmolStr> {
        if obj_name.as_str() == "self" {
            class_name_from_mangled(self.func_name.as_str())
        } else {
            // Locals first, then a top-level class / actor binding in `global_types`.
            // Omitted-`main` instance observers look up the receiver through this path.
            self.binding_type(obj_name)
        }
    }

    /// Unwrap `MutRefCell` only for explicit `inout`/mut-ref params. Class locals returned
    /// from inits stay as MutRefCell handles so `resolve_virtual_method` sees `__type`.
    pub(crate) fn should_unwrap_class_local(&self, name: &SmolStr) -> bool {
        if self.in_class_init() && name.as_str() == "self" {
            return false;
        }
        self.uses_mut_ref_cell(name)
    }

    pub(crate) fn member_assign_unwraps_object(&self, object: &Expr) -> bool {
        !(self.in_class_init()
            && matches!(object, Expr::Ident { name, .. } if name.as_str() == "self"))
    }

    /// After field write on an unwrapped class instance, write inner `ObjectRef` back into
    /// the local's `MutRefCell` wrapper (boot DI field `@Autowired` assigns).
    pub(crate) fn emit_mut_ref_cell_writeback_from_inner(
        &mut self,
        name: &SmolStr,
        inner_slot: u32,
        block: u32,
    ) {
        let resolved = self.resolve_binding_name(name).clone();
        let Some(&slot) = self.locals.get(&resolved) else {
            return;
        };
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(slot),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(inner_slot),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr("__syx_ref".into()),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ObjectSet,
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(slot),
                span: None,
            },
        );
    }

    #[allow(dead_code)] // residual MutRefCell writeback path (parked)
    pub(crate) fn emit_mut_ref_cell_writeback(&mut self, name: &SmolStr, block: u32) {
        let resolved = self.resolve_binding_name(name).clone();
        let Some(&slot) = self.locals.get(&resolved) else {
            return;
        };
        let temp = self.alloc_local(&SmolStr::new(format!("__syx_store_{slot}")));
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(temp),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(slot),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(temp),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr("__syx_ref".into()),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ObjectSet,
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(slot),
                span: None,
            },
        );
    }

    pub(crate) fn emit_unwrap_syx_ref(&mut self, block: u32) {
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr("__syx_ref".into()),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::FieldGet,
                span: None,
            },
        );
    }

    pub(crate) fn lower_load_binding_raw(&mut self, name: &SmolStr, block: u32) {
        let resolved = self.resolve_binding_name(name).clone();
        if let Some(&slot) = self.locals.get(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
        } else if self.lower_enclosing_field_load(None, name, block) {
            // Bare `pos.x += 2` loads the enclosing field onto the operand stack.
        } else if let Some(slot) = self.global_slot(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadGlobal(slot),
                    span: None,
                },
            );
        } else {
            self.set_error(format!("Unknown variable '{name}'"));
        }
    }

    pub(crate) fn lower_rhs_for_field_store(&mut self, value: &Expr, block: u32) {
        if let Expr::Ident { name, .. } = value {
            if self.locals.contains_key(name) || self.global_slot(name).is_some() {
                self.lower_load_binding_raw(name, block);
                self.emit_value_struct_copy_for_expr(value, block);
                return;
            }
        }
        lower_expr(value, self.fresh_reg(), self, block);
        self.emit_value_struct_copy_for_expr(value, block);
    }

    /// Copy a value struct that is already on the stack. Class / actor values stay shared.
    pub(crate) fn emit_value_struct_copy_for_expr(&mut self, expr: &Expr, block: u32) {
        let Some(ty) = crate::infer_object_type_name(expr, self)
            .or_else(|| crate::infer_expr_init_type(expr, self))
        else {
            return;
        };
        let base = crate::type_name_dispatch_base(&ty);
        let base = crate::mir_module_index::canonical_nominal_type(base.as_str(), &self.module);
        self.emit_dataclass_assign_copy_if_needed(&base, block);
    }

    /// Copy a value struct when wrapping `T` into `T?` / `Optional<T>`.
    /// A nil Optional must stay nil, so this does not copy an already-optional RHS.
    pub(crate) fn emit_optional_wrap_copy_if_needed(
        &mut self,
        dest_ty: &SmolStr,
        value: &Expr,
        block: u32,
    ) {
        let dest = dest_ty.as_str();
        let dest_optional = dest.ends_with('?') || dest.starts_with("Optional<");
        if !dest_optional {
            return;
        }
        if let Some(src_ty) = crate::infer_object_type_name(value, self)
            .or_else(|| crate::infer_expr_init_type(value, self))
        {
            let src = src_ty.as_str();
            if src.ends_with('?') || src.starts_with("Optional<") {
                return;
            }
        }
        let inner = crate::type_name_dispatch_base(dest_ty);
        self.emit_dataclass_assign_copy_if_needed(&inner, block);
    }

    pub(crate) fn lower_load_binding(&mut self, dest: u32, name: &SmolStr, block: u32) {
        let resolved = self.resolve_binding_name(name).clone();
        if self.should_unwrap_class_local(&resolved) {
            if let Some(&slot) = self.locals.get(&resolved) {
                self.emit(
                    block,
                    MirInstr {
                        dest: Some(dest),
                        op: MirOp::LoadLocal(slot),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr("__syx_ref".into()),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::FieldGet,
                        span: None,
                    },
                );
            }
            return;
        }
        if let Some(&slot) = self.locals.get(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
        } else if self.lower_enclosing_field_load(Some(dest), name, block) {
            // R-35 / S1-I2: prefer enclosing field over Core globals (`count`, …).
        } else if let Some(slot) = self.global_slot(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: Some(dest),
                    op: MirOp::LoadGlobal(slot),
                    span: None,
                },
            );
        } else {
            self.set_error(format!("Unknown variable '{name}'"));
        }
    }

    /// True when `name` is a stored field of the type owning this method.
    pub(crate) fn is_enclosing_stored_field(&self, name: &SmolStr) -> bool {
        let Some(type_name) = class_name_from_mangled(self.func_name.as_str()) else {
            return false;
        };
        self.module
            .dataclass_fields
            .get(&type_name)
            .is_some_and(|fs| fs.iter().any(|f| f == name))
            || self
                .module
                .class_types
                .get(&type_name)
                .is_some_and(|fs| fs.iter().any(|f| f == name))
    }

    /// `Counter_increment`: bare `value` → `self.value` ObjectGet.
    pub(crate) fn lower_enclosing_field_load(
        &mut self,
        dest: Option<u32>,
        name: &SmolStr,
        block: u32,
    ) -> bool {
        if !self.is_enclosing_stored_field(name) {
            return false;
        }
        let self_name = SmolStr::new("self");
        let Some(&self_slot) = self.locals.get(&self_name) else {
            return false;
        };
        let unwrap = self.uses_mut_ref_cell(&self_name) && !self.in_class_init();
        // Stack-style load: unwrap / ObjectGet consume the receiver from the stack.
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(self_slot),
                span: None,
            },
        );
        if unwrap {
            // Class methods receive MutRefCell; fields live on the inner dict.
            self.emit_unwrap_syx_ref(block);
        }
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::ConstStr(name.to_string()),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest,
                op: MirOp::FieldGet,
                span: None,
            },
        );
        true
    }

    /// Bare field store: stack has RHS; emit `self.field = rhs` + write back `self`.
    pub(crate) fn lower_enclosing_field_store(&mut self, name: &SmolStr, block: u32) -> bool {
        if !self.is_enclosing_stored_field(name) {
            return false;
        }
        let self_name = SmolStr::new("self");
        let Some(&self_slot) = self.locals.get(&self_name) else {
            return false;
        };
        let unwrap = self.uses_mut_ref_cell(&self_name) && !self.in_class_init();
        let temp = self.alloc_local(&SmolStr::new(format!("__syx_field_{name}")));
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(temp),
                span: None,
            },
        );
        if unwrap {
            let inner = self.alloc_local(&SmolStr::new(format!("__syx_inner_field_{name}")));
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            self.emit_unwrap_syx_ref(block);
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(temp),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(name.to_string()),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ObjectSet,
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(inner),
                    span: None,
                },
            );
            self.emit_mut_ref_cell_writeback_from_inner(&self_name, inner, block);
        } else {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(self_slot),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(temp),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ConstStr(name.to_string()),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::ObjectSet,
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(self_slot),
                    span: None,
                },
            );
        }
        true
    }

    /// R-31: before storing a dataclass/struct value, shallow-copy via `{T}_copy`
    /// so assignment does not alias the source `ObjectRef` / heap slot.
    pub(crate) fn emit_dataclass_assign_copy_if_needed(&mut self, type_name: &SmolStr, block: u32) {
        let type_name =
            crate::mir_module_index::canonical_nominal_type(type_name.as_str(), &self.module);
        if type_name.as_str().ends_with('?') || type_name.starts_with("Optional<") {
            return;
        }
        if self.module.enum_classes.contains(&type_name) {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Call(SmolStr::new(format!("{type_name}_copy"))),
                    span: None,
                },
            );
            return;
        }
        if !self.module.dataclass_names.contains(&type_name) {
            return;
        }
        // Nested structs are also listed in `class_types`. Dataclass membership wins:
        // they are value types and must copy. Actual classes / actors stay shared.
        if self.module.actor_types.contains(&type_name) {
            return;
        }
        if self.module.class_types.contains_key(&type_name)
            && !self.module.dataclass_names.contains(&type_name)
        {
            return;
        }
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::Call(SmolStr::new(format!("{type_name}_copy"))),
                span: None,
            },
        );
    }

    pub(crate) fn lower_store_binding(&mut self, name: &SmolStr, block: u32) {
        let resolved = self.resolve_binding_name(name).clone();
        if self.should_unwrap_class_local(&resolved) {
            if let Some(&slot) = self.locals.get(&resolved) {
                let temp = self.alloc_local(&SmolStr::new(format!("__syx_store_{slot}")));
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(temp),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(slot),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::LoadLocal(temp),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ConstStr("__syx_ref".into()),
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::ObjectSet,
                        span: None,
                    },
                );
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(slot),
                        span: None,
                    },
                );
            }
            return;
        }
        if self.is_class_instance_binding(&resolved) {
            if let Some(&slot) = self.locals.get(&resolved) {
                self.emit_binding_override_deinit(&resolved, slot, block);
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreLocal(slot),
                        span: None,
                    },
                );
                return;
            }
            // Top-level `var` / `let` live in global slots. Prelude value types such as
            // `Int` are registered in `class_types`, so a global fallback must still
            // `StoreGlobal` instead of dropping the write.
            if let Some(slot) = self.global_slot(&resolved) {
                self.emit_global_override_deinit(&resolved, slot, block);
                self.emit(
                    block,
                    MirInstr {
                        dest: None,
                        op: MirOp::StoreGlobal(slot),
                        span: None,
                    },
                );
            }
            return;
        }
        if let Some(ty) = self.binding_type(&resolved) {
            self.emit_dataclass_assign_copy_if_needed(&ty, block);
        }
        if let Some(&slot) = self.locals.get(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreLocal(slot),
                    span: None,
                },
            );
        } else if self.lower_enclosing_field_store(name, block) {
            // R-35 / S1-I2: prefer enclosing field over Core globals (`count`, …).
        } else if let Some(slot) = self.global_slot(&resolved) {
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::StoreGlobal(slot),
                    span: None,
                },
            );
        } else {
            self.set_error(format!("Unknown variable '{name}'"));
        }
    }

    /// call `Type_deinit` on the old local before overwrite.
    pub(crate) fn emit_binding_override_deinit(&mut self, name: &SmolStr, slot: u32, block: u32) {
        let Some(type_name) = self.local_types.get(name).cloned() else {
            return;
        };
        if !self.module.class_types.contains_key(&type_name)
            && !self.module.actor_types.contains(&type_name)
        {
            return;
        }
        let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
        if !self.module.has_deinit(&type_name) {
            return;
        }
        let temp = self.alloc_local(&SmolStr::new(format!("__p101_store_new_{name}")));
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(temp),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(slot),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::Call(deinit_name),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(temp),
                span: None,
            },
        );
    }

    /// Omitted-`main` `var` overwrite: drop the old global class / actor before `StoreGlobal`.
    pub(crate) fn emit_global_override_deinit(&mut self, name: &SmolStr, slot: u32, block: u32) {
        let Some(type_name) = self.module.global_types.get(name).cloned() else {
            return;
        };
        let type_name =
            crate::mir_module_index::canonical_nominal_type(type_name.as_str(), &self.module);
        if self.module.dataclass_names.contains(&type_name) {
            return;
        }
        if !self.module.class_types.contains_key(&type_name)
            && !self.module.actor_types.contains(&type_name)
        {
            return;
        }
        if !self.module.has_deinit(&type_name) {
            return;
        }
        let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
        let temp = self.alloc_local(&SmolStr::new(format!("__p101_store_new_{name}")));
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(temp),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadGlobal(slot),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::Call(deinit_name),
                span: None,
            },
        );
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(temp),
                span: None,
            },
        );
    }

    fn local_needs_deinit(&self, name: &SmolStr) -> Option<(SmolStr, u32)> {
        if self.skip_local_deinit(name) {
            return None;
        }
        let ty = self.local_types.get(name)?.clone();
        let ty = self.deinit_nominal_type(&ty)?;
        let slot = *self.locals.get(name)?;
        Some((ty, slot))
    }

    fn emit_deinits_excluding_slots(&mut self, keep: &HashSet<u32>, block: u32) {
        let locals: Vec<(SmolStr, u32)> = self
            .locals
            .iter()
            .rev()
            .filter_map(|(name, &slot)| {
                if keep.contains(&slot) {
                    return None;
                }
                self.local_needs_deinit(name).map(|(ty, slot)| (ty, slot))
            })
            .collect();
        for (type_name, slot) in locals {
            let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Call(deinit_name),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Pop,
                    span: None,
                },
            );
        }
    }

    /// `break` / `continue` leave every scope inside the target loop.
    pub(crate) fn emit_loop_exit_deinits(&mut self, keep: &HashSet<u32>, block: u32) {
        if self.block_hard_terminated(block) {
            return;
        }
        self.emit_deinits_excluding_slots(keep, block);
    }

    fn scope_exit_deinit_locals(&self) -> Vec<(SmolStr, SmolStr, u32)> {
        self.locals
            .iter()
            .filter_map(|(name, &slot)| {
                if self.skip_local_deinit(name) {
                    return None;
                }
                let ty = self.local_types.get(name)?.clone();
                let ty = self.deinit_nominal_type(&ty)?;
                Some((name.clone(), ty, slot))
            })
            .collect()
    }

    pub(crate) fn emit_scope_exit_deinits(&mut self, block: u32) {
        let locals = self.scope_exit_deinit_locals();
        for (_name, type_name, slot) in locals {
            let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadLocal(slot),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Call(deinit_name),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Pop,
                    span: None,
                },
            );
        }
    }

    /// Keep TOS (return value or throw payload) while function-local class / actor
    /// `deinit` runs. `Call` + `Pop` on that path must not consume the live value.
    /// Skip the stash when no local needs `deinit`, so a void `return expr`
    /// (for example a closure whose body is `total += x`) keeps an empty stack.
    pub(crate) fn emit_leave_function_deinits(&mut self, block: u32) {
        if self.block_hard_terminated(block) {
            return;
        }
        if self.scope_exit_deinit_locals().is_empty() {
            return;
        }
        let temp = self.alloc_local(&SmolStr::new("__syx_leave_keep"));
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::StoreLocal(temp),
                span: None,
            },
        );
        self.emit_scope_exit_deinits(block);
        self.emit(
            block,
            MirInstr {
                dest: None,
                op: MirOp::LoadLocal(temp),
                span: None,
            },
        );
    }

    /// Script-end `deinit` for top-level class / actor bindings that declare one.
    /// Locals of `main` already run above; globals live until `main` returns.
    pub(crate) fn emit_script_end_global_deinits(&mut self, block: u32) {
        let globals: Vec<(u32, SmolStr)> = self
            .globals
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(slot, name)| {
                let ty = self.module.global_types.get(name)?.clone();
                let ty = self.deinit_nominal_type(&ty)?;
                Some((slot as u32, ty))
            })
            .collect();
        for (slot, type_name) in globals {
            let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::LoadGlobal(slot),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Call(deinit_name),
                    span: None,
                },
            );
            self.emit(
                block,
                MirInstr {
                    dest: None,
                    op: MirOp::Pop,
                    span: None,
                },
            );
        }
    }

    pub(crate) fn lower_mut_ref_cell(&mut self, dest: u32, target: &SmolStr, block: u32) {
        self.lower_load_binding(dest, target, block);
    }

    pub(crate) fn global_slot(&self, name: &SmolStr) -> Option<u32> {
        self.globals
            .iter()
            .position(|g| g == name)
            .map(|i| i as u32)
    }

    /// Function local first, then a top-level `let` / `var` recorded in `global_types`.
    pub(crate) fn binding_type(&self, name: &SmolStr) -> Option<SmolStr> {
        let resolved = self.resolve_binding_name(name);
        self.local_types
            .get(resolved)
            .cloned()
            .or_else(|| self.module.global_types.get(resolved).cloned())
    }

    pub(crate) fn set_error(&mut self, message: impl Into<String>) {
        self.set_error_with_code(None, message);
    }

    pub(crate) fn set_error_with_code(
        &mut self,
        code: Option<&'static str>,
        message: impl Into<String>,
    ) {
        if self.error.is_none() {
            self.error = Some((code, message.into(), self.error_span()));
        }
    }

    pub(crate) fn take_error_diagnostic(&mut self) -> Option<SyxDiagnostic> {
        let (code, message, span) = self.error.take()?;
        let span = span.unwrap_or(Span::DUMMY);
        // R-36: attach SourceFile when available so Display has file:line:col.
        Some(crate::mir_diag::mir_error_at(
            message,
            self.module.source.as_ref(),
            span,
            code.unwrap_or("MIR001"),
        ))
    }

    pub(crate) fn fresh_block(&mut self) -> u32 {
        let id = self.next_block;
        self.next_block += 1;
        self.blocks.push(MirBlock {
            id,
            instructions: Vec::new(),
            successors: Vec::new(),
        });
        id
    }

    #[allow(dead_code)] // residual helper for MutRefCell / block queries
    pub(crate) fn current_block(&mut self) -> u32 {
        if self.blocks.is_empty() {
            self.fresh_block()
        } else {
            self.blocks.last().unwrap().id
        }
    }

    pub(crate) fn emit(&mut self, block_id: u32, mut instr: MirInstr) {
        // G10: drop dead ops after Return/Jump/Throw so post-branch Jumps
        // are not appended onto an already-terminated block.
        if self.block_hard_terminated(block_id) {
            return;
        }
        if instr.span.is_none() {
            instr.span = self.current_span;
        }
        if let Some(block) = self.blocks.iter_mut().find(|b| b.id == block_id) {
            block.instructions.push(instr);
        }
    }

    pub(crate) fn link(&mut self, from: u32, to: u32) {
        // Return/Throw already leave the function; a post-body Jump to merge was
        // dropped (G10), so do not record a successor without a matching edge.
        if self.blocks.iter().any(|b| {
            b.id == from
                && b.instructions.last().is_some_and(|ins| {
                    matches!(ins.op, MirOp::Return | MirOp::ReturnErr | MirOp::Throw)
                })
        }) {
            return;
        }
        if let Some(block) = self.blocks.iter_mut().find(|b| b.id == from) {
            if !block.successors.contains(&to) {
                block.successors.push(to);
            }
        }
    }

    pub(crate) fn push_scope(&mut self) {
        self.scope_stack.push((
            self.locals.clone(),
            self.local_mutable.clone(),
            self.local_types.clone(),
        ));
    }

    pub(crate) fn pop_scope(&mut self) {
        if let Some((locals, local_mutable, local_types)) = self.scope_stack.pop() {
            let block = self.active_block;
            if !self.block_hard_terminated(block) {
                let keep: HashSet<u32> = locals.values().copied().collect();
                self.emit_deinits_excluding_slots(&keep, block);
            }
            self.locals = locals;
            self.local_mutable = local_mutable;
            self.local_types = local_types;
            self.skip_deinit_alias
                .retain(|name| self.locals.contains_key(name));
            self.unwrap_alias_src
                .retain(|name, _| self.locals.contains_key(name));
        }
    }

    fn peel_optional_type(ty: &str) -> &str {
        if let Some(inner) = ty
            .strip_prefix("Optional<")
            .and_then(|rest| rest.strip_suffix('>'))
        {
            inner
        } else {
            ty.strip_suffix('?').unwrap_or(ty)
        }
    }

    fn deinit_nominal_type(&self, ty: &SmolStr) -> Option<SmolStr> {
        let peeled = Self::peel_optional_type(ty.as_str());
        let ty = crate::mir_module_index::canonical_nominal_type(peeled, &self.module);
        if self.module.dataclass_names.contains(&ty) {
            return None;
        }
        if (self.module.class_types.contains_key(&ty) || self.module.actor_types.contains(&ty))
            && self.module.has_deinit(&ty)
        {
            Some(ty)
        } else {
            None
        }
    }

    fn skip_local_deinit(&self, name: &SmolStr) -> bool {
        if self.param_names.contains(name) {
            return true;
        }
        if self.skip_deinit_alias.contains(name) {
            return true;
        }
        if self.skip_deinit_on_return.as_ref() == Some(name) {
            return true;
        }
        if let Some(ret) = &self.skip_deinit_on_return {
            if self.unwrap_alias_src.get(ret) == Some(name) {
                return true;
            }
        }
        false
    }

    /// Live ident source for `if let` / `guard let`: the Optional / class binding
    /// still owns the instance after unwrap.
    pub(crate) fn live_unwrap_source(&self, pattern: &Expr) -> Option<SmolStr> {
        let Expr::Ident { name, .. } = pattern else {
            return None;
        };
        if self.locals.contains_key(name) || self.module.global_types.contains_key(name) {
            Some(name.clone())
        } else {
            None
        }
    }

    pub(crate) fn mark_unwrap_alias(&mut self, binding: &SmolStr, source: &SmolStr) {
        self.skip_deinit_alias.insert(binding.clone());
        self.unwrap_alias_src
            .insert(binding.clone(), source.clone());
    }

    pub(crate) fn alloc_local(&mut self, name: &SmolStr) -> u32 {
        // Nested scopes: always allocate a fresh slot so `let outer` inside a block
        // does not overwrite the outer binding; `pop_scope` restores the name map.
        if self.scope_stack.is_empty() {
            if let Some(&slot) = self.locals.get(name) {
                return slot;
            }
        }
        let slot = self.next_local_slot;
        self.next_local_slot += 1;
        self.locals.insert(name.clone(), slot);
        slot
    }

    pub(crate) fn fresh_reg(&mut self) -> u32 {
        let r = self.next_reg;
        self.next_reg += 1;
        r
    }

    /// G10 drops ops after Return/Throw, but `try` still needs `EndTry` on that path.
    /// Insert the closer immediately before the hard terminator.
    pub(crate) fn emit_before_hard_terminator(&mut self, block_id: u32, instr: MirInstr) {
        let Some(block) = self.blocks.iter_mut().find(|b| b.id == block_id) else {
            return;
        };
        let insert_at = block
            .instructions
            .iter()
            .rposition(|ins| {
                matches!(
                    ins.op,
                    MirOp::Return | MirOp::ReturnErr | MirOp::Jump(_) | MirOp::Throw
                )
            })
            .unwrap_or(block.instructions.len());
        block.instructions.insert(insert_at, instr);
    }

    /// True when the block already ends in Return/Jump/Throw (no fallthrough).
    /// After `??` / `!` / `&&` split the CFG, later ops belong on the join block.
    pub(crate) fn continuation_block(&self, block: u32) -> u32 {
        if self.block_hard_terminated(block) {
            self.active_block
        } else {
            block
        }
    }

    pub(crate) fn block_hard_terminated(&self, block_id: u32) -> bool {
        self.blocks
            .iter()
            .find(|b| b.id == block_id)
            .and_then(|b| b.instructions.last())
            .is_some_and(|ins| {
                matches!(
                    ins.op,
                    MirOp::Return | MirOp::ReturnErr | MirOp::Jump(_) | MirOp::Throw
                )
            })
    }
}
