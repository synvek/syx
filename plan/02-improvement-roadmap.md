# SYX 改进路线图（可用性恢复期 · P0–P3）

> **最近更新：** 2026-12-11 · **P0-1-park-settle-stdout**（启发式稳定 `*.expected` 车道 closed @`stdout_pins=47`；闸门内未钉 keep-out；P1-4 仍 `[~]`；单窗上限仍 **~90**） · **P2 满** · **默认下一 = park** · **≠ 语言 GA**；冻结新开 floor / park-prep / façade。  
> **索引：** [`01`](01-project-status.md) · [`03`](03-maintainer-harness-governance.md) · [分析](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md)  
> **维护：** 勾选或默认下一变时更新本节 + §4。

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
| 余债 | 可选 `*.expected`：**pilot/b/c/d** 已落地 + **park-settle-stdout**（`stdout_pins=47` opt-in；启发式稳定可钉批 **closed**；闸门内未钉 keep-out：tutorial `05/18/32/33` · examples `basic_demo`/`fib`/`object_demo`/`test_demo` + IO/综合/skip；全量覆盖/特殊归一化仍 park） |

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
- **已勾 M1**；P1-1 / P1-2 / **P1-3** / P1-4 用户可见 / **P1-4e…ai** 生产侧 / **P1-4aj…by** + farm-p101 + **gate-p100-a…i** + **gui-wasm-p100** + **p99-a…b** + **p102-a…b** + **p115-p116** + **p103-p108to110** + **p106** + **p107** + **misc-tiny** + **reset-phase98** + **phase100-needles** + **phase97-hosts** + **phase94-96** + **phase90-93** + **smoke-pin-salt** + **driver-adr-needles** + **lsp-adr-needles** + **lsp-adr-product-needles** + **lsp-hover-adr-needles** + **phase124-ignore-scrub** + **lsp-p33-35-adr-phase-names** + **lsp-p33-rest-names** + **lsp-p34-rest-names** + **lsp-p35-rest-names** + **lsp-p36-rest-names** + **lsp-hint-adr-salt** + **adr-book-needles-ch26** + **adr-book-needles-ch27** + **adr-book-needles-ch10** + **adr-book-needles-ch13** + **adr-book-needles-ch04** + **adr-book-needles-ch05** + **adr-book-needles-ch32** + **adr-book-needles-ch02** + **adr-book-needles-ch22** + **adr-book-needles-ch14** + **adr-book-needles-ch29** + **adr-book-needles-ch33** + **adr-book-needles-ch31** + **adr-book-needles-appb** + **adr-book-needles-ch18** + **adr-book-needles-ch21** + **adr-book-needles-ch09** + **adr-book-needles-ch16** + **adr-book-needles-ch23** + **adr-book-needles-appa** + **adr-book-needles-ch24** + **adr-book-needles-ch28** + **adr-book-needles-ones** + **adr-book-needles-ch15** + **adr-book-needles-ch11a** + **adr-book-needles-ch11b** + **adr-book-needles-ch19a** + **adr-book-needles-ch19b** + **wasi-gc-periph-salt** + **wasi-gc-docs8-salt** + **docs7-headers-a** + **docs7-headers-b** + **docs7-body-a** + **docs7-body-b** + **docs7-status** + **docs6-headers-a** + **docs6-headers-b** + **docs6-body-a** + **docs6-body-b** + **docs6-other** + **docs9-salt** + **docs8-prose** + **docs8-env-a** + **docs8-env-b** + **docs-misc** + **ref-attr-a** + **ref-attr-b** + **ref-types** + **ref-decls** + **zh-ref-attr-a** + **zh-ref-attr-b** + **zh-ref-types** + **zh-ref-decls** + **shared-status-a** + **shared-status-b** + **shared-status-c** + **site-ref-attr-a** + **site-ref-attr-b** + **site-zh-ref-attr-a** + **site-zh-ref-attr-b** + **site-qr-a** + **site-qr-b** + **site-zh-qr** + **site-arch** + **site-macros-types** + **site-props-mem** + **site-structs-str** + **site-subext-qg** + **site-coll-ops-rte** + **site-basics-inh** + **site-init-comp** + **site-opaque-ops** + **editors-pack** + **crates-salt-a** + **crates-salt-b** + **crates-salt-c** + **crates-salt-d** + **crates-salt-e** + **crates-salt-f** + **crates-salt-g** + **llvm-salt-a** + **llvm-salt-b** + **wasi-ladder-a** + **wasi-ladder-b** + **wasi-ladder-c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene**（`fn p33_`…`p36_`=0；hint+…/ones/ch15/ch11/ch19 脱 Phase/ADR；docs/EN+zh-cn language-reference≈0；shared 裸 Phase=0；books/packages host-fn Phase-=0；Phase- 选修 closed；internal-id-leak = 永久合同闸；测 safe 注释 C-*=0（含合同类；含 salt-c）；`c-0*` 文档=0；`fn c*`=0；余 ADR 内容针 + leak keep；wasi 厚梯 22…35→gate 已收口；crates 裸 Phase=0；单窗上限 **~90**）/ **P1-5** / **P1-6 scoped** / **P2-1…6** 已关；**M2 `[x]`** · **M3 `[x]`**；默认下一 = **park**；P1-4 `[~]`；≠ 语言 GA

