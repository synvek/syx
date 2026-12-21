use std::collections::HashMap;

use syx_stdlib::type_name_with_alias;

use crate::hasher::hash_value;
use crate::numeric::{display_numeric, value_kind};
use crate::{HeapSlotKind, Value};

/// Max length for `description` / `debugDescription` / `print` collection output.
pub const DESCRIPTION_MAX_LEN: usize = 2048;

pub const OBJECT_ID_KEY: &str = "__object_id";

pub fn truncate_description(s: String) -> String {
    if s.len() <= DESCRIPTION_MAX_LEN {
        return s;
    }
    let mut end = DESCRIPTION_MAX_LEN;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...", &s[..end])
}

fn format_separated_descriptions(
    parts: impl IntoIterator<Item = String>,
    open: &str,
    close: &str,
) -> String {
    let mut out = String::from(open);
    let mut first = true;
    for inner in parts {
        let sep = if first { "" } else { ", " };
        first = false;
        let addition = format!("{sep}{inner}");
        if out.len() + addition.len() + close.len() + 3 > DESCRIPTION_MAX_LEN {
            out.push_str(", ...");
            break;
        }
        out.push_str(&addition);
    }
    if !out.ends_with("...") {
        out.push_str(close);
    } else {
        out.push(']');
    }
    truncate_description(out)
}

static NEXT_OBJECT_ID: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

pub fn allocate_object_id() -> i64 {
    NEXT_OBJECT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

pub fn ensure_object_id(map: &mut HashMap<String, Value>) {
    if !map.contains_key(OBJECT_ID_KEY) {
        map.insert(OBJECT_ID_KEY.into(), Value::I64(allocate_object_id()));
    }
}

pub fn value_object_id(v: &Value) -> Option<i64> {
    match v {
        Value::Object(map) | Value::Dict(map) => map.get(OBJECT_ID_KEY).and_then(|id| match id {
            Value::I64(n) => Some(*n),
            Value::I32(n) => Some(*n as i64),
            _ => None,
        }),
        Value::Closure { .. } => Some(closure_id(v)),
        _ => None,
    }
}

fn closure_id(v: &Value) -> i64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{v:?}").hash(&mut h);
    h.finish() as i64
}

pub fn value_description(v: &Value) -> String {
    if let Value::HeapSlot { .. } = v {
        return value_description(&Value::resolve_heap_slot(v));
    }
    if let Some(inner) = Value::mut_ref_cell_inner(v) {
        return value_description(&inner);
    }
    if let Some(s) = display_numeric(v) {
        return truncate_description(s);
    }
    let out = match v {
        Value::Bool(b) => b.to_string(),
        Value::Str(s) => s.clone(),
        Value::Character(c) => c.clone(),
        Value::Nil => "nil".into(),
        Value::Array(items) => {
            format_separated_descriptions(items.iter().map(value_description), "[", "]")
        }
        Value::Set(items) => {
            format_separated_descriptions(items.iter().map(value_description), "[", "]")
        }
        Value::Dict(map) => {
            let mut pairs: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}: {}", k, value_description(v)))
                .collect();
            pairs.sort();
            format_separated_descriptions(pairs, "[", "]")
        }
        Value::Object(map) if is_object_identifier(map) => {
            format!("ObjectIdentifier({})", object_identifier_id(map))
        }
        Value::Object(map) if is_hasher(map) => "Hasher".into(),
        Value::Object(map)
            if map.get("__type").map(|t| t.as_str()).as_deref()
                == Some(crate::bigint::BIGINT_TYPE) =>
        {
            crate::bigint::bigint_description(v)
        }
        Value::Object(map) => object_fields_description(map),
        Value::ObjectRef { .. } => {
            if let Some(s) = object_ref_enum_description(v) {
                s
            } else if let Some(fields) = Value::object_ref_user_fields(v) {
                let mut pairs: Vec<String> = fields
                    .iter()
                    .map(|(k, val)| format!("{}: {}", k, value_description(val)))
                    .collect();
                pairs.sort();
                let type_name = v.object_ref_user_facing_type_name();
                if pairs.is_empty() {
                    type_name
                        .map(|n| format!("{n} {{}}"))
                        .unwrap_or_else(|| "{...}".into())
                } else if let Some(name) = type_name {
                    // `print(P(x: 1))` → `P(x: 1)` (not `{x: 1}`).
                    format!("{name}({})", pairs.join(", "))
                } else {
                    format_separated_descriptions(pairs, "{", "}")
                }
            } else {
                "{...}".into()
            }
        }
        Value::Closure { .. } => "<closure>".into(),
        Value::Iterator(_) => "<iterator>".into(),
        _ => "?".into(),
    };
    truncate_description(out)
}

