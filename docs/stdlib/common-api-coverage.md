# Common API coverage

Status for the usual `Array` / `Dictionary` / `Set` / `String` surface (language guide chapters 04–05). `ok` runs today. `gap` is a common call that still fails or is only partly there. `unsupported` is rejected (`S002` or documented absent).

## Array

| API | Status |
|-----|--------|
| `count`, subscript `a[i]` | ok |
| `contains`, `append` | ok |
| `map`, `filter`, `reduce`, `flatMap` | ok |
| `sorted()`, `sorted(by:)`, `sortBy(comparator)`, `reverse` | ok |
| `joined`, `chunked`, `zip`, `binarySearch` | ok |
| `popLast`, `first`, `last`, `forEach` | ok |
| `isEmpty`, `reversed()` (same copy as `reverse()`) | ok |
| `remove(at: Int) -> Element` (mutates; out of bounds → R003; `let` → S060) | ok |
| `removeAll` / `index` / `slice` | unsupported |
| `contains(where:)` (true if any element satisfies the predicate; empty → false; receiver unchanged) | ok |
| `allSatisfy` (true if every element satisfies the predicate; empty → true; receiver unchanged) | ok |
| instance `min` / `max` | unsupported |

## Dictionary

| API | Status |
|-----|--------|
| `count`, subscript `d[k]` | ok |
| `containsKey`, `keys`, `values`, `remove` | ok |
| `isEmpty` | ok |
| `mapValues` (new dictionary; same keys, transformed values; `["a": 1].mapValues({ $0 * 2 })` → value `2`) | ok |
| `merge(other)` (new dictionary; keys in `other` overwrite; receiver unchanged; `["a": 1].merge(["a": 9, "b": 2])` → `a` is `9`, `b` is `2`) | ok |
| `forEach` (`body(key, value)` or `$0`/`$1`; same order as `keys()`; receiver unchanged) | ok |

## Set

| API | Status |
|-----|--------|
| `count`, `contains`, `insert`, `remove` | ok |
| `union`, `intersection` | ok |
| `isEmpty` | ok |
| `subtracting` (new set; elements of the receiver not in `other`; same shape as `union` / `intersection`. Swift name; the gap spelling `subtraction` stays unsupported) | ok |
| `forEach` (insertion order; closure `(element)` or `$0`; receiver unchanged) | ok |

## String

| API | Status |
|-----|--------|
| `count`, `isEmpty` | ok |
| `+`, `==`, `<` `<=` `>` `>=` | ok |
| `split`, `trim`, `lowercased`, `uppercased` | ok |
| `hasPrefix`, `hasSuffix`, `substring` | ok |
| `replacingOccurrences`, `matches` | ok |
| `normalizedNFC`, `normalizedNFD`, `caseFolded` | ok |
| `repeat(count)` instance `"ab".repeat(3)` → `ababab` (`count <= 0` → `""`) | ok |
| `s[range]` | unsupported |
| `String(format:)` narrow (`%@`, `%d`/`%i`, `%%`; missing arg / other specifiers → **R003**) | ok |
