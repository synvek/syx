# 维护者证据链与语料闸门治理

> **最近更新：** 2026-12-14 · 语义正确性期开账 · 金样本人工审计 · VM==WASM 进闸门 · **默认下一 = P0-1** · **≠ 语言 GA**  
> **状态：** 可用性恢复期闸门（corpus required / known-failures=0）保留；本轮纠偏验收口径。原稿指针见 `archive/`。  
> **索引：** [`02`](02-improvement-roadmap.md) · [`docs/dual-repo.md`](../docs/dual-repo.md) · [`harness/`](harness/) · **≠** 产品语义实现

## 1. 目标

把「程序能跑」「输出语义正确」「维护者窗账本」拆开：

| 公开默认必须证明的 | 维护者可选 / 私有 |
|--------------------|-------------------|
| `lang` 行为测、语料（tutorial/examples）、**一致性测试集**、MIR 不变量、**VM==WASM** | census 脚本、窗 ID 合约、docs 措辞钉 |
| `syx --version` = workspace | plan/harness 元测试 |
| 公开 API 权限拒绝（P0-1） | — |

**核心病症（2026-12-14 复盘仍成立，并升级）：**

1. **元测试替代行为测试** — 钉文档/窗 ID，不钉用户程序语义。  
2. **语料钉快照不钉正确性** — `*.expected` 可由脚本/启发式生成；错误输出（如 `Result.isOk → ok`）被钉成绿。  
3. **只验一个后端** — 闸门只跑 VM；WASM 套件 46/46 ≠ 语料一致（E10）。  
4. **沙箱测只钉内部函数** — façade 豁免使公开 API 放行（E1）；测试与用户写法脱节。  
5. **账面 chore 挤占默认下一** — Phase/注释盐提交占比过高；成熟度被计数器抬高。

可用性恢复期已落地：corpus required、soft≤5、driver 拆分、用户可见 `C-*`=0。  
**本轨治理刀：** 金样本审计（P0-4）· 双后端闸门（P0-5）· 一致性集（P1-1）· 禁止静默 nil（P0-2）。

---

## 2. 语料闸门（`SYX-QUAL-001` · 延续并加严）

### 2.1 设计

```text
scripts/verify_corpus.sh
  ├── tutorial/*.sy
  ├── examples/** 中含 main 的入口
  ├── *.expected（stdout）—— 仅人工确认后提交
  ├── 可选：同一语料再跑 --wasm，stdout 必须一致
  ├── // syx-run-args: …
  ├── corpus-known-failures.txt   # 只减不增
  ├── corpus-skip.txt             # 须写原因
  ├── corpus-backend-divergences.txt  # VM≠WASM 已知分叉；只减不增（P0-5）
  └── corpus-mir090-triggers.txt  # 默认 STRICT 下 MIR090；只减不增（现空）
```

| 规则 | 说明 |
|------|------|
| CI | **required** job `corpus`（已有） |
| 清单单调 | known-failures / backend-divergences / mir090-triggers 只能删不能增（skip 另册） |
| 版本 | `syx --version` = workspace |
| 权限 | 文件头声明；公开 API 默认受沙箱约束（P0-1 后） |
| stdout 金标 | **人工编写/确认**；脚本**不得**自动生成或覆盖；mismatch → 失败 |
| 双后端 | P0-5 起：每条语料 VM 与 `--wasm` 输出一致，或在分叉清单中 |

### 2.2 DoD（本轨增量）

- 继承：闸门 required；known-failures **0**；tutorial **33/33**；examples 入口全绿（skip 除外）。  
- **新增：** `tutorial/17` 等错误金标已纠正；闸门拒绝自动覆盖 expected。  
- **新增：** VM==WASM（或分叉清单只减不增 → 空）。  
- 更新 [`01`](01-project-status.md) 时附脚本摘要；`passed=` **以脚本为准**（勿手写 78/76 漂移）。  
- 本地：`CORPUS_TIMEOUT_SECS=60 SYX=./target/release/syx bash scripts/verify_corpus.sh`

### 2.3 与 mir_floor / 一致性集的关系

