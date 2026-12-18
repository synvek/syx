#!/usr/bin/env bash
# Explicit JIT vs VM differential (does NOT enable default-on JIT).
# JIT leg uses SYX_JIT_TIER2=1 only for this script.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
SYX="${SYX:-}"
if [[ -z "$SYX" ]]; then
  if [[ -x ./target/release/syx ]]; then
    SYX=./target/release/syx
  else
    cargo build -p syx-cli --release
    SYX=./target/release/syx
  fi
fi

norm() { sed -e 's/[[:space:]]*$//' | awk 'NF{print}'; }

fail=0
run_case() {
  local label="$1"
  local src="$2"
  local f tmp_vm tmp_jit
  f=$(mktemp -t syx_jitdiff)
  mv "$f" "$f.sy"
  f="$f.sy"
  tmp_vm=$(mktemp -t syx_jitdiff_vm)
  tmp_jit=$(mktemp -t syx_jitdiff_jit)
  printf '%s\n' "$src" >"$f"
  if ! SYX_JIT_TIER2=0 "$SYX" run --no-permission-sandbox "$f" >"$tmp_vm" 2>&1; then
    echo "VM FAIL: $label"
    cat "$tmp_vm"
    fail=1
    rm -f "$f" "$tmp_vm" "$tmp_jit"
    return
  fi
  if ! SYX_JIT_TIER2=1 "$SYX" run --no-permission-sandbox "$f" >"$tmp_jit" 2>&1; then
    echo "JIT FAIL: $label"
    cat "$tmp_jit"
    fail=1
    rm -f "$f" "$tmp_vm" "$tmp_jit"
    return
  fi
  if ! diff -u <(norm <"$tmp_vm") <(norm <"$tmp_jit"); then
    echo "DIFF FAIL: $label"
    fail=1
  else
    echo "PASS: $label"
  fi
  rm -f "$f" "$tmp_vm" "$tmp_jit"
}

run_case "bool_print" 'func main() { print(3 > 2); print(1 > 2) }'
run_case "sorted_by" 'func main() { print([3,1,2].sorted(by: { $0 > $1 })) }'
run_case "sorted_default" 'func main() { print([3,1,2].sorted()) }'
run_case "hof_map" 'func main() { print([1,2,3].map({ $0 + 1 })) }'
run_case "hof_filter" 'func main() { print([1,2,3,4].filter({ $0 % 2 == 0 })) }'
run_case "foreach_print" 'func main() { [1, 2].forEach({ print($0) }) }'
run_case "array_isempty_last" 'func main() { print([].isEmpty); print([9].last!) }'
run_case "string_repeat" 'func main() { print("ab".repeat(3)) }'
run_case "discard_assign" 'func main() { _ = 1 + 2; print(3) }'
run_case "catch_payload" $'enum E: Error { case bad(Int) }\nfunc boom() throws { throw E.bad(7) }\nfunc main() {\n  do { try boom() } catch E.bad(let n) { print(n) }\n}'
run_case "sort_structs" $'struct Item { var n: Int }\nfunc main() {\n  let xs = [Item(n: 3), Item(n: 1)].sorted(by: { $0.n < $1.n })\n  print(xs[0].n)\n}'
# M15 coverage-table / appendix-adjacent scenes (explicit JIT only; default remains off).
run_case "dict_map_values" 'func main() { let d = ["a": 1, "b": 2].mapValues({ $0 * 2 }); print(d["a"]!); print(d["b"]!) }'
run_case "dict_merge" 'func main() { let m = ["a": 1].merge(["a": 9, "b": 2]); print(m["a"]!); print(m["b"]!); print(["a": 1]["a"]!) }'
run_case "set_union" $'func main() {\n  let a: Set<Int> = [1, 2]\n  let b: Set<Int> = [2, 3]\n  let u = a.union(b)\n  print(u.count)\n  print(u.contains(1))\n  print(u.contains(3))\n}'
run_case "set_subtracting" $'func main() {\n  let a: Set<Int> = [1, 2, 3]\n  let b: Set<Int> = [2]\n  let d = a.subtracting(b)\n  print(d.count)\n  print(d.contains(1))\n  print(d.contains(2))\n}'
run_case "string_isempty" 'func main() { print("".isEmpty); print("x".isEmpty) }'
run_case "array_remove_at" 'func main() { var xs = [10, 20, 30]; print(xs.remove(at: 1)); print(xs) }'
run_case "array_contains" 'func main() { print([1, 2, 3].contains(2)); print([1, 2, 3].contains(9)) }'
run_case "array_contains_where" 'func main() { print([1, 2, 3].contains(where: { $0 == 2 })); print([1, 2, 3].contains(where: { $0 > 9 })); let e: Array<Int> = []; print(e.contains(where: { $0 > 0 })) }'
run_case "string_count_repeat" 'func main() { print("hi".count); print("ab".repeat(2)) }'

if [[ "$fail" -ne 0 ]]; then
  echo "jit_vm_diff_ok=0"
  exit 1
fi
echo "jit_vm_diff_ok=1"
