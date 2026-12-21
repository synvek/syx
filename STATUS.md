# SYX status (public snapshot)

Workspace **0.6.2** · correctness-recovery era · **≠ language GA** · JIT **default on** (kill-switch `--no-jit` / `SYX_JIT_TIER2=0`).

Gate scripts use the product default unless `SYX_JIT_TIER2` is set. Numbers below are the 2026-12-21 snapshot on `syx 0.6.2` (release), after the public init control-flow / custom subscript set fix. M22 is **not** closed: public promised cases are green, and the independent holdout is delivered but below the M22 bar. This is **not** language GA, **not** a claim that JIT equals the VM on every program, and **not** an independent holdout pass.

| Gate | Number |
|------|--------|
| Corpus (default path = JIT) | `passed=84 failed=0` · `corpus_gate_ok=1` · `backend_diverge=0` |
| Corpus (interpreter, `SYX_JIT_TIER2=0`) | `passed=84 failed=0` · `corpus_gate_ok=1` · `backend_diverge=0` |
| Corpus (WASM) | covered by the dual-backend compare inside `verify_corpus.sh`; the script does not read `SYX_RUN_ARGS` |
| Conformance (default / interpreter / WASM) | exact stdout · 79/79 · `wrong_value=0` · `compile_diag=0` · `conformance_gate_ok=1` |
| Appendix C (default / interpreter / WASM) | `promised=105/105` · `wrong_value=0` · `appendix_c_ok=1` · `gap_skip=5` (`g9_deny` + four originals outside the book method tables) |
| Independent holdout (aggregates only) | delivered · interpreter 159/201 (79.1%) · WASM 159/201 (79.1%) · silent wrong 8 / 8 · internal error 8 · interpreter below ≥80% and silent wrong is not 0 · public init / subscript-set green, holdout +1 promised / −1 ICE · see [docs/holdout-aggregates.md](docs/holdout-aggregates.md) |
| Explicit JIT↔VM differential | `scripts/jit_vm_differential.sh` · required on the conformance CI job |

Private held-out and plan ledgers are maintainer-local (not published here).

**Docs:** [docs/adr/current.md](docs/adr/current.md) · [docs/stdlib/common-api-coverage.md](docs/stdlib/common-api-coverage.md) · [CHANGELOG.md](CHANGELOG.md)
