# M22 public book probes

New public minimal programs taken from language-book forms marked Implemented or MVP GA. They are not holdout cases, and they do not replace locked conformance or appendix C originals.

Each `*.sy` has a sibling `*.expected` with the stdout the language produces for that book sample. Where a book comment disagrees with the language, the expected file follows the language.

| File | Chapter | Book form |
|------|---------|-----------|
| `ch07_default_omit.sy` | 07 | Default parameter omission |
| `ch08_capture_print.sy` | 08 | Closure capture into `print` / interpolation |
| `ch25_some_area.sy` | 25 | `some P` method call (`.area()`) |
| `ch05_sort_by.sy` | 05 | `Array.sortBy` with a Bool comparator |
| `ch04_char_is_ascii.sy` | 04 | `Character.isASCII()` |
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
| `ch04_char_omit.sy` | 04 | Character subscript, omitted `main` |
| `ch05_array_omit.sy` | 05 | Array subscript write, omitted `main` |
| `ch05_set_omit.sy` | 05 | `Set` count and `contains`, omitted `main` |
| `ch05_object_cast_omit.sy` | 05 | `Object` subscript and `as?`, omitted `main` |
| `ch05_remove_at.sy` | 05 | `Array.remove(at:)` |
| `ch07_async_two.sy` | 07 | Async function returning a tuple |
| `ch08_task.sy` | 08 | `Task` and `Task.detached` |
| `ch10_actor_omit.sy` | 10 | Actor method and `await`, omitted `main` |
| `ch14_override_omit.sy` | 14 | Overridden computed property, omitted `main` |
| `ch14_shape.sy` | 14 | Class inheritance and overridden `area` |
| `ch16_deinit_override.sy` | 16 | Subclass `deinit` then superclass `deinit` |
| `ch20_result_ok.sy` | 20 | Predeclared `Result.ok` switch |
| `ch22_where_user.sy` | 22 | Extension `where` and multi-argument `print` |
| `ch24_zipmap.sy` | 24 | Generic `zipMap` with a two-argument closure |
| `ch04_string_methods.sy` | 04 | String method fence, including `substring`, `count`, and `isEmpty` |
| `ch04_identical.sy` | 04 | String `==`, `<`, and `===` |
| `ch04_unicode.sy` | 04 | `\u{1F600}` and `\u{200C}` |
| `ch22_string_ext.sy` | 22 | `extension String` method `swaCount` |
| `ch15_self_init.sy` | 15 | Designated `init` delegates with `self.init` |
| `ch03_int8_shl.sy` | 03 | `Int8` left shift wraps to `-128` |
| `ch03_i8_widen.sy` | 03 | Function-local `Int8` plus unsuffixed `Int` widens to platform `Int` |
| `ch03_i16_widen.sy` | 03 | Function-local `Int16` plus unsuffixed `Int` widens to platform `Int` |
| `ch03_fn_widen.sy` | 03 | Ordinary function local and closure capture widen `Int8` plus `Int` |
| `ch03_gi8_ca.sy` | 03 | Omitted-`main` `Int8` compound assignment wraps |
| `ch03_gu8_ca.sy` | 03 | Omitted-`main` `UInt8` compound assignment wraps |
| `ch03_gi16_ca.sy` | 03 | Omitted-`main` `Int16` compound assignment wraps |
| `ch03_gi8_shl.sy` | 03 | Omitted-`main` `Int8` `<<=` wraps to `-128` |
| `ch03_gi8_suf.sy` | 03 | Omitted-`main` `Int8` `+=` suffixed `Int8` wraps |
| `ch20_int_from_string.sy` | 20 | `Int.fromString("42")` parses to `Int?` |
| `ch02_optional_member.sy` | 02 | `String?` `?.count` / `!.count` / `??` (language stdout; `"hi".count` is `2`) |
| `ch03_optional_count.sy` | 03 | `s?.count` / `??` / `s!.count` on `"hello"` |
| `ch20_as_q_bark.sy` | 20 | `as?` success then instance method `bark()` |
| `ch20_array_subclass.sy` | 20 | Heterogeneous `Array<Shape>` literal + `append` keep subclass identity |
| `ch18_task_join.sy` | 18 | `Task { … }` then `await t.join()` |
| `ch15_init_failable.sy` | 15 | `init?` with `return nil` branch |
| `ch15_init_throws.sy` | 15 | `throws init` with `throw` branch |
| `ch15_init_for.sy` | 15 | `init` body with `for` then field assign |
| `ch15_init_if.sy` | 15 | `init` body with `if/else` field assign |
| `ch13_subscript_set.sy` | 13 | Custom `subscript` set on `var` receiver |
| `ch13_keypath_bind.sy` | 13 | Bound `\Array<Int>.[0]` then apply |
| `ch13_keypath_prop.sy` | 13 | Bound `\Person.name` then apply |
| `ch13_keypath_opt.sy` | 13 | Bound optional `\Box.value?.description` then apply |
| `ch22_keypath_ext.sy` | 22 | Extension computed KeyPath property apply |
| `ch15_init_default.sy` | 15 | `init` default args omitted at call site |
| `ch22_point_init.sy` | 22 | Extension zero-arg `init()` / `Point()` |
| `ch13_multi_set.sy` | 13 | Multi-parameter custom subscript set on `var` |
| `ch13_sub_overload.sy` | 13 | Dual subscript overload: unary vs labeled |
| `ch13_nested_arr.sy` | 13 | Nested `Array<Array<T>>` index assign write-back |
| `ch13_nested_dict.sy` | 13 | Dictionary value then array index assign write-back |
| `ch13_matrix_nested.sy` | 13 | Matrix set body `self.data[row][col] = newValue` |
| `ch21_kind_field.sy` | 21 | Outer field `Kind` + arg `Outer.Kind` |
| `ch21_kind_array.sy` | 21 | `Array<Kind>` literal with `Kind.a` / `Kind.b` |
| `ch21_inner_field.sy` | 21 | Outer field `Inner` + assign `Outer.Inner()` |
| `ch21_inner_dual.sy` | 21 | Field `Outer.Inner` + init `Inner()` |
| `ch15_port_init.sy` | 15 | Enum custom `init` with `self = Case` |
| `ch09_enum_toggle.sy` | 09 | Mutating enum whole-value `self =` |
| `ch09_enum_fill.sy` | 09 | Mutating associated-value `self = .full(n)` |
| `ch23_prop_param.sy` | 23 | Protocol stored prop via `Named` parameter |
| `ch23_prop_array.sy` | 23 | `Array<Named>` element stored prop |
| `ch23_prop_struct_arr.sy` | 23 | Struct stored prop via `Array<Labeled>` |
| `ch23_ext_default_label.sy` | 23 | Protocol extension default computed `var` on conforming struct |
| `ch23_ext_peer_doubled.sy` | 23 | Protocol extension peer computed `var` reading a requirement |
| `ch23_ext_peer_fn.sy` | 23 | Protocol extension peer method via param / `Array<P>` |
| `ch23_struct_default.sy` | 23 | Protocol default method on conforming struct concrete |
| `ch13_keypath_set.sy` | 13 | KeyPath subscript assign on `var` struct |
| `ch13_keypath_class_set.sy` | 13 | KeyPath subscript assign on `var` class |
| `ch09_enum_proto_exist.sy` | 09 | Enum protocol conformance via param / `any` / `Array<P>` |
| `ch21_nested_default.sy` | 21 | Nested class default stored field `Outer.Inner().n` |
| `ch21_struct_default.sy` | 21 | Nested struct default stored field `Outer.Inner().n` |
| `ch21_nested_init.sy` | 21 | Nested designated `init(x:)` fills stored field `n` |
| `ch13_sub_computed.sy` | 13 | Custom subscript get returning a computed property |
| `ch13_sub_set_dbl.sy` | 13 | Custom subscript set reading a computed property |
| `ch13_sub_method.sy` | 13 | Custom subscript get calling an instance method |
| `ch13_kp_computed.sy` | 13 | Class computed property KeyPath read and apply |
| `ch13_kp_struct_c.sy` | 13 | Struct computed property KeyPath read |
| `ch22_kp_computed.sy` | 22 | Extension computed property KeyPath read |
| `ch13_kp_cset.sy` | 13 | Class computed property KeyPath write |
| `ch13_kp_cbind.sy` | 13 | Bound computed KeyPath apply and write |
| `ch09_opt_nil_case.sy` | 09 | Optional enum `if case` on `nil` does not match the first case |
| `ch09_opt_nil_switch.sy` | 09 | Optional enum `switch` on `nil` takes `default` |
| `ch09_raw_int.sy` | 09 | Multi-case `Int` `Type(rawValue:)` hit and miss |
| `ch09_raw_str.sy` | 09 | Multi-case `String` `Type(rawValue:)` hit and miss |
| `ch09_raw_ifcase.sy` | 09 | `if case` on a `Type(rawValue:)` result |
| `ch09_raw_switch.sy` | 09 | `switch` on a `Type(rawValue:)` result |
| `ch09_enum_def_ext.sy` | 09 | Enum inherits a protocol-extension default method |
| `ch09_enum_def_inline.sy` | 09 | Enum inherits a protocol-body default method |
| `ch09_enum_def_multi.sy` | 09 | Multi-case enum protocol default via param / `Array<P>` |
| `ch22_ext_struct_label.sy` | 22 | Struct adopts a protocol in an extension and implements the method |
| `ch22_ext_class_label.sy` | 22 | Class adopts a protocol in an extension and implements the method |
| `ch22_ext_enum_label.sy` | 22 | Enum adopts a protocol in an extension and implements the method |
| `ch22_ext_named.sy` | 22 | Book `extension User: Named` computed `name` via param / `Array<P>` |
| `ch22_ext_omit_default.sy` | 22 | Extension conformance inherits a protocol default method |
| `ch22_ext_before_named.sy` | 22 | Book order: `extension User: Named` before `class User` |
| `ch22_ext_before_struct.sy` | 22 | Struct protocol method declared in an extension before the type |
| `ch22_ext_before_omit.sy` | 22 | Extension-before-type conformance inherits a protocol default |
| `ch02_bang_class.sy` | 02 | Force-unwrap then class method `x!.label()` |
| `ch02_bang_struct.sy` | 02 | Force-unwrap then struct method `x!.label()` |
| `ch09_bang_enum.sy` | 09 | Force-unwrap then enum method `x!.label()` |
| `ch05_bang_dict.sy` | 05 | Dictionary subscript force-unwrap then method `d["k"]!.label()` |
| `ch04_bang_string.sy` | 04 | Force-unwrap then String methods `!.substring` / `!.uppercased()` |
| `ch05_bang_array.sy` | 05 | Force-unwrap then Array method `xs!.contains(1)` |
| `ch14_sub_redecl.sy` | 14 | Subclass redeclares a protocol and inherits the method |
| `ch14_sub_redecl_get.sy` | 14 | Subclass redeclares a protocol and inherits a computed property |
| `ch14_sub_redecl_store.sy` | 14 | Subclass redeclares a protocol and inherits a stored property |
| `ch14_sub_redecl_multi.sy` | 14 | Subclass redeclares a multi-method protocol |
| `ch14_sub_redecl_3.sy` | 14 | Three-level subclass redeclares a protocol |
| `ch14_sub_redecl_ov.sy` | 14 | Grandchild redeclares after a parent override |
| `ch12_mdef_class.sy` | 12 | Class instance method omits a default argument |
| `ch12_mdef_str.sy` | 12 | Class String method omits a default argument |
| `ch12_mdef_struct.sy` | 12 | Struct method omits a default argument |
| `ch09_mdef_enum.sy` | 09 | Enum method omits a default argument |
| `ch22_mdef_ext.sy` | 22 | Class extension method omits a default argument |
| `ch12_mdef_static.sy` | 12 | Static method omits a default argument |
| `ch14_mdef_inherit.sy` | 14 | Subclass inherits a method with a default argument |
| `ch14_mdef_ov.sy` | 14 | Overridden method omits a default argument |
| `ch02_mdef_opt.sy` | 02 | Optional-chain method omits a default argument |
| `ch14_iext_sub.sy` | 14 | Subclass calls a parent extension method |
| `ch14_iext_upcast.sy` | 14 | Upcast subclass calls a parent extension method |
| `ch14_iext_3.sy` | 14 | Grandchild calls a parent extension method |
| `ch22_iext_mdef.sy` | 22 | Subclass omits a default on a parent extension method |
| `ch20_pis_class.sy` | 20 | Class conforming to a protocol answers `is` the protocol |
| `ch20_pis_exist.sy` | 20 | Existential `any P` answers `is` the protocol |
| `ch20_pis_struct.sy` | 20 | Struct conforming to a protocol answers `is` the protocol |
| `ch20_pis_enum.sy` | 20 | Enum conforming to a protocol answers `is` the protocol |
| `ch20_pis_sub.sy` | 20 | Subclass inherits a protocol conformance for `is` |
| `ch20_pis_ext.sy` | 20 | Extension conformance answers `is` the protocol |
| `ch20_pas_q.sy` | 20 | `as?` to a protocol succeeds for a conforming value |
| `ch20_pas_bang.sy` | 20 | `as!` to a protocol succeeds for a conforming value |
| `ch20_pis_neg.sy` | 20 | Non-conforming value stays `false` / `as?` failure |
| `ch10_nest_copy.sy` | 10 | Nested struct field write after copy keeps the original |
| `ch10_nest3_copy.sy` | 10 | Three-level nested struct field write after copy keeps the original |
| `ch10_arr_elem_copy.sy` | 10 | Array-of-struct element field write after copy keeps the original |
| `ch10_mut_copy.sy` | 10 | Nested mutating method after copy keeps the original |
| `ch21_nest_assign.sy` | 21 | Nested struct assignment copies before a field write |
| `ch21_nest_annot.sy` | 21 | Annotated nested struct assignment copies before a field write |
| `ch10_field_store.sy` | 10 | Storing a struct into a field copies the value |
| `ch10_arr_store.sy` | 10 | Array literal stores a copy of a struct element |
| `ch10_arr_append.sy` | 10 | `Array.append` stores a copy of a struct element |
| `ch10_nest_mut.sy` | 10 | Nested field mutating call after copy keeps the original |
| `ch10_arr_mut.sy` | 10 | Array element mutating call after copy keeps the original |
| `ch10_bump_inner.sy` | 10 | Nested mutating method that calls an inner mutating method keeps the original |
| `ch03_bang_field.sy` | 03 | Force-unwrap then struct field write `o!.x = 9` |
| `ch10_bang_class_field.sy` | 10 | Force-unwrap then class field write `o!.x = 9` |
| `ch05_bang_dict_field.sy` | 05 | Dictionary subscript force-unwrap then field write `d["k"]!.x = 9` |
| `ch10_nest_idx.sy` | 10 | Nested field array index write `inner.items[0] = 9` |
| `ch10_nest_idx_copy.sy` | 10 | Nested field array index write after copy keeps the original |
| `ch13_kp_nest_set.sy` | 13 | Nested KeyPath set `\Box.inner.x` |
| `ch13_kp_nest_copy.sy` | 13 | Nested KeyPath set after copy keeps the original |
| `ch05_pop_cow.sy` | 05 | Array `popLast` after copy keeps the original |
| `ch05_remove_cow.sy` | 05 | Array `remove(at:)` after copy keeps the original |
| `ch10_pop_field.sy` | 10 | Field `popLast` after copy keeps the original |
| `ch10_remove_field.sy` | 10 | Field `remove(at:)` after copy keeps the original |
| `ch10_nest_pop.sy` | 10 | Nested field `popLast` after copy keeps the original |
| `ch10_nest_append.sy` | 10 | Nested field `append` after copy keeps the original |
| `ch05_dict_store.sy` | 05 | Dictionary subscript stores a copy of a struct value |
| `ch05_arr_idx_store.sy` | 05 | Array index assignment stores a copy of a struct value |
| `ch03_opt_store.sy` | 03 | Optional wrap stores a copy of a struct value |
| `ch05_dict_rm.sy` | 05 | Unique Dictionary `remove` shortens the dictionary |
| `ch05_dict_rm_cow.sy` | 05 | Dictionary `remove` after copy keeps the original |
| `ch05_set_ins.sy` | 05 | Set `insert` returns `Bool` and grows the set |
| `ch05_set_rm.sy` | 05 | Set `remove` returns `Bool` and shrinks the set |
| `ch05_set_rm_cow.sy` | 05 | Set `remove` after copy keeps the original |
| `ch10_field_set_ins.sy` | 10 | Field Set `insert` writes the mutated set back |
| `ch10_field_dict_rm.sy` | 10 | Field Dictionary `remove` writes the shortened dictionary back |
| `ch05_rows_append.sy` | 05 | Nested Array `rows[0].append` writes the inner array back |
| `ch05_rows_pop_cow.sy` | 05 | Nested Array `popLast` after copy keeps the original row |
| `ch03_bang_append.sy` | 03 | Force-unwrap Array `append` writes the Optional back |
| `ch03_bang_idx.sy` | 03 | Force-unwrap Array index write `o![0] = 9` |
| `ch05_dict_lit_store.sy` | 05 | Dictionary literal stores a copy of a struct value |
| `ch05_set_lit_store.sy` | 05 | Set literal stores a copy of a struct element |
| `ch07_tuple_store.sy` | 07 | Tuple stores a copy of a struct element |
| `ch09_enum_payload.sy` | 09 | Enum payload stores a copy of a struct value |
| `ch05_dict_copy_field.sy` | 05 | Dictionary copy then `e["k"]!.x = 9` keeps the original |
| `ch10_mut_pop.sy` | 10 | Mutating method `items.popLast` after copy keeps the original |
| `ch03_unwrap_arr_read.sy` | 03 | Force-unwrap Array index read `o![0]` |
| `ch03_unwrap_dict_read.sy` | 03 | Force-unwrap Dictionary index read `o!["k"]` |
| `ch03_unwrap_str_read.sy` | 03 | Force-unwrap String index read `s![0]` |
| `ch10_field_unwrap_idx.sy` | 10 | Field force-unwrap index reads `items![0]` / `map!["k"]` |
| `ch05_nest_dict_set.sy` | 05 | Nested Dictionary index write `d["k"]["x"] = 9` |
| `ch05_nest_dict_cow.sy` | 05 | Nested Dictionary index write after copy keeps the original |
| `ch05_rows_dict_set.sy` | 05 | Array-of-Dictionary index write `rows[0]["k"] = 9` |
| `ch12_struct_self.sy` | 12 | Struct mutating whole-value `self =` |
| `ch12_struct_self_copy.sy` | 12 | Struct mutating `self =` after copy keeps the original |
| `ch23_exist_struct_copy.sy` | 23 | `any P` boxes a copy of a value struct |
| `ch13_kp_gbind.sy` | 13 | Bound array KeyPath apply, omitted `main` |
| `ch13_kp_gprop.sy` | 13 | Bound property KeyPath apply, omitted `main` |
| `ch13_kp_gopt.sy` | 13 | Bound optional KeyPath apply, omitted `main` |
| `ch10_gstruct_copy.sy` | 10 | Top-level struct assignment copies, omitted `main` |
| `ch23_gexist_copy.sy` | 23 | Top-level `any P` boxes a copy of a value struct |
| `ch12_gstruct_self.sy` | 12 | Top-level struct mutating `self =`, omitted `main` |
| `ch09_genum_self.sy` | 09 | Top-level enum mutating `self =`, omitted `main` |
| `ch05_garr_append.sy` | 05 | Top-level Array `append` writeback, omitted `main` |
| `ch13_gsub.sy` | 13 | Top-level custom subscript get/set, omitted `main` |
| `ch16_gdeinit.sy` | 16 | Top-level class `deinit` at script end |
| `ch16_omit_ow.sy` | 16 | Omitted-`main` class overwrite runs the old instance `deinit` |
| `ch16_if_deinit.sy` | 16 | `if` block local `deinit` before the following statement |
| `ch16_if_omit.sy` | 16 | Omitted-`main` `if` block local `deinit` |
| `ch16_else_deinit.sy` | 16 | `else` block local `deinit` |
| `ch16_nest_if.sy` | 16 | Nested `if` local `deinit` before the outer continuation |
| `ch16_while_deinit.sy` | 16 | `while` body local `deinit` once per iteration |
| `ch16_for_deinit.sy` | 16 | `for` body local `deinit` once per iteration |
| `ch16_repeat_deinit.sy` | 16 | `repeat` body local `deinit` once per iteration |
| `ch16_switch_deinit.sy` | 16 | `switch` case local `deinit` before the following statement |
| `ch16_block_deinit.sy` | 16 | Bare `{ }` block local `deinit` |
| `ch16_actor_ow.sy` | 16 | Omitted-`main` actor overwrite runs the old instance `deinit` |
| `ch16_break_deinit.sy` | 16 | `break` runs the loop-body local `deinit` before leaving |
| `ch16_ret_int.sy` | 16 | `return expr` runs the function-local class `deinit` |
| `ch16_ret_two.sy` | 16 | `return expr` deinits two function locals |
| `ch16_ret_drop.sy` | 16 | `return keep` deinits the unreturned local and keeps the returned instance |
| `ch16_meth_ret.sy` | 16 | method `return expr` runs the method-local class `deinit` |
| `ch16_throw_d.sy` | 16 | `throw` runs the function-local class `deinit` before `catch` |
| `ch16_actor_ret.sy` | 16 | `return expr` runs the function-local actor `deinit` |
| `ch16_iflet_live.sy` | 16 | live Optional `if let` unwrap deinits once when the last owner leaves |
| `ch16_iflet_twice.sy` | 16 | two live `if let` unwraps of the same Optional still deinit once |
| `ch16_iflet_block.sy` | 16 | live `if let` inside a block deinits when the Optional owner leaves the block |
| `ch16_iflet_temp.sy` | 16 | temporary Optional `if let` deinits when leaving the `if let` |
| `ch16_iflet_nil.sy` | 16 | failed `if let` of `nil` does not run `deinit` |
| `ch16_guard_ok.sy` | 16 | live Optional `guard let` deinits once when the last owner leaves |
| `ch16_guard_nil.sy` | 16 | failed `guard let` of `nil` does not run `deinit` |
| `ch16_iflet_ret.sy` | 16 | `if let` `return c` keeps the returned instance live |
| `ch11_gobs.sy` | 11 | Instance `willSet` / `didSet`, omitted `main` |
| `ch11_gobs_old.sy` | 11 | Instance observer `oldValue` / `newValue`, omitted `main` |
| `ch11_gobs_inherit.sy` | 11 | Inherited instance observer, omitted `main` |
| `ch11_gpublished.sy` | 11 | Class `@Published` notify, omitted `main` |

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

