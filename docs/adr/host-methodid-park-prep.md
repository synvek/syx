# Host / stdlib MethodId park-prep

**Status:** **Implemented** (merged C-0v6 · C-0v8e · C-0v8f · C-0v8g; 2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**MethodId GA** remains **parked**. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

### Census index

| Window | Census |
|--------|--------|
| C-0v6 | [`c-0v6-host-methodid-park-prep-census`](../../plan/harness/census-docs/c-0v6-host-methodid-park-prep-census.md) |
| C-0v8e | [`c-0v8e-methodid-unlock-bar-residual-census`](../../plan/harness/census-docs/c-0v8e-methodid-unlock-bar-residual-census.md) |
| C-0v8f | [`c-0v8f-methodid-dual-track-unlock1-park-prep-census`](../../plan/harness/census-docs/c-0v8f-methodid-dual-track-unlock1-park-prep-census.md) |
| C-0v8g | [`c-0v8g-methodid-unlock3-fail-closed-park-prep-census`](../../plan/harness/census-docs/c-0v8g-methodid-unlock3-fail-closed-park-prep-census.md) |

## C-0v6 — host/stdlib MethodId strategy park-prep

**Status:** **Implemented** (2026-12-02).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Census:** [`c-0v6-host-methodid-park-prep-census`](../../plan/harness/census-docs/c-0v6-host-methodid-park-prep-census.md).  
**Prior:** C-0j/w (user mangled `function_params` sink) · C-0v5 (SyxHost SIMD facade; wasm 46/46) · C-3fx (DefId park-prep style).

## Decision

**Host/stdlib MethodId typing GA** remains **parked**. This window documents the **dual track** (registry `TYPE_METHODS` / `MethodId` vs mangled SyxHost/`function_params` sinks), inventories residual dishonest SyxHost façades outside SIMD, and states the **unlock bar**. It does **not** wire Unknown→ground across MethodId call sites, and does **not** batch-fix non-SIMD façades.

## Landed boundary (keep)

| Piece | Behavior today |
|-------|----------------|
| User Struct/Class methods | Mangled `function_params` + `check_unknown_to_ground_sink` → **S004** (C-0j) |
| User `extension` methods | Same mangled sink (C-0w); ≠ host MethodId GA |
| `enum SyxHost` static facades | Collected as extension methods; positional/label + param types checked (C-0v5 SIMD path) |
| Builtin MethodId | `lookup_type_method` / `lookup_array_method` + return special-cases in `semantic_analyze_call` / `semantic_analyzer`; **not** the C-0j mangled sink table |
| Soft arm | `(_, InferenceVar)` retained; bare Unknown / found-Object soft arms stay closed (C-0a+/C-0v) |

## Buckets (still park)

| Bucket | Why park |
|--------|----------|
| **MethodId Unknown→ground sink GA** | MethodId / `TYPE_METHODS` call path forks from mangled `SyxHost_*` / user method params; full sink would re-shape stdlib typing |
| **Generic extension / stdlib MethodId typing GA** | Open formals (`Element`/`Key`) + registry return tables; thick productization |
| **SyxHost non-SIMD façade batch honesty** | Residual `Array<UInt8>` / `Float64` / `String` placeholders (`str_*`, `bytes_*`, `channel_*`, …); inventory only — fix needs KPI-tied thin windows (e.g. C-0v6a) |

## Park strategy (current)

- Keep C-0j/w sinks for **user** mangled methods; do **not** claim MethodId GA.
- Keep C-0v5 SIMD façades; leave non-SIMD mismatch clusters inventoried.
- Do **not** expand HostFn / MIR / close InferenceVar soft arm this window.
- Do **not** claim C-0e / C-3 / C-5 `[x]`.

## Unlock conditions (thick window; not product default next)

A future ADR must define, before MethodId GA unpark:

1. One typing story for MethodId args/returns vs SyxHost façade signatures (single sink or explicit dual-track rules), and  
2. Honest façade tables for touched clusters (or MethodId-only inference that cannot diverge), and  
3. Fail-closed diagnostics + hard KPI gates (wasm 46/46, browser 0, Object/simd floors),

with census. Until then: MethodId GA stays park; product default next remains **park C-0e**.

## Non-claims

- ≠ MethodId full-table Unknown→ground sink / ≠ generic extension MethodId GA  
- ≠ batch `str_*` / `bytes_*` / `array_*` façade rewrite this window  
- ≠ C-0e unpark / ≠ C-3 / C-5 `[x]` / ≠ maturity bump  
- ≠ product default next = MethodId GA (default remains **park C-0e**)

## Follow-up (C-0v8e / C-0v8f / C-0v8g)

Post–C-0v8d residual ledger, unlock-bar **reclassification** lives in [`host-methodid-park-prep`](host-methodid-park-prep.md): bucket 3 / unlock#2 same-shape façade honesty **exhausted**. Unlock#1 **explicit dual-track rules** park-prep lives in [`host-methodid-park-prep`](host-methodid-park-prep.md)（≠ single-sink / ≠ MethodId GA）. Unlock#3 fail-closed **park-prep inventory** lives in [`host-methodid-park-prep`](host-methodid-park-prep.md)（≠ unlock#3 实装）. Unlock#3 MethodId fail-closed diagnostics **仍缺** 实装; MethodId GA and C-0e remain park.

## C-0v8e — MethodId unlock-bar residual inventory

**Status:** **Implemented** (2026-12-04).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`host-methodid-park-prep`](host-methodid-park-prep.md) · [`c-0v8d-codable-l14-residual-ledger-census`](../../plan/harness/census-docs/c-0v8d-codable-l14-residual-ledger-census.md).  
**Census:** [`c-0v8e-methodid-unlock-bar-residual-census`](../../plan/harness/census-docs/c-0v8e-methodid-unlock-bar-residual-census.md).

