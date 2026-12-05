# Macro / embed thick residual park-prep

**Status:** **Implemented** (2026-12-05).  
**Parent:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md).  
**Prior:** [`macro-embed-threat-model`](macro-embed-threat-model.md) · C-5a…**C-5h**.  
**Census:** [`c-5i-macro-embed-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-5i-macro-embed-thick-residual-park-prep-census.md).  
**Mirror:** [`mir-hostfn-defid-park-prep`](mir-hostfn-defid-park-prep.md) (MIR 轴同形四桶 park-prep).

## Decision

C-5a…**C-5h** thin floors are closed (threat-model honesty, wasm fail-closed, timeout, net-deny, allowlist thin, RSS/Job Object, Seatbelt thin, permission-sandbox default-on). Threat-model **Non-claims** still name thick residuals that are **not** yet inventoried as four buckets + unlock checklist (C-3 axis already has C-3fy). This window **inventories** those four macro/embed residual buckets and the unlock bar; it does **not** install seccomp/cgroup/WASI/App Sandbox GA, does **not** change C-5h default-on, does **not** change embed default in-process, and does **not** claim **C-5 `[x]`**. **C-0e** remains **`[-]`**. Product default next remains **park C-0e**.

## Landed thin floors (keep; reference only)

| Cluster | Windows | Boundary |
|---------|---------|----------|
| Threat-model honesty | **C-5a** | Public claims ≠ OS sandbox — **≠** thick GA |
| Wasm fail-closed | **C-5b** | `SYX_EMBED_WASM_SANDBOX=1` → null — **≠** WASI product sandbox |
| Timeout hard wall | **C-5c-1** | kill / M040 — **≠** full resource GA |
| Seccomp net-deny | **C-5c-2** | Linux BPF net-deny — **≠** full syscall GA |
| RSS / Job Object | **C-5d** / **C-5e** | Linux RLIMIT_AS / Windows Job — **≠** cgroup / macOS RSS hard / guest heap |
| Seatbelt thin | **C-5f** | macOS net-deny — **≠** App Sandbox GA |
| Seccomp allowlist thin | **C-5g** | Linux default-deny allowlist — **≠** full syscall / all-load matrix |
| Permission default-on | **C-5h** | HostFn **S024** — **≠** OS isolation |

## Buckets (still park)

| Bucket | Why park | Thin relative (reference only) |
|--------|----------|--------------------------------|
| **1. Full syscall / seccomp GA** | Full matrix / all loads / expand·print under allowlist not guaranteed | C-5g thin allowlist; C-5c-2 net-deny |
| **2. True OS sandbox GA** | App Sandbox / full Seatbelt·Job Object product isolation | C-5f thin Seatbelt; C-5h S024 ≠ OS isolation |
| **3. WASI / wasm guest capability GA** | WASI product sandbox; guest capability model | C-5b fail-closed; default in-process embed |
| **4. Cgroup / true heap / cross-platform resource hard wall** | cgroup, guest heap metering, macOS RSS hard wall | C-5d/e RSS; MEMORY soft gate |

## Unlock checklist (thick; not product default next)

Before any of the four buckets unpark, a future ADR must define:

1. Threat-model extension for that bucket (honest claim surface + Non-claims update), and  
2. Hard KPI gates (wasm **46/46**, browser **0**, existing `c5h_*` / prior C-5 nails), and  
3. Explicit non-reopen of **C-5a…C-5h** thin floors,

with census. Until then: keep thin floors; **C-5 remains `[~]`**; product default next remains **park C-0e**. Do **not** unpark **C-0e**; do **not** open MethodId unlock#3 from this window.

## Park strategy (current)

- Reuse existing C-5a…h floors; no runtime behavior change this window.  
- Do **not** install new seccomp/cgroup/WASI/App Sandbox.  
- Do **not** change C-5h default-on or embed default in-process.  
- Do **not** rewrite S024 as OS isolation.  
- Do **not** claim C-5 / C-3 / C-0e `[x]`.

## Non-claims

- ≠ full syscall / seccomp GA / ≠ App Sandbox GA / ≠ WASI product sandbox  
- ≠ cgroup / true guest heap / macOS RSS hard wall  
- ≠ runtime change / ≠ reopen C-5a…h / ≠ C-5h default-off  
- ≠ MethodId unlock#3 / ≠ MethodId GA / ≠ C-0e unpark  
- ≠ C-5 / C-3 `[x]` / ≠ maturity bump  
- ≠ product default next = C-5 thick GA（default remains **park C-0e**）

## Related

- Threat model SSOT: [`macro-embed-threat-model.md`](macro-embed-threat-model.md)  
- Roadmap: [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) C-5 / C-5i

## Historical path alias

- `c-5i-macro-embed-thick-residual-park-prep`

