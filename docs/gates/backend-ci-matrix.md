# Backend / CI support matrix (C-2a SSOT)

**Role:** Single source of truth for which backends are **default-hard** vs **soft / experimental**.  
**Live backlog:** [`plan/02-improvement-roadmap.md`](../../plan/02-improvement-roadmap.md) · C-2  
**Status snapshot:** [`plan/01-project-status.md`](../../plan/01-project-status.md) · Native 2.0 / CI soft  
**Census:** [`docs/census/c-2a-backend-ci-matrix-census.md`](../census/README.md)

**Date:** 2026-11-24 · **C-2a…C-2d**（`-N` = N×历史 `+`；C-2 轴收口）

## Contract

| Tier | Meaning |
|------|---------|
| **default_hard** | Merge / census KPI floor. Soft-skip must **not** count as “supported”. |
| **soft_non_default** | May run with `continue-on-error` or L006 skip; **≠ product green / ≠ default KPI**. |
| **experimental** | Opt-in pilot only; never default KPI. |

### Hard rule (C-2a)

**L006 skip / soft native job green ≠ native supported.**  
LLVM refuse-without-`full-native` uses diagnostic code **L006** (toolchain gate; ≠ book “illegal char” L006).

---

## default_hard

| Surface | Floor | Evidence (today) |
|---------|-------|------------------|
| **VM** | runnable / check smoke | required `lint` + driver / census |
| **MIR** | runnable path | required CI + driver |
| **Wasm** | **46/46** | `--test wasm` (census); required `compiler-wasm` / `wasm-aot-strict` / `wasm-aot-full` |
| **Browser** | **0** failed | `--test browser` (census); Playwright `browser-e2e` is **nightly** (P1-5; not PR soft quota) |
| **Book output** | `sy,output` **12/12** | `scripts/book_pass_rate.py` (census) |
| **Object / simd residual** | **≤180/≤10** · **≥159** | packages scan (census) |
| **Native paid floor** | required `full-native-linux` hello + path_file + tcp + sql + http GA + pool/row llvm + http.types/server/stream/timeout llvm + file raii/stream/watch llvm + tls.client aot | `.github/workflows/ci.yml` · LLVM 21.1.6 · `--features full-native` · **no** `continue-on-error` (C-2b-2…13) |

These are the **default support claims** for SYX as research beta. Do not advertise product-wide Native AOT GA or JIT as default-supported on soft CI alone; paid raises ≠ bulk `native=real`; JIT remains experimental (**C-2c**).

---

## soft_non_default

| Job / path | CI / code | Why soft |
|------------|-----------|----------|
| `native-linux` | `.github/workflows/ci.yml` · `continue-on-error: true` · L006 → **step fail** (C-2b+; ≠ soft-skip exit 0) | Default CLI lacks `--features full-native` |
| `native-macos` | same · L006 → **exit 1** (C-2b+) | same |
| `windows-smoke` · `extended-suites` · `jit` | same · job soft (P1-5 quota ≤5) | Unpaid platform / megagate / experimental JIT |
| `browser-e2e` · `book-doctest` · `gui-xvfb` | **nightly.yml** (P1-5 migrated) | Advisory only; not PR soft quota — see [`ci-soft-fail-registry.md`](ci-soft-fail-registry.md) |
| Extended / differential soft walls | `continue-on-error` on retained soft jobs | Unpaid vs default_hard |
| `scripts/s0_backend_smoke.sh` | L006 **FAIL-CLOSED** counts as pass on required lint | Toolchain honesty, not native GA |
| ~~`run_native_strict_or_mirror_vm`~~ | **C-2b exited** — helper **removed**; GA uses `try_run_native_strict` + **skip** (≠ VM mirror) | Forbidden: mirror VM stdout as native GA |

**Capability:** C-2b-1 demoted unpaid → `partial`. Raised: path×2 (C-2b-3) · tcp×2 (C-2b-4) · `data.sqlite` (C-2b-5) · `net.http` (C-2b-6) · pool+row (C-2b-7) · `net.http.types` (C-2b-8) · `net.http.server` (C-2b-9) · `net.http.stream` (C-2b-10) · `net.http.timeout_tls` (C-2b-11) · io.file.raii·stream·watch (C-2b-12) · `net.tls.client` (C-2b-13). Remaining product rows stay `partial` (incl. `net.tls.server`). JIT labels scrubbed (**C-2c**). `ci.job.*` surfaces cite live yaml job ids (**C-2d**). C-2 axis **closed**.

---

## experimental

| Surface | Label | Notes |
|---------|-------|-------|
| **JIT** (Suite-1 / Cranelift) | experimental / unpaid | CI job `jit` · `continue-on-error`; **non_default_kpi** |
| SyxHost / CST deep / true implicit `CallSuper` | park | Not default next |

**C-2c (done):** public FeaturePriority / env-registry / AnalysisReport wording unified to **experimental-real-subset · default off · non_default_kpi** (≠ Stub / ≠ default-on).

---

## Non-claims

### C-2a (done)
- Documented hard/soft/experimental split; L006 skip ≠ native supported

### C-2b (done · mirror honesty)
- **Removed** `run_native_strict_or_mirror_vm`; GA nails skip without full-native AOT
- **Hard rule:** mirror VM stdout as native parity = **forbidden**