## Wave 0 fence census (prior release, three configs)

Public gates on the prior release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 34 probes still matched.

Runnable `syx` fences were taken from chapters whose interpreter holdout pass count was still short: ch02–ch05, ch07–ch16, and ch20–ch24. Fences marked `error=`, fragments that cannot run, P2 `File` samples, and forms the book marks partial were skipped. A fence with no `main` was wrapped only enough to run. Declaration-only fences were recorded as compiling.

On that prior release, still-failing runnable fences became probes. A few omitted-`main` fences that already printed the book stdout after wrapping were also stored, because the earlier unwrapped run rejected them for a missing `main`. `ch22_where_user.expected` follows language stdout: `42.isEven` is `true`, and `print` writes one argument per line. The book comment `false 10` is not the language result. `ch02_04` `P001` was a wrapper that split a nested block comment; the book source plus an empty `main` compiled. `let` subscript writes stay `S060`. `as!` failure stays `R003`. Chapter 16 `deinit` override printed `derived` and omitted `base`.

## After the census fixes (release, three configs)

All 48 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. A re-census of the wrapped fences on that binary leaves the documented `S060` and `R003` outcomes, plus the `ch02_04` wrapper that splits a nested block comment. The book source for that fence compiles with an empty `main`. These probes are public book forms. They are not the independent holdout.

## Wave 0 observable census (prior release, three configs)

Public gates on the prior release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check, MIR ratchet, and prelude embed passed. The existing 48 probes still matched.

Empty-stdout book samples in the chapters that still miss interpreter holdout passes were given the smallest `main` and `print` needed to observe a book-stated result. Passing observed results were not added as probes. Declaration samples with no book-stated result stayed compile-only.

