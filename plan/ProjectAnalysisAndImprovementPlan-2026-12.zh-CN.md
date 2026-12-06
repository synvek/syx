# SYX 项目整体分析与改进增强方案（2026-12 版）

> **文档角色：** 项目整体状态分析 + 改进/增强建议（可执行 backlog）
> **生成日期：** 2026-12-05 · **代码基线：** `main` @ `84b9409c`（workspace `0.4.2`）
> **上一版：** [`ProjectAnalysisAndImprovementPlan.zh-CN.md`](ProjectAnalysisAndImprovementPlan.zh-CN.md)（2026-11-17 · 基线 0.3.0）
> **上游规划（已按本文整合）：** [`01-project-status.md`](01-project-status.md) · [`02-improvement-roadmap.md`](02-improvement-roadmap.md) · [`03-maintainer-harness-governance.md`](03-maintainer-harness-governance.md)  
> **收敛期 C-* 旧账：** [`archive/02-improvement-roadmap-convergence-c-star-ledger.md`](archive/02-improvement-roadmap-convergence-c-star-ledger.md)
> **结论口径：** 本文所有行为结论均在 `target/release/syx`（自报 `syx 0.4.2`，构建于 2026-12-05 09:36，晚于 HEAD 提交时间，与源码一致）上实测复现。复现脚本见附录 B。规模数字按 `git ls-files` 口径统计（与上一版"全仓 find"口径略有差异，已在对比表中注明）。

---

## 0. 摘要（TL;DR）

**一句话：0.3.0 → 0.4.2 的 18 天里，工程资产（MIR 校验、权限沙箱、冷启动）显著增强，但用户可见的语言可用性出现了严重倒退——tutorial 通过率从 29/33 跌到 10/33，且 `!`、`?.`、`??`、泛型构造、闭包传参、协议存在类型、带标签的 data class 构造等基础写法当前全部无法运行。**

| 维度 | 0.3.0（11-17） | 0.4.2（12-05） | 趋势 |
|------|---------------|---------------|:----:|
| tutorial 通过率（默认参数） | 29 / 33 | **10 / 33** | ⬇⬇ |
| tutorial 通过率（`--no-permission-sandbox`） | — | **14 / 33** | ⬇⬇ |
| examples 通过率（默认参数，含无 `main` 的辅助文件） | 20 / 22（白名单口径） | **15 / 80** | ⬇⬇ |
| examples 通过率（关沙箱，仅入口文件） | — | 39 / 51 | ⬇ |
| 冷启动 `hello.sy` | 2.5–3.1 s | **0.08 s** | ⬆⬆ |
| 上期 P0-A 存储属性默认值错位 | 字段错位 | **已修复**（仅 `Array` 默认值仍为 `nil`） | ⬆ |
| 上期 P0-B `is` / `as?` 向上转型 | `false` | **仍为 `false`**，且带字段默认值时直接编译失败 | ⬇ |
| 上期 P0-3 tutorial/examples 进 CI | 未做 | **仍未做** | — |
| `syx-mir` 源码 | 16.0k 行 | **47.8k 行**（其中 82 个 `*_floor.rs`） | ⚠ |
| `continue-on-error`（ci.yml） | 10 | **21** | ⬇ |

**核心判断：**

1. **回归的直接原因**是两项"收紧"同时落地而没有语料闸门兜底：
   - MIR 结构校验（MIR001–MIR084 "floor"）改为 fail-closed，把原本被旧路径容忍的 MIR 降级缺陷**变成了硬编译错误**（例如 `??` 少一条 CFG 后继边、`!` 根本没有被降级）；
   - C-0 类型 soundness（"Unknown→ground sink → S004"）在推断尚不完整的位置（泛型实参、闭包类型、协议存在类型）**产生大量误报**。
2. **回归的根本原因**是上期 P0-3"不可绕过的语料闸门"至今未落地：215 次提交中 0 次涉及 tutorial/examples，而 `mir_floor` 测试（1,588 个）已是 `lang` 行为测试（823 个）的近两倍——**测试在钉"MIR 形状"，没有钉"程序能跑"**。
3. 开发重心严重偏向账面推进：近 215 次提交中 194 次 `feat`、仅 4 次 `fix`，119 次与 MIR floor / C-3 / park-prep 相关；`plan/01` 的"最近更新"行已列出约 150 个 C-* 子项编号。

**改进主线：** 立即冻结新 floor / park-prep 窗口 → 用一周"止血"修复 7 个阻断级回归并上线语料闸门 → 再把 82 个 floor 文件收敛为单一表驱动 verifier → 之后才恢复能力扩张。

---

## 1. 分析方法与可信度声明

| 手段 | 说明 |
|------|------|
| 静态计量 | `git ls-files` + `wc` / `rg` 统计规模、测试分布、污染标识符、`unwrap`、CI 配置 |
| 行为探针 | 30+ 个最小 `.sy` 复现（附录 B），覆盖可选值、继承、泛型、闭包、协议、枚举、错误处理、溢出 |
| 语料全量跑 | `tutorial/*.sy`（33）与 `examples/**/*.sy`（80）在默认参数与 `--no-permission-sandbox` 两种模式下各跑一遍 |
| 根因定位 | 对 `??`、`!`、`?.` 三项读源码定位到具体函数与行号 |
| 历史对照 | 与上一版文档、`plan/01`、`plan/02`、`CHANGELOG.md` 逐项核对 |

**未实测（诚实边界）：** 未跑完整 `cargo test` 套件（需 45 min+）；native（LLVM `full-native`）、GUI、Farm 需额外工具链，未验证；WASM 仅抽样（`fib(30)` 与 `??`）。

---

## 2. 项目概览与 18 天变化

### 2.1 规模

