# SYX status (public snapshot)

Workspace **0.6.1** · correctness-recovery era · **≠ language GA** · JIT **default on** (kill-switch `--no-jit` / `SYX_JIT_TIER2=0`).

| Gate | Number |
|------|--------|
| Corpus (interpreter) | `passed=79 failed=0` · `corpus_gate_ok=1` |
| Conformance (promised) | exact stdout · `wrong_value=0` · 41/41 |
| Appendix C public regression | 39/39 promised · `appendix_c_ok=1` |
| Wasm behavior suite | 46/46 |
| Book-doctest | 344/344 (PR ≥95%) |
| Explicit JIT↔VM differential | `scripts/jit_vm_differential.sh` · `jit_vm_diff_ok=1` |
| JIT parity summary (maintainer) | combined **254/254 = 100%** |
| P1-5 readiness (maintainer) | **5/5 prerequisites green**; product default-on **landed** (M18 · three-config gate) |

Private held-out and plan ledgers are maintainer-local (not published here).

**Docs:** [docs/adr/current.md](docs/adr/current.md) · [docs/stdlib/common-api-coverage.md](docs/stdlib/common-api-coverage.md) · [CHANGELOG.md](CHANGELOG.md)