fn enum_case_description(
    ty: &str,
    case: &str,
    map: &std::collections::HashMap<String, Value>,
) -> String {
    let payload: Vec<String> = map
        .iter()
        .filter(|(k, _)| {
            let k = k.as_str();
            // `rawValue` is a stored property, not a payload label in `E.case(...)`.
            k != "case" && k != "tag" && k != "rawValue" && !k.starts_with("__")
        })
        .map(|(k, v)| format!("{}: {}", k, value_description(v)))
        .collect();
    if payload.is_empty() {
        return format!("{ty}.{case}");
    }
    let mut payload = payload;
    payload.sort();
    format!("{ty}.{case}({})", payload.join(", "))
}

fn object_ref_enum_description(v: &Value) -> Option<String> {
    let Value::ObjectRef { inner, .. } = v else {
        return None;
    };
    let map = inner.0.lock().ok()?;
    let ty = map.get("__type").map(|t| t.as_str())?;
    let case = map.get("case").map(|c| c.as_str())?;
    Some(enum_case_description(&ty, &case, &map))
}

fn object_fields_description(map: &std::collections::HashMap<String, Value>) -> String {
    // R-36: enum case shells (`__type` + `case`) print as `E.bad`, not `{case, tag}` bag.
    if let (Some(ty), Some(case)) = (
        map.get("__type").map(|t| t.as_str()),
        map.get("case").map(|c| c.as_str()),
    ) {
        return enum_case_description(&ty, &case, map);
    }
    let mut pairs: Vec<String> = map
        .iter()
        .filter(|(k, _)| !k.starts_with("__"))
        .map(|(k, v)| format!("{}: {}", k, value_description(v)))
        .collect();
    pairs.sort();
    if pairs.is_empty() {
        if let Some(ty) = map.get("__type").map(|t| t.as_str()) {
            if ty != "MutRefCell" {
                return format!("{ty} {{}}");
            }
        }
        "{...}".into()
    } else if let Some(ty) = map.get("__type").map(|t| t.as_str()) {
        if ty != "MutRefCell" {
            format!("{ty}({})", pairs.join(", "))
        } else {
            format_separated_descriptions(pairs, "{", "}")
        }
    } else {
        format_separated_descriptions(pairs, "{", "}")
    }
}

pub fn value_debug_description(v: &Value) -> String {
    if let Value::HeapSlot { .. } = v {
        return value_debug_description(&Value::resolve_heap_slot(v));
    }
    if let Some(kind) = value_kind(v) {
        let name = type_name_with_alias(kind);
        return truncate_description(format!("{name}({})", value_description(v)));
    }
    let out = match v {
        Value::Bool(b) => format!("Bool({b})"),
        Value::Str(s) => format!("String(\"{s}\")"),
        Value::Character(c) => format!("Character(\"{c}\")"),
        Value::Nil => "Optional(nil)".into(),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(value_debug_description).collect();
            format!("Array([{}])", inner.join(", "))
        }
        Value::Set(items) => {
            let inner: Vec<String> = items.iter().map(value_debug_description).collect();
            format!("Set([{}])", inner.join(", "))
        }
        Value::Dict(map) => {
            let mut pairs: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("\"{k}\": {}", value_debug_description(v)))
                .collect();
            pairs.sort();
            format!("Dictionary([{}])", pairs.join(", "))
        }
        Value::Object(map) if is_object_identifier(map) => {
            format!("ObjectIdentifier({})", object_identifier_id(map))
        }
        Value::Object(map) if is_hasher(map) => "Hasher(...)".into(),
        Value::Object(map) => {
            if let Some(id) = map.get(OBJECT_ID_KEY) {
                format!("Object(id: {id:?}, ...)")
            } else if map.len() <= 16 {
                let mut pairs: Vec<String> = map
                    .iter()
                    .map(|(k, v)| format!("\"{k}\": {}", value_debug_description(v)))
                    .collect();
                pairs.sort();
                format!("Object([{}])", pairs.join(", "))
            } else {
                "Object(...)".into()
            }
        }
        Value::Closure { fn_index, .. } => format!("Closure(fn: {fn_index})"),
        Value::Iterator(_) => "<iterator>".into(),
        _ => format!("{:?}", value_description(v)),
    };
    truncate_description(out)
}

