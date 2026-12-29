# GUI 设置界面（索引根路径 V1）实现计划

> **面向 AI 代理的工作者：** 必需子技能：使用 superpowers:subagent-driven-development（推荐）或 superpowers:executing-plans 逐任务实现此计划。步骤使用复选框（`- [ ]`）语法来跟踪进度。

**目标：** 在托盘增加“设置…”，通过独立 GTK 窗口添加/移除多个索引根，后台原子重建并保存配置。

**架构：** 核心新增根路径校验、`LocalEngine::replace_roots` 原子切换和带 epoch 的快照查询；GUI 新增 `settings.rs` 只调用 SDK，不直接操作 `Engine`。配置是根的权威来源，启动裁剪快照中的旧根。

**技术栈：** Rust 2024、GTK3 (`gtk 0.18`)、现有 `everything_core`、标准库线程与 glib channel。

**规格：** `docs/superpowers/specs/2026-12-26-gui-settings-roots-design.md`

---

## 任务 1：配置与根路径校验

**文件：**
- 修改：`crates/core/src/config.rs`
- 测试：`crates/core/tests/settings_roots.rs`（新建）

- [ ] 在 `config.rs` 增加 `Config::config_file: Option<PathBuf>`（`#[serde(skip)]`），`load()` 调用 `load_from(&Self::config_path())` 并记录路径；`save()` 写入 `config_file` 或默认路径，使用临时文件 + rename。
- [ ] 增加 `pub fn normalize_roots(roots: &[PathBuf]) -> Result<Vec<PathBuf>>`：拒绝空列表；逐个 `canonicalize`、检查目录、`read_dir` 可打开；保序去重；拒绝祖先/后代包含并指出冲突路径。错误用 `Error::Config`。
- [ ] 更新现有 `Config { ... }` 字面量（`tests/sdk.rs`、`tests/watch_limit.rs`、`tests/auto_root.rs`、`examples/bench_recent.rs`、`examples/bench_swap.rs`）补 `config_file: None`。
- [ ] 新建测试覆盖：空列表、缺失路径、文件、重复、符号链接规范化、祖先/后代拒绝；`Config::save` 原子写入并可由 `load_from` 读回。
- 运行：`cargo test --offline --test settings_roots`
- Commit：`feat(core): 增加索引根校验与原子配置保存`

## 任务 2：快照裁剪与引擎根扫描

**文件：**
- 修改：`crates/core/src/engine.rs`
- 测试：`crates/core/tests/settings_roots.rs`

- [ ] `Engine::open` 在解析配置根后、构造 `Engine` 前，若 `config.roots` 非空，移除快照 store 中不在规范化配置根集合内的根子树；发生裁剪时把初始 generation 加一并保留 `saved_generation = loaded_gen`。
- [ ] `scan_configured_roots` 在 `changed || self.has_unsaved_changes()` 时保存，使裁剪结果落盘。
- [ ] 测试：先用旧根写入快照，再用只含新根的配置 `Engine::open(..., true)` + `scan_configured_roots()`，断言旧根不命中、新根命中、快照根只含新根。
- 运行：`cargo test --offline --test settings_roots`
- Commit：`feat(core): 启动时按配置裁剪旧根`

## 任务 3：LocalEngine 原子替换与快照查询

**文件：**
- 修改：`crates/core/src/sdk.rs`
- 测试：`crates/core/tests/settings_roots.rs`

