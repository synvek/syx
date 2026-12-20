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
- `manifest.lock` — SHA-256 of each `promised` / `diag` source, plus any skipped row that has a source; see `scripts/check_test_rewrites.sh`

Originals and variants:

- `<name>.sy` is the analysis-party original from appendix C (restored 2026-12-20). Expected output follows the Double print ADR (`computed_setter` → `100`, `protocol_property` → `13`, `enum_assoc_switch` → `3`/`6`) and the corrected `while_cond` (`8`/`6`).
- `<name>_variant.sy` is the earlier in-repo rewrite of the same name, kept for coverage. A variant never replaces its original.
- Originals parked as `gap` carry a `# name: reason` line in `manifest.txt` citing the book table they fall outside of.

Independent holdout measurement lives in `plan/holdout/` and is published only as aggregates in [`docs/holdout-aggregates.md`](../../docs/holdout-aggregates.md). `plan/harness/heldout/` is a maintainer regression set and is not that independent holdout.