The first dictionary `forEach` observation used a multiline two-parameter closure and rejected `P001`. A one-line `{ k, v in print(k) }` printed the keys. Actor observations that printed an isolated field rejected `S008`; the book samples call `await` on the method or the initializer and do not print that field. `allEqual([])` rejected `S010` `InferenceVar`; the book fence declares `allEqual` and does not call it. Those extra observations were not stored as probes.

New probes, same result on default, interpreter, and WASM:

| Probe | Result |
|-------|--------|
| `ch04_string_methods` | silent wrong: `hasSuffix` was `false`, `substring(0, 3)` was empty, and both `isEmpty` prints were `true` |
| `ch04_identical` | silent wrong: `"abc" === "abc"` printed `true` |
| `ch04_unicode` | silent wrong: the emoji stayed the escape text, and `zwnj.count` was `8` |
| `ch22_string_ext` | rejected `S002`: `String` had no member `swaCount` |

`ch04_string_methods.expected` follows language stdout. `"hello".substring(0, 3)` prints `hel`, which is the quoted book result. The same chapter comment says scalar index, and a later table says grapheme clusters. `"  ".isEmpty` prints `false`, matching the book comment. Chapter 13 had no new observable failure in this census. The existing ch13 probes still pass. That does not close holdout generalization.

## After the observable-census fixes (release, three configs)

All 52 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. A release re-census of the observable programs leaves the documented extra observations: actor field reads stay `S008`, and `allEqual([])` stays `S010`. The book declaration fences compile. These probes are public book forms. They are not the independent holdout.

## Wave 0 method-table census (prior release, three configs)

Public gates on the prior release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check, MIR ratchet, and prelude embed passed. The existing 52 probes still matched.

Method-table and same-section prose results that never had a fence were taken from the chapters whose interpreter holdout pass count was still short. Passing observed results were not added as probes. A declaration with no book-stated result stayed compile-only.

The first dictionary `forEach` observation used a multiline two-parameter closure and rejected `P001`. A one-line `{ k, v in print(k) }` printed the keys and values. `async throws func` rejected `P001`; `async func load() throws -> String` then `try await load()` printed `ok`. Those observation-form issues were not stored as probes.

Chapter 10 marks construction in field order as Implemented. `Point(1, 2)` rejects `S042` because the call is missing the label `x:`. Labeled `Point(x: 1, y: 2)` prints `1` and `2`. Chapter 7 marks enforced labels as Implemented and says a fully positional call works only when every formal parameter is `_`. The expected result follows the language label rule. The locked book text was not rewritten.

New probe, same result on default, interpreter, and WASM:

| Probe | Result |
|-------|--------|
| `ch15_self_init` | rejected `S061`: `User(name: "Ada")` was checked against the last initializer only |

## After the method-table census fix (release, three configs)

All 53 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. `User(name: "Ada")` prints `Ada` and `0`, and `User(name: "Bob", age: 3)` prints `Bob` and `3`. Chapter 13 had no new public failure in this census. The existing ch13 probes still pass. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 named-result census (release, three configs)

Public gates on the current release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check, MIR ratchet, and prelude embed passed. The existing 53 probes still matched.

Book-named results that earlier censuses had not printed were observed in the chapters whose interpreter holdout pass count is still short. Passing observations were not added as probes.

`let r = f(3)` prints `6`, and `apply(g: f, x: 4)` still prints `8`. The ch05 array literal reads print `3` and `1`. A `let` subscript write on that sample stays `S060`. The ch03 `Int8` compound examples print `-126`, `15`, `15`, `14`, and `-64`. Chapter 13 had no new public failure in this census.

The book spelling `-128 as Int8` rejects `S011`, because `as` binds tighter than unary minus and the literal `128` is outside `Int8`. `(-128) as Int8` prints `-128`. The locked book text was not rewritten.

New probe:

| Probe | Result |
|-------|--------|
| `ch03_int8_shl` | silent wrong on the default JIT path: `64i8 <<= 1` and `64i8 << 1` printed `128`. Interpreter and WASM printed `-128`. |

## After the named-result census fix (release, three configs)

All 54 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. `64i8 <<= 1` and `64i8 << 1` print `-128` on all three configs. The book spelling `-128 as Int8` still rejects `S011`; `(-128) as Int8` prints `-128`. Chapter 13 had no new public failure in this census. The existing ch13 probes still pass. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 remaining-book census (release, three configs)

Public gates on the current release stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check, MIR ratchet, and prelude embed passed. The existing 54 probes matched on a repeated three-config run. One earlier pass saw `ch08_task` print `detached` before `in task` on WASM, and a later pass saw the same swap on the interpreter. Ten repeats after the fromString fix matched the stored order except for two WASM swaps. The locked expected file was not rewritten.

Holdout-full chapters were observed with the same book rules used on the still-short chapters. ch06 and ch17 had never been stdout-censused. ch04, ch11, and ch20 were checked for method-table and named results that the earlier empty-stdout census had not printed. Passing observations were not added as probes.

ch06 `while`, `repeat while`, `switch`, `where`, `if case`, and `if let` / `guard let` printed the book results. The `for-in` fragment printed `1` `2` `3`, `a` `b` `c`, and `0` through `9`. The `if` expression printed `pos`. Labeled `break` stayed excluded as partial, and the `File` samples stayed excluded as P2. ch17 `try` / `catch` printed `caught`, the `Result` sample printed `ok`, and `Result.isOk` / `Result.isErr` printed `true`. The ch17 `try?` / `try!` fences call `File` and were not rewritten. ch04 `normalizedNFC` / `normalizedNFD`, `caseFolded("ß")`, and `"ab".repeat(3)` printed `e`, `e`, `ss`, and `ababab`. ch11 `@Published` printed `published:name` before the new field value. Chapter 13 was outside this census.

New probe, same result on default, interpreter, and WASM:

| Probe | Result |
|-------|--------|
| `ch20_int_from_string` | internal error `MIR016`: unknown callee `Int_fromString` |

## After the remaining-book census fix (release, three configs)

All 55 probes matched their `.expected` files on default, interpreter, and WASM on a repeated run of the release binary. `Int.fromString("42")` prints `42` on all three configs, the same `Int?` parse as `Int("42")`. The book table writes `ok(42)`; the expected file follows the language. `Int.fromString("abc")` prints `nil`. The existing ch13 probes still pass. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 method-table leftovers (release, three configs)

Public gates on the current release stayed green: corpus default `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 55 probes still matched.

Book method-table / MVP GA rows that earlier censuses never executed were observed. Passing observations were not added as probes: ch05 `.chunked` / `.zip` / `.joined` / `.flatMap` / `.binarySearch` / `.first!` / `.last!`, `Set.subtracting`, and other already-green adjacent rows from the leftovers plan.

New probes, same result on default, interpreter, and WASM:

| Probe | Result |
|-------|--------|
| `ch05_sort_by` | silent wrong: `[3, 1, 2].sortBy({ a, b in a < b })` printed `[3, 1, 2]` |
| `ch04_char_is_ascii` | internal error `MIR016`: unknown callee `Character_isASCII` |

`c.isASCII` as a property printed `nil` and was not stored; the book form is the method `isASCII()`.

## After the method-table leftovers fix (release, three configs)

All 57 probes matched their `.expected` files on default, interpreter, and WASM on the release binary. `[3, 1, 2].sortBy({ a, b in a < b })` prints `[1, 2, 3]`. `"a"[0].isASCII()` prints `true`, and a non-ASCII Character prints `false`. Character is treated as a platform value type so instance methods keep bare `self` for host calls. The existing ch13 probes still pass. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

Under heavy parallel load, one WASM pass of `ch08_task` printed empty stdout. Five repeats after that load cleared matched the stored order. The locked expected file was not rewritten.

## Wave 0 Implemented-chapter ICE fence reopen (release, three configs)

Public gates on the current release stayed green before the compiler fixes. Book samples that were chapter-level Implemented / MVP GA but fenced only as ICE (`error=MIR###`) were observed:

| Probe | Prior result |
|-------|--------------|
| `ch07_default_omit` | internal error `MIR004`: stack underflow before Call |
| `ch08_capture_print` | internal error `MIR001`: unknown variable in interpolated capture (book fence said MIR024) |
| `ch25_some_area` | internal error `MIR090` under strict; silent `nil` with `SYX_MIR_STRICT=0` |

## After the ICE fence reopen fix (release, three configs)

All 60 probes matched their `.expected` files on default, interpreter, and WASM. Default-parameter omission prints `Hello, SYX` / `Hi, SYX`. Captured interpolation prints `Hello, SYX`. `makeShape().area()` prints `4` (language stdout; the book comment writes `4.0`). The corresponding EN book `error=MIR###` / Does not check fences for those samples were removed. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 optional-chain / as? method (release, three configs)

Public gates stayed green after the compiler fixes: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. Rewrite check, MIR ratchet, and prelude embed passed. The existing 60 probes still matched.

New probes, same result on default, interpreter, and WASM:

| Probe | Prior result |
|-------|--------------|
| `ch02_optional_member` | silent wrong / ICE on `?.count` / `!.count` / `??` |
| `ch03_optional_count` | silent wrong: `s?.count` printed `nil`, `!.count` printed the string |
| `ch20_as_q_bark` | internal error `MIR090` under strict; empty stdout with `SYX_MIR_STRICT=0` |

## After the optional-chain / as? method fix (release, three configs)

All 63 probes matched their `.expected` files on default, interpreter, and WASM. `present?.count` / `!.count` / `??` follow language stdout (`"hi".count` is `2`; `"hello"` yields `5`). `as?` success then `bark()` prints `woof`. Touched EN book MIR026 / MIR090 fences for those samples were removed; ch20 complete-example notes remaining `Array<Shape>` subclass identity. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 Array subclass identity + Task.join (release, three configs)

Public gates stayed green after the compiler fixes. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch20_array_subclass` | silent wrong: inline `[Circle(...), Square(...)]` / `append` collapsed to the last subclass (`CallSuper` empty-body wrap leaked stack values) |
| `ch18_task_join` | internal error `MIR090` under strict (`t.join()` receiver type unknown) |

Actor + protocol (`any Counter` + actor methods) was already green; the ch23 MIR090 fence was stale and removed with this wave.

## After the Array identity + Task.join fix (release, three configs)

All 65 probes matched their `.expected` files on default, interpreter, and WASM. Heterogeneous class arrays keep subclass identity for `is` / `as?`. `await t.join()` prints `in task`. Empty `super.init()` no longer runs MutRefCell wrap under `CallSuper`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 init control-flow + custom subscript set (release, three configs)

Public gates stayed green after the compiler fixes. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch15_init_failable` / `ch15_init_throws` / `ch15_init_for` | internal error `MIR026` empty MirBlock (`lower_class_init` always targeted `entry`) |
| `ch15_init_if` | internal error `MIR011` StoreLocal OOB (`local_count` used `locals.len()` after scope pop) |
| `ch13_subscript_set` | silent wrong: `___subscript_set` returned Nil and IndexAssign StoreLocal wiped the receiver |

Multi-parameter custom subscript **set** remains `S004` (get-only multi-param already green). KeyPath fences stay excluded.

## After the init control-flow + subscript set fix (release, three configs)

All 70 probes matched their `.expected` files on default, interpreter, and WASM. `init?` / `throws init` / `for` / `if-else` in init bodies run; custom single-param subscript set on `var` writes through; `let` set stays S060. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 KeyPath bind + init default omit (release, three configs)

Public gates stayed green. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch13_keypath_bind` / `ch13_keypath_prop` / `ch13_keypath_opt` | internal error `MIR004` (`lower_expr_keypath` was a no-op; only inline `(\Type.prop)(recv)` worked) |
| `ch22_keypath_ext` | internal error `MIR016` unknown callee `User_nameKp` |
| `ch15_init_default` | rejected `S061` (`function_param_has_default` missing for `{Type}_init`) |
| `ch22_point_init` | rejected `S061` (extension empty `init` did not mark memberwise defaults) |

Multi-parameter custom subscript **set** remains `S004`.

## After the KeyPath bind + init default omit fix (release, three configs)

All 76 probes matched their `.expected` files on default, interpreter, and WASM. Bound KeyPath apply matches the inline form; extension KeyPath computed properties apply; `Server(host:)` and `Point()` omit defaults. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 multi-param subscript set + dual overload (release, three configs)

Public gates stayed green after the compiler fixes. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch13_multi_set` | rejected `S004`: multi-param set checked the index as a single `Int` |
| `ch13_sub_overload` | rejected `S004`: dual subscript decls collapsed to the last signature |

