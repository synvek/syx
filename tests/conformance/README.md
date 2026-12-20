# Language-book conformance

Book-style microprograms for promised language features.

- Sources: `*.sy`
- Catalog: [`manifest.txt`](manifest.txt) (`name|category|expected`)
- Runner: `bash scripts/run_conformance.sh` (writes `out/matrix.json` + `out/matrix.md`)

Categories:

- `promised` — counts toward the pass-rate gate
- `unsupported` / `gap` / `disputed` — documented skip (not in denominator)
- `manifest.lock` — SHA-256 of each `promised` source; see `scripts/check_test_rewrites.sh`

Legacy path `tests/feature_probes/` mirrors these sources; prefer this directory.
