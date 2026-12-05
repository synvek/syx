# Integer narrowing and literal static boundary

**Status:** **Implemented** (merged C-0e-1…C-0e-10; 2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Scope:** park-prep for integer narrowing GA + thin honesty floors for literal/`Group`/Unary/`as` + MIR infer.  
**C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

### Census index

| Window | Census |
|--------|--------|
| C-0e-1 | [`c-0e-1-integer-narrowing-park-prep-census`](../../plan/harness/census-docs/c-0e-1-integer-narrowing-park-prep-census.md) |
| C-0e-2 | [`c-0e-2-integer-narrowing-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-0e-2-integer-narrowing-thick-residual-park-prep-census.md) |
| C-0e-3 | [`c-0e-3-integer-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-3-integer-as-literal-static-boundary-census.md) |
| C-0e-4 | [`c-0e-4-paren-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-4-paren-as-literal-static-boundary-census.md) |
| C-0e-5 | [`c-0e-5-float-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-5-float-as-literal-static-boundary-census.md) |
| C-0e-6 | [`c-0e-6-assign-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-6-assign-group-literal-static-boundary-census.md) |
| C-0e-7 | [`c-0e-7-cast-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-7-cast-unary-literal-static-boundary-census.md) |
| C-0e-8 | [`c-0e-8-assign-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-8-assign-unary-literal-static-boundary-census.md) |
| C-0e-9 | [`c-0e-9-mir-group-unary-infer-census`](../../plan/harness/census-docs/c-0e-9-mir-group-unary-infer-census.md) |
| C-0e-10 | [`c-0e-10-assign-float-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-10-assign-float-group-literal-static-boundary-census.md) |

## C-0e-1 — Integer narrowing strategy park-prep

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

## Follow-up (C-0e-2)

Thick narrowing residuals are inventoried as four buckets + Unlock checklist in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-2-integer-narrowing-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-0e-2-integer-narrowing-thick-residual-park-prep-census.md)).
**C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-2 as C-0e unpark or compile-time narrowing GA.

## C-0e-2 — Integer narrowing thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-0 S008=actor.  
**Census:** [`c-0e-2-integer-narrowing-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-0e-2-integer-narrowing-thick-residual-park-prep-census.md).  
**Mirror:** [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) / [`macro-embed-thick-residual-park-prep`](macro-embed-thick-residual-park-prep.md) / [`host-methodid-park-prep`](host-methodid-park-prep.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. C-0e-0 fixed S008=actor; C-0e-1 documented three park buckets and a paragraph-level unlock condition. This window **formalizes** those residuals as **four buckets + Unlock checklist** (C-3fy/C-5i shape); it does **not** change `is_integer_narrowing`, does **not** change `type_checker`, does **not** install compile-time narrowing fail-closed GA, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| S008 = cross-actor | **C-0e-0** | Field access across actors → **S008** — **≠** narrowing |
| Same-sign narrow allow | **C-0e-1** | `is_integer_narrowing` + assign/init **allowed** |
| OOR at runtime | **C-0e-1** | **R003** via `NumericCast` — **≠** silent truncate |
| Wrong literal suffix | **C-0e-1** | `8i16` → `Int8` → **S004** |
| OOR literal | existing | **S011** |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Compile-time integer narrowing GA** | Full assign/call/`as` static fail-closed gate | `is_integer_narrowing` allow + R003 OOR |
| **2. NumericCast static semantics GA** | Product static policy beyond stack height | MIR037 stack-height only; runtime R003 |
| **3. R003 ↔ static boundary productization** | One consistent fail-closed story | Literal **S011**; wrong suffix **S004** |
| **4. Cross-sink unify（assign / call / `as` / `as?`）** | Single policy covering all sinks | C-0e-1 unlock paragraph; S008=actor (C-0e-0) |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must define **for each bucket above**:

1. Fail-closed static policy (and how it interacts with assign / call / `as` / `as?`), and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c0e1_*` / `c0e0_*`), and  
3. Explicit non-reopen of **C-0e-0** / **C-0e-1** / MethodId park-prep ledgers,