### C-2b+ (done · native honesty thin)
- **Demoted** unpaid product `native="real"` → `"partial"` (38 rows)
- **Banned** L006 soft-skip → step success (`return`/`exit` 0); jobs stay `continue-on-error`
- **Hard rule:** unpaid `native=real` = **forbidden** until paid full-native evidence

### C-2b++ / C-2b-2 (done · paid full-native floor)
- **Required** job `full-native-linux`: LLVM 21.1.6 → `cargo build -p syx-cli --features full-native` → `syx build --native examples/hello.sy`
- **No** `continue-on-error`; **no** `full-native || release` fallback on that job

### C-2b-3 (done · path_file paid raise)
- `full-native-linux` also runs `path_file_native_wasm_ga` with `--features full-native`
- **Raised** `io.path` + `io.file.read_all_bytes` → `native=real` (notes cite C-2b-3)

### C-2b-4 (done · tcp paid raise)
- `full-native-linux` also runs `tcp_native_wasm_ga` with `--features full-native`
- **Raised** `net.tcp` + `net.tcp.listener` → `native=real` (notes cite C-2b-4)

### C-2b-5 (done · sql paid raise)
- `full-native-linux` also runs `sql_native_wasm_ga` with `--features full-native`
- **Raised** `data.sqlite` → `native=real` (notes cite C-2b-5；≠ pool/row)
- Product `native=real` total = **5**

### C-2b-6 (done · http paid raise)
- `full-native-linux` also runs `http_native_wasm_ga` with `--features full-native`
- **Raised** `net.http` → `native=real` (notes cite C-2b-6；≠ server / types / stream / timeout_tls)
- Product `native=real` total = **6**

### C-2b-7 (done · pool/row paid raise)
- `full-native-linux` also runs `hostfn_sql_pool_lifecycle_native_llvm` + `hostfn_sql_row_accessors_native_llvm` (`--test stdlib`)
- **Raised** `data.sqlite.pool` + `data.sqlite.row` → `native=real` (notes cite C-2b-7)
- Product `native=real` total = **8**

### C-2b-8 (done · http.types paid raise)
- `full-native-linux` also runs `m2_s4_01_response_accessors_native_llvm` (`--test stdlib`)
- **Raised** `net.http.types` → `native=real` (notes cite C-2b-8；≠ server / stream / timeout_tls)
- Product `native=real` total = **9**

### C-2b-9 (done · http.server paid raise)
- `full-native-linux` also runs `m2_s4_03b_graceful_shutdown_native_llvm` (`--test stdlib`)
- **Raised** `net.http.server` → `native=real` (notes cite C-2b-9；≠ stream / timeout_tls)
- Product `native=real` total = **10**

### C-2b-10 (done · http.stream paid raise)
- `full-native-linux` also runs `m2_s4_04_http_body_stream_native_llvm` (`--test stdlib`)
- **Raised** `net.http.stream` → `native=real` (notes cite C-2b-10；≠ timeout_tls)
- Product `native=real` total = **11**

### C-2b-11 (done · timeout_tls paid raise)
- `full-native-linux` also runs `m2_s4_02b_timeout_hang_loopback_native_aot` (`--test stdlib`)
- **Raised** `net.http.timeout_tls` → `native=real` (notes cite C-2b-11；≠ net.tls.client / skip-verify / server TLS)
- Product `native=real` total = **12**

### C-2b-12 (done · io.file.raii·stream·watch paid raise)
- `full-native-linux` also runs `m2_s3_02b_with_open_native_llvm` + `m2_s3_03_file_stream_read_chunk_native_llvm` + `m2_s3_03_file_watcher_native_llvm` (`--test stdlib`)
- **Raised** `io.file.raii` + `io.file.stream` + `io.file.watch` → `native=real` (notes cite C-2b-12；≠ net.tls.* / recursive watch GA / File.watch one-shot)
- Product `native=real` total = **15**

### C-2b-13 (done · tls.client paid raise)
- `full-native-linux` also runs `m2_s4_05_https_loopback_ok_with_extra_root_native_aot` + `m2_s4_05_self_signed_fail_closed_native_aot` (`--test stdlib`)
- **Raised** `net.tls.client` → `native=real` (notes cite C-2b-13；≠ skip-verify / server TLS / daemon / `net.tls.server`)
- Product `native=real` total = **16**

### C-2c (done · JIT experimental label scrub)
- Public FeaturePriority §23 / env-registry `SYX_JIT_TIER2` / AnalysisReport JIT rows → **experimental-real-subset · default off · non_default_kpi**
- CI job `jit` stays `continue-on-error`; product `native=real` count unchanged (**16**)
- ≠ JIT Suite-1 expand / ≠ default-on JIT / ≠ hard KPI

### C-2d (done · ci.job.* surface align)
- 8× `ci.job.*` `surface`/`notes` cite live yaml ids: `native-linux` · `native-macos` · `extended-suites` · `jit` · `gui-xvfb` · `windows-smoke` · `book-doctest`
- Capability `id`/`feature` unchanged; yaml job names unchanged; soft `continue-on-error` unchanged
- ≠ soft→hard · ≠ yaml rename · ≠ R-37/R-39 fossil script rewrite

### P1-5 (done · PR soft ≤5)
- Job-level `continue-on-error: true` on default `ci.yml` ≤ **5** (`windows-smoke` · `native-linux` · `native-macos` · `extended-suites` · `jit`); nested windows plugin step soft remains
- Migrated to nightly: `book-doctest` · `browser-e2e` · `gui-xvfb`
- Registry: [`ci-soft-fail-registry.md`](ci-soft-fail-registry.md) · ≠ M3 full (still needs P1-3 driver &lt;15k)

