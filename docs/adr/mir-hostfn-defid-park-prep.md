# MIR HostFn arity / DefId / thick residual park-prep

**Status:** **Implemented** (merged C-3fw · C-3fx · C-3fy · C-3fz; 2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**C-3** remains **`[~]`**. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

### Census index

| Window | Census |
|--------|--------|
| C-3fw | [`c-3fw-mir-call-host-dual-variable-park-prep-census`](../../plan/harness/census-docs/c-3fw-mir-call-host-dual-variable-park-prep-census.md) |
| C-3fx | [`c-3fx-defid-stable-identity-park-prep-census`](../../plan/harness/census-docs/c-3fx-defid-stable-identity-park-prep-census.md) |
| C-3fy | [`c-3fy-mir-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-3fy-mir-thick-residual-park-prep-census.md) |
| C-3fz | [`c-3fz-hostfn-arity-pilot-honesty-repair-census`](../../plan/harness/census-docs/c-3fz-hostfn-arity-pilot-honesty-repair-census.md) |

## C-3fw — HostFn dual / variable arity strategy park-prep

**Status:** **Implemented** (2026-12-01).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Census:** [`c-3fw-mir-call-host-dual-variable-park-prep-census`](../../plan/harness/census-docs/c-3fw-mir-call-host-dual-variable-park-prep-census.md).  
**Prior closeout:** [`c-3fv-mir-call-host-arity-pilot-closeout-census`](../../plan/harness/census-docs/c-3fv-mir-call-host-arity-pilot-closeout-census.md).

## Decision

HostFn **fixed-arity** MIR081 pilot closeout was claimed at **623 / 632** (C-3fv) with **9** deferred `None`. **C-3fz** honesty repair corrects the live ledger to **622 / 632** with **10** deferred `None` (adds `RandomNextInt64`). This window documented **why** the dual/variable set parks and the **unlock bar**; it does **not** grow the table.

## Buckets (still None)

| Bucket | HostFnId | Why not a single `(pop, push)` |
|--------|----------|-------------------------------|
| Select varargs | `ChannelSelect`, `ChannelSelectTimeout`, `ChannelSelectDefault`, `ChannelSelectMixedAwait` | Select arm count / timeout / default / mixed-await shapes vary by call site |
| Codable dual | `CodableEncode`, `CodableDecode` | Encode/decode surface is dual-shaped (type + value paths), not one fixed stack delta |
| Variable / unstable | `TaskDetach`, `ReflectSpecialization` | Detach / specialization arity is not a stable canonical pair in the current registry model |
| WithOpenFail | `FileWithOpenFail` | Fail sibling of graduated `FileWithOpen (3,1)`; fail path is not the same honest fixed arity |
| Random 0\|1-arg | `RandomNextInt64` | **C-3fz**：VM 0\|1-arg variable；≠ fake `(1,1)` |

## Park strategy (current floor)

- Known fixed-arity pilot entries → underflow / mismatch → **MIR081** (reuse `verify_mir_call_host_arity_floor`).
- Unknown index **and** deferred dual/variable (arity `None`) → **abandon** (not MIR081; not suite1 CallHost red).
- Do **not** promote CallHost into C-3d suite1 for these deferred HostFns.
- Do **not** write a fake single `(pop, push)` for any deferred entry.

## Unlock conditions (thick window; not product default next)

A future ADR must define one of:

- min/max arity bounds checked by the floor, or
- tagged / operand-encoded shapes, or
- per-host multi-entry tables with explicit verification rules,

**before** any deferred HostFn may enter `host_fn_arity`. Until then: maintain None; honest pilot size is **622** (**C-3fz**).

## Non-claims

- ≠ HostFn full arity GA / ≠ dual entry into the table this window  
- ≠ new MIR diagnostic codes / ≠ suite1 CallHost change  
- ≠ C-0e unpark / ≠ C-3 / C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = dual GA (default remains **park C-0e**)

## Follow-up (C-3fy / C-3fz)

Dual/variable deferred set stays parked. Remaining **MIR thick residuals** outside dual/DefId are inventoried in [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md). Pilot count honesty (**622/10**, includes `RandomNextInt64`) is corrected in [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md).

## C-3fx — DefId / stable identity strategy park-prep

**Status:** **Implemented** (2026-12-01).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Census:** [`c-3fx-defid-stable-identity-park-prep-census`](../../plan/harness/census-docs/c-3fx-defid-stable-identity-park-prep-census.md).  
**Prior thin floors:** C-3j (**MIR010**) · C-3cf (**MIR082**) · C-3h (`MirModIndex` / **MIR008**).

## Decision

HostFn fixed-arity + dual park-prep are closed (C-3fv / C-3fw). The remaining C-3 identity debt is **thick**: full DefId graph, `Call(ModuleId)` IR, and stdlib `owner_module` populate. This window documents **why** those stay parked and the **unlock bar**; it does **not** implement populate or new MIR codes.

## Landed boundary (keep)

| Floor | Code | Behavior |
|-------|------|----------|
| Optional owner Def | **MIR010** | OOB `owner_module`; duplicate `(owner, name)`; all `None` OK |
| Owned Def↔FnIndex | **MIR082** | Owned defs must match `MirFnIndex` name/slot; all `None` OK |
| Module name index | **MIR008** | Dense `module_names` / stem collision — **≠** call-by-ModuleId |

## Buckets (still park)

| Bucket | Why park |
|--------|----------|
| **Call(ModuleId) IR** | `MirOp::Call` remains **name-based** (`SmolStr`); no ModuleId call form |
| **stdlib `owner_module` populate** | stdlib / merge paths keep `owner_module: None`; user/entry populate only (C-3j) |
| **Full DefId graph** | Thin MIR010/MIR082 ≠ cross-crate symbols, multi-module **required** owner, or complete identity graph |

## Park strategy (current)

- All-`None` modules continue to pass Def / Def↔Fn floors (stdlib-style).
- Known owned mismatches → **MIR010** / **MIR082** (reuse existing floors).
- Do **not** invent Call(ModuleId) or require owner on every function this window.
- Do **not** claim C-3 `[x]`.

## Unlock conditions (thick window; not product default next)

A future ADR must define, before any of the three buckets unpark:

- Call-by-ModuleId (or equivalent stable callee identity) IR + verifier rules, and/or
- Honest stdlib `owner_module` populate policy (including merge), and/or
- Required-owner / full DefId graph semantics across modules/crates,

with fail-closed diagnostics. Until then: keep optional owner; name-based `Call`; stdlib None.

## Non-claims

- ≠ full DefId GA / ≠ Call(ModuleId) IR / ≠ stdlib owner populate this window  
- ≠ new MIR diagnostic codes / ≠ suite1 CallHost change / ≠ HostFn table growth  
- ≠ C-0e unpark / ≠ C-3 / C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = DefId GA (default remains **park C-0e**)

## Follow-up (C-3fy)

Post–DefId park-prep, remaining **MIR thick residuals** (exception · callee semantics · CFG/emit · φ/remap) are inventoried in [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md). DefId / dual buckets stay parked; **C-3 remains `[~]`**; product default next remains **park C-0e**.

## C-3fy — MIR thick residual park-prep inventory

**Status:** **Implemented** (2026-12-04).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) · [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md).  
**Census:** [`c-3fy-mir-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-3fy-mir-thick-residual-park-prep-census.md).

## Decision

HostFn fixed-arity pilot (C-3fv), dual/variable park-prep (C-3fw), and DefId/stable-identity park-prep (C-3fx) are closed. The remaining C-3 debt outside those buckets is still **thick**: full exception semantics, callee/MirOp call semantics GA, CFG/emit path-sensitive height (**C-3cb**), and φ/remap/local-type metadata. This window **inventories** those four buckets and the unlock bar; it does **not** add MIR diagnostic codes, does **not** implement C-3cb emit fixes, and does **not** claim **C-3 `[x]`**. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Codes / windows | Boundary |
|---------|-----------------|----------|
| Exception structure | **MIR009** / **MIR085** / **MIR070** (C-3i/cj/…) | Depth / BeginTry∈succ / stack — **≠** full exception GA |
| Callee height floors | **MIR065**–**079** / **MIR016** (CallIndirect/Closure/Super/…) | Height / unknown-name — **≠** full arity / init-self GA |
| Branch / nil | **MIR007** / **MIR074** / **MIR084** | Tag / empty-stack JumpIfNil / succ — **≠** path-sensitive height |
| Locals / globals / φ structure | **MIR011**–**018** / **MIR030**–**031** | Slot / length floors — **≠** cross-block φ / trim remap GA |
| DefId / dual (already park-prep) | C-3fx / C-3fw | **Do not reopen** in this window |

## Buckets (still park)

| Bucket | Why park |
|--------|----------|
| **1. Full exception GA** | Propagation / pairing / cross-block catch product semantics beyond MIR009/085/070 |
| **2. Callee / MirOp call-semantics GA** | CallIndirect / CallClosure / CallSuper(init) full arity; IteratorNext success vs exhausted stack effects |
| **3. CFG / emit path-sensitive** | JumpIfNil path-sensitive height; **C-3cb** Wasm W001 emit tracker — tip green → **不插队** |
| **4. φ / remap / local-type metadata** | trim remap, global name table·remap, locals types, cross-block φ |

## Unlock checklist (thick; not product default next)

Before any of the four buckets unpark, a future ADR must define:

1. Fail-closed diagnostics + verifier story for that bucket, and  
2. Hard KPI gates (wasm 46/46, browser 0, existing mir_floor regress), and  
3. Explicit non-reopen of C-3fw dual / C-3fx DefId park-prep buckets,

with census. Until then: keep thin floors; **C-3 remains `[~]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse existing MIR floors; no new MIR codes this window.  
- **C-3cb** remains parked / **不插队** (fixture green ≠ path-sensitive GA).  
- Do **not** expand HostFn pilot or dual-into-table.  
- Do **not** claim C-3 / C-0e / C-5 `[x]`.

## Non-claims

- ≠ full exception GA / ≠ callee arity GA / ≠ C-3cb emit fix / ≠ φ·remap GA  
- ≠ new MIR diagnostic codes / ≠ HostFn table growth / ≠ DefId populate  
- ≠ MethodId unlock#3 / ≠ MethodId GA / ≠ C-0e unpark  
- ≠ C-3 / C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = C-3 thick GA（default remains **park C-0e**）

## C-3fz — HostFn arity pilot honesty repair (622/10)

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`c-3fv-mir-call-host-arity-pilot-closeout-census`](../../plan/harness/census-docs/c-3fv-mir-call-host-arity-pilot-closeout-census.md) · [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) · [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md).  
**Census:** [`c-3fz-hostfn-arity-pilot-honesty-repair-census`](../../plan/harness/census-docs/c-3fz-hostfn-arity-pilot-honesty-repair-census.md).

## Decision

C-3fv/C-3fw SSOT and contracts claimed fixed-arity pilot **623 / 632** with **9** deferred `None`. Measured `host_fn_arity` was **622 Some / 10 None**. The tenth deferred HostFn is **`RandomNextInt64`**: VM `host_random_next_int64` accepts **0|1-arg** (variable), so it must **not** pretend a single fixed `(pop, push)`. This window **corrects the ledger** to **622 / 10** and folds `RandomNextInt64` into the deferred inventory. It does **not** write a fake fixed arity, does **not** dual-into-table, and does **not** claim **C-3 `[x]`**. **C-0e** remains **`[-]`**.

## Corrected ledger

| Metric | C-3fv/fw claimed | C-3fz honest |
|--------|------------------|--------------|
| `host_fn_arity` Some | 623 | **622** |
| `host_fn_arity` None | 9 | **10** |
| `HostFnId::all().len()` | 632 | **632** |

## Deferred `None` (10)

C-3fw dual/variable nine, plus:

| HostFnId | Why deferred |
|----------|--------------|
| **`RandomNextInt64`** | VM 0\|1-arg variable shape；registry comment already deferred (C-3en)；≠ fake `(1,1)` |

## Park strategy (keep)

- Fixed pilot entries → **MIR081** on underflow/mismatch.  
- Deferred / unknown → **abandon** (≠ MIR081).  
- Do **not** re-table `RandomNextInt64` as fixed arity.  
- Do **not** claim C-3 / C-0e / C-5 `[x]`.

## Non-claims

- ≠ dual HostFn entry into `host_fn_arity` / ≠ HostFn full arity GA  
- ≠ new MIR codes / ≠ C-3cb / ≠ four thick buckets GA  
- ≠ C-0e unpark / ≠ MethodId unlock#3 / ≠ maturity bump  
- ≠ product default next = dual GA（default remains **park C-0e**）


## Historical path aliases (for link/contract continuity)

- `c-3fw-dual-hostfn-arity-park-prep`
- `c-3fx-defid-stable-identity-park-prep`
- `c-3fy-mir-thick-residual-park-prep`
- `c-3fz-hostfn-arity-pilot-honesty-repair`