- [ ] 新增 `roots(&self) -> Vec<PathBuf>`。
- [ ] 新增辅助 `snapshot_current(&self) -> (Arc<Mutex<Engine>>, u64)`：持读锁克隆引擎 Arc 并读取 `root_generation`。
- [ ] 新增 `search_slots_snapshot(&self, q, opts) -> Result<(QueryResult, u64, Option<(usize, usize, bool)>)>`：在同一个引擎互斥锁内查询和读取 `watch_status`，epoch 来自 `snapshot_current`。
- [ ] 新增 `replace_roots(&self, roots: Vec<PathBuf>) -> Result<()>`：校验 → 新配置 `auto_root=false, exe_path=None` → `rebuilding=true` → 释放旧 monitor → 锁外 `Engine::open(cfg, false)` + 逐根 `add_root` + `rebuild` + `start_monitor` + `save` → `cfg.save()` → 写锁替换并递增 `root_generation` → `rebuilding=false`；任何失败重启旧 monitor、保持旧引擎/配置并返回错误。
- [ ] `set_auto_root` 替换与 `root_generation` 递增放进同一个写锁。
- [ ] 测试：成功替换双根、查询结果、generation 递增、`roots()`、持久化 `auto_root=false/exe_path=None` 与其他字段保持；失败替换（缺失/包含路径）不改变 generation、查询与配置文件；`search_slots_snapshot` 返回匹配 epoch。
- 运行：`cargo test --offline --test settings_roots --test sdk --test watch_limit --test auto_root`
- Commit：`feat(core): 支持多根原子替换与快照查询`

## 任务 4：GTK 设置窗口

**文件：**
- 创建：`crates/everything-gtk/src/settings.rs`
- 修改：`crates/everything-gtk/src/main.rs`

- [ ] `settings.rs` 实现线程局部单实例窗口和 `pub fn open(app, parent, local)`：引擎未就绪提示；已有窗口 `present()`；初始根来自 `engine.roots()`。
- [ ] 窗口包含根列表（路径 + 移除）、添加目录、状态标签、取消/应用；非模态、独立、挂到 app；暂存列表与初始一致或为空时禁用应用。
- [ ] 添加目录用 `gtk::FileChooserDialog`（`SelectFolder`），调用 `normalize_roots` 校验；重复、包含、无效路径弹错误对话框。
- [ ] 应用时禁用控件和关闭请求，后台线程调用 `replace_roots`，glib channel 回主线程；成功关闭窗口，失败恢复控件并弹错误。
- [ ] `main.rs` 托盘菜单在“打开界面”后增加“设置…”，调用 `settings::open`；添加 `mod settings;`。
- 运行：`cargo check --offline -p everything-gtk`
- Commit：`feat(gui): 增加多根路径设置窗口`

## 任务 5：GUI epoch 与刷新修复

**文件：**
- 修改：`crates/everything-gtk/src/main.rs`
- 测试：核心测试已在任务 3；GUI 手工验证

- [ ] 查询工作线程改用 `search_slots_snapshot`，`ResultMsg.root_generation` 和 `watch_status` 使用同一快照结果。
- [ ] 刷新定时器在 `root_generation` 变化时重发最后查询，即使搜索文本为空；初始 tick 不重复发送，普通 generation 空查询不重发。
- [ ] 确认应用成功后的重查询刷新列表和状态栏。
- 运行：`cargo test --offline`、`cargo build --offline --release -p everything-gtk`
- Commit：`fix(gui): 根切换时刷新空查询并使用一致 epoch`

## 任务 6：最终验证

- [ ] `cargo test --offline` 全部通过。
- [ ] `cargo check --offline --workspace`（或构建 GUI）通过。
- [ ] 可用时用 Xvfb/桌面做设置窗口冒烟：托盘项、添加/移除/取消、应用重建、失败保留旧引擎、重启持久化。
- [ ] `git status` 检查只包含预期文件；提交剩余修改。

## 自检

- 规格章节 3-7 均由任务 1-5 覆盖；无“待定/TODO/类似任务”。
- 关键签名：`normalize_roots(&[PathBuf]) -> Result<Vec<PathBuf>>`、`LocalEngine::replace_roots(Vec<PathBuf>) -> Result<()>`、`search_slots_snapshot(&self, &str, QueryOptions) -> Result<(QueryResult, u64, Option<(usize, usize, bool)>)>`。