### Still park (post C-2)
- ≠ `net.tls.server` paid raise (park；≠ daemon GA)
- ≠ macOS required full-native
- ≠ R-50
- Inventoried as four-bucket park-prep in **C-2e** ([`backend-residual-park-prep`](../adr/backend-residual-park-prep.md); census [`c-2e-backend-residual-park-prep-census`](../../plan/harness/census-docs/c-2e-backend-residual-park-prep-census.md)); ≠ paid raise / ≠ macOS required / ≠ reopen C-2 `[~]`

### C-2e (done · Backend residual park-prep)
Four residual buckets inventoried (`net.tls.server` paid `native=real` raise / macOS required full-native / capability·matrix honesty tension / R-50·daemon GA) + unlock checklist; **zero** CI job / capability `native=` behavior change; product `native=real` count stays **16**. Census: [`c-2e-backend-residual-park-prep-census`](../../plan/harness/census-docs/c-2e-backend-residual-park-prep-census.md). ADR: [`backend-residual-park-prep`](../adr/backend-residual-park-prep.md). **C-2 remains `[x]`**. **≠** paid raise / macOS required / R-50 / C-0e unpark. Product next = **仍 park C-0e**.

### C-1e (done · ManagedHeap thick residual park-prep)
Four thick residual buckets inventoried (opt-in generational/promotion GA / card table·young-gen invariants / deep roots·relocating compact / opt-in narrative v9…v13·bridge·GcChurn) + unlock checklist; **zero** ManagedHeap default path / opt-in switch behavior change. Census: [`c-1e-managed-heap-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-1e-managed-heap-thick-residual-park-prep-census.md). ADR: [`managed-heap-thick-residual-park-prep`](../adr/managed-heap-thick-residual-park-prep.md). **C-1 remains `[x]`**. **≠** algorithm GA / default-on opt-in / C-0e unpark. Product next = **仍 park C-0e**.

---

### C-3a (done · MIR quality demote)

Codegen no longer silently picks a higher-`mir_function_quality` body for duplicate MIR names. Conflicting fingerprints → **MIR001** fail-closed; identical fingerprints keep first. Same-type overloads get arity-qualified MIR names upstream (`__a{N}`). Census: [`c-3a-mir-quality-demote-census`](../census/README.md). **≠** C-3 full exit / DefId / full verifier.

### C-3b (done · MIR CFG / terminator floor)

`verify_mir_cfg_floor` fail-closes on bad entry, OOB jump/successor, or missing terminator (**MIR002**). Hooked at `build_unified_mir` and `compile_from_mir_with_source`. Census: [`c-3b-mir-cfg-floor-census`](../census/README.md). **≠** C-3 full exit / DefId / full MirOp stack·type verifier.

### C-3c (done · MirFnIndex / FuncId)

`FuncId` + `MirFnIndex::build/require` — dense name→id table; duplicate name / unknown Call callee → **MIR003**. Hooked after CFG floor on unify + codegen; Call resolve fail-closed (no fn-0 bind). Census: [`c-3c-mir-fn-index-census`](../census/README.md). **≠** ModuleId graph / Call(FuncId) IR rewrite / full MirOp verifier.

### C-3d (done · MIR stack-height floor)

`verify_mir_stack_floor` / `verify_mir_stack_floor_functions` — suite1/pilot value-stack height; underflow → **MIR004**. Hooked after CFG + FnIndex on unify + codegen (post-unique bodies). CallHost / non-pilot abandon stream; Return empty = mir-run Nil pad. Census: [`c-3d-mir-stack-floor-census`](../census/README.md). **≠** cross-block join φ / full type / exception verifier.

### C-3e (done · MIR type-tag floor)

`verify_mir_type_floor` / `verify_mir_type_floor_functions` — suite1/pilot coarse tags; Nil on Add / non-numeric on Sub·Mul·Div → **MIR005**. Hooked after stack floor on unify + codegen. Add string concat allowed (mir-run). Census: [`c-3e-mir-type-floor-census`](../census/README.md). **≠** locals slot types / cross-block φ / full semantic types.

### C-3f (done · MIR JumpIfFalse condition tag)

`verify_mir_branch_floor` / `verify_mir_branch_floor_functions` — JumpIfFalse condition must be Bool|Unknown; concrete I32|Str|Nil → **MIR006**. Cmp/logic ops treated as Bool producers (without expanding suite1 pilot predicate). Hooked after type floor. Census: [`c-3f-mir-branch-floor-census`](../census/README.md). **≠** JumpIfNil / dominators / exception pairing.

### C-3g (done · MIR JumpIfNil condition tag)

`verify_mir_nil_branch_floor` / `verify_mir_nil_branch_floor_functions` — JumpIfNil condition must be Nil|Unknown; concrete Bool|Str|I32 → **MIR007**. Nil pops; Unknown left on stack (mir-run non-Nil path). Hooked after branch floor. Census: [`c-3g-mir-nil-branch-floor-census`](../census/README.md). **≠** BeginTry/Throw pairing / ModuleId / full MirOp verifier.

### C-3h (done · MIR ModuleId thin gate)

`ModuleId` + `MirModIndex::build/require` + `collect_module_names_from_paths` — dense module-name→id table; duplicate name / unknown require / same-stem different path → **MIR008**. `MirModule.module_names` populated from `ModuleGraph.order` stems (empty OK). Hooked after nil-branch floor on unify + codegen. Census: [`c-3h-mir-mod-index-census`](../census/README.md). C-3 remains `[~]` (≠ `[x]`). **≠** DefId / Call(ModuleId) IR / full MirOp / exception.

### C-4a (done · git rev pin + locked git install)

Manifest git dependencies require explicit `rev` (missing → **P043**); never default to `main`. Under `SYX_INSTALL_LOCKED`, Git pins are read from `syx.lock` (URL/rev; missing/wrong → **P014**); lock bytes not rewritten. Census: [`c-4a-git-rev-pin-census`](../census/README.md). **≠** default-locked install / publish-requires-lock / lock v16 trim (C-4b+).

### C-4b (done · locked-by-default install)

`InstallMode::{Auto,Locked,Unlocked}`: Auto locks when `syx.lock` exists (no rewrite); first install without lock still writes; `syx update` / `add` use Unlocked; CLI `syx install --locked` requires lock (**P014**). Env `SYX_INSTALL_LOCKED` / `SYX_INSTALL_UNLOCKED` retained. Census: [`c-4b-locked-default-census`](../census/README.md). **≠** publish-requires-lock / lock v16 trim / path content hash (C-4c+).

### C-4c (done · publish requires usable lock)

`require_publish_lock` / `publish_package`: missing `syx.lock` → **P014** (C-4c); present → `enforce_lock_v16`. CLI `syx publish --dry-run` uses the same gate. Empty `packages` OK for zero-dep libs after install. Census: [`c-4c-publish-lock-census`](../census/README.md). **≠** lock v16 field trim / path content hash (C-4d+).

### C-4d (done · lock v16 infra trim)

`graph_to_lockfile` no longer stamps CDN/farm/billing/marketplace env snapshots (or hard-coded phase8 CDN regions) into fresh `syx.lock`. Schema + `enforce_lock_v12…v16` retained for old/manual locks. Runtime CDN still reads process env. Census: [`c-4d-lock-trim-census`](../census/README.md). **≠** path content hash / delete SyxLockfile fields (C-4e+; delete-infra GA inventoried in **C-4f**).

### C-4e (done · path content hash)

`PackageSource::Path` records `checksum = sha256:…` (directory tree hash; excludes `.git` / `target` / `.DS_Store`). Unlocked resolve writes it; Locked install recomputes and fail-closes on missing/mismatch (**P014**, C-4e). Legacy path locks without checksum require Unlocked rewrite. Census: [`c-4e-path-content-hash-census`](../../plan/harness/census-docs/c-4e-path-content-hash-census.md). **C-4 `[x]`**. **≠** manifest↔lock full reconcile / delete SyxLockfile infra fields / C-5 (→ **C-4f** park-prep).

### C-4f (done · manifest↔lock thick residual park-prep)

Four thick residual buckets inventoried (full manifest↔lock reconcile GA / delete SyxLockfile infra fields GA / cross-source pin honesty / Locked drift beyond P014 subset) + unlock checklist; **zero** resolver/installer default behavior change. Census: [`c-4f-manifest-lock-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-4f-manifest-lock-thick-residual-park-prep-census.md). ADR: [`manifest-lock-thick-residual-park-prep`](../adr/manifest-lock-thick-residual-park-prep.md). **C-4 remains `[x]`**. **≠** full reconcile / delete infra fields / C-0e unpark. Product next = **仍 park C-0e**.