`let` multi-param set stays honest `S060`.

## After the multi-param subscript set + dual overload fix (release, three configs)

All 78 probes matched their `.expected` files on default, interpreter, and WASM. Multi-parameter custom subscript set on `var` writes through; unary and labeled subscript overloads resolve by arity. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 nested index-assign write-back (release, three configs)

Public gates stayed green after the compiler fixes. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch13_nested_arr` | silent wrong: `data[0][0] = 1` left the outer array unchanged |
| `ch13_nested_dict` | silent wrong: `m["a"][0] = 5` left the dictionary value unchanged |
| `ch13_matrix_nested` | silent wrong: Matrix `set` body `self.data[row][col] = newValue` did not write back |

Flat [`ch13_multi_set`](ch13_multi_set.sy) stayed green (formula path, not nested). `let` nested / outer set stays honest `S060`.

## After the nested index-assign write-back fix (release, three configs)

All 81 probes matched their `.expected` files on default, interpreter, and WASM. Nested `Array` / `Dictionary` index assign and Matrix nested `set` write through. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 nested type identity (release, three configs)

Public gates stayed green after the compiler fixes. New probes (qualified-only controls already green via `ch21_holder` / `ch21_outer_ref` / `ch21_enum_nested`):

| Probe | Prior result |
|-------|--------------|
| `ch21_kind_field` | rejected `S004`: field `Kind` vs arg `Outer.Kind` |
| `ch21_kind_array` | rejected `S004`: `Array<Kind>` vs `Array<Outer.Kind>` / MIR001 on `Kind.a` |
| `ch21_inner_field` | rejected `S004`: field `Inner` vs `Outer.Inner` |
| `ch21_inner_dual` | rejected `S004`: field `Outer.Inner` vs init `Inner()` |

## After the nested type identity fix (release, three configs)

All 85 probes matched their `.expected` files on default, interpreter, and WASM. Unqualified nested names inside the outer type are the same as `Outer.Nested` for fields, args, array elements, and dual assignment. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 enum whole-value `self =` (release, three configs)

Public gates stayed green after the compiler fixes. New probes (`static from` / field write / struct field `mutating` already green; `let` + mutating stays honest `S060`):

| Probe | Prior result |
|-------|--------------|
| `ch15_port_init` | internal error `MIR016` unknown callee `Port` (book fence said MIR026) |
| `ch09_enum_toggle` | silent wrong: `self = Traffic.go` left the `var` as `.stop` |
| `ch09_enum_fill` | silent wrong: `self = Box.full(n)` left the `var` as `.empty` |

## After the enum whole-value `self =` fix (release, three configs)

All 88 probes matched their `.expected` files on default, interpreter, and WASM. Enum custom `init` calls `{Type}_init`; mutating whole-value `self =` returns and writes back the new case on `var`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 protocol stored-prop existential (release, three configs)

Public gates stayed green after the compiler fixes. New probes (local `any Named` / method via param already green):

| Probe | Prior result |
|-------|--------------|
| `ch23_prop_param` | silent wrong: `show(_: Named)` printed `0` |
| `ch23_prop_array` | silent wrong: `Array<Named>[i].name` printed `0` |
| `ch23_prop_struct_arr` | silent wrong / R003: struct stored prop via `Array<Labeled>` printed `nil` |

## After the protocol stored-prop existential fix (release, three configs)

All 91 probes matched their `.expected` files on default, interpreter, and WASM. Stored protocol `{ get }` requirements synthesize `{Type}___get_{field}` FieldGet shells for existential witness CallIndirect. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 protocol extension computed props (release, three configs)

Public gates stayed green before the index fix. New probes (class extension default / extension method already green):

| Probe | Prior result |
|-------|--------------|
| `ch23_ext_default_label` | silent wrong: `Foo().label` / `Labeled` binding printed `nil` |
| `ch23_ext_peer_doubled` | silent wrong: `Box(size:3).doubled` / `Sized` binding printed `nil` |

## After the protocol extension computed-prop witness fix (release, three configs)

All 93 probes matched their `.expected` files on default, interpreter, and WASM. Conforming types inherit protocol-extension `__get_` / `__set_` into `property_getters` so concrete receivers Call `{Type}___get_{field}` instead of FieldGet. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 protocol extension peer method (release, three configs)

Public gates stayed green before the witness fix. New probes (concrete peer method / class / requirement default via param already green):

| Probe | Prior result |
|-------|--------------|
| `ch23_ext_peer_fn` | silent wrong: `show(_: Sized)` / `Array<Sized>[i].doubledFn()` printed `nil` |
| `ch23_struct_default` | silent wrong: `Foo().description()` printed `Foo()` via structural `_describe` |

## After the protocol extension peer-method existential fix (release, three configs)

All 95 probes matched their `.expected` files on default, interpreter, and WASM. Struct init shells install extension peer witnesses from `ModuleIndex.protocol_methods`; protocol/user `description` wins over `{T}_describe`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 KeyPath subscript assign (release, three configs)

Public gates stayed green before the write-back fix. New probes (KeyPath read / ordinary subscript set already green; `let` stays S060):

| Probe | Prior result |
|-------|--------------|
| `ch13_keypath_set` | silent wrong: `p[keyPath: kp] = 9` left `Point.x` as `1` |
| `ch13_keypath_class_set` | silent wrong: `p[keyPath: \Person.name] = "B"` left `"A"` |

## After the KeyPath subscript assign fix (release, three configs)

All 97 probes matched their `.expected` files on default, interpreter, and WASM. `p[keyPath:] =` uses ObjectSet + write-back instead of ArraySet no-op. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 enum protocol existential (release, three configs)

Public gates stayed green before the witness fix. New probe (concrete enum methods / struct existentials already green):

| Probe | Prior result |
|-------|--------------|
| `ch09_enum_proto_exist` | silent wrong: `show(Kind.a)` / `any Named` / `Array<Named>` printed `nil` (JIT) or `0` (interp/WASM) |

## After the enum protocol existential fix (release, three configs)

All 98 probes matched their `.expected` files on default, interpreter, and WASM. Enum case init shells install `__witness_*` so boxed enums CallIndirect the concrete methods. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 nested type stored-field construction (release, three configs)

Public gates stayed green before the nested field-default / designated-init index fix. Top-level `Inner().n` with default `4`, and nested `Outer.Inner(n: 5)` with `init(n:)`, already printed the stored values. Nested struct `init(x:)` was already green. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch21_nested_default` | silent wrong: nested class `Outer.Inner().n` printed `nil`, expected `4` |
| `ch21_struct_default` | silent wrong: nested struct `Outer.Inner().n` printed `nil`, expected `4` |
| `ch21_nested_init` | silent wrong: nested class `Outer.Inner(x: 5).n` printed `nil`, expected `5` |

## After the nested type stored-field construction fix (release, three configs)

All 101 probes matched their `.expected` files on default, interpreter, and WASM. Nested class/struct registration now records mangled-name field defaults and nested class explicit `init`, so `Outer.Inner()` pads `4` and `Outer.Inner(x:)` keeps the designated argument. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 subscript accessor `self` type (release, three configs)

Public gates stayed green before the mangled subscript-accessor class recovery. Stored subscript get `self.n` and ordinary method `self.doubled` already printed the stored / computed values. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch13_sub_computed` | silent wrong: `b[0]` returning `self.doubled` printed `nil`, expected `6` |
| `ch13_sub_set_dbl` | silent wrong: subscript set `self.n = self.doubled` left `n` as `nil` |
| `ch13_sub_method` | internal error `MIR090`: subscript get `self.doubled()` had unknown receiver type |

## After the subscript accessor `self` type fix (release, three configs)

All 104 probes matched their `.expected` files on default, interpreter, and WASM. `parse_mangled_instance_method` now recovers the type name from `{Type}___subscript_get` / `___subscript_set` (including `__aN`), so accessor bodies dispatch computed getters and instance methods. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 KeyPath computed property (release, three configs)

Public gates stayed green before the KeyPath computed getter / setter dispatch. Stored `\Rect.w` read and `r[keyPath: \Rect.w] = 9` already printed `3` then `9`. Direct `r.area` already printed `12`. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch13_kp_computed` | silent wrong: `r[keyPath: \Rect.area]` and `(\Rect.area)(r)` printed `nil`, expected `12` |
| `ch13_kp_struct_c` | silent wrong: struct `r[keyPath: \Rect.area]` printed `nil`, expected `12` |
| `ch22_kp_computed` | silent wrong: extension `u[keyPath: \User.doubled]` printed `nil`, expected `6` |
| `ch13_kp_cset` | silent wrong: `r[keyPath: \Rect.width] = 9` left `width` as `3` |
| `ch13_kp_cbind` | silent wrong: bound `\Rect.area` printed `nil`; bound `\Rect.width` write left `3` |

## After the KeyPath computed property fix (release, three configs)

All 109 probes matched their `.expected` files on default, interpreter, and WASM. Literal `\T.computed` apply and assign now call the same getter / setter as `r.computed`. Bound KeyPath apply dispatches `{Type}___get_{prop}` before field lookup, and bound assign tries the setter before `ObjectSet`. Stored `\Person.name` KeyPath probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 optional enum match and rawValue (release, three configs)

Public gates stayed green before the optional-enum nil match and `Type(rawValue:)` stack fix. Non-optional `if case` and `.rawValue` already printed the book results. `if let` on `Direction? = nil` already printed `none`. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch09_opt_nil_case` | silent wrong: interpreter and WASM printed `north` for `if case .north` on `nil`; default printed `not-north` |
| `ch09_opt_nil_switch` | silent wrong: interpreter and WASM printed `north` for `switch` on `nil`; default printed `none` |
| `ch09_raw_int` | silent wrong: default printed `0` for later `Int` cases and a miss; interpreter and WASM printed the case or `nil` |
| `ch09_raw_str` | silent wrong: default printed `0` for the second `String` case and a miss; interpreter and WASM printed the case or `nil` |
| `ch09_raw_ifcase` | silent wrong: `if case .north = Direction(rawValue: 1)` printed `n` on default and interpreter; WASM printed `no-n` for a matching `.east` |
| `ch09_raw_switch` | internal error `MIR026`: `switch Direction(rawValue: 1)` left an empty join block on all three configs |

## After the optional enum match and rawValue fix (release, three configs)

All 115 probes matched their `.expected` files on default, interpreter, and WASM. Optional enum `if case` and `switch` now fail on `nil` before the tag compare. Multi-case `Type(rawValue:)` keeps a single lowered argument, so later cases and misses no longer print `0` on the default JIT path. `if case` and `switch` on a `rawValue:` result continue on the join block. Non-optional `ch09_if_case` and `.rawValue` stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 baseline (release, before the enum protocol default fix)

Public gates on the prior release binary stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 115 probes still matched on all three configs.

Class and struct protocol defaults already printed the book results. An enum that implements the protocol method itself already dispatched through a param, `any`, and `Array<P>`. An enum that overrides a protocol default already printed its own result. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch09_enum_def_ext` | internal error `MIR016` on concrete `Kind.a.label()`; silent wrong on default: param / `any` / `Array<Label>` printed `nil`; interpreter `R003`; WASM `W506` |
| `ch09_enum_def_inline` | internal error `MIR016` on concrete `Kind.a.label()`; silent wrong on default: param / `any` / `Array<Label>` printed `nil`; interpreter `R003`; WASM `W506` |
| `ch09_enum_def_multi` | silent wrong on default: param / `Array<Label>` printed `nil`; interpreter `R003`; WASM `W506` |

## After the enum protocol default fix (release, three configs)

All 118 probes matched their `.expected` files on default, interpreter, and WASM. A conforming enum that omits a protocol method now inherits the default body, so concrete `Kind.a.label()` resolves and param / `any` / `Array<P>` dispatch print the default result. Protocol-body defaults, multi-case enums, enum overrides, class / struct defaults, and `ch09_enum_proto_exist` stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 baseline (release, before the extension conformance witness fix)

