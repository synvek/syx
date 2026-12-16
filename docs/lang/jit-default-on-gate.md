# JIT default-on gate (J3 + J4–J16)

**Status:** active · **SYX 0.6.0** (2026-12-16) · VM Cranelift tier-2 only

## When default may be on

1. **Kill-switch:** `SYX_JIT_TIER2=0` / `false` and `syx --no-jit` force off.
2. **Differential (Suite):** arith / branch / nested call / Print / ConstStr / CallHost(Int) / LoadGlobal / ArrayBuild·Get / Math.min / **Greeter ObjectGet** / **DictBuild** / **SetBuild** / **for-in array** match interpreter; Witness IteratorNext + CallIndirect remain observable deopt.
3. **Honesty (J4):** oversized/non-i32 `ConstNumeric` and CallHost without bridge refuse at compile.
4. **VM heap bridge (J9–J14):** ObjectGet/Set + DictBuild + SetBuild + MakeIterator/IteratorNext require installed heap bridge (live `Value` handles); Print/ToStr resolve `VAL_TAG`.
5. **CLI honesty:** `--jit` without env triggers compile+invoke.
6. **Demo differential (J8/J11/J15):** `scripts/examples_jit_diff.sh` — hello / basic_demo / class_demo + comprehensive `basics,strings`, `operators,collections`, and **`functions`** `--strict`.
7. **CI:** Linux job `jit` runs gates + Suite differential + `examples_jit_diff.sh`. macOS/Windows = soft (local script OK; not hard-gated this window).
8. **Docs:** env-registry, capability row, `plan/01` maturity, CHANGELOG.

## Non-goals

- wasm JIT · Cranelift AOT · full MirOp without deopt · replace LLVM `--native`
- HostFn arity GA · MethodId GA · SynUI
- Witness iterator / CallIndirect full native · for-in product GA claim · microbench hard KPI

## Escape

```bash
syx --no-jit run app.sy
# or
SYX_JIT_TIER2=0 syx run app.sy
```
