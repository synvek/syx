# JIT default-on gate (J3 SSOT)

**Status:** active · **SYX 0.6.0** (2026-12-16) · VM Cranelift tier-2 only

## When default may be on

All of the following must hold before `syx run` leaves tier-2 **on** when `SYX_JIT_TIER2` is unset:

1. **Kill-switch:** `SYX_JIT_TIER2=0` / `false` and `syx --no-jit` force off (config + VM gate cache).
2. **Differential:** Suite arith / branch / nested call / Print / ConstStr / CallHost(Int) / LoadGlobal match interpreter exit/stdout (or approved native materialization); ArrayBuild/DictBuild/SetBuild remain observable deopt.
3. **CLI honesty:** `--jit` without env triggers compile+invoke (`jit_config_enables_without_env`).
4. **CI:** Linux job runs VM gate nails + `jit_suite1_differential` with `--include-ignored`.
5. **Docs:** env-registry, capability row, `plan/01` maturity, and CHANGELOG state default-on + how to disable.

## Non-goals (do not claim)

- wasm JIT · Cranelift AOT revival · full MirOp without deopt · replacing LLVM `--native`
- HostFn arity GA · MethodId GA · SynUI

## Escape

```bash
syx --no-jit run app.sy
# or
SYX_JIT_TIER2=0 syx run app.sy
```
