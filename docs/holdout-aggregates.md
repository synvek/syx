# Independent holdout aggregates

The independent holdout is kept outside the maintainer tree. It is not `plan/harness/heldout`.

## Publication rule

Before a release, publish only:

- pass rate
- silent wrong-value count
- internal-error count
- distribution by language-book chapter

Do not publish probe sources. Do not treat a maintainer held-out score as this result.

## Current delivery

The externally custodied set has **not** been delivered.

| Field | Published value |
|-------|-----------------|
| Independent set delivered | no |
| Pass rate | not published |
| Silent wrong values | not published |
| Internal errors | not published |
| Chapter distribution | not published |

P1-2 stays open until that set is delivered and the thresholds are measured on it: interpreter ≥80%, WASM ≥75%, silent wrong values 0.

## Maintainer held-out (not independent)

`plan/harness/heldout` remains a maintainer-run regression. Its last local summaries are interpreter **200/200** and WASM **198/200** with `wrong_value=2`. Those numbers are not an independent holdout result and do not close P1-2.
