# SYX 项目现状分析与改进增强方案

> **活规划 SSOT（已据此重写）：** [`01-project-status.md`](01-project-status.md) · [`02-improvement-roadmap.md`](02-improvement-roadmap.md)  
> 分析基线：提交 `7b0e1a8`（2026-10-30，workspace 版本 `0.1.3`），**Linux x86_64**，Rust release 构建（默认 feature，未开启 `full-native`）。  
> 本文所有数字均来自该环境下的实测或静态统计，复现命令见[附录 A](#附录-a复现命令)。  
> **本机（Darwin arm64）差异与复测原则见 `01` §8**；问题分类与阶段划分沿用本文，具体数字以当前平台复测更新活 SSOT。

---

## 1. 结论摘要

SYX 已经搭起了一套**广度惊人**的工具链：词法 → 语法 → 语义 → MIR，配四个执行后端（VM / MIR 解释器 / LLVM 原生 / Wasm），外加 LSP、格式化、lint、调试器、包管理、宏、插件、REPL、文档站和三套编辑器扩展，约 **22.8 万行** Rust 源码与 **11.6 万行** 测试代码。

但实测表明，项目当前的主要矛盾不是"功能不够多"，而是**核心可信度不足**：

| 维度 | 实测结果 |
|------|----------|
| 公开仓库能否跑通测试 | **不能**。`lang` 测试套件因 `include_str!` 引用已 gitignore 的 `plan/` 目录而编译失败（全仓 285 处） |
| 原生后端（默认构建） | `hello.sy` 编译"成功"，运行即**段错误**（exit 139） |
| Wasm 后端 | `hello.sy` 生成的模块**无法通过 wasmtime 校验** |
| 语言指南代码块 | 365 个中仅 **102 个（28%）** 通过 `syx check`；167 个连**解析都过不了** |
| 最简泛型函数 | `func id<T>(x: T) -> T` 运行报 `Unknown function 'id_Int64'` |
| `let` 不可变性 | `let a = [1, 2]; a.append(3)` 被接受，输出 `3` |
| 文档链接 | 4468 个相对链接中 **1270 个（28%）断链** |
| 源码中的过程治理代码 | 237 个 `*_inventory` 函数、2162 行 "Always `true/false`" 注释、311 个 `*_FINGERPRINT` 常量 |

**核心建议**：在接下来的 1～2 个版本周期内**冻结新功能面**，把精力集中在"公开仓库自洽 → 语言核心正确 → 文档即测试 → 架构收敛"这四件事上。具体分期见[第 5 节](#5-改进与增强方案分阶段路线图)。

---

## 2. 项目概况

### 2.1 规模

| 项 | 数值 |
|----|------|
| Crate 数 | 37（`crates/*`） |
| Rust 源码（`src/`） | ≈ 227,843 行 |
| Rust 测试（`tests/`） | ≈ 126,000 行（其中 `syx-driver/tests` 116,733 行） |
| `#[test]` 数量 | driver ≈ 4,779，LSP ≈ 3,170 |
| `.sy` 文件 | 2,177（crates 内 fixtures 1,971，packages 94，examples 50，tutorial 33） |
| 标准库 `.sy` | 11,492 行（`packages/`，21 个包） |
| Markdown 文档 | 426 个（`docs/gates` + `docs/lang` 共 226 个为过程/闸门文档） |
| 提交历史 | 45 次提交（历史已压缩） |

### 2.2 体量最大的源文件

| 文件 | 行数 / 大小 |
|------|-------------|
| `crates/syx-mir/src/lib.rs` | 21,388 行 / 906 KB |
| `crates/syx-driver/src/lib.rs` | 12,140 行 / 478 KB |
| `crates/syx-rt/src/gate_b09_gc_narrative.rs` | 7,851 行 / 432 KB |
| `crates/syx-semantic/src/lib.rs` | 8,183 行 / 333 KB |
| `crates/syx-driver/src/farm_lease_auth.rs` | 6,693 行 / 245 KB |

### 2.3 架构

```
.sy → syx-lexer → syx-parser → syx-frontend(宏展开/desugar/meta/async)
     → syx-semantic → syx-mono → syx-mir
                                   ├→ syx-codegen → syx-vm        （syx run，默认）
                                   ├→ syx-mir-run                 （MIR 解释器）
                                   ├→ syx-llvm + syx-lld + syx-rt （--native）
                                   └→ syx-wasm-emit + syx-wasm-run（--wasm）
旁路：syx-cst + syx-fmt（格式化，第二套解析器）、syx-lsp、syx-lint、syx-debug、syx-pkg、syx-host-plugin、syx-gui
```

项目自身的 ADR 文档承认：VM 字节码仍由 AST 直接生成（"B-01 AST codegen migration still unmet"，"B-02 dual-track retired still `[~]`"），因此 **VM 与 LLVM/Wasm 实际上走的是两条不同的降级路径**。

### 2.4 CLI 能力

`build / run / check / test / install / format / lint / debug / repl / add / update / publish / init / doc / emit / lsp / plugin / doctor` 齐全。

---

## 3. 优势

1. **工具链完整度高**：从 LSP、格式化到 `init` 模板、`syx test`，开发者需要的入口都有，而且大多能跑。`syx test examples/test_demo.sy`、`syx format`、`syx init` 实测可用。
2. **VM 路径基本可用**：`examples/` 下的 20 个单文件示例中，14 个能在 VM 上直接运行；另有 GUI（需 opt-in）、长驻服务器和 `syx test` 专用示例各 1 个，真正失败的只有 3 个（见附录 B）。
3. **"诚实失败"理念正确**：`capabilities-summary.md`、`host_fn_capabilities.toml` 和 fail-closed 原则（未实现必须报错，禁止静默成功）是很好的工程价值观，问题在于执行层面没有落地（见 4.1.2）。
4. **Swift 风格的语言愿景清晰**：books 体系（语言指南 34 章 + 参考手册 + 库指南）结构完整，为后续"文档驱动开发"提供了现成的规格说明。
5. **跨平台投入充分**：Windows MSVC / macOS / Linux 的原生构建、vendored LLD、`llvm-sys` 补丁、VS Code 扩展发布流水线都已打通。

---

## 4. 关键问题

按严重度分为 **P0（阻断可信度）/ P1（阻碍演进）/ P2（体验与卫生）**。

### 4.1 P0：阻断可信度

#### 4.1.1 公开仓库无法自洽构建测试

`dual-repo.md` 第 4 条规定"公开仓库默认的 `cargo test` / `cargo build` 不得依赖私有检出"，但实际情况是：

- `cargo test -p syx-driver --test lang` **编译失败**，报 14 个错误，例如：

```29:29:crates/syx-driver/tests/lang/language_complete_nongoal.rs
    let roadmap = include_str!("../../../../plan/archive/roadmap-m0-m4-task-list.md");
```

- 全仓共 **285 处** `include_str!("…/plan/…")`，分布在 driver 的 `native`（118）、`stdlib`（74）、`concurrency`（21）、`observability`、`lang`、`security`、`evergreen` 等测试套件，以及 `syx-lsp` 的 8 个 `lsp_phase13x_real.rs` 和 `syx-rt` 的 2 个 gate 文件中。
- `syx-vm` 通过 `path = "../../../synui/crates/synui"` 依赖兄弟仓库 `synui`。即使是 optional 依赖，Cargo 在解析阶段也需要读取它的清单；CI 每个 job 都要先 `git clone synui`（拉取 HEAD，未锁定版本），README 却没有提到这一点。
- `Cargo.lock` 被 `.gitignore` 忽略。对于发布二进制的项目，这会导致构建不可复现（`test.txt` 中的 CI 日志显示每次都 "Locking 961 packages to highest compatible versions"）。

**影响**：外部贡献者无法验证自己的改动；CI 结果与本地结果不一致；"测试数量 4,779"这一指标在公开仓库里不成立。

#### 4.1.2 原生与 Wasm 后端在最简程序上失败

| 程序 | `syx run`（VM） | `syx build --native`（默认构建） | `syx run --wasm` |
|------|-----------------|----------------------------------|------------------|
| `hello.sy` | ✅ | 构建输出 "Built native executable … (llvm)"，**运行段错误** | ❌ `type mismatch: values remaining on stack at end of block` |
| `for` 循环求和 | ✅ | **段错误** | — |
| `fib(30)` | ✅（5.4 s） | **段错误** | ❌ 同上 |

已排除沙箱因素（在非沙箱环境重跑，结果相同）。README 说明完整原生链路需要 `--features full-native`；但**未开启该 feature 时，CLI 仍然报告构建成功并产出 28 MB 的可执行文件，运行即崩溃**，这直接违背了项目自己的 fail-closed 原则。与此同时，`appendix-a-implementation-matrix.md` 把 Native 与 WASM 都标为 **GA**。

#### 4.1.3 文档与实现严重脱节

把 `books/language-guide/*.md` 中全部 365 个 `sy/swift` 代码块抽出来逐一执行 `syx check`：

| 结果 | 数量 |
|------|------|
| 通过 | 102（28%） |
| 解析失败 `P001` / `L001` | 167（46%） |
| 未定义标识符 `S002`（多为片段，可接受） | 43 |
| 其他语义/模块错误 | 53 |

解析失败最多的章节是闭包（16）、枚举（13）、控制流（13）、协议（12）、泛型（10）。根因在解析器层面，以 struct 为例：

```1282:1297:crates/syx-parser/src/lib.rs
    fn parse_struct(&mut self, access: AccessLevel) -> SyxResult<Decl> {
        let start = self.advance().span;
        let name = self.consume_identifier("Expected struct name")?;
        self.consume(TokenKind::LBrace, "Expected '{' after struct name")?;
        let mut fields = Vec::new();
        while !self.check(TokenKind::RBrace) && !self.is_at_end() {
            self.skip_newlines();
            if self.check(TokenKind::RBrace) {
                break;
            }
            let field = self.consume_identifier("Expected field name")?;
            self.consume(TokenKind::Colon, "Expected ':' after field name")?;
            let ty = self.parse_type()?;
            fields.push((field, ty));
            self.skip_newlines();
        }
```

也就是说，`struct` 只能是 `name: Type` 的纯字段记录：不支持 `var`/`let`、方法、`mutating`、泛型参数、协议遵循，也**没有成员逐一构造器**（`P(x: 1)` 报 `Undefined function 'P'`）。而语言指南第 10 章教的正是：

```swift
struct Counter {
    var value: Int = 0
    mutating func increment() { value = value + 1 }
}
```

其他确认过的偏差：

| 书中写法 | 实现 |
|----------|------|
| `enum E { case ok(Int) }` | 只接受 `ok(code: Int)`，不支持 `case` 关键字和无标签关联值 |
| `func f<T: Comparable>(…)` | 报 `Expected '>' after type parameters`，只支持 `where T: …` |
| `nums.map { $0 * 2 }` | 词法错误 `Unexpected character '$'`（书中标为"部分实现"） |
| `enum E: Error { … }` | 报 `Expected '{' after enum name` |
| `struct Sq: Shape { … }` | 不支持 |

#### 4.1.4 基础语义缺陷

| 用例 | 期望（Swift 语义） | 实际 |
|------|--------------------|------|
| `func id<T>(x: T) -> T`，调用 `id(x: 3)` | 输出 `3` | `[C020] Unknown function 'id_Int64'`（单态化与代码生成之间的符号不一致，且报错**没有源码位置**） |
| `let a = [1, 2]; a.append(3)` | 编译错误 | 接受并输出 `3`（`let` 只禁止重新赋值，不禁止变更方法）。`examples/class_demo.sy` 第 31 行本身就依赖这个行为 |
| `Int.max + 1` | 运行时 trap | 静默回绕为 `-9223372036854775808` |
| 一个文件中有多个错误 | 报告全部错误 | 只报告第一个（解析器使用 `?` 直接返回，没有错误恢复；语义分析同理） |

### 4.2 P1：阻碍演进

#### 4.2.1 过程治理代码混入产品源码

项目采用"窗口（W###）/ 闸门（gate）/ 指纹（fingerprint）"的推进方式，这本身没有问题，但其产物大量进入了**会被编译进产品的 `src/`**：

| 指标 | 数量 |
|------|------|
| `fn *_inventory()` 函数 | 237 |
| `/// Always \`true\`/\`false\`` 注释行 | 2,162 |
| `*_FINGERPRINT` 常量 | 311（分布在 115 个非测试文件中） |
| `W###` 窗口号引用 | 6,853 |
| `Phase N` 引用 | 4,712 |
| 名称明显属于报告/闸门/叙事的源文件 | ≈ 10,400 行 |

典型例子：运行时 crate `syx-rt`（会链接进每个原生产物）里有一个 7,851 行的文件，内容是字段恒定的"盘点"结构体：

```1:27:crates/syx-rt/src/gate_b09_gc_narrative.rs
//! B-09 GC narrative thin inventory (W476 / ADR-820).
//!
//! Signs the three-layer heap honesty table (VM / WASM / Native) and the preferred
//! MirRuntime mark-sweep direction. Does **not** enable a unified heap product
//! switch, claim GC GA, or flip B-09 to `[x]`.

/// B-09 GC narrative thin inventory (W476 / ADR-820).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateB09GcNarrativeThinInventory {
    pub relational_inventory_overlap_ok: bool,
    /// Always `true` — VM / WASM / Native heap rows documented in policy + gc-parity.
    pub three_layer_heap_table_documented: bool,
    // ...
    /// Always `true` — W476 / ADR-820: B-09 GC narrative thin signed.
    pub b09_gc_narrative_thin_signed: bool,
}
```

解析器里也有同样的痕迹，例如 `SELECT_MIXED_TIMEOUT_FINGERPRINT` 这类常量。`syx doctor` 暴露了 27 个 `--*-report` 开关（`--farm-billing-report`、`--hsm-rotation-report`、`--dist-cdn-route-report` 等），面向的是项目管理，而不是语言用户。

**影响**：拉长编译时间、增大二进制体积；新贡献者难以区分"真实逻辑"与"进度签字"；修改一个真实行为可能牵动大量盘点代码。

#### 4.2.2 测试在验证"文本"而不是"行为"

| 反模式 | 数量 |
|--------|------|
| `include_str!` 读取编译器自身源码再断言 | 286 |
| `assert!(src.contains(...))` | 331 |
| 断言 `*_inventory()` / `*_fingerprint()` | 405 |
| 断言 manifest 的 `phase` / `version` 字面值 | 6 |

例如：

```33:46:crates/syx-driver/tests/lang/comparable.rs
#[test]
fn cache_v38_tag_in_driver() {
    let src = include_str!("../../src/lib.rs");
    assert!(src.contains("syx-cache-v38"));
}

#[test]
fn manifest_phase66() {
    let m: serde_json::Value =
        serde_json::from_str(syx_driver::embedded_std::internal_manifest_json()).unwrap();
    assert_eq!(m["phase"], 66);
    assert_eq!(m["version"], "44.0");
}
```

而当前 manifest 的实际值是 `phase: 139`、`version: "117.0"`。这类测试一方面会让重构寸步难行，另一方面又没有覆盖 4.1.3、4.1.4 中那些真正的语言缺陷（全部 fixtures 中**没有一个顶层 `struct` 用例**）。CI 还把"测试数量下限"（`--min-driver 2600 --min-lsp 3050`）当作门禁，进一步强化了"堆数量"的激励。

#### 4.2.3 双轨降级路径与巨型文件

- VM 走 AST → `syx-codegen` 字节码，LLVM/Wasm 走 MIR。同一份语义要维护两次，后端之间的差异（如 4.1.2）因此成为常态。
- 解析器有两套：`syx-parser`（编译用）和 `syx-cst`（格式化用，5,952 行），语法演进时需要双改。
- `syx-mir/src/lib.rs` 单文件 2.1 万行，`syx-driver/src/lib.rs` 1.2 万行，`syx-semantic/src/lib.rs` 8 千行，严重影响增量编译与代码审查。
- `syx-driver` 作为编译驱动，却包含 `farm_lease_auth.rs`（6,693 行）、`farm_billing_report.rs`、`hsm_rotation_report.rs`、`marketing_capabilities.rs` 等与编译无关的模块。

#### 4.2.4 诊断质量

- 只报告第一个错误（见 4.1.4）。
- 部分错误**没有文件与位置**：`[C020] Unknown function 'id_Int64'`、`[M001] Module 'URL' not found`、`[S003] Cannot assign to immutable 'n'`。
- 已依赖 `miette`（`fancy` feature），但没有使用源码片段和标签，输出只有一行文字。
- 内部名称泄漏给用户（`id_Int64` 是单态化后的符号名）。

#### 4.2.5 性能

| 场景 | 耗时 |
|------|------|
| `syx check hello.sy` | 0.94 s |
| `syx run hello.sy` | 0.96 s |
| `syx run --enable-std=false hello.sy` | 0.12 s |
| `fib(30)`（VM，约 135 万次调用） | 5.4 s（约 4 µs/次调用，比 CPython 慢一个数量级） |

约 **0.82 s 的固定开销来自每次调用都重新处理内嵌标准库**。这会直接拖慢 LSP、`syx test`、CI 和文档测试（本次 365 个代码块的 check 用了 328 s）。

### 4.3 P2：体验与工程卫生

1. **CI 只能手动触发**：`ci.yml` 的触发条件只有 `workflow_dispatch`，push 和 PR 都不会自动运行；`windows-smoke` job 里重复了 checkout / toolchain / cache 三个步骤。
2. **编译警告约 295 条**（Windows CI 日志），而 CI 的 Clippy 步骤使用了 `-D warnings`，两者无法同时成立。
3. **版本号体系混乱**：crate 版本 `0.1.3`；文档和 manifest 中是 "SYX 117.0 · Phase 139"；CLI 帮助里出现 "Cranelift removed in SYX 36.0"；CI 用 `grep '"phase": 139'` 当门禁。
4. **文档卫生**：1270 个断链，主要指向私有的 `plan/`（262）、`topics/`（274）、`native/`（251）、`lang/`（213）；426 个 md 中有 192 个包含窗口号或指纹；大量内部行话（"钉""窗""诚实 OUT""thin-open""first-slice"）对外部读者不可读。`README` 中"不要为 tip / 序词指纹增加公开 CI 钉子"这类表述也是如此。
5. **lint 误报**：对 `examples/class_demo.sy`，`syx lint` 把类属性 `var name: String` 报为"全局变量没有初始化器"（L007），把方法体内的 `print` 报为"顶层风格 print"（L012）。`syx-lint` 仅 226 行，看起来是按行匹配的启发式实现，没有基于 AST。
6. **示例腐化**：`io_demo.sy`（`import URL` 找不到）、`module_demo.sy`（`add_init` 未定义）、`task_demo.sy`（`sleep` 未定义）无法运行；仓库里没有任何机制保证示例持续可用。
7. **范围蔓延**：GUI（SynUI）、Farm/Dist、计费、HSM 轮换、CDN 路由、营销能力表与编译器核心放在同一个 workspace，挤占了语言核心的维护精力。
8. 仓库根目录有一个未跟踪的 84 KB CI 日志 `test.txt`，建议删除或加入 `.gitignore`。

---

## 5. 改进与增强方案（分阶段路线图）

总体原则：**先让"已宣称的"成为真的，再扩展新的。** 每个阶段都有可度量的退出条件（见第 6 节）。

### 阶段 0：止血与自洽（1～2 周）

目标：任何人 `git clone` 公开仓库后，都能 `cargo build && cargo test` 成功，CI 自动运行。

| # | 任务 | 说明 |
|---|------|------|
| 0.1 | 清除对 `plan/` 的编译期依赖 | 把 285 处 `include_str!("…/plan/…")` 对应的测试迁到私有仓库的 harness 中；公开仓库新增一个 CI 检查：`rg 'include_str!\(".*plan/' crates` 必须为空 |
| 0.2 | 解除对 `../synui` 的硬依赖 | 方案 A：改成 git 依赖并锁定 `rev`；方案 B：把 GUI 桥接移到独立 crate/仓库，只在 `gui-synui` feature 下引入 |
| 0.3 | 提交 `Cargo.lock` | 从 `.gitignore` 中移除，确保构建可复现 |
| 0.4 | CI 改为 `on: [push, pull_request]` | 保留 `workflow_dispatch`；合并 `windows-smoke` 中重复的步骤；去掉 `grep phase 139` 这类门禁 |
| 0.5 | 原生后端 fail-closed | 未开启 `full-native`（或缺少可用的 LLVM/链接器）时，`build --native` 必须报明确错误，不能产出会崩溃的可执行文件；在 CI 中加入 `hello` / `loop` / `fib` 的原生**运行**冒烟测试 |
| 0.6 | 修复 Wasm 模块校验错误 | 在 `syx-wasm-emit` 的输出后统一调用 `wasmparser::validate`，并把 `hello.sy` 加入 Wasm 冒烟测试 |
| 0.7 | 在修复之前更正能力矩阵 | `appendix-a` 中 Native/WASM 的 "GA" 改为如实状态 |
| 0.8 | 清零编译警告 | 先 `cargo fix`，再让 CI 的 `RUSTFLAGS=-D warnings` 真正生效 |

### 阶段 1：语言核心正确性（1～2 个月）

目标：书中教的核心语法能解析、能通过类型检查，并且在四个后端上行为一致。

**1.1 先做出语法决策（需要维护者拍板）**

书（Swift 风格）和实现（简化风格）只能保留一个作为规格。建议**以书为准，向 Swift 对齐**，理由是项目定位为"受 Swift 启发"，书的体系已经完整，并且 Swift 用户的迁移成本最低。可以把当前的简化写法（如 `ok(code: Int)`）保留为兼容语法，并给出弃用警告。

**1.2 解析器补齐（按书中失败数量排序）**

| 优先级 | 特性 |
|--------|------|
| 高 | `struct`：`var`/`let` 字段、默认值、方法、`mutating`、`init`、成员逐一构造器、协议遵循、泛型参数 |
| 高 | `enum`：`case` 关键字、无标签关联值、原始值类型（`enum E: Int`）、`: Error` 遵循、方法 |
| 高 | 泛型参数上的内联约束 `<T: P>`、`<T: P & Q>` |
| 高 | 闭包简写 `$0`/`$1`、单表达式隐式返回 |
| 中 | `protocol` 的完整声明形式与 `extension` 遵循 |
| 中 | 字典字面量（书中 11 处报 `Expected ':' after dictionary key`）、`switch` 的 `case` 模式 |

**1.3 语义正确性**

- 修复泛型单态化与代码生成之间的符号不一致（`id_Int64`），并为泛型函数、泛型类型、带约束泛型建立四后端一致性测试。
- 值语义与可变性：`let` 绑定上禁止调用 `mutating` 方法（包括 `Array.append` 等内置方法）；明确 struct 的值拷贝语义（`var q = p; q.x = 9` 不能影响 `p`）。同步修正 `examples/class_demo.sy`。
- 整数溢出默认 trap，另外提供 `&+`/`&-`/`&*` 回绕运算符（书中第 30 章已有描述）。
- 错误恢复：解析器采用同步点恢复（在 `}`、换行、声明关键字处重新同步），语义分析收集全部错误，单次运行最多报告 N 个（例如 20 个）。

**1.4 "文档即测试"（本阶段最重要的基础设施）**

- 为 books 的代码块引入标注约定：`sy` 表示必须能运行；`sy,check` 表示只需通过检查；`sy,fragment` 跳过；`sy,error=S004` 表示必须报指定错误；`sy,output` 块用于比对运行输出。
- 新增 `syx doctest books/` 子命令（或在 `syx test` 中加入 `--doc` 选项），并在 CI 中执行。
- 同样的机制应用到 `examples/`：每个示例都必须有期望输出，并在 CI 中跑 VM / native / wasm 三个后端。
- 以 **"书中代码块通过率"** 作为语言完成度的主 KPI，取代"测试数量下限"。

### 阶段 2：架构收敛与精简（2～3 个月，可与阶段 1 后半段并行）

| # | 任务 | 说明 |
|---|------|------|
| 2.1 | 移出过程治理代码 | 把 `*_inventory`、`*_FINGERPRINT`、`gate_*`、`*_report.rs`、`lang_props_v*.rs` 从 `src/` 中移除。仍有价值的状态改为由 `capabilities.toml` 加行为测试**生成**；进度签字留在私有仓库。预计可删除 1～2 万行代码 |
| 2.2 | 测试改为行为驱动 | 删除 `include_str!(src) + contains` 一类的测试；新测试统一采用 "`.sy` fixture + 期望输出/期望诊断" 的快照形式（可用 `insta` 或自建 `// expect:` 注释约定），由 harness 在四个后端上自动执行 |
| 2.3 | VM 迁移到 MIR | 完成 ADR 中 B-01/B-02 的目标：VM 字节码由 MIR 生成，退役 AST → 字节码路径。这样四个后端共享一份降级逻辑，差分测试（`tests/differential`）也才有意义 |
| 2.4 | 统一解析器 | 让 `syx-parser` 产出无损 CST（rowan 风格），AST 由 CST 派生；格式化器、LSP、lint 共用同一棵树，`syx-cst` 不再单独维护语法 |
| 2.5 | 拆分巨型文件 | `syx-mir/src/lib.rs` 按 IR 定义 / lowering / 编解码 / 验证拆分；`syx-driver` 按 pipeline / project / native / wasm / cli-support 拆分；`syx-semantic` 按名称解析 / 类型推断 / 协议遵循 / 可变性检查拆分 |
| 2.6 | 缩减 workspace 范围 | 把 Farm/Dist/计费/HSM/CDN 与 GUI 移出核心 workspace（独立仓库或 `experimental/` 目录，不参与默认构建）；`syx doctor` 只保留面向用户的健康检查 |
| 2.7 | 单一版本号 | 以 crate 的 semver（`0.x.y`）作为唯一对外版本；"Phase / 117.0" 只用于内部；manifest 中的版本由构建脚本从 `CARGO_PKG_VERSION` 注入 |

### 阶段 3：开发者体验与性能（持续进行）

**3.1 诊断**
- 所有诊断都必须携带 `Span`，在 CI 中加检查：没有位置的诊断视为缺陷。
- 使用 miette 的 `#[label]` 和 `#[help]` 输出源码片段与修复建议（"did you mean …"）。
- 隐藏内部符号名（如单态化后缀），以用户写的泛型形式展示。
- 补全 `appendix-b-diagnostic-index.md`，每个错误码配示例与解释，可提供 `syx explain S004`。

**3.2 性能**
- **标准库预编译缓存**：在构建期把内嵌标准库序列化成语义/MIR 快照（项目已有 `bincode`、`syx-cache-v1` 等基础），运行时直接加载或懒加载。目标是把 `hello` 的启动时间从 0.95 s 降到 0.15 s 以下，这也会直接改善 LSP 响应和测试速度。
- **VM 解释器**：先用 `perf` 剖析 `fib` 的热点（参数传递、`Value` 克隆、调用帧分配），然后考虑寄存器式字节码、小整数免装箱、内联缓存。目标 `fib(30)` < 0.5 s。
- 建立基准套件（`crates/syx-driver/benches` 已有 criterion 依赖），在 nightly CI 中追踪回归。

**3.3 工具**
- `syx-lint` 改为基于 AST/CST 实现，先消除 L007/L012 误报，再扩展规则。
- LSP：以"书中代码块在编辑器中零误报"为验收标准；补上重命名、签名帮助、内联类型提示。
- `syx init` 默认生成 VM 模板（当前默认是 native 模板，而 native 在默认构建下不可用）。

### 阶段 4：生态与语言增强（阶段 1～2 完成后）

1. **标准库稳定化**：为 `packages/` 中的每个包标注稳定性等级（stable / preview / experimental），stable 包要有 API 文档和 doctest；处理 `URL`、`sleep` 这类示例中用到但不存在的 API。
2. **包管理**：`syx add/update/publish` 配套一个最小注册表（可以先用 git + 索引仓库），加上锁文件和语义化版本解析（已依赖 `semver`）。
3. **语言增强候选**（按价值排序）：
   - 结构化并发：在已有 `async`/`Task`/`actor` 基础上完善取消、`TaskGroup` 与 `Sendable` 检查；
   - 完整的 `Sequence`/`Collection` 协议与迭代器，使 `for-in`、`map`/`filter` 对用户类型通用；
   - `some`/`any` 不透明与存在类型的完整语义；
   - 宏系统：在 M28 基础上提供卫生宏与稳定的宏 API，替代零散的 token 宏。
4. **发布与分发**：提供预编译二进制（含 `full-native`、LLVM 与 sysroot），让用户不必自行配置 `../llvm`；`syx doctor` 给出可执行的修复提示。

---

## 6. 度量指标与阶段退出条件

| 指标 | 当前 | 阶段 0 退出 | 阶段 1 退出 | 阶段 2/3 目标 |
|------|------|-------------|-------------|---------------|
| 公开仓库 `cargo test --workspace` | 编译失败 | ✅ 通过 | ✅ | ✅ |
| CI 自动触发 | 否 | 是 | 是 | 是 |
| 编译警告 | ≈ 295 | 0 | 0 | 0 |
| native / wasm 运行 `hello` | 段错误 / 校验失败 | 通过或明确报错 | 通过 | 通过 |
| 书中代码块通过率 | 28% | — | ≥ 85% | ≥ 95% |
| 书中代码块解析失败 | 167 | — | 0 | 0 |
| `examples/` 单文件示例可运行率（排除 GUI/服务器/测试专用） | 14/17 | 17/17 | 全部三后端 | 全部三后端 |
| 文档断链 | 1270 | < 300 | 0 | 0 |
| 源码中的 inventory/fingerprint | 237 / 311 | — | — | 0 / 0 |
| 源码 grep 类测试 | 331 | — | < 100 | 0 |
| `hello` 启动时间 | 0.95 s | — | — | < 0.15 s |
| VM `fib(30)` | 5.4 s | — | — | < 0.5 s |

---

## 7. 风险与取舍

- **冻结功能面的代价**：短期内不会有新的对外亮点。可以用"书中代码块通过率"的公开进度条作为对外叙事，它比功能清单更有说服力。
- **语法向 Swift 对齐会破坏现有 `.sy` 代码**：fixtures、packages、tools（`sgate`、`soga`）中约 2,000 个文件需要迁移。建议提供 `syx migrate` 自动改写，并保留一个版本周期的兼容语法。
- **删除治理代码会触及私有流程**：需要与私有仓库的 harness 同步调整。建议私有侧改为读取公开仓库的**生成物**（能力表、测试结果 JSON），而不是在公开源码中保留签字结构。
- **VM 迁移到 MIR 是大手术**：应以差分测试为安全网，按语言特性分批切换，每批都保持四后端一致。

---

## 附录 A：复现命令

```bash
# 1. 公开仓库测试自洽性
cargo test -p syx-driver --test lang --release        # 当前：14 个 include_str!(plan/...) 编译错误
rg -c 'include_str!\("[./]*plan/' crates | awk -F: '{s+=$2} END{print s}'   # 285

# 2. 后端冒烟
syx run examples/hello.sy                              # OK
syx build --native --release examples/hello.sy && ./examples/target/release/hello   # 段错误（默认构建）
syx run --wasm examples/hello.sy                       # wasm 校验失败

# 3. 语义探针
cat > /tmp/g.sy <<'EOF'
func id<T>(x: T) -> T { return x }
func main() { print(id(x: 3)) }
EOF
syx run /tmp/g.sy                                      # [C020] Unknown function 'id_Int64'

# 4. 书中代码块通过率（抽取 ```sy/```swift 代码块后逐个 syx check）
#    结果：365 个代码块中 102 个通过，167 个 P001/L001

# 5. 治理代码统计
rg -c 'fn \w+_inventory\b' crates --type rust | awk -F: '{s+=$2} END{print s}'      # 237
rg -c '/// Always `(true|false)`' crates --type rust | awk -F: '{s+=$2} END{print s}' # 2162
rg -c '_FINGERPRINT' crates --type rust | awk -F: '{s+=$2} END{print s}'             # 311

# 6. 启动开销
time syx run examples/hello.sy                         # ≈ 0.95 s
time syx run --enable-std=false examples/hello.sy      # ≈ 0.12 s
```

## 附录 B：单文件示例运行结果（VM，默认构建）

| 示例 | 结果 | 备注 |
|------|------|------|
| array / basic / class / collection / hello / hot_loop / httpclient / io_net / json / json_adv / log_fields / object / observability / operator | ✅ | |
| `gui_demo.sy` | ⚠️ | 需要 `--features gui-synui`（opt-in，属预期） |
| `httpserver_demo.sy` | — | 长驻服务，未计入 |
| `test_demo.sy` | ⚠️ | 应使用 `syx test`（通过，2 passed） |
| `io_demo.sy` | ❌ | `[M001] Module 'URL' not found` |
| `module_demo.sy` | ❌ | `[C020] Unknown function 'add_init'` |
| `task_demo.sy` | ❌ | `[C020] Unknown function 'sleep'` |
