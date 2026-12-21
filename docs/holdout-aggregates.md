# Independent holdout aggregates

The independent holdout lives in `plan/holdout`. It is not `plan/harness/heldout`.

## Publication rule

Publish only:

- pass rate
- silent wrong-value count
- internal-error count
- rejected count
- diag counts
- distribution by language-book chapter

Do not publish probe sources, expected outputs, case names, or per-case results. Do not treat a maintainer held-out score as this result.

## Current delivery

The externally custodied set has been delivered. Measurement date: 2026-12-21. Binary: `syx 0.6.2` release, after the public method-table leftovers fix. Host: macOS. The previous published run was 2026-12-21, after the remaining-book census fix.

Set: 220 cases (201 promised, 15 diag, 4 doc_gap).

| Config | Promised pass | Silent wrong | Internal error | Rejected | Diag clean | Diag accepted | Diag internal error |
|--------|---------------|--------------|----------------|----------|------------|---------------|---------------------|
| default (JIT on) | 153/201 (76.1%) | 11 | 11 | 26 | 11/15 | 3 | 1 |
| interpreter | 153/201 (76.1%) | 11 | 11 | 26 | 11/15 | 3 | 1 |
| WASM | 154/201 (76.6%) | 10 | 11 | 26 | 11/15 | 3 | 1 |

doc_gap: 0/4 in every config.

Per-chapter promised pass (interpreter): ch02=9/11 ch03=12/13 ch04=13/13 ch05=19/21 ch06=20/20 ch07=6/12 ch08=10/14 ch09=4/14 ch10=11/13 ch11=7/7 ch12=5/6 ch13=0/4 ch14=5/8 ch15=5/6 ch16=1/2 ch17=9/9 ch20=3/3 ch21=0/3 ch22=4/5 ch23=5/9 ch24=5/8

A 2026-12-19 analysis appendix listed 24 holdout names. Counts with those names excluded, still without publishing the names:

| Config | Promised pass | Silent wrong | Internal error | Rejected |
|--------|---------------|--------------|----------------|----------|
| default (JIT on) | 130/177 (73.4%) | 10 | 11 | 26 |
| interpreter | 130/177 (73.4%) | 10 | 11 | 26 |
| WASM | 131/177 (74.0%) | 9 | 11 | 26 |

M22 bar: interpreter ≥80%, WASM ≥75%, silent wrong values 0. WASM promised pass is 154/201. Interpreter promised pass is 153/201, and silent wrong values are not 0. This measurement does not meet the M22 bar. P1-2 stays open. M22 stays open. Public method-table leftovers (`Array.sortBy` Bool comparator and `Character.isASCII()`) are green on the public probes; holdout pass counts did not move. That is public pass without holdout generalization.

| Field | Published value |
|-------|-----------------|
| Independent set delivered | yes |
| Interpreter promised pass | 153/201 (76.1%) |
| WASM promised pass | 154/201 (76.6%) |
| Silent wrong values | not 0 |
| M22 holdout bar | not met |

## Previous measurements

After the remaining-book census fix on 2026-12-21: default 153/201 (76.1%), interpreter 153/201 (76.1%), WASM 154/201 (76.6%). Silent wrong values were 11 / 11 / 10. Internal errors were 11 in every config.

After the named-result census fix on 2026-12-21: default 153/201 (76.1%), interpreter 153/201 (76.1%), WASM 154/201 (76.6%). Silent wrong values were 11 / 11 / 10. Internal errors were 11 in every config.

After the method-table census fix on 2026-12-21: default 153/201 (76.1%), interpreter 153/201 (76.1%), WASM 154/201 (76.6%). Silent wrong values were 11 / 11 / 10. Internal errors were 11 in every config.

After the observable book-census fixes on 2026-12-21: default 152/201 (75.6%), interpreter 152/201 (75.6%), WASM 153/201 (76.1%). Silent wrong values were 11 / 11 / 10. Internal errors were 12 in every config.

After the book-fence census fixes on 2026-12-21: default 150/201 (74.6%), interpreter 150/201 (74.6%), WASM 151/201 (75.1%). Silent wrong values were 12 / 12 / 11. Internal errors were 12 in every config.

After the remaining book-form fixes on 2026-12-20: default 148/201 (73.6%), interpreter 150/201 (74.6%), WASM 149/201 (74.1%). Silent wrong values were 14 / 12 / 13. Internal errors were 12 in every config.

After the uncovered book-form fixes: default 148/201 (73.6%), interpreter 150/201 (74.6%), WASM 149/201 (74.1%). Silent wrong values were 14 / 12 / 13. Internal errors were 12 in every config.

After the first public book-probe fixes: default 148/201 (73.6%), interpreter 150/201 (74.6%), WASM 149/201 (74.1%). Silent wrong values were 19 / 16 / 17. Internal errors were 7 in every config.

Before those public book-probe fixes: default 146/201 (72.6%), interpreter 148/201 (73.6%), WASM 147/201 (73.1%). Silent wrong values were 19 / 17 / 18.

## Maintainer held-out (not independent)

`plan/harness/heldout` remains a maintainer-run regression. Its last local summaries are interpreter **200/200** and WASM **198/200** with `wrong_value=2`. Those numbers are not an independent holdout result and do not close P1-2.
