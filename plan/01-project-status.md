# SYX 项目整体状态

> **维护：** 对外能力叙事、阶段退出或成熟度变更时更新。  
> **活 backlog：** [`02-improvement-roadmap.md`](02-improvement-roadmap.md)（**收敛期 · C-***）  
> **外部审计输入：** [`syx-status-final-report.md`](syx-status-final-report.md)（2026-11 · 只读调查）  
> **上期冻结：**  
> - 可信度 0→4 / Stage ledger → [`archive/`](archive/)  
> - SA / R / U 详账 → [`archive/02-improvement-roadmap-sa-r-u-ledger.md`](archive/02-improvement-roadmap-sa-r-u-ledger.md)  
> - 本文件收敛前快照 → [`archive/01-project-status-pre-convergence.md`](archive/01-project-status-pre-convergence.md)  
> **最近更新：** 2026-12-05 · **C-0e-10 `[x]`**（assign float-Group Double→整型 S004）+ **C-0e-9**…C-0e-8…C-0e-7…C-0e-6…C-0e-5…C-0e-4…C-0e-3…C-0z…C-7d…C-8g…C-1e…C-2e…C-4f…C-0e-2…C-0v8g…C-5i…C-3fz…C-3fy…C-0v8f…C-3fx/C-0e-0/C-0v4 `[x]`；**C-0e 仍 `[-]`**；C-0v/C-0a+ `[x]`；C-9g2 `[x]`；**C-1/C-2 仍 `[x]`**；**C-3 仍 `[~]`**；**C-5 仍 `[~]`**；**C-7/C-8 仍 `[~]`**；**C-6/C-4 `[x]`**；产品下一 = **仍 park C-0e**（执行窗 C-0e-10 已关；≠ unpark；成熟度 ~**2.6/5**；语义维 **2.2**；不宣称 C-3/C-0e/C-5/C-7/C-8 `[x]`）。

## 1. 一句话现状

**SYX 0.4.0 是可运行窄切片、具备较大工程资产的研究型 beta，尚未达到生产级语言/编译器稳定性。**  
VM / MIR / Wasm / browser 与 LSP 有可重复正向证据；字段默认、继承 pad、extension `self.init` 等语言表面经 U-33…U-40 已闸。当前最大阻断不在「再加语法」，而在：**静态语义不 sound**、**ManagedHeap 默认路径不安全**、**Native/CI 支持边界不一致**。

对齐章程仍见 [stdlib-swift-alignment](../docs/adr/stdlib-swift-alignment.md)；SA 退出见 [sa-exit](../docs/adr/sa-exit.md)。外部详证见 [`syx-status-final-report.md`](syx-status-final-report.md)。

## 2. 版本与冻结

| 项 | 值 |
|----|-----|
| Crate / workspace | **0.4.0**（Cargo `[workspace.package].version` = 公开 SSOT · C-6 `[x]`） |
| 对外 semver | **0.4.0** |
| 程序轨道 | 可信度 0→4 / SA / R-0…R-49 / U-0…U-40 **已退出（账面）**；现开 **收敛期（C-*)** |
| 架构 SSOT | [`docs/adr/architecture-decisions.md`](../docs/adr/architecture-decisions.md) · [`docs/adr/current.md`](../docs/adr/current.md) |
| 语言面 SSOT | [`docs/adr/language-book-ssot.md`](../docs/adr/language-book-ssot.md) + `books/language-guide` |
| 标准库机器清单 | [`packages/internal/manifest.json`](../packages/internal/manifest.json)（优先于历史 MD） |

**默认冻结（直至显式 ADR 解锁）：**

- 产品伞 GA unpark（Farm / SynUI / marketplace scaffold）
- HostFn+1 作为 KPI；新增宏能力扩张
- 命名任何官方模块为 `Foundation`
- 把 JIT Suite-1 / simd Object wipe / 真隐式 `CallSuper` 当默认下一刀
- 把测试数量、HostFn 数量、文档章节数解释为整语言成熟度

