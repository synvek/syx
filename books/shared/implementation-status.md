# SYX 语言特性实现状态

> **最近更新：** 2026-12-16 · SYX **0.6.0** · 活状态表（≤300 行）。
> **双轨：** 特性矩阵（本表）与 book-doctest KPI 分开计。Book KPI：`books/language-guide` check **344/344 = 100%**（PR 闸 ≥**95%**，`parse_fail_approx=0`）。本表行状态不以 doctest 通过数抬分。
> **现行 ADR：** [`docs/adr/current.md`](../../docs/adr/current.md) · [`docs/adr/capabilities-summary.md`](../../docs/adr/capabilities-summary.md)
> **项目状态：** [`plan/01-project-status.md`](../../plan/01-project-status.md)（语料 KPI + book 闸）
> **历史账本（冻结）：** [`plan/archive/implementation-status-pre-p2-4-ledger.md`](../../plan/archive/implementation-status-pre-p2-4-ledger.md)
>
> 状态档位：**已实现** · **部分实现** · **计划中** · **未实现** · **GA**（已实现且有硬闸/parity）。
> **≠** 语言 GA；成熟度以 `plan/01` 语料为准，不以本表行数或 HostFn 数为据。

## 词法与基础

| 特性 | 状态 | 说明 |
|------|------|------|
| 标识符、关键字 | **已实现** | `syx-lexer` |
| 整型/浮点字面量与后缀 | **已实现** | `42i8`、`3.14f32` |
| 字符串字面量与插值 | **已实现** | `"Hello, \(name)!"` |
| 正则字面量 | **已实现** | `/pattern/` |
| 块注释嵌套 | **已实现** | `/* … */` |
| 行注释 | **已实现** | `//` |

## 类型系统

| 特性 | 状态 | 说明 |
|------|------|------|
| 固定宽度整数 Int8–Int64、UInt8–UInt64 | **已实现** | |
| Int128 / UInt128 | **已实现** | Ladder 38 · `42i128` / `0xFFu128` |
| SIMD2/4/8/16\<T\> | **已实现** | 语言面 GA；WASM guest-v11 零 scratch；SIMD16 extract/replace MVP（Ladder 125）；Min/Max 继承 |
| 平台 Int / UInt | **已实现** | 64 位 host → Int64 |
| Float32/Float64、Float/Double | **已实现** | |
| Bool、String、Void | **已实现** | |
| 内置类型可读 facade（Core Authority） | **已实现** | Ladder 44+ · `packages/core/builtins/**` + `@builtin` |
| 数值 static Host（`__syx_i8_min` 等） | **已实现** | Ladder 45 · per-type Host + manifest `host_ops` |
| 协议 witness Core 化（hash/description/debugDescription） | **已实现** | Ladder 46 · extension-only → Host |
| 集合 HOF Host（`__syx_array_map` 等） | **已实现** | Ladder 46 · Core extension |
| BigInt MVP | **已实现** | Ladder 46 · `__syx_bigint_*` + Core |
| Result 代数（final class） | **已实现** | Ladder 46+ · static ok/err/isOk |
| `Array<T>` 强类型（禁止裸 Array） | **已实现** | Ladder 60 · IO 字节流 `Array<UInt8>` |
| `Dictionary<K,V> where K: Hashable` | **已实现** | Ladder 60 · 键 witness hash+eq |
| `_Builtin` / manifest v2 | **已实现** | Ladder 44–45 · `entries[]` + kind / host_ops / auto_conformance |
| Optional `T?`、nil | **已实现** | |
| `Array<T>`、Set、Dictionary、Object | **已实现** | 裸 `Array` 已删除 |
| Result 泛型 | **已实现** | Ladder 21–23 |
| 引用类型 `&T` / `&mut T` | **部分实现** | borrow regions v8 · **SE-0461 默认 on（Ladder 72）** |
| 生命周期 `'a` | **部分实现** | S017 |
| `some Protocol` / `any Protocol` | **已实现** | witness 表 |
| 类型嵌套 | **部分实现** | 有限 parser 支持 |
| 类型别名 `typealias` | **已实现** | Ladder 40 GA 默认 on |

## 字符串

