//! J9/J13/J14: VM↔JIT live `Value` handle table + Object/Dict/Set/Iterator trampolines.

use std::collections::HashMap;
use std::sync::Mutex;

use syx_runtime_core::{platform_int_value, IteratorState, Value};

static JIT_VALUE_HEAP: Mutex<Vec<Value>> = Mutex::new(Vec::new());

/// Clear live handles (tests / cache invalidate).
pub fn clear_jit_value_heap() {
    if let Ok(mut h) = JIT_VALUE_HEAP.lock() {
        h.clear();
    }
}

/// Intern a VM `Value` into a tagged JIT handle (`VAL_TAG` for heap values).
pub fn intern_jit_value(v: Value) -> i32 {
    match &v {
        Value::I32(x) => return *x,
        Value::I64(x) if *x >= i64::from(i32::MIN) && *x <= i64::from(i32::MAX) => {
            return *x as i32;
        }
        Value::Bool(b) => return syx_cranelift_jit::bool_to_jit_i32(*b),
        Value::Nil => return syx_cranelift_jit::NIL_TAG,
        Value::Str(s) => {
            // Prefer ConstStr-compatible string table so ObjectGet keys match.
            return syx_cranelift_jit::intern_str_handle(s.clone());
        }
        _ => {}
    }
    let Ok(mut heap) = JIT_VALUE_HEAP.lock() else {
        return 0;
    };
    let idx = heap.len() as i32;
    // Cap growth: reuse is fine; demos are short-lived.
    if idx > 1_000_000 {
        return 0;
    }
    heap.push(v);
    idx | syx_cranelift_jit::VAL_TAG
}

/// J41: Array results that feed `ArrayGet` must use `ARR_TAG` (not `VAL_TAG`).
pub fn intern_array_as_arr_tag(v: &Value) -> i32 {
    let resolved = Value::resolve_heap_slot(v);
    match resolved {
        Value::Array(elems) => {
            let handles: Vec<i32> = elems.iter().cloned().map(intern_jit_value).collect();
            syx_cranelift_jit::intern_array_handle(handles)
        }
        other => intern_jit_value(other),
    }
}

/// Resolve a JIT i32 (VAL_TAG / STR / ARR / OBJ / plain) back to `Value`.
pub fn resolve_jit_value(h: i32) -> Value {
    if h == syx_cranelift_jit::NIL_TAG {
        return Value::Nil;
    }
    // J47: Bool thin-ABI tag (before VAL_TAG — bit 24 can appear in large Ints).
    if syx_cranelift_jit::is_bool_handle(h) {
        return Value::Bool(h & 1 != 0);
    }
    // VAL_TAG may collide with large Int bit patterns (e.g. time_now_ms). Only
    // treat as a live handle when the index is in-range; otherwise fall through.
    if h & syx_cranelift_jit::VAL_TAG != 0
        && h & (syx_cranelift_jit::str_arr_obj_itr_mask()
            | syx_cranelift_jit::NIL_TAG
            | syx_cranelift_jit::BOOL_TAG)
            == 0
    {
        let idx = (h & !syx_cranelift_jit::VAL_TAG) as u32 as usize;
        if let Ok(heap) = JIT_VALUE_HEAP.lock() {
            if let Some(v) = heap.get(idx) {
                return v.clone();
            }
        }
        // Not a live handle — plain Int that happens to have bit 26 set.
        return Value::I32(h);
    }
    if let Some(s) = syx_cranelift_jit::resolve_str_handle_pub(h) {
        return Value::Str(s);
    }
    match syx_cranelift_jit::materialize_native_result(h) {
        syx_cranelift_jit::NativeResult::Str(s) => Value::Str(s),
        syx_cranelift_jit::NativeResult::Array(elems) => {
            Value::Array(elems.into_iter().map(resolve_jit_value).collect())
        }
        syx_cranelift_jit::NativeResult::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, resolve_jit_value(v)))
                .collect(),
        ),
        syx_cranelift_jit::NativeResult::I32(v) => Value::I32(v),
    }
}

