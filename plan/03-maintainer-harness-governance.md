# 维护者证据链与语料闸门治理

> **最近更新：** 2026-12-11 · **P0-1-park-settle-stdout** · 启发式稳定 `*.expected` 车道 closed @`stdout_pins=47` · 闸门内未钉 keep-out · 单窗上限仍 **~90** · **P1-4 `[~]`** · **P2 满** · 下一 = **park** · **≠ 语言 GA**。  
> **状态：** P0-1 / M1 已落地；C-9 原稿 [`archive/03-maintainer-harness-governance-c9.md`](archive/03-maintainer-harness-governance-c9.md)  
> **索引：** [`02`](02-improvement-roadmap.md) · [`docs/dual-repo.md`](../docs/dual-repo.md) · [`harness/`](harness/) · **≠** 产品语义实现

## 1. 目标

把「程序能跑」和「维护者窗账本」拆开：

| 公开默认必须证明的 | 维护者可选 / 私有 |
|--------------------|-------------------|
| `lang` 行为测、语料（tutorial/examples）、MIR 不变量（未来单一 verifier） | census 脚本、窗 ID 合约、docs 措辞钉 |
| `syx --version` = workspace | plan/harness 元测试 |

**核心病症（2026-12 复测仍成立，并新增一条）：**

1. **元测试替代行为测试** — 钉文档/窗 ID，不钉「用户程序能跑」。  
2. **MIR floor 钉形状不钉正向语料** — 1,588 个 `mir_floor` vs 0 次 tutorial CI。  
3. **语料闸门（P0a…P0e / M1 已上）** — `scripts/verify_corpus.sh` + CI `Corpus gate`；known-failures **0**（只减不增）；**默认沙箱**（D10 已关）+ 每文件超时；需权限用 `// syx-run-args:`。  
4. **文档被反向锁定 / 软失败膨胀** — **P1-5 已关**：默认 PR job soft **≤5**（有效口径）；旧「21」为含注释字符串计数，已废弃。

C-9 Phase 1–g2 已把 credibility meta / 公开 census 迁出默认路径；**P0-1 / P1-1…P1-3 / P1-4 用户可见 / P1-4e…ai 生产侧 / P1-5 / P2-1/2/3 / M3 已落地**；driver **14,747**；语料 `passed=78`；版本闸门 `scripts/verify_version_ssot.sh`；下一治理刀 = **P1-6**。

---

## 2. 语料闸门（`SYX-QUAL-001` · 对接 P0-1）

### 2.1 设计

```text
scripts/verify_corpus.sh
  ├── tutorial/*.sy
  ├── examples/** 中含 main 的入口
  ├── 可选 *.expected（stdout 比对）
  ├── 文件头 // syx-run-args: --allow-env …
  ├── corpus-known-failures.txt   # 只减不增（P0 期间）
  └── corpus-skip.txt             # 外部工具链 / 缺插件；必须写原因
```

| 规则 | 说明 |
|------|------|
| CI | 新增 **required** job `corpus` |
| 清单单调 | known-failures 合入后条目只能删除，不能新增（skip 另册） |
| 版本 | `syx --version` 必须等于 Cargo workspace 版本 |
| 权限 | 教程/示例用文件头声明；长期 → `syx.toml [permissions]`（P0-4 / P3-7） |
| stdout 金标 | 旁路 `"$src.expected"`；**opt-in**（无金标 = 只认退出码）；CRLF→LF + 剥尾换行；skip 不比对；mismatch → `STDOUT_MISMATCH`（**不**进 known-failures）；试点+`b/c/d` + **park-settle-stdout** `stdout_pins=47`（启发式稳定可钉批 closed；闸门内未钉 keep-out）；全量覆盖仍 park |

### 2.2 DoD

- **P0a…P0e / M1 已达成：** 闸门 required；known-failures **0**；tutorial **33/33**；examples 入口全绿（skip 除外）；清单单调；**默认沙箱**；wasm **46/46** / browser **0** 恢复期不破。  
- skip 仅含有理由外部依赖 / 阻塞 `Http.serve` 演示；收回默认关沙箱。  
- 每次更新 [`01`](01-project-status.md) 语料表时，附 `verify_corpus.sh` 摘要（`passed=` / `failed=`）。  
- 本地：`CORPUS_TIMEOUT_SECS=60 SYX=./target/release/syx bash scripts/verify_corpus.sh`（debug 单文件约 20s，全量宜用 release）。

