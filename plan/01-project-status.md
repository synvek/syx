# SYX 项目整体状态

> **最近更新：** 2026-12-15 · M5 / 0.4.4 P0 收口（E1/E5–E8/E11/E12 + 探针 83%）· **默认下一 = P1-1** · **≠ 语言 GA**  
> **索引：** [`02`](02-improvement-roadmap.md) · [`03`](03-maintainer-harness-governance.md) · [分析 12-14](ProjectAnalysisAndImprovementPlan-2026-12-14.zh-CN.md)  
> **维护：** 语料/一致性矩阵变 → 改 §3；成熟度**只**允许由 §3 一致性口径推导，禁止用 chore/注释清理勾选抬分。

## 1. 一句话现状

**SYX 0.4.4（M5）已把语义正确性期新 P0 主轴落地：** 公开 API 运行时沙箱、E5–E8/E11/E12 短修、金样本审计、`verify_corpus` 禁覆盖 + VM/WASM 双后端闸、书中已承诺特性探针 **30/36 ≈ 83%**。  
**仍未完成：** `SYX_MIR_STRICT` **默认开**（现为 opt-in）、E2 族方法分派根治、typed HIR。综合成熟度约 **2.7/5**。**默认下一 = P1-1**。

## 2. 版本与冻结

| 项 | 值 |
|----|-----|
| Crate / workspace | **0.4.4**（公开 SSOT） |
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

> 口径：2026-12-15 · `target/release/syx` 自报 `0.4.4`。更新本页时附 `verify_corpus.sh` / `run_feature_probes.sh` 摘要。

### 3.1 工程闸门（已绿 · 不单独抬分）

| 指标 | 现状 | 备注 |
|------|------|------|
| tutorial（corpus 默认沙箱） | **33 / 33** | 可用性恢复期成果 |
| corpus known-failures | **0** | 只减不增 |
| examples 入口（闸门内） | 以 `verify_corpus` `passed=` 为准 | 需 `--allow-*` 的文件用 `// syx-run-args:` |
| wasm 行为套件 | **46 / 46** | 套件级；语料另有 VM==WASM |
| CI soft（PR job） | **5** | 登记册见 `docs/gates/` |
| `syx-driver` `src` LOC | **~14.7k** | M3 已达 |
| `syx-mir` floor | **18 / ~4.5k** | 单一 verifier |
| 用户可见 `C-*` | **0** | `phaseNNN` 源码仍有余量（非本轨主线） |

**硬 KPI：** wasm 套件 **46/46**；browser **0** failed；known-failures **只减不增**。

**corpus 摘要（2026-12-15）：** `passed=78 failed=0 unexpected=0 stale=0 stdout_mismatch=0 backend_diverge=18 backend_unlisted=0` · `corpus_gate_ok=1`（`SYX=./target/release/syx`）。

### 3.2 语义正确性（指导成熟度）

| 指标 | 现状 | 目标（M5 / M6） |
|------|------|-----------------|
| 特性探针（书中已承诺 · 36 项） | **30 / 36 ≈ 83%** | M5 ≥ **80%** ✓；M6：错误值列 **0** |
| 静默错误值 / 运行时崩溃 | 余 E2/E3/E4/E13/E18/E19 等 | **0**（禁止静默 `nil`） |
| 合法代码被拒 / ICE | 余协议默认实现 / Optional.map / actor 等 | 优先关用户高频项 |
| 权限沙箱（公开 API） | **运行时拒绝未授权（E1 关）** | 五域公开 API 未授权拒绝 ✓ |
| VM vs WASM（语料） | 双后端闸已进 `verify_corpus`；分叉清单只减不增 | 清单趋空 |
| 金样本审计 | **47** 文件头 `audited-by: synswx`；禁 `CORPUS_UPDATE_EXPECTED` | ✓；`tutorial/17` 四 `true` |

## 4. 阻断级已知缺陷（E1–E12 优先）

