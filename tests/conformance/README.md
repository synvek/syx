# Language-book conformance

Book-style microprograms for promised language features.

- Sources: `*.sy`
- Expected stdout: `*.expected`
- Catalog: [`manifest.txt`](manifest.txt) (`name|category`; `# name: reason` lines explain skipped originals)
- Runner: `bash scripts/run_conformance.sh` (writes `out/matrix.json` + `out/matrix.md`)

Categories:

- `promised` — counts toward the pass-rate gate
- `unsupported` / `gap` / `disputed` — documented skip (not in denominator)
- `manifest.lock` — SHA-256 of each `promised` source, plus any skipped row that has a source; see `scripts/check_test_rewrites.sh`

Originals and variants:

- `<name>.sy` is the analysis-party original probe (restored 2026-12-20).
- `<name>_variant.sy` is the earlier in-repo rewrite of the same name, kept for coverage. A variant never replaces its original.
- `if_case_wild` is team-authored (M8); it has no analysis-party original.

Legacy path `tests/feature_probes/` mirrors these sources; prefer this directory.