fn resolve_key(key: i32) -> Value {
    if let Some(s) = syx_cranelift_jit::resolve_str_handle_pub(key) {
        return Value::Str(s);
    }
    resolve_jit_value(key)
}

fn vm_heap_object_get(obj: i32, key: i32) -> i32 {
    let obj_v = resolve_jit_value(obj);
    let key_v = resolve_key(key);
    let field = obj_v.get_by_key(&key_v);
    intern_jit_value(field)
}

fn vm_heap_object_set(obj: i32, key: i32, val: i32) -> i32 {
    // Match VM ObjectSet: split a shared HeapSlot before the field / key write.
    let obj_v = Value::uniquify_for_write(resolve_jit_value(obj));
    let key_v = resolve_key(key);
    let val_v = resolve_jit_value(val);
    let key_mat = Value::materialize_receiver(key_v.clone());
    let string_key = match &key_mat {
        Value::Str(s) if !s.is_empty() => Some(s.clone()),
        Value::Character(c) if !c.is_empty() => Some(c.clone()),
        _ => None,
    };
    let updated = if let Some(k) = string_key {
        Value::mut_ref_cell_set_field(obj_v, &k, val_v)
    } else {
        let resolved = Value::materialize_receiver(obj_v.clone());
        match resolved {
            Value::Dict(mut map) => {
                syx_runtime_core::dict_insert(&mut map, key_v, val_v);
                Value::write_back_heap_slot(obj_v, Value::Dict(map))
            }
            Value::Object(mut map) => {
                syx_runtime_core::dict_insert(&mut map, key_v, val_v);
                Value::write_back_heap_slot(obj_v, Value::Object(map))
            }
            other => other,
        }
    };
    intern_jit_value(updated)
}

/// Flat layout from JIT emit (after reverse): `[v0,k0,v1,k1,…]` matching MIR push order.
/// J51: n ≤ 16 → up to 32 flat slots.
fn vm_heap_dict_build(
    n: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: i32,
    a12: i32,
    a13: i32,
    a14: i32,
    a15: i32,
    a16: i32,
    a17: i32,
    a18: i32,
    a19: i32,
    a20: i32,
    a21: i32,
    a22: i32,
    a23: i32,
    a24: i32,
    a25: i32,
    a26: i32,
    a27: i32,
    a28: i32,
    a29: i32,
    a30: i32,
    a31: i32,
) -> i32 {
    let flat = [
        a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19,
        a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31,
    ];
    let take = (n.clamp(0, 16) as usize) * 2;
    let mut map = HashMap::new();
    let mut i = 0;
    while i + 1 < take {
        let val = resolve_jit_value(flat[i]);
        let key = resolve_key(flat[i + 1]);
        syx_runtime_core::dict_insert(&mut map, key, val);
        i += 2;
    }
    // Match VM DictBuild: MutRefCell / ObjectRef promotion via `__type`.
    let type_name = map.get("__type").map(|v| {
        let resolved = Value::resolve_heap_slot(v);
        match resolved {
            Value::Str(s) => s,
            other => other.as_str(),
        }
    });
    if type_name.as_deref() == Some("MutRefCell") {
        return intern_jit_value(Value::mut_ref_cell_from_map(map));
    }
    if map.contains_key("__type") {
        let v = Value::object_ref_from_map(map, true);
        if syx_runtime_core::ManagedHeap::enabled() {
            return intern_jit_value(Value::alloc_heap_slot(
                v,
                syx_runtime_core::HeapSlotKind::Object,
            ));
        }
        return intern_jit_value(v);
    }
    let dict = Value::Dict(map);
    if Value::heap_v4_enabled() {
        intern_jit_value(Value::alloc_heap_slot(
            dict,
            syx_runtime_core::HeapSlotKind::Object,
        ))
    } else {
        intern_jit_value(dict)
    }
}