with census. Until then: keep `is_integer_narrowing` allow + R003 OOR; S008 stays actor-only; **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse C-0e-0/1 boundaries; no `type_checker` / `is_integer_narrowing` change this window.  
- Do **not** invent new static narrowing diagnostics.  
- Do **not** rewrite S008 as narrowing.  
- Do **not** install MethodId unlock#3 from this window.  
- Do **not** claim C-0e / C-3 / C-5 `[x]` / maturity or semantic-dimension bump.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ compile-time narrowing GA  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ NumericCast static GA / ≠ MIR037 productization  
- ≠ MethodId unlock#3 实装 / ≠ C-3/C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = narrowing GA（default remains **park C-0e**）

## Follow-up (C-0e-3)

Forced-`as` integer-literal static boundary (S011/S004 on `Expr::Cast`; ≠ `as?` / ≠ change `is_integer_narrowing`) lands in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-3-integer-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-3-integer-as-literal-static-boundary-census.md)).
Thin slice of buckets **3/4** only; **C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-3 as C-0e unpark or full narrowing GA.

## Related

- Prior strategy: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Thin progress: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-2

## C-0e-3 — Forced-`as` integer literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-1 · C-0e-0.  
**Census:** [`c-0e-3-integer-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-3-integer-as-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes a honesty gap on **forced `as` (`Expr::Cast`)**: integer literals that already fail assign with **S011** / **S004** must fail the same way under `as`, instead of silently wrapping at runtime.

- `128 as Int8` → **S011** (reuse `check_literal_in_range`)
- `8i16 as Int8` → **S004** (same-shape as assign wrong-suffix)
- Variable `n as Int8` OOR → still **R003**
- `as?` (`Expr::OptionalCast`) → **unchanged** (OOR → nil)

Does **not** change `is_integer_narrowing`, does **not** change `type_checker` compatibility, does **not** rewrite `as?`, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed (forced-`as` literals only)

| Sink | Before | After (C-0e-3) |
|------|--------|----------------|
| `let x: Int8 = 128` | **S011** | **S011** (unchanged) |
| `128 as Int8` | silent wrap | **S011** |
| `let x: Int8 = 8i16` | **S004** | **S004** (unchanged) |
| `8i16 as Int8` | silent / wrap path | **S004** |
| `n as Int8` (variable OOR) | **R003** | **R003** |
| `n as? Int8` OOR | nil | nil |

## Relation to C-0e-2 buckets 3 / 4

| Bucket (C-0e-2) | This window |
|-----------------|-------------|
| **3. R003 ↔ static boundary productization** | Thin slice: forced-`as` **integer literals** now share assign’s **S011/S004** static gate |
| **4. Cross-sink unify（assign / call / `as` / `as?`）** | Only forced-`as` **literal** arm; assign/call already gated; `as?` + variable `as` still runtime |

≠ full bucket-1 compile-time narrowing GA · ≠ NumericCast static GA · ≠ `as?` productization.

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket**:

1. Fail-closed static policy across assign / call / `as` / `as?`, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c0e0_*` / `c0e1_*` / `c0e2_*` / `c0e3_*`), and  
3. Explicit non-reopen of C-0e-0/1/2/3 thin floors,

with census. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity or semantic-dimension bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ assign/call full narrowing GA / ≠ MethodId unlock#3  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  
- ≠ product default next = narrowing GA（default remains **park C-0e**）

## Follow-up (C-0e-4)

Paren / nested-`Group` forced-`as` integer literals share the same S011/S004 gate in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-4-paren-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-4-paren-as-literal-static-boundary-census.md)).
**C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-4 as C-0e unpark, float-as-int gate, or assign-side Group peel.

## Related

- Prior inventory: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Strategy: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Thin progress: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-3

