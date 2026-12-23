//! SYX MIR type-members / protocol-stub / convenience-init lowering.
//! Extracted in S2-I205 (zero semantics; crate-private).

use crate::extension_init_literal_fields;
use crate::flatten_blocks;
use crate::lower_function_with_params;
use crate::mir_lower_class_init::lower_class_init;
use crate::mir_lower_shells::{mir_op, mir_shell_fn};
use crate::mir_module_index::{FieldDefaultLit, ModuleIndex};
use crate::mir_types::{MirBlock, MirFunction, MirInstr, MirModule, MirOp};
use indexmap::IndexSet;
use smol_str::SmolStr;
use std::cell::Cell;
use std::rc::Rc;
use syx_ast::{Decl, Stmt, TypeExpr};
use syx_diagnostics::SyxResult;
use syx_stdlib::PLATFORM_INT;

/// Subclass `deinit` runs its body, then the nearest ancestor that declares one.
/// A subclass with no `deinit` still gets a shell that calls that ancestor.
pub(crate) fn chain_class_deinits(
    mir: &mut MirModule,
    module_idx: &ModuleIndex,
    declared: &IndexSet<SmolStr>,
) {
    let classes: Vec<SmolStr> = module_idx.class_types.keys().cloned().collect();
    for ty in classes {
        let Some(parent) = module_idx.nearest_declared_deinit_ancestor(&ty, declared) else {
            continue;
        };
        let deinit_name = SmolStr::new(format!("{ty}_deinit"));
        let parent_deinit = SmolStr::new(format!("{parent}_deinit"));
        if let Some(func) = mir.functions.iter_mut().find(|f| f.name == deinit_name) {
            insert_parent_deinit_call(func, &parent_deinit);
        } else {
            mir.functions.push(mir_shell_fn(
                deinit_name,
                1,
                1,
                vec![
                    mir_op(MirOp::LoadLocal(0)),
                    mir_op(MirOp::Call(parent_deinit)),
                    mir_op(MirOp::Pop),
                    mir_op(MirOp::Return),
                ],
            ));
        }
    }
}

fn insert_parent_deinit_call(func: &mut MirFunction, parent_deinit: &SmolStr) {
    let call = [
        mir_op(MirOp::LoadLocal(0)),
        mir_op(MirOp::Call(parent_deinit.clone())),
        mir_op(MirOp::Pop),
    ];
    for block in &mut func.blocks {
        let insert_at = block
            .instructions
            .iter()
            .rposition(|ins| matches!(ins.op, MirOp::Return))
            .unwrap_or(block.instructions.len());
        for (offset, ins) in call.iter().enumerate() {
            block.instructions.insert(insert_at + offset, ins.clone());
        }
    }
    func.instructions = flatten_blocks(&func.blocks);
}

/// `Type_deinit` on a nil Optional / failed unwrap must not run the user body.
pub(crate) fn guard_nil_class_deinits(mir: &mut MirModule) {
    for func in &mut mir.functions {
        if !func.name.as_str().ends_with("_deinit") {
            continue;
        }
        prepend_nil_deinit_return(func);
    }
}

fn prepend_nil_deinit_return(func: &mut MirFunction) {
    // Keep the original entry first in `blocks`. Interpreter / JIT execute the
    // flattened instruction stream from the front, so a new entry appended at
    // the end would still run the user `deinit` body on nil.
    let entry_id = func.entry;
    let max_id = func.blocks.iter().map(|b| b.id).max().unwrap_or(0);
    let nil_ret = max_id + 1;
    let Some(entry) = func.blocks.iter_mut().find(|b| b.id == entry_id) else {
        return;
    };
    let mut prefix = vec![
        mir_op(MirOp::LoadLocal(0)),
        crate::mir_nil::nil_instr(None),
        mir_op(MirOp::ValueNe),
        mir_op(MirOp::JumpIfFalse(nil_ret)),
    ];
    prefix.append(&mut entry.instructions);
    entry.instructions = prefix;
    if !entry.successors.contains(&nil_ret) {
        entry.successors.push(nil_ret);
    }
    func.blocks.push(MirBlock {
        id: nil_ret,
        instructions: vec![mir_op(MirOp::Return)],
        successors: Vec::new(),
    });
    func.instructions = flatten_blocks(&func.blocks);
}

