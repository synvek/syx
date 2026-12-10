# SYX 项目整体状态

> **最近更新：** 2026-12-11 · **P0-1-park-settle-stdout**（启发式稳定 `*.expected` 车道 closed @`stdout_pins=47`；闸门内未钉 keep-out；P1-4 仍 `[~]`；单窗上限仍 **~90**） · **P2 满** · **默认下一 = park** · **≠ 语言 GA**。  
> **索引：** [`02`](02-improvement-roadmap.md) · [`03`](03-maintainer-harness-governance.md) · [分析](ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md)  
> **维护：** 语料/成熟度变 → 改 §3 并附 `verify_corpus.sh` 摘要。

## 1. 一句话现状

**SYX 0.4.3 已达 M1 + M2 + M3：** tutorial **33/33** · examples 闸门内 **45/45** · corpus `passed=78` / `stdout_pins=47` / `corpus_gate_ok=1`；driver `src` **14,747**；soft≤5；版本 SSOT **0.4.3**。  
综合成熟度约 **3.1/5**（以 §3 语料/硬 KPI 为据）。**不**宣称语言 GA。**P2 全勾**；**P1-4aj…by** + farm-p101 + **gate-p100-a…i** + **gui-wasm-p100** + **p99-a…b** + **p102-a…b** + **p115-p116** + **p103-p108to110** + **p106** + **p107** + **misc-tiny** + **reset-phase98** + **phase100-needles** + **phase97-hosts** + **phase94-96** + **phase90-93** + **smoke-pin-salt** + **driver-adr-needles** + **lsp-adr-needles** + **lsp-adr-product-needles** + **lsp-hover-adr-needles** + **phase124-ignore-scrub** + **lsp-p33-35-adr-phase-names** + **lsp-p33-rest-names** + **lsp-p34-rest-names** + **lsp-p35-rest-names** + **lsp-p36-rest-names** + **lsp-hint-adr-salt** + **adr-book-needles-ch26** + **adr-book-needles-ch27** + **adr-book-needles-ch10** + **adr-book-needles-ch13** + **adr-book-needles-ch04** + **adr-book-needles-ch05** + **adr-book-needles-ch32** + **adr-book-needles-ch02** + **adr-book-needles-ch22** + **adr-book-needles-ch14** + **adr-book-needles-ch29** + **adr-book-needles-ch33** + **adr-book-needles-ch31** + **adr-book-needles-appb** + **adr-book-needles-ch18** + **adr-book-needles-ch21** + **adr-book-needles-ch09** + **adr-book-needles-ch16** + **adr-book-needles-ch23** + **adr-book-needles-appa** + **adr-book-needles-ch24** + **adr-book-needles-ch28** + **adr-book-needles-ones** + **adr-book-needles-ch15** + **adr-book-needles-ch11a** + **adr-book-needles-ch11b** + **adr-book-needles-ch19a** + **adr-book-needles-ch19b** + **wasi-gc-periph-salt** + **wasi-gc-docs8-salt** + **docs7-headers-a** + **docs7-headers-b** + **docs7-body-a** + **docs7-body-b** + **docs7-status** + **docs6-headers-a** + **docs6-headers-b** + **docs6-body-a** + **docs6-body-b** + **docs6-other** + **docs9-salt** + **docs8-prose** + **docs8-env-a** + **docs8-env-b** + **docs-misc** + **ref-attr-a** + **ref-attr-b** + **ref-types** + **ref-decls** + **zh-ref-attr-a** + **zh-ref-attr-b** + **zh-ref-types** + **zh-ref-decls** + **shared-status-a** + **shared-status-b** + **shared-status-c** + **site-ref-attr-a** + **site-ref-attr-b** + **site-zh-ref-attr-a** + **site-zh-ref-attr-b** + **site-qr-a** + **site-qr-b** + **site-zh-qr** + **site-arch** + **site-macros-types** + **site-props-mem** + **site-structs-str** + **site-subext-qg** + **site-coll-ops-rte** + **site-basics-inh** + **site-init-comp** + **site-opaque-ops** + **editors-pack** + **crates-salt-a** + **crates-salt-b** + **crates-salt-c** + **crates-salt-d** + **crates-salt-e** + **crates-salt-f** + **crates-salt-g** + **llvm-salt-a** + **llvm-salt-b** + **wasi-ladder-a** + **wasi-ladder-b** + **wasi-ladder-c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle** + **host-fn-phase-hyphen-a** + **host-fn-phase-hyphen-b** + **host-fn-park-settle** + **park-hold** + **internal-id-leak-accept** + **tests-comment-salt-a** + **tests-comment-salt-b** + **contract-comment-salt** + **tests-fn-window-rename-a** + **tests-fn-window-rename-b** + **c8-file-rename** + **c8-fixture-rename** + **census-c8-rename** + **census-c0-rename-a** + **census-c0-rename-b** + **census-c0-docs-drain** + **tests-fn-window-rename-c** + **tests-fn-window-rename-d** + **tests-comment-salt-c** + **park-settle-hygiene**；driver `^fn pNNN_`=**0**；`fn p33_`/`fn p34_`/`fn p35_`/`fn p36_`=**0**；**P1-4 `[~]`**（internal-id-leak = 永久合同闸已验收；Phase- 选修 closed；测 safe 注释 C-*=0（含合同类；含 salt-c）；`c-0*` 文档=0；`fn c*`=0；余 ADR 内容针 + leak keep；books/packages host-fn Phase-=0；docs/books/site Phase-=0；salt-a…g + llvm-a/b + wasi-ladder-a/b/c + crates-thin-salt + scripts-phase-headers + driver-test-phase-hyphen + docs-phase-hyphen-a/b + books-site + park-settle + host-fn-phase-hyphen-a/b + host-fn-park-settle + park-hold + internal-id-leak-accept + tests-comment-salt-a/b + contract-comment-salt + tests-fn-window-rename-a/b + c8-file-rename + c8-fixture-rename + census-c8-rename + census-c0-rename-a/b + census-c0-docs-drain + tests-fn-window-rename-c/d + tests-comment-salt-c + park-settle-hygiene 已关；crates/scripts 裸 Phase=0；driver tests Phase-=0；docs/窗外薄残已清；单窗上限 **~90**；**不**因本窗勾满母项）；默认下一 = **park**。