## 3. P1 —— 结构性收敛（建议 2–5 周）

| ID | 内容 | 状态 | DoD 摘要 |
|----|------|:----:|----------|
| **P1-1** | 单一 MIR verifier（`SYX-ARCH-003`）：`MirOp` 栈效应/后继唯一来源；82 floor → 薄测试；失败报 ICE（无 `C-3x`）；正向语料零误报 | `[x]` | floor **18 / ~4.5k**（≤5k）；P1-1a/b/c 全勾；floor 诊断无 `C-3*` |
| **P1-2** | `syx-semantic` 测试 ≥ 300；双向检查系统修 D5/D6/D8 类问题 | `[x]` | **443** 测；源码发出 **56** 码各 ≥1 正 1 负；全量双向重写仍 park |
| **P1-3** | 拆 `syx-driver`（farm / marketing 迁出）；去 crate 级 `#![allow]` | `[x]` | P1-3a/b/c/d：迁出 + 去 allow + CI clippy；driver **14,747** |
| **P1-4** | 清 `phaseNNN` / 源码 `C-*` 污染；用户诊断禁内部编号（lint 钉） | `[~]` | 用户可见 + lint + ICE `[x]`；**P1-4e…ai** 生产侧 ≈0；测名至 **misc-tiny**；**reset…phase90-93**；**smoke-pin-salt**；**driver-adr-needles**；**lsp-adr-needles**；**lsp-adr-product-needles**；**lsp-hover-adr-needles**；**phase124-ignore-scrub**；**lsp-p33-35-adr-phase-names**；**lsp-p33-rest-names**；**lsp-p34-rest-names**；**lsp-p35-rest-names**；**lsp-p36-rest-names**；**lsp-hint-adr-salt**；**adr-book-needles-ch26**；**adr-book-needles-ch27**；**adr-book-needles-ch10**；**adr-book-needles-ch13**；**adr-book-needles-ch04**；**adr-book-needles-ch05**；**adr-book-needles-ch32**；**adr-book-needles-ch02**；**adr-book-needles-ch22**；**adr-book-needles-ch14**；**adr-book-needles-ch29**；**adr-book-needles-ch33**；**adr-book-needles-ch31**；**adr-book-needles-appb**；**adr-book-needles-ch18**；**adr-book-needles-ch21**；**adr-book-needles-ch09**；**adr-book-needles-ch16**；**adr-book-needles-ch23**；**adr-book-needles-appa**；**adr-book-needles-ch24**；**adr-book-needles-ch28**；**adr-book-needles-ones**；**adr-book-needles-ch15**；**adr-book-needles-ch11a**；**adr-book-needles-ch11b**；**adr-book-needles-ch19a**；**adr-book-needles-ch19b**；**wasi-gc-periph-salt**；**wasi-gc-docs8-salt**；**docs7-headers-a**；**docs7-headers-b**；**docs7-body-a**；**docs7-body-b**；**docs7-status**；**docs6-headers-a**；**docs6-headers-b**；**docs6-body-a**；**docs6-body-b**；**docs6-other**；**docs9-salt**；**docs8-prose**；**docs8-env-a**；**docs8-env-b**；**docs-misc**；**ref-attr-a**；**ref-attr-b**；**ref-types**；**ref-decls**；**zh-ref-attr-a**；**zh-ref-attr-b**；**zh-ref-types**；**zh-ref-decls**；**shared-status-a**；**shared-status-b**；**shared-status-c**；**site-ref-attr-a**；**site-ref-attr-b**；**site-zh-ref-attr-a**；**site-zh-ref-attr-b**；**site-qr-a**；**site-qr-b**；**site-zh-qr**；**site-arch**；**site-macros-types**；**site-props-mem**；**site-structs-str**；**site-subext-qg** + **site-coll-ops-rte** + **site-basics-inh** + **site-init-comp** + **site-opaque-ops** + **editors-pack** + **crates-salt-a** + **crates-salt-b** + **crates-salt-c** + **crates-salt-d** + **crates-salt-e** + **crates-salt-f** + **crates-salt-g** + **llvm-salt-a** + **llvm-salt-b** + **wasi-ladder-a** + **wasi-ladder-b** + **wasi-ladder-c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene**；driver `^fn pNNN_`=**0**；单窗上限 **~90**；**余量见 §7**（测 safe 注释 C-*=0（含合同类；含 salt-c）；ADR 内容针 keep；leak = 永久合同闸；Phase- 选修 closed；**不**因本窗勾满母项） |
| **P1-5** | `continue-on-error` 登记 owner+到期；required ≥ fmt/clippy/lang/corpus/mir_verify/fuzz-smoke | `[x]` | 登记册；PR job soft **5**；book/browser-e2e/gui → nightly |
| **P1-6** | 整数溢出：默认 wrap（S1-07 / P1-6 ADR）；书 + MIR/WASM 钉一致 | `[x]` scoped | 默认 wrap；trap/`&+`/R011/LLVM `native_strict` park |

