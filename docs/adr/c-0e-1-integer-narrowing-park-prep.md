# C-0e-1 — Integer narrowing strategy park-prep

**Status:** **Implemented** (2026-12-01).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Census:** [`c-0e-1-integer-narrowing-park-prep-census`](../../plan/harness/census-docs/c-0e-1-integer-narrowing-park-prep-census.md).  
**Prior:** [`c-0e-0-s008-park-prep-census`](../../plan/harness/census-docs/c-0e-0-s008-park-prep-census.md) (S008 = cross-actor).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window documents **current** narrowing honesty and clears the C-0e-0 residual in `language-reference/02-types` (S008 ≠ narrowing). It does **not** add compile-time narrowing fail-closed GA.

## Landed boundary (keep)

| Piece | Behavior today |
|-------|----------------|
| `is_integer_narrowing` + `type_checker::is_compatible` | Same-sign integer narrow (e.g. `Int` → `Int8`) **allowed** on assign/init |
| Out-of-range at runtime | **R003** via `NumericCast` (≠ silent truncate) |
| Wrong literal suffix (`8i16` → `Int8`) | **S004** |
| Out-of-range literal | **S011** |
| **S008** | Cross-actor field access only (C-0e-0) |

## Buckets (still park)

| Bucket | Why park |
|--------|----------|
| Compile-time integer narrowing **GA** | No full assign/call/`as` fail-closed static gate; still relies on runtime R003 for OOR values |
| `NumericCast` static semantics GA | MIR037 is stack-height only; not full product static policy |
| R003 ↔ static boundary productization | Unlock needs one consistent fail-closed story across sinks |

## Unlock conditions (thick **C-0e**; not product default next)

A future ADR must define a single fail-closed static policy for same-sign narrowing (and how it interacts with `as` / `as?` / assign / call) **before** unparking C-0e. Until then: keep `is_integer_narrowing` allow + R003 OOR; S008 stays actor-only.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity or semantic-dimension bump  
- ≠ expand C-0f…u Unknown sinks / ≠ MIR / HostFn / DefId changes  
- ≠ product default next = narrowing GA (default remains **park C-0e**)
