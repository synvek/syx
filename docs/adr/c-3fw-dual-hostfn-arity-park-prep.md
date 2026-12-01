# C-3fw — HostFn dual / variable arity strategy park-prep

**Status:** **Implemented** (2026-12-01).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Census:** [`c-3fw-mir-call-host-dual-variable-park-prep-census`](../../plan/harness/census-docs/c-3fw-mir-call-host-dual-variable-park-prep-census.md).  
**Prior closeout:** [`c-3fv-mir-call-host-arity-pilot-closeout-census`](../../plan/harness/census-docs/c-3fv-mir-call-host-arity-pilot-closeout-census.md).

## Decision

HostFn **fixed-arity** MIR081 pilot is closed at **623 / 632** (C-3fv). The remaining **9** HostFns stay `host_fn_arity == None` until a **separate** ADR defines a multi-shape arity model. This window documents **why** they park and the **unlock bar**; it does **not** grow the table.

## Buckets (still None)

| Bucket | HostFnId | Why not a single `(pop, push)` |
|--------|----------|-------------------------------|
| Select varargs | `ChannelSelect`, `ChannelSelectTimeout`, `ChannelSelectDefault`, `ChannelSelectMixedAwait` | Select arm count / timeout / default / mixed-await shapes vary by call site |
| Codable dual | `CodableEncode`, `CodableDecode` | Encode/decode surface is dual-shaped (type + value paths), not one fixed stack delta |
| Variable / unstable | `TaskDetach`, `ReflectSpecialization` | Detach / specialization arity is not a stable canonical pair in the current registry model |
| WithOpenFail | `FileWithOpenFail` | Fail sibling of graduated `FileWithOpen (3,1)`; fail path is not the same honest fixed arity |

## Park strategy (current floor)

- Known fixed-arity pilot entries → underflow / mismatch → **MIR081** (reuse `verify_mir_call_host_arity_floor`).
- Unknown index **and** deferred dual/variable (arity `None`) → **abandon** (not MIR081; not suite1 CallHost red).
- Do **not** promote CallHost into C-3d suite1 for these 9.
- Do **not** write a fake single `(pop, push)` for any of the 9.

## Unlock conditions (thick window; not product default next)

A future ADR must define one of:

- min/max arity bounds checked by the floor, or
- tagged / operand-encoded shapes, or
- per-host multi-entry tables with explicit verification rules,

**before** any of the 9 may enter `host_fn_arity`. Until then: maintain None; pilot size stays **623**.

## Non-claims

- ≠ HostFn full arity GA / ≠ dual entry into the table this window  
- ≠ new MIR diagnostic codes / ≠ suite1 CallHost change  
- ≠ C-0e unpark / ≠ C-3 / C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = dual GA (default remains **park C-0e**)