品牌：产品名 **SYX**；源文件 **`.sy`**；工程清单 **`syx.toml`**。

## 3. 完成度（账面）

| 轨道 | 状态 | 说明 |
|------|------|------|
| Truth / Wave / Stage 0–4 | `[x]` 退出 | 详账见 `plan/archive/` |
| **SA-0…SA-6** | `[x]` 退出 | Swift 对齐章程期 |
| **R-0…R-49** | `[x]` 收口 | Object 切片 / wasm 46/46 / browser / 诊断 / docs ADR；**无 R-50** |
| **U-0…U-40** | `[x]` 收口 | FilePath / credibility MD / parser 双接受 / 循环控制 / S060 / 字段默认链 / extension lit |
| **收敛期 C-*** | **开账** | C-0（含 **C-0v4** / **C-0v5** / **C-0v6** / **C-0v6a** / **C-0v6b** / **C-0v6c** / **C-0v6d** / **C-0v6e** / **C-0v6f** / **C-0v6g** / **C-0v6h** / **C-0v6i** / **C-0v6j** / **C-0v6k** / **C-0v6l** / **C-0v6m** / **C-0v6n** / **C-0v6o** / **C-0v6p** / **C-0v6q** / **C-0v6r** / **C-0v6s** / **C-0v6t** / **C-0v6u** / **C-0v6v** / **C-0v6w** / **C-0v6x** / **C-0v6y** / **C-0v6z** / **C-0v7a** / **C-0v7b** / **C-0v7c** / **C-0v7d** / **C-0v7e** / **C-0v7f** / **C-0v7g** / **C-0v7h** / **C-0v7i** / **C-0v7j** / **C-0v7k** / **C-0v7l** / **C-0v7m** / **C-0v7n** / **C-0v7o** / **C-0v7p** / **C-0v7q** / **C-0v7r** / **C-0v7s** / **C-0v7t** / **C-0v7u** / **C-0v7v** / **C-0v7w** / **C-0v7x** / **C-0v7y** / **C-0v7z** / **C-0v8a** / **C-0v8b** / **C-0v8c** / **C-0v8d** / **C-0v8e** / **C-0v8f** / **C-0v8g** / **C-0e-0** / **C-0e-1** / **C-0e-2** / **C-0e-3** / **C-0e-4** / **C-0e-5** / **C-0e-6** / **C-0e-7** / **C-0e-8** / **C-0e-9** / **C-0z** / **C-0w**）/ C-1 / C-2 / **C-4** / **C-6** / **C-9** `[x]`；**C-0e 仍 `[-]`**；C-3 `[~]`（C-3a…**ca**+**C-3cc**…**C-3fz** 薄 floor `[x]`；专用 floor 主 op 已全进 suite1；HostFn 固定 arity pilot **623**/632 **关账**；**C-3fw** dual park-prep + **C-3fx** DefId park-prep `[x]`；厚余片 + C-3cb park；**不**宣称 C-3 `[x]`）；C-5 `[~]`（C-5a…**h** `[x]`；**C-5i** 厚余片四桶 park-prep `[x]`；真全量 syscall / OS sandbox / WASI / cgroup·heap GA park）；C-7 `[~]`；C-8 `[~]`（C-8a…f `[x]`）；活轴见 `02`；矩阵 SSOT [`docs/gates/backend-ci-matrix.md`](../docs/gates/backend-ci-matrix.md) |

```mermaid
flowchart LR
  closed["SA_R_U ledger closed"] --> audit["external status report"]
  audit --> c0["C-0 type soundness"]
  c0 --> c1["C-1 ManagedHeap"]
  c1 --> c2["C-2 backend matrix"]
  c2 --> later["C-3 plus P1"]
```

**硬 KPI（U-40 census 地板，收敛期默认不破）：** wasm **46/46**；browser **0** failed；Object **≤180/10**；simd residual **≥159**；`sy,output` **12/12**。

## 4. 成熟度快照（指导 · 对齐外部报告）