### C-5a (done · threat-model honesty)

ADR [`macro-embed-threat-model.md`](../adr/macro-embed-threat-model.md): macro = reexec-only; embed flags = soft/HTTP deny; permission-sandbox = HostFn S024; `*SECCOMP*` = label/probe. Public claim scrub + `macro_sandbox_mode` → `seccomp-label-unwired`. Census: [`c-5a-threat-model-census`](../census/README.md). C-5 remains `[~]` (≠ `[x]`). **≠** embed wasm fail-closed / real seccomp (C-5b+).

### C-5b (done · embed wasm fail-closed)

When `SYX_EMBED_WASM_SANDBOX=1`, `syx_embed_v2_run` returns **null** if wasmtime is unavailable or the wasm run fails — **no** silent `compile_and_run_embedded` fallback. Unset env keeps default in-process. Census: [`c-5b-embed-wasm-fail-closed-census`](../census/README.md). C-5 remains `[~]`. **≠** timeout wire / real seccomp (C-5c+) / C-5 `[x]`.

### C-5c-1 (done · embed/macro timeout hard wire)

Opt-in hard wall: `SYX_EMBED_TIMEOUT_MS` (env wins) ∪ CLI `--embed-timeout-ms`; in-process `recv_timeout` → null; wasmtime subprocess **killed** on deadline → null; `SYX_MACRO_TIMEOUT_MS` kills expand child → **M040**. Unset = no wall-clock default. Census: [`c-5c-1-embed-macro-timeout-census`](../census/README.md). C-5 remains `[~]`. **≠** seccomp BPF / RSS hard kill / C-5 `[x]` (→ **C-5c-2**).

### C-5c-2 (done · Linux seccomp net-deny wire)

Opt-in `SYX_MACRO_SECCOMP` / `SYX_EMBED_SECCOMP`: Linux installs **net-deny seccomp-BPF** (deny socket/connect/bind/listen; default-allow) in macro child / embed worker thread; mode `seccomp-netdeny-wired`. Non-Linux + env → **M040** / **null**. Census: [`c-5c-2-seccomp-wire-census`](../census/README.md). C-5 remains `[~]`. **≠** Job Object / full filter GA / RSS hard kill / C-5 `[x]` (→ **C-5d**).

