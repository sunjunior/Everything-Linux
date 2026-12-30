# Changelog

发布流程：在 `main` 上为即将发布的 tag 增加 `## [vX.Ybeta] - YYYY-MM-DD` 小节并提交，然后打 tag。CI 会提取与 tag 同名的小节，追加构建产物说明与 SHA256，作为 GitHub Release 说明。

## [Unreleased]

### 新增与改进

- 实验分支：新增进程内 `LocalEngine` SDK 与 `everything --local`；GUI 可在同进程内运行索引，省去 IPC。
- 融合版 GUI 改为 slot 惰性渲染 + Top-N 截断，宽结果查询约快 30%，全路径约快 13–15%。

## [v0.3.5beta] - 2026-12-30

### 新增与改进

- 界面图标升级为 Lucide（ISC）：菜单、托盘和设置按钮统一换新；图标内嵌进二进制，不依赖桌面图标主题，许可证随仓库提供。
- 搜索结果每行最前面按文件类型显示 18px 彩色图标，覆盖文件夹、符号链接、文本、Markdown、PDF/Office 文档、代码、配置、JSON、脚本、二进制、压缩包、音频、视频、图片、表格、演示文稿、字体、数据库、光盘镜像和软件包。
- 核心新增 `Engine::slot_kind` / `LocalEngine::slot_kind`，GUI 根据条目类型和扩展名映射图标并缓存。
- README 中英文版本增加功能演示视频。
- 版本号升至 `0.3.5-beta`；GUI 与静态 CLI 均提供 Linux x86_64 / aarch64 / armv7。

## [v0.3.4beta] - 2026-12-29

### 新增与改进

- 托盘右键菜单新增“设置…”，打开独立 GTK 设置窗口管理多个索引根路径；支持添加目录、移除目录、取消与应用，重复/嵌套/无效路径即时提示。
- 应用设置时在后台构建新索引并扫描全部根，旧索引在重建期间继续响应查询；成功后原子切换，失败保留旧引擎、旧配置和旧 monitor。
- 新增 `LocalEngine::replace_roots`，应用后写入 `auto_root = false`、`exe_path = None`，其他配置字段保持不变；配置保存改为临时文件 + rename。
- 启动时以配置根为准裁剪快照中的旧根；修复根子树删除顺序导致的死循环。
- 查询返回与结果一致的 `root_generation` 和 `watch_status`；根切换后空搜索列表也会自动刷新。
- GUI 界面美化：内置深色渐变背景、半透明结果卡片和圆角搜索框，不依赖外部主题或用户配置。
- 结果右键菜单（打开 / 打开路径 / 复制 / 删除）、托盘菜单（打开界面 / 设置 / 退出）和设置窗口按钮增加图标；优先使用桌面主题图标，缺失时使用内嵌兜底图标。
- 版本号升至 `0.3.4-beta`；GUI 与静态 CLI 均提供 Linux x86_64 / aarch64 / armv7。

## [v0.3.3beta] - 2026-11-23

### 新增与改进

- GUI 结果默认按最近活动排序：取 `max(mtime, atime)` 降序，刚修改或访问过的文件排在最前面。
- CLI 增加 `--sort recent` / `--sort -recent`，可用最近活动排序。
- inotify watch 保护：默认最多使用系统 `max_user_watches` 的 90%，达到 80% 时在 GUI 状态栏显示警告。
- 新增配置 `watch_limit`（绝对上限）和 `watch_warn_percent`（警告百分比）；测试时可把 `watch_limit` 设小。
- 达到 watch 上限后停止创建新 watch，索引仍可完成，未覆盖目录依靠周期对账；避免耗尽系统/其他程序的 inotify 配额。
- 版本号升至 `0.3.3-beta`；GUI 与静态 CLI 均提供 Linux x86_64 / aarch64 / armv7。

## [v0.3.2beta] - 2026-11-22

### 新增与改进

- GUI 右键菜单新增“删除”：文件与空目录可删除，非空目录提示并拒绝。
- 删除前弹窗二次确认，默认选择“否”；明确提示删除后不可恢复。
- 禁止删除正在运行的程序及其索引根目录，避免误删。
- 删除成功后立即刷新当前查询结果；文件与目录走不同删除路径，符号链接只删除链接本身。
- 版本号升至 `0.3.2-beta`；Linux x86_64 / aarch64 / armv7 单文件 GUI。

## [v0.3.1beta] - 2026-11-22

### 新增与改进