Public gates on the prior release binary stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 118 probes still matched on all three configs.

Declaration-site conformance already dispatched through a param / `any` / `Array<P>`. `ch22_where_user` already printed the book results. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch22_ext_struct_label` | silent wrong: param / `Array<Label>` printed `nil` on default and `0` on interpreter / WASM; concrete and `any` printed `B` |
| `ch22_ext_class_label` | silent wrong: param / `Array<Label>` printed `nil` on default and `0` on interpreter / WASM; concrete and `any` printed `B` |
| `ch22_ext_enum_label` | silent wrong: param / `any` / `Array<Label>` printed `nil` on default and `0` on interpreter / WASM; concrete printed `B` |
| `ch22_ext_named` | silent wrong: param / `Array<Named>` printed `nil` on default and `0` on interpreter / WASM; concrete and `any` printed `User(1)` |
| `ch22_ext_omit_default` | internal error `MIR016`: `Box().label()` unknown callee `Box_label` |

## After the extension conformance witness fix (release, three configs)

All 123 probes matched their `.expected` files on default, interpreter, and WASM. A type that adopts a protocol in an unconditional extension now installs protocol witnesses, so param / `any` / `Array<P>` dispatch print the extension method result. An extension conformance that omits a default method now inherits the default body, so concrete `Box().label()` no longer stops with `MIR016`. Declaration-site conformance, `ch22_where_user`, enum protocol defaults, and class / struct defaults stay green. `where`-gated extension conformances stay conditional and do not install an unconditional witness. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 baseline (release, before the extension declaration-order witness fix)

Public gates on the prior release binary stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 123 probes still matched on all three configs.

Type-before-extension conformance already dispatched through a param / `any` / `Array<P>`. Enum and data class extension-before-type already printed the method results. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch22_ext_before_named` | silent wrong: param / `Array<Named>` printed `nil` on default and `0` on interpreter / WASM; concrete and `any` printed `User(1)` |
| `ch22_ext_before_struct` | silent wrong on WASM: param / `Array<Label>` printed `0`; default and interpreter printed `B` |
| `ch22_ext_before_omit` | silent wrong on WASM: param / `Array<Label>` printed `0`; default and interpreter printed `L` |

## After the extension declaration-order witness fix (release, three configs)

All 126 probes matched their `.expected` files on default, interpreter, and WASM. An unconditional `extension T: P` now installs protocol witnesses even when the extension is written before the type, so the book-order `User` sample and struct param / `Array<P>` paths print the method or property result. An extension-before-type conformance that omits a default method still inherits the default body, and WASM param dispatch matches default and interpreter. Type-before-extension probes, declaration-site conformance, `ch22_where_user`, and enum protocol defaults stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 baseline (release, before the force-unwrap method-call fix)

Public gates on the prior release binary stayed green: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 126 probes still matched on all three configs.

Force-unwrap property reads already printed the book results (`x!.n`, `present!.count`). Optional-chain method calls and bind-then-call already printed `B`. `nil!.label()` already trapped with `R007`. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch02_bang_class` | silent wrong: printed `Box {}`, expected `B` |
| `ch02_bang_struct` | silent wrong: printed `Box {}`, expected `B` |
| `ch09_bang_enum` | silent wrong: printed `Kind.a`, expected `B` |
| `ch05_bang_dict` | silent wrong: printed `Box {}`, expected `B` |
| `ch04_bang_string` | silent wrong: printed `hi` / `hi`, expected `h` / `HI` |
| `ch05_bang_array` | silent wrong: printed `[1, 2]`, expected `true` |

## After the force-unwrap method-call fix (release, three configs)

All 132 probes matched their `.expected` files on default, interpreter, and WASM. A method call on a force-unwrapped receiver now emits on the join block after the nil check, so `x!.label()`, Dictionary `d["k"]!.label()`, String `!.substring` / `!.uppercased()`, and Array `!.contains` print the method result instead of the receiver. Void methods run, argument-taking methods keep their arguments, and `nil!.label()` still traps with `R007`. Property unwrap `x!.n` / `present!.count`, optional-chain `x?.label()`, and bind-then-call stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 subclass protocol redeclare inheritance (release, three configs)

Public gates stayed green before the subclass inherited-witness fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 132 probes still matched on all three configs. Force-unwrap `x!.label()` already printed `B`.

Concrete `B().label()` already printed the inherited method. A subclass that `override`s and redeclares already printed `B` through a param. A protocol default plus subclass redeclare already printed `L`. The parent type's own param / `any` / `Array<Label>` already printed `A`. A subclass that does not redeclare the protocol is still rejected with `S004` on `show(B())`. New probes:

| Probe | Prior result |
|-------|--------------|
| `ch14_sub_redecl` | silent wrong: default printed `nil` for param and `Array<Label>`; interpreter `R003`; WASM `W506` |
| `ch14_sub_redecl_get` | silent wrong: inherited computed `name` printed `nil` through a param and `Array<Named>` on default; interpreter `R003`; WASM `W506` |
| `ch14_sub_redecl_store` | silent wrong: inherited stored `name` printed `nil` through a param and `Array<Named>` on default; interpreter `R003`; WASM `W506` |
| `ch14_sub_redecl_multi` | silent wrong: param printed `nil` / `nil` on default; interpreter `R003`; WASM `W506` |
| `ch14_sub_redecl_3` | silent wrong: `C: B, Label` param and `Array<Label>` printed `nil` on default; interpreter `R003`; WASM `W506` |
| `ch14_sub_redecl_ov` | silent wrong: grandchild after `B` override printed `nil` through param and `Array<Label>` on default; interpreter `R003`; WASM `W506` |

`any Label` on these same programs already printed the inherited result. Public MIR for `B_init` already pointed `__vtable_label` at `A_label`, while `__witness_Label_label` was `ConstI32 -1` because `{B}_label` was missing.

## After the subclass inherited protocol-witness fix (release, three configs)

All 138 probes matched their `.expected` files on default, interpreter, and WASM. A subclass that redeclares a protocol and inherits the parent method or property now installs `__witness_P_*` from the resolved vtable slot or a stored-field getter, so param / `any` / `Array<P>` print the inherited result instead of `nil`. Interpreter and WASM no longer stop on witness index `-1`. Subclass `override`, protocol-default redeclare, parent conformance, and force-unwrap method probes stay green. A subclass that does not redeclare the protocol is still `S004`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 method default omission (release, three configs)

Public gates stayed green before the method default-omission fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 138 probes still matched on all three configs. Free-function `sum(a: 1)` / `greet(name: "SYX")` already padded the omitted default. `Server(host:)` init defaults already printed `localhost` / `8080`. Full-arity `sum(a: 1, b: 5)` already printed `6`. Subclass inherited protocol witnesses and force-unwrap method probes stayed green. Non-tail / middle default omission is still `S042`.

| Probe | Prior result |
|-------|--------------|
| `ch12_mdef_class` | silent wrong on default: printed `nil`, expected `3`; interpreter / WASM `R003` |
| `ch12_mdef_str` | silent wrong: printed `nil, SYX`, expected `Hello, SYX` |
| `ch12_mdef_struct` | internal error `MIR004` stack underflow |
| `ch09_mdef_enum` | internal error `MIR004` stack underflow |
| `ch22_mdef_ext` | internal error `MIR004` stack underflow |
| `ch12_mdef_static` | silent wrong: printed `2`, expected `3` |
| `ch14_mdef_inherit` | silent wrong on default: printed `nil`; interpreter / WASM `R003` |
| `ch14_mdef_ov` | silent wrong on default: printed `nil`; interpreter / WASM `R003` |
| `ch02_mdef_opt` | silent wrong on default: printed `nil`; interpreter `R003`; WASM printed `1` |

## After the method default-omission fix (release, three configs)

All 147 probes matched their `.expected` files on default, interpreter, and WASM. A method call that omits a trailing default argument now pads `{Type}_{method}` defaults before `Call` / `CallIndirect`, including inherited methods found on a superclass. Class instance, String-returning, struct, enum, extension, static, inherit / `override`, and optional-chain calls print the padded result instead of `nil`, `R003`, or `MIR004`. Optional-chain `x?.sum(a: 1)` prints `3`, and a nil receiver still prints `nil`. Full-arity method calls, free-function default omission, `init` default arguments, subclass inherited protocol witnesses, and force-unwrap method probes stay green. Non-tail / middle default omission is still `S042`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 inherited extension method (release, three configs)

Public gates stayed green before the inherited extension-method fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 147 probes still matched on all three configs. Parent `A().tag()` already printed `A`. A subclass already read a parent extension computed property. A parent-typed parameter `show(B())` already printed `A`. A subclass that defines its own `tag()` already printed `B`. Struct extension methods stayed green. Method default omission and subclass protocol witnesses stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch14_iext_sub` | internal error `MIR016`: unknown callee `B_tag` |
| `ch14_iext_upcast` | internal error `MIR016`: unknown callee `B_tag` |
| `ch14_iext_3` | internal error `MIR016`: unknown callee `C_tag` |
| `ch22_iext_mdef` | internal error `MIR016`: unknown callee `B_sum` |

## After the inherited extension-method fix (release, three configs)

All 151 probes matched their `.expected` files on default, interpreter, and WASM. A subclass, an upcast subclass, and a grandchild now call a parent extension method and print the declaring type result. `B().tag()` prints `A` instead of stopping on `MIR016` `B_tag`. An inherited extension method can omit a trailing default argument, so `B().sum(a: 1)` prints `3`. Optional-chain `b?.tag()` on a subclass also prints `A`, and a nil receiver still prints `nil`. Parent `A().tag()`, subclass extension computed properties, parent-typed parameters, subclass methods that override the extension name, struct extension methods, method default omission, and subclass protocol witnesses stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 protocol `is` / `as?` (release, three configs)

Public gates stayed green before the protocol cast fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 151 probes still matched on all three configs. `Dog() is Dog` already printed `true`. Existential `v is String` already printed `true`. `c as? City` from `any Describable` already printed `Beijing`. A non-conforming class already printed `false` for `is Label`. Inherited extension methods, method default omission, and subclass protocol witnesses stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch20_pis_class` | silent wrong: printed `false` / `true`, expected `true` / `true` |
| `ch20_pis_exist` | silent wrong: printed `false` / `true` / `Box`, expected `true` / `true` / `Box` |
| `ch20_pis_struct` | silent wrong: printed `false` / `true` / `false` / `true` |
| `ch20_pis_enum` | silent wrong: printed `false` / `true`, expected `true` / `true` |
| `ch20_pis_sub` | silent wrong: printed `false` / `true` / `false` |
| `ch20_pis_ext` | silent wrong: printed `false`, expected `true` |
| `ch20_pas_q` | silent wrong: printed `no` / `no`, expected `Box` / `Box` |
| `ch20_pas_bang` | runtime `R003`: `Cast to 'Label' failed` |
| `ch20_pis_neg` | pass: printed `false` / `no` |

## After the protocol `is` / `as?` fix (release, three configs)

All 160 probes matched their `.expected` files on default, interpreter, and WASM. A conforming class, struct, enum, existential, extension conformance, and subclass that inherits a parent conformance now answer `is Label` with `true`. `as? Label` keeps the value and `as! Label` no longer reports `R003` for a conforming receiver. A non-conforming value still prints `false`, `as?` still fails, and `as!` still reports `R003`. Class `is`, existential `v is String`, `c as? City`, inherited extension methods, method default omission, and subclass protocol witnesses stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 nested struct copy isolation (release, three configs)

Public gates stayed green before the nested struct copy-isolation fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 160 probes still matched on all three configs. Top-level SEM-STRUCT `q.x = 9` already printed `1` / `9`. Whole-field replace `b.inner = Inner(x: 9)` already printed `1` / `9`. A struct `Array` field `append` on a copy already printed `1` / `2`. Class assignment still shared `4` / `4`. `let a; a.inner.x = 9` stayed `S060`. Protocol `is` / `as?` stayed green. A class that holds a struct, and a struct taken out of a Dictionary, already isolated a later copy write.

| Probe | Prior result |
|-------|--------------|
| `ch10_nest_copy` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_nest3_copy` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_arr_elem_copy` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_mut_copy` | silent wrong: printed `2` / `2`, expected `1` / `2` |