| 领域 | /5 | 判断 |
|------|---:|------|
| 语法 / 诊断 | 3.0 | 表面广；parser 与书仍有分叉 |
| 语义 / 泛型 / 引用 | **2.2** | C-0a+/C-0v/C-0v4 已关 `Unknown`、全局 found-`Object`、Dictionary←Object carve-out；C-0e-0 S008=actor + **C-0e-1** + **C-0e-2** narrowing 四桶 park-prep + **C-0e-3**…**C-0e-10** literal/`Group`/float/Unary/MIR-infer/assign-float floors；余 **C-0e** narrowing GA park |
| MIR / VM | 3.0 | 窄切片可用；缺 verifier / 稳定 identity |
| Wasm | 3.5 | 46/46 + AOT ratio 1.0；host-assisted ≠ portable sandbox |
| Native LLVM | 2.9 | CI paid hello+path+tcp+sql+http(+types/server/stream/timeout)+pool/row+file×3+tls.client（C-2b-2…13）；16 行产品 `native=real` |
| JIT | 1.5 | Suite-1 pilot；非生产默认 |
| stdlib / HostFn | 3.0 / 2.0 | 表面大；稳定 ABI 与 HostFn 膨胀风险 |
| package / security | 2.9 | 归档/签名好；C-4 默认可复现；C-5a 假 sandbox 承诺已降级（真隔离仍缺） |
| CI / docs / release | 2.9 | C-6 `[x]`；C-9 `[x]`（含 **g2**：公开 `docs/census` 仅 stub；3600/1700）；C-7 仍 `[~]` |
| LSP / DX | 3.5+ | 1788 lib tests；编辑器面强 |

**综合：约 2.6/5 — 研究型 beta / 受控实验工具链，≠ 生产级 Swift-like 语言。**（语义维已试探 2.2；综合分仍谨慎；**C-0e** 仍 park；厚 C-3 仍 park。）

## 5. 开放债（对接 `02` 收敛期）

### P0 — 正确性与安全边界（默认下一）

