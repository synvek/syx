# SYX 环境变量登记表（Ladder 37）

GB 配置 LTS 之后对 `SYX_*` 变量的清点。状态含义：**cli**（已被命令行参数取代）、**ci**（内部使用）、**removed**（已移除）、**deprecated**（已弃用，保留一个季节的回退）。

## 已弃用（请改用命令行参数）

| 变量 | 状态 | 替代 / 说明 |
|------|------|-------------|
| `SYX_JIT_TIER2` | kill-switch / 覆盖 | 未设 → **默认 on**（J3 / **0.6.0**）；`1` 强制开；`0`/`false` 强制关；亦可用 `syx --jit` / `--no-jit` · [jit-default-on-gate](../lang/jit-default-on-gate.md) |
| `SYX_JIT_FASTPATH` | deprecated | `syx --jit-fastpath` |
| `SYX_LLVM_AOT` | deprecated | `syx --llvm-aot` |
| `SYX_EMBED_SANDBOX` | deprecated | `syx --embed-sandbox`（软 HTTP 拒绝；**不是** OS 隔离 — [威胁模型](../adr/macro-embed-threat-model.md)） |
| `SYX_EMBED_WASM_SANDBOX` | opt-in | wasmtime 路径；失败/不可用 → `syx_embed_v2_run` **null**（C-5b；≠ OS 隔离） |
| `SYX_EMBED_SECCOMP` | wired-subset-linux | Linux worker 装 net-deny BPF；非 Linux → null（C-5c-2）；与 `SYX_EMBED_SECCOMP_ALLOWLIST` 互斥 |
| `SYX_MACRO_SECCOMP` | wired-subset-linux | Linux child net-deny BPF；mode `seccomp-netdeny-wired`；非 Linux → M040（C-5c-2）；与 ALLOWLIST 互斥 |
| `SYX_EMBED_SECCOMP_ALLOWLIST` | wired-subset-linux | Linux default-deny allowlist BPF（v11+补项）worker；非 Linux → null；与 SECCOMP 互斥（C-5g）；≠ 全量 syscall GA |
| `SYX_MACRO_SECCOMP_ALLOWLIST` | wired-subset-linux | Linux child default-deny allowlist；非 Linux → M040；与 SECCOMP 互斥（C-5g） |
| `SYX_EMBED_TIMEOUT_MS` | enforced-when-set | 硬墙钟（env 优先于 `syx --embed-timeout-ms`）；in-process null / wasmtime kill（C-5c-1） |
| `SYX_MACRO_TIMEOUT_MS` | opt-in | 宏子进程墙钟；超时 → kill + M040（C-5c-1）；未设 = 无上限 |
| `SYX_EMBED_MEMORY_MB` | soft-when-set | env 优先于 `syx --embed-memory-mb`；stdout 长度事后闸（C-5d 诚实；≠ 真堆计量） |
| `SYX_EMBED_RSS_MB` | wired-subset | Linux `prlimit(RLIMIT_AS)` · Windows Job Object `PROCESS_MEMORY_LIMIT`（worker / wasmtime child）；macOS/其他 → null（C-5d/C-5e） |
| `SYX_MACRO_RSS_MB` | wired-subset | Linux child `prlimit` · Windows 父进程 Job Object assign；超限 → M040；macOS/其他 → M040（C-5d/C-5e） |
| `SYX_EMBED_MACOS_SANDBOX` | wired-subset-macos | macOS：wasmtime 经 `sandbox-exec -n no-network`；in-process → null；非 macOS → null（C-5f）；≠ App Sandbox GA |
| `SYX_MACRO_MACOS_SANDBOX` | wired-subset-macos | macOS child `sandbox_init(SANDBOX_NAMED, no-network)`；非 macOS → M040（C-5f） |

| `SYX_PERMISSION_SANDBOX` | default-on（C-5h） | 未设/`1` → sandbox **开**；`0`/`false` → 退出（`--no-permission-sandbox`）；仍 ≠ OS 隔离 |
| `SYX_ALLOW_NET` | deprecated | `syx --allow-net`（M3-E02 / ADR-310） |
| `SYX_ALLOW_FS` | deprecated | `syx --allow-fs`（M3-E02 / ADR-311） |
| `SYX_ALLOW_ENV` | deprecated | `syx --allow-env`（W1035 / ADR-1379） |
| `SYX_ALLOW_PROCESS` | deprecated | `syx --allow-process`（W1035 / ADR-1379） |
| `SYX_ALLOW_PLUGIN` | deprecated | `syx --allow-plugin`（W1036 / ADR-1380） |
| `SYX_IR_CAPABILITY_GATE` | deprecated | `syx --ir-capability-gate`（M3-E03 / ADR-313） |
| `SYX_BACKEND` | deprecated | `syx --backend cranelift\|llvm` |
| `SYX_CRANELIFT_P20` | deprecated | 通过配置使用 P20 生产默认 |

## 已移除

| 变量 | 状态 | 说明 |
|------|------|------|
| `SYX_CRANELIFT_P19` | removed | P20 为 CI 默认（Ladder 37 GD） |
| `SYX_CRANELIFT_P6`–`P18` | removed | 仅保留 minimal + P20 闸门 |
| `SYX_LLVM_AOT_PHASE2`–`PHASE10` | removed | 由内部 `llvm_aot_phase12_enabled()` 取代 |
| `SYX_MIR_OPT_V17`–`V24` | removed | 仅保留 v25 屏障 |
| `SYX_EMBED_V12`–`V21` | removed | 统一为 `EmbedConfig` |

## 仅供 CI

| 变量 | 状态 | 说明 |
|------|------|------|
| `SYX_LLVM_AOT_PHASE11` | ci | LLVM 阶段级联 |
| `SYX_LLVM_AOT_PHASE12` | ci | Ladder 37 AOT 闸门 |
| `SYX_LLVM_STRICT_GREEN_WEEKS` | ci | inkwell / LLVM GA 脚手架 |
| `SYX_LLVM_PERF_GREEN_SEASONS` | ci | 性能发布 GA |
| `SYX_NIGHTLY` | ci | nightly 阻断脚手架 |
| `SYX_CI_PR` | ci | PR 阻断脚手架 |
| `SYX_CRANELIFT_MINIMAL` | ci | `--minimal` 构建开关 |
| `SYX_USE_MIR` | ci | MIR 流水线测试 |
| `SYX_LLVM_PARITY_GATE` | ci | CI 中的严格后端对等 |

目标：Ladder 37 之后读取点不超过 40 处（原先约 200+）。

环境变量的日常用法见[快速指南](/zh/quick-guide/)；后端差异见[后端对等](/zh/compiler/backend-parity)。