| 特性 | 状态 | 说明 |
|------|------|------|
| UTF-8 存储 | **已实现** | Rust String 后端 |
| `.length`（字素簇计数） | **已实现** | Ladder 84 · grapheme；ADR-226 三视图默认字符模型 |
| `for-in` 遍历 | **已实现** | ADR-226：元素为 grapheme `Character`（≠ 标量） |
| Unicode scalar 视图 | **已实现** | ADR-226 · `unicodeScalarCount` / `unicodeScalars` |
| UTF-8 bytes 视图 | **已实现** | ADR-226 · `utf8Count` / `utf8Bytes`（`Array<Int>`） |
| Character 类型 | **部分实现** | P139 distinct + ADR-226 `isSingleScalar` 按 scalar；≠ Index GA |
| `s[i]` 下标 | **已实现** | Int grapheme offset；**O(n)** 随机访问（ADR-227 / `M2-S2-02` 已钉；≠ opaque Index） |
| split/trim/substring 等方法 | **已实现** | `STRING_METHODS`；substring 为 grapheme 索引 |

## 集合

| 特性 | 状态 | 说明 |
|------|------|------|
| 数组字面量 `[1,2,3]` | **已实现** | |
| `arr[i]` 下标 | **已实现** | `ArrayGet` |
| Set、Dictionary | **已实现** | |
| map/filter/reduce HOF | **已实现** | 闭包参数 |
| 用户自定义 Sequence/Iterator | **已实现** | Ladder 71 · custom class for-in 三端 strict（VM / unified MIR / WASM） |

## 控制流

| 特性 | 状态 | 说明 |
|------|------|------|
| if / else（条件括号可选） | **已实现** | |
| while / repeat while（条件括号可选） | **已实现** | |
| for-in | **已实现** | Array、String、Range |
| for await in | **已实现** | async sequence |
| break / continue | **已实现** | |
| switch / case / default | **已实现** | |
| switch where 守卫 | **已实现** | |
| if case / if let / guard let | **已实现** | |

## 函数与闭包

| 特性 | 状态 | 说明 |
|------|------|------|
| func 声明 | **已实现** | |
| 命名参数 | **已实现** | |
| throws / try/catch | **已实现** | |
| requires Pure / IO | **部分实现** | MVP |
| 闭包 `{ x in … }` | **已实现** | 捕获 |
| async func / await | **已实现** | |
| async let | **已实现** | desugar detach+join |

## 类型声明

| 特性 | 状态 | 说明 |
|------|------|------|
| struct | **已实现** | |
| class | **已实现** | 引用语义 MVP |
| data class | **部分实现** | `@Equatable`/`@Hashable`/`@Codable` L1（Ladder 50–52）；无 Swift 式 copy |
| final class | **已实现** | Ladder 60 · 替代 `sealed`；exhaustiveness MVP |
| enum（含关联值） | **已实现** | |
| actor | **已实现** | |
| protocol | **部分实现** | witness 分发 |
| extension | **部分实现** | 方法为主 |
| global actor | **已实现** | |
| init | **已实现** | |
| deinit | **部分实现** | P103 weak ARC deinit MVP；struct deinit / reflect witness 债务 P104 |
| 继承 | **GA** | `class Derived: Base` + 必填 `override`；vtable MVP + `super`（S051–S055） |
| 计算属性 | **部分实现** | extension 有限 |
| 下标 subscript 声明 | **部分实现** | Ladder 40/41 get/set MVP |
| 属性观察器 willSet/didSet | **GA** | stored property hooks；`oldValue`/`newValue` Ladder 65 |
| 自定义运算符 `operator func` | **GA** | 内置重载 hard error S041–S048；三后端 parity |

## 泛型与协议

| 特性 | 状态 | 说明 |
|------|------|------|
| 函数/类型泛型 | **已实现** | 单态化 |
| where 子句 | **已实现** | |
| 协议关联类型 | **部分实现** | S012 |
| 协议默认实现 | **已实现** | |
| Equatable/Hashable 等内置协议 | **部分实现** | 内置类型自动；用户 `data class` + `@Equatable`/`@Hashable` L1 |
| Comparable 协议 | **GA** | Ladder 69 · `compare(other: Self) -> Int` + S057 + witness sort codegen + LLVM ArrSorted |

## 并发