### C-5d (done · embed/macro RSS hard wall)

Opt-in `SYX_EMBED_RSS_MB` / `SYX_MACRO_RSS_MB`: Linux **`prlimit(RLIMIT_AS)`** in embed worker / wasmtime child pid / macro child; over-AS → **null** / **M040**. Non-Linux + env → fail-closed. MEMORY: env∪CLI stdout-sum soft (honest). Census: [`c-5d-embed-rss-hard-census`](../census/README.md). C-5 remains `[~]`. **≠** Job Object / macOS sandbox / C-5 `[x]` (→ **C-5e**).

### C-5e (done · Windows Job Object thin gate)

Same `SYX_*_RSS_MB` env: **Windows** Job Object **`PROCESS_MEMORY_LIMIT`** on embed worker / wasmtime child / macro child (parent assign); over-limit → **null** / **M040**. Linux keeps prlimit. macOS/other + env → fail-closed. Census: [`c-5e-jobobject-thin-census`](../census/README.md). C-5 remains `[~]`. **≠** full Job Object GA / macOS sandbox / C-5 `[x]` (→ **C-5f**).

### C-5f (done · macOS Seatbelt net-deny thin gate)

Opt-in `SYX_EMBED_MACOS_SANDBOX` / `SYX_MACRO_MACOS_SANDBOX`: **macOS** Seatbelt **net-deny** via `sandbox_init(SANDBOX_NAMED, "no-network")` in macro child and `sandbox-exec -n no-network` around wasmtime; **in-process embed → null**. Non-macOS + env → **null** / **M040**. Census: [`c-5f-macos-sandbox-thin-census`](../census/README.md). C-5 remains `[~]`. **≠** App Sandbox GA / full filter / C-5 `[x]` (→ **C-5g**).

### C-5g (done · Linux seccomp allowlist thin gate)

Opt-in `SYX_EMBED_SECCOMP_ALLOWLIST` / `SYX_MACRO_SECCOMP_ALLOWLIST`: **Linux** **default-deny** BPF allowlist (v11 base + futex/brk/openat/close/mprotect[/arch_prctl]); mutually exclusive with `SYX_*_SECCOMP` net-deny. Non-Linux + env → **null** / **M040**. Census: [`c-5g-seccomp-allowlist-census`](../census/README.md). C-5 remains `[~]`. **≠** full syscall GA / permission-sandbox default-on / C-5 `[x]` (→ **C-5h**).

### C-5h (done · permission-sandbox default-on)

Permission-sandbox **default-on**; `--no-permission-sandbox` / `SYX_PERMISSION_SANDBOX=0` opt-out. Ungranted net/fs HostFn → **S024**. Census: [`c-5h-permission-default-on-census`](../../plan/harness/census-docs/c-5h-permission-default-on-census.md). C-5 remains `[~]`. **≠** OS isolation / full syscall GA / C-5 `[x]` (→ **C-5i** park-prep).

### C-5i (done · macro/embed thick residual park-prep)

Four thick residual buckets inventoried (full syscall·seccomp GA / true OS sandbox GA / WASI·wasm guest GA / cgroup·heap·macOS RSS hard wall) + unlock checklist; **zero** runtime change; threat-model Non-claims retained. Census: [`c-5i-macro-embed-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-5i-macro-embed-thick-residual-park-prep-census.md). ADR: [`macro-embed-thick-residual-park-prep`](../adr/macro-embed-thick-residual-park-prep.md). C-5 remains `[~]`. **≠** C-5 `[x]` / seccomp·cgroup·WASI·App Sandbox GA / C-0e unpark. Product next = **仍 park C-0e**.

### C-6a (done · version SSOT align)

Public semver SSOT = root `Cargo.toml` `[workspace.package].version` (currently **0.4.3**). Aligned: docs/books/`current.md` banners, `plan/01`, three capability TOML `syx_version` (+ generated); CI: `scripts/verify_version_ssot.sh` (P2-3). Maintainer census: [`c-6a-version-ssot-census`](../census/README.md).

### C-6b (done · gen-from-Cargo)

`gen_capabilities.py` / `gen_ir_capabilities.py` parse Cargo `V`, force `meta.syx_version = V`, rewrite stale TOML on write, `--check` fail-closed when TOML≠`V` or outputs stale; IR `"117.0"` fallback removed. Shared helper [`scripts/syx_cargo_ssot.py`](../../scripts/syx_cargo_ssot.py). Census: [`c-6b-gen-from-cargo-census`](../census/README.md). **C-6 `[x]`**.

### C-7a (done · fuzz-signal honesty)

`syx_smoke` consumes UTF-8 via `syx-lexer::Lexer::scan_all` (invalid UTF-8 early-return; no deliberate panic). Required CI job **`fuzz-smoke`**: `cargo +nightly fuzz run syx_smoke -- -runs=1`. UsageGuide CI **met** aligns with yaml. Census: [`c-7a-fuzz-honesty-census`](../census/README.md).

### C-7b (done · soft-step fail-closed)

Soft-job steps that previously swallowed test failures with `exit 0` now propagate `exit "$ec"` / `exit 1` (gui · jit · extended · native host-shake/differential · browser-e2e · windows plugin fail · book rate≠100). Jobs stay `continue-on-error`. Whitelist keep `exit 0`: empty plugin list · missing book JSON · domain/property defer notice. Census: [`c-7b-soft-exit0-census`](../census/README.md).

### C-7c (done · count-gate align)

SSOT = `scripts/audit_behavioral_tests.sh` defaults **3600 / 1700** (anti-delete only ≠ maturity KPI). Aligned: CI lint · nightly · docs/books README · implementation-status · ADR charter · site about. Census: [`c-7c-count-gate-census`](../census/README.md). C-7 remains `[~]` (≠ `[x]`). **≠** scaffold/multi-fuzz/soft→required (C-7c+ park；inventoried **C-7d**).

### C-7d (done · test-signal thick residual park-prep)
Four thick residual buckets inventoried (Farm/CDN scaffold exit / multi-fuzz·benchmark expand / soft→required / giant-module·shard) + unlock checklist; **zero** CI soft→required / count-gate floor / fuzz-target expansion. Census: [`c-7d-test-signal-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-7d-test-signal-thick-residual-park-prep-census.md). ADR: [`test-signal-thick-residual-park-prep`](../adr/test-signal-thick-residual-park-prep.md). **C-7 remains `[~]`**. **≠** scaffold exit / multi-fuzz / soft→required / shard GA / C-0e unpark. Product next = **仍 park C-0e**.