/// J14/J51: SetBuild(n≤16) via live Value handles (dedupe like VM).
fn vm_heap_set_build(
    n: i32,
    e0: i32,
    e1: i32,
    e2: i32,
    e3: i32,
    e4: i32,
    e5: i32,
    e6: i32,
    e7: i32,
    e8: i32,
    e9: i32,
    e10: i32,
    e11: i32,
    e12: i32,
    e13: i32,
    e14: i32,
    e15: i32,
) -> i32 {
    let flat = [
        e0, e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, e12, e13, e14, e15,
    ];
    let take = n.clamp(0, 16) as usize;
    let mut unique = Vec::new();
    for h in flat.iter().take(take) {
        let item = resolve_jit_value(*h);
        // Hashable structs compare through synthesized `{T}_==`, same as VM SetBuild.
        if !unique
            .iter()
            .any(|u| crate::hosts::values_equal_for_set(u, &item))
        {
            unique.push(item);
        }
    }
    let set = Value::Set(unique);
    if Value::heap_v4_enabled() {
        intern_jit_value(Value::alloc_heap_slot(
            set,
            syx_runtime_core::HeapSlotKind::Set,
        ))
    } else {
        intern_jit_value(set)
    }
}

/// J13: MakeIterator — same materialization as VM `Instruction::MakeIterator` (Static path).
fn vm_heap_make_iterator(h: i32) -> i32 {
    let top = resolve_jit_value(h);
    let witness_next = match top.mut_ref_cell_get_field("__witness_Iterator_next") {
        Value::I32(fn_idx) if fn_idx >= 0 => Some(fn_idx as u32),
        Value::I64(fn_idx) if fn_idx >= 0 => Some(fn_idx as u32),
        _ => None,
    };
    if let Some(next_fn) = witness_next {
        // J18: Witness next goes through CallIndirect trampoline in iterator_next.
        return intern_jit_value(Value::Iterator(Box::new(IteratorState::Witness {
            obj: Box::new(top),
            next_fn,
        })));
    }
    let resolved = Value::resolve_heap_slot(&top);
    let items = match &resolved {
        Value::Object(map) | Value::Dict(map) => {
            if let (Some(start), Some(end)) = (map.get("start"), map.get("end")) {
                let s = start.as_i64();
                let e = end.as_i64();
                let inclusive = map.get("inclusive").map(|v| v.as_bool()).unwrap_or(false);
                if inclusive {
                    if s <= e {
                        (s..=e).map(platform_int_value).collect()
                    } else {
                        Vec::new()
                    }
                } else if s < e {
                    (s..e).map(platform_int_value).collect()
                } else {
                    Vec::new()
                }
            } else {
                vec![top.clone()]
            }
        }
        Value::Array(a) => a.clone(),
        Value::Str(s) => crate::grapheme::graphemes_vec(s)
            .into_iter()
            .map(Value::Character)
            .collect(),
        other if other.as_i64() >= 0 => (0..other.as_i64()).map(platform_int_value).collect(),
        other => vec![other.clone()],
    };
    intern_jit_value(Value::Iterator(Box::new(IteratorState::Static {
        items,
        index: 0,
    })))
}

/// J13: IteratorNext → bool; writes [updated_iter, elem] slots for multi-value push.
fn vm_heap_iterator_next(h: i32) -> i32 {
    let iter = resolve_jit_value(h);
    match iter {
        Value::Iterator(state) => match *state {
            IteratorState::Static { items, index } => {
                if index < items.len() {
                    let val = items[index].clone();
                    let new_iter = Value::Iterator(Box::new(IteratorState::Static {
                        items,
                        index: index + 1,
                    }));
                    let ih = intern_jit_value(new_iter);
                    let eh = intern_jit_value(val);
                    syx_cranelift_jit::store_iter_next_slots(ih, eh);
                    1
                } else {
                    syx_cranelift_jit::store_iter_next_slots(0, 0);
                    0
                }
            }
            IteratorState::Witness { obj, next_fn } => {
                // J18: dispatch witness next via CallIndirect bridge (self only).
                let self_h = intern_jit_value((*obj).clone());
                let result_h = syx_cranelift_jit::dispatch_call_indirect(next_fn, &[self_h]);
                let result = resolve_jit_value(result_h);
                // Optional.none lowers to Value::Nil; NIL_TAG preserves it on the thin ABI.
                if matches!(result, Value::Nil) || result_h == syx_cranelift_jit::NIL_TAG {
                    syx_cranelift_jit::store_iter_next_slots(0, 0);
                    0
                } else {
                    // Keep mutated receiver: CallIndirect may replace MutRefCell identity.
                    let updated_obj = resolve_jit_value(self_h);
                    let new_iter = Value::Iterator(Box::new(IteratorState::Witness {
                        obj: Box::new(updated_obj),
                        next_fn,
                    }));
                    let ih = intern_jit_value(new_iter);
                    let eh = intern_jit_value(result);
                    syx_cranelift_jit::store_iter_next_slots(ih, eh);
                    1
                }
            }
        },
        _ => {
            syx_cranelift_jit::store_iter_next_slots(0, 0);
            0
        }
    }
}