| 指标 | 0.4.2 实测 | 备注 |
|------|-----------:|------|
| Rust 源码（tracked） | **395,826 行 / 1,165 文件** | 上一版 331k 为另一口径，增长方向一致 |
| `.sy` 文件（tracked） | 2,269 个 / 43,760 行 | |
| Markdown（tracked） | 737 篇 / 88,447 行 | 大量历史文档已迁往私有 `plan/harness`、`plan/archive` |
| workspace crate | 43 个（+ 排除的 `syx-gui`） | |
| 提交 | 464 次（10-27 → 12-05）；**11-17 后 215 次** | 主作者 451 次，bus factor 仍为 1 |
| 11-17 后提交类型 | `feat` 194 / `refactor` 12 / `fix` **4** / `docs` 3 | 与 MIR/floor/C-3 相关 119 次；涉及 tutorial/examples **0** 次 |

### 2.2 各 crate 规模与测试密度

| crate | src 行 | tests 行 | `#[test]` | 评价 |
|-------|------:|--------:|----------:|------|
| `syx-mir` | **47,772** | 0 | 737 | 18 天内 ×3，主要来自 82 个 floor 文件 |
| `syx-vm` | 28,859 | 0 | 61 | 密度偏低 |
| `syx-driver` | 25,290 | **122,439** | **5,412** | 测试巨石继续膨胀（96k → 122k） |
| `syx-lsp` | 18,064 | 0 | 1,788 | 密 |
| `syx-macro` | 11,964 | 0 | 115 | |
| `syx-semantic` | 11,487 | 0 | **13** | **严重不足**（上期 11） |
| `syx-wasm-emit` | 9,492 | 0 | 18 | |
| `syx-codegen` | 6,393 | 54 | **6** | **严重不足** |
| `syx-parser` | 6,243 | 17 | 22 | 偏低 |

`syx-driver/tests` 内部：`mir_floor` **1,588** 个测试 vs `lang` **823** 个测试；`#[ignore]` 48 个。

### 2.3 编译流水线（现状）

```mermaid
flowchart LR
  L["syx-lexer 1.2k"] --> P["syx-parser 6.2k / cst 7.3k"]
  P --> F["syx-frontend 1.1k (desugar)"]
  F --> S["syx-semantic 11.5k"]
  S --> M["syx-mir 47.8k<br/>(其中 floor 校验 82 文件)"]
  M --> VM["syx-vm 28.9k"]
  M --> W["syx-wasm-emit 9.5k"]
  M --> LL["syx-llvm 4.8k"]
  M --> MR["syx-mir-run 3.7k"]
```

**结构性变化：** 中端（MIR）已从 16k 涨到 47.8k，超过 VM，成为最大的 crate。其中真正的"降级逻辑"并未同步变厚——新增体量主要是**每个 op 一个文件的校验 floor**。

---

## 3. 上期建议落实情况

| 上期项 | 内容 | 状态 | 说明 |
|--------|------|:----:|------|
| P0-1 | 存储属性默认值 | ✅ 基本完成 | `String`/`Double`/`Bool`/`Int` 正确；**`Array<Int> = [1, 2]` 仍为 `nil`** |
| P0-2 | `is` / `as?` 向上转型 | ❌ 未做 | `type_name_matches`（`crates/syx-vm/src/stdlib_json_grpc_hosts.rs:78`）仍为精确名比较；`syx-meta` 无 `parent` |
| P0-3 | 语料闸门进 CI | ❌ 未做 | CI 与 `scripts/` 中仍无 tutorial 执行；**这是本期回归能发生的根本原因** |
| P1-1 | 拆分 `syx-driver` | ❌ 未做 | `farm_lease_auth.rs` 仍 6,693 行；crate 根 5 条 `#![allow]` 仍在 |
| P1-2 | 清除窗口编号 | ❌ 未做，且新增 | `phaseNNN` 仍 605 处；**新增 `C-*` 窗口编号 1,416 处**进入源码（诊断文本如 `…; C-3d`） |
| P1-3 | CI 治理 | ⬇ 恶化 | `continue-on-error` 10 → **21**（ci.yml）+ 2（release.yml） |
| P1-4 | 错误韧性 | ⬇ 恶化 | `unwrap`/`expect` 2,173 → **2,614**；`unsafe` 249 |
| P2-1 | 文档瘦身 | ⚠ 部分 | census/meta 已迁私有 `plan/harness/`；但 `implementation-status.md` 仍 5,407 行、`architecture-decisions.md` 仍 4,445 行 |
| P2-2 | 版本一致性 | ⚠ 部分 | C-6 已让 capability 从 Cargo 生成；但 `plan/01`、`docs/README.md`、`capabilities.toml` 仍写 **0.4.0**，workspace 是 **0.4.2** |
| P2-3 | 分析文档入库 | ❌ 未做 | `git ls-files plan/` 仍只有 3 个文件，上一版分析文档与本文均不受版本保护 |
| P3-4 | 冷启动优化 | ✅ 超额完成 | 2.5–3.1 s → **0.08 s**，是本期最大的正向成果 |

---

## 4. 正确性现状（本文最重要部分）

> 以下全部在 0.4.2 二进制上复现；"根因"一列凡标"已读源"者为本次源码确认。

### 4.1 阻断级缺陷总表