1. **类型 soundness**：C-0a…u + **C-0a+** + **C-0v/C-0v4/C-0v5/C-0v6/C-0v6a/C-0v6b/C-0v6c/C-0v6d/C-0v6e/C-0v6f/C-0v6g/C-0v6h/C-0v6i/C-0v6j/C-0v6k/C-0v6l/C-0v6m/C-0v6n/C-0v6o/C-0v6p/C-0v6q/C-0v6r/C-0v6s/C-0v6t/C-0v6u/C-0v6v/C-0v6w/C-0v6x/C-0v6y/C-0v6z/C-0v7a/C-0v7b/C-0v7c/C-0v7d/C-0v7e/C-0v7f/C-0v7g/C-0v7h/C-0v7i/C-0v7j/C-0v7k/C-0v7l/C-0v7m/C-0v7n/C-0v7o/C-0v7p/C-0v7q/C-0v7r/C-0v7s/C-0v7t/C-0v7u/C-0v7v/C-0v7w/C-0v7x/C-0v7y/C-0v7z/C-0v8a/C-0v8b/C-0v8c/C-0v8d/C-0v8e/C-0v8f/C-0v8g** + **C-0e-2** + **C-0e-3** + **C-0e-4** + **C-0e-5** + **C-0e-6** + **C-0e-7** + **C-0e-8** + **C-0e-9** + **C-0e-10** + **C-0z** + **C-0w**（C-0e-10：assign float-Group Double→整型 S004；census [`c-0e-10-assign-float-group-literal-static-boundary-census`](harness/census-docs/c-0e-10-assign-float-group-literal-static-boundary-census.md)；C-0e-9：MIR Group/Unary infer → NumericCast；census [`c-0e-9-mir-group-unary-infer-census`](harness/census-docs/c-0e-9-mir-group-unary-infer-census.md)；C-0e-8：assign Unary Neg 字面量 S011/S004；census [`c-0e-8-assign-unary-literal-static-boundary-census`](harness/census-docs/c-0e-8-assign-unary-literal-static-boundary-census.md)；C-0e-7：Cast Unary Neg 字面量 S011/S004；census [`c-0e-7-cast-unary-literal-static-boundary-census`](harness/census-docs/c-0e-7-cast-unary-literal-static-boundary-census.md)；C-0e-6：assign/let Group 字面量 S011/S004；census [`c-0e-6-assign-group-literal-static-boundary-census`](harness/census-docs/c-0e-6-assign-group-literal-static-boundary-census.md)；C-0e-5：强制 `as` 浮点字面量→整型 S004；census [`c-0e-5-float-as-literal-static-boundary-census`](harness/census-docs/c-0e-5-float-as-literal-static-boundary-census.md)；C-0e-4：paren/`Group` 强制 `as` S011/S004；census [`c-0e-4-paren-as-literal-static-boundary-census`](harness/census-docs/c-0e-4-paren-as-literal-static-boundary-census.md)；C-0e-3：强制 `as` 整数字面量 S011/S004；census [`c-0e-3-integer-as-literal-static-boundary-census`](harness/census-docs/c-0e-3-integer-as-literal-static-boundary-census.md)；C-0e-2：integer narrowing 厚余片四桶 park-prep；census [`c-0e-2-integer-narrowing-thick-residual-park-prep-census`](harness/census-docs/c-0e-2-integer-narrowing-thick-residual-park-prep-census.md)；C-0v8g：MethodId unlock#3 fail-closed park-prep；census [`c-0v8g-methodid-unlock3-fail-closed-park-prep-census`](harness/census-docs/c-0v8g-methodid-unlock3-fail-closed-park-prep-census.md)；C-0v8f：MethodId dual-track unlock#1 park-prep + intentional residual ledger；census [`c-0v8f-methodid-dual-track-unlock1-park-prep-census`](harness/census-docs/c-0v8f-methodid-dual-track-unlock1-park-prep-census.md)；C-0v8e：MethodId unlock-bar residual inventory；census [`c-0v8e-methodid-unlock-bar-residual-census`](harness/census-docs/c-0v8e-methodid-unlock-bar-residual-census.md)；C-0v8d：codable L14 + residual honesty ledger；census [`c-0v8d-codable-l14-residual-ledger-census`](harness/census-docs/c-0v8d-codable-l14-residual-ledger-census.md)；C-0v8c：testing/file/deque/net façade batch；census [`c-0v8c-testing-file-deque-net-facade-census`](harness/census-docs/c-0v8c-testing-file-deque-net-facade-census.md)；C-0v8b：synui controls/signals façade batch；census [`c-0v8b-synui-controls-signals-facade-census`](harness/census-docs/c-0v8b-synui-controls-signals-facade-census.md)；C-0v8a：channel/fmt Sendable façade batch；census [`c-0v8a-channel-fmt-sendable-facade-census`](harness/census-docs/c-0v8a-channel-fmt-sendable-facade-census.md)；C-0v7z：metrics/log/crypto/encoding/orm_save façade batch；census [`c-0v7z-metrics-log-encode-orm-facade-census`](harness/census-docs/c-0v7z-metrics-log-encode-orm-facade-census.md)；C-0v7y：task/await/TaskGroup façade batch；census [`c-0v7y-task-await-group-facade-census`](harness/census-docs/c-0v7y-task-await-group-facade-census.md)；C-0v7x：sql query/txn/row + orm façade batch；census [`c-0v7x-sql-query-txn-row-orm-facade-census`](harness/census-docs/c-0v7x-sql-query-txn-row-orm-facade-census.md)；C-0v7w：sql handle/pool/bind façade batch；census [`c-0v7w-sql-handle-pool-bind-facade-census`](harness/census-docs/c-0v7w-sql-handle-pool-bind-facade-census.md)；C-0v7v：result/env/sync façade batch；census [`c-0v7v-result-env-sync-facade-census`](harness/census-docs/c-0v7v-result-env-sync-facade-census.md)；C-0v7u：f32_* residual batch；census [`c-0v7u-f32-residual-batch-facade-census`](harness/census-docs/c-0v7u-f32-residual-batch-facade-census.md)；C-0v7t：f32_isfinite façade；census [`c-0v7t-f32-isfinite-facade-census`](harness/census-docs/c-0v7t-f32-isfinite-facade-census.md)；C-0v7s：f32_hypot façade；census [`c-0v7s-f32-hypot-facade-census`](harness/census-docs/c-0v7s-f32-hypot-facade-census.md)；C-0v7r：f32_fmod façade；census [`c-0v7r-f32-fmod-facade-census`](harness/census-docs/c-0v7r-f32-fmod-facade-census.md)；C-0v7q：f32_floor façade；census [`c-0v7q-f32-floor-facade-census`](harness/census-docs/c-0v7q-f32-floor-facade-census.md)；C-0v7p：f32_expm1 façade；census [`c-0v7p-f32-expm1-facade-census`](harness/census-docs/c-0v7p-f32-expm1-facade-census.md)；C-0v7o：f32_exp2 façade；census [`c-0v7o-f32-exp2-facade-census`](harness/census-docs/c-0v7o-f32-exp2-facade-census.md)；C-0v7n：f32_exp façade；census [`c-0v7n-f32-exp-facade-census`](harness/census-docs/c-0v7n-f32-exp-facade-census.md)；C-0v7m：f32_erfc façade；census [`c-0v7m-f32-erfc-facade-census`](harness/census-docs/c-0v7m-f32-erfc-facade-census.md)；C-0v7l f32_erf；C-0v7k f32_cosh；C-0v7j f32_cos；C-0v7i f32_copysign；C-0v7h f32_ceil；C-0v7g f32_cbrt；C-0v7f f32_atanh；C-0v7e f32_atan2；C-0v7d f32_atan；C-0v7c f32_asinh；C-0v7b f32_asin；C-0v7a f32_acosh；C-0v6z f32_acos；C-0v6y f32_abs；C-0v6x i128_abs；C-0v6w int_min；C-0v6v int_max；C-0v6u leading_zeros128；C-0v6t int_abs；C-0v6s character_is_single_scalar；C-0v6r bigint_cmp；C-0v6q bigint_mul；C-0v6p bigint_sub；C-0v6o bigint_add；C-0v6n bigint_from_string；C-0v6m channel_select_timeout；C-0v6l channel_select_default；C-0v6k channel_select + S040 carve-out；C-0v6j bytes_slice；C-0v6i bytes_concat；C-0v6h Sendable 赋值；C-0v6g regex_find_all；C-0v6f array_zip；C-0v6e sortBy；C-0v6d flatMap；C-0v6c chunked；C-0v6b dns；C-0v6a str_*；C-0v6 MethodId park-prep；C-0v5 wasm 46/46；C-0w extension sink → S004）；**C-0e-0** S008=actor + **C-0e-1** narrowing park-prep；**C-0e** 真 narrowing unpark 仍 **明示 park**；host/stdlib MethodId 方法 GA 仍 park（C-0v6/C-0v8e/C-0v8f 策略明示；unlock#1 dual-track park-prep 已落；unlock#3 仍缺）
2. **ManagedHeap**：C-1 轴已退出（默认降级 · weak identity · immutable 拒写 · churn 叙事清扫 + **C-1e** 厚余片四桶 park-prep）；算法厚修仍 park（C-1a+；≠ GA）  