- GUI 输入关键词后实时刷新：索引 generation 变化后 250ms 防抖重跑当前查询，文件新增/删除/原子替换后结果列表自动更新。
- 修复编辑器原子保存后匹配文件从列表消失：重新查询使用新 slot，不再保留失效 slot。
- 刷新时保留选中行和滚动位置；结果 slot 未变化时只重绘，不重建列表。
- 右键菜单打开或窗口隐藏到托盘时暂停刷新，恢复后补刷新。
- 菜单打开期间到达的查询结果延后应用，避免列表变化把菜单顶掉。
- 版本号升至 `0.3.1-beta`；Linux x86_64 / aarch64 / armv7 单文件 GUI。

## [v0.3beta] - 2026-11-20

单文件融合 GUI 版本，只发布 Linux x86_64 / aarch64 / armv7。

### 新增与改进

- GUI 改为进程内 `LocalEngine`：不再启动或内嵌 `everythingd`，无 IPC、无 Unix socket 查询链路；一个 `everything-gtk` 即完整索引器 + 界面。
- 单文件体积从 5.5 MB 降到 3.6 MB，运行时只保留一个进程；实测 RSS 186.3 MB、PSS 125.7 MB（旧 daemon + GUI: 190.7 / 138.3 MB）。
- 结果列表改为 slot + 惰性路径渲染，查询走 Top-N；`*.rs` 查询从 14.8 ms 降到 8.9 ms，全路径从 58.9 ms 降到 51.1 ms。
- 换根改为后台建新索引、原子切换；实测 94 万文件重建 2.4 s，期间查询 P95 16.4 ms，GUI 旧结果行按 generation 自动失效并重跑当前查询。
- 修复融合版右键菜单：结果行改用 root epoch，普通 inotify 增量不再让菜单失效；换根时自动刷新当前查询。
- 新增 raw mmap 快照原型与 CLI `--local --raw`，用于无 daemon 的毫秒级启动实验；尚未接入正式保存流程。
- `LocalEngine::set_auto_root` 不再写全局配置，避免测试/基准污染用户配置。

### 发布

- Linux x86_64：`everything-linux-x86_64.tar.gz`
- Linux aarch64：`everything-linux-aarch64.tar.gz`
- Linux armv7：`everything-linux-armv7.tar.gz`
- 每个包只含一个 `everything-gtk`，需要 GTK3 运行库；不含 CLI / daemon。

### 已知限制

- 换根期间新旧索引同时存在，内存约翻倍。
- raw 快照当前只能由示例 `write_raw` 从 zstd 快照生成，CLI 需显式 `--raw`。
- 融合 CLI 未完全取代 daemon 热查询；本轮发布不含 CLI。

## [v0.2.1beta] - 2026-11-20

### 新增与改进

- GUI 窗口与托盘统一使用 Everything 风格橙色放大镜图标（`#ff8000` 镜片 + `#963800` 描边），原创重绘，未包含 voidtools 原始资源。
- 内嵌 16/24/32/48/64/128/256 px 图标：窗口使用多尺寸默认图标，托盘使用 48 px pixbuf，加载失败时回退系统主题图标。
- 新增图标解码测试。

### 升级说明

- 替换 `everything-gtk` 后，先退出托盘旧实例再启动；旧实例仍会显示旧图标。
- 索引与快照格式与 v0.2beta 相同，无需重建索引。

### 测试

- `cargo test --offline`：30 项通过（含 GUI 图标解码 1 项）。

## [v0.2beta] - 2026-11-20

### 亮点

- 106 万条目（93.6 万文件 + 12.4 万目录）实测：守护进程 RSS 从 441–468 MB 降至 **112–114 MB**，约 105 B/条目，与 Windows Everything 1.4 官方 100 万文件约 100 MB 处于同一水平。
- 冷索引 2.7 s，重启到可查询 0.9 s，快照 25 MB。
- 查询（引擎侧）：子串 8–12 ms、通配符 14 ms、按大小排序 11 ms、全路径 60–65 ms。

### 新增与改进

- 重构为单一紧凑索引：每条 `Entry` 固定 48 字节，删除可变 `Store` 与不可变 `IndexSnapshot` 双份索引以及两套元数据。
- 名字/折叠名使用连续字节池，父子关系改为 `first_child`/`next_sibling` 链；移除 `DashMap`、`HashMap<parent, Vec<child>>` 与 `by_name`/`by_name_cs` 排序数组。
- 查询改为按 slot 分块并行扫描，命中结果再排序；`memchr::memmem::Finder` 每次查询只构造一次；常见通配符（`*.ext`、`prefix*`、`*substr*`）走快路径；全路径查询复用缓冲区。
- 快照格式升级到 v3：流式 zstd 读写、兼容 v1/v2、启动时校验偏移并拒绝损坏快照。
- 快照/socket 等内部路径在扫描与 inotify 事件中排除；仅 generation 变化时保存，保存后 `malloc_trim(0)`，保存不再触发索引更新。
- 修复非 UTF-8 文件名/根路径在路径重建和快照加载中的损坏。
- 文档更新：README、`docs/BENCHMARKS.md`、`docs/INOTIFY_DESIGN.md`、`docs/GUI_AND_BUILD.md`。