| ID | 现象 | 最小复现 | 结果 | 根因 | 影响 tutorial |
|----|------|---------|------|------|---------------|
| **D1** | 强制解包 `!` 不生效 | `let o: Int? = 3; print(o!)` | **静默输出 `nil`**；参与运算时 `R003`；部分位置 `MIR004` | 已读源：`mir_lower_expr.rs:144` 的 `_ => {}` 吞掉 `Expr::ForceUnwrap`，MIR 不生成任何指令 | 多处 |
| **D2** | 可选链 `?.` 不生效 | `let n: N? = N(); print(n?.v)` | `MIR004 stack underflow` | 同上：`Expr::OptionalChain` 未降级 | — |
| **D3** | 空合并 `??` 编译失败 | `let o: Int? = nil; print(o ?? 5)` | `MIR084 JumpIfNil target not in successors` | 已读源：`mir_lower_expr_binary.rs:33-41` 发出 `JumpIfNil(right_block)` 后只 `link(block, end_block)`，**漏了 `link(block, right_block)`**；且 LHS 降级后仍用 `block` 而非 `ctx.active_block` | `03` |
| **D4** | data class 带标签构造被拒 | `data class P(x: Int, y: Int)` + `P(x: 1, y: 2)` | `S042 Argument #0 to 'P_init' must be positional` | 语义层把 data class 合成 init 视为无标签形参 | `11/15/16/17/19/21/26/27/30`（**9 个**） |
| **D5** | 泛型类型构造被拒 | `struct Box<T> { var v: T }` + `Box(v: 3)` | `S004 expected T, found Int` | 构造调用未对类型形参做实例化/统一 | `24` |
| **D6** | 闭包作为实参/返回值被拒 | `apply(2, f: { $0 * 3 })`；`return { x in x + 1 }` | `S004 expected Closure, found _` | C-0 Unknown→ground sink 把未推断完的闭包类型 `_` 当作 Unknown 拒绝 | `06/07/08/32` |
| **D7** | 子类实例化（父类有存储属性）失败 | `class A { var t: Int = 1 }` / `class D: A {}` / `D()` | `MIR004 stack underflow before Call` | 继承字段 pad 与 init 调用的栈效应不一致（C-3d floor 拦下） | `14/20` |
| **D8** | 协议存在类型不可用 | `let a: Shape = Sq(s: 2.0)`；`[Shape]` 字面量 | `S004 expected Shape, found Sq`；`S014` | 赋值兼容性未考虑协议一致性 | — |
| **D9** | `is` / `as?` 向上转型 | `Dog() is Animal`（无字段时可运行） | **`false`**（期望 `true`） | 上期 P0-B，未修 | `20` |
| **D10** | 权限沙箱误伤标准库导入 | 任何 `import` 了 sync / crypto 等包的程序 | `S024 env Host functions require permission grant`，**报错位置指向 `packages/sync/mod.sy:391`，而该文件只有 165 行** | 沙箱在 prelude/包内部的 env 调用上触发，而不是在用户调用点；诊断 span 映射错误 | `18/19/29/31/32/33`；examples 约 45 个 |

### 4.2 次要缺陷

| ID | 现象 | 结果 | 建议级别 |
|----|------|------|:--------:|
| D11 | `if case .failure(let c, _) = r` | `P001 Expected 'let' in variant binding`（`_` 通配不被接受） | P1 |
| D12 | `tutorial/09` 的 `if case … { return }` 函数 | `MIR026 empty instructions in MirBlock` | P1 |
| D13 | `tutorial/02-the-basics.sy:113` `register(h: 42)` | `S004 expected Handle, found Int`（typealias 未展开，上期遗留） | P1 |
| D14 | `var a: Array<Int> = [1, 2]` 默认值 | `nil` | P1 |
| D15 | 整数溢出 | `Int8(127) + 1 → -128`；`Int.max + 1 → Int.min`，**静默回绕** | P1（需先做设计决定：trap 还是 wrapping，并写进书） |
| D16 | 多个类型错误 | 只报告第一个（`docs/multi-diagnostics.md` 存在但未体现在 `run`） | P2 |
| D17 | 类型体内 `;` 分隔成员 `struct P { var x: Int; var y: Int }` | `P001`（CHANGELOG 0.2.3 声称支持可选语句分隔符，但仅限语句块） | P2 |
| D18 | 内部窗口编号泄漏到用户诊断 | 错误信息以 `…; C-3d`、`…; C-3ci` 结尾 | P2 |
| D19 | examples 自身缺陷 | `plugin_demo/main.sy` 重复定义 `main`；`test_demo.sy` 无 `main`；`linalg/*` 缺插件符号；`wasm_web/main.sy` `Point` 未定义 | P1 |

### 4.3 正向结果（运行正确的部分）

`if/else`、三元、`while`、`for-in`、区间、数组 `map/filter/sorted`、字典下标赋值、`String.split`、字符串插值、闭包捕获可变变量、`do/try/catch/throw`、`Int("abc") → nil`、`if let`、越界下标 `R003`、类型不匹配 `S004`、存储属性默认值（标量）、不含字段的继承 `is` 子类判断。递归 `fib(30)`：VM 0.90 s，WASM 4.5 s，二者结果一致。

### 4.4 为什么测试没有拦住

| 现象 | 证据 |
|------|------|
| `!` / `?.` 只有格式化测试 | `tests/platform/fmt_check.rs` 中 `fmt_check_force_unwrap_mvp_ok` 等只验证**格式化输出**；`tests/lang` 与 `fixtures/lang` 中**没有任何** `!` 强制解包的运行断言 |
| `??` 仅 1 个 lang 文件涉及 | 且该路径显然未在当前 MIR 管线下运行 |
| floor 测试钉形状不钉行为 | `mir_floor` 1,588 个测试验证"非法 MIR 会被拒绝"，没有一个验证"合法源码生成的 MIR 能通过 floor" |
| tutorial / examples 不在 CI | 33 + 80 个现成的端到端程序是最便宜的回归探针，却被完全闲置 |

> **一句话总结：** floor 是好东西——它把"静默跑错"变成了"明确报错"（D3、D7 都属于此类）。但只有 floor 而没有正向语料，结果就是**用户每写一个 `??` 都会撞墙**。

---

## 5. 架构与工程分析

### 5.1 MIR floor 体系：方向正确，组织方式不可持续

