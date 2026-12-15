# Language-book conformance

Book-style microprograms for promised language features.

- Sources: `*.sy`
- Catalog: [`manifest.txt`](manifest.txt) (`name|category|expected`)
- Runner: `bash scripts/run_conformance.sh` (writes `out/matrix.json` + `out/matrix.md`)

Categories:

- `promised` — counts toward the pass-rate gate
- `unsupported` / `gap` — documented skip (not in denominator)

Legacy path `tests/feature_probes/` mirrors these sources; prefer this directory.