## Decision

**Host/stdlib MethodId typing GA** remains **parked**. **C-0e** remains **`[-]`**. This window **reclassifies** the C-0v6 three buckets and unlock checklist **relative to the C-0v8d residual ledger** (same-shape thin façade batch debt **exhausted**). It does **not** wire Unknown→ground across MethodId call sites, does **not** close the InferenceVar soft arm, and does **not** unpark C-0e.

## Bucket reclassification (post–C-0v8d)

| Bucket | C-0v6 status | C-0v8e status |
|--------|--------------|---------------|
| **1. MethodId Unknown→ground sink GA** | park | **仍 unlock blocker**（`TYPE_METHODS` / MethodId 分叉 ≠ C-0j/w mangled sink） |
| **2. Generic / stdlib MethodId typing GA** | park | **仍 unlock blocker**（`Element`/`Key` + registry return tables） |
| **3. SyxHost non-SIMD same-shape façade honesty** | inventory / thin windows | **exhausted**（C-0v6a…C-0v8d）；故意残差（SIMD Object KPI、集合 Any/Object bag、`channel_select*`→`Array`）**≠** 再开同形 thin 批债 |

## Unlock checklist (thick MethodId GA; not product default next)

对照 C-0v6 三条解锁条件，C-0v8e 诚实记分：

| # | Unlock bar (C-0v6) | C-0v8e score |
|---|--------------------|--------------|
| **1** | One typing story for MethodId args/returns vs SyxHost façades (single sink **or** explicit dual-track rules) | **C-0v8f park-prep**：显式双轨 ADR 已落；single-sink / MethodId GA **仍 park**（见 [`host-methodid-park-prep`](host-methodid-park-prep.md)） |
| **2** | Honest façade tables for touched clusters (or MethodId-only inference that cannot diverge) | **实质满足（同形批）**：C-0v6a…v8d + C-0v8d ledger；故意非薄残差另账，**≠** thin 批债复活 |
| **3** | Fail-closed diagnostics + hard KPI gates (wasm 46/46, browser 0, Object/simd floors) | KPI **地板在**；MethodId 路径 fail-closed 诊断 **仍缺** |

Until #3 lands (and MethodId GA chooses single-sink or keeps dual-track under census): MethodId GA stays park; product default next remains **park C-0e**. Unlock#1 dual-track **rules** park-prep: [`host-methodid-park-prep`](host-methodid-park-prep.md).

## Landed boundary (keep; no behavior change)

| Piece | Behavior today |
|-------|----------------|
| User mangled methods / extension | C-0j/w `function_params` sink → **S004** |
| Builtin MethodId | `lookup_type_method` / `lookup_array_method`（≠ mangled sink GA） |
| Soft arm | `(_, InferenceVar)` retained |
| Same-shape thin façade batch debt | **exhausted** (C-0v8d ledger) |

## Intentional non-thin residuals (≠ MethodId unlock#2 reopen)

- SIMD Object KPI（≥159；全包非 internal Object 签名 ≤180）
- 集合 Any / Object bag hosts
- `channel_select*` 返回 `Array`（C-0v8a 明示不改）

## Non-claims

- ≠ MethodId full-table Unknown→ground sink / ≠ generic MethodId GA  
- ≠ C-0e unpark / ≠ C-0e/C-3/C-5 `[x]` / ≠ maturity bump  
- ≠ reopen same-shape thin façade batch debt / ≠ “thin 债永久清零”  
- ≠ product default next = MethodId GA（default remains **park C-0e**）