| 特性 | 状态 | 说明 |
|------|------|------|
| Task / Task.detached | **已实现** | Ladder 133 · `Concurrency.setWorkerCount` / `workerCount` 可配 worker 数 MVP |
| TaskGroup | **已实现** | |
| actor 隔离 | **已实现** | Ladder 133 · `Concurrency.setMaxActors` / `maxActors` + `setMailboxCapacity` / `mailboxCapacity` 有界 mailbox MVP |
| GlobalActor / @MainActor | **已实现** | |
| Sendable / sending | **已实现** | Ladder 60 · strict 模式 **C003** E2E（`concurrency.rs`） |
| channel / select | **已实现** | |
| distributed actor | **部分实现** | MVP spike |

## 宏

| 特性 | 状态 | 说明 |
|------|------|------|
| `#assert` `#if` `#for` 等 freestanding | **GA** | `syx-macro` builtin；角色错位 → **E003**（M9 继承） |
| `#stringify(expr)` / `#compileTime` | **GA** | builtin pass 硬化（M9 继承） |
| 用户 `#macro` + 卫生 v2/v3/v4 | **部分实现** | Ladder 40 MVP + Ladder 50 `MacroParamId`；Ladder 130 表达式位 token/ident/literal MVP；Ladder 131 声明位参数替换 MVP（`macro-token-v2:decl-param-subst-mvp`）；Ladder 132 声明位卫生 MVP（`macro-token-v3:decl-hygiene-mvp`）；Ladder 133 语句位 token subst MVP（`macro-token-v4:stmt-token-subst-mvp`）；完整 token 语法宏 **134+** |
| `@attached` 真 AST | **部分实现** | Ladder 50 `parse_fragment`；conformance 未知协议不得静默忽略（M9） |
| `@Equatable` / `@Hashable` / `@Codable` L1 | **GA** | stored `data class` only |
| `@Codable` L2（enum + generic witness） | **部分实现** | Ladder 129 associated-value enum 全自动合成 **GA**；泛型关联值全集 / 任意嵌套 / coding keys DSL **131+** |
| `#externalMacro` plugin-prod | **部分实现** | cdylib JSON 生产路径；默认 reexec-only（≠ OS sandbox）；`SYX_MACRO_SECCOMP` → `seccomp-label-unwired` |
| `@propertyWrapper` | **已实现** | Ladder 40 GA |
| `@resultBuilder` | **GA** | engine 固定点管线第六 pass；`buildOptional` + multi-stmt |
| 宏包 `[macros].exports` | **GA** | Ladder 120 schema 与 `SyxManifest` 对齐 |
| `@Service` / `@Component` + `@Inject` ctor + 字段 `@Autowired` | **GA** | Ladder 125 Service DI v6：多包扫描 + 真实 ctor/field inject · 基类型/协议型多态 inject · 字段 `@Qualifier` 元数据 · `@Primary`；M14 Qualifier/Primary/Profile · `Di.withRequest` · request/prototype scope 继承 |
| `@Around` 方法拦截 MVP | **部分实现** | 仅 `@Service`/`@Component` 实例方法 delegate 包装 + 窄 hook；可与 `@Pointcut` 方法名绑定（指纹 `macro-service-v11:pointcut-name-mvp`）；Ladder 132 `@Before`/`@After` pointcut 字符串绑定（`macro-service-v13:before-after-pointcut-bind-mvp`）；Ladder 133 `@Pointcut("within(Type)")` 类型名模式（`macro-service-v14:pointcut-within-name-mvp`）；**非**完整 AspectJ / 切面类 |
| `@Pointcut` 方法名 MVP | **部分实现** | Ladder 130 `@Pointcut("Type.method")` 窄字符串模式（指纹 `macro-service-v11:pointcut-name-mvp`）；Ladder 131 `execution(* T.m(..))` 名模式（`macro-service-v12:pointcut-execution-name-mvp`）；Ladder 133 `within(Type)` 类型名模式（`macro-service-v14:pointcut-within-name-mvp`）；完整 AspectJ → **134+** |
| 完整 token 语法宏 / 完整 AspectJ AOP / 完整 Spring | **未实现** | Ladder 133 已交付 stmt-token MVP + within(Type) MVP + M22 继承；完整面 → **134+** |

## 运行时扩展（Host 插件）

