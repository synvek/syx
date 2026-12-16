# SYX 改进路线图（语义正确性期 · 新 P0–P3）

> **最近更新：** 2026-12-16 · **M10** `[x]` · P1-2 table-first  
> **索引：** [`01`](01-project-status.md) · [`03`](03-maintainer-harness-governance.md) · [分析 12-14](ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md)  
> **维护：** 勾选或默认下一变时更新本节 + §7；页眉「最近更新」≤ **3** 项。

## 0. 时代切换

| 已退出 / 冻结 | 现开 |
|---------------|------|
| 可信度 · SA · R · U · 收敛期 C-* | 详账 → `plan/archive/` |
| **可用性恢复期（旧 P0–P3 / M1–M3）** | 详账 → [`archive/02-…-availability-recovery-ledger.md`](archive/02-improvement-roadmap-availability-recovery-ledger.md) |
| — | **语义正确性期（本文件 · 新 P0–P3）** |

**排序原则：** ① 消灭静默错误与安全放行 → ② 验收口径改为语言书语义 → ③ 用 typed 中间层替代 carve-out → ④ 最后才扩张能力面。

**默认下一不允许为 park**，只要本节 P0/P1 仍有未完成项。P1 主轴已满勾后允许 **park**。

```mermaid
flowchart TD
  subgraph S1["1–2 周 · 0.4.4 / M5"]
    A1["P0-1 沙箱公开 API"]
    A2["P0-2 禁止静默 nil"]
    A3["P0-3 try?/async/sorted/Result/for/计算属性"]
    A4["P0-4 金样本审计"]
    A5["P0-5 VM == WASM"]
  end
  subgraph S2["3–6 周 · 0.5.0 / M6"]
    B1["P1-1 一致性测试集"]
    B2["P1-2 typed HIR"]
    B3["P1-3 其余 ICE"]
    B4["P1-4 停止注释 chore"]
  end
  subgraph S3["并行"]
    C1["P2 语法缺口 ADR / 诊断"]
  end
  S1 --> S2
  S1 --> S3
  S2 --> D["P3 能力增强"]
```

## 1. 硬 KPI 与硬否

| KPI | 地板 | 说明 |
|-----|------|------|
| 公开 API 沙箱 | 未授权必须拒绝 | E1；五域各 ≥2 公开 API 测 |
| 静默错误值 | **0** | 无法解析 → ICE，不生成兜底 `nil` |
| 特性探针 / 一致性集 | M5 ≥80% 书中已承诺；M6 错误值列 0 | 人工期望，禁止快照覆盖 |
| 语料 VM vs WASM | 输出一致；分叉清单只减不增 | P0-5 |
| tutorial / corpus | known-failures 只减不增 | 继承可用性恢复期闸门 |
| wasm 套件 | **46/46** | 恢复期硬 KPI 延续 |
| `syx --version` | = workspace | CI 校验 |

**硬否（P0 完成前）：**

- 新开 `*_floor.rs` / HostFn arity expand / façade batch / MethodId unlock GA  
- 按 crate 开 Phase/注释盐 chore 当作默认下一  
- 脚本自动生成或覆盖 `*.expected`  
- 把语料 `passed=`、floor 行数、注释清理数解释为语言成熟度  
- 宣称语言 GA / 生产就绪  

## 2. P0 —— 正确性与安全（目标发布 **0.4.4** / **M5**）

### P0-1 · 权限沙箱在公开 API 生效（E1） — `[x]`

| 项 | 内容 |
|----|------|
| 方案 | 权限检查放在**宿主函数执行时**（运行时 capability）；撤销「stdlib façade 一律豁免」；stdlib 内部初始化走内部通道或显式白名单 |
| 测试 | fs / env / net / process / plugin 各 ≥2：公开 API 未授权 → `S024`/运行时拒绝；授权后成功 |
| DoD | 分析附录 B 的 E1 复现默认失败、加 `--allow-fs` 后成功；空 `import Synchronization` 仍可跑 |

### P0-2 · 禁止静默 `nil` — `[x]`