## C-0e-4 — Paren forced-`as` integer literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-2 · C-0e-1 · C-0e-0.  
**Census:** [`c-0e-4-paren-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-4-paren-as-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the honesty gap left by C-0e-3: parenthesized integer literals under forced `as` (`Expr::Cast`) must share the same **S011** / **S004** static gate as bare literals, instead of compiling and failing at runtime with **R003**.

- `(128) as Int8` / `((128)) as Int8` → **S011**
- `(8i16) as Int8` → **S004**
- `(128) as? Int8` → still runtime **nil** (`OptionalCast` unchanged)
- Bare `128 as Int8` → still **S011** (C-0e-3)

Implementation: peel nested `Expr::Group` only (not Unary/Call), then reuse C-0e-3 `check_forced_as_integer_literal`.

Does **not** change `is_integer_narrowing`, does **not** change `type_checker`, does **not** rewrite `as?`, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Follow-up (C-0e-5)

Float-literal forced-`as` → integer static **S004** lands in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-5-float-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-5-float-as-literal-static-boundary-census.md)).
**C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-5 as C-0e unpark, assign Group peel, or Unary peel.

## Honesty gap closed

| Sink | Before (post C-0e-3) | After (C-0e-4) |
|------|----------------------|----------------|
| `128 as Int8` | **S011** | **S011** |
| `(128) as Int8` | compile → **R003** | **S011** |
| `((128)) as Int8` | compile → **R003** | **S011** |
| `(8i16) as Int8` | no static S004 | **S004** |
| `(128) as? Int8` | nil | nil |

## Relation to C-0e-2 / C-0e-3

| Prior | This window |
|-------|-------------|
| C-0e-3 bare integer literal `as` | Extended to Group-peeled operands |
| Bucket 3 / 4 thin slice | Same bucket; paren form only |
| Assign-side `(128)` | **Not** aligned this window (follow-up note) |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e4_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ float-literal `as` int static gate (**C-0e-5**)  
- ≠ assign-side Group peel / ≠ MethodId unlock#3  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Related

- Prior thin floor: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Thin progress: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Inventory: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-4

## C-0e-5 — Forced-`as` float-literal → integer static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-3 · C-0e-2.  
**Census:** [`c-0e-5-float-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-5-float-as-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the honesty gap: float literals that fail assign with **S004** (`let x: Int8 = 1.5`) must fail the same way under forced `as`, instead of silently truncating (`1.5 as Int8` → `1`) or paren-path **R003**.

- `1.5 as Int8` / `(1.5) as Int8` → **S004**
- `1.5f32 as Int8` → **S004**
- `1.5 as? Int8` → still runtime (not static S004; `OptionalCast` unchanged)
- Variable `d as Int8` truncate / R003 → **unchanged**

Implementation: extend `check_forced_as_literal_static_boundary` after `peel_groups`: `Literal::Double` + integer `Numeric` target → **S004**.

Does **not** change `is_integer_narrowing`, does **not** change `type_checker`, does **not** rewrite `as?`, does **not** align assign-side Group / Unary peel, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-4) | After (C-0e-5) |
|------|----------------------|----------------|
| `let x: Int8 = 1.5` | **S004** | **S004** |
| `1.5 as Int8` | truncate → `1` | **S004** |
| `(1.5) as Int8` | runtime **R003** | **S004** |
| `1.5f32 as Int8` | truncate | **S004** |
| `1.5 as? Int8` | runtime | runtime |
| `d as Int8` (variable) | truncate / R003 | unchanged |

## Relation to C-0e-2 / C-0e-4

| Prior | This window |
|-------|-------------|
| C-0e-3/4 integer literal `as` | Unchanged |
| Bucket 3 / 4 thin slice | Float-literal forced-`as` → int only |
| Assign Group / Unary peel | **Not** this window |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e5_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ variable float `as` int truncate policy  
- ≠ assign-side Group peel / ≠ Unary peel / ≠ BigInt gate  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Follow-up (C-0e-6)

Assign/let init Group peel (S011/S004 for `(128)` / `(8i16)`) lands in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-6-assign-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-6-assign-group-literal-static-boundary-census.md)).
**C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-6 as C-0e unpark or Cast Unary peel.

## Related

- Prior thin floor: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Bare integer: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Thin progress: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-5

