# SYX 项目整体状态

<!-- corpus-passed-count: 78 (scripts/sync_corpus_passed_count.sh) -->
> **最近更新：** 2026-12-16 · **M9** `[x]` · 默认下一 P1-2 加深  
> **索引：** [`02`](02-improvement-roadmap.md) · [`03`](03-maintainer-harness-governance.md) · [分析 12-14](ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md)  
> **维护：** 语料/一致性矩阵变 → 改 §3；成熟度**只**允许由 §3 一致性口径推导，禁止用 chore/注释清理勾选抬分。语料 `passed=` SSOT：`corpus-passed.count`（`scripts/sync_corpus_passed_count.sh`）。

## 1. 一句话现状

**SYX 0.5.0（M9 `[x]`）：** conformance **41/41**；P1-3 E15–E17/E20 关；P2-5 语料计数脚本化；Native AOT permission bake；`infer_*`=**3**；divergences **0**；book-doctest **344/344**；corpus `passed=`=**78**（脚本 SSOT）。  
综合约 **3.4/5**。**默认下一** = **P1-2 加深**（形状 `infer_*` 回退；不得 park，直至 P1 主轴无 `[~]`）。

## 2. 版本与冻结

| 项 | 值 |
|----|-----|
| Crate / workspace | **0.5.0**（公开 SSOT） |
| 程序轨道 | **语义正确性期（新 P0–P3）** — 对接分析 E1–E20 / M5–M7 |
| 架构 SSOT | [`docs/adr/current.md`](../docs/adr/current.md) |
| 语言面 SSOT | [`docs/adr/language-book-ssot.md`](../docs/adr/language-book-ssot.md) + `books/language-guide` |
| 标准库机器清单 | [`packages/internal/manifest.json`](../packages/internal/manifest.json) |

**默认冻结（除非窗明确解冻）：**

- 新开 MIR floor、park-prep、HostFn arity expand、façade batch、MethodId GA  
- 产品伞 GA unpark（Farm / SynUI / marketplace）  
- JIT Suite-1 扩面、真隐式 `CallSuper`、命名官方模块为 `Foundation`  
- 按 crate 逐个开「中和 Phase / 注释盐」chore  
- 把语料通过数、floor 行数、注释清理勾选解释为整语言成熟度  

品牌：产品名 **SYX**；源文件 **`.sy`**；工程清单 **`syx.toml`**。

## 3. 指标（双口径）

> 口径：2026-12-15 · workspace **0.5.0**（Cargo SSOT）。book 用 `target/release/syx` 的 check 路径（与版本串无关）：**344/344**，`parse_fail_approx=0`。

### 3.1 工程闸门（已绿 · 不单独抬分）

| 指标 | 现状 | 备注 |
|------|------|------|
| tutorial（corpus 默认沙箱） | **33 / 33** | 可用性恢复期成果 |
| corpus known-failures | **0** | 只减不增 |
| examples 入口（闸门内） | `passed=`=**78**（`corpus-passed.count` / `sync_corpus_passed_count.sh`） | 需 `--allow-*` 的文件用 `// syx-run-args:` |
| wasm 行为套件 | **46 / 46** | 套件级；语料另有 VM==WASM |
| CI soft（PR job） | **5** | 登记册见 `docs/gates/` |
| `syx-driver` `src` LOC | **~14.7k** | M3 已达 |
| `syx-mir` floor | **18 / ~4.5k** | 单一 verifier |
| 用户可见 `C-*` | **0** | `phaseNNN` 源码仍有余量（非本轨主线） |

**硬 KPI：** wasm 套件 **46/46**；browser **0** failed；known-failures **只减不增**。

**corpus 摘要（2026-12-15）：** known-failures=0；backend_diverge=**0**（unlisted=0；6→0）。wasm 套件 **46/46**。conformance **41/41** wrong-value=0（Deferred 五项均 promised）。`tutorial/19-macros.sy` 金标已改为 `hi-from-di` / `Alice` / `none`（与 VM、WASM 一致）。`corpus_gate` 见 §3.2。

### 3.2 语义正确性（指导成熟度）

| 指标 | 现状 | 目标（M5 / M6） |
|------|------|-----------------|
| 特性探针 / conformance（书中已承诺 · 41 项） | **41 / 41 = 100%** · wrong-value=**0** | 脚本：`scripts/run_conformance.sh` → `tests/conformance/out/matrix.md` |
| 静默错误值 / 运行时崩溃 | STRICT 默认开；矩阵 wrong-value=**0** | **0** ✓ |
| 合法代码被拒 / ICE | E13/E19 关；async actor `await` 打印 **1** | 继续收高频项 |
| MIR `pub(crate) fn infer_*` | **3** | ≤3；`rg -n '^pub(\(crate\))? fn infer_' crates/syx-mir` |
| 权限沙箱（公开 API） | **运行时拒绝未授权（E1 关）** | 五域公开 API 未授权拒绝 ✓ |
| VM vs WASM（语料） | 分叉清单 **0**（≤9 已达） | 清单趋空 |
| 金样本审计 | **47** 文件头 `audited-by: synswx`；禁 `CORPUS_UPDATE_EXPECTED` | ✓；`tutorial/17` 四 `true` |
| book-doctest（language-guide check） | **344 / 344 = 100%** · `parse_fail_approx=0` | PR 闸 ≥ **95%**（M7 已达） |
| 语料闸门 `corpus_gate` | divergences **0**；tutorial/19 金标与 VM/WASM 对齐 | `scripts/verify_corpus.sh` → `corpus_gate_ok` |
| `syx check` 多诊断 | 同一源 ≥2 条独立诊断（parse collecting + 语义累积） | 负例 3；build/run 仍首错 |