pub(crate) fn merged_class_fields(module_idx: &ModuleIndex, type_name: &SmolStr) -> Vec<SmolStr> {
    let mut chain = Vec::new();
    let mut cur = Some(type_name.clone());
    while let Some(t) = cur {
        if let Some(fields) = module_idx.class_types.get(&t) {
            chain.push(fields.clone());
        }
        cur = module_idx.class_superclasses.get(&t).cloned();
    }
    chain.reverse();
    let mut out = Vec::new();
    for fields in chain {
        for field in fields {
            if !out.contains(&field) {
                out.push(field);
            }
        }
    }
    out
}

pub(crate) fn lower_type_members(
    mir: &mut MirModule,
    type_name: &SmolStr,
    members: &[Decl],
    is_actor: bool,
    conformances: &[SmolStr],
    module_idx: &ModuleIndex,
    imports: &IndexSet<SmolStr>,
    globals: &[SmolStr],
    closure_ids: Rc<Cell<u32>>,
    synthesize_init: bool,
) -> SyxResult<()> {
    let member_fields: Vec<SmolStr> = members
        .iter()
        .filter_map(syx_ast::var_global_stored_field_name)
        .collect();
    let mut merged_fields = merged_class_fields(module_idx, type_name);
    // Structs store fields in `dataclass_fields` / member VarGlobals, not `class_types`.
    if merged_fields.is_empty() {
        if let Some(dc) = module_idx.dataclass_fields.get(type_name) {
            merged_fields = dc.clone();
        } else {
            merged_fields = member_fields;
        }
    }
    let has_init = members.iter().any(|m| matches!(m, Decl::Init { .. }));
    let mut pending_inits: Vec<(&[syx_ast::Param], &[Stmt])> = Vec::new();
    for member in members {
        match member {
            Decl::Function {
                name,
                body,
                params,
                attrs,
                ..
            } => {
                let is_static = attrs.iter().any(|a| a.name.as_str() == "static");
                // R-47: `struct FilePath { func exists(); static func exists(path:) }`
                // must not share MIR name `FilePath_exists` — codegen keeps one body by
                // name, the instance wrapper recurses, and `FilePath.exists(path:)`
                // stack-overflows. Instance twin → `{Type}__{name}`.
                let has_static_twin = !is_static
                    && members.iter().any(|m| {
                        matches!(
                            m,
                            Decl::Function {
                                name: n,
                                attrs: a,
                                ..
                            } if n == name && a.iter().any(|attr| attr.name.as_str() == "static")
                        )
                    });
                // same-staticness overloads (e.g. SyxHost.task_detach 1-arg vs 2-arg)
                // must not share a MIR name — codegen fail-closes on conflicting fingerprints.
                // Arity-qualified form: `{Type}_{name}__a{N}` (or `{Type}__{name}__a{N}` for R-47).
                let overload_count = members
                    .iter()
                    .filter(|m| {
                        matches!(
                            m,
                            Decl::Function {
                                name: n,
                                attrs: a,
                                ..
                            } if n == name
                                && a.iter().any(|attr| attr.name.as_str() == "static") == is_static
                        )
                    })
                    .count();
                let mut all_params = if is_static {
                    Vec::new()
                } else {
                    // ADR-631: typed self on actors so `self.method()` → ActorCall (not ObjectGet).
                    // Keep untyped self for classes to preserve MutRefCell / deinit lowering.
                    // Object/Dictionary bags need typed self so `self[key]` → ObjectGet/ObjectSet.
                    let typed_self =
                        is_actor || matches!(type_name.as_str(), "Object" | "Dictionary");
                    vec![self_param_typed(typed_self.then_some(type_name))]
                };
                all_params.extend_from_slice(params);
                let arity = all_params.len();
                let method_name = uniquify_method_name_against_existing(
                    mir,
                    mangle_type_method_name(
                        type_name,
                        name,
                        has_static_twin,
                        overload_count > 1,
                        arity,
                    ),
                );
                let (func, closures) = lower_function_with_params(
                    &method_name,
                    &all_params,
                    body,
                    module_idx,
                    false,
                    imports,
                    globals,
                    &[],
                    &[],
                    Rc::clone(&closure_ids),
                )?;
                mir.functions.push(func);
                mir.functions.extend(closures);
            }
            Decl::OperatorFunc {
                op, body, params, ..
            } => {
                let method_name = SmolStr::new(format!("{type_name}_{op}"));
                let (func, closures) = lower_function_with_params(
                    &method_name,
                    params,
                    body,
                    module_idx,
                    false,
                    imports,
                    globals,
                    &[],
                    &[],
                    Rc::clone(&closure_ids),
                )?;
                mir.functions.push(func);
                mir.functions.extend(closures);
            }
            Decl::Init { params, body, .. } => {
                // S1-I7: extension `init() { self.init(x: 0, y: 0) }` → zero-arg shell
                // with literal fields (avoids recursive Call to same Point_init).
                if params.is_empty() {
                    if let Some(lit_fields) = extension_init_literal_fields(body) {
                        let init_name = SmolStr::new(format!("{type_name}_init"));
                        let shell = lower_extension_convenience_init_shell(type_name, &lit_fields);
                        if let Some(pos) = mir.functions.iter().position(|f| f.name == init_name) {
                            mir.functions[pos] = shell;
                        } else {
                            mir.functions.push(shell);
                        }
                        continue;
                    }
                }
                pending_inits.push((params, body));
            }
            Decl::Deinit { body, .. } => {
                let deinit_name = SmolStr::new(format!("{type_name}_deinit"));
                // ADR-631: only actors need typed self for method ActorCall; class deinit stays untyped.
                let all_params = vec![self_param_typed(is_actor.then_some(type_name))];
                let (func, closures) = lower_function_with_params(
                    &deinit_name,
                    &all_params,
                    body,
                    module_idx,
                    false,
                    imports,
                    globals,
                    &[],
                    &[],
                    Rc::clone(&closure_ids),
                )?;
                mir.functions.push(func);
                mir.functions.extend(closures);
            }
            _ => {}
        }
    }
    for (params, body) in pending_inits {
        lower_class_init(
            mir,
            type_name,
            &merged_fields,
            params,
            body,
            is_actor,
            conformances,
            module_idx,
            imports,
            globals,
            Rc::clone(&closure_ids),
        )?;
    }
    for member in members {
        if let Decl::Class {
            name: inner,
            members: nested,
            conformances,
            ..
        } = member
        {
            let qualified = SmolStr::new(format!("{type_name}_{inner}"));
            let nested_conformances = module_idx.merged_conformances(&qualified, conformances);
            lower_type_members(
                mir,
                &qualified,
                nested,
                is_actor,
                nested_conformances.as_slice(),
                module_idx,
                imports,
                globals,
                Rc::clone(&closure_ids),
                true,
            )?;
        } else if let Decl::Struct {
            name: inner,
            members: nested,
            conformances,
            ..
        } = member
        {
            let qualified = SmolStr::new(format!("{type_name}_{inner}"));
            let nested_conformances = module_idx.merged_conformances(&qualified, conformances);
            lower_type_members(
                mir,
                &qualified,
                nested,
                false,
                nested_conformances.as_slice(),
                module_idx,
                imports,
                globals,
                Rc::clone(&closure_ids),
                true,
            )?;
        } else if let Decl::Enum {
            name: inner, cases, ..
        } = member
        {
            let qualified = SmolStr::new(format!("{type_name}_{inner}"));
            let _ = (qualified, cases);
        } else if let Decl::FinalClass {
            name: inner,
            variants,
            ..
        } = member
        {
            let qualified = SmolStr::new(format!("{type_name}_{inner}"));
            let _ = (qualified, variants);
        }
    }
    // Extensions may appear before the type. Synthesizing `{Type}_init` here
    // with an empty conformance table would win the first-name lookup and drop
    // `__witness_P_*` from the later type init / dataclass shell.
    if synthesize_init && !has_init {
        let init_name = SmolStr::new(format!("{type_name}_init"));
        if !mir.functions.iter().any(|f| f.name == init_name) {
            if merged_fields.is_empty() {
                lower_class_init(
                    mir,
                    type_name,
                    &[],
                    &[],
                    &[],
                    is_actor,
                    conformances,
                    module_idx,
                    imports,
                    globals,
                    Rc::clone(&closure_ids),
                )?;
            } else {
                // Memberwise `{T}_init` params; call sites pad defaults. Shell merge
                // may replace this with `lower_dataclass_init_shell` (same arity).
                let params: Vec<syx_ast::Param> = merged_fields
                    .iter()
                    .map(|f| syx_ast::Param {
                        name: f.clone(),
                        external_label: syx_ast::ParamLabel::Same,
                        ty: module_idx
                            .class_field_types
                            .get(type_name)
                            .and_then(|fields| fields.get(f))
                            .map(|ty_name| TypeExpr::Named {
                                name: ty_name.clone(),
                                generics: vec![],
                            }),
                        default: None,
                        isolated: false,
                        sending: false,
                        attrs: vec![],
                    })
                    .collect();
                lower_class_init(
                    mir,
                    type_name,
                    &merged_fields,
                    &params,
                    &[],
                    is_actor,
                    conformances,
                    module_idx,
                    imports,
                    globals,
                    Rc::clone(&closure_ids),
                )?;
            }
        }
    }
    // S1-I6: inherit protocol default bodies as `{Type}_{method}` when the type omits them.
    emit_inherited_protocol_defaults(
        mir,
        type_name,
        members,
        is_actor,
        conformances,
        module_idx,
        imports,
        globals,
        Rc::clone(&closure_ids),
    )?;
    append_protocol_stub_functions(mir, &module_idx);
    Ok(())
}

