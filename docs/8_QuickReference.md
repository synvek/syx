# SYX Language Quick Reference

[简体中文](./zh/8_QuickReference.zh-CN.md)

Syntax and standard-library cheat sheet for **`.sy` source authors**. Aligned with current `syx-parser` / `syx-semantic` capabilities; toolchain usage in [9_UsageGuide.md](./9_UsageGuide.md).

---

## Table of contents

1. [Type system](#type-system)
2. [Variables and entry point](#variables-and-entry-point)
3. [Control flow](#control-flow)
4. [Functions and access control](#functions-and-access-control)
5. [Modules](#modules)
6. [Strings](#strings)
7. [Arrays](#arrays)
8. [Error handling do/catch](#error-handling-docatch)
9. [Optional null safety](#optional-null-safety)
10. [Data class](#data-class)
11. [Extension](#extension)
12. [Sealed class and switch](#sealed-class-and-switch)
13. [Effects annotations](#effects-annotations)
14. [Standard library File / Directory / HTTP](#standard-library-file--directory--http)
15. [Async / await (MVP)](#async--await-mvp)
16. [Borrowing and macros (Ladder 7)](#borrowing-and-macros-ladder-7)
17. [CLI cheat sheet](#cli-cheat-sheet)
18. [Diagnostic codes](#diagnostic-codes)

---

## Type system

### Numeric types

| Type | Examples | Notes |
|------|------|------|
| `Int8` … `Int64` | `42i8`, `1000i64` | Fixed-width signed integers |
| `Int128` | `42i128` | 128-bit signed integer (Ladder 38) |
| `UInt8` … `UInt64` | `255u8` | Fixed-width unsigned integers |
| `UInt128` | `0xFFu128` | 128-bit unsigned integer (Ladder 38) |
| `SIMD4<Int32>`, etc. | `SIMD4.fromArray([1,2,3,4])` | Fixed-width SIMD vectors (Ladder 38) |
| **`Int`** | `42` | **Platform word** signed integer (64-bit host → `Int64`, 32-bit → `Int32`) |
| **`UInt`** | `100u` | **Platform word** unsigned integer |
| `Float32` / `Float` | `3.14f32` | 32-bit float |
| `Float64` / `Double` | `3.14` | 64-bit float (unsuffixed float literals default to `Double`) |

Unsuffixed integer literals default to platform **`Int`**. Explicit suffixes (e.g. `42i8`) pick fixed-width types.

### Basic and collection types

| Type | Examples | Notes |
|------|------|------|
| `Bool` | `true` / `false` | Boolean |
| `String` | `"hello"` | String |
| `Array<T>` | `[1, 2, 3]` | Dynamic array |
| `Set<T>` | `Set<Int>`, assign `[1,2,3]` to `Set` | Deduped set |
| `[K: V]` / `Dictionary<K,V>` | `["a": 1]`, `[String: Int]` | Static dictionary (MVP keys must be `String`) |
| `Object` | `let o: Object = { "k": v }` | Dynamic heterogeneous bag (annotation required; unannotated dict → `Dictionary`) |
| `T?` | `nil` / `42` | Optional type |
| `Void` | — | No return value |

**Type annotations:** `let x: Int = 10`, `let m: [String: Int] = ["a": 1]`, `let s: Set<Int> = [1, 2, 3]`

> **Note:** SYX uses the `func` keyword and built-in `print()`. Prefer `struct` / `class` / `enum` (+ `extension`). `public data class` is removed (SA-2-04); non-public residual is for fixtures/`@Codable` only.

---

## Variables and entry point

```syx
var count = 0      // mutable
let name = "SYX"   // immutable
var x: Int = 10    // explicit type

func main() {      // program entry
    print("Hello")
}
```

---

## Control flow

```syx
// if — condition in parentheses
if (x > 0) {
    print("positive")
} else {
    print("non-positive")
}

// while — condition in parentheses
while (x > 0) {
    x = x - 1
}

// for-in — Array / String / readLines results
for item in [1, 2, 3] {
    print(item)
}
for ch in "abc" {
    print(ch)
}

// switch — colon after case; ranges and variants supported
switch value {
case 1:
    print("one")
case 0..<10:
    print("small")
default:
    print("other")
}
```

| Construct | Syntax |
|------|----------|
| `if` / `while` | Condition must be `(expr)` |
| `for-in` | `for name in iterable { }`, no parentheses |
| `switch` | `case pat:` or `default:`; whole construct in `{ }` |
| `break` / `continue` | Supported |

---

## Functions and access control

```syx
func add(a: Int, b: Int) -> Int {
    return a + b
}

public func exported() -> Int {
    return 1
}

internal func helper() -> Int {
    return 0
}

private func hidden() -> Int {
    return -1
}
```

| Modifier | Visibility |
|--------|--------|
| `public` | Importable across modules |
| `internal` | Within module (default) |
| `private` | File/module private |

**Parameters:** `func f(a: Int, b: Int)` — call `f(a: 1, b: 2)`. No Swift-style `_` label elision.

---

## Modules

```syx
// Math.sy
public func add(a: Int, b: Int) -> Int {
    return a + b
}

// main.sy
import Math

func main() {
    print(Math.add(1, 2))
}
```

| Rule | Notes |
|------|------|
| Import | `import moduleName` (name maps to `.sy` file or `syx.toml` dependency key) |
| Export | Only `public func` callable from other modules |
| Cross-module `internal` | Compile error **S005** |
| Project deps | `[dependencies]` in `syx.toml` + `syx add` / `syx update` |

---

## Strings

```syx
let name = "World"
print("Hello, \(name)!")                    // interpolation

"a,b,c".split(",")                          // → Array
"  hi  ".trim()
"ABC".lowercased() / "abc".uppercased()
"file.txt".hasPrefix("file")
"hello".substring(0, 3)                     // [start, end)
"foo".replacingOccurrences("bar", "foo")    // (new, old)
"abc123".matches("\\d+")                    // regex → Array
"text".count                               // character count
```

| Method | Returns |
|------|------|
| `.split(sep)` | `Array` |
| `.matches(pattern)` | `Array` (match strings) |
| `.replacingOccurrences(with, of)` | `String` |

---

## Arrays

```syx
let nums = [10, 20, 30]
print(nums.count)

var sum = 0
for x in nums {
    sum = sum + x
}
```

| Method | Notes |
|------|------|
| `.count` | `Int` |
| `.contains(item)` | `Bool` |
| `.sorted()` | `Array` (ascending) |
| `.reverse()` | `Array` |
| `.joined(sep)` | `String` |
| `.map` / `.filter` / `.reduce` | ✅ Closures supported (see `p4_hof.sy`) |

### Set and Dictionary

```syx
let scores: [String: Int] = { "a": 1, "b": 2 }
print(scores.count)          // 2

var tags: Set<Int> = [1, 2, 2, 3]
print(tags.count)            // 3 (deduped)
print(tags.insert(4))        // true (ADR-224 write-back)
print(tags.contains(4))      // true
print(scores.containsKey("a")) // true
```

| Type | Methods | Returns |
|------|------|------|
| `Set` | `.count` / `.contains` / `.insert` / `.remove` (mutations ADR-224); `.union` / `.intersection` | Bool / Int |
| `[String: V]` | `.count` / `.containsKey` / `.remove` / `.keys` / `.values` | See stdlib |

### Ranges and readLine

```syx
print((1..<10).contains(5))
let line = readLine()
```

---

## Error handling do/catch

SYX uses Swift-shaped **`do { } catch`** (SA-2-01). Expression `try` / `try?` / `try!` call `throws` functions. Signatures use **`throws -> T`**.

```syx
// statement block
do {
    File.write("/tmp/x.txt", "data")
    let content = File.read("/tmp/x.txt")
    print(content)
} catch (err) {
    print("failed")
}

// expression-level try
let text = try File.read(path)
```

Host functions (File, HTTP, etc.) raise VM exceptions on failure; `catch` handles them.

---

## Optional null safety

```syx
let a: Int? = nil
print(a ?? 99)              // nil coalescing

let b: Int? = 7
print(b!)                   // force unwrap; nil → R007

let s: String? = "hello"
print(s?.hasPrefix("he"))   // optional chain; nil short-circuits

if let y = b {               // bind when non-nil
    print(y)
}

guard let z = b else {       // failure → else branch
    return
}
print(z)
```

| Operator | Meaning |
|--------|------|
| `T?` | Optional type |
| `nil` | Null value |
| `??` | Left if non-nil, else right |
| `!` | Force unwrap |
| `?.` | Optional member chain |

---

## Protocols and equality (Equatable / Hashable)

Built-in types automatically implement `Equatable`, `Hashable`, `CustomStringConvertible`, and `CustomDebugStringConvertible` (numeric types, Bool, String, Array, Set, Dictionary, Object).

| Operator / member | Meaning |
|---------------|------|
| `==` / `!=` | Structural equality (numeric promotion; deep collection equality) |
| `===` / `!==` | Identity equality (class instances compare `__object_id`; value types same as `==`) |
| `.description` | User-facing string |
| `.debugDescription` | Debug string (with type prefix) |
| `hash(into:)` | Built-in witness via `Hasher` host |

| Type | Notes |
|------|------|
| `Hasher` | `Hasher.newHasher()` / `Hasher.combine` / `Hasher.finalize` |
| `ObjectIdentifier` | `Hasher.objectId(obj)` |

Using `==` on types that are not `Equatable` → **S016**.

---

## Struct (data carrier)

```syx
struct Point {
    var x: Int
    var y: Int
}

func main() {
    let p = Point(x: 3, y: 4)
    print(p.x)
}
```

> **SA-2-04:** `public data class` is rejected. Use `struct` / `class` / `enum …: Error`.

| Capability | Status |
|------|------|
| Construct `Type(x:a, y:b)` | ✅ |
| Field access `p.x` | ✅ |
| Caseless `enum` namespace + `static var` | ✅ SA-2-03 |

---

## Extension

```syx
extension Int {
    func doubled() -> Int {
        return self + self
    }
}

func main() {
    print(5.doubled())   // desugar → Int_doubled(5)
}
```

---

## Sealed class and switch

```syx
sealed class Result {
    ok(value: Int)
    err(message: String)
}

func describe(r: Result) {
    switch r {
    case .ok(let x):
        print(x)
    case .err(let msg):
        print(msg)
    }
}
```

Variant definitions **omit** the `case` keyword; `switch` arms use `.variant(let binding)` forms (see [2_SyntaxAnalysis.md](2_SyntaxAnalysis.md) §5.5).

| Pattern | Example |
|------|------|
| Integer | `case 42:` |
| Half-open range | `case 0..<13:` |
| Variant | `case .ok(let x):` |

---

## Extended syntax (§11 implemented)

```syx
enum Result {
    ok(value: Int)
    err(msg: String)
}

class Greeter {
    var name: String
    init(name: String) { self.name = name }
    func hello() { print(self.name) }
}

class Counter: IteratorProto {
    func next() -> Int { return 1 }
}

actor Counter {
    var value: Int
    init(value: Int) { self.value = value }
    func increment() { self.value = self.value + 1 }
}

func id<T>(x: Int) -> Int { return x }  // monomorphized to id_Int

@available(iOS 13)
@Main
func app() { print("hi") }

let evens = [1,2,3].filter({ |x| x % 2 == 0 })
let sum = [1,2,3].reduce({ |a, b| a + b })

let base = 10
let mapped = [1].map({ |x| x + base })  // closure capture

throw "failed"
repeat { print(1) } while (false)
x += 1
```

See [2_SyntaxAnalysis.md](2_SyntaxAnalysis.md) §5 / §11.

---

## Effects annotations

Function declarations may append **`requires Pure`** or **`requires IO`** after the return type; Pure functions must not perform I/O (including `print`, File/HTTP).

```syx
func compute(x: Int) -> Int requires Pure {
    return x * 2
}

func loadConfig() -> String requires IO {
    return File.read("config.txt")
}
```

Violating Pure → compile-time error (`syx-meta`).

---

## Standard library File / Directory / HTTP

Invoked via **static type methods** and **instance methods** (Host Functions).

### File

| Method | Notes |
|------|------|
| `File.read(path)` | Read entire file → `String` |
| `File.readLines(path)` | By line → `Array` |
| `File.write(path, content)` | Write |
| `File.append(path, content)` | Append |
| `File.exists(path)` | → `Bool` |
| `File.delete(path)` | Delete |
| `File.copy(from, to)` | Copy |
| `File.move(from, to)` | Move |

### Directory

| Method | Notes |
|------|------|
| `Directory.create(path)` | Create directory |
| `Directory.list(path)` | List entries → `Array` |
| `Directory.exists(path)` | → `Bool` |

### HTTP

Client uses `reqwest` (blocking + rustls) with HTTPS. See [11_NetworkStdlib.md](11_NetworkStdlib.md).

| Method | Notes |
|------|------|
| `HTTP.fetch(url, options)` | Generic request (method / headers / body / query / timeout_ms) |
| `HTTP.get(url)` | GET → response object |
| `HTTP.post(url, body)` | POST; body `String` or dictionary |
| `HTTP.put/patch/delete(url, body?)` | Matching HTTP verbs |
| `HTTP.serve(addr, port, handler)` | Blocking HTTP server (handler function name) |
| `HTTP.response(status, body)` | Build server response object |

| Response method | Notes |
|---------------|------|
| `status()` | HTTP status code |
| `ok()` | 2xx → `true` |
| `text()` / `body()` | Response body string |
| `json()` | Parse JSON → object |
| `header(name)` | Single response header |
| `headers()` | All response headers |

### URL

| Method | Notes |
|------|------|
| `URL.parse(text)` | Parse → `{ href, protocol, host, port, path, query }` |
| `URL.encodeQuery(dict)` | Dictionary → query string |
| `URL.build(base, path, query)` | Build URL |

```syx
import HTTP

do {
    let resp = HTTP.fetch("https://httpbin.org/get", { "timeout_ms": 10000 })
    if resp.ok() {
        print(resp.json())
    }
} catch (e) {
    print("network error")
}
```

### Globals

| Name | Notes |
|------|------|
| `print(expr)` | Write to stdout |

> **Available:** `readLine()` reads one line from stdin.  
> **Not available:** `exit()`, `assert()`, and similar globals.

---

## Async / await (MVP)

```syx
async func fetch() -> String {
    let resp = await HTTP.get("https://example.com")
    return "ok"
}

// Structured Task (thread-pool spawn today)
let t = Task {
    work()
}
await t.join()

// Explicit parallelism
Task.detached {
    Concurrency.sleep(50)
}

// Detach with args (named worker; product Concurrency facade)
Concurrency.detach("worker", args: [42])
```

`syx.toml` strict mode:

```toml
[concurrency]
strict = true   # enable C001–C003 static checks
```

| API | Notes |
|------------|------|
| `Concurrency.detach(name)` / `detach(name, args:)` | Thread-pool detached task |
| `Concurrency.join` / `cancel` / `sleep` | Join / cancel / sleep |
| `Concurrency.taskGroupCreate` / `taskGroupAdd` / `taskGroupWait` | TaskGroup create / add / wait |
| `Channel` (`import Synchronization`) | Async channel MVP (create / send / recv / tryRecv / select) |
| `Task { }` / `Task.detached { }` / `t.join()` | Language Task surface |

| Limit | Notes |
|------|------|
| await state machine | Multi-await functions lower to an internal resume state; prefer `Concurrency.sleep` / `await` over raw hosts |
| `async let` | `async let x = f()` → detach + later await join (`p7_async_let.sy`) |
| Scope | `await` only inside `async func` |
| Lint | async function with no await → **L005** |

---

## Borrowing and macros (Ladder 7)

### Borrowing

```syx
func bump(x: &mut Int) {
    x = x + 1
}

func read_only(x: &Int) -> Int {
    return x
}
```

| Rule | Diagnostic |
|------|------|
| At most one active `&mut T` per scope | **S011** |
| Use after move | **S011** (moved value) |

Fixtures: `p6_borrow_*`, `p7_borrow_mut.sy`, `p7_borrow_mut_fail.sy`.

### Macros

```syx
#if(DEBUG, print("debug on"))
#for(3, print("x"))
#assert(x > 0)
#macro twice(x) { print(x); print(x) }
let s = #stringify(1 + 1)
@Equatable
data class P(x: Int, y: Int)
```

Expanded by `syx-macro::expand_module`; depth exceeded → **E002**. See [books/language-guide/19-macros.md](../books/language-guide/19-macros.md).

---

## CLI cheat sheet

```bash
cargo build --release              # build syx
syx run file.sy                   # compile and run on VM (permission sandbox default-on)
syx run --allow-fs --allow-net .  # grant HostFn domains as needed (C-5h)
syx run --no-permission-sandbox . # opt out of permission sandbox
syx run .                          # project (syx.toml; optional [permissions])
syx check .                        # type-check only
syx build --native --allow-fs .    # MIR → app; build grants bake into AOT (no SYX_* required to run)
syx build --native --no-permission-sandbox .  # bake sandbox opt-out into AOT exe
syx build --wasm .                 # MIR → main.wasm (experimental)
syx emit file.sy --format syxbc   # VM bytecode text → file.syxbc
syx emit . --format all -o emit/ # write six IR/bytecode artifacts to emit/
syx format . / syx lint . / syx doc .
syx test .                         # run tests/**/*.sy
syx repl
```

---

## Diagnostic codes

### Lexer / parser

| Code | Meaning |
|------|------|
| L001 | Unclosed string / invalid character (lexer) |
| P001 | Unexpected token / syntax error |

### Semantic (compile time)

| Code | Meaning |
|------|------|
| S001 | Undefined type |
| S002 | Undefined identifier |
| S003 | Type mismatch |
| S004 | Duplicate declaration |
| S005 | Invalid access level (cross-module internal) |
| S006 | Protocol not satisfied (e.g. Iterator missing `next()`) |
| S007 | Non-exhaustive enum switch (by case name set) |
| S008 | Cross-actor direct instance field access |
| S009 | Unknown protocol constraint in where clause |
| S010 | Generic argument fails where protocol constraint |
| S011 | Borrow conflict / use-after-move |
| S024 | Permission sandbox: ungranted HostFn domain (`fs`/`net`/`env`/`process`/`plugin`); also collection hosted-op / legacy MethodCall |

### Concurrency (strict or `@concurrent` context)

| Code | Meaning |
|------|------|
| C001 | Call `@MainActor` function outside MainActor (`main` is implicit MainActor) |
| C002 | Cross-actor synchronous method call |
| C003 | Task.detached / detach captures non-Sendable type (strict or module has `class`) |
| C004 | Task cancelled |
| C005 | Task channel closed |
| C006 | Actor mailbox closed |
| C009 | Actor sync same-instance reentrancy rejected (serial-no-reenter) |
| C010 | Channel closed (send after close) |

### Runtime

| Code | Meaning |
|------|------|
| R001 | File read failure / registry semver conflict |
| R002 | File/directory write failure |
| R003 | HTTP request failure |
| R004 | HTTP POST failure |
| R005 | JSON parse failure |
| R006 | Invalid regex |
| R007 | Force unwrap nil |
| R011 | HTTP request timeout |
| R012 | HTTP serve bind failure |
| R013 | URL parse failure |

### Lint (`syx lint`)

| Code | Rule summary |
|------|----------|
| L001–L012 | Naming, empty bodies, public return types, async/await, line width, etc. |

---

## Main differences from Swift (cheat sheet)

| Swift | SYX |
|-------|-----|
| `do { try } catch` | `do { try … } catch { }` (SA-2-01) |
| `if cond {` | `if (cond) {` (parens optional in many forms) |
| `struct` as data carrier | `struct` / `class` (`public data class` removed) |
| `import Module` | `import Math` (PascalCase embedded stdlib module names) |
| `print(_:separator:)` | `print(expr)` |
| `@main` | `func main()` |
| `throws -> T` | `throws -> T` (SA-2-05) |

---

## Ecosystem and IDE (Ladder 11 / SYX 4.5)

- **Single MIR path:** user modules always go through MIR (Ladder 12; `SYX_USE_MIR` removed)
- **LSP v4:** code actions, semantic tokens, inlay hints
- **Embed:** `compile_and_run_embedded` (see ADR-003)

| Env var / path | Notes |
|-----------------|------|
| `SYX_REGISTRY` | Production registry default URL (`https://packages.sy.dev`); overrides `[registry].default` |
| `SYX_REGISTRY_STAGING` | Staging registry URL when no `[registry].default` |
| `SYX_PUBLISHER_SIGNING_KEY` | Publish: 32-byte Ed25519 seed (64 hex); `syx publish` → `syx1:ed25519:<pk>:<sig>` (C-05) |
| `SYX_REGISTRY_VERIFY_KEY` | Install: 64 hex pin matching publisher verifying key; embedded pk must match (C-02); mismatch `P011` |
| `SYX_REGISTRY_REQUIRE_SIGNATURE=1` | Install requires ed25519 signature; Ladder 5 rejects `syx1:stub` |
| `SYX_REGISTRY_ALLOW_STUB=1` | Tests only: accept `syx1:stub` even when signatures required |
| `SYX_EMBED_DENY_UNKNOWN=1` | Embed v8: reject unknown capabilities in `SYX_EMBED_CAPABILITIES` (default on) |
| `SYX_EMBED_CAPABILITIES` | Embed capability allowlist (`wasmtime,print,inprocess`) |
| `SYX_WASI=1` | Enable wasmtime WASI preview1 (`path_open` + real `fd_read`/`fd_write` temp dir mapping) |
| `SYX_WASI_GC_GATE22=1` | WASI GC: `syx_gc.alloc` noop arena host hook |
| `SYX_WASI_GC_GATE23=1` | WASI GC: bump arena + mark-clear smoke |
| `SYX_REGISTRY_CDN_PHASE6=1` | Registry CDN Ladder 6: staging signed URL install |
| `SYX_EMBED_SECCOMP=1` | Embed: Linux **net-deny seccomp-BPF** in worker (C-5c-2); non-Linux → null; mutex with ALLOWLIST |
| `SYX_EMBED_SECCOMP_ALLOWLIST=1` | Embed: Linux **default-deny** allowlist BPF (C-5g); non-Linux → null; mutex with SECCOMP |
| `SYX_MACRO_SECCOMP_ALLOWLIST=1` | Macro: Linux child default-deny allowlist (C-5g); non-Linux → M040 |
| `SYX_EMBED_RSS_MB` | Embed: Linux `prlimit` · Windows Job Object memory hard wall (C-5d/C-5e); macOS → null |
| `SYX_EMBED_MACOS_SANDBOX=1` | Embed: macOS Seatbelt net-deny via `sandbox-exec` on wasmtime; in-process → null (C-5f) |
| `SYX_MACRO_MACOS_SANDBOX=1` | Macro: macOS child `sandbox_init(no-network)`; non-macOS → M040 (C-5f) |
| `SYX_PERMISSION_SANDBOX` | Permission HostFn S024 sandbox (**default on**, C-5h); `=0`/`false` opt-out; for AOT, build bake is primary — env only OR-widens |
| `--no-permission-sandbox` | CLI opt-out (C-5h); on `syx build --native` the opt-out is baked into the exe |
| `--allow-net` / `--allow-fs` / … | Domain grants; on native build these bake into the AOT binary (env can still widen) |
| `SYX_ATTACHED_HYGIENIC_V2=1` | `@attached` hygienic v2 templates (`{type}:{name}`) |
| `SYX_LLVM_RELEASE_BLOCKER=1` | Optional LLVM strict parity PR release blocker (ADR-019) |
| `SYX_LLVM_STRICT_GREEN_WEEKS=N` | ADR-017 promotion counter (≥4 green weeks for promotion) |
| `SYX_LLVM_PARITY_GATE=strict` | LLVM Top-300 runtime parity + symbol strict gate (CI Ladder 34) |
| `SYX_LLVM_AOT_PHASE9=0` | Disable LLVM AOT Ladder 9 IR path (unified remembered-set GC IR / ADR-044 gate) |
| `SYX_LLVM_AOT_PHASE8=0` | Disable LLVM AOT Ladder 8 IR path (VM/native remembered-set GC IR / ADR-042 gate) |
| `SYX_LLVM_AOT_PHASE7=0` | Disable LLVM AOT Ladder 7 IR path (WASM/native GC intrinsics IR / ADR-040 gate) |
| `SYX_LLVM_AOT_PHASE6=0` | Disable LLVM AOT Ladder 6 IR path (GC intrinsics / guest heap / exec_op → 0% gate) |
| `SYX_LLVM_AOT_PHASE5=0` | Disable LLVM AOT Ladder 5 IR path (CallHost/JSON / exec_op < 1% gate) |
| `SYX_LLVM_AOT_PHASE4=0` | Disable LLVM AOT Ladder 4 IR path (ADR-028 Ladder 4 / exec_op < 5% gate) |
| `SYX_LLVM_AOT_PHASE3=0` | Disable LLVM AOT Ladder 3 IR path (ADR-028 Ladder 3 / exec_op gate) |
| `SYX_LLVM_AOT_PHASE2=0` | Disable LLVM AOT Ladder 2 IR path (ADR-028 Ladder 2) |
| `SYX_REGISTRY_CDN_PHASE9=1` | Registry CDN Ladder 9: failover retries + health probe |
| `SYX_REGISTRY_CDN_PHASE8=1` | Registry CDN Ladder 8: multi-region URLs + failover |
| `SYX_UNIFIED_GC_LTS=1` | Unified generational GC prod across three backends (VM + WASM + native; ADR-045) |
| `SYX_UNIFIED_GC_LTS_PROD=1` | Unified GC LTS prod default: remembered set + promotion on all backends |
| `SYX_WASI_GC_GATE33=1` | WASI GC: guest remembered set prod **default on** + VM `--run` linkage (ADR-043) |
| `SYX_WASI_GC_GATE33_PROD=1` | WASI GC prod default: guest + VM/native generational default on |
| `SYX_VM_NATIVE_GC_PHASE33=1` | VM/native generational GC prod (`syx run` + native codegen; ADR-043) |
| `SYX_VM_NATIVE_GC_PHASE33_PROD=1` | VM/native GC Ladder 33 prod default: remembered set prod default on |
| `SYX_WASI_GC_GATE32=1` | WASI GC: guest remembered set full generational GC prod default on (ADR-041) |
| `SYX_WASI_GC_GATE32_PROD=1` | WASI GC prod default: remembered set guest default on |
| `SYX_WASI_GC_GATE31=1` | WASI GC: guest generational relocating GC prod default on (ADR-039) |
| `SYX_WASI_GC_GATE31_PROD=1` | WASI GC prod default: generational guest default on |
| `SYX_WASI_GC_GATE30=1` | WASI GC: guest relocating GC prod default on (ADR-037) |
| `SYX_WASI_GC_GATE29=1` | WASI GC: guest relocating GC MVP prod default on (ADR-035) |
| `SYX_INKWELL_SPIKE=0` | Explicitly disable inkwell path, fall back to clang text IR (opt-out when Ladder 34 ADR-044 prod default on) |
| `SYX_INKWELL_SPIKE=1` | LLVM inkwell hello IR compile (Ladder 32 opt-in; optional after Ladder 33+ ADR-042/044 default GA) |
| `SYX_BORROW_COQ_LEAN_PROOF_PROD=1` | Borrow Coq/Lean **machine-checked proof prod** (obligation replay + external tool hook; Ladder 34) |
| `SYX_BORROW_COQ_LEAN_EXPORT=1` | Borrow Coq/Lean external proof scaffold (`.v`/`.lean` export + replay; Ladder 33) |
| `SYX_REGISTRY_CDN_PHASE15=1` | Registry CDN Ladder 15: global CDN multi-active write + edge signature E2E |
| `SYX_REGISTRY_CDN_PHASE14=1` | Registry CDN Ladder 14: edge cache + offline install signature E2E |
| `SYX_DIST_ACTOR_WIN_PIPE_PROD=1` | Distributed Actor Windows Named Pipe real API (Ladder 32 `CreateNamedPipe`/`ConnectNamedPipe`) |
| `SYX_DIST_ACTOR_RUSTLS_CRATE=1` | Distributed Actor rustls crate cert chain / pin E2E (Ladder 32) |
| `SYX_BORROW_MACHINE_PROOF=1` | Borrow region graph machine proof harness (Ladder 32 obligation export) |
| `SYX_DIST_ACTOR_WIN_PIPE_NAMED_IO=1` | Distributed Actor Windows Named Pipe real I/O (Ladder 31 ER2; Ladder 32 real API above) |
| `SYX_WASI_GC_GATE28=1` | WASI GC: guest unified heap prod default on |
| `SYX_WASI_GC_GATE27=1` | WASI GC: guest unified heap wiring (evaluation gate) |
| `SYX_WASI_GC_GATE27_EVAL=1` | WASI GC default-on **evaluation** scaffold |
| `SYX_NET_STREAM_TLS=1` | Net stream backpressure + TLS layering (ADR-032) |
| `SYX_NET_TCP_STREAM=1` | Net `stream()` full-duplex MVP (ADR-030) |
| `editors/vscode-syx/` | VS Code extension: LSP + `type: "syx"` DAP debug; install/breakpoints in [12_BackendDebuggingGuide.md](12_BackendDebuggingGuide.md) |

---

## Related documentation

- [9_UsageGuide.md](./9_UsageGuide.md) — full usage guide
- [7_FeatureImplementationPriority.md](./7_FeatureImplementationPriority.md) — feature priority and implementation status
- Examples: `examples/p0_demo.sy`, `crates/syx-driver/tests/`