| 层 | 职责 |
|----|------|
| 语料闸门 | 正向烟测 +（P0-5 后）双后端一致 |
| 一致性测试集（P1-1） | **语义合同**：书中已承诺特性 × 人工期望；产出特性矩阵 |
| MIR verifier / floor | 负向：非法 MIR 被拒；严格模式下无法解析 → ICE |

只有语料绿、没有一致性集 → 静默错值可被快照「洗白」（已发生）。

---

## 3. 测试分桶

| 桶 | 内容 | 公开默认 CI |
|----|------|-------------|
| **Behavioral** | `tests/lang`、tutorial/examples 语料、differential | **是** |
| **Conformance** | `tests/conformance/`（P1-1）、book-doctest | **是**（P1-1 后 required） |
| **Invariant** | MIR stack/CFG（`mir_floor` / `mir_verify`）；`SYX_MIR_STRICT` | **是** |
| **Security** | 公开 API 权限域测（P0-1） | **是** |
| **Maintainer meta** | census、plan/docs 字符串钉 | **否** → `plan/harness/` |

**硬原则：**

- 公开 CI **不得**依赖「`plan/01` 写了某个窗 ID」。  
- 新开窗禁止再加「只读 docs/plan 断言」进公开测试树。  
- **禁止**用元测试/注释清理勾选抬高 [`01`](01-project-status.md) 成熟度。  
- 金样本变更必须在 PR 描述中写明人工核对结论。

---

## 4. 维护者目录

```text
plan/
  harness/              # census / 窗账本（手跑）
  01 / 02 / 03          # 活状态与 backlog
  archive/              # 冻结账本 + window-plans/
  ProjectAnalysis…12-14 # 本轮缺陷/方案 SSOT 输入
```

`.cursor/plans/`：当前窗施工草稿；**2026-12-14 整批已迁** [`archive/window-plans/`](archive/window-plans/)。新窗引用 `02` 的 **P0-*** / **P1-*** ID 后再建草稿。

---

## 5. CI 分层

| 优先级 | Job / 套件 | 备注 |
|--------|------------|------|
| required | `fmt` · `clippy` · `lang` · **`corpus`** · `mir_floor`/`mir_verify` · `fuzz-smoke` ·（P0-1 后）公开 API 权限测 ·（P1-1 后）conformance / book-doctest | |
| soft（PR） | job 级 **≤5** | [`ci-soft-fail-registry.md`](../docs/gates/ci-soft-fail-registry.md) |
| 维护者可选 | harness census、nightly 顾问 | 不挡默认合并 |

---

## 6. 与产品路线图的关系

| 问题 | 答案 |
|------|------|
| 是否阻塞 P0-2…P0-5？ | **不阻塞**；可与短修并行 |
| 是否恢复「默认下一 = park」？ | **否**；P0/P1 未清则下一必须是具体 P0/P1 ID |
| 是否继续 Phase/注释盐窗？ | **否**（见 `02` P1-4）；一次性脚本除外 |
| 与 E2 静默 nil 的关系 | **真语义/架构缺陷**；本文件保证闸门能抓住，不替代 typed HIR |

---

## 7. 风险与缓解

| 风险 | 缓解 |
|------|------|
| 金样本再次被脚本覆盖 | 闸门/CI 禁止无确认写入；PR 要求核对说明 |
| 双后端使语料变红 | 分叉清单只减不增；优先修 E10 类 |
| 严格模式一次爆大量 ICE | 先环境变量开启 → 修 → 再默认 |
| 成熟度叙事回潮到计数器 | `01` §3.2 为唯一抬分口径；评审拒绝 chore 抬分 |
| 公开 PR 依赖私有 plan | dual-repo：默认测试零私有依赖 |

---

## 8. 立即可执行最小切片

1. **闸门：** 禁止 `verify_corpus.sh`（及辅助脚本）自动覆盖 `*.expected`。  
2. **审计：** 按分析附录 A 筛可疑 expected；先修 `tutorial/17`（E8）。  
3. **双后端：** 加 `--wasm` 对比；登记 E10 分叉。  
4. **安全测：** 公开 API 五域用例进 Behavioral（对接 P0-1）。  
5. **不做：** 新 floor / façade batch / Phase chore 默认窗；**不**宣称语言 GA。

验收一句：`金样本人工确认；语料 VM==WASM；公开 API 未授权必拒；默认下一不是 park。`