次要缺陷承接：D11–D15（P1）、D16–D18（可并行 P2）。

## 4. P2 —— 文档与叙事（可与 P1 并行）

| ID | 内容 | 状态 |
|----|------|:----:|
| **P2-1** | `01` 成熟度必须引用语料数字；examples x/y + fresh `verify_corpus.sh` | `[x]` |
| **P2-2** | 页眉瘦身（≤5 行要点）；`01`/`02`/`03`/`README` 统一最近要点 | `[x]` |
| **P2-3** | 全仓版本号 = workspace（脚本/CI）；host/mir+横幅+`verify_version_ssot.sh` | `[x]` |
| **P2-4** | 大文档拆分：status ≤300 活表；ADR ledger → archive + 公开 stub | `[x]` |
| **P2-5** | 分析文档入库：gitignore 放行 `03` + `ProjectAnalysis*`；`git ls-files` 可见 | `[x]` |
| **P2-6** | CHANGELOG「已知回归 / Known issues」小节（0.4.3）；过时 soft-high 已撤 | `[x]` |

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
| **M3** | driver `src` < 15k；`continue-on-error` ≤ 5；版本号一致；`01` 以语料为准 — **`[x]`（P2-1）**；≠ 语言 GA |
| **M4** | 三后端 differential 全绿；多诊断；溢出语义三后端一致 |

## 7. 立即可执行的前 5 步（P0-1-park-settle-stdout 后 · **park**）