## After the nested struct copy-isolation fix (release, three configs)

All 164 probes matched their `.expected` files on default, interpreter, and WASM. After `var b = a`, a nested field write, a three-level nested write, an `Array<Struct>` element field write, and a nested `mutating` call now change only the copy. `ch10_nest_copy`, `ch10_nest3_copy`, and `ch10_arr_elem_copy` print `1` / `9`. `ch10_mut_copy` prints `1` / `2`. Top-level SEM-STRUCT, whole-field replace, class sharing, `S060`, Dictionary extract isolation, protocol `is` / `as?`, and the prior 160 probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 store and nested-type copy isolation (release, three configs)

Public gates stayed green before the store / nested-type copy-isolation fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 164 probes still matched on all three configs. Top-level SEM-STRUCT `q.x = 9` already printed `1` / `9`. Nested field write `b.inner.x = 9` and ident mutating `b.bump()` already isolated the copy. Class assignment still shared `4` / `4`. A class stored in an Array still shared `4` / `4`. Nested struct copy isolation, protocol `is` / `as?`, and `S060` stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch21_nest_assign` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch21_nest_annot` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_field_store` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_arr_store` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_arr_append` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch10_nest_mut` | silent wrong: printed `2` / `2`, expected `1` / `2` |
| `ch10_arr_mut` | silent wrong: printed `2` / `2`, expected `1` / `2` |
| `ch10_bump_inner` | silent wrong: printed `2` / `2`, expected `1` / `2` |

## After the store and nested-type copy-isolation fix (release, three configs)

All 172 probes matched their `.expected` files on default, interpreter, and WASM. Nested type assignment `var b = a` now copies `Outer.Inner`, including an annotated binding, and a later field write prints `1` / `9`. Storing a struct into another struct field, an Array literal, or `append` copies the value, so a later source write leaves the container at `1`. After a copy, `c.inner.bump()`, `b[0].bump()`, and `c.bumpInner()` change only the copy and print `1` / `2`. Top-level SEM-STRUCT, the prior nested field-write probes, class sharing, class Array sharing, `S060`, protocol Array boxes, and the prior 164 probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 force-unwrap and nested path writeback (release, three configs)

Public gates stayed green before the force-unwrap / nested path writeback fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 172 probes still matched on all three configs. One-level `b.items[0] = 9` already printed `1` / `9`. Dictionary field write `d["k"].x = 9` already printed `9`. Single-property KeyPath set `p[keyPath: \Point.x] = 9` already printed `9`. Extract-then-write `var p = o!; p.x = 9` already isolated the copy and printed `1` / `9`. Store and nested-type copy isolation, class sharing, and `S060` stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch03_bang_field` | silent wrong: printed `1`, expected `9` |
| `ch10_bang_class_field` | silent wrong: printed `1`, expected `9` |
| `ch05_bang_dict_field` | silent wrong: printed `1`, expected `9` |
| `ch10_nest_idx` | silent wrong: printed `1`, expected `9` |
| `ch10_nest_idx_copy` | silent wrong: printed `1` / `1`, expected `1` / `9` |
| `ch13_kp_nest_set` | silent wrong: printed `1`, expected `9` |
| `ch13_kp_nest_copy` | silent wrong: printed `1` / `1`, expected `1` / `9` |

## After the force-unwrap and nested path writeback fix (release, three configs)

All 179 probes matched their `.expected` files on default, interpreter, and WASM. Force-unwrap field writes `o!.x = 9` now print `9` for struct, class, and Dictionary subscript receivers. Nested field array index write `inner.items[0] = 9` prints `9`, and after a copy the original stays `1` while the copy prints `9`. Nested KeyPath set `\Box.inner.x` prints `9`, and after a copy the original stays `1`. One-level `b.items[0] = 9`, Dictionary field write without bang, single-property KeyPath set, extract-then-write isolation, store and nested-type copy isolation, class sharing, `S060`, and the prior 172 probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 remaining value isolation (release, three configs)

Public gates stayed green before the remaining-value-isolation fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 179 probes still matched on all three configs. `append` / index-write CoW already isolated the copy. Array literal store, field store, extract-then-write, class Dictionary / Array index store sharing, one-level `z.items.append(2)`, force-unwrap writeback, and `S060` stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch05_pop_cow` | silent wrong: printed `[1]` / `[1]`, expected `[1, 2]` / `[1]` |
| `ch05_remove_cow` | silent wrong: printed `[10, 30]` / `[10, 30]`, expected `[10, 20, 30]` / `[10, 30]` |
| `ch10_pop_field` | silent wrong: printed `[1]` / `[1]`, expected `[1, 2]` / `[1]` |
| `ch10_remove_field` | silent wrong: printed `[20, 30]` / `[20, 30]`, expected `[10, 20, 30]` / `[20, 30]` |
| `ch10_nest_pop` | silent wrong: printed `[1]` / `[1]`, expected `[1, 2]` / `[1]` |
| `ch10_nest_append` | silent wrong: printed `[1, 2]` / `[1, 2]`, expected `[1]` / `[1, 2]` |
| `ch05_dict_store` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch05_arr_idx_store` | silent wrong: printed `9` / `9`, expected `1` / `9` |
| `ch03_opt_store` | silent wrong: printed `9` / `9`, expected `1` / `9` |

## After the remaining value-isolation fix (release, three configs)

All 188 probes matched their `.expected` files on default, interpreter, and WASM. `var b = a; b.popLast()` now prints `[1, 2]` for `a` and `[1]` for `b`, and `remove(at:)` keeps the original similarly. Field and nested-field `popLast` / `remove(at:)` / `append` after a copy change only the copy. Storing a struct into a Dictionary subscript, an Array index, or an Optional wrap keeps the container or Optional at `1` after the source becomes `9`. Class stores into a Dictionary or Array index still share `9` / `9`. `append` / index-write CoW, Array literal and field stores, extract-then-write isolation, force-unwrap writeback, `S060`, and the prior 179 probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 remaining collection writeback and stores (release, three configs)

Public gates stayed green before the remaining collection writeback and store fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 188 probes still matched on all three configs. SEM-ARRAY `append`, SEM-STRUCT, Dictionary subscript copy-on-write, Set `insert` on an Ident, Array literal / `append` / index stores of a struct, Optional wrap, field stores, extract-then-append isolation, class sharing, and `S060` stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch05_dict_rm` | silent wrong on default JIT: printed `true` and `count` stayed `1`; interpreter and WASM already shortened |
| `ch05_dict_rm_cow` | silent wrong: interpreter shortened both dictionaries; default JIT left both at `2` |
| `ch05_set_ins` | silent wrong: insert grew the set, return printed `nil`, expected `true` |
| `ch05_set_rm` | silent wrong: set shortened, return printed `[1]`, expected `true` |
| `ch05_set_rm_cow` | silent wrong: both sets shortened after the copy |
| `ch10_field_set_ins` | silent wrong: return printed `nil`, `count` stayed `1` |
| `ch10_field_dict_rm` | silent wrong on default JIT: field dictionary did not shorten |
| `ch05_rows_append` | silent wrong: printed `[1]`, expected `[1, 2]` |
| `ch05_rows_pop_cow` | silent wrong: after the copy both rows were `[1]` |
| `ch03_bang_append` | silent wrong: Optional stayed `[1]` after `o!.append(2)` |
| `ch03_bang_idx` | silent wrong: printed the whole `[1, 2]` |
| `ch05_dict_lit_store` | silent wrong: dictionary and source both printed `9` |
| `ch05_set_lit_store` | silent wrong: set kept the later source value |
| `ch07_tuple_store` | silent wrong: `t.0.x` became `9` with the source |
| `ch09_enum_payload` | silent wrong: payload became `9` with the source |
| `ch05_dict_copy_field` | silent wrong: `d` and `e` both printed `9` |
| `ch10_mut_pop` | silent wrong: original and copy both shortened |

## After the remaining collection writeback and store fix (release, three configs)

All 205 probes matched their `.expected` files on default, interpreter, and WASM. Unique Dictionary `remove` shortens on all three configs, and a copy keeps the original. Set `insert` / `remove` return `Bool`, and a copy keeps the original. Field Set `insert`, field Dictionary `remove`, `rows[0].append`, force-unwrap `append` / index write, and mutating `items.popLast()` write the updated collection back. Dictionary / Set literals, tuples, and enum payloads store a copy of a struct, so a later source write leaves the container at `1`. Class stores still share. SEM-ARRAY, SEM-STRUCT, `append` copy-on-write, unwrap writeback, `S060`, and the prior 188 probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 unwrap subscript, nested Dictionary write, struct `self =`, and existential copy (release, three configs)

Public gates stayed green before the unwrap-index and nested Dictionary writeback fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 205 probes still matched on all three configs. `o![0] = 9` writeback, ident Array / Dictionary / String index reads, nested Dictionary read `d["k"]["x"]`, enum whole-value `self =`, class existential sharing, SEM-ARRAY / SEM-STRUCT, and `S060` stayed green.

| Probe | Prior result |
|-------|--------------|
| `ch03_unwrap_arr_read` | silent wrong: printed `[1, 2]`, expected `1` |
| `ch03_unwrap_dict_read` | silent wrong: printed `[k: 1]`, expected `1` |
| `ch03_unwrap_str_read` | silent wrong: printed `ab`, expected `a` |
| `ch10_field_unwrap_idx` | silent wrong: printed `[4, 5]` and `[k: 1]`, expected `4` and `1` |
| `ch05_nest_dict_set` | silent wrong: after `d["k"]["x"] = 9` printed `[x: 1]`, expected `9` |
| `ch05_nest_dict_cow` | silent wrong: after the copy both sides printed `1` |
| `ch05_rows_dict_set` | silent wrong: after `rows[0]["k"] = 9` printed `1` |
| `ch12_struct_self` | silent wrong: after mutating `self = Point(x: 0)` printed `1` |
| `ch12_struct_self_copy` | silent wrong: after the copy both sides printed `1` |
| `ch23_exist_struct_copy` | silent wrong: after `u.n = "b"` both `x.name()` and `u.name()` printed `b` |

## After the unwrap subscript, nested Dictionary write, struct `self =`, and existential copy fix (release, three configs)

All 215 probes matched their `.expected` files on default, interpreter, and WASM. Force-unwrap index reads `o![0]`, `o!["k"]`, `s![0]`, and field `items![0]` / `map!["k"]` print the element. Nested Dictionary writes `d["k"]["x"] = 9` and `rows[0]["k"] = 9` update the outer binding, and a Dictionary copy keeps the original. Struct mutating `self =` writes the new value back, and a copy keeps the original. Boxing a value struct as `any P` copies first, so a later source write leaves the box at the old value. Class existential boxing still shares. The 205 prior probes, `o![0] = 9` writeback, ident index reads, enum whole-value `self =`, SEM-ARRAY / SEM-STRUCT, and `S060` stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 omitted-`main` global bindings (release, three configs)

Public gates stayed green before the omitted-`main` global-binding fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 215 probes still matched on all three configs. The same programs wrapped in `func main()` already printed the language values. Ident Array / Dictionary index reads, nested Dictionary write `d["k"]["x"] = 9`, force-unwrap read `o![0]`, class sharing, KeyPath subscript write, SEM-ARRAY, and `S060` stayed green. Top-level `o![0] = 9` still rejected with `R007`.

| Probe | Prior result |
|-------|--------------|
| `ch13_kp_gbind` | silent wrong: default / interpreter printed `nil`, WASM printed `[1, 2, 3]`, expected `1` |
| `ch13_kp_gprop` | silent wrong: default / interpreter printed `nil`, WASM printed `Person(name: Alice)`, expected `Alice` |
| `ch13_kp_gopt` | silent wrong: default / interpreter printed `nil`, WASM printed `Box(value: 42)`, expected `42` |
| `ch10_gstruct_copy` | silent wrong: after `q.x = 9` both sides printed `9` |
| `ch23_gexist_copy` | silent wrong: after `u.n = "b"` both `x.name()` and `u.name()` printed `b` |
| `ch12_gstruct_self` | silent wrong: after mutating `self = Point(x: 0)` printed `1` |
| `ch09_genum_self` | silent wrong: after mutating `self = .b` printed `E.a` |
| `ch05_garr_append` | silent wrong: after `append(2)` printed `[1]` |
| `ch13_gsub` | silent wrong: default printed `0` / `0`, interpreter printed the `Bag`, WASM printed `nil` / `nil` |
| `ch16_gdeinit` | silent wrong: printed `in` and omitted `d` |