| 步骤 | 内容 |
|------|------|
| 1 | 盘点 MIR 降级：`ConstNil` 兜底、方法调用末尾 `ObjectGet` 兜底 — `[x]` |
| 2 | 「无法解析 → 生成 nil」改为 **ICE**（MIR090，带源码位置）— `[x]` |
| 3 | 先 opt-in 跑语料 + 探针；**默认开启** — `[x]`（`corpus-mir090-triggers.txt` 空；`SYX_MIR_STRICT=0` 逃生） |
| DoD | STRICT 默认开 ✓；E2–E4 错值仍靠 P1-2；E7/E9 已关 |

### P0-3 · 短修 E5–E8、E11、E12 — `[x]`

| 缺陷 | 方向 |
|------|------|
| E5 `try?` | 补 catch 区域 — `[x]` |
| E6 async `await` 结果 | 连接 async 入口返回值/续体 — `[x]` |
| E7 `sorted(by:)` | 修正闭包比较器 — `[x]` |
| E8 `Result.isOk`/`isErr` | 修正宿主/MIR 映射；同步修金样本 — `[x]` |
| E11 双 `for i` | 循环变量子作用域 — `[x]` |
| E12 计算属性 | memberwise 合成过滤 — `[x]` |

每项 ≥3 个行为测试。

### P0-4 · 金样本人工审计 — `[x]`

| 项 | 内容 |
|----|------|
| 方案 | 47 个 `*.expected` 加 `# audited-by: synswx`；`verify_corpus` 比对时剥注释行；禁 `CORPUS_UPDATE_EXPECTED` |
| DoD | `tutorial/17` 第 6–9 行四个 `true` — `[x]` |

### P0-5 · 后端一致性进闸门（E10） — `[x]`

`verify_corpus.sh` 对有 `.expected` 的语料再跑 `--wasm`；`corpus-backend-divergences.txt` 只减不增。  
**DoD：** 闸门已挂；分叉继续收缩（清单可非空）。清单 **0**（≤9 已达）。

### P0 总验收（M5 / 0.4.4）

- E1 关且五域公开 API 有测 — `[x]`  
- `SYX_MIR_STRICT` **默认开** — `[x]`  
- E5–E8、E11、E12 关 — `[x]`  
- 金样本审计完成 — `[x]`  
- 语料上 VM 与 WASM 双后端闸 — `[x]`  
- 书中已承诺探针 ≥ **80%** — `[x]`（30/36 ≈ 83%）

## 3. P1 —— 验收口径与架构（目标发布 **0.5.0** / **M6**）

| ID | 内容 | 状态 | DoD 摘要 |
|----|------|:----:|----------|
| **P1-1** | `tests/conformance/`：按 `books/language-guide`「已实现」特性写 3–10 小程序；人工期望；`book-doctest` → required；自动生成特性×状态矩阵 | `[x]` | 36/36；wrong-value=0；book PR ≥95%（实测 100%） |
| **P1-2** | typed HIR / 类型表：`ExprId → TypeId` + 方法解析结果进 MIR；删 `infer_*` 形状分支；协议存在走动态分派 | `[x]` | table-first；形状限 literal/untyped peel；`infer_*`=**3**；E2/E3/E4 关 |
| **P1-3** | 其余 ICE/误报：E13…E20 | `[x]` | E15–E17/E20 关；E13/E18/E19 已关 |
| **P1-4** | 停止低价值清理：`phaseNNN` 一次性脚本或降级「仅用户可见=0」；**禁止**逐 crate chore 窗 | `[x]` | 本轨未开 Phase 盐 |
| **P1-5** | `01` 成熟度只从一致性矩阵计算；有未完成 P0/P1 时默认下一 ≠ park | `[x]` | 默认下一 = **park**（P1 满勾） |

## 4. P2 —— 语法缺口与开发体验（可与 P1 并行）

