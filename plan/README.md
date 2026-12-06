# plan/ — SYX 规划与状态 SSOT

本目录是 **维护者规划主入口**。当前活轨道 = **可用性恢复期（P0–P3）**。用户面向文档仍在 `docs/` 与 `books/`。

> **plan-001（开源清理）：** 窗账本 / tip / `.cursor/plans` 迁往**内部私有兄弟仓**（`ledger/`）。本仓保留 [`plan-001-cleanup.md`](plan-001-cleanup.md) 与 [`cleanup-manifest/`](cleanup-manifest/)；**冻结**新增 `qs1_*_first_slice` 与功能窗 tip bump。双仓政策见 [`docs/dual-repo.md`](../docs/dual-repo.md)。

## 读什么

| 文件 | 用途 |
|------|------|
| [01-project-status.md](01-project-status.md) | **当前整体状态**（语料指标驱动；~2.5/5；tutorial 33/33） |
| [02-improvement-roadmap.md](02-improvement-roadmap.md) | **活 backlog**（P0 止血 → P1 结构 → P2 文档 → P3 能力） |
| [03-maintainer-harness-governance.md](03-maintainer-harness-governance.md) | **语料闸门 + 证据链治理**（C-9 已归档；对接 P0-1） |
| [ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) | **2026-12 系统分析**（D1–D10 / 附录复现；本轮整合输入） |
| [harness/](harness/) | 维护者 census 脚本/文档（不进公开默认 `cargo test`） |
| [syx-status-final-report.md](syx-status-final-report.md) | 外部只读审计输入（2026-11） |
| [archive/](archive/) | 冻结历史：C-* 收敛期全账、SA/R/U、可信度、Wave… |

产品名：**SYX**（sy-ex）；源扩展名 **`.sy`**；工程清单 **`syx.toml`**。

## 与其它目录的边界

| 位置 | 角色 |
|------|------|
| `plan/` | 活规划与状态（**P0–P3**） |
| `plan/archive/02-improvement-roadmap-convergence-c-star-ledger.md` | 收敛期 C-* 全账（冻结） |
| `plan/archive/02-improvement-roadmap-sa-r-u-ledger.md` | SA-0…R-49 + U-0…U-40 详账（冻结） |
| `plan/archive/03-maintainer-harness-governance-c9.md` | C-9 证据链原稿（冻结） |
| `docs/adr/` | 绑定架构决议 |
| `books/shared/implementation-status.md` | 能力现状表 |
| `docs/gates/` | 工程闸门契约 |
| `.cursor/plans/` | 当前窗施工草稿（**不**替代本目录勾选） |

## 如何更新

1. 勾选 [02-improvement-roadmap.md](02-improvement-roadmap.md) 对应 **P0/P1…** ID。  
2. 语料数字或成熟度变了 → 改 [01-project-status.md](01-project-status.md)（附 corpus 输出）。  
3. 闸门/分桶规则变了 → 改 [03-maintainer-harness-governance.md](03-maintainer-harness-governance.md)。  
4. 对外能力变了 → 同步 `implementation-status.md` + `capabilities.toml`。  
5. 方向变更 → 先 `docs/adr/`，再改 `02`。  
6. **不要**在 `archive/*-ledger.md` 上继续当 backlog 打勾。  
7. 开新窗口：引用 `02` 的 **P0-*** ID；需要施工步骤时再建 `.cursor/plans/*.plan.md`。

**当前提示：** **M1 / M2 / P1-5 `[x]`**；**P1-3 `[~]`**（P1-3a/b/c：farm+pages+`syx-embedded-std`+`syx-cache-fingerprint`；driver **14,780** &lt;15k；仍欠 allow/clippy）；P1-4 用户可见 `[x]` / 全量余量；**默认下一 = P2-3**。workspace **0.4.3**；tutorial **33/33**；corpus known-failures **0**。冻结新 floor / park-prep / façade。**不**勾 M3 / 全量 P1-3 / 语言 GA。