对齐章程仍见 [stdlib-swift-alignment](../docs/adr/stdlib-swift-alignment.md)。C-* 收敛期详账已冻：[`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)。

## 2. 版本与冻结

| 项 | 值 |
|----|-----|
| Crate / workspace | **0.4.3**（Cargo `[workspace.package].version` = 公开 SSOT） |
| 对外 semver | **0.4.3**（P2-3：横幅/capability/CI 闸门对齐；历史 CHANGELOG 小节除外） |
| 程序轨道 | 可信度 / SA / R / U / **收敛期 C-*** 账面已退出或冻结；**可用性恢复期（P0–P3）** — **P0/M1 + P1 结构主轴 + M3 + P2 全勾 + P1-4e…ai 生产侧 + P1-6 scoped 已验收**；默认下一 = **park** |
| 架构 SSOT | [`docs/adr/current.md`](../docs/adr/current.md)（现行）；历史 stub [`architecture-decisions.md`](../docs/adr/architecture-decisions.md) → [`plan/archive/architecture-decisions-historical-ledger.md`](archive/architecture-decisions-historical-ledger.md) |
| 语言面 SSOT | [`docs/adr/language-book-ssot.md`](../docs/adr/language-book-ssot.md) + `books/language-guide` |
| 标准库机器清单 | [`packages/internal/manifest.json`](../packages/internal/manifest.json) |

**默认冻结（恢复期仍保持，除非窗明确解冻）：**

- 新开 MIR floor、park-prep、HostFn arity expand、façade batch、MethodId GA 窗口  
- 产品伞 GA unpark（Farm / SynUI / marketplace）  
- JIT Suite-1 扩面、真隐式 `CallSuper`、命名官方模块为 `Foundation`  
- 把测试数量、HostFn 数量、C-* 勾选数解释为整语言成熟度  

品牌：产品名 **SYX**；源文件 **`.sy`**；工程清单 **`syx.toml`**。

## 3. 语料与工程指标（指导成熟度）

> 口径：2026-12-06 · `target/release/syx`（workspace **0.4.3**）。更新本页时**必须**附最新 `scripts/verify_corpus.sh` 摘要。

| 指标 | 现状 | 目标（M1 / M3） |
|------|------|-------------------|
| tutorial（corpus 默认沙箱口径） | **33 / 33** | **33 / 33** |
| tutorial（默认沙箱、无 header） | 与 corpus 同口径（D10 已关） | **33 / 33** |
| corpus known-failures | **0** | **0**（skip 除外） |
| examples 入口（corpus 口径） | **45 / 45**（闸门内有 `main` 且未 skip；HTTP serve / GUI 等见 [`corpus-skip.txt`](../corpus-skip.txt)，约 22 条） | 入口全绿（skip 除外） |
| 冷启动 `hello.sy` | **~0.08 s** | 不回退 |
| wasm 行为套件 | **46 / 46** | 不破（硬 KPI） |
| differential（语料闸门） | **非本闸门**；套件级 wasm **46/46**；语料级 VM/MIR/WASM 三后端 differential → **P3-1 / M4** | 见 P3-1 |
| browser failed | **0** | 不破 |
| CI soft（job 级 `continue-on-error: true` @ ci.yml） | **5**（P1-5 `[x]`；口径见 [`ci-soft-fail-registry`](../docs/gates/ci-soft-fail-registry.md)） | ≤5（M3） |
| `syx-driver` `src` LOC | **14,747**（P1-3d；&lt;15k；无 crate `#![allow]`） | &lt;15k（M3） |
| 版本 SSOT | **0.4.3**（P2-3 `[x]`；`scripts/verify_version_ssot.sh`） | = workspace（M3） |
| `syx-mir` floor 文件 | **18**（~4.5k LOC；P1-1 `[x]`） | 维持 ≤5k；薄测守门 |
| `syx-semantic` `#[test]` | **443**（P1-2 `[x]`） | 维持 ≥300；每发出码 ≥1 正 1 负 |
| 用户诊断内部编号 | **无**（P1-4 用户可见 `[x]`；lint 钉；**P1-4e…ai** 生产侧 ≈0） | 全量注释/`phase` 盐 → 0（tests residual；P1-4 `[~]`） |

**硬 KPI（恢复期默认不破）：** wasm **46/46**；browser **0** failed；语料闸门清单**只减不增**。

**corpus 摘要（P0-1-park-settle-stdout · 承 expected-stdout-d · `CORPUS_TIMEOUT_SECS=60 SYX=./target/release/syx`）：** `known_failures=0 baseline_count=0` · `passed=78` · `failed=0` · `unexpected=0` · `stale=0` · `stdout_mismatch=0` · `stdout_pins=47` · `corpus_gate_ok=1`（tutorial **33** + examples **45**；启发式稳定金标车道 closed；闸门内未钉 keep-out）。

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

## 5. 成熟度快照（诚实下调 · 锚定 §3）

| 领域 | /5 | 判断（须引用语料/硬 KPI，不以 C-* 勾选支撑） |
|------|---:|------|
| 语法 / 诊断 | **2.8** | tutorial **33/33** 覆盖主语法面；用户可见无 `C-*`/`Phase NNN`；多诊断未落地；注释盐余量 |
| 语义 / 泛型 / 引用 | **2.8** | 语料含 `24`/`07`/`08` 等；P1-2 **443** 测；双向推断仍薄 |
| MIR / VM | **3.1** | 单一 verifier；floor **18**/~4.5k；语料零 floor 误报（闸门绿） |
| Wasm | **3.0** | 硬 KPI **46/46**；语料端到端未绑三后端 differential（→ P3-1） |
| Native LLVM | 2.9 | paid 矩阵仍在；非语料默认路径 |
| JIT | 1.5 | 非生产默认；扩面冻结 |
| stdlib / HostFn | **2.6** / 2.2 | examples **45/45** 多依赖 stdlib 入口；D10 后空 import 默认可跑 |
| package / security | **2.7** | 默认沙箱 + 用户调用点 S024；corpus 默认沙箱口径 |
| CI / docs / release | **3.2** | soft **5** · LOC **14,747** · 版本 **0.4.3** · 语料 `passed=78`；**M3 `[x]`** |
| LSP / DX | 3.5 | 编辑器面仍强；非语料闸门指标 |

**综合：约 3.1/5 — 研究型 beta；M1 + M2 + M3 已达（以 §3 语料为准）；P2 全勾；P1-4aj…by + farm-p101 + gate-p100… + misc-tiny + reset… + phase97/94-96/90-93 + smoke-pin-salt + driver-adr-needles + lsp-adr-needles + lsp-adr-product-needles + lsp-hover-adr-needles + phase124-ignore-scrub + lsp-p33-35-adr-phase-names + lsp-p33-rest-names + lsp-p34-rest-names + lsp-p35-rest-names + lsp-p36-rest-names + lsp-hint-adr-salt + adr-book-needles-ch26 + adr-book-needles-ch27 + adr-book-needles-ch10 + adr-book-needles-ch13 + adr-book-needles-ch04 + adr-book-needles-ch05 + adr-book-needles-ch32 + adr-book-needles-ch02 + adr-book-needles-ch22 + adr-book-needles-ch14 + adr-book-needles-ch29 + adr-book-needles-ch33 + adr-book-needles-ch31 + adr-book-needles-appb + adr-book-needles-ch18 + adr-book-needles-ch21 + adr-book-needles-ch09 + adr-book-needles-ch16 + adr-book-needles-ch23 + adr-book-needles-appa + adr-book-needles-ch24 + adr-book-needles-ch28 + adr-book-needles-ones + adr-book-needles-ch15 + adr-book-needles-ch11a + adr-book-needles-ch11b + adr-book-needles-ch19a + adr-book-needles-ch19b + wasi-gc-periph-salt + wasi-gc-docs8-salt + docs7-headers-a + docs7-headers-b + docs7-body-a + docs7-body-b + docs7-status + docs6-headers-a + docs6-headers-b + docs6-body-a + docs6-body-b + docs6-other + docs9-salt + docs8-prose + docs8-env-a + docs8-env-b + docs-misc + ref-attr-a + ref-attr-b + ref-types + ref-decls + zh-ref-attr-a + zh-ref-attr-b + zh-ref-types + zh-ref-decls + shared-status-a + shared-status-b + shared-status-c + site-ref-attr-a + site-ref-attr-b + site-zh-ref-attr-a + site-zh-ref-attr-b + site-qr-a + site-qr-b + site-zh-qr + site-arch + site-macros-types + site-props-mem + site-structs-str + site-subext-qg；默认下一 park；P1-4 其余 residual（collections、site 其它、books README、internal-id-leak；packages/host-fn keep + internal-id-leak）仍 `[~]`。**  
不宣称语言 GA。

## 6. 开放债（对接 `02`）

### P0 — 止血（M1）— **`[x]`**

1. **P0-0** 冻结 floor / park-prep / façade 新窗 — `[~]`（恢复期仍保持）  
2. **P0-1** 语料闸门进 CI — **`[x]`（P0a）**  
3. **P0-2** 可选值三件套 — **`[x]`（P0a）**  
4. **P0-3** 语义误报（D4/D5/D6/D8）— **`[x]`（P0b2）**  
5. **P0-4** 继承 / `is` / 沙箱 — **`[x]`（P0c）**  
6. **P0d** tutorial 余债 — **`[x]`**  
7. **P0e** examples → M1 — **`[x]`**

### P1 — 结构收敛

1. **P1-1** 单一 MIR verifier — **`[x]`（P1-1c）**  
2. **P1-2** `syx-semantic` 测 ≥ 300 — **`[x]`（443；每发出码正负成对）**  
3. **P1-4** 用户可见清编号 + lint + ICE — **`[~]`**（用户可见子 DoD `[x]`；**P1-4e…ai** 生产侧 ≈0；测名至 **misc-tiny**；**reset…phase90-93**；**smoke-pin-salt**；**driver-adr-needles**；**lsp-adr-needles**；**lsp-adr-product-needles**；**lsp-hover-adr-needles**；**phase124-ignore-scrub**；**lsp-p33-35-adr-phase-names**；**lsp-p33-rest-names**；**lsp-p34-rest-names**；**lsp-p35-rest-names**；**lsp-p36-rest-names**；**lsp-hint-adr-salt**；**adr-book-needles-ch26**；**adr-book-needles-ch27**；**adr-book-needles-ch10**；**adr-book-needles-ch13**；**adr-book-needles-ch04**；**adr-book-needles-ch05**；**adr-book-needles-ch32**；**adr-book-needles-ch02**；**adr-book-needles-ch22**；**adr-book-needles-ch14**；**adr-book-needles-ch29**；**adr-book-needles-ch33**；**adr-book-needles-ch31**；**adr-book-needles-appb**；**adr-book-needles-ch18**；**adr-book-needles-ch21**；**adr-book-needles-ch09**；**adr-book-needles-ch16**；**adr-book-needles-ch23**；**adr-book-needles-appa**；**adr-book-needles-ch24**；**adr-book-needles-ch28**；**adr-book-needles-ones**；**adr-book-needles-ch15**；**adr-book-needles-ch11a**；**adr-book-needles-ch11b**；**adr-book-needles-ch19a**；**adr-book-needles-ch19b**；**wasi-gc-periph-salt**；**wasi-gc-docs8-salt**；**docs7-headers-a**；**docs7-headers-b**；**docs7-body-a**；**docs7-body-b**；**docs7-status**；**docs6-headers-a**；**docs6-headers-b**；**docs6-body-a**；**docs6-body-b**；**docs6-other**；**docs9-salt**；**docs8-prose**；**docs8-env-a**；**docs8-env-b**；**docs-misc**；**ref-attr-a**；**ref-attr-b**；**ref-types**；**ref-decls**；**zh-ref-attr-a**；**zh-ref-attr-b**；**zh-ref-types**；**zh-ref-decls**；**shared-status-a**；**shared-status-b**；**shared-status-c**；**site-ref-attr-a**；**site-ref-attr-b**；**site-zh-ref-attr-a**；**site-zh-ref-attr-b**；**site-qr-a**；**site-qr-b**；**site-zh-qr**；**site-arch**；**site-macros-types**；**site-props-mem**；**site-structs-str**；**site-subext-qg** + **site-coll-ops-rte** + **site-basics-inh** + **site-init-comp** + **site-opaque-ops** + **editors-pack** + **crates-salt-a** + **crates-salt-b** + **crates-salt-c** + **crates-salt-d** + **crates-salt-e** + **crates-salt-f** + **crates-salt-g** + **llvm-salt-a** + **llvm-salt-b** + **wasi-ladder-a** + **wasi-ladder-b** + **wasi-ladder-c** + **crates-thin-salt** + **scripts-phase-headers** + **driver-test-phase-hyphen** + **docs-phase-hyphen-a** + **docs-phase-hyphen-b** + **books-site-phase-hyphen** + **park-settle**；driver `^fn pNNN_`=**0**；单窗上限 **~90**；余量见 `02` §7：internal-id-leak + packages/host-fn keep；选修 Phase 盐轨 closed）  
4. **P1-5** CI soft 治理 — **`[x]`**（登记册；PR job soft **5**）  
5. **P1-3** 拆 `syx-driver` — **`[x]`**（P1-3a/b/c/d；driver **14,747**）  
6. **P1-6** 整数溢出 — **`[x]` scoped**（默认 wrap / S1-07；≠ trap/`&+`/R011）

### P2 / P3（默认下一 = park）

**P2-1…P2-6 `[x]`**（P2 满）。默认下一 = **park**（P3 / P1-4 tests residual **择机**，不自动开）；M4 仍远；P1-4 生产侧注释/`phase` 盐已清；driver/pkg tests residual 仍 park（P1-4 `[~]`）。

## 7. 文档边界

| 位置 | 角色 |
|------|------|
| **`plan/01` + `plan/02` + `plan/03`** | 活：状态 + backlog + 维护者治理 |
| **`plan/ProjectAnalysisAndImprovementPlan-2026-12.zh-CN.md`** | 本轮系统分析（缺陷表 / 附录复现） |
| **`plan/archive/*-convergence-c-star-ledger.md`** | 冻：收敛期 C-* 全账 |
| **`plan/archive/02-…-sa-r-u-ledger.md`** | 冻：SA/R/U 全账 |
| **`docs/adr/`** | 架构决议 |
| **`packages/internal/manifest.json`** | 包表面机器 SSOT |
| **`.cursor/plans/`** | 当前窗施工草稿（引用 `02` 的 **P0-*** / **P1-*** / **P2-*** ID） |

新工作默认：先改 `02` 勾选 → 必要时 ADR → 再开 `.cursor/plans`。

## 8. 上期退出指针

- 收敛期 C-* 状态/路线图快照：[`archive/01-project-status-convergence-c-star-ledger.md`](archive/01-project-status-convergence-c-star-ledger.md) · [`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)  
- C-9 证据链治理原稿：[`archive/03-maintainer-harness-governance-c9.md`](archive/03-maintainer-harness-governance-c9.md)  
- SA 退出：[sa-exit](../docs/adr/sa-exit.md)  
- U/R 详账：[`archive/02-improvement-roadmap-sa-r-u-ledger.md`](archive/02-improvement-roadmap-sa-r-u-ledger.md)  
- 维护者 census：[`harness/census-docs/`](harness/census-docs/)（公开索引 [`docs/census/README.md`](../docs/census/README.md)）