| 事实 | 数值 |
|------|------|
| `MirOp` 变体 | 144（上期 118） |
| `crates/syx-mir/src/*floor*.rs` | **82 个文件** |
| 诊断码 | `MIR001`–`MIR084` 及更多（源码中出现 125 个不同 `MIRnnn`） |
| 单文件最大 | `mir_stack_floor.rs` 981 行；`mir_actor_call_stack_floor.rs`、`mir_call_super_stack_floor.rs` 各 527 行（结构几乎相同） |
| HostFn 固定 arity pilot | 622/632，分 `expand1…38` 共 38 次提交逐批加入 |

**问题：**

1. **按 op 拆文件、按批次加 arity**，导致同构代码大量复制（如 `actor_call` 与 `call_super` 的栈 floor 行数完全一致），每新增一个 `MirOp` 都要新建文件、新诊断码、新测试文件、新 census 文档。
2. **栈效应没有单一来源**：栈效应应当是 `MirOp` 的固有属性，用一张表（或在 `MirOp` 上实现 `fn stack_effect(&self) -> (pops, pushes)`）描述，再由**一个** verifier 遍历 CFG 统一检查，这正是 LLVM `Verifier` / Cranelift `verifier` 的做法。
3. **诊断对用户不友好**：floor 错误是编译器内部错误（ICE），却以普通诊断形式出现并附带内部编号 `C-3d`。用户无法据此修改代码。

### 5.2 `syx-driver`：巨石未拆且继续膨胀

- `src` 25.3k 行，`tests` **122.4k 行**（上期 96k），Farm 租约子系统 `farm_lease_auth.rs` 6,693 行 + `farm_tcp.rs` 391 行仍在驱动 crate 内；
- `lib.rs` 顶部 5 条 crate 级 `#![allow(dead_code/unused_imports/unused_variables/unreachable_patterns/unused_assignments)]` 仍在——`_ => {}` 吞掉 `ForceUnwrap` 这类问题，本可以靠 `#![deny(clippy::wildcard_enum_match_arm)]` 或去掉通配分支在编译期发现。
- `qs1_ledger.rs`、`marketing_capabilities.rs`、`website_capabilities.rs` 等文件名显示产品叙事代码仍与编译器驱动混居。

### 5.3 代码中的"账本编号"污染

| 类型 | 数量 | 例 |
|------|-----:|----|
| `phaseNNN` 标识符 | 605 | `registry_cdn_phase13_enabled()` |
| `C-*` 窗口编号 | **1,416**（新增） | 诊断文本 `…; C-3ci`、注释、测试名 `c3aa_mir_module_names_floor_contract.rs` |

窗口编号对维护者在当下有意义，但半年后就是噪音；进入**用户可见诊断**则直接影响产品质量。

### 5.4 CI

| 项 | 现状 |
|----|------|
| ci.yml job 数 | 25 |
| `continue-on-error` | **21**（ci.yml）+ 2（release.yml），上期 10 |
| required 主套件 | `lang` + `mir_floor`（按 `plan/README.md`） |
| 端到端语料 | **无** |

软失败数量翻倍意味着越来越多的红灯被默认忽略。

### 5.5 错误处理韧性

`src` 内 `unwrap()`/`expect(` **2,614** 处（上期 2,173），`unsafe` 249 处。`fuzz/` 已有 `syx_smoke` 并进入 required（0.4.0 changelog），这是进步；但目标仍只覆盖 lexer 输入。

---

## 6. 安全与权限沙箱

0.4.0 把权限沙箱改为**默认开启**（`--no-permission-sandbox` / `SYX_PERMISSION_SANDBOX=0` 退出），方向正确（默认拒绝优于默认允许）。但当前实现有三个问题：

1. **粒度错误**：权限检查触发在标准库包内部（sync、crypto 等包的初始化/辅助代码调用 env），而不是在用户代码真正调用 `Env.get` 的地方。结果是"导入一个与环境变量无关的包"也需要 `--allow-env`。
2. **诊断位置错误**：报错指向 `packages/sync/mod.sy:391`、`packages/crypto/mod.sy:391`，而这两个文件只有 165 行、46 行——行号来自拼接后的 prelude 或另一个文件，span 映射有误。
3. **教程与示例未同步**：33 个 tutorial 中 6 个、80 个 examples 中约 45 个默认就会被拦，但没有任何一个示例文件说明需要哪些权限，也没有 `syx.toml` 级别的权限声明机制。

---

## 7. 文档与叙事

| 问题 | 现状 |
|------|------|
| `plan/01` 一句话现状 | 仍写"**SYX 0.4.0** 是可运行窄切片…字段默认、继承 pad… 语言表面经 U-33…U-40 已闸"——**与实测（继承实例化 MIR004、tutorial 10/33）不符** |
| `plan/01` / `plan/02` 的"最近更新"行 | 单行列出约 150 个 C-* 子项编号，人类不可读（上期已指出同类问题） |
| 成熟度评分 | `plan/01` 给出"约 2.6/5、语义 2.2"，但未纳入任何端到端可运行率指标 |
| 版本号 | workspace 0.4.2；`plan/01`、`docs/README.md`、`packages/internal/capabilities.toml` 为 0.4.0 |
| CHANGELOG 0.4.2 | 第一条描述 integer narrowing 的静态门；**未提及** `??`/`!`/泛型构造等已不可用 |
| 大文档 | `books/shared/implementation-status.md` 5,407 行、`docs/adr/architecture-decisions.md` 4,445 行，与上期相同 |

---

## 8. 风险评估