**批量：** 单窗改名上限仍 **~90**。driver `^fn pNNN_`=**0**；`fn p33_`…`p36_`=**0**；书针 + wasi 外围 + docs/EN+zh-cn language-reference + **zh-ref-*** + **shared-status-a/b/c** + **site-ref-attr-a/b** + **site-zh-ref-attr-a/b** + **site-qr-a/b** + **site-zh-qr** + **site-arch** + **site-macros-types** + **site-props-mem** + **site-structs-str** + **site-subext-qg** + **site-coll-ops-rte** + **site-basics-inh** + **site-init-comp** + **site-opaque-ops** + **editors-pack** + **crates-salt-a** + **crates-salt-b** + **crates-salt-c** + **crates-salt-d** + **crates-salt-e** + **crates-salt-f** + **crates-salt-g** + **llvm-salt-a** + **llvm-salt-b** + **wasi-ladder-a** + **wasi-ladder-b** + **wasi-ladder-c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene** 已 scrub/settle（shared 裸 Phase≈0；docs 邻接薄残已清；crates 盐 a…g + llvm + wasi-ladder-a/b/c + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene**（crates/llvm 注释盐收口；**crates 裸 Phase=0（含旁路）**；**scripts 裸 Phase=0**；**driver tests Phase-=0**；**docs Phase-=0**（a+b）；**books/site Phase-=0**；**books/packages host-fn Phase-=0**；**Phase- 选修 closed**；**internal-id-leak = 永久合同闸**；测 safe 注释 C-*=0（含合同类；含 salt-c）；`c-0*` 文档=0；`fn c*`=0；余 ADR 内容针 + leak keep；**wasi 厚梯 22…35→gate 已收口**））。

**P1-4 residual 余量（可数；不勾满母项；不自动开）：**

