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