| 风险 | 可能性 | 影响 | 说明 |
|------|:------:|:----:|------|
| 新用户第一次运行 tutorial 即失败 | **已发生** | **高** | 默认参数下 23/33 失败，`??`、`!`、data class 构造是入门第一周就会用到的写法 |
| D1 `!` 静默返回 `nil` | **已发生** | **高** | 不报错只给错误值，是最难排查的一类缺陷 |
| 账面完成度与可用性继续背离 | 高 | 高 | 150+ 个 C-* 子项 `[x]`，同期端到端可运行率下降约 60% |
| MIR floor 维护成本指数增长 | 高 | 中 | 每加一个 op ≈ 1 文件 + 1 诊断码 + N 测试 + 1 census 文档 |
| 软失败 CI 继续扩张 | 高 | 中 | 21 处 `continue-on-error` |
| 单一维护者 | 已发生 | 高 | 451/464 提交来自一人 |
| 分析与规划文档无版本保护 | 已发生 | 中 | `plan/*` 除 3 个文件外均被 `.gitignore` 忽略 |

---

## 9. 改进与增强方案

> **排序原则：** ① 让已经写进教程的程序重新能跑；② 让这件事不再可能回退；③ 降低维护成本；④ 最后才扩张能力面。
> 每项给出可验收的完成定义（DoD）。

### P0 —— 止血（建议 1 周内，发布 0.4.3）

#### P0-0 冻结账面推进

在 P0-1…P0-4 完成前，**暂停新开 floor、park-prep、HostFn arity expand、façade batch 窗口**。`plan/02` 页眉的"默认下一"改为本节。

#### P0-1 语料闸门（`SYX-QUAL-001`，上期 P0-3 的升级版）

| 项 | 内容 |
|----|------|
| 方案 | ① 新增 `scripts/verify_corpus.sh`：对 `tutorial/*.sy` 与 `examples/` 下所有含 `main` 的入口文件执行 `syx run`，与 checked-in 的 `*.expected` 比对 stdout；② 需要权限的示例在文件头用注释声明（如 `// syx-run-args: --allow-env`），脚本读取后传参；③ 确实依赖外部工具链的（GUI、linalg 插件）显式列入 `corpus-skip.txt` 并写原因；④ CI 新增 **required** job `corpus`；⑤ `syx --version` 必须等于 workspace 版本 |
| DoD | 闸门上线当天允许"已知失败清单"存在，但清单只能减不能增；P0 完成后清单为空（skip 清单除外） |

#### P0-2 修复可选值三件套（D1 / D2 / D3）

| 缺陷 | 修法 | 工作量 |
|------|------|:------:|
| D3 `??` | `mir_lower_expr_binary.rs` 中：LHS 降级后取 `let cur = ctx.active_block`，在 `cur` 上 `emit JumpIfNil(right_block)`，并补 `ctx.link(cur, right_block)`；`Jump(end_block)` 同样发在 `cur` | 约 10 行 |
| D1 `!` | 在 `lower_expr` 中新增 `Expr::ForceUnwrap` 分支：降级内层 → `Dup` → `JumpIfNil(trap_block)` → trap 块发出运行时错误（如 `R0xx Unexpectedly found nil while unwrapping`） | 约 40 行 |
| D2 `?.` | 新增 `Expr::OptionalChain` 分支：降级对象 → `JumpIfNil(nil_block)` → 成员访问 → 汇合 | 约 50 行 |
| 防再犯 | **删除 `lower_expr` 的 `_ => {}`**，改为穷举匹配；对确实不应出现在此处的变体（`TuplePattern`、`VariantPattern`）显式 `unreachable!` 或报 ICE 诊断 | 约 10 行 |

**DoD：** 每项至少 3 个 `lang` 行为测试（非 nil / nil / 嵌套在表达式中），VM 与 WASM 输出一致；`tutorial/03` 通过。

#### P0-3 修复语义层误报（D4 / D5 / D6 / D8）

| 缺陷 | 方向 |
|------|------|
| D4 data class 标签构造 | data class 合成的 init 形参应带标签（与 struct memberwise init 一致）；`S042` 只对显式 `_` 形参生效 |
| D5 泛型构造 | 构造调用 `Box(v: 3)` 时为类型形参创建推断变量并与实参统一，而不是把 `T` 当作具体类型比较 |
| D6 闭包类型 | `check_unknown_to_ground_sink` 对 `_`（InferenceVar / 未完成推断的闭包类型）应先尝试以期望类型反向推断（bidirectional checking），推断失败再报错；短期可把闭包字面量排除出 sink |
| D8 协议存在类型 | 赋值兼容性中加入"具体类型 conforms to 协议 → 可赋给协议类型"；数组字面量元素以期望元素类型做统一 |
| 防再犯 | C-0 系列每一条新的 sink 规则，必须同时附带**正向**用例（"合法写法仍可编译"），并在语料闸门全绿时才能合入 |

**DoD：** tutorial `06/07/08/11/15/16/17/19/21/24/26/27/30/32` 通过。

#### P0-4 修复继承（D7 / D9）与权限沙箱粒度（D10）

| 项 | 方向 |
|----|------|
| D7 | 修正子类空 init pad 继承字段时的压栈数量，使其与 `DictBuild` / init 调用的期望一致 |
| D9 | 按上期方案：`syx-meta::TypeMetadata` 增加 `parent`；`runtime_cast_matches` 沿父类链上溯；补 `Any` 兜底；VM/WASM/LLVM 共用同一判定函数 |
| D10 | 权限检查移到**用户代码的调用点**（或标准库公开 API 入口），包内部初始化不触发；修正 span 映射；为 `syx.toml` 增加 `[permissions] env = true` 声明 |

**DoD：** tutorial `14/18/20/29/31/33` 通过；`Dog() is Animal`、`Dog() is Any` 为 `true`；`import Synchronization` 的空程序在默认参数下可运行；S024 指向用户源码行。

**P0 总验收：** tutorial **33/33**、examples 入口文件全绿（skip 清单除外），发布 0.4.3，CHANGELOG 明确列出修复的回归。

---

### P1 —— 结构性收敛（建议 2–5 周）

#### P1-1 MIR verifier 统一（`SYX-ARCH-003`，新增）

