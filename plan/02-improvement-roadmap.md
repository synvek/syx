# SYX 改进路线图（可用性恢复期 · P0–P3）

> **维护：** 勾选状态与默认下一变更时更新；页眉只留最近要点。  
> **状态页：** [`01-project-status.md`](01-project-status.md)  
> **治理详章：** [`03-maintainer-harness-governance.md`](03-maintainer-harness-governance.md)  
> **分析输入：** [`ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md)  
> **最近更新：** 2026-12-06 · **P1-3c**（`syx-embedded-std` + `syx-cache-fingerprint`；driver **14,780** &lt;15k）；P1-3 **`[~]`**；**默认下一 = P2-3**；**不**勾 M3 / 全量 P1-3；仍冻结**新开** floor / park-prep / façade。

## 0. 时代切换

| 已退出 / 冻结 | 现开 |
|---------------|------|
| 可信度 0→4 · SA · R-0…49 · U-0…40 | — |
| **收敛期 C-***（薄闸 / park-prep / façade 主推进） | 详账 → [`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md) |
| — | **可用性恢复期 P0–P3**（本文件） |

**排序原则：** ① 教程已写的程序重新能跑 → ② 语料闸门防再退 → ③ 降维护成本 → ④ 最后才扩张能力面。

**默认下一不再是 park C-0e / 新 C-* 薄窗。** 新窗用 `P0-*` / `P1-*`；C-* 厚余片保持 park，**不**作为产品默认下一。

```mermaid
flowchart TD
  subgraph W1["第 1 周 · 止血 0.4.3"]
    A0["P0-0 冻结"] --> A1["P0-1 语料闸门"]
    A1 --> A2["P0-2 ?? / ! / ?."]
    A1 --> A3["P0-3 语义误报"]
    A1 --> A4["P0-4 继承 + is + 沙箱"]
  end
  subgraph W2["第 2–5 周 · 结构"]
    B1["P1-1 MIR verifier"]
    B2["P1-2 语义测试"]
    B3["P1-3 拆 driver"]
    B4["P1-4 清编号"]
    B5["P1-5 CI"]
    B6["P1-6 溢出 ADR"]
  end
  W1 --> W2
```

## 1. 硬 KPI 与硬否

| KPI | 地板 | 说明 |
|-----|------|------|
| tutorial | 清单只减不增 → M1 **33/33** | 见 `03` 语料闸门 |
| examples 入口 | skip 除外全绿 | `corpus-skip.txt` 须写原因 |
| wasm | **46/46** | 恢复期默认不破 |
| browser failed | **0** | 同上 |
| `syx --version` | = workspace 版本 | CI 校验 |

**硬否（P0 完成前）：**

- 新开 `*_floor.rs` / HostFn arity expand / façade batch / MethodId unlock GA  
- 把 mir_floor 测试数增长当作可用性进步  
- 用户可见诊断附带 `C-3x` 等内部窗号  
- 宣称 C-3 / C-5 / C-0e / 语言生产就绪 `[x]`

## 2. P0 —— 止血（**已验收 M1** · 目标发布 0.4.3）

### P0-0 · 冻结账面推进 — `[~]` 生效中

在 P0-1…P0-4 完成前，**暂停**新开 floor、park-prep、HostFn arity expand、façade batch。本文件页眉「默认下一」固定为本节族。

### P0-1 · 语料闸门（`SYX-QUAL-001`） — `[x]`（P0a）

| 项 | 内容 |
|----|------|
| 落地 | [`scripts/verify_corpus.sh`](../scripts/verify_corpus.sh) + [`corpus-known-failures.txt`](../corpus-known-failures.txt)（**0**）+ [`corpus-skip.txt`](../corpus-skip.txt) + [`corpus-known-failures.count`](../corpus-known-failures.count)；CI job **`Corpus gate`**；**默认沙箱**（D10 已关）+ 每文件超时；需权限文件用 `// syx-run-args:` |
| DoD（本窗） | 闸门 required；清单只减不增；`syx --version` = workspace **0.4.3** |
| 余债 | 可选 `*.expected` stdout 比对尚未做 |

详设计见 [`03`](03-maintainer-harness-governance.md) §2。

### P0-2 · 可选值三件套（D1 / D2 / D3） — `[x]`（P0a）

| 缺陷 | 状态 |
|------|------|
| D3 `??` | **关**：`active_block` + `link(cur, right)`；`tutorial/03` 绿 |
| D1 `!` | **关**：`ForceUnwrap` → nil **R007**；嵌套算术 OK |
| D2 `?.` | **关**：`OptionalChain` + Dup/ObjectGet |
| 防再犯 | `_ => {}` 已删；`TuplePattern`/`VariantPattern` → `unreachable!`；`print`/二元算子跟 `active_block` |