## 4. 阻断级已知缺陷（E1–E12 优先）

| ID | 现象 | 状态 |
|----|------|------|
| **E1** | 权限沙箱：公开 API 未授权仍成功 | **关**（运行时 S024） |
| **E2** | 推断接收者上方法调用 → 静默 `nil` | **关**（矩阵错值 0；类型表+Index） |
| **E3** | 协议数组方法分派错误 | **关**（struct 见证安装） |
| **E4** | `a?.f()` 可选链方法 → `nil` | **关**（OptionalChain Call） |
| **E5** | `try?` 不捕获 | **关** |
| **E6** | `async main` 中 `await` 结果丢失 | **关** |
| **E7** | `sorted(by:)` → `<closure>` / 序反 | **关** |
| **E8** | `Result.isOk`/`isErr` 返回负载 | **关** |
| **E9** | 枚举 `rawValue` → `nil` | **关**（读 `tag`） |
| **E10** | VM 与 WASM 输出分叉 | **部分**（清单 **0**；≤9 已达） |
| **E11** | 同函数两个 `for i` → `S001` | **关** |
| **E12** | 结构体计算属性计入 memberwise 构造 | **关** |

E13–E20 与语法缺口见 [`02`](02-improvement-roadmap.md)。

## 5. 成熟度快照

| 领域 | /5 | 判断 |
|------|---:|------|
| 语法 / 诊断 | **3.3** | 多诊断 + P2-5 计数 SSOT |
| 语义 / 泛型 / 引用 | **3.1** | 矩阵 100%；E15–E17/E20 关；typed 分派切片 |
| MIR / VM | **3.0** | STRICT 默认开；`infer_*`=**3** |
| Wasm | **2.6** | 套件 46/46；divergences 0 |
| Native LLVM | **3.0** | AOT permission bake（build 标志固化） |
| JIT | 1.5 | 冻结 |
| stdlib / HostFn | **2.4** | 沙箱运行时生效；popLast/min |
| package / security | **2.5** | E1 关 |
| CI / docs / release | **3.3** | 0.5.0 叙事 + book 闸 ≥95% |
| LSP / DX | 3.5 | 非本轨主指标 |

**综合：约 3.4/5 — 研究型 beta；M9 / 0.5.0 叙事已收。** 不宣称语言 GA。

## 6. 开放债（对接 `02`）

### 新 P0 — 正确性与安全（→ M5 / 0.4.4）— **收口**

1. **P0-1** 沙箱在公开 API 生效（E1）— `[x]`  
2. **P0-2** 禁止静默 `nil`（`SYX_MIR_STRICT`）— `[x]` 默认开；`corpus-mir090-triggers.txt` 空；`=0` 逃生  
3. **P0-3** E5–E8 / E11 / E12 短修 — `[x]`  
4. **P0-4** 金样本人工审计 — `[x]`  
5. **P0-5** 语料闸门 VM==WASM（E10）— `[x]` 闸门+清单；分叉 **0**（≤9 已达）  

### 新 P1 — 验收口径与架构（→ M6 / 0.5.0）— **收口**

1. **P1-1** `tests/conformance/` + 特性矩阵 — `[x]` 36/36；wrong-value=0；CI required  
2. **P1-2** typed HIR / 类型表进 MIR — `[~]` `(start,end)` 表 + 分派切片；`infer_*`=**3**（形状推断留在字面量/局部与表未命中）  
3. **P1-3** 其余 ICE / 误报（E13–E20）— `[x]` E15 `static let` / E16 `!= nil` / E17 多语句闭包 / E20 集合默认值；E13/E18/E19 已关  
4. **P1-4** 停止低价值清理 chore — `[x]`（本轨未开 Phase 盐）  
5. **P1-5** 状态叙事只认一致性矩阵 — `[x]`；book-doctest PR ≥95%（实测 100%）  
6. **侧修** Native AOT permission bake — build 时 `--allow-*` / `--no-permission-sandbox` 固化进 exe（env 仅 OR-widen）

## 7. 相关入口

- 路线图：[`02-improvement-roadmap.md`](02-improvement-roadmap.md)  
- 治理：[`03-maintainer-harness-governance.md`](03-maintainer-harness-governance.md)  
- 一致性：`tests/conformance/` · `scripts/run_conformance.sh`  
- 语料：`scripts/verify_corpus.sh` · `corpus-backend-divergences.txt` · `corpus-mir090-triggers.txt` · `corpus-expected-audit.txt`