| 步骤 | 内容 |
|------|------|
| 1 | 在 `MirOp` 上实现 `fn stack_effect(&self, ctx) -> StackEffect` 与 `fn successors(&self) -> &[BlockId]`，作为栈效应与 CFG 的**唯一来源** |
| 2 | 新建单一 `mir_verify.rs`：一次遍历完成栈高、后继一致性、局部/全局越界、调用目标解析等检查 |
| 3 | 82 个 `*_floor.rs` 逐步改为对 `mir_verify` 的薄测试，最终删除；诊断码收敛为少量类别（如 `MIR-STACK`、`MIR-CFG`、`MIR-REF`） |
| 4 | verifier 失败时以 **ICE（内部编译器错误）** 形式报告：明确告知"这是编译器缺陷"、附源码位置与 `--dump-mir` 提示，**去掉 `C-3x` 编号** |
| 5 | 新增"正向 floor"测试：对 tutorial / examples / `fixtures/lang` 全部源码生成 MIR 并跑 verifier，必须零报错 |

**DoD：** floor 相关源码 ≤ 5k 行（当前约 30k）；新增 `MirOp` 只需在一处声明栈效应；verifier 对全部语料零误报。

#### P1-2 语义层测试与推断加固

- `syx-semantic` 当前仅 13 个单元测试：按"每个诊断码至少 1 正 1 负"补齐，目标 ≥ 300；
- 引入双向类型检查（期望类型向下传递）作为 D5/D6/D8 的系统性修复，而不是逐个 carve-out。

#### P1-3 拆分 `syx-driver`（延续上期 P1-1）

迁出 `syx-farm`（`farm_lease_auth.rs` + `farm_tcp.rs`）、`marketing/website_capabilities` 等产品叙事代码；测试迁到独立 crate；移除 5 条 crate 级 `#![allow]`。**DoD：** `syx-driver/src` < 15k 行，`cargo clippy -p syx-driver -- -D warnings` 通过。

#### P1-4 清理账本编号（延续上期 P1-2，范围扩大）

`rg 'phase[0-9]{2,3}|\bC-[0-9][a-z0-9+]*\b' crates/*/src` 从 2,021 降到 0（测试名可保留语义化名称）；**用户可见诊断中禁止出现内部编号**，可加一个 lint 测试守住。

#### P1-5 CI 治理（延续上期 P1-3）

21 处 `continue-on-error` 逐条登记 owner + 根因 + 到期日；required job 至少包含 `fmt`、`clippy`、`lang`、`corpus`、`mir_verify`、`fuzz-smoke`；目标 `continue-on-error` ≤ 5。

#### P1-6 整数溢出语义决策（D15）

写 ADR 决定默认语义（建议对齐 Swift：默认 trap，`&+`/`&-`/`&*` 显式回绕），在书中写明，并在 VM/WASM/LLVM 三后端一致实现。

---

### P2 —— 文档与叙事治理（可与 P1 并行）

| 项 | 内容 | DoD |
|----|------|-----|
| P2-1 状态文档改为"指标驱动" | `plan/01` 的一句话现状与成熟度表**必须引用语料闸门数字**（tutorial x/33、examples x/y、differential 通过率），不再以 C-* 子项勾选数作为依据 | `plan/01` 每次更新附带 `verify_corpus.sh` 输出 |
| P2-2 "最近更新"行瘦身 | `plan/01`、`plan/02` 页眉只保留最近 3 项，历史移到 `plan/archive/` | 页眉 ≤ 5 行 |
| P2-3 版本号 | `plan/01`、`docs/README.md`、`capabilities.toml` 由脚本从 Cargo 注入或 CI 校验 | 全仓一致为 workspace 版本 |
| P2-4 大文档拆分 | 延续上期：`implementation-status.md` ≤ 300 行状态表；`architecture-decisions.md` 移入 archive | — |
| P2-5 分析文档入库 | `.gitignore` 增加例外，使 `plan/ProjectAnalysis*.md` 受版本保护 | `git ls-files plan/` 包含本文 |
| P2-6 CHANGELOG 诚实 | 每个版本增加"已知回归 / Known issues"小节 | 0.4.3 起执行 |

---

### P3 —— 能力增强（P0 完成、语料闸门全绿后再启动）

| ID | 能力 | 理由 |
|----|------|------|
| P3-1 | 三后端 differential 强制化 | 语料闸门的自然延伸：同一 `.sy` 在 VM / MIR-run / WASM 输出一致 |
| P3-2 | `print(instance)` 走 `CustomStringConvertible`，默认输出 `TypeName(field: value)` | 当前直接暴露内部字典 |
| P3-3 | 多诊断输出（D16） | 一次编译报告全部类型错误，显著改善 DX |
| P3-4 | `Sequence` / `Collection` 协议 | 语义成熟度的主要短板（`plan/01` 语义 2.2/5） |
| P3-5 | WASM 性能 | `fib(30)` WASM 4.5 s vs VM 0.9 s，AOT 路径值得剖析 |
| P3-6 | fuzz 扩展到 parser + semantic + MIR verifier | 2,614 处 `unwrap` 的系统性兜底 |
| P3-7 | 项目级权限声明与 `syx doctor` 权限诊断 | 配合 P0-4，降低默认沙箱的使用门槛 |

**明确不建议现在做：** 继续 HostFn arity expand、MethodId GA、façade batch、JIT Suite-1、SynUI/Farm 产品化——在语料闸门全绿之前，任何扩张都会加大回归面。

---

## 10. 路线图

