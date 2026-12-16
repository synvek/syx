# JIT default-on gate (J3 + J4–J8 demo correctness)

**Status:** active · **SYX 0.6.0** (2026-12-16) · VM Cranelift tier-2 only

## When default may be on

All of the following must hold before `syx run` leaves tier-2 **on** when `SYX_JIT_TIER2` is unset:

1. **Kill-switch:** `SYX_JIT_TIER2=0` / `false` and `syx --no-jit` force off (config + VM gate cache).
2. **Differential (Suite):** arith / branch / nested call / Print / ConstStr / CallHost(Int) / LoadGlobal / ArrayBuild·Get / Math.min host match interpreter; DictBuild/SetBuild remain observable deopt; ObjectGet/iterator deopt until VM heap bridge.
3. **Honesty (J4):** non-i32 / oversized `ConstNumeric` and CallHost without bridge (non-builtin) refuse at compile with observable reason — no silent wrong native.
4. **CLI honesty:** `--jit` without env triggers compile+invoke (`jit_config_enables_without_env`).
5. **Demo differential (J8):** `scripts/examples_jit_diff.sh` — allowlist `hello.sy` / `basic_demo.sy` (stable markers) / `class_demo.sy` / `comprehensive_demo --only basics,strings --strict` under default JIT vs `SYX_JIT_TIER2=0`.
6. **CI:** Linux job `jit` runs VM gate nails + `jit_suite1_differential` + `examples_jit_diff.sh`.
7. **Docs:** env-registry, capability row, `plan/01` maturity, and CHANGELOG state default-on + how to disable.

## Non-goals (do not claim)

- wasm JIT · Cranelift AOT revival · full MirOp without deopt · replacing LLVM `--native`
- HostFn arity GA · MethodId GA · SynUI
- ObjectGet / for-in native without VM heap bridge (trampolines exist; compile still deopts)

## Escape

```bash
syx --no-jit run app.sy
# or
SYX_JIT_TIER2=0 syx run app.sy
```