| 特性 | 状态 | 说明 |
|------|------|------|
| 静态 `HostFnId` 注册 | **已实现** | 维护者路径；见 `plan/topics/hostfn-extension.md` |
| dlopen 插件（opt-in） | **部分实现** | Ladder 49+ `syx-host-plugin`、`SYX_HOST_PLUGIN_PATH` |
| 编译期 `plugin.json` + lock | **部分实现** | `syx-plugin-lock.json`、H002 |
| ed25519 插件验签 | **部分实现** | Ladder 50–51 `SYX_HOST_PLUGIN_VERIFY` |
| Embed 插件路径 | **部分实现** | Ladder 51 `syx_embed_v2_set_plugin_paths` |

## 内存与安全

| 特性 | 状态 | 说明 |
|------|------|------|
| ARC | **已实现** | Ladder 73 · class `ObjectRef` retain/release；VM + WASM tier-2D + Native LLVM 直发 |
| GC（VM） | **已实现** | Ladder 73 · mark-sweep `GcCollect` + `collect_global` 对齐 |
| GC（WASM/native 统一） | **已实现** | Ladder 75 · ManagedHeap v4 compact + HeapSlot Array/String 统一；mark-sweep + slide compact |
| Native LLVM exec_op | **已实现** | Ladder 74 · tier-3 直发；`llvm_ir_exec_op_count==0` CI hard |
| Native inkwell IR | **已实现** | Ladder 75 · inkwell default on；`SYX_LLVM_TEXT_EMIT=1` opt-in |
| Native multi-module link | **已实现** | Ladder 75 · `build_native_executable` deps project GA |
| 跨模块 Actor | **已实现** | Ladder 74 · `public actor` 导出 + actor_cluster v2 四端 stdout hard |
| 借用检查 | **部分实现** | Ladder 74 · SE-0461 + async/actor 子集；`borrow_phase74_heap` compile-fail fixtures |
| 工具链 `target/cache` 增量编译 | **已实现** | `syx-cache-v105`（Ladder 133；相对 v104 全量失效） |
| Registry lock v11 | **已实现** | Ladder 77 · plugin_unload_epoch + marketplace_cdn_base + farm_queue_url |
| Heap v6 host materialize | **已实现** | Ladder 77 · VM ArraySet/Dict + `materialize_array`/`materialize_dict` |
| inkwell llvm Module | **已实现** | Ladder 77 · `emit_inkwell_llvm_module` + `llvm_inkwell_phase77_llvm_ready` |
| RT full-tier direct | **已实现** | Ladder 77 · `rt_direct_exec` stack ops; main fixtures exec==0 |
| build.syb farm queue | **已实现** | Ladder 77 · `farm_queue` target + `SYX_BUILD_FARM_QUEUE` |
| 泛型特化反射 | **部分实现** | Ladder 77 · `reflect_specialization` MVP |
| Borrow 机器证明义务 | **部分实现** | Ladder 77 · obligation JSON export + replay CI |
| Registry lock v10 | **已实现** | Ladder 76 · multi-region CDN + cache_remote_nodes |
| 分布式 cache push | **已实现** | Ladder 76 · `push_cache_remote` + `SYX_CACHE_REMOTE_NODES` |
| VM HeapSlot parity | **已实现** | Ladder 76 · VM ArrayBuild/HeapCompact slot-backed |
| inkwell crate IR | **已实现** | Ladder 76 · `emit_inkwell_crate_module` + optional `inkwell` dep |
| Crypto（`import Crypto`） | **已实现** | Ladder 38 · SHA-256/512、HMAC；embed soft HTTP-deny flag S021（≠ OS isolation） |
| 访问控制 public/internal/private/fileprivate | **已实现** | S005 跨模块；fileprivate 同文件 |
| `build.syb` Task DAG 执行器 | **部分实现** | Ladder 65 · mir/wasm/native/link/test runner MVP；Ladder 66 LSP cycle/unknown 诊断 |
| WASM AOT tier-1 直发 | **已实现** | Ladder 65–69 · hot_loop ≥95%；strict matrix ≥99% |
| WASM AOT tier-2A guest 直发 | **已实现** | Ladder 68–69 · ObjectGet/ArraySet/ValueEq/RefEq/CallWitness/ArrSorted |
| WASM AOT tier-2B guest 直发 | **已实现** | Ladder 69 · MakeClosure/CallClosure/AwaitPoll/Suspend guest direct |
| WASM AOT tier-2C guest 直发 | **GA** | Ladder 70 · ActorCall/Send/Register + TaskSpawn/Join + BeginTry/Catch guest direct |
| WASM AOT SIMD128 guest 直发 | **GA** | guest-v16 · SIMD16 i8x16 ne MVP（Ladder 133）；Not/neg/abs/umin/umax/load/store/shuffle/sat/compare/extract-replace 继承；SIMD16 全集 → **134+** |
| Native LLVM tier-2 emit | **已实现** | Ladder 71 · tier-2A/B/C 全矩阵 yes（DictGet/Iterator/tier-2C 直发 + strict parity） |
| VM JIT tier-2 (Cranelift) | **切片已实现** | ADR-140 / J0–J12 · 堆桥 Object/Dict + Array/Int Host；**默认 on** + demo allowlist；iterator/Set/async 仍 deopt；`SYX_JIT_TIER2=0` / `--no-jit` 逃生；≠ 全 MirOp / ≠ wasm JIT · [jit-default-on-gate](../../docs/lang/jit-default-on-gate.md) |
| 浏览器编译器 `syx-compiler-wasm` | **GA** | Ladder 72 · prelude v3 hash parity + Playwright chromium/firefox/webkit stdout hard |
| Registry publish→install→run | **部分实现** | Ladder 70 lock v9 CDN mirror + signed E2E + Windows `.dll` stdout hard |


