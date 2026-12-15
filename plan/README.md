# plan/ — SYX 规划与状态 SSOT

> **入口：** **语义正确性期** · 新 **P0–P3** · **默认下一 = P0-1（沙箱）** · 目标 **0.4.4 / M5** · **≠ 语言 GA** · 基线 `0.4.3` · 见 [`01`](01-project-status.md)。  
> **plan-001：** 窗账本迁私有 `ledger/` — [`plan-001-cleanup.md`](plan-001-cleanup.md) · [`docs/dual-repo.md`](../docs/dual-repo.md)。  
> **读法：** 用户文档在 `docs/` / `books/`；本目录为维护者状态 + backlog。

## 读什么

| 文件 | 用途 |
|------|------|
| [01-project-status.md](01-project-status.md) | **当前整体状态**（§3.2 语义口径；~2.4/5；默认下一 P0-1） |
| [02-improvement-roadmap.md](02-improvement-roadmap.md) | **活 backlog**（新 P0 安全/静默 nil → P1 一致性/typed HIR → P2 缺口 → P3 能力） |
| [03-maintainer-harness-governance.md](03-maintainer-harness-governance.md) | **语料闸门 + 金样本/双后端治理** |
| [ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md](ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md) | **本轮系统分析**（E1–E20 / 附录复现；开账输入） |
| [ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md) | 上轮分析（D1–D10；可用性恢复期输入） |
| [harness/](harness/) | 维护者 census（不进公开默认 `cargo test`） |
| [archive/](archive/) | 冻结历史：可用性恢复期、C-*、SA/R/U、window-plans… |

产品名：**SYX**（sy-ex）；源扩展名 **`.sy`**；工程清单 **`syx.toml`**。

## 与其它目录的边界

| 位置 | 角色 |
|------|------|
| `plan/` | 活规划与状态（**语义正确性期**） |
| `plan/archive/*-availability-recovery-ledger.md` | 可用性恢复期 01/02/03（2026-12-14 冻结） |
| `plan/archive/*-convergence-c-star-ledger.md` | 收敛期 C-* 全账（冻结） |
| `plan/archive/window-plans/` | 已归档 `.cursor/plans` 施工草稿 |
| `docs/adr/` | 绑定架构决议 |
| `books/shared/implementation-status.md` | 能力现状表（后续由一致性矩阵替代人工维护） |
| `docs/gates/` | 工程闸门契约 |
| `.cursor/plans/` | 当前窗施工草稿（**不**替代本目录勾选；2026-12-14 已清空归档） |

## 如何更新

1. 勾选 [02-improvement-roadmap.md](02-improvement-roadmap.md) 对应 **P0/P1…** ID。  
2. 语料数字、探针或一致性矩阵变了 → 改 [01-project-status.md](01-project-status.md)（附 corpus 输出；成熟度只认 §3.2）。  
3. 闸门/金样本/双后端规则变了 → 改 [03-maintainer-harness-governance.md](03-maintainer-harness-governance.md)。  
4. 对外能力变了 → 同步 `implementation-status.md` + `capabilities.toml`（或矩阵）。  
5. 方向变更 → 先 `docs/adr/`，再改 `02`。  
6. **不要**在 `archive/*-ledger.md` 上继续当 backlog 打勾。  
7. 开新窗口：引用 `02` 的 **P0-*** / **P1-*** ID；需要施工步骤时再建 `.cursor/plans/*.plan.md`。  
8. 页眉「最近更新」≤ **3** 项；禁止 Phase/注释盐 chore 占默认下一。

活状态与 KPI 以 [`01` §3](01-project-status.md) 为准（勿在此重复页眉）。
