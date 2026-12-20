# M22 public book probes

New public minimal programs taken from language-book forms marked Implemented or MVP GA. They are not holdout cases, and they do not replace locked conformance or appendix C originals.

Each `*.sy` has a sibling `*.expected` with the exact stdout from the book sample.

| File | Chapter | Book form |
|------|---------|-----------|
| `ch13_array_subscript.sy` | 13 | Array subscript read and write |
| `ch13_custom_get.sy` | 13 | Custom get-only subscript |
| `ch13_keypath_array.sy` | 13 | KeyPath array subscript |
| `ch09_assoc_switch.sy` | 09 | Associated-value `switch` |
| `ch09_if_case.sy` | 09 | `if case` |
| `ch09_enum_method.sy` | 09 | Enum methods |
| `ch09_equatable.sy` | 09 | `@Equatable` enum comparison |
| `ch21_nested.sy` | 21 | `Outer.Inner` construction |
| `ch21_nested_deep.sy` | 21 | Multi-level nested type |
| `ch21_holder.sy` | 21 | Nested type held by another type |
| `ch07_labels.sy` | 07 | Named and external labels |
| `ch07_tuple_return.sy` | 07 | Tuple multiple return |
| `ch23_conform.sy` | 23 | Protocol conformance |
| `ch23_default.sy` | 23 | Protocol default implementation |
| `ch23_existential.sy` | 23 | `any` existential dispatch |
| `ch23_iterator.sy` | 23 | Custom `Iterator` `for-in` |
| `ch13_struct_get.sy` | 13 | Struct get-only subscript |
| `ch13_multi_get.sy` | 13 | Two-parameter get-only subscript |
| `ch13_label_get.sy` | 13 | Multi-label get-only subscript |
| `ch09_generic_enum.sy` | 09 | Generic enum construction and `switch` |
| `ch21_struct_nested.sy` | 21 | Nested `struct` construction |
| `ch21_enum_nested.sy` | 21 | Nested `enum` case |
| `ch21_outer_ref.sy` | 21 | Outer method constructs the nested type |
| `ch08_adder.sy` | 08 | Function returning a capturing closure |
| `ch24_compose.sy` | 24 | Generic function composition |
| `ch07_nested.sy` | 07 | Nested function call |

## Wave 0 baseline (release, before the public fixes)

Public gates on the prior release binary stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`.

New probes, same result on default, interpreter, and WASM:

| Probe | Result |
|-------|--------|
| `ch07_labels`, `ch07_tuple_return`, `ch09_assoc_switch`, `ch09_enum_method`, `ch09_if_case`, `ch13_array_subscript`, `ch21_nested`, `ch21_nested_deep`, `ch23_conform`, `ch23_default`, `ch23_iterator` | pass |
| `ch09_equatable` | silent wrong: printed `false` / `false`, expected `false` / `true` |
| `ch13_custom_get` | silent wrong: JIT `0` / `0`, interpreter printed the instance, WASM `nil` / `nil` |
| `ch13_keypath_array` | silent wrong: printed `nil`, expected `1` |
| `ch21_holder` | internal error `MIR090` |
| `ch23_existential` | rejected `S014` |

## After the public fixes (debug, then release remeasure)

All 16 probes matched their `.expected` files on default, interpreter, and WASM, on both the debug binary and the release binary. These probes are public book forms. They are not the independent holdout.

## After the uncovered-form fixes (release, three configs)

All 26 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. These probes are public book forms. They are not the independent holdout.

## Wave 0 baseline for the next book forms (prior release, three configs)

The earlier 16 probes still passed on the prior release binary. Conformance stayed 79/79 and appendix C stayed 105/105 on default, interpreter, and WASM, with `wrong_value=0`. `verify_corpus.sh` with `CORPUS_RELEASE=1` rebuilds `target/release/syx`, so the corpus leg of that reconfirm started after the working-tree fixes were compiled. Corpus is remeasured on the fixed release in the public-gate wave.

New probes on that prior release, same result on default, interpreter, and WASM unless noted:

| Probe | Result |
|-------|--------|
| `ch07_nested`, `ch08_adder`, `ch24_compose` | pass |
| `ch13_struct_get` | silent wrong: default `0`, interpreter printed the struct, WASM `nil`; expected `a` |
| `ch13_multi_get`, `ch13_label_get` | rejected `S004`: the subscript index was checked as a single `Int` |
| `ch09_generic_enum` | rejected `S002` `Self` |
| `ch21_struct_nested` | rejected `S002` `Outer_Inner` |
| `ch21_enum_nested` | internal error `MIR016` `Outer_Inner_init` |
| `ch21_outer_ref` | rejected `S002` `Inner` |

## Wave 0 baseline for remaining book forms (release, three configs)

Public gates on the prior release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check and MIR ratchet passed. The existing 26 probes still matched on all three configs.

Surveyed forms that already passed, so they were not added as single-form probes: dictionary and `Object` subscript, string and grapheme subscript, nested type annotation, nested `final class`, nested stored field, enum `case ... where`, one-level recursive `Tree`, a user two-parameter generic enum whose name is not the predeclared `Result`, extension computed get, extension protocol conformance, constrained `unique` / `toSet`, associated types, witness dispatch, `printAll`, `super.greet()`, `final class`, `Set`, and `typealias`. `enum Result` redefines the predeclared type; `Result.ok(4)` then follows the builtin label rule.

New probes, same result on default, interpreter, and WASM unless noted:

| Probe | Result |
|-------|--------|
| `ch07_combo`, `ch08_combo`, `ch13_combo` | pass |
| `ch21_enum_assoc` | internal error `MIR001` unknown variable `Outer` |
| `ch21_enum_method` | internal error `MIR016` unknown callee `Outer_Inner_value` |
| `ch23_any_arg` | rejected `S004`: `any Named` was not accepted where `Named` was expected |
| `ch23_class_multi` | rejected `S010`: class `C: A, B` did not satisfy `T: A` |
| `ch24_same_type` | rejected `P001`: `where T == U` was not parsed |

## After the remaining-form fixes (release, three configs)

All 34 probes matched their `.expected` files on default, interpreter, and WASM on the release binary, including the rebuild after the parser error-path cleanup. These probes are public book forms. They are not the independent holdout.