## After the omitted-`main` global-binding fix (release, three configs)

All 225 probes matched their `.expected` files on default, interpreter, and WASM. Bound KeyPath apply on a top-level `let` prints the element or property. Top-level struct assignment and `any P` boxing copy first, so a later write leaves the other side at the old value. Struct and enum mutating `self =`, Array `append`, and custom subscript set write back to the global. A top-level class `deinit` prints at script end. The 215 prior probes, `main`-local KeyPath / SEM-STRUCT / existential copy / mutating / `append` / subscript / `deinit`, ident index, nested Dictionary write, class sharing, SEM-ARRAY, and `S060` stay green. Top-level `o![0] = 9` now prints `9`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 omitted-`main` observers and top-level `let` S060 (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 225 probes still matched on all three configs. The same observer and `@Published` programs wrapped in `func main()` already printed the language values. `init` assignment stayed silent. `static var` observers already printed `7` / `0` with `main` omitted. Top-level `var xs = [1]; xs.append(2)` printed `[1, 2]`. A top-level `let` class field write printed `2`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers stayed: `case let` `P001`, named function as a value `S004`, inherited `static` `MIR016`, non-tail default omission `S042`, `Array.insert` `S002`, optional-chain subscript `P001`.

| Probe | Prior result |
|-------|--------------|
| `ch11_gobs` | silent wrong: printed `b` and omitted `will` / `did` |
| `ch11_gobs_old` | internal error `MIR011` `StoreLocal(0)` in `main` |
| `ch11_gobs_inherit` | silent wrong: printed `b` and omitted `will` / `did` |
| `ch11_gpublished` | silent wrong: printed `3` and omitted `published:value` |

Omitted-`main` top-level `let` writes are diagnostics, so they stay in the semantic S060 nails rather than these stdout probes. Before the fix, omitted-`main` `let xs = [1]; xs.append(2)` printed `[1, 2]`, `xs[0] = 9` printed `[9]`, and `let p = P(x: 1); p.x = 2` printed `2`. The same programs wrapped in `func main()` were already `S060`.

## After the omitted-`main` observer and top-level `let` S060 fix (release, three configs)

All 229 probes matched their `.expected` files on default, interpreter, and WASM. Omitted-`main` instance `willSet` / `didSet` print `will` / `did` / `b`. `oldValue` / `newValue` print `b` / `a`, and `MIR011` is gone. A subclass instance writing an inherited field fires the superclass observer. `@Published` prints `published:value` before `3`. `init` assignment stays silent, and omitted-`main` `static var` observers still print `7` / `0`. Top-level `let` `append`, subscript write, and struct field write are `S060`. Top-level `var` writes still run, and a top-level `let` class field write still prints `2`. The 225 prior probes, wrapped-`main` observers, G9 `S024`, and omitted-`main` global KeyPath / copy / `deinit` probes stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 mixed-width integer widen and omitted-`main` fixed-width compound assignment (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 229 probes still matched on all three configs. Same-width `100i8 + 100i8` printed `-56` and `120i8 + 10i8` printed `-126`. `10 + 120i8` printed `130`. Omitted-`main` `let a: Int8 = 120; print(a + 10)` printed `130`. Small `1i8 + 100` printed `101`. The same compound programs wrapped in `func main()` already printed the wrapping values. Platform `Int` `+=` stayed `3`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers stayed: `case let` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, `Array.insert` `S002`, optional-chain subscript `P001`. Omitted-`main` class overwrite still skips the old instance `deinit`. Field `Int8` `+=` inside `main` printed `130` on default and `-126` on interpreter / WASM.

| Probe | Prior result |
|-------|--------------|
| `ch03_i8_widen` | silent wrong: interpreter / WASM printed `-126` / `-16` / `116`, expected `130` / `240` / `-140` |
| `ch03_i16_widen` | silent wrong: interpreter / WASM printed `-32766`, expected `32770` |
| `ch03_fn_widen` | silent wrong: interpreter / WASM printed `-126` / `-16` / `-126`, expected `130` / `240` / `130` |
| `ch03_gi8_ca` | silent wrong: printed `130` / `-140` / `200` / `128`, expected `-126` / `116` / `-56` / `-128` |
| `ch03_gu8_ca` | silent wrong: printed `260`, expected `4` |
| `ch03_gi16_ca` | silent wrong: printed `32770`, expected `-32766` |
| `ch03_gi8_shl` | silent wrong: WASM printed `128`, expected `-128` |
| `ch03_gi8_suf` | silent wrong: WASM printed `130`, expected `-126` |

## After the mixed-width integer widen and omitted-`main` fixed-width compound assignment fix (release, three configs)

All 237 probes matched their `.expected` files on default, interpreter, and WASM. Function-local `Int8` plus unsuffixed `Int` prints `130` / `240` / `-140`. Function-local `Int16` `32760 + 10` prints `32770`. An ordinary function local and a closure capture of the same local print the widened values. Omitted-`main` `Int8` `+=` / `-=` / `*=` / `/=` print `-126` / `116` / `-56` / `-128`. Omitted-`main` `UInt8` `250 += 10` prints `4`. Omitted-`main` `Int16` `32760 += 10` prints `-32766`. Omitted-`main` `Int8` `<<=` prints `-128`, and omitted-`main` `+= 10i8` prints `-126`. Same-width `Int8` wrap, `10 + 120i8`, omitted-`main` mixed add, wrapped-`main` compound assignment, `ch03_int8_shl`, the 229 prior probes, G9 `S024`, and omitted-`main` observer / S060 probes stay green. Field `Int8` `+=` inside `main` now prints `130` on all three configs. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 same-sign integer narrowing OOR (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 237 probes still matched on all three configs. In-range narrowing `Int` `8` → `Int8` printed `8` both wrapped in `main` and with `main` omitted. `n as? Int8` with `n = 128` printed `nil`. Function-local `var x: Int8 = 120; x += 10` printed `-126`. Function-local `Int8 + Int` printed `130`. Field `Int8` `<<=` printed `-128`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers stayed: `case let` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, `Array.insert` `S002`, optional-chain subscript `P001`. Omitted-`main` class overwrite still skips the old instance `deinit`. Block-scope `deinit` in `if true { let c = C() }` still omitted `d`.

Same-sign narrowing OOR is a diagnostic, so those programs stay in the driver R003 nails rather than these stdout probes.

| Form | Prior result |
|------|--------------|
| wrapped-`main` `let a: Int = 128; let b: Int8 = a` | default printed `-128`; interpreter / WASM `R003` |
| wrapped-`main` `n as Int8` / `n as Int16` / `UInt` `300` → `UInt8` | default printed `-128` / `-25536` / `44`; interpreter / WASM `R003` |
| wrapped-`main` `x = a` and `x = x + 10` with `Int8` | default printed `-126`; interpreter / WASM `R003` |
| omitted-`main` `let b: Int8 = a` with `a = 128`, and `Int16` `40000` | all three configs printed `128` / `40000` |
| field / nested field / `static var` store of `Int` `130` into `Int8` | all three configs printed `130` |
| `UInt8` field store of `UInt` `300` | all three configs printed `300` |
| field `s.n = s.n + 10`, `s.n += 10`, mutating `self.n += 10`, class method `self.n += 10` | all three configs printed `130` |
| `func f() -> Int8 { return a }` with `a = 128` | all three configs printed `128` |
| `func f(x: Int8)` called as `f(x: a)` with `a = 128` | all three configs printed `128` |

## After the same-sign integer narrowing OOR fix (release, three configs)

The public narrowing programs above now raise `R003` on default, interpreter, and WASM, and they stop before later `print`. In-range `Int` `8` → `Int8` still prints `8` wrapped in `main`, with `main` omitted, and on a field store. `n as? Int8` with `n = 128` still prints `nil`. Function-local `var x: Int8 = 120; x += 10` still prints `-126`. Function-local `Int8 + Int` still prints `130`. Field `Int8` `<<=` still prints `-128`. The 237 prior probes, G9 `S024`, and omitted-`main` observer / S060 probes stay green. Field `Int8` `+=` of a widened `130` is now `R003`. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 `try!` failure (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 237 probes still matched on all three configs. `try! ok()` printed `7`. `try? boom()` and `boom()?` printed `nil` and continued. Force-unwrap of `nil` stayed `R007`. In-range narrowing printed `8`. `n as? Int8` with `n = 128` printed `nil`. Local `Int8 += 10` printed `-126`. Local `Int8 + Int` printed `130`. Field `Int8` `<<=` printed `-128`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers stayed: `case let` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, `Array.insert` `S002`, optional-chain subscript `P001`. Remaining collection / Optional / enum-payload narrowing still left the out-of-range integer. KeyPath `Int8` stores still diverged. Omitted-`main` class overwrite still skipped the old instance `deinit`. Block-scope `deinit` in `if true { let c = C() }` still omitted `d`. An outer method that returns unqualified `Inner` and then calls `.value()` stayed `MIR090`.

`try!` failure is a diagnostic, so those programs stay in the driver R007 nails rather than these stdout probes.

| Form | Prior result |
|------|--------------|
| `print(try! boom()); print("after")` wrapped in `main` | all three configs printed `nil` and `after` |
| omitted-`main` `print(try! boom()); print("after")` | all three configs printed `nil` and `after` |
| `let x: Int = try! boom(); print(x); print("after")` | all three configs printed `nil` and `after` |
| `do { print(try! boom()) } catch { print("caught") }; print("after")` | all three configs printed `nil` and `after` |

## After the `try!` failure R007 fix (release, three configs)

The public `try!` failure programs above now raise `R007` on default, interpreter, and WASM, and they stop before later `print`. `do` / `catch` does not print `caught` or `after`. `try! ok()` still prints `7`. Appendix C `try_bang.sy` still prints `3`. `try? boom()` and `boom()?` still print `nil` and `after`. Force-unwrap of `nil` stays `R007`. In-range narrowing printed `8`. `n as? Int8` with `n = 128` printed `nil`. Local `Int8 += 10` printed `-126`. Local `Int8 + Int` printed `130`. Field `Int8` `<<=` printed `-128`. Wrapped-`main` and omitted-`main` narrowing OOR stayed `R003`. The 237 prior probes and G9 `S024` stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 remaining same-sign narrowing OOR (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 237 probes still matched on all three configs. In-range `Array<Int8> = [8]` printed `[8]`. Direct `let b: Int8 = a` with `a = 128` stayed `R003`. Named function and method `Int8` arguments stayed `R003`. `a as Int8` then `Int8?` stayed `R003`. `try! boom()` stayed `R007`. `n as? Int8` with `n = 128` printed `nil`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers stayed: `case let` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, `Array.insert` `S002`, optional-chain subscript `P001`. Omitted-`main` class overwrite still skips the old instance `deinit`. Block-scope `deinit` in `if true { let c = C() }` still omitted `d`. An outer method that returns unqualified `Inner` and then calls `.value()` stayed `MIR090`.

Remaining collection / Optional / enum-payload / tuple / closure / KeyPath narrowing OOR is a diagnostic, so those programs stay in the driver R003 nails rather than these stdout probes.

| Form | Prior result |
|------|--------------|
| `let xs: Array<Int8> = [a]` with `a = 128`, wrapped in `main` and omitted | all three configs printed `[128]` and `after` |
| `xs.append(a)` / `xs[0] = a` / field `s.xs[0] = a` with `a = 128` | all three configs printed `[128]` and `after` |
| `Dictionary<String, Int8>` write of `a = 128` | all three configs printed `128` and `after` |
| `Set<Int8>.insert(a)` with `a = 128` | all three configs printed `true` and `after` |
| `let x: Int8? = a` and `return a` as `Int8?` with `a = 128` | all three configs printed `128` and `after` |
| `E.n(a)` with `a = 128` | all three configs printed `E.n(_0: 128)` and `after` |
| `t.0 = a` on `(Int8, Int)` with `a = 128` | all three configs printed `128` and `after` |
| `(Int8) -> Int8` argument `a = 128` | all three configs printed `128` and `after` |
| KeyPath `b[keyPath: \Box.n] = a` into `Int8` | default JIT `R003` with `33554432` even for in-range `8`; interpreter / WASM printed `8` in range and `128` plus `after` out of range |

## After the remaining same-sign narrowing OOR fix (release, three configs)

The public remaining narrowing programs above now raise `R003` on default, interpreter, and WASM, and they stop before later `print`. In-range `Array<Int8> = [8]` still prints `[8]`. In-range KeyPath `Int8` store still prints `8` on all three configs. Direct `let b: Int8 = a` with `a = 128` stays `R003`. Named function and method `Int8` arguments stay `R003`. `a as Int8` then `Int8?` stays `R003`. `n as? Int8` with `n = 128` still prints `nil`. Local `Int8 += 10` still prints `-126`. Local `Int8 + Int` still prints `130`. `try! boom()` stays `R007`. `try? boom()` and `boom()?` still print `nil` and `after`. The 237 prior probes and G9 `S024` stay green. That does not close holdout generalization. These probes are public book forms. They are not the independent holdout.

## Wave 0 block-scope and omitted-`main` overwrite `deinit` (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 237 probes still matched on all three configs. Function-return `demo()` still printed `in` / `d` / `after`. A block that `return c` still printed `1` / `after` / `d`. `ch16_deinit_override` still printed `use d` / `derived` / `base`. `ch16_gdeinit` still printed `in` / `d`. Wrapped-`main` `var c = C("a"); c = C("b"); print("in")` already printed `d:a` / `in` / `d:b`. In-range `Array<Int8> = [8]` printed `[8]`. Remaining collection narrowing OOR stayed `R003`. `try! boom()` stayed `R007`. `try? boom()` printed `nil` and `after`. G9 class-method `FileHandle.open` stayed `S024`. Chapter 7 `apply` printed `8`. Associated-value `@Equatable` printed `true` / `false` / `false`. One-level recursive `Tree` printed `3`. `switch` `where` printed `3`. Qualified `Outer.Inner` return then `.value()` printed `7`. Honest leftovers: `if case ... where` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, nested function capture `S002`, `Array.insert` `S002`, unqualified `Inner` return then `.value()` `MIR090`. The book `case let` fence printed `even: 4`. An outer method that returns unqualified `Inner` stayed `MIR090`.

Stdout-observable `deinit` programs still disagreed with chapter 16. Those programs are now public probes. Expected files follow the language: `d` runs when the local leaves the block or when the omitted-`main` binding is overwritten.

| Form | Prior result |
|------|--------------|
| omitted-`main` `var c = C("a"); c = C("b"); print("in")` | all three configs printed `in` / `d:b` |
| omitted-`main` actor overwrite | all three configs printed `in` / `d:b` |
| `if true { let c = C() }; print("after")` wrapped and omitted | all three configs printed `after` |
| `else` block local class | all three configs printed `after` |
| nested `if` local class | all three configs printed `mid` / `after` |
| bare `{ let c = C() }; print("after")` | all three configs printed `after` |
| `while i < 2 { let c = C() }; print("after")` | all three configs printed `after` / `d` |
| `for` / `repeat` two iterations with a body local class | all three configs printed `after` / `d` |
| `switch` case local class | all three configs printed `case` / `after` / `d` |
| `while` body `let c = C(); break` | all three configs printed `after` / `d` |

## After the block-scope and omitted-`main` overwrite `deinit` fix (release, three configs)

The public `deinit` programs above now match chapter 16 on default, interpreter, and WASM. Leaving `if` / `else` / nested `if` / `{ }` / `while` / `for` / `repeat` / `switch` runs `d` at the scope exit, and a two-iteration loop prints `d` twice before `after`. `break` prints `d` before `after`. Omitted-`main` class and actor overwrite print `d:a` / `in` / `d:b`, matching the same program wrapped in `func main()`. Function-return `demo()` still prints `in` / `d` / `after`. A block that `return c` still prints `1` / `after` / `d`. `ch16_deinit_override` still prints `use d` / `derived` / `base`. `ch16_gdeinit` still prints `in` / `d`. Remaining collection narrowing OOR stays `R003`. In-range `Array<Int8> = [8]` still prints `[8]`. `try! boom()` stays `R007`. `try? boom()` still prints `nil` and `after`. G9 `S024` stays. The 237 prior probes plus the 12 new chapter 16 probes match on all three configs. Holdout pass counts and silent wrong stayed flat. That does not close M22. These probes are public book forms. They are not the independent holdout.

## Wave 0 `return expr` and `throw` `deinit` (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 249 probes still matched on all three configs. Bare `return` still printed `in` / `d` / `after`. Two locals then bare `return` printed `in` / `d:a` / `d:b` / `after`. Function-end `demo()` still printed `in` / `d` / `after`. A block that `return c` still printed `1` / `after` / `d`. `ch16_if_deinit` still printed `d` / `after`. `ch16_omit_ow` still printed `d:a` / `in` / `d:b`. `ch16_while_deinit` still printed `d` / `d` / `after`. Remaining collection narrowing OOR stayed `R003`. `try! boom()` stayed `R007`. `try? boom()` printed `nil` and `after`. G9 class-method `FileHandle.open` stayed `S024`. Honest leftovers: `if case ... where` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, nested function capture `S002`, `Array.insert` `S002`. An outer method that returns unqualified `Inner` and then calls `.value()` stayed `MIR090`. `if let c = x` still printed `got` / `after` / `d` / `d`. A `-> Int` function with an unreachable `return` and a fallthrough end printed `in` / `mid` / `d` / `0` / `after` on the default JIT and `in` / `mid` / `d` / `nil` / `after` on the interpreter and WASM.

Stdout-observable `deinit` programs still disagreed with chapter 16. Those programs are now public probes. Expected files follow the language: `d` runs when `return expr` or `throw` leaves the function, and a returned instance stays live.

| Form | Prior result |
|------|--------------|
| `func demo() -> Int { let c = C(); print("in"); return 1 }` | all three configs printed `in` / `1` / `after` |
| two locals then `return 1` | all three configs printed `in` / `1` / `after` |
| `return keep` with another local `drop` | all three configs printed `in` / `after` / `d:keep` |
| class method `demo() -> Int` then `return 1` | all three configs printed `in` / `1` / `after` |
| `throws` function `let c = C(); print("in"); throw "x"` caught by the caller | all three configs printed `in` / `caught` / `after` |
| actor local then `return 1` | all three configs printed `in` / `1` / `after` |

## After the `return expr` and `throw` `deinit` fix (release, three configs)

The public `deinit` programs above now match chapter 16 on default, interpreter, and WASM. `return 1` prints `in` / `d` / `1` / `after`. Two locals then `return 1` print `in` / `d:a` / `d:b` / `1` / `after`, matching bare `return` order. `return keep` prints `in` / `d:drop` / `after` / `d:keep`. A class method `return 1` and an actor local `return 1` both print `d` before the returned integer. A caught `throw` prints `in` / `d` / `caught` / `after`. Bare `return` still prints `in` / `d` / `after`. A block that `return c` still prints `1` / `after` / `d`. `ch16_deinit_override` still prints `use d` / `derived` / `base`. `ch16_gdeinit` still prints `in` / `d`. Remaining collection narrowing OOR stays `R003`. In-range `Array<Int8> = [8]` still prints `[8]`. `try! boom()` stays `R007`. `try? boom()` still prints `nil` and `after`. G9 `S024` stays. The 249 prior probes plus the 6 new chapter 16 probes match on all three configs. Holdout pass counts and silent wrong stayed flat. That does not close M22. These probes are public book forms. They are not the independent holdout.

## Wave 0 `if let` and `guard let` class `deinit` (release, three configs)

Public gates stayed green before this fix: corpus default and interpreter `passed=84 failed=0` with `backend_diverge=0`; conformance 79/79 and appendix C 105/105 on default, interpreter, and WASM, all with `wrong_value=0`. The existing 255 probes still matched on all three configs. `return 1` still printed `in` / `d` / `1` / `after`. `return keep` still printed `in` / `d:drop` / `after` / `d:keep`. A caught `throw` still printed `in` / `d` / `caught` / `after`. `ch16_if_deinit` still printed `d` / `after`. `ch16_gdeinit` still printed `in` / `d`. `ch16_deinit_override` still printed `use d` / `derived` / `base`. Remaining collection narrowing OOR stayed `R003`. `try! boom()` stayed `R007`. `try? boom()` printed `nil` and `after`. G9 class-method `FileHandle.open` stayed `S024`. Chapter 7 `apply` printed `8`. One-level recursive `Tree` printed `3`. Qualified `Outer.Inner` return then `.value()` printed `7`. Honest leftovers: `if case ... where` `P001`, named function as a value `S024`, inherited `static` `MIR016`, non-tail default omission `S042`, nested function capture `S002`, `Array.insert` `S002`. An outer method that returns unqualified `Inner` and then calls `.value()` stayed `MIR090`. Same-function `do { throw "x" } catch` still did not print `caught`. A `-> Int` function with an unreachable `return` and a fallthrough end printed `in` / `mid` / `d` / `0` / `after` on the default JIT and `in` / `mid` / `d` / `nil` / `after` on the interpreter and WASM. Omitted-`main` `let x: C? = C(); if let c = x` already printed `got` / `after` / `d`. `guard let c = make()` already printed `got` / `d` / `after`. `let x: C? = nil` alone already printed `after`.

Stdout-observable `if let` / `guard let` `deinit` programs still disagreed with chapter 16. Those programs are now public probes. Expected files follow the language: a live Optional unwrap is an alias and deinits once when the last owner leaves; a temporary Optional is the unique owner and deinits when leaving `if let`; a `nil` path does not run `deinit`; `return c` keeps the returned instance live.

| Form | Prior result |
|------|--------------|
| `let x: C? = C(); if let c = x { print("got") }; print("after")` | all three configs printed `got` / `after` / `d` / `d` |
| unwrap the same live Optional twice, then `after` | all three configs printed `7` / `7` / `after` / `d` / `d` |
| `if true { let x: C? = C(); if let c = x { print("got") }; print("inner") }; print("after")` | all three configs printed `got` / `inner` / `d` / `d` / `after` |
| `if let c = make()` with `make() -> C?` | all three configs printed `got` / `after` / `d` |
| `let x: C? = nil; if let c = x { ... } else { print("nil") }; print("after")` | all three configs printed `nil` / `after` / `d` |
| `guard let c = x` with live `x`, then `print("got")` | all three configs printed `got` / `d` / `d` / `after` |
| `guard let c = x` with `x` `nil` and `else { print("nil"); return }` | all three configs printed `nil` / `d` / `after` |
| `if let c = x { return c }` then caller `print(y.n())` | all three configs printed `d` / `4` / `after` / `d` |

## After the `if let` and `guard let` class `deinit` fix (release, three configs)

The public `if let` / `guard let` `deinit` programs above now match chapter 16 on default, interpreter, and WASM. A live Optional unwrap prints one `d` when the last owner leaves. Two unwraps of the same Optional still print one `d`. A live unwrap inside a block prints `d` when the Optional leaves that block. A temporary Optional prints `d` when leaving `if let`, before `after`. A `nil` `if let` or `guard let` prints no `d`. `if let c = x { return c }` prints `4` / `after` / `d`. `return 1` still prints `in` / `d` / `1` / `after`. `return keep` still prints `in` / `d:drop` / `after` / `d:keep`. A caught `throw` still prints `in` / `d` / `caught` / `after`. `ch16_if_deinit` still prints `d` / `after`. `ch16_gdeinit` still prints `in` / `d`. `ch16_deinit_override` still prints `use d` / `derived` / `base`. Remaining collection narrowing OOR stays `R003`. `try! boom()` stays `R007`. `try? boom()` still prints `nil` and `after`. G9 `S024` stays. The 255 prior probes plus the 8 new chapter 16 probes match on all three configs. Holdout interpreter and WASM pass counts rose to 167/201 and silent wrong fell to 5. That does not close M22. These probes are public book forms. They are not the independent holdout.