## Follow-up (C-0v8f / C-0v8g)

Unlock#1 dual-track park-prep: [`host-methodid-park-prep`](host-methodid-park-prep.md).  
Unlock#3 fail-closed park-prep inventory: [`host-methodid-park-prep`](host-methodid-park-prep.md)
（≠ unlock#3 实装；MethodId GA / C-0e 仍 park）.

## C-0v8f — MethodId dual-track unlock#1 park-prep

**Status:** **Implemented** (2026-12-04).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`host-methodid-park-prep`](host-methodid-park-prep.md) · [`host-methodid-park-prep`](host-methodid-park-prep.md).  
**Census:** [`c-0v8f-methodid-dual-track-unlock1-park-prep-census`](../../plan/harness/census-docs/c-0v8f-methodid-dual-track-unlock1-park-prep-census.md).

## Decision

**Host/stdlib MethodId typing GA** remains **parked**. **C-0e** remains **`[-]`**. C-0v6 unlock#1 allowed either a single sink **or** **explicit dual-track rules**. C-0v8e scored unlock#1 as missing a unified ADR. This window lands the **explicit dual-track rules ADR** (park-prep half of unlock#1) and pins an **intentional non-thin residual honesty ledger**. It does **not** unify tracks into one sink, does **not** install MethodId fail-closed diagnostics (unlock#3), does **not** close the InferenceVar soft arm, and does **not** unpark C-0e.

## Explicit dual-track rules (unlock#1 park-prep)

| Track | Scope | Typing rule today |
|-------|-------|-------------------|
| **Track A** | User mangled methods / `extension` methods | C-0j/w `function_params` Unknown→ground formal → **S004** |
| **Track B** | Builtin MethodId (`TYPE_METHODS` / array methods) | `lookup_type_method` / `lookup_array_method` + return special-cases；**≠** Track A sink table |
| **Façade** | `enum SyxHost` static façades | Same-shape thin batch **exhausted** (C-0v6a…v8d)；calls through façade check host signatures |

Unlock#1 after C-0v8f: **park-prep landed** via this dual-track ADR. **≠** MethodId GA · **≠** single-sink unification.

## Unlock checklist score (post–C-0v8f)

| # | Unlock bar | C-0v8f score |
|---|------------|--------------|
| **1** | One typing story (single sink **or** explicit dual-track rules) | **park-prep 落地（显式双轨 ADR）**；single-sink / MethodId GA **仍 park** |
| **2** | Honest façade tables | **实质满足**（unchanged；exhausted） |
| **3** | Fail-closed diagnostics + hard KPI | KPI **地板在**；MethodId fail-closed 诊断 **仍缺**（本窗不装） |

## Intentional non-thin residual ledger（≠ reopen thin 批债）

| Residual | Policy |
|----------|--------|
| SIMD Object KPI（≥159；非 internal Object 签名 ≤180） | **钉死保留** |
| 集合 Any / Object bag hosts | **钉死保留** |
| `channel_select*` 返回 `Array` | **钉死保留**（≠ Sendable reshape） |

## Landed boundary (keep; no behavior change)

| Piece | Behavior today |
|-------|----------------|
| Track A | C-0j/w → **S004** |
| Track B | MethodId lookup（≠ mangled sink GA） |
| Soft arm | `(_, InferenceVar)` retained |
| Same-shape thin façade batch debt | **exhausted** |

## Non-claims

- ≠ MethodId full-table Unknown→ground sink / ≠ generic MethodId GA / ≠ single-sink unify  
- ≠ unlock#3 fail-closed 实装 / ≠ 关软臂  
- ≠ C-0e unpark / ≠ C-0e/C-3/C-5 `[x]` / ≠ maturity bump  
- ≠ reopen same-shape thin façade batch debt  
- ≠ product default next = MethodId GA（default remains **park C-0e**）

## Follow-up (C-0v8g)

Unlock#3 fail-closed residual faces are inventoried as four buckets + unlock checklist in
[`host-methodid-park-prep.md`](host-methodid-park-prep.md)
(census [`c-0v8g-methodid-unlock3-fail-closed-park-prep-census`](../../plan/harness/census-docs/c-0v8g-methodid-unlock3-fail-closed-park-prep-census.md)).
Unlock#3 **仍缺** 实装; **MethodId GA** and **C-0e** remain park; product default next remains **park C-0e**.
Do **not** treat C-0v8g as unlock#3 install or MethodId GA.

