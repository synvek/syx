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

The externally custodied set has been delivered. Measurement date: 2026-12-23. Binary: `syx 0.6.2` release, after the public `if let` and `guard let` class `deinit` fix. Host: macOS. The previous published run was 2026-12-23, after the public `return expr` and `throw` `deinit` fix.

Set: 220 cases (201 promised, 15 diag, 4 doc_gap).

| Config | Promised pass | Silent wrong | Internal error | Rejected | Diag clean | Diag accepted | Diag internal error |
|--------|---------------|--------------|----------------|----------|------------|---------------|---------------------|
| default (JIT on) | 166/201 (82.6%) | 5 | 4 | 26 | 11/15 | 3 | 1 |
| interpreter | 167/201 (83.1%) | 5 | 4 | 25 | 11/15 | 3 | 1 |
| WASM | 167/201 (83.1%) | 5 | 4 | 25 | 11/15 | 3 | 1 |

doc_gap: 0/4 in every config. Default doc_gap silent wrong is 1; interpreter and WASM doc_gap silent wrong are 0.

Per-chapter promised pass (interpreter): ch02=10/11 ch03=12/13 ch04=13/13 ch05=21/21 ch06=20/20 ch07=6/12 ch08=10/14 ch09=4/14 ch10=11/13 ch11=7/7 ch12=6/6 ch13=4/4 ch14=7/8 ch15=6/6 ch16=2/2 ch17=9/9 ch20=3/3 ch21=0/3 ch22=4/5 ch23=7/9 ch24=5/8

A 2026-12-19 analysis appendix listed 24 holdout names. Counts with those names excluded, still without publishing the names:

| Config | Promised pass | Silent wrong | Internal error | Rejected |
|--------|---------------|--------------|----------------|----------|
| default (JIT on) | 141/177 (79.7%) | 6 | 4 | 26 |
| interpreter | 142/177 (80.2%) | 6 | 4 | 25 |
| WASM | 142/177 (80.2%) | 6 | 4 | 25 |

M22 bar: interpreter ≥80%, WASM ≥75%, silent wrong values 0. Interpreter and WASM promised pass are 167/201 (80% met). Silent wrong values are still not 0. This measurement does not meet the M22 bar. P1-2 stays open. M22 stays open. Public `if let` and `guard let` class `deinit` now match chapter 16 on the default, interpreter, and WASM paths; holdout interpreter / WASM pass counts rose to 167/201 and silent wrong fell to 5 (ch09 still 4/14, ch16 now 2/2, ch21 still 0/3, ch22 still 4/5). Default JIT ch07 is 5/12. The excluded-name appendix counts above are carried from the previous publication: this remasure did not reopen case names.

| Field | Published value |
|-------|-----------------|
| Independent set delivered | yes |
| Interpreter promised pass | 167/201 (83.1%) |
| WASM promised pass | 167/201 (83.1%) |
| Silent wrong values | not 0 |
| M22 holdout bar | not met |

## Previous measurements

After the `return expr` and `throw` `deinit` fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. The previous current table also recorded `165/201 (82.1%) | 6 | 4 | 26` and `166/201 (82.6%) | 6 | 4 | 25`. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the block-scope and omitted-`main` overwrite `deinit` fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the remaining same-sign narrowing OOR fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the `try!` failure R007 fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the same-sign integer narrowing OOR fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the mixed-width integer widen and omitted-`main` fixed-width compound assignment fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the omitted-`main` observer and top-level `let` S060 fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the G9 class-method stdlib-facade sandbox fix on 2026-12-23: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the omitted-`main` global-binding fix on 2026-12-22: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the unwrap subscript, nested Dictionary write, struct `self =`, and existential copy fix on 2026-12-22: default 165/201 (82.1%), interpreter 166/201 (82.6%), WASM 166/201 (82.6%). Silent wrong values were 6 / 6 / 6. Internal errors were 4 in every config. Excluded appendix counts were 141/177 (79.7%) / 142/177 (80.2%) / 142/177 (80.2%).

After the remaining collection writeback and store fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the remaining value-isolation fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the force-unwrap and nested path writeback fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the store and nested-type copy-isolation fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the nested struct copy-isolation fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the protocol `is` / `as?` fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the inherited extension-method fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the method default-omission fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the subclass inherited protocol-witness fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the force-unwrap method-call fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the extension declaration-order witness fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the extension protocol conformance witness fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the enum protocol default fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the optional enum match and `Type(rawValue:)` fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the KeyPath computed property fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the subscript accessor `self` type fix on 2026-12-22: default 164/201 (81.6%), interpreter 165/201 (82.1%), WASM 165/201 (82.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 4 in every config. Excluded appendix counts were 140/177 (79.1%) / 141/177 (79.7%) / 141/177 (79.7%).

After the nested type stored-field construction fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the enum protocol existential fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the KeyPath subscript assign fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the protocol extension peer-method existential fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the protocol extension computed-prop fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the protocol stored-prop existential fix on 2026-12-22: default 160/201 (79.6%), interpreter 161/201 (80.1%), WASM 161/201 (80.1%). Silent wrong values were 7 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 136/177 (76.8%) / 137/177 (77.4%) / 137/177 (77.4%).

After the enum whole-value `self =` fix on 2026-12-21: default 159/201 (79.1%), interpreter 160/201 (79.6%), WASM 160/201 (79.6%). Silent wrong values were 8 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the nested type identity fix on 2026-12-21: default 159/201 (79.1%), interpreter 160/201 (79.6%), WASM 160/201 (79.6%). Silent wrong values were 8 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the nested index-assign write-back fix on 2026-12-21: default 159/201 (79.1%), interpreter 160/201 (79.6%), WASM 160/201 (79.6%). Silent wrong values were 8 / 7 / 7. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the multi-param subscript set / dual overload fix on 2026-12-21: default 158/201 (78.6%), interpreter 159/201 (79.1%), WASM 159/201 (79.1%). Silent wrong values were 9 / 8 / 8. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the KeyPath bind / init default-omit fix on 2026-12-21: default 158/201 (78.6%), interpreter 159/201 (79.1%), WASM 159/201 (79.1%). Silent wrong values were 9 / 8 / 8. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the init control-flow / custom subscript set fix on 2026-12-21: default 158/201 (78.6%), interpreter 159/201 (79.1%), WASM 159/201 (79.1%). Silent wrong values were 9 / 8 / 8. Internal errors were 8 in every config. Excluded appendix counts were 135/177 (76.3%) / 136/177 (76.8%) / 136/177 (76.8%).

After the Array subclass identity / `Task.join` fix on 2026-12-21: default 157/201 (78.1%), interpreter 158/201 (78.6%), WASM 158/201 (78.6%). Silent wrong values were 9 / 8 / 8. Internal errors were 9 in every config. Excluded appendix counts were 134/177 (75.7%) / 135/177 (76.3%) / 135/177 (76.3%).

After the optional-chain / `as?` method fix on 2026-12-21: default 157/201 (78.1%), interpreter 157/201 (78.1%), WASM 158/201 (78.6%). Silent wrong values were 9 / 9 / 8. Internal errors were 9 in every config.

After the Implemented-chapter ICE fence reopen fix on 2026-12-21: default 154/201 (76.6%), interpreter 154/201 (76.6%), WASM 155/201 (77.1%). Silent wrong values were 11 / 11 / 10. Internal errors were 10 in every config.

After the method-table leftovers fix on 2026-12-21: default 153/201 (76.1%), interpreter 153/201 (76.1%), WASM 154/201 (76.6%). Silent wrong values were 11 / 11 / 10. Internal errors were 11 in every config.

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