| ID | 现象 | 状态 |
|----|------|------|
| **E1** | 权限沙箱：公开 API 未授权仍成功 | **关**（运行时 S024） |
| **E2** | 推断接收者上方法调用 → 静默 `nil` | **开** → P0-2 默认 STRICT / P1-2 |
| **E3** | 协议数组方法分派错误 | **开**（与 E2 同源） |
| **E4** | `a?.f()` 可选链方法 → `nil` | **开** |
| **E5** | `try?` 不捕获 | **关** |
| **E6** | `async main` 中 `await` 结果丢失 | **关** |
| **E7** | `sorted(by:)` → `<closure>` / 序反 | **关** |
| **E8** | `Result.isOk`/`isErr` 返回负载 | **关** |
| **E9** | 枚举 `rawValue` → `nil` | **关**（读 `tag`） |
| **E10** | VM 与 WASM 输出分叉 | **部分** → 分叉清单 + 闸门 |
| **E11** | 同函数两个 `for i` → `S001` | **关** |
| **E12** | 结构体计算属性计入 memberwise 构造 | **关** |

E13–E20 与语法缺口见 [`02`](02-improvement-roadmap.md)。

## 5. 成熟度快照

| 领域 | /5 | 判断 |
|------|---:|------|
| 语法 / 诊断 | **2.6** | tutorial 覆盖主面；多诊断未落地 |
| 语义 / 泛型 / 引用 | **2.5** | 探针 83%；E2 族仍靠 infer |
| MIR / VM | **2.6** | STRICT opt-in；Result/try?/sorted 已修 |
| Wasm | **2.5** | 套件 46/46；语料双后端闸已挂 |
| Native LLVM | 2.9 | 非默认路径 |
| JIT | 1.5 | 冻结 |
| stdlib / HostFn | **2.4** | 沙箱运行时生效；popLast/min |
| package / security | **2.5** | E1 关 |
| CI / docs / release | **3.1** | 0.4.4 叙事 + 金样本审计 |
| LSP / DX | 3.5 | 非本轨主指标 |

**综合：约 2.7/5 — 研究型 beta；M5 P0 主轴已收，STRICT 默认与 typed HIR 仍属下一里程碑。** 不宣称语言 GA。

## 6. 开放债（对接 `02`）

### 新 P0 — 正确性与安全（→ M5 / 0.4.4）— **基本收口**

1. **P0-1** 沙箱在公开 API 生效（E1）— `[x]`  
2. **P0-2** 禁止静默 `nil`（`SYX_MIR_STRICT`）— `[~]` opt-in；**默认开**待 MIR090 清零  
3. **P0-3** E5–E8 / E11 / E12 短修 — `[x]`  
4. **P0-4** 金样本人工审计 — `[x]`  
5. **P0-5** 语料闸门 VM==WASM（E10）— `[x]` 闸门+清单；分叉继续收缩  

### 新 P1 — 验收口径与架构（→ M6 / 0.5.0）— **默认下一**

1. **P1-1** `tests/conformance/` + 特性矩阵 — `[ ]` ← **默认下一**  
2. **P1-2** typed HIR / 类型表进 MIR — `[ ]`  
3. **P1-3** 其余 ICE / 误报（E13–E20）— `[ ]`  
4. **P1-4** 停止低价值清理 chore — `[ ]`  
5. **P1-5** 状态叙事只认一致性矩阵 — `[~]`（本页规则已生效）

## 7. 相关入口

- 路线图：[`02-improvement-roadmap.md`](02-improvement-roadmap.md)  
- 治理：[`03-maintainer-harness-governance.md`](03-maintainer-harness-governance.md)  
- 探针：`tests/feature_probes/` · `scripts/run_feature_probes.sh`  
- 语料：`scripts/verify_corpus.sh` · `corpus-backend-divergences.txt` · `corpus-expected-audit.txt`