### 修复

- **移动可执行文件后未重建索引**：恢复 `auto_root` 行为；`Engine::set_auto_root` 不再自行写配置，由守护进程在切换成功后持久化。
- `everythingd --root` / `--socket` 改为一次性覆盖，不再把 `auto_root=false` 写回用户配置、导致后续移动程序无法自动换根。
- 新增 3 个回归测试覆盖「移动前端 → 新目录重建」、重复调用幂等与手动模式。

### 升级说明

- 直接替换二进制即可；旧的 v1/v2 快照会在首次启动时自动迁移为 v3。
- 如果曾手动运行过 `everythingd --root`，请确认 `~/.config/everything-linux/config.toml` 中 `auto_root = true` 且 `exe_path` 指向当前 GUI；本版本起一次性 `--root`/`--socket` 不再修改配置。
- 移动 GUI 后，下一次启动会把新目录作为索引根并重建（需 `auto_root = true`）。

### 已知限制

- 全路径查询约 60–65 ms，慢于文件名查询。
- inotify 需要为每个目录建立 watch，受 `fs.inotify.max_user_watches` 限制；溢出时全量重建。
- 仅提供 Linux x86-64 构建；GUI 依赖系统 GTK3；部分 Wayland 会话可能不显示托盘图标。
- 尚不支持按文件内容搜索。

### 测试

- `cargo test --offline`：29 项通过（store 8、persist 3、query 10、incremental 5、auto_root 3）。

## [v0.1beta] - 2026-11-19

### 首次发布

Linux 上仿 voidtools Everything 的文件名搜索工具：常驻索引、输入即出结果、实时增量更新。

### 新增功能

- 并行目录遍历建索引；inotify 实时增量监听，watch 失败/队列溢出时子树重扫或全量重建。
- zstd 快照持久化与原子替换，重启秒开；周期性对账兜底。
- 查询语法：子串、通配符 `*`/`?`、正则、大小写/全词/全路径、AND/OR/NOT 与括号；`startwith:`、`endwith:`、`exact:`、`regex:`、`path:`、`file:`、`folder:` 等前缀。
- 属性过滤：`size:`、`dm:`（修改时间）、`dc:`（创建时间）、`da:`（访问时间）、`ext:`。
- 排序：名称、路径、大小、修改时间；结果数限制。
- 守护进程 + Unix socket IPC；静态 CLI；GTK3 GUI。
- GUI：托盘图标（关闭隐藏、双击恢复、右键退出）、单实例唤起、结果右键菜单（打开 / 打开路径 / 复制完整路径和文件名）、搜索框启动与恢复时自动聚焦。
- 单文件分发：GUI 内嵌守护进程，首次运行解压到缓存；仅拷贝一个可执行文件即可使用。
- 默认索引根跟随启动程序所在目录；移动程序后自动切换（含托盘已运行实例通知守护进程）。
- 中文输入法自愈：从 Thunar 等未携带 `GTK_IM_MODULE`/`XMODIFIERS` 的文件管理器启动时，自动探测 fcitx5/ibus 并补全环境，必要时重新 exec。
- 打开路径通过 `org.freedesktop.FileManager1.ShowItems` 选中文件，并对 nautilus/dolphin/nemo/caja 提供 `--select` 回退。
- GitHub Actions 自动构建静态 CLI/守护进程与 GTK GUI，并发布 x86-64 tarball。
- 文档：README、架构/依赖/基准/inotify 设计说明、依赖检查脚本与功能截图。

### 修复（相对基线）

- 守护进程先绑定 IPC socket 再扫描，客户端启动期不再阻塞。
- 显式 `--root` 优先于可执行文件目录；托盘实例或已运行守护进程也能正确切换根。
- 陈旧守护进程自动重启，避免旧协议/旧根。
- 托盘图标双击误判（400 ms / 8 px 判定）。
- 从 Thunar 双击启动后无法使用中文输入法。
- 搜索框在启动和窗口恢复时未自动聚焦。
- 「打开路径」只打开父目录，未选中目标文件。

### 性能（10 万文件基准）

- 子串 3.3 ms、通配符 8.1 ms、正则 13.0 ms、全路径 53.3 ms、按大小排序 10.9 ms。
- 冷索引 1–3 s；快照 716 KB；守护进程 RSS 约 42 MB（约 400 B/条目）。
- 已知内存随条目线性增长，百万级预计约 420 MB；v0.2beta 已优化到约 112 MB。

### 已知限制

- 百万级内存占用偏高（v0.2beta 修复）。
- 仅 Linux x86-64；GUI 依赖 GTK3；部分 Wayland 会话托盘不可见。
- 尚不支持按文件内容搜索。