```mermaid
flowchart TD
  subgraph W1["第 1 周 · 止血（0.4.3）"]
    A0["P0-0 冻结 floor / park-prep"] --> A1["P0-1 语料闸门（允许已知失败清单）"]
    A1 --> A2["P0-2 ?? / ! / ?. + 删通配分支"]
    A1 --> A3["P0-3 data class / 泛型 / 闭包 / 协议"]
    A1 --> A4["P0-4 继承 + is 上溯 + 沙箱粒度"]
  end
  subgraph W2["第 2–5 周 · 结构收敛"]
    B1["P1-1 单一 MIR verifier"]
    B2["P1-2 语义测试 + 双向推断"]
    B3["P1-3 拆 driver"]
    B4["P1-4 清账本编号"]
    B5["P1-5 CI 治理"]
    B6["P1-6 溢出语义 ADR"]
  end
  subgraph W3["并行 · 文档治理"]
    C1["P2-1…P2-6"]
  end
  subgraph W4["之后 · 能力增强"]
    D1["P3-1…P3-7"]
  end
  W1 --> W2
  W1 --> W3
  W2 --> W4
```

| 里程碑 | 验收 |
|--------|------|
| **M1（0.4.3）** | tutorial 33/33；examples 入口文件全绿（skip 清单有理由）；`corpus` 为 required job；D1–D10 全部关闭 |
| **M2** | 单一 MIR verifier 上线，floor 源码 ≤ 5k 行；`syx-semantic` 单元测试 ≥ 300；用户诊断无内部编号 |
| **M3** | `syx-driver/src` < 15k 行；`continue-on-error` ≤ 5；全仓版本号一致；`plan/01` 以语料指标为准 |
| **M4** | 三后端 differential 全绿；多诊断输出；溢出语义三后端一致 |

---

## 11. 立即可执行的前 5 个动作

1. **加语料闸门并接受当前红灯**：提交 `scripts/verify_corpus.sh` + `corpus-known-failures.txt`（当前 23 个 tutorial），CI 设为 required，规则是清单只减不增。
2. **10 行修 `??`**：在 `crates/syx-mir/src/mir_lower_expr_binary.rs` 补 `ctx.link(cur, right_block)` 并改用 `ctx.active_block`，`tutorial/03` 立即转绿。
3. **删掉 `lower_expr` 的 `_ => {}`**（`crates/syx-mir/src/mir_lower_expr.rs:144`），让编译器指出所有未降级的表达式，然后补 `ForceUnwrap` / `OptionalChain`。
4. **修 data class 标签构造（D4）**：单点修复可让 9 个 tutorial 越过第一个错误，收益最大。
5. **更新 `plan/01` 一句话现状**：**已做**（2026-12-05 整合）——写明 D1–D10 / tutorial 10/33，默认下一 = P0；旧 C-* 账本已 archive。

---

## 附录 A：计量命令

```bash
# 规模（tracked 口径）
git ls-files '*.rs' | xargs cat | wc -l
for d in crates/*/; do
  s=$(find $d/src -name '*.rs' | xargs cat 2>/dev/null | wc -l)
  t=$(find $d/tests -name '*.rs' 2>/dev/null | xargs cat 2>/dev/null | wc -l)
  n=$(rg -c '#\[test\]' $d | awk -F: '{s+=$2} END{print s+0}')
  echo "$s $t $n $(basename $d)"
done | sort -rn

# 提交构成（11-17 之后）
git log --since=2026-11-17 --format='%s' | grep -oE '^[a-z]+' | sort | uniq -c
git log --since=2026-11-17 --format='%s' | rg -c 'MIR|floor|C-3'
git log --since=2026-11-17 --format='%s' | rg -ci 'tutorial|example'

# 污染与韧性
rg -o 'phase[0-9]{2,3}' crates/*/src | wc -l          # 605
rg -o '\bC-[0-9][a-z0-9+]*\b' crates/*/src | wc -l    # 1416
rg -o '\.unwrap\(\)|\.expect\(' crates/*/src | wc -l  # 2614
rg -c 'continue-on-error' .github/workflows/*.yml     # 21 + 2

# MIR floor
ls crates/syx-mir/src/*floor*.rs | wc -l              # 82
rg -c '#\[test\]' crates/syx-driver/tests/mir_floor | awk -F: '{s+=$2} END{print s}'  # 1588
rg -c '#\[test\]' crates/syx-driver/tests/lang      | awk -F: '{s+=$2} END{print s}'  # 823

# MIR 未降级的 AST 表达式
awk '/^pub enum Expr \{/,/^\}/' crates/syx-ast/src/lib.rs | rg -o '^    ([A-Z][A-Za-z]+)' -r '$1' | sort -u > /tmp/ast.txt
sed -n 36,146p crates/syx-mir/src/mir_lower_expr.rs | rg -o 'Expr::([A-Z][A-Za-z]+)' -r '$1' | sort -u > /tmp/mir.txt
comm -23 /tmp/ast.txt /tmp/mir.txt   # ForceUnwrap OptionalChain TuplePattern VariantPattern
```

## 附录 B：缺陷复现脚本