1. **P1-4-adr-book-needles** — books 侧已关；site/editors… + **crates-salt-a…g** + **llvm-salt-a/b** + **wasi-ladder-a/b/c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene** 已关；crates/scripts 裸 Phase=0；driver tests Phase-=0；docs Phase-=0；books/packages host-fn Phase-=0；Phase- 选修 closed；测 safe 注释 C-*=0（含合同类；含 salt-c）；窗外薄残已清；wasi 厚梯已收口；**internal-id-leak = 永久合同闸已验收**；`c-0*` 文档=0；`fn c*`=0；余 ADR 内容针 + leak keep  
2. **P1-4-internal-id-leak** — **已验收永久合同闸**（**internal-id-leak-accept**；针 `Phase `/`C-*` 有意保留；≠ scrub 目标；≠ 勾满 P1-4）  
3. （已关）`wasi_gc_gate22…35` / `SYX_WASI_GC_GATE22…35` **厚梯已收口**（a/b/c）；site 薄残已清；**crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene** 薄盐/合同已收口；**docs Phase-=0**（a+b）；**books/site/packages host-fn Phase-=0**；**Phase- 选修 closed**；**leak = 永久合同闸**；测 safe 注释 C-*=0（含合同类；含 salt-c）  
4. （park）P3-1…7 / trap/`&+`/R011；**不**勾满 P1-4 `[x]`；**不做** 新 floor / façade / MethodId GA / 语言 GA  
5. （已关）测名前缀卫生 + **reset-phase98** / **phase100** / **phase97-hosts** / **phase94-96** / **phase90-93** / **smoke-pin-salt** / **driver-adr-needles** / **lsp-adr-needles** / **lsp-adr-product-needles** / **lsp-hover-adr-needles** / **phase124-ignore-scrub** / **lsp-p33-35-adr-phase-names** / **lsp-p33-rest-names** / **lsp-p34-rest-names** / **lsp-p35-rest-names** / **lsp-p36-rest-names** / **lsp-hint-adr-salt** / **adr-book-needles-ch26** / **adr-book-needles-ch27** / **adr-book-needles-ch10** / **adr-book-needles-ch13** / **adr-book-needles-ch04** / **adr-book-needles-ch05** / **adr-book-needles-ch32** / **adr-book-needles-ch02** / **adr-book-needles-ch22** / **adr-book-needles-ch14** / **adr-book-needles-ch29** / **adr-book-needles-ch33** / **adr-book-needles-ch31** / **adr-book-needles-appb** / **adr-book-needles-ch18** / **adr-book-needles-ch21** / **adr-book-needles-ch09** / **adr-book-needles-ch16** / **adr-book-needles-ch23** / **adr-book-needles-appa** / **adr-book-needles-ch24** / **adr-book-needles-ch28** / **adr-book-needles-ones** / **adr-book-needles-ch15** / **adr-book-needles-ch11a** / **adr-book-needles-ch11b** / **adr-book-needles-ch19a** / **adr-book-needles-ch19b** / **wasi-gc-periph-salt** / **wasi-gc-docs8-salt** / **docs7-headers-a** / **docs7-headers-b** / **docs7-body-a** / **docs7-body-b** / **docs7-status** / **docs6-headers-a** / **docs6-headers-b** / **docs6-body-a** / **docs6-body-b** / **docs6-other** / **docs9-salt** / **docs8-prose** / **docs8-env-a** / **docs8-env-b** / **docs-misc** / **ref-attr-a** / **ref-attr-b** / **ref-types** / **ref-decls** / **zh-ref-attr-a** / **zh-ref-attr-b** / **zh-ref-types** / **zh-ref-decls** / **shared-status-a** / **shared-status-b** / **shared-status-c** / **site-ref-attr-a** / **site-ref-attr-b** / **site-zh-ref-attr-a** / **site-zh-ref-attr-b** / **site-qr-a** / **site-qr-b** / **site-zh-qr** / **site-arch** / **site-macros-types** / **site-props-mem** / **site-structs-str** / **site-subext-qg** / **site-coll-ops-rte** / **site-basics-inh** / **site-init-comp** / **site-opaque-ops** / **editors-pack** / **crates-salt-a** / **crates-salt-b** / **crates-salt-c** / **crates-salt-d** / **crates-salt-e** / **crates-salt-f** / **crates-salt-g** / **llvm-salt-a** / **llvm-salt-b** / **wasi-ladder-a** / **wasi-ladder-b** / **wasi-ladder-c** / **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene**  
6. （已关）driver 测试 `^fn pNNN_`=**0**（≠ 勾满 P1-4）  
7. （续）默认下一 = **park**（**tests-comment-salt-a/b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene** 已关＝测 safe 注释 C-*=0（含合同类；含 salt-c）；ADR 针 / leak 永久闸 keep；Phase- 选修 closed；docs/books/site/packages host-fn Phase-=0；wasi/crates/scripts/driver 薄盐已收口；**不**因本窗勾满 P1-4）  
8. （已关）**P1-4-gate-p100-a…i** / **gui-wasm-p100** / **p99…p107** / **misc-tiny**  
9. （规则）单窗上限 **~90**  
10. （park）不改 ADR 除非开对应窗  
11. （park）不勾满 P1-4 `[x]`；≠ 语言 GA  
12. （park）P3 / trap 仍 park

## 8. 与冻结 C-* 账本的关系

| 既有 C-* 表述 | 本路线图立场 |
|---------------|--------------|
| 「默认下一 = park C-0e」 | **作废**；现默认下一 = **park**（P2 满 / P1-6 scoped / M3 已 `[x]`；P3 / P1-4 tests 择机；≠ 语言 GA） |
| C-0 sink `[x]` | 保留工程价值，但对泛型/闭包/协议有误报 → P0-3 修正；新 sink 须正向用例 |
| C-3 薄 floor `[x]` | floor 正确拦了部分坏 MIR，但无正向语料 → P0-1 + P1-1「语料零 floor 误报」 |
| C-9 证据链 `[x]` | 已落地；详章并入现 `03`；不回灌公开 meta |

完整勾选史：[`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)。