## 平台与运行时（当前）

| 特性 | 状态 | 说明 |
|------|------|------|
| SynUI v2 host 桥（`packages/ui`） | **部分实现** | Ladder 133 SynUI v10（部分 GA）：stack · scrollView Signal bind · Web/Mobile 布局加深；v9 继承（image Signal bind · divider · Web/Mobile 控件加深 · textArea/list bind · spacer）；**非**全控件 / Web/Mobile language 全集 → **134+** |
| `packages/os` 运行时查询 | **部分实现** | Ladder 133–136 · `Os.cpuCount` / `memoryTotal` / `memoryAvailable` / `userName` / `homeDir` / `hostname` / `uptimeMs` MVP；**非**完整 sysinfo / disk / network / cgroup → **137+** |
| 旧 syx-gui / egui / skia OT 栈 | **已退役** | Ladder 124 起由 SynUI path-dep 替换；不得双栈冒充 SynUI GA |
| Farm pkcs11-so adapter / multi-slot | **部分实现** | Ladder 133 · hsm-multi-slot MVP（`farm-lease-token-v16`）；pkcs11-`.so` adapter + digest-streaming / sign-verify 继承 |
| Dist multi-PoP / epoch persist | **部分实现** | Ladder 133 · peer-announce-epoch-persist MVP（`dist-cdn-bgp-v16`）；multi-PoP / multi-region mesh / conflict-epoch 继承 |
| Native LLVM sole backend | **GA** | Cranelift 已移除；CLI 默认 `--backend=llvm` |

## 模块

| 特性 | 状态 | 说明 |
|------|------|------|
| import | **已实现** | |
| IO 文本 File API | **已实现** | Ladder 37 |
| IO 二进制 readBytes/writeBytes + FileHandle | **已实现** | Ladder 60 · `Array<UInt8>` · `stdlib.rs` |
| 跨模块 qualified 调用（deps） | **已实现** | `examples/deps` · `local_math.add` → 42 |
| syx.toml 依赖 | **已实现** | `syx-pkg` |
| 插件 manifest / lock | **部分实现** | Ladder 49+ `[plugins]`、`syx-plugin-lock.json` |
| Codable/JSON | **部分实现** | `@Codable` L1 + `JSON.encode` Host；泛型 enum Ladder 53+ |

## Swift 对标缺口

| 特性 | 状态 |
|------|------|
| 结果构建器 @resultBuilder | **GA** | Ladder 119 engine 管线；`buildOptional` + multi-stmt |
| 完整 `as`/`as!`/`as?` 类型转换 | **部分实现** | `as?` MVP |
| 泛型特化反射 | **未实现** |
| 属性观察器 willSet/didSet | **GA** |
| 插件热卸载 | **未实现** |

---

参见：[语言指南附录 A](../language-guide/appendix-a-implementation-matrix.md) · [语言参考附录](../language-reference/appendix-implementation-matrix.md)
