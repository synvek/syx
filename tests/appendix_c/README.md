# Appendix C public regression

The 39 probes from `plan/ProjectAnalysisAndImprovementPlan-2026-12-18` appendix C are **public** regression only — they are no longer a held-out set.

- Sources: `*.sy`
- Expected stdout: `*.expected` (exact match when category is `promised`)
- Catalog: [`manifest.txt`](manifest.txt) (`name|category`)
- Runner: `bash scripts/run_appendix_c.sh`

Categories:

- `promised` — exact stdout; counts toward pass rate
- `gap` — documented residual / parked syntax; not in denominator

Private generalization measurement uses `plan/harness/heldout/` (gitignored under `plan/`).
