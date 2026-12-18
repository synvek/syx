# Gate: default-behavior change discipline (P2-3)

**Status:** Accepted · recovery-era P2-3  
**Date:** 2026-12-18

## Rule

Any change that alters **default** product behavior for:

- execution engine (interpreter vs JIT / WASM / native default path),
- permission sandbox defaults,
- strict / MIR verify defaults that affect `syx run` without flags,

**must:**

1. Land in a **dedicated commit** (not bundled with unrelated fixes), and  
2. Include a **three-config gate summary** in the commit/PR body: interpreter (`SYX_JIT_TIER2=0`), explicit JIT (`SYX_JIT_TIER2=1` / `--jit`), and WASM (`--wasm`) — at least corpus or conformance + differential OK/FAIL lines.

Opt-in flags and maintainer-only scripts do **not** trigger this rule.

## Non-claims

- ≠ language GA  
- M18 landed JIT product default-on under this gate; further default flips still need a dedicated commit + three-config summary

## References

- [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · P2-3  
- [`plan/03-maintainer-harness-governance.md`](../../plan/03-maintainer-harness-governance.md)  
- Public snapshot: [`STATUS.md`](../../STATUS.md)
