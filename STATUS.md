# SYX status (public snapshot)

Workspace **0.6.2** · correctness-recovery era · **≠ language GA** · JIT **default on** (kill-switch `--no-jit` / `SYX_JIT_TIER2=0`).

Gate scripts use the product default unless `SYX_JIT_TIER2` is set. Numbers below are the M21 close snapshot on `syx 0.6.2` (release). This is **not** language GA, **not** a claim that JIT equals the VM on every program, and **not** an independent holdout result.

| Gate | Number |
|------|--------|
| Corpus (default path = JIT) | `passed=84 failed=0` · `corpus_gate_ok=1` · `backend_diverge=0` |
| Corpus (interpreter, `SYX_JIT_TIER2=0`) | `passed=84 failed=0` · `corpus_gate_ok=1` |
| Corpus (WASM) | `passed=84 failed=0` · `corpus_gate_ok=1` |
| Conformance (product default / interpreter / WASM) | exact stdout · `wrong_value=0` · 41/41 |
| Appendix C (product default / interpreter / WASM) | 52/52 promised · `wrong_value=0` · `appendix_c_ok=1` · `gap_skip=1` (`g9_deny`; permission sandbox is covered by security tests) |
| Explicit JIT↔VM differential | `scripts/jit_vm_differential.sh` · required on the conformance CI job |

Private held-out and plan ledgers are maintainer-local (not published here).

**Docs:** [docs/adr/current.md](docs/adr/current.md) · [docs/stdlib/common-api-coverage.md](docs/stdlib/common-api-coverage.md) · [CHANGELOG.md](CHANGELOG.md)