### C-8a (done · Ch15 implicit-super MD honesty)

Ch15 en+zh: omitting `super.init` = **U-38 inherited field defaults ≠ CallSuper**; true implicit `CallSuper` marked **not implemented**. Lang honesty nails + census [`c-8a-ch15-implicit-super-md-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). **≠** implement CallSuper / formatter `--allow-lossy` (C-8b).

### C-8b (done · formatter refuse-lossy)

Default `syx format` / `--check` / LSP: CST001 → **`F003`** refuse (no silent AST comment-dropping write). Explicit CLI `--allow-lossy` restores CST001→AST auto. LSP hard `allow_lossy=false`. Census [`c-8b-fmt-refuse-lossy-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). **≠** CST expand / lossless GA / book↔parser fork list (C-8c).

### C-8c (done · book↔parser fork inventory)

Live fork ledger ≥20 rows with closed classes (`parked_honest` · `book_ahead` · `legacy_accept` · `doc_debt`). Census [`c-8c-book-parser-fork-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). **≠** fork converged · parser surface changes · CST lossless (C-8d+ park).

### C-8d (done · book MD honesty)

Cleared inventory `doc_debt`/`book_ahead` (F20–F23) en+zh: labeled break Partial honesty; convenience/required Not; mutating Partial; typed-throws ≠ GA. Census [`c-8d-book-md-honesty-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). **≠** F18/F19 legacy parser remove · CST lossless (C-8e+ park).

### C-8e (done · legacy compat notes)