pub fn opaque_witness_name(v: &Value) -> Option<&str> {
    let map = match v {
        Value::Object(m) | Value::Dict(m) => m,
        _ => return None,
    };
    if !map.contains_key("__opaque_payload") {
        return None;
    }
    map.get("__opaque_witness").and_then(|w| match w {
        Value::Str(s) => Some(s.as_str()),
        _ => None,
    })
}

pub fn opaque_payload(v: &Value) -> Option<&Value> {
    let map = match v {
        Value::Object(m) | Value::Dict(m) => m,
        _ => return None,
    };
    map.get("__opaque_payload")
}

pub fn value_equals(a: &Value, b: &Value) -> bool {
    let a = match a {
        Value::HeapSlot { .. } => Value::resolve_heap_slot(a),
        other => other.clone(),
    };
    let b = match b {
        Value::HeapSlot { .. } => Value::resolve_heap_slot(b),
        other => other.clone(),
    };
    if let (Some(wa), Some(wb)) = (opaque_witness_name(&a), opaque_witness_name(&b)) {
        if wa != wb {
            return false;
        }
        if let (Some(pa), Some(pb)) = (opaque_payload(&a), opaque_payload(&b)) {
            return value_equals(pa, pb);
        }
        return false;
    }
    match (&a, &b) {
        (Value::Nil, Value::Nil) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Character(x), Value::Character(y)) => x == y,
        (Value::Character(x), Value::Str(y)) | (Value::Str(y), Value::Character(x)) => x == y,
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| value_equals(a, b))
        }
        (Value::Set(x), Value::Set(y)) => {
            x.len() == y.len() && x.iter().all(|v| y.iter().any(|u| value_equals(v, u)))
        }
        (Value::Dict(x), Value::Dict(y)) => dict_equals_maps(x, y),
        // Enum cases are ObjectRef bags (`__type` + `case` + `tag`) with a fresh
        // identity per construction. `@Equatable` `==` is structural.
        // Class instances keep identity (same ObjectRef Arc), including MutRefCell.
        (Value::ObjectRef { .. }, Value::ObjectRef { .. }) => {
            if let (Some(ma), Some(mb)) = (object_ref_map(&a), object_ref_map(&b)) {
                if object_ref_map_is_enum(&ma) && object_ref_map_is_enum(&mb) {
                    return dict_equals_maps(&ma, &mb);
                }
            }
            let ia = Value::class_instance_identity(&a);
            let ib = Value::class_instance_identity(&b);
            ia.is_some() && ia == ib
        }
        (Value::Simd { .. }, Value::Simd { .. }) => crate::simd::simd_equals(&a, &b),
        (Value::Object(x), Value::Object(y)) => {
            if is_object_identifier(x) && is_object_identifier(y) {
                return object_identifier_id(x) == object_identifier_id(y);
            }
            dict_equals(x, y)
        }
        _ => {
            if let (Some(ia), Some(ib)) = (
                Value::class_instance_identity(&a),
                Value::class_instance_identity(&b),
            ) {
                return ia == ib;
            }
            if value_kind(&a).is_some() && value_kind(&b).is_some() {
                return Value::numeric_eq(&a, &b);
            }
            false
        }
    }
}

