# Architecture Decision Records

**开源读者请从这里开始：** [current.md](current.md)（R-49 **现行 ADR 短表**，约 15 条）· [capabilities-summary.md](capabilities-summary.md)（现行能力摘要，按域，无窗 tip）。

开源清理（plan-001）后 ADR **双轨**；R-49 起以 `current.md` 为公开现行集入口：

| 文档 | 角色 | 可见性 |
|------|------|--------|
| [current.md](current.md) | **R-49 现行 ADR 短表**（10–20 条指针） | 公开 |
| [capabilities-summary.md](capabilities-summary.md) | **现行能力主入口**（按域；无窗 tip） | 公开 |
| [stdlib-swift-alignment.md](stdlib-swift-alignment.md) | **SA-0-01**：标准库 Swift 对齐章程（三层模型、破坏性、禁 Foundation） | 公开 |
| [sa-2-01-do-catch.md](sa-2-01-do-catch.md) | **SA-2-01**：语言面 `do/catch`；`try` 仅表达式；破坏性删除语句级 `try { }` | 公开 |
| [language-book-ssot.md](language-book-ssot.md) | **S1-01**：书（Swift 风格）为语言面 SSOT + 一周期兼容弃用 | 公开 |
| [stage1-s1-07-overflow-wrap-scope.md](stage1-s1-07-overflow-wrap-scope.md) | **S1-07 scoped**：整数溢出 **wrap SSOT**；≠ trap / R011 / `&+` / 阶段1退出 | 公开 |
| [integer-overflow.md](integer-overflow.md) | **P1-6 scoped**：恢复期批准 **默认 wrap**（继承 S1-07）；≠ trap / `&+` / R011 / 语言 GA | 公开 |
| [stage1-s1-08-cli-multidiag-scope.md](stage1-s1-08-cli-multidiag-scope.md) | **S1-08 scoped**：LSP + 单文件 check + 项目 check parse 多诊；≠ build·run 多诊 / 阶段1退出 | 公开 |
| [stage1-s1-09-book-kpi-ci-scope.md](stage1-s1-09-book-kpi-ci-scope.md) | **S1-09 scoped**：en `book_pass_rate` CI 硬闸（100% + parse_fail=0）；≠ zh 矩阵 / 阶段1退出 | 公开 |
| [stage1-s1-10-vm-inventory-scope.md](stage1-s1-10-vm-inventory-scope.md) | **S1-10 scoped**：VM allowlist + CI = 验收完成；≠ 拉满 / 三后端 / 阶段1退出 | 公开 |
| [stage1-exit-examples-leg.md](stage1-exit-examples-leg.md) | **阶段1退出 examples 腿**：S1-10 VM + S0 三后端薄冒烟；≠ 拉满 / ≠ allowlist 全三后端 | 公开 |
| [stage1-exit.md](stage1-exit.md) | **阶段1退出（S1-I27）**：三件套证据齐；S1-04/05 等为退出后余项；≠ 产品 GA | 公开 |
| [stage2-open.md](stage2-open.md) | **阶段2开工（S2-I1）**：S2-01…07 轴；首刀 = 治理面普查基线；≠ S2-01 满勾 / ≠ 阶段2退出 | 公开 |
| [r-42-simd-object-charter.md](r-42-simd-object-charter.md) | **R-42**：simd Object residual 章程（禁 wipe） | 公开 |
| [macro-embed-threat-model.md](macro-embed-threat-model.md) | **C-5a**：macro/embed 威胁模型（reexec-only / soft embed；≠ OS isolation） | 公开 |
| [architecture-decisions.md](architecture-decisions.md) | **P2-4 stub**：正文已迁 [`plan/archive/architecture-decisions-historical-ledger.md`](../../plan/archive/architecture-decisions-historical-ledger.md)；≠ 现行 SSOT | 公开 stub |
| 私有仓 `ledger/adr-window-stream.md` | 窗级 Decision 流水 | **仅内部** |
| 私有仓 `ledger/architecture-decisions.full.md` | ADR 全量副本 | **仅内部** |

Numbered charters (`NNN-*-charter.md`) are **retired**. Do **not** add new numbered ADR files.

**维护约定（plan-001）：**

- 公开叙事改能力边界 → 更新 `capabilities-summary.md`
- 内部窗级进度 / tip → 只写内部 ledger；**禁止**在公开 CI 钉 tip / 序词指纹
- 功能语义变更仍须有架构依据；新功能 PR 只进本仓（public）
