# SYX status (public snapshot)

Workspace **0.6.2** · correctness-recovery era · **≠ language GA** · JIT **default on** (kill-switch `--no-jit` / `SYX_JIT_TIER2=0`).

Gate scripts use the product default unless `SYX_JIT_TIER2` is set. Numbers below are the M22 partial snapshot on `syx 0.6.2` (release). M22 is **not** closed: analysis-party original probes are restored in `tests/conformance` and `tests/appendix_c` (earlier rewrites kept as `<name>_variant`), the product-default (JIT) leg of both suites is red on the restored originals, and the independent holdout has not been delivered. This is **not** language GA, **not** a claim that JIT equals the VM on every program, and **not** an independent holdout result.

| Gate | Number |
|------|--------|
| Corpus (default path = JIT) | `passed=84 failed=0` · `corpus_gate_ok=1` · `backend_diverge=0` |
| Corpus (interpreter, `SYX_JIT_TIER2=0`) | `passed=84 failed=0` · `corpus_gate_ok=1` · `backend_diverge=0` |
| Corpus (WASM) | covered by the dual-backend compare inside `verify_corpus.sh`; the script does not read `SYX_RUN_ARGS` |
| Conformance (product default) | exact stdout · 77/79 · `wrong_value=1` (`optional_map`, JIT only) · `generic_stack` S004 · `conformance_gate_ok=0` |
| Conformance (interpreter / WASM) | exact stdout · 78/79 · `wrong_value=0` · `generic_stack` S004 · `conformance_gate_ok=1` |
| Appendix C (product default) | `promised=104/105` · `wrong_value=1` (`inherit_init_super`, JIT only) · `appendix_c_ok=0` · `gap_skip=5` |
| Appendix C (interpreter / WASM) | `promised=105/105` · `wrong_value=0` · `appendix_c_ok=1` · `gap_skip=5` (`g9_deny` + four originals outside the book method tables) |
| Explicit JIT↔VM differential | `scripts/jit_vm_differential.sh` · required on the conformance CI job |

Private held-out and plan ledgers are maintainer-local (not published here).

**Docs:** [docs/adr/current.md](docs/adr/current.md) · [docs/stdlib/common-api-coverage.md](docs/stdlib/common-api-coverage.md) · [CHANGELOG.md](CHANGELOG.md)