3. **Backend 支持矩阵**：C-2 `[x]`（SSOT + 16× paid `native=real` + JIT label + `ci.job.*` surface 对齐 + **C-2e** 余债四桶 park-prep）；余债仍 park（`net.tls.server` paid · macOS full-native · honesty · R-50）
4. **MIR 输入**：C-3a…C-3z + **C-3aa**…**C-3bx** + **C-3by**…**C-3bz** + **C-3ca** + **C-3cc**…**C-3fz**（HostFn 固定 arity expand1…38 + closeout + dual park-prep + DefId park-prep + **C-3fy** MIR 厚余片四桶 park-prep + **C-3fz** pilot 诚实 **622**/632·deferred **10**；复用 MIR081/MIR010/MIR082）done；全量 MirOp / Call(ModuleId) IR / 全量 HostFn arity（dual GA）/ trim remap / global 名表·remap / locals 类型·φ / CallIndirect 完整 arity / JumpIfNil 路径敏感高度 / CallSuper init self 路径 / CallClosure 完整 arity / 跨块 φ / 完整 DefId GA / 完整 exception / C-3cb emit 仍 park

### P1 — 架构 / 包 / 隔离 / SSOT（默认下一 **跨轴**）

- MIR 唯一可验证后端输入（C-3 `[~]`：C-3a…**ca**+**C-3cc**…**C-3fz** done；名表+索引+(n+1,1)+闭包捕获+Build 薄轨齐；HostFn 固定 arity pilot **622**/632（**C-3fz** 诚实；deferred **10** 含 `RandomNextInt64`）；**C-3fw** dual + **C-3fx** DefId + **C-3fy** 厚余片策略 park-prep；厚 MirOp / dual·变长 HostFn GA / 完整 DefId GA / stdlib owner populate / 四桶厚 GA 仍 park — **默认下一：仍 park C-0e**；C-0v7u 已关 `f32_*` 簇；C-0v5 已恢复 wasm 46/46）
- lock/git/path 默认可复现（**C-4 `[x]`**：C-4a…C-4e + **C-4f** 厚余片四桶 park-prep）；manifest↔lock 全量对账 / 删 infra GA 仍 park
- 宏/embed 隔离诚实（C-5 `[~]`：C-5a…**h** done；**C-5i** 厚余片四桶 park-prep done；permission default-on 已落地；真全量 syscall / OS sandbox / WASI / cgroup·heap GA / C-5 `[x]` 仍 park）
- 单一 capability/version SSOT（**C-6 `[x]`**：C-6a 对齐 + C-6b gen-from-Cargo）