Ch10 en+zh **Compatibility (C-8e)** for F18 bare fields + F19 unmarked mutating (ADR one-cycle; ≠ remove parser accept). Inventory F18/F19 → `parked_honest`. Census [`c-8e-legacy-compat-notes-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). **≠** CST lossless GA · remove legacy parser (C-8f+ park).

### C-8f (done · CST residual note)

UsageGuide en+zh **Honesty (C-8f):** refuse-lossy (`F003`) **≠** format **lossless GA** / full-language trivia formatter; lossless reindent only inside CST subset. Census [`c-8f-cst-residual-note-census`](../census/README.md). C-8 remains `[~]` (≠ `[x]`). Soft park: CST lossless implementation · CallSuper · remove parser legacy (inventoried **C-8g**).

### C-8g (done · feedback thick residual park-prep)
Four thick residual buckets inventoried (Format/CST lossless GA / true CallSuper·Ch15 / parser legacy_accept remove / CST postfix·codegen Break) + unlock checklist; **zero** formatter / parser accept / CallSuper behavior change. Census: [`c-8g-feedback-thick-residual-park-prep-census`](../../plan/harness/census-docs/c-8g-feedback-thick-residual-park-prep-census.md). ADR: [`feedback-thick-residual-park-prep`](../adr/feedback-thick-residual-park-prep.md). **C-8 remains `[~]`**. **≠** lossless GA / CallSuper / legacy remove / postfix GA / C-0e unpark. Product next = **仍 park C-0e**.

### C-0z (done · cross-axis thick-unlock convergence ledger)
Meta four buckets index nine axis-local thick park-preps (C-0e-2 · C-0v8g · C-1e · C-2e · C-3fy · C-4f · C-5i · C-7d · C-8g) + cross-axis Unlock checklist for leaving product default park C-0e; **zero** type_checker / CI / formatter / fuzz change. Census: [`c-0z-cross-axis-thick-unlock-convergence-ledger-census`](../../plan/harness/census-docs/c-0z-cross-axis-thick-unlock-convergence-ledger-census.md). ADR: [`cross-axis-thick-unlock-ledger`](../adr/cross-axis-thick-unlock-ledger.md). **C-0e remains `[-]`**. **≠** C-0e unpark / unlock#3 install / any thick-bucket GA. Product next = **仍 park C-0e**.

### C-0e-3 (done · forced-`as` integer literal static boundary)
Forced `as` (`Expr::Cast`) integer literals: OOR → **S011**; wrong suffix → **S004** (align assign); variable `as` OOR still **R003**; `as?` unchanged. Census: [`c-0e-3-integer-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-3-integer-as-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / `is_integer_narrowing` change / `as?` change / full narrowing GA. Product next = **仍 park C-0e**.

### C-0e-4 (done · paren forced-`as` integer literal static boundary)
Forced `as` peels nested `Expr::Group`: `(128) as Int8` / `((128)) as Int8` → **S011**; `(8i16) as Int8` → **S004**; `(128) as? Int8` still nil. Census: [`c-0e-4-paren-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-4-paren-as-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / float-as / `as?` change / assign-side Group peel. Product next = **仍 park C-0e**.

### C-0e-5 (done · forced-`as` float-literal → integer static boundary)
Forced `as` float literals (`Literal::Double`, incl. Group peel / `f32` suffix) → integer target **S004** (align assign); `1.5 as? Int8` still runtime; variable float cast unchanged. Census: [`c-0e-5-float-as-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-5-float-as-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / `as?` change / assign Group / Unary peel. Product next = **仍 park C-0e**.

### C-0e-6 (done · assign/let Group literal static boundary)
Assign/let init peels nested `Expr::Group`: `(128)` / `((128))` → **S011**; `(8i16)` → **S004** (mirror C-0e-4). Census: [`c-0e-6-assign-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-6-assign-group-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / Cast Unary peel / `as?` change. Product next = **仍 park C-0e**.

### C-0e-7 (done · cast Unary-Neg integer literal static boundary)
Forced `as` after `peel_groups` folds one `Unary Neg` + integer literal: `(-129) as Int8` → **S011**; `(-8i16) as Int8` → **S004**; `-128 as Int8` still **S011**; `as?` unchanged. Census: [`c-0e-7-cast-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-7-cast-unary-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / MIR R003 fix / assign Unary. Product next = **仍 park C-0e**.

### C-0e-8 (done · assign/let Unary-Neg integer literal static boundary)
Assign/let after `peel_expr_groups` folds one `Unary Neg` + integer literal: `(-129)` → **S011**; `(-8i16)` → **S004**; `((-129))` → **S011**; bare `-128` still OK. Census: [`c-0e-8-assign-unary-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-8-assign-unary-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / MIR R003 fix / Cast rework. Product next = **仍 park C-0e**.

### C-0e-9 (done · MIR Group/Unary infer)
`infer_expr_init_type` peels nested `Group` and folds one `Unary Neg` + integer literal so cast/assign emit **NumericCast**: `(-128) as Int8` / `let x: Int8 = (-128)` run **-128** (≠ TypeCast R003). Census: [`c-0e-9-mir-group-unary-infer-census`](../../plan/harness/census-docs/c-0e-9-mir-group-unary-infer-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / NumericCast static GA / semantic rework. Product next = **仍 park C-0e**.

### C-0e-10 (done · assign float-Group literal static boundary)
Assign/let after `peel_expr_groups`: `Literal::Double` → integer annotation → **S004** (mirror C-0e-5): `1.5` / `(1.5)` / `((1.5))` / `1.5f32` → **S004**; `Double = (1.5)` OK; `1.5 as Int8` still **S004**. Census: [`c-0e-10-assign-float-group-literal-static-boundary-census`](../../plan/harness/census-docs/c-0e-10-assign-float-group-literal-static-boundary-census.md). ADR: [`integer-narrowing-literal-static-boundary`](../adr/integer-narrowing-literal-static-boundary.md). **C-0e remains `[-]`**. **≠** C-0e unpark / Cast rework / MIR / `is_integer_narrowing`. Product next = **仍 park C-0e**.

## Next

Default next after **C-0e-10**: **仍 park C-0e** (product umbrella; C-0e-0/1/2 park-prep + C-0e-3…10 literal/`Group`/float/Unary/MIR-infer/assign-float floors done; narrowing GA thick; **不**宣称 C-3/C-0e/C-5/C-7/C-8 `[x]`). Execution window **C-0e-10** closed: assign float-Group Double→integer **S004** (≠ unpark; C-0e remains `[-]`). **C-0e-9** MIR Group/Unary infer closed. **C-0e-8** assign Unary closed. **C-0e-7** Cast Unary closed. **C-0e-6** assign Group closed. **C-0e-5** float-as closed. **C-0e-4** paren/`Group` closed. **C-0e-3** bare forced-`as` literal closed. **C-0z** cross-axis thick-unlock convergence ledger closed. **C-7d** test-signal thick residual park-prep (four buckets; ≠ Farm/CDN scaffold exit; ≠ multi-fuzz; ≠ soft→required; ≠ shard; ≠ CI/count-gate/fuzz change; C-7 remains `[~]`). **C-8g** feedback thick residual park-prep (four buckets; ≠ lossless GA; ≠ CallSuper; ≠ legacy remove; ≠ postfix; ≠ formatter/parser change; C-8 remains `[~]`). **C-1e** ManagedHeap thick residual park-prep (four buckets; ≠ promotion/card/deep-roots/compact GA; ≠ default-on opt-in; ≠ ManagedHeap default path change; C-1 remains `[x]`). **C-2e** Backend residual park-prep (four buckets; ≠ tls.server paid raise; ≠ macOS required full-native; ≠ CI/capability `native=` change; C-2 remains `[x]`). **C-4f** manifest↔lock thick residual park-prep (four buckets; ≠ full reconcile; ≠ delete infra fields; ≠ resolver/installer default change; C-4 remains `[x]`). **C-0e-2** integer narrowing thick residual park-prep (four buckets; ≠ unpark). **C-0v8g** MethodId unlock#3 fail-closed park-prep (four buckets; ≠ unlock#3 install; ≠ MethodId GA). **C-5i** macro/embed thick residual park-prep (four buckets; ≠ runtime change; ≠ C-5 `[x]`). **C-3fz** HostFn arity pilot honesty (**622**/632 fixed; deferred **10** incl. `RandomNextInt64`; ≠ dual-into-table). **C-3fy** MIR thick residual park-prep (four buckets; ≠ new MIR codes; ≠ C-3 `[x]`). **C-0v8f** MethodId unlock#1 dual-track park-prep; **C-0v8e** unlock-bar residual inventory; **C-0v8d** codable L14 + residual honesty ledger; **C-0v8c** testing/file/deque/net; **C-0v8b** synui controls/signals; **C-0v8a** channel/fmt Sendable; **C-0v7z** metrics/log/encode/`orm_save`; **C-0v7y** task/await/TaskGroup; **C-0v7x** sql query/txn/row + orm; **C-0v7w** sql handle/pool/bind; **C-0v7v** result/env/sync; **C-0v7u** f32_* residual batch; **C-0v7t** f32_isfinite; **C-0v7s** f32_hypot; **C-0v7r** f32_fmod; **C-0v7q** f32_floor; **C-0v7p** f32_expm1; **C-0v7o** f32_exp2; **C-0v7n** f32_exp; **C-0v7m** f32_erfc; **C-0v7l** f32_erf; **C-0v7k** f32_cosh; **C-0v7j** f32_cos; **C-0v7i** f32_copysign; **C-0v7h** f32_ceil; **C-0v7g** f32_cbrt; **C-0v7f** f32_atanh; **C-0v7e** f32_atan2; **C-0v7d** f32_atan; **C-0v7c** f32_asinh; **C-0v7b** f32_asin; **C-0v7a** f32_acosh; **C-0v6z** f32_acos; **C-0v6y** f32_abs; **C-0v6x** i128_abs; **C-0v6w** int_min; **C-0v6v** int_max; **C-0v6u** leading_zeros128; **C-0v6t** int_abs; **C-0v6s** character_is_single_scalar; **C-0v6r** bigint_cmp; **C-0v6q** bigint_mul; **C-0v6p** bigint_sub; **C-0v6o** bigint_add; **C-0v6n** bigint_from_string; **C-0v6m** channel_select_timeout; **C-0v6l** channel_select_default; **C-0v6k** channel_select; **C-0v6j** bytes_slice; **C-0v6i** bytes_concat; **C-0v6h** Sendable assign; **C-0v6g** regex_find_all; **C-0v6f** array_zip; **C-0v6e** array_sort_by; **C-0v6d** array_flat_map; **C-0v6c** array_chunked; **C-0v6b** dns_resolve; **C-0v6a** str_* façades; **C-0v6** MethodId park-prep; **C-0v5** wasm **46/46**; **C-0w** extension method-arg → S004. C-0 remains `[x]` thin (C-0a…u + C-0a+/C-0v/**C-0v5**/**C-0v6**/**C-0v6a**/**C-0v6b**/**C-0v6c**/**C-0v6d**/**C-0v6e**/**C-0v6f**/**C-0v6g**/**C-0v6h**/**C-0v6i**/**C-0v6j**/**C-0v6k**/**C-0v6l**/**C-0v6m**/**C-0v6n**/**C-0v6o**/**C-0v6p**/**C-0v6q**/**C-0v6r**/**C-0v6s**/**C-0v6t**/**C-0v6u**/**C-0v6v**/**C-0v6w**/**C-0v6x**/**C-0v6y**/**C-0v6z**/**C-0v7a**/**C-0v7b**/**C-0v7c**/**C-0v7d**/**C-0v7e**/**C-0v7f**/**C-0v7g**/**C-0v7h**/**C-0v7i**/**C-0v7j**/**C-0v7k**/**C-0v7l**/**C-0v7m**/**C-0v7n**/**C-0v7o**/**C-0v7p**/**C-0v7q**/**C-0v7r**/**C-0v7s**/**C-0v7t**/**C-0v7u**/**C-0v7v**/**C-0v7w**/**C-0v7x**/**C-0v7y**/**C-0v7z**/**C-0v8a**/**C-0v8b**/**C-0v8c**/**C-0v8d**/**C-0v8e**/**C-0v8f**/**C-0v8g** + **C-0e-0/1/2/3/4/5/6/7/8/9** + **C-0z** + **C-0w** done; **C-0e `[-]`**; MethodId GA still park; unlock#1 dual-track park-prep landed; unlock#3 park-prep inventory landed (install still missing); `f32_*` cluster 42/42; same-shape thin façade batch debt exhausted; intentional non-thin residuals pinned). C-3 remains `[~]` (C-3a…**ca** + C-3cc…**C-3fz** done; HostFn fixed-arity pilot **622**/632 honest (**C-3fz**; deferred **10**); dual + DefId + **MIR thick residual** park-prep done; C-3cb / thick MirOp GA / Call(ModuleId) / full DefId GA / stdlib owner populate / four thick buckets still park; scalar non-pilot thin stack floors exhausted). C-5 remains `[~]` (C-5a…**h** + **C-5i** park-prep done; four thick embed buckets still park). C-7/C-8 remain `[~]`. **C-9 `[x]`**. **C-6 `[x]`**. **C-4 `[x]`**. Maturity still ~2.6/5.