## C-0e-6 — Assign/let Group literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-4 · C-0e-3.  
**Census:** [`c-0e-6-assign-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-6-assign-group-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window mirrors C-0e-4 on the **assign/let init** sink: parenthesized integer literals must share the same **S011** / **S004** static gate as bare literals, instead of compiling and silently narrowing at runtime.

- `let x: Int8 = (128)` / `((128))` → **S011**
- `let x: Int8 = (8i16)` → **S004**
- Bare `let x: Int8 = 128` → still **S011**
- Forced-`as` floors (C-0e-3/4/5) → **unchanged**

Implementation: in `check_assignable_with_literal`, peel nested `Expr::Group` via existing `peel_expr_groups`, then reuse `check_literal_in_range` + suffix **S004**.

Does **not** change `is_integer_narrowing`, does **not** change `type_checker`, does **not** rewrite `as?`, does **not** peel Unary on Cast (`(-128) as Int8` → follow-up), and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-5) | After (C-0e-6) |
|------|----------------------|----------------|
| `let x: Int8 = 128` | **S011** | **S011** |
| `let x: Int8 = (128)` | compile → run `128` | **S011** |
| `let x: Int8 = ((128))` | compile | **S011** |
| `let x: Int8 = (8i16)` | compile | **S004** |
| `(128) as Int8` | **S011** (C-0e-4) | **S011** |

## Relation to C-0e-4 / C-0e-5

| Prior | This window |
|-------|-------------|
| C-0e-4 Cast Group peel | Mirrored on assign/let init |
| C-0e-5 float forced-`as` | Unchanged |
| Cast Unary peel | **Not** this window |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e6_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ Cast Unary peel / ≠ BigInt gate / ≠ MethodId unlock#3  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Follow-up (C-0e-7)

Forced-`as` Unary Neg + integer literal static **S011/S004** lands in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-7-cast-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-7-cast-unary-literal-static-boundary-census.md)).
**C-0e remains `[-]`**; product default next remains **park C-0e**.
Do **not** treat C-0e-7 as C-0e unpark, assign Unary peel, or MIR R003 fix.

## Related

- Cast Group: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Float-as: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Thin progress: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-6

## C-0e-7 — Cast Unary-Neg integer literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-5 · C-0e-4 · C-0e-3.  
**Census:** [`c-0e-7-cast-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-7-cast-unary-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the honesty gap on forced `as` when the operand is a **parenthesized unary negation of an integer literal**: after `peel_groups`, fold one `UnaryOp::Neg` + `Literal::Integer` (via `checked_neg`) and reuse **S011** / **S004**.

- `(-129) as Int8` → **S011**
- `(-8i16) as Int8` → **S004**
- `(-128) as Int8` → static OK (in-range)
- `-128 as Int8` → still **S011** (precedence: `-(128 as Int8)`; unchanged)
- `(-129) as? Int8` → still runtime **nil**

Does **not** change parse precedence, does **not** rewrite `as?`, does **not** peel assign Unary, does **not** fix MIR `infer_expr_init_type` / TypeCast **R003**, does **not** change `is_integer_narrowing` / `type_checker`, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-6) | After (C-0e-7) |
|------|----------------------|----------------|
| `128 as Int8` | **S011** | **S011** |
| `-128 as Int8` | **S011** | **S011** |
| `(-129) as Int8` | compile → **R003** | **S011** |
| `(-8i16) as Int8` | compile → **R003** | **S004** |
| `(-128) as Int8` | compile → **R003** (MIR) | static OK; MIR R003 may remain |
| `(-129) as? Int8` | nil | nil |

## Relation to prior floors

| Prior | This window |
|-------|-------------|
| C-0e-3/4 bare/`Group` int `as` | Extended to Unary Neg after Group peel |
| C-0e-6 assign Group | Unchanged |
| MIR Group/Unary infer | **Not** this window (follow-up) |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e7_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ assign Unary peel / ≠ MIR TypeCast R003 fix  
- ≠ BigInt gate / ≠ MethodId unlock#3  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Follow-up (C-0e-8)

