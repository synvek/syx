//! Ladder 46/47: collection HostFn registry (`__syx_array_*`, `__syx_set_*`, `__syx_dict_*`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionHostOp {
    Map,
    Filter,
    Reduce,
    Sorted,
    Reverse,
    Contains,
    Joined,
    Len,
    Count,
    ContainsKey,
    Keys,
    Insert,
    Values,
    /// M0-B03: Dictionary.remove
    Remove,
    /// Object/Dictionary string-key get/set (returns value / updated bag).
    Get,
    Set,
    /// Set.union / Set.intersection (value_equals).
    Union,
    Intersection,
    /// Array.popLast: remove and return the last element (Nil if empty).
    PopLast,
    /// Array.first: first element, or Nil if empty (does not mutate).
    First,
    /// Array.last: last element, or Nil if empty (does not mutate).
    Last,
    /// Array / Set / Dictionary `.isEmpty`.
    IsEmpty,
    /// Set.subtracting (value_equals). New set; receiver unchanged.
    Subtraction,
    /// Dictionary.mapValues: transform each value, keep keys.
    MapValues,
    /// Array.remove(at:): remove by index and return the element.
    RemoveAt,
    /// Dictionary.merge: new dictionary; `other` overwrites on key clash.
    Merge,
    /// Array.contains(where:): true if any element satisfies the predicate.
    ContainsWhere,
    /// Dictionary.forEach: `body(key, value)` per entry (same order as `keys()`).
    DictForEach,
    /// Set.forEach: `body(element)` per element (insertion order).
    SetForEach,
    /// Array.allSatisfy: true if every element satisfies the predicate (empty → true).
    AllSatisfy,
}

#[derive(Debug, Clone, Copy)]
pub struct CollectionHostEntry {
    pub name: &'static str,
    pub op: CollectionHostOp,
    pub return_surface: &'static str,
}

const fn ch(name: &'static str, op: CollectionHostOp, ret: &'static str) -> CollectionHostEntry {
    CollectionHostEntry {
        name,
        op,
        return_surface: ret,
    }
}

pub static COLLECTION_HOST_TABLE: &[CollectionHostEntry] = &[
    ch("__syx_array_map", CollectionHostOp::Map, "Array"),
    ch("__syx_array_filter", CollectionHostOp::Filter, "Array"),
    ch("__syx_array_reduce", CollectionHostOp::Reduce, "Unknown"),
    ch("__syx_array_sorted", CollectionHostOp::Sorted, "Array"),
    ch("__syx_array_reverse", CollectionHostOp::Reverse, "Array"),
    ch("__syx_array_contains", CollectionHostOp::Contains, "Bool"),
    ch("__syx_array_joined", CollectionHostOp::Joined, "String"),
    ch("__syx_array_len", CollectionHostOp::Len, "Int"),
    ch("__syx_set_count", CollectionHostOp::Count, "Int"),
    ch("__syx_set_contains", CollectionHostOp::Contains, "Bool"),
    ch("__syx_set_insert", CollectionHostOp::Insert, "Bool"),
    ch("__syx_set_remove", CollectionHostOp::Remove, "Bool"),
    ch("__syx_set_union", CollectionHostOp::Union, "Set"),
    ch(
        "__syx_set_intersection",
        CollectionHostOp::Intersection,
        "Set",
    ),
    ch("__syx_dict_count", CollectionHostOp::Count, "Int"),
    ch("__syx_dict_contains", CollectionHostOp::ContainsKey, "Bool"),
    ch("__syx_dict_keys", CollectionHostOp::Keys, "Array"),
    ch("__syx_dict_values", CollectionHostOp::Values, "Array"),
    ch("__syx_dict_remove", CollectionHostOp::Remove, "Bool"),
    ch("__syx_dict_get", CollectionHostOp::Get, "Object"),
    ch("__syx_dict_set", CollectionHostOp::Set, "Object"),
];

/// Append-only hosts after the plugin segment so bigint/result indices stay put.
/// Order is the CallHost index order (`pop_last`, `first`, then M14 residuals).
pub static TRAILING_COLLECTION_HOSTS: &[CollectionHostEntry] = &[
    ch(
        "__syx_array_pop_last",
        CollectionHostOp::PopLast,
        "Optional",
    ),
    ch("__syx_array_first", CollectionHostOp::First, "Optional"),
    ch("__syx_array_last", CollectionHostOp::Last, "Optional"),
    ch("__syx_array_is_empty", CollectionHostOp::IsEmpty, "Bool"),
    ch("__syx_set_is_empty", CollectionHostOp::IsEmpty, "Bool"),
    ch("__syx_dict_is_empty", CollectionHostOp::IsEmpty, "Bool"),
    ch(
        "__syx_set_subtracting",
        CollectionHostOp::Subtraction,
        "Set",
    ),
    ch(
        "__syx_dict_map_values",
        CollectionHostOp::MapValues,
        "Dictionary",
    ),
    ch(
        "__syx_array_remove_at",
        CollectionHostOp::RemoveAt,
        "Unknown",
    ),
    ch("__syx_dict_merge", CollectionHostOp::Merge, "Dictionary"),
    ch(
        "__syx_array_contains_where",
        CollectionHostOp::ContainsWhere,
        "Bool",
    ),
    ch("__syx_dict_for_each", CollectionHostOp::DictForEach, "Nil"),
    ch("__syx_set_for_each", CollectionHostOp::SetForEach, "Nil"),
    ch(
        "__syx_array_all_satisfy",
        CollectionHostOp::AllSatisfy,
        "Bool",
    ),
];

pub fn lookup_collection_host(name: &str) -> Option<&'static CollectionHostEntry> {
    if let Some(entry) = COLLECTION_HOST_TABLE.iter().find(|e| e.name == name) {
        return Some(entry);
    }
    TRAILING_COLLECTION_HOSTS.iter().find(|e| e.name == name)
}

pub fn collection_host_names() -> impl Iterator<Item = &'static str> {
    COLLECTION_HOST_TABLE.iter().map(|e| e.name)
}