pub(crate) fn emit_inherited_protocol_defaults(
    mir: &mut MirModule,
    type_name: &SmolStr,
    members: &[Decl],
    is_actor: bool,
    conformances: &[SmolStr],
    module_idx: &ModuleIndex,
    imports: &IndexSet<SmolStr>,
    globals: &[SmolStr],
    closure_ids: Rc<Cell<u32>>,
) -> SyxResult<()> {
    for protocol in conformances {
        let Some(methods) = module_idx.protocol_methods.get(protocol) else {
            continue;
        };
        for method in methods {
            let method_name = SmolStr::new(format!("{type_name}_{method}"));
            if mir.functions.iter().any(|f| f.name == method_name) {
                continue;
            }
            if members
                .iter()
                .any(|m| matches!(m, Decl::Function { name, .. } if name == method))
            {
                continue;
            }
            if let Some((params, body)) = module_idx
                .protocol_default_methods
                .get(&(protocol.clone(), method.clone()))
            {
                let typed_self = is_actor || matches!(type_name.as_str(), "Object" | "Dictionary");
                let mut all_params = vec![self_param_typed(typed_self.then_some(type_name))];
                all_params.extend_from_slice(params);
                let (func, closures) = lower_function_with_params(
                    &method_name,
                    &all_params,
                    body,
                    module_idx,
                    false,
                    imports,
                    globals,
                    &[],
                    &[],
                    Rc::clone(&closure_ids),
                )?;
                mir.functions.push(func);
                mir.functions.extend(closures);
                continue;
            }
            // Protocol `{ get }` satisfied by a stored field: synthesize
            // `{Type}___get_{field}` so existential witness CallIndirect works
            // (param / Array element paths). Local `any` often FieldGets by luck.
            if let Some(field) = method.as_str().strip_prefix("__get_") {
                let field = SmolStr::new(field);
                if module_idx.has_stored_field(type_name, &field) {
                    mir.functions.push(mir_shell_fn(
                        method_name,
                        1,
                        1,
                        vec![
                            mir_op(MirOp::LoadLocal(0)),
                            mir_op(MirOp::ConstStr(field.to_string())),
                            mir_op(MirOp::FieldGet),
                            mir_op(MirOp::Return),
                        ],
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn append_protocol_stub_functions(mir: &mut MirModule, module_idx: &ModuleIndex) {
    for (protocol, methods) in &module_idx.protocol_methods {
        for method in methods {
            let name = SmolStr::new(format!("{protocol}_{method}"));
            if mir.functions.iter().any(|f| f.name == name) {
                continue;
            }
            // Legitimate: protocol requirement with no default body returns nil.
            let stub = vec![
                crate::mir_nil::nil_instr(None),
                MirInstr {
                    dest: None,
                    op: MirOp::Return,
                    span: None,
                },
            ];
            mir.functions.push(MirFunction {
                name,
                param_count: 1,
                local_count: 1,
                entry: 0,
                blocks: vec![MirBlock {
                    id: 0,
                    instructions: stub.clone(),
                    successors: vec![],
                }],
                instructions: stub,
                local_names: vec![SmolStr::new("self")],
                local_types: vec![SmolStr::new("Unknown")],
                init_body_pc: 0,
                init_wrap_pc: 0,
                owner_module: None,
            });
        }
    }
}

#[allow(dead_code)] // convenience over self_param_typed; retained for type-member peel API
pub(crate) fn self_param() -> syx_ast::Param {
    self_param_typed(None)
}

pub(crate) fn self_param_typed(type_name: Option<&SmolStr>) -> syx_ast::Param {
    syx_ast::Param {
        name: SmolStr::new("self"),
        external_label: syx_ast::ParamLabel::Omitted,
        ty: type_name.map(|n| TypeExpr::Named {
            name: n.clone(),
            generics: vec![],
        }),
        default: None,
        isolated: false,
        sending: false,
        attrs: vec![],
    }
}

fn push_field_default_lit_instrs(
    ins: &mut Vec<MirInstr>,
    next_reg: &mut u32,
    lit: &FieldDefaultLit,
) {
    match lit {
        // S1-I7: Integer stays PLATFORM_INT ConstNumeric with dest: None.
        FieldDefaultLit::Int(value) => {
            ins.push(mir_op(MirOp::ConstNumeric {
                kind: PLATFORM_INT.to_byte(),
                bits: *value as u64,
            }));
        }
        FieldDefaultLit::Bool(b) => {
            ins.push(mir_op(MirOp::ConstBool(*b)));
        }
        FieldDefaultLit::Str(s) => {
            ins.push(mir_op(MirOp::ConstStr(s.clone())));
        }
        FieldDefaultLit::Num { kind, bits } => {
            let r = *next_reg;
            *next_reg = next_reg.saturating_add(1);
            ins.push(MirInstr {
                dest: Some(r),
                op: MirOp::ConstNumeric {
                    kind: *kind,
                    bits: *bits,
                },
                span: None,
            });
        }
        FieldDefaultLit::Array(elems) => {
            for el in elems {
                push_field_default_lit_instrs(ins, next_reg, el);
            }
            ins.push(mir_op(MirOp::ArrayBuild(elems.len() as u32)));
        }
        FieldDefaultLit::Dict(entries) => {
            for (key, val) in entries {
                push_field_default_lit_instrs(ins, next_reg, val);
                push_field_default_lit_instrs(ins, next_reg, key);
            }
            ins.push(mir_op(MirOp::DictBuild(entries.len() as u32)));
        }
    }
}

pub(crate) fn lower_extension_convenience_init_shell(
    type_name: &SmolStr,
    lit_fields: &[(SmolStr, FieldDefaultLit)],
) -> MirFunction {
    let mut ins = Vec::new();
    let mut next_reg = 0u32;
    for (field, lit) in lit_fields {
        push_field_default_lit_instrs(&mut ins, &mut next_reg, lit);
        ins.push(mir_op(MirOp::ConstStr(field.to_string())));
    }
    ins.push(mir_op(MirOp::ConstStr(type_name.to_string())));
    ins.push(mir_op(MirOp::ConstStr("__type".to_string())));
    ins.push(mir_op(MirOp::DictBuild((lit_fields.len() + 1) as u32)));
    ins.push(mir_op(MirOp::Return));
    // next_reg counts Num dest slots that need local storage.
    mir_shell_fn(SmolStr::new(format!("{type_name}_init")), 0, next_reg, ins)
}

/// predicted arity-qualified MIR names for overloaded type methods in `module`.
/// Used to pre-advertise callables so cross-module lowers resolve `__a{N}` before merge.
pub fn collect_arity_overload_mir_names(module: &syx_ast::Module) -> IndexSet<SmolStr> {
    let idx = ModuleIndex::from_module(module);
    let mut out = IndexSet::new();
    for (type_name, method) in &idx.arity_overload_methods {
        // Advertise a generous arity band; real lowers emit exact `__a{N}`.
        for arity in 0usize..=8 {
            out.insert(mangle_type_method_name(
                type_name, method, false, true, arity,
            ));
            out.insert(mangle_type_method_name(
                type_name, method, true, true, arity,
            ));
        }
    }
    out
}

/// R-47 / MIR symbol for a type method.
/// Overloads → `{stem}__a{arity}`; R-47 instance twin stem uses `{Type}__{name}`.
pub(crate) fn mangle_type_method_name(
    type_name: &SmolStr,
    name: &SmolStr,
    has_static_twin: bool,
    is_overload: bool,
    arity: usize,
) -> SmolStr {
    let stem = if has_static_twin {
        format!("{type_name}__{name}")
    } else {
        format!("{type_name}_{name}")
    };
    if is_overload {
        SmolStr::new(format!("{stem}__a{arity}"))
    } else {
        SmolStr::new(stem)
    }
}

/// prefer arity-qualified MIR name when advertised in `callable` or `is_overload`.
pub(crate) fn resolve_type_method_call_name(
    base: &SmolStr,
    name: &SmolStr,
    arity: usize,
    instance_twin: bool,
    is_overload: bool,
    callable: &IndexSet<SmolStr>,
) -> SmolStr {
    let stem = if instance_twin {
        format!("{base}__{name}")
    } else {
        format!("{base}_{name}")
    };
    let arity_name = SmolStr::new(format!("{stem}__a{arity}"));
    if is_overload || callable.contains(&arity_name) {
        arity_name
    } else {
        SmolStr::new(stem)
    }
}

/// Unique MIR name when same-arity type overloads share `__a{N}` ().
pub(crate) fn uniquify_method_name_against_existing(
    mir: &MirModule,
    method_name: SmolStr,
) -> SmolStr {
    if !mir.functions.iter().any(|f| f.name == method_name) {
        return method_name;
    }
    let mut seq = 1usize;
    loop {
        let candidate = SmolStr::new(format!("{method_name}__o{seq}"));
        if !mir.functions.iter().any(|f| f.name == candidate) {
            return candidate;
        }
        seq = seq.saturating_add(1);
    }
}