```bash
SYX=./target/release/syx
$SYX --version          # 必须与 Cargo.toml workspace 版本一致（本次为 0.4.2）
mkdir -p /tmp/syxprobe && cd /tmp/syxprobe

# D1 强制解包：期望 3 / 4，实测 nil / R003
printf 'func main() {\n    let o: Int? = 3\n    print(o!)\n    print(o! + 1)\n}\n' > d1.sy
$SYX run d1.sy

# D2 可选链：期望 5 / nil，实测 MIR004
printf 'class N {\n    var v: Int = 5\n}\nfunc main() {\n    let n: N? = N()\n    print(n?.v)\n}\n' > d2.sy
$SYX run d2.sy

# D3 空合并：期望 5，实测 MIR084
printf 'func main() {\n    let o: Int? = nil\n    print(o ?? 5)\n}\n' > d3.sy
$SYX run d3.sy

# D4 data class 标签构造：期望 1，实测 S042
printf 'data class P(x: Int, y: Int)\nfunc main() {\n    let p = P(x: 1, y: 2)\n    print(p.x)\n}\n' > d4.sy
$SYX run d4.sy

# D5 泛型构造：期望 3，实测 S004 expected T, found Int
printf 'struct Box<T> {\n    var v: T\n}\nfunc main() {\n    let b = Box(v: 3)\n    print(b.v)\n}\n' > d5.sy
$SYX run d5.sy

# D6 闭包传参/返回：期望 6 / 3，实测 S004 expected Closure, found _
printf 'func apply(_ x: Int, f: (Int) -> Int) -> Int {\n    return f(x)\n}\nfunc mk() -> (Int) -> Int {\n    return { x in x + 1 }\n}\nfunc main() {\n    print(apply(2, f: { $0 * 3 }))\n    print(mk()(2))\n}\n' > d6.sy
$SYX run d6.sy

# D7 子类实例化（父类有存储属性）：期望 2 / 1，实测 MIR004
printf 'class A {\n    var tag: Int = 1\n}\nclass D: A {\n    var n: Int = 2\n}\nfunc main() {\n    let d = D()\n    print(d.n)\n    print(d.tag)\n}\n' > d7.sy
$SYX run d7.sy

# D8 协议存在类型：期望 4.0，实测 S004 expected Shape, found Sq
printf 'protocol Shape {\n    func area() -> Double\n}\nstruct Sq: Shape {\n    var s: Double\n    func area() -> Double {\n        return s * s\n    }\n}\nfunc main() {\n    let a: Shape = Sq(s: 2.0)\n    print(a.area())\n}\n' > d8.sy
$SYX run d8.sy

# D9 is 向上转型：期望 true / true，实测 false / true
printf 'class Animal {\n}\nclass Dog: Animal {\n}\nfunc main() {\n    let d = Dog()\n    print(d is Animal)\n    let a: Animal = d\n    print(a is Dog)\n}\n' > d9.sy
$SYX run d9.sy

# D10 权限沙箱误伤：未使用 env 的教程默认失败，且报错行号超出文件长度
(cd - >/dev/null && $SYX run tutorial/18-concurrency.sy 2>&1 | head -3)

# D15 溢出：Swift 语义期望 trap，实测 -128
printf 'func main() {\n    let a: Int8 = 127\n    print(a + 1)\n}\n' > d15.sy
$SYX run d15.sy

# 语料全量
cd -
for f in tutorial/*.sy; do $SYX run "$f" >/dev/null 2>&1 </dev/null || echo "FAIL $f"; done            # 默认：23 失败
for f in tutorial/*.sy; do $SYX run --no-permission-sandbox "$f" >/dev/null 2>&1 </dev/null || echo "FAIL $f"; done  # 关沙箱：19 失败
```

## 附录 C：tutorial 失败明细（`--no-permission-sandbox`）

| 文件 | 首个错误 | 对应缺陷 |
|------|---------|:--------:|
| `02-the-basics` | `S004 expected Handle, found Int` | D13 |
| `03-basic-operators` | `MIR084 JumpIfNil … 'demo_optional_ops'` | D3 |
| `06-control-flow` | `S004 'return': expected Int, found _` | D6 |
| `07-functions` | `S004 'return': expected Int, found Closure` | D6 |
| `08-closures` | `S004 'return': expected Int, found Closure` | D6 |
| `09-enumerations` | `MIR026 empty instructions … 'is404'` | D12 |
| `11-properties` | `S042 'Settings_init' must be positional` | D4 |
| `14-inheritance` | `MIR004 … 'basicInheritance'` | D7 |
| `15-initialization` | `S042 'Point_init'` | D4 |
| `16-deinitialization` | `S042 'Value_init'` | D4 |
| `17-error-handling` | `S042 'AppError_init'` | D4 |
| `19-macros` | `S042 'Point3D_init'` | D4 |
| `20-type-casting` | `MIR004 … 'asOptional'` | D7 / D9 |
| `21-nested-types` | `S042 'ColorRGB_init'` | D4 |
| `24-generics` | `S004 'Pair': expected A, found Int` | D5 |
| `26-memory-management` | `S042 'Immutable_init'` | D4 |
| `27-memory-safety` | `S042 'Point3D_init'` | D4 |
| `30-advanced-operators` | `S042 'Point2_init'` | D4 |
| `32-operators-vs-host` | `S004 'return': expected Int, found _` | D6 |

默认参数下另有 `18/29/31/33` 因 D10（`S024`）失败。注意"首个错误"之后可能还有其他缺陷，修复后需重跑确认。

## 附录 D：与既有 plan 账本的差异

| 既有表述 | 本文实测 | 建议 |
|---------|---------|------|
| `plan/01`："SYX **0.4.0** 是可运行窄切片…字段默认、继承 pad… 已闸" | workspace 为 0.4.2；继承实例化 MIR004；tutorial 10/33 | **已改写**（语料指标 + D1–D10） |
| `plan/02`："产品默认下一 = 仍 park C-0e" | 存在 10 个阻断级回归 | **已改为 P0 止血**；C-* 账本 archive |
| C-0 系列"Unknown→ground sink → S004"标记 `[x]` | 对泛型、闭包、协议产生误报（D5/D6/D8） | 每条 sink 规则补正向用例后再计 `[x]` |
| C-3 floor 系列"薄 floor `[x]`" | floor 正确拦截了 D3/D7，但无正向语料验证 | 增加"全部语料零 floor 报错"作为 C-3 的退出条件 |
| 上期文档 P0-3"语料闸门" | 18 天内未落地 | 本文 P0-1，最高优先级 |

---

**本文档状态：** 初版（2026-12-05）。**已整合进**活 SSOT：`01` / `02` / `03`（可用性恢复期 · P0–P3）；P2-5：本文与 `03` 已加入 `.gitignore` 跟踪例外。缺陷修复后请更新 §4 与附录 C，并同步修正 `plan/01` 语料表与 `plan/02` 勾选。