### 2.3 与 mir_floor 的关系

| 层 | 职责 |
|----|------|
| 语料闸门 | **正向**：「合法源码能编译并跑出期望」 |
| MIR verifier / floor | **负向**：「非法 MIR 被拒绝」+ 未来「语料生成的 MIR 零误报」（P1-1） |

只有负向 floor、没有正向语料 → 用户每写一个 `??` 撞墙（已发生）。P1-1 要求 verifier 对全部语料 **零误报**，并以 ICE 形式报告编译器缺陷（去掉用户可见 `C-3x`）。

---

## 3. 测试分桶（继承 C-9，略修订）

| 桶 | 内容 | 公开默认 CI |
|----|------|-------------|
| **Behavioral** | `tests/lang`、tutorial/examples 语料、differential | **是**（`lang` + `corpus`） |
| **Invariant** | MIR stack/CFG/ref 检查（现 `mir_floor` → 未来 `mir_verify`） | **是** |
| **Maintainer meta** | census 脚本镜像、plan/docs 字符串钉 | **否** → `plan/harness/` |

**硬原则：**

- 公开 `cargo test` / CI **不得**依赖「`plan/01` 写了某个窗 ID」。  
- `audit_behavioral_tests.sh` 的 floor **只计** Behavioral（+ 明确的 Invariant），**不计** meta。  
- 新开窗禁止再加「只读 docs/plan 断言」进公开测试树。

---

## 4. 维护者目录（现状）

```text
plan/
  harness/
    census-scripts/     # 窗级 *_census.sh（维护者手跑）
    census-docs/        # 窗账本 MD
    …                   # meta 合约（若有）
  01 / 02 / 03          # 公开状态与 backlog（gitignore 例外）
  archive/              # 冻结账本
```

公开 `docs/census/` 仅 stub / 能力索引；窗流水不进公开默认 clone 的契约面。

---

## 5. CI 分层目标（对接 P1-5）

| 优先级 | Job / 套件 | 备注 |
|--------|------------|------|
| required | `fmt` · `clippy` · `lang` · **`corpus`** · `mir_floor`（→ `mir_verify`）· `fuzz-smoke` | P0 先加 corpus |
| soft（PR） | job 级 **5**（P1-5 `[x]`） | 登记册 [`ci-soft-fail-registry.md`](../docs/gates/ci-soft-fail-registry.md)；book/browser-e2e/gui → nightly |
| 维护者可选 | harness census、私有 tip 契约、nightly 顾问 job | 不挡 PR 合并默认路径 |

---

## 6. 与产品路线图的关系

| 问题 | 答案 |
|------|------|
| 是否阻塞 P0-2…P0-4 修缺陷？ | **不阻塞**；P0-1 可与修缺陷并行，先接受红灯清单 |
| 是否恢复 C-* 为默认下一？ | **否**；C-* 详账在 archive；默认下一 = **park**（P3 / P1-4 tests 择机） |
| 何时开「下一整本时代」文档？ | M1 已绿 + P1-1 起步后，再评估是否需要 `04`；当前够用 01/02/03 |
| 与 D1 静默 nil 的关系 | 那是**真语义缺陷**；本文件只保证有闸门与分桶，不替代 `lang` 行为测 |

---

## 7. 风险与缓解

| 风险 | 缓解 |
|------|------|
| 语料 flaky / 权限环境差 | 文件头声明权限；CI 固定 release `syx`；skip 写清原因 |
| known-failures 被人加回条目 | CI 对清单做单调性检查（hash / 条数只降） |
| 误删 mir_floor 真覆盖 | P1-1 先表驱动再删文件；checklist 对账 |
| 公开 PR 依赖私有 plan | dual-repo：默认测试零私有依赖 |
| 诊断继续泄漏窗号 | P1-4 lint：用户诊断串禁 `C-[0-9]`（已钉） |

---

## 8. 立即可执行最小切片

**P0…M1 + M2 + M3 + P1-3 + P1-4e…ai 生产侧 + P2-1/2/3 已关。** 下一维护者切片（**P1-6**）：

1. **P1-6**：整数溢出 ADR + 三后端一致  
2. 可选：P2-4/P2-6；park driver/pkg tests Phase/C residual  
3. **不做** 新 floor / façade batch；**不**勾满 P1-4 `[x]` / **不**宣称语言 GA


验收一句：`清单只减不增；Core driver 依赖 Corpus gate。`
