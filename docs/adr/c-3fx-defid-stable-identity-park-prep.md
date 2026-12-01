# C-3fx — DefId / stable identity strategy park-prep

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