### P2 / P3 — 反馈质量与维护成本

- 测试矩阵 / fuzz 信号（C-7 `[~]`：C-7a…C-7c done；**C-7d** 厚余片四桶 park-prep done；C-7c+ 厚 GA 仍 park）  

- 文档/formatter 诚实（C-8 `[~]`：C-8a…f done；**C-8g** 厚余片四桶 park-prep done；CST lossless / CallSuper / 去 parser legacy / postfix 仍 park）  

- **维护者证据链（C-9 `[x]` + g2）**：meta/census → `plan/harness/`；公开 `docs/census` 仅 stub；lang 钉 `tests/lang/fixtures/`  
- 巨型模块拆分；实验 scaffold 移出 stable（C-7c+ park）

**仍 park（非默认下一）：** CST postfix 深刀、codegen Break、JIT Suite-1 扩面、simd Object wipe、SyxHost、真隐式 `CallSuper`、HostFn+1、产品伞 unpark。

## 6. 文档边界

| 位置 | 角色 |
|------|------|
| **`plan/01` + `plan/02`** | 活：状态 + **C-*** backlog |
| **`plan/syx-status-final-report.md`** | 外部只读审计（输入，不替代 `02` 勾选） |
| **`plan/archive/02-…-sa-r-u-ledger.md`** | 冻：SA/R/U 全账 |
| **`docs/adr/`** | 架构决议 |
| **`packages/internal/manifest.json`** | 包表面机器 SSOT |
| **`.cursor/plans/`** | 当前窗施工草稿 |

新工作默认：先改 `02` 勾选 → 必要时 ADR → 再开 `.cursor/plans` 窗口（**C-*** 编号）。

## 7. 上期退出指针

- SA 退出：[sa-exit](../docs/adr/sa-exit.md)  
- Stage-2/3/4 退出：`docs/adr/stage*-exit.md`  
- U/R 详账：[`archive/02-improvement-roadmap-sa-r-u-ledger.md`](archive/02-improvement-roadmap-sa-r-u-ledger.md)  
- 硬 KPI / C-0 census（维护者）：[`harness/census-docs/`](harness/census-docs/)（公开索引 [`docs/census/README.md`](../docs/census/README.md)）
