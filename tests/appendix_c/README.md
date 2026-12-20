# Appendix C public regression

The 39 probes from `plan/ProjectAnalysisAndImprovementPlan-2026-12-18` appendix C are **public** regression only — they are no longer a held-out set.

- Sources: `*.sy`
- Expected stdout: `*.expected` (exact match when category is `promised`)
- Catalog: [`manifest.txt`](manifest.txt) (`name|category`)
- Runner: `bash scripts/run_appendix_c.sh`

Categories:

- `promised` — exact stdout; counts toward pass rate
- `diag` — nonzero exit, empty stdout, and the `.expected` token in stderr
- `gap` / `disputed` — documented skip; not in denominator
- `manifest.lock` — SHA-256 of each `promised` / `diag` source; see `scripts/check_test_rewrites.sh`

Private generalization measurement uses `plan/harness/heldout/` (gitignored under `plan/`).