fn vm_heap_array_get(arr: i32, idx: i32) -> i32 {
    let v = resolve_jit_value(arr);
    let resolved = Value::resolve_heap_slot(&v);
    match resolved {
        Value::Array(elems) => elems
            .get(idx as usize)
            .cloned()
            .map(intern_jit_value)
            .unwrap_or(0),
        _ => 0,
    }
}

fn vm_heap_array_set(arr: i32, idx: i32, val: i32) -> i32 {
    let v = resolve_jit_value(arr);
    let val_v = resolve_jit_value(val);
    let resolved = Value::resolve_heap_slot(&v);
    match resolved {
        Value::Array(mut elems) => {
            let i = idx as usize;
            if elems.len() <= i {
                elems.resize(i + 1, Value::Nil);
            }
            elems[i] = val_v;
            intern_jit_value(Value::Array(elems))
        }
        _ => arr,
    }
}

fn jit_print_observer(line: &str) {
    let _ = crate::program_ctx::with_active_vm(|vm| {
        vm.printed.push(line.to_string());
    });
}

/// Install Object/Dict/Set/Iterator VM trampolines into Cranelift.
pub fn ensure_jit_heap_bridge() {
    syx_cranelift_jit::register_jit_print_observer(jit_print_observer);
    // Always refresh so new trampoline fields (J13/J14/J41) replace older registrations.
    syx_cranelift_jit::register_heap_bridge(syx_cranelift_jit::HeapBridge {
        object_get: vm_heap_object_get,
        object_set: vm_heap_object_set,
        dict_build: vm_heap_dict_build,
        set_build: vm_heap_set_build,
        make_iterator: vm_heap_make_iterator,
        iterator_next: vm_heap_iterator_next,
        print_value: vm_heap_print_value,
        value_to_str: vm_heap_value_to_str,
        array_get: vm_heap_array_get,
        array_set: vm_heap_array_set,
        array_build: vm_heap_array_build,
    });
}

fn vm_heap_array_build(
    n: i32,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    a9: i32,
    a10: i32,
    a11: i32,
    a12: i32,
    a13: i32,
    a14: i32,
    a15: i32,
) -> i32 {
    let flat = [
        a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15,
    ];
    let take = n.clamp(0, 16) as usize;
    let items: Vec<Value> = flat
        .iter()
        .take(take)
        .copied()
        .map(resolve_jit_value)
        .collect();
    let array = Value::Array(items);
    if Value::heap_v4_enabled() {
        intern_jit_value(Value::alloc_heap_slot(
            array,
            syx_runtime_core::HeapSlotKind::Array,
        ))
    } else {
        intern_jit_value(array)
    }
}

fn vm_heap_print_value(h: i32) -> i32 {
    let v = resolve_jit_value(h);
    let text = syx_runtime_core::value_description(&v);
    syx_cranelift_jit::record_jit_print_line(&text);
    println!("{text}");
    h
}

fn vm_heap_value_to_str(h: i32) -> i32 {
    let v = resolve_jit_value(h);
    let text = syx_runtime_core::value_description(&v);
    syx_cranelift_jit::intern_str_handle(text)
}