Assign/let Unary Neg peel closed in  
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
(census [`c-0e-8-assign-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-8-assign-unary-literal-static-boundary-census.md)).

Do **not** treat C-0e-8 as C-0e unpark or MIR R003 fix.

## Related

- Assign Unary: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Assign Group: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Cast Group: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-7

## C-0e-8 — Assign/let Unary-Neg integer literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-6 · C-0e-5 · C-0e-4 · C-0e-3.  
**Census:** [`c-0e-8-assign-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-8-assign-unary-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the honesty gap on **assign/let** when the init is a **parenthesized (or bare) unary negation of an integer literal**: after `peel_expr_groups`, fold one `UnaryOp::Neg` + `Literal::Integer` (via `checked_neg`) and reuse **S011** / **S004** (mirror Cast **C-0e-7**).

- `let x: Int8 = (-129)` → **S011**
- `let x: Int8 = (-8i16)` → **S004**
- `let x: Int8 = (-128)` → static OK (in-range)
- `let x: Int8 = ((-129))` → **S011** (Group + Unary)
- `let x: Int8 = -128` → still static OK (in-range; unchanged)
- `(-129) as Int8` → still **S011** (C-0e-7 unchanged)

Does **not** change Cast `check_forced_as_literal_static_boundary`, does **not** rewrite `as?`, does **not** fix MIR `infer_expr_init_type` / TypeCast **R003**, does **not** change `is_integer_narrowing` / `type_checker`, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-7) | After (C-0e-8) |
|------|----------------------|----------------|
| `let x: Int8 = (128)` | **S011** | **S011** |
| `let x: Int8 = (-129)` | compile (escape) | **S011** |
| `let x: Int8 = (-8i16)` | compile (escape) | **S004** |
| `let x: Int8 = (-128)` | compile | static OK |
| `let x: Int8 = ((-129))` | compile (escape) | **S011** |
| `let x: Int8 = -128` | static OK | static OK |
| `(-129) as Int8` | **S011** | **S011** |

## Relation to prior floors

| Prior | This window |
|-------|-------------|
| C-0e-6 assign Group | Extended to Unary Neg after Group peel |
| C-0e-7 Cast Unary | Mirrored on assign/let (≠ Cast rework) |
| MIR Group/Unary infer | **Not** this window (follow-up) |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e8_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ Cast-side rework (C-0e-7 closed) / ≠ MIR TypeCast R003 fix  
- ≠ BigInt gate / ≠ MethodId unlock#3  
- assign float `(1.5)` Group closed in C-0e-10 (see below)  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Follow-up (C-0e-9)

MIR Group/Unary `infer_expr_init_type` closed in  
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
(census [`c-0e-9-mir-group-unary-infer-census`](../../plan/harness/census-docs/c-0e-9-mir-group-unary-infer-census.md)).

Do **not** treat C-0e-9 as C-0e unpark or NumericCast static GA.

## Related

- MIR infer: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Cast Unary: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Assign Group: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-8

## C-0e-9 — MIR Group/Unary infer (NumericCast honesty)

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-7 · C-0e-6.  
**Census:** [`c-0e-9-mir-group-unary-infer-census`](../../plan/harness/census-docs/c-0e-9-mir-group-unary-infer-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the **static OK / MIR TypeCast R003** honesty gap: `infer_expr_init_type` peels nested `Expr::Group` and folds one `UnaryOp::Neg` + `Literal::Integer` (`checked_neg`) so cast / assign narrowing emit can select **NumericCast** instead of falling back to `CallHost(TypeCast)`.

- `print((-128) as Int8)` → **-128** (≠ R003)
- `let x: Int8 = (-128); print(x)` → **-128**
- `(128) as Int8` → still **S011**
- `-128 as Int8` → still **S011**
- variable `n as Int8` OOR → still **R003**

Does **not** change semantic static gates (C-0e-3…8), does **not** change `is_integer_narrowing` / `type_checker`, does **not** rewrite `as?`, does **not** deliver NumericCast static-semantics GA (C-0e-2 bucket), and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-8) | After (C-0e-9) |
|------|----------------------|----------------|
| `(-128) as Int8` | static OK; MIR TypeCast → R003 risk | static OK; NumericCast; runs **-128** |
| `let x: Int8 = (-128)` | static OK; may miss narrow cast | runs **-128** |
| `(128) as Int8` | **S011** | **S011** |
| `-128 as Int8` | **S011** | **S011** |
| `n as Int8` OOR | **R003** | **R003** |

## Relation to prior floors

| Prior | This window |
|-------|-------------|
| C-0e-7 Cast Unary static | Unchanged; MIR now matches in-range case |
| C-0e-8 assign Unary static | Unchanged; MIR assign narrow benefits |
| NumericCast static GA (C-0e-2) | **Not** this window |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e10_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker` / ≠ semantic rework  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ NumericCast static-semantics GA / ≠ BigInt gate / ≠ MethodId unlock#3  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Follow-up (C-0e-10)

Assign float-Group literal static boundary closed in
[`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)
(census [`c-0e-10-assign-float-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-10-assign-float-group-literal-static-boundary-census.md)).

Do **not** treat C-0e-10 as C-0e unpark.

## Related

- Assign Unary: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Cast Unary: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-9


## C-0e-10 — Assign/let float-Group literal static boundary

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`integer-narrowing-literal-static-boundary`](integer-narrowing-literal-static-boundary.md) · C-0e-9 · C-0e-8 · C-0e-5.  
**Census:** [`c-0e-10-assign-float-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-10-assign-float-group-literal-static-boundary-census.md).

## Decision

**C-0e** (integer narrowing GA / true unpark) remains **`[-]`**. This window closes the Cast↔assign float symmetry seam: after `peel_expr_groups` (+ Unary Neg integer fold unchanged), when the peeled value is `Literal::Double` and the annotation is an integer `TypeId::Numeric`, emit **S004** and early-return (mirror cast **C-0e-5**).

- `let x: Int8 = 1.5` → **S004**
- `let x: Int8 = (1.5)` / `((1.5))` → **S004** (literal-gate path after Group peel)
- `let x: Int8 = 1.5f32` → **S004**
- `let x: Double = (1.5)` → static OK
- `1.5 as Int8` → still **S004** (C-0e-5 unchanged)

Does **not** change Cast `check_forced_as_literal_static_boundary`, does **not** rewrite `as?`, does **not** change `is_integer_narrowing` / `type_checker`, does **not** change MIR, and does **not** unpark **C-0e**. Product default next remains **park C-0e**.

## Honesty gap closed

| Sink | Before (post C-0e-9) | After (C-0e-10) |
|------|----------------------|----------------|
| `let x: Int8 = 1.5` | **S004** (generic / legacy) | **S004** (literal Double gate) |
| `let x: Int8 = (1.5)` | **S004** via generic `check_assignable` | **S004** via peel + Double gate |
| `let x: Int8 = ((1.5))` | **S004** (generic) | **S004** (literal gate) |
| `let x: Int8 = 1.5f32` | **S004** | **S004** |
| `let x: Double = (1.5)` | static OK | static OK |
| `1.5 as Int8` | **S004** | **S004** |

## Relation to prior floors

| Prior | This window |
|-------|-------------|
| C-0e-5 cast float | Mirrored on assign/let after peel |
| C-0e-6 assign Group | Integer peel unchanged; Double arm added |
| C-0e-8/9 Unary / MIR | Unchanged |

## Unlock checklist (thick **C-0e**; not product default next)

Before **C-0e** may unpark, a future ADR must still define **for each C-0e-2 bucket** with KPI gates including `c0e0_*`…`c0e10_*`. Until then: **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Non-claims

- ≠ C-0e unpark / ≠ C-0e `[x]` / ≠ maturity bump  
- ≠ change `is_integer_narrowing` / ≠ change `type_checker`  
- ≠ `Expr::OptionalCast` / `as?` behavior change  
- ≠ Cast-side rework (C-0e-5 closed) / ≠ MIR change  
- ≠ BigInt gate / ≠ MethodId unlock#3 / ≠ NumericCast static GA  
- ≠ claim C-3 / C-5 / C-7 / C-8 `[x]`  

## Related

- Cast float: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Assign Group: [`integer-narrowing-literal-static-boundary.md`](integer-narrowing-literal-static-boundary.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0e / C-0e-10


## Historical path aliases (for link/contract continuity)

- `c-0e-1-integer-narrowing-park-prep`
- `c-0e-2-integer-narrowing-thick-residual-park-prep`
- `c-0e-3-integer-as-literal-static-boundary`
- `c-0e-4-paren-as-literal-static-boundary`
- `c-0e-5-float-as-literal-static-boundary`
- `c-0e-6-assign-group-literal-static-boundary`
- `c-0e-7-cast-unary-literal-static-boundary`
- `c-0e-8-assign-unary-literal-static-boundary`
- `c-0e-9-mir-group-unary-infer`
- `c-0e-10-assign-float-group-literal-static-boundary`
