#!/usr/bin/env bash
# Rerun the 42 book-style feature probes (tests/feature_probes).
# Book-promised = all except marked unsupported/gaps in MANIFEST.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
SYX="${SYX:-./target/debug/syx}"
TIMEOUT="${PROBE_TIMEOUT_SECS:-60}"
DIR=tests/feature_probes
if [[ ! -x "$SYX" ]]; then
  cargo build -p syx-cli
  SYX=./target/debug/syx
fi

# name|category|expected_substring (first line match enough for many)
# categories: pass_seed | fixed_m5 | open | unsupported | gap
MANIFEST=$(cat <<'EOF'
struct_mut|pass_seed|2
value_sem|pass_seed|1
ref_sem|pass_seed|9
ext|pass_seed|6
switch_range|pass_seed|mid
guard_let|pass_seed|3
str_ops|pass_seed|2
generic_fn|pass_seed|7
while_break|pass_seed|0
observer|pass_seed|didSet
super_call|pass_seed|b
init_inherit|pass_seed|5
set_ops|pass_seed|true
int_parse|pass_seed|42
string_interp_expr|pass_seed|n=3
char_iter|pass_seed|2
equatable_struct|pass_seed|true
try_opt|fixed_m5|nil
async_fn|fixed_m5|5
sort_by|fixed_m5|[3, 2, 1]
result_isok|fixed_m5|true
for_twice|fixed_m5|0
computed|fixed_m5|6
arr_of_struct_method|open|4
protocol_array|open|3
opt_chain_method|open|7
enum_raw|open|1
print_struct|open|P(x: 1)
closure_cap|open|1
proto_default|open|1
static_m|open|8
optional_map|open|6
actor_basic|open|1
generic_stack|open|3
tuple|open|1
enum_method|open|1
inout|unsupported|
defer|unsupported|
dict_iter|gap|
reduce|gap|
throws_rethrow|gap|
nested_fn|gap|
EOF
)

pass=0
fail=0
promised_pass=0
promised_total=0
declare -a failed_names=()

while IFS='|' read -r name cat expect; do
  [[ -z "$name" ]] && continue
  src="$DIR/$name.sy"
  out=$(mktemp)
  err=$(mktemp)
  ec=0
  ec=0
  perl -e 'alarm shift; exec @ARGV' "${PROBE_TIMEOUT_SECS:-90}" \
    "$SYX" run "$src" >"$out" 2>"$err" </dev/null || ec=$?
  got=$(cat "$out" | tr -d '\r')
  ok=0
  if [[ "$cat" == "unsupported" || "$cat" == "gap" ]]; then
    # Not part of promised denominator; record only.
    if [[ "$ec" -eq 0 && -n "$expect" && "$got" == *"$expect"* ]]; then
      ok=1
    fi
    status="SKIP_DENOM"
  else
    promised_total=$((promised_total + 1))
    if [[ "$ec" -eq 0 ]]; then
      if [[ -z "$expect" || "$got" == *"$expect"* ]]; then
        ok=1
      fi
    fi
    if [[ "$ok" -eq 1 ]]; then
      promised_pass=$((promised_pass + 1))
      status="PASS"
      pass=$((pass + 1))
    else
      status="FAIL"
      fail=$((fail + 1))
      failed_names+=("$name")
    fi
  fi
  printf '%-24s %-12s %s\n' "$name" "$cat" "$status"
  rm -f "$out" "$err"
done <<< "$MANIFEST"

pct=0
if [[ "$promised_total" -gt 0 ]]; then
  pct=$((promised_pass * 100 / promised_total))
fi
echo "promised_pass=$promised_pass promised_total=$promised_total pct=$pct fail=$fail"
if [[ "${#failed_names[@]}" -gt 0 ]]; then
  echo "failed: ${failed_names[*]}"
fi
if [[ "$pct" -ge 80 ]]; then
  echo "probe_gate_ok=1"
  exit 0
fi
echo "probe_gate_ok=0"
exit 1