/// Ladder 58: total order for numeric/compare Host ops.
pub fn value_compare(a: &Value, b: &Value) -> std::cmp::Ordering {
    // Materialize HeapSlot (string literals often land as HeapSlot::String) so
    // bare `Value::Str` from hosts (e.g. select miss index) compare correctly.
    let a = Value::resolve_heap_slot(a);
    let b = Value::resolve_heap_slot(b);
    match (&a, &b) {
        (Value::I32(x), Value::I32(y)) => x.cmp(y),
        (Value::I64(x), Value::I64(y)) => x.cmp(y),
        (Value::F32(x), Value::F32(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
        (Value::F64(x), Value::F64(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
        (Value::Str(x), Value::Str(y)) => x.cmp(y),
        (Value::Character(x), Value::Character(y)) => x.cmp(y),
        // Str vs Character (or as_str-compatible) after heap resolve.
        (Value::Str(_), _)
        | (_, Value::Str(_))
        | (Value::Character(_), _)
        | (_, Value::Character(_))
            if {
                let sa = a.as_str();
                let sb = b.as_str();
                !sa.is_empty()
                    || !sb.is_empty()
                    || matches!((&a, &b), (Value::Str(_), Value::Str(_)))
            } =>
        {
            a.as_str().cmp(&b.as_str())
        }
        _ if value_kind(&a).is_some() && value_kind(&b).is_some() => {
            if Value::numeric_eq(&a, &b) {
                std::cmp::Ordering::Equal
            } else {
                std::cmp::Ordering::Less
            }
        }
        _ => std::cmp::Ordering::Equal,
    }
}

/// Lexicographic order when both sides are text (`String` / `Character`, including
/// heap-slot strings). `None` leaves numeric compare in charge.
pub fn text_value_ordering(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    fn is_text(v: &Value) -> bool {
        match Value::resolve_heap_slot(v) {
            Value::Str(_) | Value::Character(_) => true,
            _ => matches!(
                v,
                Value::HeapSlot {
                    kind: HeapSlotKind::String,
                    ..
                }
            ),
        }
    }
    if is_text(a) && is_text(b) {
        Some(value_compare(a, b))
    } else {
        None
    }
}

/// Ladder 65: Comparable witness total order as signed Int (-1, 0, 1).
pub fn value_compare_int(a: &Value, b: &Value) -> i32 {
    match value_compare(a, b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

fn object_ref_map(v: &Value) -> Option<HashMap<String, Value>> {
    let Value::ObjectRef { inner, .. } = v else {
        return None;
    };
    inner.0.lock().ok().map(|map| map.clone())
}

fn object_ref_map_is_enum(map: &HashMap<String, Value>) -> bool {
    map.contains_key("__type") && map.contains_key("case") && map.contains_key("tag")
}

fn dict_equals(x: &HashMap<String, Value>, y: &HashMap<String, Value>) -> bool {
    dict_equals_maps(x, y)
}

pub(crate) fn dict_equals_maps(x: &HashMap<String, Value>, y: &HashMap<String, Value>) -> bool {
    x.iter()
        .filter(|(k, _)| *k != OBJECT_ID_KEY)
        .all(|(k, v)| y.get(k).is_some_and(|yv| value_equals(v, yv)))
        && y.iter()
            .filter(|(k, _)| *k != OBJECT_ID_KEY)
            .all(|(k, v)| x.get(k).is_some_and(|xv| value_equals(v, xv)))
}

fn string_heap_slot(v: &Value) -> Option<usize> {
    match v {
        Value::HeapSlot {
            idx,
            kind: HeapSlotKind::String,
        } => Some(*idx),
        _ => None,
    }
}

fn is_string_value(v: &Value) -> bool {
    match v {
        Value::Str(_) => true,
        Value::HeapSlot {
            kind: HeapSlotKind::String,
            ..
        } => true,
        _ => false,
    }
}

pub fn value_identical(a: &Value, b: &Value) -> bool {
    if let (Some(ia), Some(ib)) = (
        Value::class_instance_identity(a),
        Value::class_instance_identity(b),
    ) {
        return ia == ib;
    }
    // Book ch04 / ch30: separate String objects are not identical, even when
    // their contents match. Assignment copies the heap slot, so `let c = a`
    // stays identical. Content equality stays on `==`.
    if let (Some(ia), Some(ib)) = (string_heap_slot(a), string_heap_slot(b)) {
        return ia == ib;
    }
    // A heap string and a separately materialized string are different objects.
    if (string_heap_slot(a).is_some() && is_string_value(b))
        || (string_heap_slot(b).is_some() && is_string_value(a))
    {
        return false;
    }
    match (a, b) {
        (Value::Object(_), Value::Object(_)) | (Value::Dict(_), Value::Dict(_)) => {
            if let (Some(ix), Some(iy)) = (value_object_id(a), value_object_id(b)) {
                return ix == iy;
            }
            value_equals(a, b)
        }
        (Value::Closure { .. }, Value::Closure { .. }) => closure_id(a) == closure_id(b),
        _ => value_equals(a, b),
    }
}

pub fn make_object_identifier(v: &Value) -> Option<Value> {
    let id = value_object_id(v).unwrap_or_else(|| {
        if value_kind(v).is_some() || matches!(v, Value::Bool(_) | Value::Str(_) | Value::Nil) {
            hash_value(v) as i64
        } else {
            allocate_object_id()
        }
    });
    let mut map = HashMap::new();
    map.insert("__type".into(), Value::Str("ObjectIdentifier".into()));
    map.insert("id".into(), Value::I64(id));
    Some(Value::Object(map))
}

fn is_object_identifier(map: &HashMap<String, Value>) -> bool {
    map.get("__type").and_then(|v| match v {
        Value::Str(s) => Some(s.as_str()),
        _ => None,
    }) == Some("ObjectIdentifier")
}

fn object_identifier_id(map: &HashMap<String, Value>) -> i64 {
    map.get("id").map(|v| v.as_i64()).unwrap_or(0)
}

pub fn is_hasher(map: &std::collections::HashMap<String, Value>) -> bool {
    map.contains_key("__hasher")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;

    #[test]
    fn array_description_shows_elements() {
        let v = Value::Array(vec![Value::I32(1), Value::I32(2), Value::I32(3)]);
        assert_eq!(value_description(&v), "[1, 2, 3]");
    }

    #[test]
    fn array_description_truncates_long_output() {
        let items: Vec<Value> = (0..500).map(|n| Value::I32(n)).collect();
        let v = Value::Array(items);
        let s = value_description(&v);
        assert!(s.len() <= DESCRIPTION_MAX_LEN + 3);
        assert!(s.ends_with("..."));
    }

    fn enum_case(case: &str, tag: i64) -> Value {
        Value::object_ref_from_map(
            HashMap::from([
                ("__type".into(), Value::Str("Status".into())),
                ("case".into(), Value::Str(case.into())),
                ("tag".into(), Value::I64(tag)),
            ]),
            true,
        )
    }

    #[test]
    fn enum_object_ref_equality_is_structural() {
        assert!(value_equals(&enum_case("ok", 0), &enum_case("ok", 0)));
        assert!(!value_equals(&enum_case("ok", 0), &enum_case("err", 1)));
    }

    #[test]
    fn class_object_ref_equality_stays_identity() {
        let left = Value::object_ref_from_map(
            HashMap::from([
                ("__type".into(), Value::Str("Point".into())),
                ("x".into(), Value::I64(1)),
            ]),
            true,
        );
        let right = Value::object_ref_from_map(
            HashMap::from([
                ("__type".into(), Value::Str("Point".into())),
                ("x".into(), Value::I64(1)),
            ]),
            true,
        );
        assert!(!value_equals(&left, &right));
        assert!(value_equals(&left, &left));
    }
}
