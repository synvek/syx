# SYX 项目整体状态

> **维护：** 对外能力叙事、语料指标或成熟度变更时更新。  
> **活 backlog：** [`02-improvement-roadmap.md`](02-improvement-roadmap.md)（**可用性恢复期 · P0–P3**）  
> **治理详章：** [`03-maintainer-harness-governance.md`](03-maintainer-harness-governance.md)  
> **系统分析（本轮 SSOT 输入）：** [`ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md)  
> **最近更新：** 2026-12-06 · **P1-3c**（`syx-embedded-std` + `syx-cache-fingerprint`；driver `src` **14,780** &lt;15k）；P1-3 **`[~]`**（仍欠 allow/clippy）；**默认下一 = P2-3**；**不**勾 M3 / 全量 P1-3。

## 1. 一句话现状

**SYX 0.4.3 已达 M1 + M2；P1-5 soft 半门槛已关；P1-3a/b/c 结构迁出：** tutorial **33/33**，corpus 全绿；`syx-farm` · `syx-capabilities` · `syx-embedded-std` · `syx-cache-fingerprint`；driver `src` **14,780**（LOC 半门槛已过）。  
综合成熟度约 **3.0/5**。**不**宣称 M3（仍欠 P2-3 版本一致 + P1-3 去 `#![allow]`/clippy）。默认下一 = **P2-3**。

对齐章程仍见 [stdlib-swift-alignment](../docs/adr/stdlib-swift-alignment.md)。C-* 收敛期详账已冻：[`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)。

## 2. 版本与冻结

| 项 | 值 |
|----|-----|
| Crate / workspace | **0.4.3**（Cargo `[workspace.package].version` = 公开 SSOT） |
| 对外 semver | **0.4.3**（文档若仍写 0.4.0/0.4.2 视为漂移，见 `02` P2-3） |
| 程序轨道 | 可信度 / SA / R / U / **收敛期 C-*** 账面已退出或冻结；现开 **可用性恢复期（P0–P3）** — **P0/M1 已验收**，默认进 **P1** |
| 架构 SSOT | [`docs/adr/architecture-decisions.md`](../docs/adr/architecture-decisions.md) · [`docs/adr/current.md`](../docs/adr/current.md) |
| 语言面 SSOT | [`docs/adr/language-book-ssot.md`](../docs/adr/language-book-ssot.md) + `books/language-guide` |
| 标准库机器清单 | [`packages/internal/manifest.json`](../packages/internal/manifest.json) |

**默认冻结（P1 期间仍保持，除非窗明确解冻）：**

- 新开 MIR floor、park-prep、HostFn arity expand、façade batch、MethodId GA 窗口  
- 产品伞 GA unpark（Farm / SynUI / marketplace）  
- JIT Suite-1 扩面、真隐式 `CallSuper`、命名官方模块为 `Foundation`  
- 把测试数量、HostFn 数量、C-* 勾选数解释为整语言成熟度  

品牌：产品名 **SYX**；源文件 **`.sy`**；工程清单 **`syx.toml`**。

## 3. 语料与工程指标（指导成熟度）

> 口径：2026-12-06 · `target/release/syx`（workspace **0.4.3**）。更新本页时**必须**附最新 `scripts/verify_corpus.sh` 摘要。

| 指标 | 现状 | 目标（M1） |
|------|------|-------------------|
| tutorial（corpus 默认沙箱口径） | **33 / 33** | **33 / 33** |
| tutorial（默认沙箱、无 header） | 与 corpus 同口径（D10 已关） | **33 / 33** |
| corpus known-failures | **0** | **0**（skip 除外） |
| examples 入口（corpus 口径） | 全绿（skip 除外；HTTP serve 演示在 skip） | 入口全绿（`corpus-skip.txt` 除外） |
| 冷启动 `hello.sy` | **~0.08 s** | 不回退 |
| wasm 行为套件 | **46 / 46** | 不破 |
| browser failed | **0** | 不破 |
| CI soft（job 级 `continue-on-error: true` @ ci.yml） | **5**（P1-5 `[x]`；+1 nested step；口径见 [`ci-soft-fail-registry`](../docs/gates/ci-soft-fail-registry.md)） | 维持 ≤5；M3 另欠 P2-3 版本一致 + P1-3 收口 |
| `syx-driver` `src` LOC | **14,780**（P1-3c；&lt;15k） | 维持 &lt;15k；≠ 勾全量 P1-3 / M3 |
| `syx-mir` floor 文件 | **18**（~4.5k LOC；P1-1 `[x]`） | 维持 ≤5k；薄测守门 |
| `syx-semantic` `#[test]` | **443**（P1-2 `[x]`） | 维持 ≥300；每发出码 ≥1 正 1 负 |
| 用户诊断内部编号 | **无**（P1-4 用户可见 `[x]`；lint 钉） | 全量注释/`phase` 盐 → 0（余量） |

**硬 KPI（恢复期默认不破）：** wasm **46/46**；browser **0** failed；语料闸门清单**只减不增**。

**corpus 摘要（P1-4 · release syx；P1-5 未改语料）：** `known_failures=0 baseline_count=0` · `passed=78` · `failed=0` · `unexpected=0` · `stale=0` · `corpus_gate_ok=1`。

## 4. 阻断级已知回归（D1–D10）

| ID | 现象 | 用户影响 |
|----|------|----------|
| **D1** | `!` 强制解包 | **已关（P0a）** → nil 报 **R007** |
| **D2** | `?.` 可选链 | **已关（P0a）** |
| **D3** | `??` 空合并 | **已关（P0a）**；`tutorial/03` 绿 |
| **D4** | data class 标签构造 → `S042` | **已关（P0b）**；合成 init = `Same` |
| **D5** | 泛型构造未实例化 → `S004` | **已关（P0b2）**；`tutorial/24` 绿 |
| **D6** | 闭包传参/返回 → `S004` | **已关短修（P0b）**；`07`/`08` 绿 |
| **D7** | 带字段父类的子类空 init → `MIR004` | **已关（P0c）**；call-site `merged_class_fields` + `lookup_field_default`；`14` 绿 |
| **D8** | 协议存在类型赋值拒收 | **已关（P0b2）**；struct `: Proto` → `type_conformances` |
| **D9** | `is` / `as?` 向上转型仍为精确名比较 | **已关（P0c）**；`TypeMetadata.parent` + `runtime_subtype_of`；`20` 绿 |
| **D10** | 权限沙箱误伤包内 env/fs；诊断 span 错位 | **已关（P0c）**；stdlib  façade 体豁免 S024；corpus 收回默认 nosandbox |

详复现与根因见分析文档 §4 / 附录 B–C。次要项 D11–D19 见 `02` P1/P2。

## 5. 成熟度快照（诚实下调）

| 领域 | /5 | 判断 |
|------|---:|------|
| 语法 / 诊断 | **2.8** | 用户可见无 `C-*`/`Phase NNN`；多诊断未落地；注释账本余量 |
| 语义 / 泛型 / 引用 | **2.8** | P1-2 码矩阵 443 测；D4–D6/D8/D9 已关；双向推断仍薄 |
| MIR / VM | **3.1** | 单一 verifier；floor ≤5k；ICE 语气；M2 四件齐 |
| Wasm | 3.0 | 46/46 仍在；性能与语料端到端未绑死 |
| Native LLVM | 2.9 | paid 矩阵仍在；非本轮默认 |
| JIT | 1.5 | 非生产默认；扩面冻结 |
| stdlib / HostFn | **2.6** / 2.2 | D10 后空 import 默认可跑 |
| package / security | **2.7** | 默认沙箱 + 用户调用点 S024 |
| CI / docs / release | **2.9** | 语料闸门 required + M1/M2；P1-5 soft≤5；driver &lt;15k；仍欠 P2-3 / M3 |
| LSP / DX | 3.5 | 编辑器面仍强 |

**综合：约 3.0/5 — 研究型 beta；M1 + M2 + P1-5 已达；P1-3 `[~]`（LOC&lt;15k；欠 allow/clippy）；下一刀 P2-3。**  
不宣称 M3 / 语言 GA。

## 6. 开放债（对接 `02`）

### P0 — 止血（M1）— **`[x]`**

1. **P0-0** 冻结 floor / park-prep / façade 新窗 — `[~]`（P1 仍保持）  
2. **P0-1** 语料闸门进 CI — **`[x]`（P0a）**  
3. **P0-2** 可选值三件套 — **`[x]`（P0a）**  
4. **P0-3** 语义误报（D4/D5/D6/D8）— **`[x]`（P0b2）**  
5. **P0-4** 继承 / `is` / 沙箱 — **`[x]`（P0c）**  
6. **P0d** tutorial 余债 — **`[x]`**  
7. **P0e** examples → M1 — **`[x]`**

### P1 — 结构收敛（LOC 半门槛已过；默认下一 = P2-3）

1. **P1-1** 单一 MIR verifier — **`[x]`（P1-1c）**  
2. **P1-2** `syx-semantic` 测 ≥ 300 — **`[x]`（443；每发出码正负成对）**  
3. **P1-4** 用户可见清编号 + lint + ICE — **`[~]`**（用户可见子 DoD `[x]`；全量注释/`phase` 盐余量）  
4. **P1-5** CI soft 治理 — **`[x]`**（登记册；PR job soft **5**；book/browser-e2e/gui → nightly）  
5. **P1-3** 拆 `syx-driver` — **`[~]`**（P1-3a/b/c：farm+pages+embedded_std+fingerprint；driver **14,780**；仍欠去 `#![allow]`/clippy；≠ 全量 / M3）  
6. P1-6 — `[ ]`

### P2 / P3

文档指标化与版本一致；能力增强（differential、多诊断、`Sequence`/`Collection` 等）——语料闸门已绿，可与 P1 并行择机启动。

## 7. 文档边界

| 位置 | 角色 |
|------|------|
| **`plan/01` + `plan/02` + `plan/03`** | 活：状态 + backlog + 维护者治理 |
| **`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`** | 本轮系统分析（缺陷表 / 附录复现） |
| **`plan/archive/*-convergence-c-star-ledger.md`** | 冻：收敛期 C-* 全账 |
| **`plan/archive/02-…-sa-r-u-ledger.md`** | 冻：SA/R/U 全账 |
| **`docs/adr/`** | 架构决议 |
| **`packages/internal/manifest.json`** | 包表面机器 SSOT |
| **`.cursor/plans/`** | 当前窗施工草稿（引用 `02` 的 **P0-*** / **P1-*** ID） |

新工作默认：先改 `02` 勾选 → 必要时 ADR → 再开 `.cursor/plans`（**P1…** 编号；**不再**默认新开 C-* park-prep）。

## 8. 上期退出指针

- 收敛期 C-* 状态/路线图快照：[`archive/01-project-status-convergence-c-star-ledger.md`](archive/01-project-status-convergence-c-star-ledger.md) · [`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)  
- C-9 证据链治理原稿：[`archive/03-maintainer-harness-governance-c9.md`](archive/03-maintainer-harness-governance-c9.md)  
- SA 退出：[sa-exit](../docs/adr/sa-exit.md)  
- U/R 详账：[`archive/02-improvement-roadmap-sa-r-u-ledger.md`](archive/02-improvement-roadmap-sa-r-u-ledger.md)  
- 维护者 census：[`harness/census-docs/`](harness/census-docs/)（公开索引 [`docs/census/README.md`](../docs/census/README.md)）