**DoD：** `optional_trio` 9 钉绿；`tutorial/03` 移出 known-failures。

### P0-3 · 语义层误报（D4 / D5 / D6 / D8） — `[x]`（P0b2）

| 缺陷 | 状态 / 方向 |
|------|------|
| D4 | **关（P0b）**：dataclass 合成 init `ParamLabel::Same`；位置面语料/测已迁标签 |
| D5 | **关（P0b2）**：`generic_type_ctors` + ctor `infer`/`subst`；`tutorial/24` 出清单；`generic_ctor` ≥3 钉 |
| D6 | **短修关（P0b）**：return/实参 remap Closure；`Array.map(f)` opaque → `InferenceVar`；`07`/`08` 绿 |
| D8 | **关（P0b2）**：AST/parser 保留 struct conformances → `type_conformances`；`struct_protocol` ≥3 钉 |
| 防再犯 | 新 sink 规则必须附**正向**用例，且语料闸门全绿才合入 |

**DoD（整包）：** D4/D5/D6/D8 关；`24` 绿。余 `06/15/21/26/32` 等属次因 / P0-4，不挡 P0-3 `[x]`。

### P0-4 · 继承 / `is` / 沙箱（D7 / D9 / D10） — `[x]`（P0c）

| 项 | 状态 |
|----|------|
| D7 | **关**：call-site `merged_class_fields` + `lookup_field_default`；显式 `init() {}` 仍 0-arg；`14` 出清单 |
| D9 | **关**：`TypeMetadata.parent` + `register_reflect_types`；`runtime_subtype_of` / `Any`；`20` 出清单 |
| D10 | **关**：stdlib/façade 体豁免 S024；corpus 收回默认 nosandbox；`18/29/31/33` 默认沙箱绿 |

**DoD：** tutorial `14/18/20/29/31/33` 绿；`Dog() is Animal` / `is Any` 为 true；空 `import Synchronization` 默认可跑。

### P0d · tutorial 余债 — `[x]`

| 族 | 状态 |
|----|------|
| if-let / HOF `_` | **关**：Optional 解包；map/reduce 闭包形参上下文；`+=` 不 Pop |
| typealias (D13) | **关**：`expand_type_aliases` 于兼容/赋值 |
| MIR CFG (D12 / switch) | **关**：if-case/switch `JumpIfFalse` successors + 非空 fail 块 |
| designated init 实参 | **关**：显式 `init` 调用点按形参压栈（≠ 字段 pad） |
| 清单 | tutorial **33/33**；examples 薄修剪 `deps` / `plugin_demo` |

### P0e · examples → M1 — `[x]`

| 族 | 状态 |
|----|------|
| HTTP×2 | **关（薄修+skip）**：handler → `HTTPResponse`；阻塞 `Http.serve` 入 `corpus-skip`（driver nail 覆盖） |
| service_di | **关**：`__syx_service_lazy_proxy` → `Named`（对齐 resolve） |
| Codable 关联值 | **关**：decode 臂按 `TypeExpr` `as` 转换 |
| comprehensive | **关**：泛型 struct 方法返回 `type_expr_to_id_with_type_params`；data class 标签薄修 |
| 清单 | known-failures **0**；`passed=78` |

### P0 总验收（M1） — `[x]`

- tutorial **33/33**；examples 入口全绿（skip 除外）  
- D1–D10 关闭  
- `corpus` 为 required；known-failures **空**  
- 发布叙事 **0.4.3**；CHANGELOG 列回归修复 + Known issues  
- **已勾 M1**；P1-1 / P1-2 / P1-4 用户可见 / **P1-5** 已关；**M2 `[x]`**；P1-3 **`[~]`**（LOC&lt;15k；欠 allow/clippy）；默认下一 = **P2-3**；**不**勾 M3

## 3. P1 —— 结构性收敛（建议 2–5 周 · LOC 半门槛已过）

| ID | 内容 | 状态 | DoD 摘要 |
|----|------|:----:|----------|
| **P1-1** | 单一 MIR verifier（`SYX-ARCH-003`）：`MirOp` 栈效应/后继唯一来源；82 floor → 薄测试；失败报 ICE（无 `C-3x`）；正向语料零误报 | `[x]` | floor **18 / ~4.5k**（≤5k）；P1-1a/b/c 全勾；floor 诊断无 `C-3*` |
| **P1-2** | `syx-semantic` 测试 ≥ 300；双向检查系统修 D5/D6/D8 类问题 | `[x]` | **443** 测；源码发出 **56** 码各 ≥1 正 1 负；全量双向重写仍 park |
| **P1-3** | 拆 `syx-driver`（farm / marketing 迁出）；去 crate 级 `#![allow]` | `[~]` | P1-3a/b/c：farm+pages+`syx-embedded-std`+`syx-cache-fingerprint`；driver **14,780**；仍欠 allow/clippy → ≠ 全量 / M3 |
| **P1-4** | 清 `phaseNNN` / 源码 `C-*` 污染；用户诊断禁内部编号（lint 钉） | `[~]` | 用户可见 + lint + ICE `[x]`；全量注释/`phase` 盐 → 0 余量 |
| **P1-5** | `continue-on-error` 登记 owner+到期；required ≥ fmt/clippy/lang/corpus/mir_verify/fuzz-smoke | `[x]` | 登记册；PR job soft **5**；book/browser-e2e/gui → nightly |
| **P1-6** | 整数溢出 ADR（建议 Swift：默认 trap，`&+` 回绕）；三后端一致 | `[ ]` | 书 + 实现一致 |