| ID | 内容 | 状态 |
|----|------|:----:|
| **P2-1** | §2.3 语法缺口逐条 ADR（支持/不支持写进书）；优先：`if case` `_`、`for (k,v)`、`min/max/popLast`、运算符作函数 | `[x]` | [`syntax-gap-decisions`](../docs/adr/syntax-gap-decisions.md)；书+manifest 对齐 |
| **P2-2** | 不支持特性明确诊断（`defer`/`inout` ≠ `S002`） | `[x]` | `defer`→**S070**；`inout`→**S071** |
| **P2-3** | 多诊断（一次报全） | `[x]` | `syx check` ≥2；负例 3；build/run 仍首错 |
| **P2-4** | `print(struct)` → `P(x: 1)` 而非 `{x: 1}` | `[x]` |
| **P2-5** | 语料计数以脚本输出为准（`corpus-passed.count` / `sync_corpus_passed_count.sh`） | `[x]` |

## 5. P3 —— 能力增强（**仅** P0+P1 主轴后）

| ID | 能力 | 状态 |
|----|------|:----:|
| P3-1 | 三后端 differential 扩到 LLVM | `[ ]` park |
| P3-2 | `Sequence` / `Collection` | `[ ]` park |
| P3-3 | WASM 性能 | `[ ]` park |
| P3-4 | fuzz → semantic + MIR | `[ ]` park |
| P3-5 | `&+` 等溢出运算符族 | `[ ]` park |

**明确不做（主轴完成前）：** HostFn arity expand、MethodId GA、façade batch、JIT Suite-1 扩面、SynUI/Farm 产品化。

## 6. 里程碑

| 里程碑 | 验收 |
|--------|------|
| **M1–M3** | 可用性恢复期已达 — 见 archive；**不再**作为本轨默认下一 |
| **M5（0.4.4）** | P0-1…P0-5 DoD；沙箱生效；严格模式默认开；短修+金标+VM==WASM |
| **M6（0.5.0）** | `[x]` 一致性集 required；错误值列 0；typed 分派切片；`infer_*`=6；STRICT 默认；叙事 0.5.0 |
| **M7（0.5.0）** | `[x]` 书中已承诺特性一致性 ≥ **95%**（language-guide check **100%**）；语法缺口每条有 ADR；叙事 **0.5.0** |
| **M8（0.5.0）** | `[x]` Deferred 五项 promised；divergences **0**；tutorial/19 金标；P2-3 多诊断；叙事 **0.5.0** |
| **M9（0.5.0）** | `[x]` P1-3 E15–E17/E20；P2-5 语料 `passed=` SSOT（**78**）；AOT permission bake；叙事 **0.5.0** |
| **M10（0.5.0）** | `[x]` P1-2 table-first（形状仅 literal/untyped peel）；`infer_*`=**3**；P1 主轴满勾；默认下一可 **park**；叙事 **0.5.0** |

## 7. 立即可执行的前 5 步

1. **默认下一 = park**（P1 主轴已满；首次允许）。  
2. **择机薄开 P3**（不进强制下一）：三后端 differential / Sequence 等按需点名。  
3. **P1-3** `[x]`：E15 `static let`、E16 Optional/`nil`、E17 多语句闭包、E20 集合字段默认值。  
4. **P2-5** `[x]`：`scripts/sync_corpus_passed_count.sh` → `corpus-passed.count`（现 **78**）。  
5. **侧修已记**：Native AOT 将 build 时 permission 固化进 exe（env 仅 OR-widen）。

## 8. 与上期账本的关系

| 旧表述 | 本路线图立场 |
|--------|--------------|
| 「默认下一 = P1-2 加深」 | **收口**；现 = **park**。M10 `[x]`；P1-2 table-first；P1 主轴满勾 |
| D1–D10 已关 / M1–M3 `[x]` | **保留为历史事实**；不掩盖 E1–E20 |
| D10「façade 豁免」 | **判定为错误修法** → 新 P0-1 纠正 |
| 启发式稳定 `*.expected` | **降级**：金样本必须人工确认（P0-4） |
| P1-4 注释盐 / Phase chore | **退出默认轨**（新 P1-4） |

完整旧勾选史：[`archive/02-improvement-roadmap-availability-recovery-ledger.md`](archive/02-improvement-roadmap-availability-recovery-ledger.md)。