## C-0v8g — MethodId unlock#3 fail-closed park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`host-methodid-park-prep`](host-methodid-park-prep.md) · [`host-methodid-park-prep`](host-methodid-park-prep.md) · [`host-methodid-park-prep`](host-methodid-park-prep.md).  
**Census:** [`c-0v8g-methodid-unlock3-fail-closed-park-prep-census`](../../plan/harness/census-docs/c-0v8g-methodid-unlock3-fail-closed-park-prep-census.md).  
**Mirror:** [`macro-embed-thick-residual-park-prep`](macro-embed-thick-residual-park-prep.md) / [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) (同形四桶 park-prep).

## Decision

C-0v8e scored unlock#3 as **KPI floors present; MethodId fail-closed diagnostics still missing**. C-0v8f landed unlock#1 **explicit dual-track rules** park-prep (≠ single-sink). This window **inventories** the four residual faces of unlock#3 and the unlock bar for a future fail-closed install; it does **not** add diagnostic codes, does **not** change `type_checker`, does **not** close the InferenceVar soft arm, does **not** unify Track A/B into one sink, and does **not** claim **MethodId GA**. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Track A mangled / extension | C-0j / C-0w | Unknown→ground formal → **S004** — **≠** Track B sink |
| Track B builtin MethodId | C-0v6 boundary | `lookup_type_method` / `lookup_array_method` — **≠** mangled sink GA |
| Unlock#1 dual-track rules | **C-0v8f** | Explicit Track A/B ADR — **≠** MethodId GA / single-sink |
| Unlock#2 façade honesty | C-0v6a…**C-0v8d** | Same-shape thin batch **exhausted** |
| Unlock-bar inventory | **C-0v8e** | Bucket reclass + score — unlock#3 **仍缺** 实装 |

## Buckets (still park — unlock#3 residual faces)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Track B fail-closed（Unknown→ground MethodId 参数）** | New diagnostics on MethodId arg paths; soft-arm still open | Track A → S004; Track B lookup ≠ sink |
| **2. Generic / Element·Key MethodId 诊断 GA** | Generic registry return tables + fail-closed product semantics | C-0v8e bucket 2 still unlock blocker |
| **3. Single-sink unify vs dual-track under census** | Merge into one Unknown→ground sink | C-0v8f dual-track rules park-prep |
| **4. Soft-arm / InferenceVar 关闭** | Close `(_, InferenceVar) => true` | Soft arm **retained** (C-0v8f) |

## Unlock checklist (thick; not product default next)

Before unlock#3 may be called **implemented**, a future ADR must define **for each bucket above**:

1. Fail-closed diagnostic code(s) + typing story vs Track A/B, and  
2. Hard KPI gates (wasm **46/46**, browser **0**, Object/simd floors, existing `c0v8f_*` / `c0v8e_*`), and  
3. Explicit non-reopen of **C-0v8d** façade ledger / **C-0v8e** inventory / **C-0v8f** dual-track rules,

with census. Until then: unlock#3 **仍缺** 实装; **MethodId GA remains park**; **C-0e remains `[-]`**; product default next remains **park C-0e**.

## Park strategy (current)

- Reuse Track A/B boundaries; no runtime / `type_checker` change this window.  
- Do **not** invent new S0xx/diagnostic codes for MethodId fail-closed.  
- Do **not** close InferenceVar soft arm.  
- Do **not** single-sink unify.  
- Do **not** reopen same-shape thin façade batch debt.  
- Do **not** claim MethodId GA / C-0e / C-3 / C-5 `[x]`.

## Non-claims

- ≠ unlock#3 fail-closed **实装** / ≠ new MethodId diagnostics  
- ≠ MethodId full-table Unknown→ground sink / ≠ generic MethodId GA / ≠ single-sink unify  
- ≠ 关软臂 / ≠ 改 `type_checker`  
- ≠ C-0e unpark / ≠ C-0e/C-3/C-5 `[x]` / ≠ maturity bump  
- ≠ reopen same-shape thin façade batch debt  
- ≠ product default next = MethodId GA（default remains **park C-0e**）

## Related

- Unlock#1 dual-track: [`host-methodid-park-prep.md`](host-methodid-park-prep.md)  
- Unlock-bar inventory: [`host-methodid-park-prep.md`](host-methodid-park-prep.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-0v8g


## Historical path aliases (for link/contract continuity)

- `c-0v6-host-methodid-park-prep`
- `c-0v8e-methodid-unlock-bar-residual`
- `c-0v8f-methodid-dual-track-unlock1-park-prep`
- `c-0v8g-methodid-unlock3-fail-closed-park-prep`