次要缺陷承接：D11–D15（P1）、D16–D18（可并行 P2）。

## 4. P2 —— 文档与叙事（可与 P1 并行）

| ID | 内容 | 状态 |
|----|------|:----:|
| **P2-1** | `01` 成熟度必须引用语料数字 | `[~]` 本整合已起步 |
| **P2-2** | 页眉瘦身（≤5 行要点） | `[~]` 本整合已起步 |
| **P2-3** | 全仓版本号 = workspace（脚本/CI） | `[ ]` |
| **P2-4** | 大文档拆分（implementation-status / architecture-decisions） | `[ ]` |
| **P2-5** | 分析文档入库（gitignore 例外） | `[ ]` 见本轮 `.gitignore` |
| **P2-6** | CHANGELOG「已知回归」小节（0.4.3 起） | `[ ]` |

## 5. P3 —— 能力增强（**仅** P0 完成且语料全绿后）

| ID | 能力 | 状态 |
|----|------|:----:|
| P3-1 | 三后端 differential 强制化 | `[ ]` park |
| P3-2 | `print(instance)` → `CustomStringConvertible` | `[ ]` park |
| P3-3 | 多诊断输出（D16） | `[ ]` park |
| P3-4 | `Sequence` / `Collection` | `[ ]` park |
| P3-5 | WASM 性能（fib 剖析） | `[ ]` park |
| P3-6 | fuzz → parser + semantic + MIR verifier | `[ ]` park |
| P3-7 | 项目级权限声明 + `syx doctor` | `[ ]` park |

**明确不做（语料全绿前）：** HostFn arity expand、MethodId GA、façade batch、JIT Suite-1 扩面、SynUI/Farm 产品化。

## 6. 里程碑

| 里程碑 | 验收 |
|--------|------|
| **M1（0.4.3）** | tutorial 33/33；examples 入口全绿；corpus required；D1–D10 关 — **`[x]`（P0e）** |
| **M2** | 单一 MIR verifier；floor 源 ≤ 5k；semantic 测 ≥ 300；用户诊断无内部编号 — **`[x]`（P1-4 用户可见）** |
| **M3** | driver `src` < 15k；`continue-on-error` ≤ 5；版本号一致；`01` 以语料为准 — soft≤5 + LOC&lt;15k 已满足；**仍 `[ ]`**（欠 **P2-3** 版本一致 + P1-3 去 `#![allow]`/clippy 全 DoD） |
| **M4** | 三后端 differential 全绿；多诊断；溢出语义三后端一致 |

## 7. 立即可执行的前 5 步（P1-3c 后 · **P2-3**）

1. **P2-3**：全仓版本号 = workspace（脚本/CI）；关掉文档 0.4.0/0.4.2 漂移。  
2. **P1-3 余量**（可选）：去 crate 级 `#![allow]`；clippy `-D warnings` 分区收口（仍不单刀勾 M3）。  
3. **P1-4 余量**（可选并行）：清注释/`phase` 指纹盐全仓污染。  
4. **P1-6**：整数溢出 ADR + 三后端一致。  
5. **不做**：新 floor / façade batch / MethodId GA；**不**宣称 M3/全量 P1-3 `[x]`。

## 8. 与冻结 C-* 账本的关系

| 既有 C-* 表述 | 本路线图立场 |
|---------------|--------------|
| 「默认下一 = park C-0e」 | **作废**；现默认下一 = **P2-3**（P1-3c LOC&lt;15k 已过；仍不勾 M3） |
| C-0 sink `[x]` | 保留工程价值，但对泛型/闭包/协议有误报 → P0-3 修正；新 sink 须正向用例 |
| C-3 薄 floor `[x]` | floor 正确拦了部分坏 MIR，但无正向语料 → P0-1 + P1-1「语料零 floor 误报」 |
| C-9 证据链 `[x]` | 已落地；详章并入现 `03`；不回灌公开 meta |

完整勾选史：[`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)。
