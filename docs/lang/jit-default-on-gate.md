# JIT tier-2 gate (J3 + J4–J55 · M18 product default-on)

**Status:** product default-on · thin ABI subset · **SYX 0.6.1 / M18** (2026-12-18) · VM Cranelift tier-2 only  
**Product default:** **on** (`syx run` / unset `SYX_JIT_TIER2`). Kill-switch: `syx --no-jit` or `SYX_JIT_TIER2=0`.  
**Gate evidence:** [`plan/harness/out/m18-default-on-gate.md`](../../plan/harness/out/m18-default-on-gate.md).

## When JIT runs / how to disable

1. **Default on (M18):** unset env and no `--no-jit` → Cranelift tier-2. `SYX_JIT_TIER2=0` / `--no-jit` force interpreter.
2. **Differential (Suite):** arith / branch / nested call / Print / ConstStr / CallHost(Int) / **CallHost Value** (`joined` / Time/FilePath / sync host.io) / **Array HOF** map/filter/reduce/flat_map / **ArrSorted** / LoadGlobal / ArrayBuild·Get / Math.min / **Greeter ObjectGet** / **DictBuild(≤16)** / **SetBuild(≤16)** / **for-in** / **CallIndirect** / **MakeClosure/CallClosure** / **CallWitness** / **CallSuper** / **ValueEq/ValueNe** / **RefEq** / **JumpIfNil** / **bit ops** / **if-expr after else-if** / **random 0|1-arg** / **scope-exit deinit** match interpreter; async / Throw remain observable deopt.
3. **Honesty (J4):** oversized/non-i32 `ConstNumeric` and CallHost without bridge refuse at compile.
4. **VM heap bridge (J9–J14/J38/J51):** ObjectGet/Set + DictBuild(≤16) + SetBuild(≤16) + MakeIterator/IteratorNext require installed heap bridge; Print/ToStr resolve `VAL_TAG`; bridge callbacks must not hold `HEAP_BRIDGE` across re-entry.
5. **CallIndirect (J17):** thin trampoline `syx_jit_call_indirect` + `NIL_TAG`; prefer native then interpret via `program_ctx` / `active_vm`.
6. **Witness IteratorNext (J18):** protocol/custom Iterator for-in via CallIndirect.
7. **MakeClosure / CallClosure (J21–J22):** thin trampolines; captures via `run_closure_with_captures`.
8. **CallWitness / OpaqueValueEq (J25–J26):** thin trampoline `syx_jit_call_witness` (shares invoke path with CallIndirect); protocol method table + opaque `==`.
9. **CallSuper (J29–J30):** thin trampoline `syx_jit_call_super`; static super (no vtable); `_init`+`init_body_pc` → `run_init_on_existing_self`.
10. **ValueEq / ValueNe (J33):** thin trampoline `syx_jit_value_eq` → VM `value_equals`; bridge required or honest deopt.
11. **JumpIfNil + bits (J34):** `??` via JumpIfNil + operand-stack spill; i32 Bit\*/Shl/Shr + narrow Add wrap / NumericCast.
12. **CallHost Value + ArrSorted (J37):** whitelist collections/strings hosts with resolve/intern; `syx_jit_arr_sorted` → ARR_TAG for ArrayGet.
13. **RefEq / RefNe (J39):** thin trampoline `syx_jit_ref_eq` → VM `value_identical`.
14. **CLI honesty:** `--jit` without env triggers compile+invoke.
15. **Demo differential (…/J53):** `scripts/examples_jit_diff.sh` — hello / basic / class + comprehensive slices including **`memory`** + **`stdlib.math`** + **`stdlib.text_json`** + **`stdlib.time_path`** + **`host.io`** + **`errors`** (harness-only) `--strict`（不含 host.net / simd / concurrency / services）。
16. **Array HOF (J41/J44):** map/filter/reduce/flat_map CallHost + ARR_TAG；HOST_BRIDGE 解锁；`as_bool(I32(0))` falsy；VAL_TAG ArrayGet 堆桥。
17. **if-expr / random (J44–J45):** Print consume-only；Call 高度跟踪；`__syx_random_next_int64` 调用点 argc 0|1。
18. **time_path / deinit (J47–J48):** Time/Instant/DateTime/FilePath whitelist + BOOL_TAG；scope-exit deinit StoreGlobal→VM publish；inheritance hard `deinit_on_scope_exit`。
19. **host.io / Build≤16 (J50–J51):** sync File/Env/Process whitelist；Array/Dict/Set Build n≤16；>16 / Http / async File 仍 deopt。
20. **errors harness (J53):** allowlist `lang.errors` for gate completeness；all SKIP / MIR084；**no Throw native / ≠ errors GA**。
21. **CI:** Linux job `jit` runs gates + Suite differential + `examples_jit_diff.sh` (must set `--jit` / `SYX_JIT_TIER2=1`). macOS/Windows = soft. Microbench = soft only.
22. **Default-on (M18):** landed after P1-5 5/5 + three-config discipline gate. Residual F2 risk tracked; kill-switch required in docs.

## Non-goals

- wasm JIT · Cranelift AOT · full MirOp without deopt · replace LLVM `--native`
- HostFn arity GA · MethodId GA · SynUI
- Throw / async/actor native · host.net / Http / simd allowlist · microbench hard KPI · JIT score inflation

## Escape / kill-switch

```bash
# default = JIT tier-2
syx run app.sy

# force interpreter
syx --no-jit run app.sy
# or
SYX_JIT_TIER2=0 syx run app.sy
```
