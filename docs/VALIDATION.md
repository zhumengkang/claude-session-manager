# 验证状态与历史验收边界

[文档中心](README.md) · [测试说明](../smoke-tests/README.md) · [Windows 实机](WINDOWS.md) · [GitHub 更新](UPDATES.md) · [发布清单](RELEASE.md)

> 本文区分“当前源码普通检查”“前端模拟 IPC”“历史真实二进制验收”和“仍未覆盖项”。测试数量、run ID 和性能只代表对应日期与输入；实际产物版本、架构与证据范围以当次发布清单和交付记录为准。

## 0. 2026-11-28：仓库公开与 v0.1.1 安装附件核对

仓库 `zhumengkang/claude-session-manager` 当前为 **Public**。项目所有者在 `v0.1.1` Release 上传了三份安装附件；本轮只读下载核对结果：

| 附件 | 大小 | 核对结果 |
| --- | --- | --- |
| `Claude.Session.Manager_0.1.1_aarch64.dmg` | 6,064,625 字节 | 挂载后 App 的 `CFBundleShortVersionString` / `CFBundleVersion` 均为 `0.1.1`，Bundle ID 为 `com.claude.sessionmanager`，Mach-O 为 arm64；`codesign --verify --deep --strict` 通过，签名类型为 ad hoc |
| `Claude.Session.Manager_0.1.1_arm64-setup.exe` | 3,627,112 字节 | `FileVersion` / `ProductVersion` 均为 `0.1.1`；解包后的 `csm-app.exe` 为 PE32+ Aarch64、`FileVersion` 为 `0.1.1` |
| `csm-app.exe` | 13,889,024 字节 | PE32+ Aarch64、`FileVersion` 为 `0.1.1`；独立可执行文件，不含安装器和卸载器 |

- 三个 Release 下载 URL 均返回 HTTP 200；附件上传者为 `zhumengkang`，上传时间为 2026-11-28。
- NSIS 安装器外层是 32 位 NSIS 自解压程序，内部应用为 ARM64；不能按安装器外层 PE 架构判断应用架构。
- 本轮没有重新安装或启动这三份附件，也没有重新执行 SmartScreen、Gatekeeper、升级、卸载或干净重装流程；以上只是版本、架构、签名结构和下载可访问性核对，不等于完整安装回归。
- Release 附件不进入 Git；源码仓库仍通过 `source-only` 检查。

## 1. 当前源码：2026-11-26 基线，2026-11-29 批次更新，2026-11-30 只读 Git 更新

### 2026-11-29 批次记忆、预检与结果清单

当前工作区新增：上次批次、最多 20 个命名批次、批开预检、逐项结果清单、失败提示，以及自启按钮“只启动管理器，不恢复 Terminal”的标题和 ARIA 文案。批次数据写入 `<CLAUDE_CONFIG_DIR>/session-batches.json`，只保存会话引用和时间，不复制消息正文。

实际执行：

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
./smoke-tests/run-frontend-smoke.sh
./smoke-tests/run-frontend-smoke.sh ./frontend-batch.mjs
./smoke-tests/run-frontend-smoke.sh ./frontend-review-regression.mjs
```

结果：

- Rust：**120 项通过，0 项失败，13 项显式 ignored**。新增批次存储的往返、Provider 隔离、损坏文件保留、名称边界、重复会话去重、超限数据拒绝写入、预检无效 Provider 分类，以及项目目录路径归一化和当前进程工作目录匹配测试。
- 严格 Clippy 与 `cargo fmt --check`：退出码 0。
- 完整前端 mock：`FRONTEND_SMOKE_OK`，0 JavaScript 异常、0 外部 HTTP 资源。
- 新批次定向测试：`FRONTEND_BATCH_OK`，**44 项断言通过**。覆盖预检弹窗、不可用项禁选、已运行项自动跳过、确认后只打开剩余项、结果清单、上次批次自动记录、命名批次保存/恢复/删除、平台警告、取消不发请求、失败后重试，以及自启按钮文案。
- 独立审查回归：**27/27 通过**。

边界：以上普通测试与前端模拟 IPC 不创建 Terminal、不读取真实会话。当前构建随后在隔离配置和合成 Provider 下完成了真实 GUI 批开（见下），但仍未使用真实 Claude/Codex CLI，也未重跑原生标签结构测试或安装版验收。

### 2026-11-29 当前 0.1.1 构建的真实 GUI 批次验证（隔离配置）

用 `cargo tauri build --bundles app` 的当前构建，在 `/tmp` 隔离的 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 下加载 3 个合成会话（其中 1 个项目目录不存在），只截取本应用窗口：

- 无上次批次时批次管理显示空状态；选中 3 个会话保存命名批次成功，`session-batches.json` 写入 3 条会话引用，界面显示名称、数量和保存时间；删除后文件恢复为空。
- 完整退出并重启应用后，命名批次仍在列表；恢复它以“可打开 2 / 已运行 0 / 需处理 1”进入预检，不可用项禁用且未勾选；取消后 Terminal 窗口数不变。
- 用隔离的合成 `claude` 夹具替换 `CSM_CLAUDE_CLI`，再恢复同一批次并确认“打开 2 个”：结果清单显示“已打开 2 / 已运行跳过 0”，两项均为“已打开”，底部出现“↺ 上次 2 个”，`last_batch` 写入 2 条引用。核对新建标签页的 TTY、argv 与夹具进程一致后，按对象 ID + TTY 只关闭本次拥有的两个标签页，夹具进程全部退出。
- 再次完整重启后，“上次批次”卡片显示“Claude · 2 个”，命名批次也仍在。

**本轮边界：**

- 会话是合成数据，Provider 是本地夹具，不是官方 Claude/Codex CLI，也没有验证完整 TUI 历史或正文恢复。
- 第一次真实批开时，首个标签页继承了新开 shell 的 oh-my-zsh 更新提示，命令首字符被吞，`cd` 被解释为用户配置里的 `d` 函数（退出码 0 但不换目录），该标签页实际从 home 启动；当时的启动确认只核对 argv 与 TTY，所以结果清单仍显示成功。随后增加了工作目录条件，见下一节。
- 关闭后 Terminal 的脚本对象列表残留 0 标签的不可见占位对象（无可见窗口、无进程），本轮没有通过退出 Terminal 强制清理。

### 2026-11-29 批开工作目录核对（同版本补丁构建）

发现上述误启动后，macOS 启动确认在精确 Provider、恢复参数、session ID 和本次新 TTY 之外，再要求会话进程的 cwd 与项目目录一致；比较前对两侧做 canonicalize，使 `/tmp` 与 `/private/tmp` 视为同一目录。不一致时不再报告打开成功，并返回具体预期目录和实际目录。

真实 GUI 对照（同一隔离会话与合成 `claude` 夹具）：

- 故意让 Batch Alpha 的进程切到 `/`：界面显示“批次未确认”，错误为“只核实到 1/2 个会话进程位于项目目录……预期 `/tmp/csm-cwd-accept-20261129/project-ok`，实际 `/`”；两项均为“未确认”，`last_batch` 未更新。
- 让两个夹具都固定到项目目录后重试：结果清单恢复“已打开 2 / 已运行跳过 0”，`last_batch` 写入 2 条引用。
- 两个夹具的实际内核 cwd 为 `/private/tmp/...`、预期为 `/tmp/...`，canonicalize 后正常确认。

边界：这一层只把“命令被 shell 启动提示截断”从静默成功变为明确未确认，不能阻止新 shell 的启动提示吞字符。本轮仍未在无该提示的环境或用真实 CLI 复验成功批开。

### 2026-11-30 只读 Git 面板

当前工作区新增项目级 Git 面板：从目录视图按需只读打开本地仓库，展示 HEAD、上游领先/落后、工作区计数、分支、标签、提交分页、提交详情和 GitHub 页面的系统浏览器深链。实现使用 git2 0.21 + vendored libgit2 1.9.7，关闭默认网络特性；不执行 fetch、checkout、commit、push，不读取文件正文，不生成 diff 补丁。

实际执行：

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
./smoke-tests/run-frontend-smoke.sh
./smoke-tests/run-frontend-smoke.sh ./frontend-git.mjs
```

结果：

- Rust：**151 项通过，0 项失败，13 项显式 ignored**（较 2026-11-29 的 120 项增加 31 项 Git 测试）。
- 严格 Clippy 与 `cargo fmt --check`：退出码 0。
- 完整前端 mock：`FRONTEND_SMOKE_OK`，0 JavaScript 异常、0 外部 HTTP 资源。
- Git 面板定向测试：`FRONTEND_GIT_OK`，**45 项断言通过**（2026-11-30；入口增强后为 51 项，嵌套仓库发现后为 57 项）、0 JavaScript 异常、0 外部 HTTP 资源。
- 批次定向 44 项和审查回归 27/27 未回退。

Git 定向覆盖：

- 启动和列表渲染阶段不发起 Git IPC；只有点击项目 Git 按钮后才读取。
- 概览字段、分支切换、加载更早、刷新保留分支、提交详情和文件状态。
- GitHub 仓库与提交按钮经 `open_external_url` 打开精确 URL，页面本身不发网络请求。
- 提交详情/列表失败后的局部重试、非 Git 项目空状态、HTML 转义、Escape 关闭与焦点返回/循环。
- 只读由引擎层保证：只做 tree-to-tree diff，不读 blob；状态查询显式排除 ignored 并关闭未跟踪目录递归；没有 fetch、checkout、commit 或 push 调用。

#### macOS 真实 GUI（本地构建，隔离数据）

用 `cargo tauri build --bundles app` 生成的当前 0.1.1 构建（ad hoc 签名，未覆盖 `/Applications`），以隔离的 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 启动，加载两个合成会话：

- 仓库项目：3 个提交，`main` / `feature`，轻量标签 `v1`，GitHub 远程，1 个未暂存修改和 1 个未跟踪文件。
- 非仓库项目：普通目录。

实际界面核对：

- 启动后保持时间视图；切到“目录”后，两个项目各显示 Git 按钮；通过无障碍树定位项目行并执行 AXPress 后打开独立 Git 对话框。
- 仓库项目显示分支 `main · f96ac6d1`、2 项变更、未暂存 1、未跟踪 1 和 origin GitHub 地址；提交列表按 HEAD 显示 2 条，选中根提交后详情显示“根提交”和新增 `README.md`；GitHub 仓库/提交按钮可见。
- 非仓库项目显示“未发现仓库”和“该项目不是 Git 仓库……”空状态，不再显示“读取失败”；提交列表没有提交行。
- 关闭按钮与提交行已通过无障碍树实际操作；刷新按钮、范围下拉也出现在无障碍树中，本轮未逐一触发。
- 交互前后对 `alpha/.git` 的 35 个文件做路径、大小、mtime 快照对比，完全一致；工作区仍只有测试前已有的 1 个修改和 1 个未跟踪文件。
- 测试只结束本进程（精确 PID），未创建或关闭任何 Terminal，未读取真实会话或真实仓库。

未覆盖：GitHub 按钮没有实际打开系统浏览器；Windows WebView2 Git 面板尚未验收；安装版（`/Applications` 或 NSIS）未重新安装验证。

#### Windows Release 构建与静态链接

Windows 11 ARM64（Parallels VM，VS 2026 BuildTools MSVC 14.52.37025，CMake 4.3.0）：

- `cargo test git_`：**31 项通过，0 项失败，113 项过滤**，debug 构建与测试用时 8 分 05 秒。
- `cargo build --release`：退出码 0，用时 10 分 02 秒。
- 产物 `target\release\csm-app.exe`：**15,398,912 字节**，`FileVersion` / `ProductVersion` 均为 `0.1.1`，PE 头为 `AA64 machine (ARM64)`。
- 与 P0 基线 13,889,536 字节相比增加 1,509,376 字节（约 1.44 MiB），低于 4 MiB 的体积门槛。
- `dumpbin /dependents` 只列出 Windows 系统 DLL，没有 `libgit2.dll`、`git2.dll` 或额外运行时 DLL；vendored libgit2 已静态链接。
- 本轮只构建独立 Release EXE，没有生成或安装 NSIS，也没有启动该产物做真实 WebView2 Git 面板验收。

**本轮边界：**前端结果是 Chrome CDP mock，不读取真实仓库；macOS 本地构建完成了上述真实 WKWebView 面板核对，但 Windows WebView2 面板仍未验收。Rust 与 Windows 测试使用临时合成仓库，不接触用户的真实 `.git` 内容。GitHub 深链只做 URL 校验、mock 和界面可见性检查，没有在系统浏览器中实际打开，也没有调用 GitHub API。

#### 2026-12-01 Git 模块目录化后的 macOS 重建

Git 模块从 `src-tauri/src/` 根目录迁入独立子目录 `src-tauri/src/git/`（`mod.rs` / `types.rs` / `engine_git2.rs` / `commands.rs`），`main.rs` 只保留 `mod git;` 与 6 条命令注册；IPC 命令名不变。迁移后实际执行：

- `cargo fmt --check`、严格 Clippy：退出码 0。
- `cargo test`：**151 项通过，0 项失败，13 项显式 ignored**；其中 `cargo test git::` 为 31 项通过。
- `./smoke-tests/run-frontend-smoke.sh ./frontend-git.mjs`：`FRONTEND_GIT_OK`，45 项断言通过（当次；入口增强后为 51 项，嵌套仓库发现后为 57 项）。
- `cargo tauri build --bundles app`：退出码 0，Release 编译 12.01 秒；产物 `src-tauri/target/release/bundle/macos/Claude Session Manager.app`，内层 `csm-app` 为 arm64、16,880,064 字节、版本 0.1.1；`codesign --verify --deep --strict` 通过；`otool -L` 无 libgit2 动态库。

用隔离 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 和 `/private/tmp` 下两个合成项目（一个含 2 个提交、`main` / `feature`、标签 `v1`、GitHub 远程、1 个未暂存修改和 1 个未跟踪文件；另一个为普通目录）实际启动该构建：

- 切到目录视图后，两个项目各显示 Git 按钮；打开 `project-alpha` 显示分支 `main · e2ca334f`、2 项变更、未暂存 1、未跟踪 1、GitHub 远程、2 条提交；选中根提交后显示“根提交”和新增 `README.md`。
- 打开 `project-beta` 显示“未发现仓库”和只读说明，提交列表无内容。
- 交互前后该仓库 `.git` 的 32 个文件路径、大小、mtime 完全一致；工作区仍只有测试前已有的 1 个修改和 1 个未跟踪文件。
- 测试只结束本进程精确 PID，未创建或关闭 Terminal，未读取真实会话；未点击 GitHub 按钮，因此没有实际打开系统浏览器。

边界：本轮只重建 macOS 本地 App，未覆盖 `/Applications` 安装版；Windows Release 未因这次纯模块路径迁移重新构建。

#### 2026-12-01 Git 入口增强后的 macOS 重建

在项目标题 Git 按钮之外，会话详情标题栏和会话右键菜单各增加一个 Git 入口；项目标题按钮改为带分支图标的“Git 提交”按钮。同时移除项目标题外层的 `role="button"`，避免嵌套交互控件导致 WebKit 无障碍树不暴露项目 Git 按钮。

- Rust 源码未改动，沿用同日 151 项通过、13 项显式 ignored 的记录，本轮未重复执行 `cargo test`。
- 前端：`FRONTEND_GIT_OK`，**51 项断言通过**；完整 mock `FRONTEND_SMOKE_OK`、批次 `FRONTEND_BATCH_OK` 与审查回归 27/27 通过。
- `cargo tauri build --bundles app`：退出码 0；产物 `src-tauri/target/release/bundle/macos/Claude Session Manager.app`，内层 `csm-app` 为 arm64、16,880,064 字节、版本 0.1.1；`codesign --verify --deep --strict` 通过；`otool -L` 无 libgit2 动态库。

用隔离 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 和 `/private/tmp` 下两个合成项目实际启动该构建：

- 目录视图项目行的“Git 提交”按钮出现在无障碍树中，AXPress 后打开 `project-alpha` 面板；此前嵌套 `role="button"` 时该按钮不出现的问题已消除。
- 选中会话后，详情标题栏的“Git 提交”按钮出现在无障碍树中，AXPress 打开同一面板；关闭后焦点回到该按钮。
- 会话右键菜单显示“Git 提交记录”，AXPress 打开同一面板；关闭后焦点回到会话行。
- alpha 面板显示分支 `main · 03cd61ee`、2 项变更、未暂存 1、未跟踪 1、GitHub 远程、2 条提交；选中根提交后显示“根提交”和新增 `README.md`。beta 面板显示“未发现仓库”。
- 交互前后该仓库 `.git` 的 32 个文件路径、大小、mtime 完全一致；工作区仍只有测试前已有的 1 个修改和 1 个未跟踪文件。
- 测试只结束本进程精确 PID，未创建或关闭 Terminal，未读取真实会话；未点击 GitHub 按钮，因此没有实际打开系统浏览器。

边界：本轮只重建 macOS 本地 App，未覆盖 `/Applications` 安装版；Windows 与安装版未因这次 UI 修改重新验收。

#### 2026-12-01 项目内嵌套仓库发现

项目目录本身不是仓库时，Git 面板会扫描项目内最多向下 3 层的子目录，识别 `.git` 目录和 linked worktree 使用的 `.git` gitfile。只发现一个嵌套仓库时直接打开；发现多个时列出候选，由用户选择；多个候选中只有一个已有提交时优先打开它。最多检查 2,000 个目录、返回 30 个候选，不进入已识别仓库内部继续扫描、不跟随目录符号链接，也不初始化仓库。

- Rust：**154 项通过，0 项失败，13 项显式 ignored**；其中 `cargo test git::` 为 34 项通过，覆盖三层递归、深度上限、空仓库与已有提交候选、项目自身是仓库、linked worktree。严格 Clippy 退出码 0。
- 前端：`FRONTEND_GIT_OK`，**57 项断言通过**；覆盖单个嵌套仓库自动打开、空仓库不遮住已有提交的候选、多个候选选择、嵌套仓库标记、说明文字和焦点返回。完整 mock `FRONTEND_SMOKE_OK`、批次 `FRONTEND_BATCH_OK` 与审查回归 27/27 通过。
- `cargo tauri build --bundles app`：退出码 0；`/Applications` 内层 `csm-app` 为 arm64、16,937,728 字节、版本 0.1.1；`codesign --verify --deep --strict` 通过；`otool -L` 无 libgit2 动态库。
- 用隔离 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 和一个合成会话指向一个包含 linked worktree 的本机项目；点击项目 Git 按钮后，面板自动打开该嵌套 worktree，显示“原项目 → 嵌套仓库”说明、分支与 HEAD、`嵌套仓库` 标记、GitHub 仓库 / 提交按钮和提交列表。未出现手动候选选择，符合“只有一个嵌套仓库”的预期。
- 另用一个同时包含“一层空仓库”和“三层深处已有提交仓库”的本机项目复测：面板没有停在空仓库，而是自动打开唯一已有提交的候选，显示 `main · 1ae12cd2`、23 项变更、GitHub 远程和提交列表。该场景对应此前“项目明明有提交，面板却没有数据”的反馈。
- 多候选选择只在前端 mock 中验证；未用真实多仓库项目重复 GUI 验收。
- Windows 11 ARM64：`cargo build --release` 退出码 0，`csm-app.exe` 为 15,462,400 字节、版本 0.1.1、PE machine `0xAA64`；`cargo test --release git::` 为 34 项通过。未在该构建上运行 WebView2 GUI 或安装器。

边界：本轮验证了最多向下 3 层的嵌套仓库和 linked worktree；不把嵌套仓库的提交计入父项目；Windows 只验证 Release 构建与只读测试，未验证 GUI。

#### 2026-12-01 第二轮 Git 边界审查、真实 GUI 与双平台构建

针对“项目已有提交却显示无数据”之后的整体边界审查，本轮一次处理八类问题：

1. 当前分支为 unborn HEAD、其他本地分支已有提交时，候选读取不再把仓库判为空，前端自动切到全部本地分支。
2. 自动打开嵌套仓库后保留候选，可重新打开列表并改选另一个仓库。
3. 可手动输入更深层或其他本地仓库路径；手动路径不是仓库时，扫描该手动路径，而不是退回原项目。
4. 提交分页用 `history_truncated` 区分历史结束与安全上限截断，不再重复请求被夹取的 offset。
5. 分支和标签引用达到安全上限时显示截断提示。
6. 仓库扫描 DTO 新增 `truncated`，目录或候选数量达到上限时明确提示结果可能不完整。
7. 工作区状态错误通过 `status_error` 局部降级，不再遮住 HEAD、概览其他字段和提交历史。
8. 完整概览 IPC 失败时，前端回退到轻量 `get_git_summary`，独立读取引用与提交，并明确工作区、上游和远程状态未确认；可重试完整概览。

实际结果：

- `cargo fmt --check` 与严格 Clippy：退出码 0。
- macOS 全量普通 Rust：**158 项通过、0 项失败、13 项显式 ignored**；其中 `cargo test git::` 为 **38 项通过**。新增测试覆盖 unborn HEAD、候选数量截断、分页上限和损坏索引下的局部降级。
- 前端：`FRONTEND_GIT_OK`，**73 项断言通过**；完整 mock 为 `FRONTEND_SMOKE_OK`，0 JavaScript 异常、0 外部 HTTP 资源；批次定向 **44 项通过**，独立审查回归 **27/27 通过**。
- 新增 mock 覆盖候选重开与改选、手动路径和 Enter、unborn HEAD、三类截断提示、状态错误、完整概览降级与重试恢复。

macOS 真实 WKWebView 使用隔离 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 和五个合成项目执行操作矩阵：普通 main 仓库、两个都有提交的候选、一层空仓库加三层已有提交仓库、unborn HEAD 加已有提交的 feature，以及五层深处只能手动打开的仓库。实际核对了自动选择、候选重开和改选、完整路径键盘输入、unborn HEAD 的全部本地分支历史、关闭与焦点返回；普通仓库和手动深层仓库截图已逐张查看。主矩阵及最后一次焦点复查后，五个项目的 **180 个 `.git` 文件**路径、大小和修改时间与测试前完全一致。未创建或关闭 Terminal，未读取真实会话正文。

构建与安装：

- macOS：`cargo tauri build --bundles app` 成功；内层 `csm-app` 为 0.1.1 / arm64、**16,939,712 字节**，`codesign --verify --deep --strict` 通过，`otool -L` 无 libgit2 动态库。完整 App 已更新到 `/Applications/Claude Session Manager.app`；安装前副本保存在交付目录 `backup/Claude Session Manager-0.1.1-pre-audit-v2-20261201.app`。原已运行进程未由测试重启，需用户重新打开管理器后才会加载新安装的二进制。
- Windows 11 ARM64：Release 构建成功，`cargo test --release git::` 为 **38/38 通过**；独立 `csm-app.exe` 为 0.1.1、PE machine `0xAA64`、**15,465,472 字节**，无 libgit2 动态库依赖。本轮没有生成或安装 NSIS，也没有启动该产物进行 WebView2 GUI 验收。

本轮仍未覆盖真实超大仓库压力测试、Windows WebView2 Git 面板和安装器、系统浏览器中的 GitHub 深链实际跳转。轻量摘要后备只在原完整概览失败或超时后触发；超时后的 blocking Git 工作不能被强制取消。以上结果不表示“已经没有 bug”。

#### 2026-12-01 第三轮深度审查、故障注入与双平台回归

本轮没有停留在既有测试通过，而是继续复现并处理以下边界：

1. Unix 仓库路径的合法首尾空格在解析和摘要缓存 key 中原样保留；项目路径恰好是 home 时使用 `NO_SEARCH`，不能继承更上层仓库。Windows 根路径显示保留 `C:\`。Windows 首轮真实测试发现普通 Win32 的 `repo ` / `repo.` 会别名到 `repo`；现已在 canonicalize 前拒绝这些组件，避免误开另一个仓库。独立探针还确认当前 libgit2 不能只读打开 NT 扩展路径下真实存在的尾部空格仓库，因此不声称 Windows 支持这种目录名。
2. 嵌套扫描的 `truncated` 统一表示结果并非穷尽，包括安全上限、权限与目录项错误、非 UTF-8 名称和候选打开失败；部分结果不自动选择唯一候选。
3. 远程整体失败、单项失败、非 UTF-8 名称或 URL、32 项截断与真正无远程分开呈现；origin 在截断前排到最前。
4. 首次提交页记录 `walkTips`，后续页固定同一本地分支端点；外部移动 HEAD 或大量相同时间戳提交不再使分页重复或漏项。无效或超过 500 项的快照明确拒绝。
5. 分支、标签和提交引用标记采用硬处理上限；全部分支超过 500 个时明确报错，引用截断同时说明提交标记可能不完整。
6. 完整概览失败后的轻量摘要使用 `forceRefresh: true`，不混用旧 HEAD 缓存和新提交历史。
7. 批量预检只有“明确不支持该命令”才兼容降级；其他 IPC 错误中止。预检首次 await 前占用会话 key，避免单开插入；关闭或替换批次窗口通过 generation 取消跨 Provider 恢复。
8. 会话恢复与持久化去重使用 Provider、UUID 和文件路径的完整身份，不用同 UUID 的其他文件替代；实际打开数为 0 时不覆盖上次成功批次。
9. 批次元数据改用 capped reader，超过 2 MiB 在完整分配前拒绝，原文件保留。

最终实际结果：

- macOS debug 与 release Rust 均为 **171 项通过、0 项失败、13 项显式 ignored**；每轮 Git Rust 为 **50 项通过**。严格 Clippy 与 `cargo fmt --check` 退出码 0。
- 完整前端 mock：`FRONTEND_SMOKE_OK`，**114 条 PASS 记录**；Git 定向 **81 条**，批次定向按最终原始输出逐行计数为 **53 条**，审查回归 **27/27**。各前端运行均为 0 JavaScript 异常、0 外部 HTTP 资源。先前手工相加得到的批次 54 条与原始输出不一致，本文采用实际输出。
- Windows 11 ARM64 Release：**156 项通过、0 项失败、8 项显式 ignored**；`cargo test --release git::` 为 **50/50 通过**，包括 Windows 根路径和防别名测试。平台条件不同，ignored 数量和 Unix 权限测试覆盖不能直接套用 macOS 数字。

构建核对：

- macOS：`cargo tauri build --bundles app` 成功；`src-tauri/target/release/bundle/macos/Claude Session Manager.app` 内层为 0.1.1 / arm64、**16,959,744 字节**，strict codesign 通过，`otool -L` 无 libgit2 动态库。本轮没有覆盖 `/Applications`，原安装版进程保持运行。
- Windows：`cargo build --release` 成功；临时 `target\release\csm-app.exe` 为 0.1.1、PE machine `0xAA64`、**15,493,120 字节**。`dumpbin /dependents` 只有 Windows 系统与运行库 DLL，没有 libgit2 动态库。没有生成或安装 NSIS；核对后已删除 VM 临时源码、探针、构建目录和传输归档。

**真实 GUI 边界：** 本轮建立了 6 个合成仓库和 6 个隔离会话，准备验证同目录 `repo` / `repo␠`、部分扫描、非 UTF-8 远程、33 个远程、分页之间外部提交及关闭焦点。但 macOS 控制台处于锁屏状态，系统事件和无障碍树不能提供可操作的窗口内容；按约束没有绕过锁屏，所以这些点击与截图场景**未完成，不记为通过**。只读启动/停止对照中，6 个仓库共 **258 个 `.git` 文件**的路径、大小和 mtime 前后一致；这只证明该次进程启动/停止未改写元数据，不替代界面验收。测试进程按精确 PID 结束，夹具已清理。Windows WebView2 GUI 同样未运行，GitHub 深链未实际打开系统浏览器。

**同日解锁后的真实 WKWebView 补测：** 保留上述锁屏历史，在系统正常解锁、未修改 TCC 或安全设置后，用同一第三轮本地 Release App 和新的隔离合成夹具补做六场景，结果均通过：

- 普通 `repo` 与尾部空格 `repo ` 分别显示 `204bbac4` / `Plain repository` 和 `9dd762e5` / `Spaced repository`，没有混用路径或缓存。
- 部分扫描显示可读候选与不完整警告，未自动打开唯一候选；非 UTF-8 远程显示“状态不可用”而不是“没有配置远程仓库”；33 个远程显示最多 32 个、origin 优先的提示，提交历史均保持可读。
- 移动 HEAD 场景第一页为原 `314dfb70` 的 30 条。创建唯一故意外部提交 `ec3fd5bd` 后，旧快照第二页只补齐原 04–00，35 条原提交各出现一次，没有重复或混入新提交；手动刷新后才显示新 HEAD。
- Escape 与关闭按钮均关闭面板，随后 AX 读取到焦点回到项目 Git 触发按钮。即时 AX 读取曾先报告 WebArea，原始结果和关闭截图一并保留，不声称 WKWebView 的即时无障碍焦点树始终同步。
- 9 张窗口截图已逐张查看。仓库 1–5 的 `.git` 路径、大小和 mtime 前后不变；仓库 6 在外部提交后的新基线上，后续分页、刷新与关闭也未改写元数据。

证据保存在交付目录 `backup/csm-deep-audit-20261201/gui-resume-macos/`。测试 App 按精确 PID 关闭，原安装版进程保持运行，临时夹具在保存证据后清理。本次补测没有修改产品源码，也没有重新运行前述 Rust / 前端全套测试；Windows WebView2、安装版新二进制与系统浏览器深链仍不在通过范围内。

已知架构限制仍保留：超时不能强制取消正在执行的 libgit2 或文件系统阻塞工作，四个真正卡死的任务可能占满全部许可，使后续健康仓库请求得到 Busy。当前保持有界背压，不伪造释放许可；进程隔离或协作取消属于后续工作。本轮没有真实超大仓库压力测试，也不能据此声称“已经没有 bug”。

#### 2026-12-01 多 GitHub 远程归属修复与七项目真实 GUI 验证

真实项目 `crag3112-mcp-fix.20261126` 暴露出共享的远程选择问题：当前分支 `crag-v3.1.12-mcp-fix` 没有上游、`pushRemote` 或 `remote.pushDefault`，仓库同时存在 `origin → dofastted/claude-code` 和 `upstream → wiselinking/wise4api`。旧实现把 `origin` 当成默认关联，前端又只显示第一个远程，导致界面给出了没有本地配置依据的 GitHub 目标。

完成的全量扫描覆盖 112 个独立仓库，不进入已发现仓库的 worktree 继续递归；其中 7 个具有多个不同 GitHub 远程。除上述报告项目外，另外 6 个为 `sub2api`、`anything-analyzer`、`模型质量监测`、`claude注册`、`bridge_gui_sit` 和 `Kiro-Go`。第一次达到 30,001 个目录的扫描被明确视为截断结果，没有当作完整清单；最终结论来自正常结束的第二次扫描。

修复内容：

1. 当前分支关联按 `branch.<current>.pushRemote` → `remote.pushDefault` → `branch.<current>.remote` 读取；`origin` 不再是关联依据。
2. 没有明确配置时，只有所有可读取 GitHub 远程指向同一仓库（忽略大小写）才使用后备；多个不同仓库不生成默认按钮。
3. 面板列出每个远程及其自己的 GitHub 入口，关联按钮显示实际 `owner/repo`；存在多个仓库时解释关联来源或无歧义后备不可用。
4. 提交链接只在完整远程清单中的 GitHub 仓库唯一时生成，不使用当前分支配置猜测任意提交的归属。
5. 本地远程只提供仓库根地址。报告项目的当前分支没有上游或推送配置，因此无法从本地元数据证明历史推送目标，也无法推导用户给出的 `/tree/main/upstream` 子目录；修复没有把这些未知信息编成深链。

当前源码实际结果：

- macOS debug 与 release Rust 均为 **175 项通过、0 项失败、13 项显式 ignored**；每轮 Git Rust 为 **54 项通过**。新增覆盖多远程不按 origin 猜测、非 origin 跟踪远程、分支与全局 push 配置优先级、同仓库重复远程，以及多仓库提交链接抑制。
- 严格 Clippy 与 `cargo fmt --check` 通过。
- 文档同步后重新执行 `./scripts/check-source-only.sh --tracked`：`SOURCE_ONLY_OK mode=--tracked files=78 max_file_bytes=5242880 attachments=0`；文档禁用措辞检查通过。
- 完整前端 **114 条 PASS 记录**；批次定向 **53 条 PASS 记录**；Git 定向 **90 条 PASS 记录**并以 `FRONTEND_GIT_OK` 结束；独立审查回归为 **27 条 REVIEW_PASS**，另有 **53 条 PASS 断言记录**。
- Git 前端新增真实形状的 `origin → dofastted/claude-code` / `upstream → wiselinking/wise4api` mock，核对两个独立入口、无配置时不生成默认按钮、明确关联时显示实际仓库、歧义说明，以及不生成跨仓库提交链接。

真实 WKWebView 使用当前 debug 二进制、隔离配置和七条合成会话，对七个真实多远程项目逐一操作。报告项目分别显示 origin 与 upstream，没有默认顶部仓库按钮或猜测的提交链接；另外六个项目均显示其当前分支实际跟踪远程对应的 `owner/repo`，旧的错误 origin 没有换皮保留，各远程自己的入口仍然保留。`crag3112-mcp-fix.20261126`、`sub2api` 和 `anything-analyzer` 三张窗口截图已实际查看，其余项目通过 AX 树和精确断言核对；结束标记为 `REAL_GUI_ALL_ASSOCIATED_PROJECTS_OK`。

测试前后按相同 absolute git dir / common git dir 方法采集七个仓库的路径、文件大小和 `mtime_ns`，最终 before/after 快照逐字节一致，结束标记为 `ALL_SEVEN_REPOSITORIES_METADATA_UNCHANGED`。证据仅保存在本地交付目录 `backup/csm-deep-audit-20261201/remote-selection-real-gui/`；其中截图和 AX 输出含真实仓库路径及提交元数据，不作为公开文档图片。测试进程按精确 PID 关闭，原安装版进程保持运行，临时隔离夹具在保存证据后删除。

本轮没有点击 GitHub 深链、没有打开系统浏览器、没有调用 GitHub API，也没有执行任何 Git 写操作。没有针对本补丁运行 Windows 测试或 Windows WebView2，没有生成新的 Release App、安装器或安装到 `/Applications`；此前第三轮 Windows 156 项与 Git 50 项结果仅保留为历史记录，不能当成本次修复的 Windows 覆盖。

#### 2026-12-01 同 UUID 文件身份与 GitHub 关联状态深度复查

本轮继续先复现再修复，确认并处理五组问题：

1. **无效前置文件遮住同 UUID 的有效文件。** 旧预检在文件与运行状态校验前就写入 UUID-only 去重集合，导致后面的完整文件身份不再出现。新增 Rust 回归在修复前分别出现“预期 2 项、实际 1 项”和有效第二文件未进入 `ready` 的失败。修复后预检遍历 Provider + Session ID + 文件路径的完整身份，无效项不提前占用启动键，后续有效文件可以保留并启动。
2. **两个有效同 UUID 文件被静默去重。** 新增前端回归在修复前失败于“需要显式别名选择，而不是静默启动去重”。修复后即使没有无效项，别名也强制进入预检；默认只选一个可用文件，改选另一个时取消同 UUID 的其他选择，实际 IPC 只提交选中的文件。
3. **直接启动结果丢失重复项。** 旧启动计划丢弃后续同 UUID 项且不产生结果行。现在后续别名返回 `status: "duplicate"` 和 `duplicates` 汇总；无效前置项仍保留为结果证据，但不会阻止后续有效别名。启动计划通过注入 fake launcher 测试，没有调用 AppleScript 或创建 Terminal。
4. **显式配置不可读被误述为普通多仓库歧义。** 真实 WKWebView 中，非法 `branch.main.pushRemote` 已能阻止后备关联，但界面只显示“存在多个 GitHub 远程”。`GitSummary` 新增 `githubAssociation`，区分 `explicit`、`unique`、`unresolved`、`unreadable`；显式配置不可读时不后备、不生成顶部默认关联，并与“配置存在但目标不是 GitHub”分别说明。提交归属仍由完整远程清单独立判断。
5. **文档一致性核对复现分支关联与提交归属混写。** 唯一 GitHub 远程可以独立确认提交链接时，unreadable 或显式非 GitHub 的工具栏却一概声称“也未生成提交链接”；显式 GitHub 关联遇到多仓库提交歧义时，详情又误称该显式远程没有 GitHub 地址。新增回归在修复前记录 `COPY_CHECK_OBSERVED {"explicitAssociated":false,"uniqueUnreadable":false,"uniqueExplicit":false}` 并失败。修复后保留独立唯一仓库提交链接，不再作绝对否认；只有 `summary.github` 为空的显式关联才使用非 GitHub 说明，显式 GitHub 的多仓库提交歧义回到通用归属说明。

最终原始结果：

- macOS debug 与 release Rust 均为 **187 项通过、0 项失败、13 项显式 ignored**；关联状态修改后的 Git 定向 Rust 为 **63 项通过、0 项失败**。严格 Clippy `--all-targets -- -D warnings` 退出码 0；`cargo fmt` 后最终 `cargo fmt --check` 退出码 0。
- 完整前端 **114 条 PASS 记录**并以 `FRONTEND_SMOKE_OK` 结束；Git 定向 **107 条 PASS**、批次定向 **62 条 PASS**，分别以 `FRONTEND_GIT_OK`、`FRONTEND_BATCH_OK` 结束；独立审查前端 **53 条 PASS**，汇总为 `REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0`。
- 新增回归覆盖无效/有效同 UUID 文件顺序、两个有效别名的显式互斥选择、只提交改选后的文件、显式重复结果、unreadable 与 explicit non-GitHub 的不同界面说明，以及唯一仓库提交链接和显式 GitHub 多仓库歧义的交叉场景。复现与修复日志保存在交付目录 `backup/csm-deep-audit-20261201/remote-followup-audit-20261201/`。
- 最后前端修正及文档同步后，`./scripts/check-source-only.sh --tracked` 输出 `SOURCE_ONLY_OK mode=--tracked files=78 max_file_bytes=5242880 attachments=0`；全部 Markdown 的禁用措辞检查为 0 命中。

在最后的交叉场景文案修正前，使用当时最新 debug 二进制、隔离 HOME / Claude / Codex / 缓存目录、三个合成仓库和三条合成 Claude 会话完成真实 WKWebView 复验：

- **显式配置不可读：** 该多远程场景没有后备默认 GitHub 仓库或提交链接，界面明确指出当前分支显式远程配置不可读。
- **远程清单部分失败：** 可读 origin 保留，部分错误被披露，不显示成“没有远程”；缺少提交链接的原因可见。
- **远程清单截断：** 33 个远程实际显示 32 个（origin 与 a-00 至 a-30），明确披露截断；origin 只按显示规则保留，不被描述为推送目标，也不生成猜测的提交链接。

三张当时窗口的截图均已实际查看。三个仓库的 **126 条元数据记录**按路径、大小和修改时间前后比较完全一致；测试 App 按精确 PID 关闭，原安装版进程保持运行，隔离夹具在保存证据后删除。真实 GUI 证据位于上述目录的 `final-gui/`，关联状态初修的完整回归日志在 `final-regression-v3/`；旧包装脚本在失败后写出的成功标记已隔离并在 `final-regression/NOTICE.md` 说明。最后交叉场景修复的复现日志为 `repro-commit-attribution-copy-before.txt`，修复后 Git 定向日志为 `fix-commit-attribution-copy-frontend-git.txt`，其余最终前端日志以 `final-copy-frontend-*.txt` 保存。

**同日继续的真实 WKWebView 补验：** 按继续验证的指示重新执行 `cargo build --manifest-path src-tauri/Cargo.toml`，使用当前 debug、三个新的合成仓库和三条新的隔离合成会话验证最后的交叉场景：

- `unique-unreadable`：不可读分支配置不触发顶部后备，唯一 GitHub 仓库对应的提交按钮仍可见，工具栏不再绝对否认提交链接。
- `unique-explicit-nongithub`：显式非 GitHub 分支目标不触发顶部后备，另一个唯一 GitHub 远程对应的提交按钮仍可见。
- `explicit-github-ambiguous`：顶部保留显式 upstream 仓库，origin / upstream 各自入口保留；详情使用通用多仓库归属说明，不误称显式远程为非 GitHub，也不生成提交链接。

三个场景的 AX 树、窗口截图和逐项结果位于 `post-copy-macos-gui-20261201/`，三张新截图均已逐张查看。三个仓库共 **120 条 `.git` 元数据记录**前后完全一致；测试 PID 46673 已关闭，隔离目录已删除。首次测试实例出现空白窗口且没有 WebArea，未记为通过，已按精确 PID 44621 关闭并保留空白截图；没有仅凭该次启动判定产品回归，第二实例采用此前已验证的完整隔离环境后完成上述场景。全程未点击 GitHub 深链，未创建或关闭 Terminal。

**覆盖边界：** 批次 UI 是 mock，后端启动计划使用 fake launcher，本轮没有执行真实 Terminal 批量恢复；最后的分支关联 / 提交归属交叉场景修复已在重新构建的当前 debug 上补做真实 WKWebView 复验；没有针对这些最新修改重跑 Windows 或 Windows WebView2；没有更新、重启或覆盖安装版；没有点击 GitHub 深链或验证系统浏览器；没有生成 Release App、DMG、NSIS 或其他安装包。上述结果不能扩展为所有问题均已消除。

#### 2026-12-01 Windows 11 ARM64 当前源码补验与跨平台修正

随后在指定 Windows 11 ARM64 VM 中用新的隔离临时目录传输当前源码，使用 Visual Studio 自带 CMake、合成会话和合成仓库完成实际构建与验证。没有生成或安装 NSIS，没有操作现有 WindowsTerminal、真实 Codex daemon 或用户管理器，也没有停止、挂起或回滚 VM。

首次 Release 全量测试实际为 **165 通过、3 失败、8 ignored**。三项失败全部是新增同 UUID 文件身份场景：`terminal_batch_preview_preserves_a_valid_file_after_an_invalid_same_uuid_entry`、`terminal_batch_preview_preserves_two_valid_same_uuid_file_identities`、`terminal_batch_launch_validates_aliases_before_reporting_duplicates`。根因是测试把 Unix `/bin/sh` 填作 CLI 夹具，Windows 在启动计划阶段正确拒绝该不存在的路径；不是通过删除断言或绕过文件校验处理。夹具改为当前平台真实存在的 `current_exe()` 后，Windows 定向测试 **5/5 通过**，macOS 同组为 **5 通过、1 ignored**，生产启动校验保持原样。

Windows Rust 1.100 的严格 Clippy 还实际指出两处 macOS Rust 1.94 未报告的写法：远程 URL 的 SCP-like 分支可用 `?` 保留原有 `None` 返回，命名批次可按 `Reverse(saved_at_ts)` 排序。两处按等价变换修改，Git 类型定向 **8/8**、批次存储定向 **3/3** 通过，随后重跑全部回归。

最终结果：

- macOS debug 与 release 均为 **187 通过 / 0 失败 / 13 ignored**；严格 Clippy 与 `cargo fmt --check` 退出码 0。
- Windows Release 为 **168 通过 / 0 失败 / 8 ignored**，全量日志中 `git::` 为 **59 项通过**；`cargo clippy --release --all-targets -- -D warnings` 退出码 0。
- Windows 独立 `csm-app.exe` 为 **15,506,944 字节**，`FileVersion` / `ProductVersion` 均为 0.1.1，PE machine `0xAA64`；最终 `dumpbin /dependents` 只有 Windows 系统与运行库 DLL，没有 libgit2 动态库。
- 前端重新执行为完整 **114 条 PASS**、批次 **62 条 PASS**、Git **107 条 PASS**、独立审查 **53 条 PASS / 27/27 场景通过**，各成功标记保持不变。
- VM 的 stable 工具链没有 rustfmt 组件，Windows `cargo fmt --check` 因此**未执行**；没有为测试擅自安装组件，不能把 macOS 格式结果写成 Windows 也已执行。

真实 WebView2 使用最终 Release EXE、三个合成仓库和三条隔离合成会话，直接驱动应用页面而不是 Chrome UA 模拟。`unique-unreadable` 与 `unique-explicit-nongithub` 都保留独立唯一仓库的提交链接且不产生顶部后备关联；`explicit-github-ambiguous` 保留 `other-owner/beta` 顶部显式关联，不生成提交链接，并使用通用多仓库归属说明。结束标记为 `WINDOWS_GIT_WEBVIEW2_ALL_OK scenarios=3 metadata=120 externalLinks=0 jsExceptions=0`。三张页面截图均已逐张查看，120 条 `.git` 元数据记录前后一致，0 JavaScript 异常、WebView 页面 0 意外外部 HTTP 资源请求、0 次 `open_external_url` 调用。最终测试 PID 1892 及其 WebView2 子进程均已退出。

首次 GUI 驱动没有得到 CDP 页面，已失败退出、未记为通过，120 条元数据未变。诊断确认调试参数确实进入本次 WebView2，但额外重定向 `LOCALAPPDATA` / `USERPROFILE` / `HOME` 的测试环境没有产生监听；改用与既有 Windows 套件一致的环境后，CDP 正常显示 `http://tauri.localhost/` 页面。该启动问题按测试驱动环境处理，没有据此宣称产品缺陷或产品通过。Provider、Git 全局配置、缓存和 WebView 数据在最终运行中分别隔离。**后续勘误：** 当时用 `APPDATA` 隔离更新设置的假设不成立，Windows `dirs` 实测仍使用真实 Known Folder；该轮不能证明更新设置隔离，也未审计 Rust 后端更新请求。后续使用显式 `CSM_UPDATE_CONFIG_DIR` 补验，不据此改写已通过的 Git 场景与仓库元数据结论。

证据位于交付目录 `backup/csm-deep-audit-20261201/windows-current-source-20261201/`：其中保留首次失败日志、跨平台修正前日志、最终 Rust/构建日志、三场景文本与截图、网络清单、元数据对照和测试驱动。VM 临时源码、测试 EXE、全部 GUI/诊断夹具及共享传输目录已清理，清理前本次拥有的 App 与 WebView2 进程均为 0。

本轮仍没有执行真实 Terminal 批量恢复或完整 Windows Terminal/daemon GUI 套件；批次 UI 仍依赖 mock 与 fake launcher。没有更新、重启或覆盖安装版，没有点击 GitHub 深链或验证系统浏览器，没有实测新构建的 Windows 更新面板，也没有生成 Release App、DMG、NSIS 或其他安装包。Windows x64、MSI、Explorer、自启动真实切换、原生标签聚焦和真实 `.ps1` Provider 完整恢复仍不在覆盖范围内；这些结果不能扩展为所有问题均已消除。

#### 2026-12-01 Windows 更新设置隔离勘误与真实更新网络验收

继续补验时发现上一节把 `APPDATA` 写成更新设置隔离手段并不成立。`dirs 5/7` 在 Windows 通过 `SHGetKnownFolderPath(FOLDERID_RoamingAppData)` 获取目录；VM 中实测子进程 `APPDATA=C:\CSM-Windows-Update-20261201\sentinel-roaming` 时，Known Folder 仍返回真实用户 Roaming 路径。因此此前 Git 驱动不能证明更新设置已隔离，CDP 页面网络清单也不能证明 Rust 后端没有更新请求。相关文字已收窄，但不改写此前已通过的 Git 关联断言和仓库元数据结论。

为避免任何真实用户更新设置读写，`src-tauri/src/update_checker.rs` 新增显式 `CSM_UPDATE_CONFIG_DIR`：设置后应用直接在该目录读写 `update-settings.json`，未设置或空值仍走原 Known Folder / 用户配置路径。新增纯路径单元测试，Windows 与 macOS 更新模块定向均为 **9/9 通过**。该入口同时用于后续 Git 驱动的哨兵隔离，不依赖 `APPDATA`。

本轮初次 Windows 构建另因 macOS 归档产生 `src-tauri/capabilities/._default.json` 和 `src/vendor/tabler/._LICENSE` 而失败，Tauri 报告 capabilities 不是有效 UTF-8。两个文件只存在于本轮新建的 VM 传输副本，确认后仅从该副本删除并增量重建；主机产品文件未被删除，最终构建通过。一次 Parallels 后台 Node 调用在创建夹具前返回工具参数错误，未启动 App、未记为通过；实际验收使用同步 PowerShell 驱动并保存完整成功输出。

最终静态与普通回归：

- macOS debug 与 release 均为 **188 通过 / 0 失败 / 13 ignored**；严格 Clippy 与 `cargo fmt --check` 通过。
- Windows Release 为 **169 通过 / 0 失败 / 8 ignored**，全量日志中的 Git Rust 仍为 **59 项通过**；`cargo clippy --release --all-targets -- -D warnings` 通过。
- 最终独立 EXE 为 **15,507,456 字节**，`FileVersion` / `ProductVersion` 均为 0.1.1，ARM64；`dumpbin /dependents` 没有 libgit2 动态库。
- 四套前端重新执行为 **114、62、107、53 条 PASS**，成功标记保持不变。Windows rustfmt 组件仍缺失，该平台格式检查未执行。

真实 Windows 更新面板使用独立 Release、一个合成 Claude 会话、真实 WebView2 和 `CSM_UPDATE_CONFIG_DIR`，没有 mock IPC。启动自动检查默认公开仓库得到 `v0.1.1`，与当前 EXE 相同且无横幅；随后选择公开 `cli/cli`，得到当时最新稳定 `v2.106.0` 和精确发布页 `https://github.com/cli/cli/releases/tag/v2.106.0`，显示高版本横幅。忽略后后台真实重查保持 `dismissed=true` 且不重新显示横幅，手动重查可明确重看；切回默认仓库后旧忽略清空，同版本状态恢复。五次检查具有五个不同 `checked_at`，结束标记为：

```text
WINDOWS_UPDATE_REAL_NETWORK_ALL_OK checks=5 sameVersion=1 higherVersion=1 dismissed=1 externalOpen=0 jsExceptions=0
```

五张更新场景截图已逐张查看。0 次 `open_update_release`，未点击发布页、未打开系统浏览器、未下载附件。WebView 页面资源请求单独核对为 0 意外外部请求；五次预期 GitHub 后端请求由真实 IPC 结果、仓库/版本/发布页字段和独立时间戳证明，不与页面网络清单混写。

同一最终 EXE 又重跑 `unique-unreadable`、`unique-explicit-nongithub`、`explicit-github-ambiguous` 三项 Git 场景。启动时实际读取到隔离文件中的 `example-owner/isolation-sentinel` 且 `auto_check=false`，结束时该文件保持不变；三场景通过，0 次更新检查、0 次外部链接调用，120 条 `.git` 元数据记录前后一致。三张新截图已逐张查看。结束标记为：

```text
WINDOWS_GIT_WEBVIEW2_ALL_OK scenarios=3 metadata=120 externalLinks=0 updateChecks=0 jsExceptions=0
```

最终更新测试 PID 6840 的 WebView2 子进程为 0；Git 测试 PID 2044 及整个测试根的 owned App / WebView2 均为 0。VM `C:\CSM-Windows-Update-20261201` 与主机传输目录已删除，证据、驱动和原件备份保存在 `backup/csm-deep-audit-20261201/windows-update-real-network-20261201/`。未停止或回滚 VM，未操作 Terminal/daemon，未生成安装器或覆盖安装版。

该轮当时仍未覆盖最新真实 Terminal 批量恢复与完整 Windows Terminal/daemon 套件；下一节已补做。安装版新二进制、系统浏览器实际深链、Windows rustfmt、Windows x64/MSI/Explorer/自启动真实切换和真实超大仓库压力测试仍未覆盖。真实更新验收只覆盖上述公开仓库与当时 Release 状态，不保证以后仓库配置或其他网络环境，也不表示没有其他 bug。

#### 2026-12-01 当前 Windows 真实 Terminal/daemon 隔离套件

使用同一产品源码重新传输并构建 Windows Release，确认传输副本没有 AppleDouble 文件且未携带旧 `target`。最终独立 EXE 为 **15,507,456 字节**、`FileVersion` / `ProductVersion` 0.1.1、PE machine `0xAA64`；`dumpbin /dependents` 无 libgit2 动态库。首次辅助构建被 Windows PowerShell 5.1 将 Cargo 正常 stderr 进度转为终止 `NativeCommandError`，未出现产品编译错误；保留记录并修正辅助脚本后，实际 Release 构建在 5 分 59 秒完成。

本轮补强了套件自身的更新隔离：生成器创建独立 `update-settings.json`，包含 `example-owner/terminal-isolation-sentinel` 与 `auto_check=false`；驱动显式传入 `CSM_UPDATE_CONFIG_DIR`，通过真实 `get_update_settings` IPC 读回哨兵，并要求结束后设置字节不变、0 次显式 `check_for_updates` / `open_update_release` 调用。该计数不伪装成独立的 Rust 网络抓包；启动自动检查由读回的关闭状态和更新模块控制流约束。

真实套件 run ID 为 `CSM-WIN-1796135967190-8437e8`，结果包括：

- WebView2 列表、详情、Markdown、固定快照反向分页、收藏、Codex SQLite、UNC 路径、长短与并发导出全部通过；导出清理无警告。
- 4 次成功启动调用均在 `launch.log` 记录 `stable_ms=1000`，覆盖 5 个交互 Provider。三个并存原生窗口分别为 Claude 双标签、并发单标签、Codex 单标签；Codex 关闭后重开另有独立 UIA/HWND 证据。
- 8 路同 UUID、不同 backing path 的直接 IPC 并发只启动 1 个 Provider 和 1 个 owned 标签，其余 7 路明确拒绝重复。
- 失效 cwd、Provider 立即退出、Trust 未启动 3 种负向路径均未误报 opened。CLI 来源隔离 daemon 不阻止 Codex 关闭后重开，VS Code 来源对照仍保守拦截；重开获得新交互 PID。
- 0 JavaScript 异常、0 意外 WebView 外部资源请求、0 模型提示；更新哨兵与 `auto_check=false` 读回一致，0 次显式更新/发布页 IPC，设置文件字节不变。
- 两张 WebView 截图和四张原生 Terminal 截图均已逐张查看，只见合成内容。原生可见标签文字有截断，完整标题由 UIA 断言，未以截图中的前缀替代完整身份。

```text
WINDOWS_GUI_SMOKE_OK run=CSM-WIN-1796135967190-8437e8 nativeWindow=3 nativeTabs=4 providers=5 sequence=claude_then_codex negativeLaunchGuards=3 codexReopen=1 daemonSourceGuards=2 concurrentAliasRequests=8 concurrentAliasOpened=1 updateNetworkCalls=0 updateSettingsUnchanged=1
OWNED_TERMINAL_TABS_CLOSED=6
OWNED_TERMINAL_TABS_REMAINING=0
OWNED_PROVIDER_PROCESSES_STOPPED=2
OWNED_DAEMON_PROCESSES_STOPPED=2
OWNED_INTERACTIVE_PROVIDER_PROCESSES_STOPPED=0
OWNED_PROVIDER_PROCESSES_REMAINING=0
```

交互 Provider 随 owned 标签关闭自然退出，最终主动停止的只有两个经过精确路径、脚本与角色核验的隔离 daemon。独立 postflight 同样核实 owned 标签/进程为 0、设置不变，但其最初 WindowsTerminal PID 基线检查失败。后续只读探针反复看到随 Parallels 命令生命周期变化的 `WindowsTerminal.exe -Embedding` PID；因此不能把初始 PID 当作持久用户 Terminal 基线，也不能声称既有 Terminal 进程身份已证明不变。没有按 PID 或进程名停止 WindowsTerminal，没有调用父窗口 Close；初始失败和探针原始摘要均保留。

主机独立证据复核确认 4 次稳定启动、5 个交互 Provider、2 个隔离 daemon、4 个原生阶段、并发/重开身份、网络清单和更新设置。复核器最初分别遇到 PowerShell UTF-8 BOM 与 UTF-16LE 日志读取失败，只修正读取器后通过，原始证据未改写。随后在 owned 对象仍为 0 且证据 run ID 匹配的前提下删除 VM `C:\CSM-Windows-Terminal-20261201`。未停止、挂起、回滚或删除 VM，未生成安装器、更新安装版、commit 或 push。

证据、驱动、文档原件与失败记录位于 `backup/csm-deep-audit-20261201/windows-terminal-current-20261201/`。仍未覆盖安装版新二进制、系统浏览器实际深链、Windows rustfmt、Windows x64/MSI/Explorer/自启动真实切换、真实 `.ps1` Provider、官方 CLI 完整 TUI 和真实超大仓库压力测试；持久用户 Terminal 身份不变也未由本轮证明。上述通过项不表示没有其他 bug。

#### 2026-12-01 持久 Terminal UIA 基线补验

针对上一节的 PID 基线失败，先用只读探针确认：Parallels 的短暂 `WindowsTerminal.exe -Embedding` 也可能有可见 UIA 窗口，不能只排除无窗口进程；当前 console HWND 与 Terminal 顶层 HWND 也不相同，但 `GetAncestor(consoleHwnd, GA_ROOTOWNER)` 与后者精确一致。Node 启动的 PowerShell 子进程在该执行通道中 `GetConsoleWindow()=0`，因此改由外层 PowerShell 计算 owner HWND，通过 `CSM_TEST_EXCLUDE_TERMINAL_HWND` 传递；若子进程同时存在 console，脚本会要求环境值与实际 owner 一致。

新 `smoke-tests/windows/terminal-baseline.ps1` 只排除这个执行通道窗口，对其余 Terminal 顶层 UIA 窗口记录 HWND、PID、进程启动时间、可执行路径、离屏状态、标签数量与排序后的 Runtime ID，不读取或输出既有标签标题。主驱动在 App 启动前及所有 owned 清理后各捕获一次，并把 `WINDOWS_GUI_SMOKE_OK` 移到基线验证之后；任何外部窗口或标签身份变化都会使套件失败。

新一轮 run ID 为 `CSM-WIN-1796140214193-c97f46`，排除的 runner owner HWND 为 1704622。前后两次均为 `exclusion_source=environment`、`excluded_terminal_window=true`，并与 `runner-harness.json` 对账；`external_windows` 完全一致且均为 0。完整套件其余断言、4 次 1000 ms 稳定启动、5 个交互 Provider、2 个隔离 daemon、8 路同 UUID 只开 1 个、Codex 重开、更新隔离、六张截图查看与独立证据复核全部通过：

```text
OWNED_TERMINAL_TABS_CLOSED=6
OWNED_TERMINAL_TABS_REMAINING=0
OWNED_PROVIDER_PROCESSES_STOPPED=2
OWNED_DAEMON_PROCESSES_STOPPED=2
OWNED_INTERACTIVE_PROVIDER_PROCESSES_STOPPED=0
OWNED_PROVIDER_PROCESSES_REMAINING=0
EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=0
WINDOWS_GUI_SMOKE_OK run=CSM-WIN-1796140214193-c97f46 nativeWindow=3 nativeTabs=4 providers=5 sequence=claude_then_codex negativeLaunchGuards=3 codexReopen=1 daemonSourceGuards=2 concurrentAliasRequests=8 concurrentAliasOpened=1 updateNetworkCalls=0 updateSettingsUnchanged=1 externalTerminalBaseline=1
```

首次完整 Release 编译用时 5 分 09 秒；移除测试副本中误带入的 `.git` 后，最终构建复核为 1.49 秒，EXE 为 15,507,456 字节、0.1.1、PE machine `0xAA64`。干净归档为 111 个条目、92 个文件，其中 4 个是主机已有且被 Git 忽略的生成 Schema，当前可暂存源码、文档与资源为 88 个；Windows 构建额外生成的 `src-tauri/gen/schemas/windows-schema.json` 单独对账，不计入上述 92 个文件。主机用户仓库未执行暂存或提交，VM 副本中的 259 个 `.git` 文件已删除，准备偏差及路径清单保留。主机独立复核确认全部结果后，受限清理再次要求 owned 标签/进程为 0，并删除 VM `C:\CSM-Windows-Terminal-UIA-20261201`；未停止或回滚 VM。

证据位于 `backup/csm-deep-audit-20261201/windows-terminal-uia-baseline-20261201/`。`external_windows=0` 只覆盖两次捕获时非执行通道的 Terminal 顶层 UIA 窗口；不覆盖纯后台进程、其他终端程序或捕获间隔内短暂出现又消失的外部窗口，也不表示存在其他用户 Terminal 时已逐一验证其持久身份。安装版、系统浏览器实际深链、Windows rustfmt、x64/MSI/Explorer、自启动真实切换、真实 `.ps1` Provider、官方 CLI 完整 TUI 与真实超大仓库压力测试仍未覆盖；通过项不表示没有其他 bug。

### 真实 `.ps1` Provider 修复与最终二进制复验（2026-12-02）

真实 Windows `.ps1` 路径先建立失败回归再修复。修复前 run `CSM-WIN-1796143127604-5840e9` 中，合成 `claude.ps1` 已在 owned PowerShell 进程内持续运行，没有派生 Node 子进程；argv、cwd、隔离配置和 Process `Bypass` 均精确，原生 Terminal 也有一个 owned 窗口和标签，应用却返回 `0/1` 与“未执行自动清理”。原始失败、截图、owned 清理和独立复核保存在 `before/`。

修复只严格识别本应用生成的完整包装：进程必须是 Windows PowerShell，argv 必须精确为 `-NoLogo -NoExit -EncodedCommand <canonical-base64>`，解码必须是合法 UTF-16LE，脚本必须完整匹配环境前缀、Process 执行策略、`Set-Location`、`.ps1` 路径和精确 Provider/session 参数；不接受任意 Base64 子串、`pwsh`、额外参数或尾随命令。recorded PID 路径也先核对包装内的 UUID，避免“没有明文 UUID”的旧后备把另一个会话误判为同一会话。畸形 Base64、非法 UTF-16、错误 Provider/UUID/config、非 `.ps1`、缺少 policy 或环境前缀等负向回归均已加入。

Windows Rust 1.100 严格 Clippy 随后实际拒绝 `chunks_exact(2)`，源码改为在偶数长度守卫后使用 `chunks(2)`。这使 EXE 从 15,523,328 变为 **15,521,792 字节**，所以此前成功 run `CSM-WIN-1796143954214-e96b4d` 和 `CSM-WIN-1796144451301-641914` 仅保留在 `after-pre-clippy/` 与 `full-after-pre-clippy/`，不继承为最终结果。

最终 15,521,792 字节、0.1.1、PE machine `0xAA64` 的 EXE 上重新得到：

- Windows Release 普通 Rust **174 通过 / 0 失败 / 8 ignored**，严格 Release Clippy 通过；macOS debug / release 普通 Rust 均为 **193 通过 / 0 失败 / 13 ignored**，严格 Clippy 与格式检查通过。
- 新 PS1 run `CSM-WIN-1796145917677-07216b`：`opened=1`、无 Node 子进程、一个 owned 窗口/标签、稳定核实 1000 ms，argv/cwd/config/Process policy 精确；owned 标签剩余 0，外部 UIA 基线不变。
- 新完整 run `CSM-WIN-1796146172129-1e402e`：4 次启动均稳定 1000 ms，5 个交互 Provider、2 个隔离 daemon、8 路同 UUID 只启动 1 个、Codex 关闭后重开、3 种负向保护均通过；6 个 owned 标签与 owned Provider 剩余均为 0，更新设置字节不变，0 次显式更新 IPC，0 个意外 WebView 外部请求，外部 UIA 基线不变。
- PS1 截图与完整套件六张截图均已逐张实际查看，独立证据复核通过。首次最终证据回传因主机路径未映射到共享目录而出现 `ENOENT`，未记为复核通过；原始 guest-local 副本保留，改用显式共享路径后重新收集并复核。

证据、原始失败、补丁、驱动和复核器位于 `backup/csm-deep-audit-20261201/windows-ps1-provider-20261202/`。主机独立复核后，清理脚本重新执行完整 `Verify → Execute`，核对 9 个记录 Provider PID 和 0 个 owned 标签，删除 VM `C:\CSM-Windows-PS1-20261202`；路径映射错误产生的 17 文件副本也按精确清单单独删除，父目录保留。最终只读 postflight 为两个目标均不存在、owned 标签 0。未停止或回滚 VM。上述结果覆盖真实 PowerShell 中的合成 `.ps1` Provider，不等于官方账号 Claude/Codex 完整 TUI 恢复；截至该轮，安装版新二进制、系统浏览器实际深链、Windows rustfmt、x64/MSI/Explorer、自启动真实切换和真实超大仓库压力测试仍未覆盖，也不表示没有其他 bug。

### GitHub 地址修复后的 macOS 安装版复验（2026-12-02）

用户确认 `anything-analyzer` 的真实推送仓库应为 `zhumengkang/anything-analyze` 后，先备份原 Git 配置与旧 App，再把 `remote.private.url` 从带 `r` 的地址更新为 `https://github.com/zhumengkang/anything-analyze.git`；`origin`、当前分支配置和已有工作树变更未改动。除这次用户授权的 remote URL 更新外，没有执行 fetch、push、checkout、commit 或其他仓库写操作。

随后用当前源码执行 `cargo tauri build --bundles app`，产出 17,002,992 字节、0.1.1 的 App；`codesign --verify --deep --strict` 通过，构建产物与安装文件逐字节一致。安装前完整备份旧 App，旧管理器通过 Apple Event 正常退出后替换 `/Applications/Claude Session Manager.app`，再正常打开新管理器。

新安装版使用真实仓库本地元数据、隔离配置和合成会话，在真实 WKWebView 中打开 Git 面板并刷新：

```text
在 GitHub 打开 zhumengkang/anything-analyze
origin · https://github.com/Mouseww/anything-analyzer
private · https://github.com/zhumengkang/anything-analyze
存在多个 GitHub 远程；上方仓库按钮使用当前分支明确关联的远程。
```

顶部与 `private` 行均为无 `r` 地址，`Mouseww` 只保留在 `origin` 行，多个 GitHub 远程时不生成提交链接；0 次外链点击，测试 App 按持有 PID 退出，隔离夹具已删除，未读取或记录真实会话正文。安装前旧 App 的备份与替换前文件身份一致。

边界：本次安装版复验只覆盖 GitHub 地址面板、安装包身份和真实启动；没有重跑安装版的完整 Terminal、官方账号 Claude/Codex CLI、Windows 套件或真实超大仓库压力测试，没有生成 DMG，没有点击 GitHub 深链，也没有用 GitHub API 或 `git ls-remote` 证明远端改名。新 App 仍是 ad hoc 签名，不含 Developer ID 或 Apple 公证。证据见 `backup/csm-deep-audit-20261201/github-address-audit-20261202/install-20261202/README.md`。

### 多值 fetch / push 远程地址修复（2026-12-02）

针对同日远程地址审计中的多值配置问题，当前源码已完成修改；用户继续后，已用当前源码重新构建并替换 `/Applications/Claude Session Manager.app`。

- Git 后端不再只取一个 `remote.<name>.url` / `pushurl`：概览 DTO 保留全部抓取地址与有效推送目标，每个地址携带自己的显示形式和 GitHub 身份。第一个 `url` 是抓取主地址；存在 `pushurl` 时推送目标为全部 `pushurl`，否则为全部 `url`。
- 显式关联只有在全部推送目标可读、全部是 GitHub、且都指向同一仓库时才生成顶部按钮；多 `pushurl` 中任一目标不同、非 GitHub 或不可读都会抑制，不再挑其中一个。
- 唯一仓库后备改为从抓取主地址取候选，并要求所有可读取的 GitHub 推送目标一致；任一远程地址或 `pushurl` 不可读时直接返回无关联，提交链接也保持空缺。
- 只有 `pushurl` 的远程不再被当成“无法读取”而丢弃，会显示为纯推送目标；不可读的 `pushurl` 不会再用抓取地址冒充推送地址。
- 前端逐条显示 `fetch`、`push`、`fetch / push` 或 `其他`，每个 GitHub 地址保留自己的入口；顶部“提交链接”提示改为条件式文字，不再与详情中的“未生成提交链接”冲突。
- 远程列表的 32 项显示上限只影响列表，不参与提交归属判断；前端不再把显示截断列为提交链接缺失原因，mock 增加断言确认存在唯一仓库时，列表截断不会抑制提交链接。
- 本地文件路径按路径处理，不再去掉 `.git` 或截断 `#` / `?`；HTTP/SSH 地址的 scheme 端口保留，文档不再声称端口被剥离。

实际执行：

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
./smoke-tests/run-frontend-smoke.sh ./frontend-git.mjs
```

结果：

- Rust 全量 **199 项通过，0 项失败，13 项显式 ignored**；其中 `git::` 定向 **69 项通过**。新增用例覆盖多 `url` 顺序、GitHub 在后时的抓取主地址、多个不同 / 相同仓库的 `pushurl`、不可读 `pushurl`、只有 `pushurl` 的远程和本地路径显示。
- 严格 Clippy 退出码 0；`cargo fmt` 完成。
- 前端 Git mock 通过，新增端点用例核对 `fetch / push` 与 `push` 标注、每个地址独立 GitHub 按钮、远程行部分不可读提示、只有 `pushurl` 的远程不升级为顶部关联，以及推送端点参与多仓库提示。
- 同一轮还重跑了前端主流程、批次和审查回归：`FRONTEND_SMOKE_OK`、`FRONTEND_BATCH_OK`、`REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0`，均无浏览器 JavaScript 异常，也没有外部 HTTP 资源请求。
- 已执行 `cargo tauri build --bundles app` 并替换 `/Applications` 安装版。新安装二进制 17,009,200 字节，`codesign --verify --deep --strict` 通过，安装包与构建产物逐字节一致。
- 安装版在真实 WKWebView 中用隔离合成仓库验证：同一 `origin` 的两个 `url` 和两个 `pushurl` 分别显示为 `fetch / push`、`其他`、`push`；两个 GitHub 端点各有自己的入口；推送目标不一致时不生成顶部关联和提交链接，并显示原因。测试进程按持有 PID 结束，窗口查询为空，合成夹具随后删除。
- 安装版又用七个真实本地仓库和七条合成会话完成地址矩阵：`crag3112-mcp-fix.20261126`、`sub2api`、`anything-analyzer`、`模型质量监测`、`claude注册`、`bridge_gui_sit`、`Kiro-Go` 全部通过打开与刷新复验；`claude注册` 的两个 `pushurl` 均显示，`anything-analyzer` 显示无 `r` 的 `zhumengkang/anything-analyze`。测试前后七个仓库的 Git 元数据记录逐项一致，真实管理器进程保持存活，未生成跨仓库提交链接。
- 未访问 GitHub、未点击外链、未读取真实会话正文、未修改真实 Git 配置、未执行 fetch / push / checkout / commit；未生成 DMG 或 Windows 构建。安装与验证证据位于 `backup/csm-deep-audit-20261201/multi-url-fix-20261202/install-20261202/`。

### 完整 macOS Terminal 与官方 CLI 复验（2026-12-02）

用户要求跑完整套件后，在同一当前源码上重新执行四项 opt-in 真实 Terminal / CLI 测试，全部通过；其中 `real_claude_codex_native_tabs_smoke` 使用真实官方 Claude 和 Codex CLI，其余三项使用隔离合成 Provider 或 `/bin/sleep` 夹具：

```text
tests::real_terminal_batch_smoke
  REAL_TERMINAL_SMOKE_OK tabs=3
tests::real_terminal_provider_confirmation_and_failures_smoke
  REAL_TERMINAL_PROVIDER_CONFIRMATION_OK single=1 batch=2 negative=3 cleanup=true
tests::real_terminal_transient_provider_does_not_confirm_launch
  REAL_TERMINAL_TRANSIENT_PROVIDER_GUARD_OK negative=1 cleanup=true
tests::real_claude_codex_native_tabs_smoke
  REAL_PROVIDER_MIXED_SMOKE_OK exact_flags=true native_tabs=2
  claude_registered=true codex_registered=true cleanup=true
```

环境为 macOS 26.5.1 arm64、Terminal 2.15、Claude Code 2.1.330、codex-cli 0.171.0；测试时屏幕未锁定。Provider 与 transient 测试以 `CSM_ISOLATED_TERMINAL_SMOKE=1` 启用隔离夹具；官方 CLI 测试以 `CSM_REAL_TERMINAL_SMOKE=1` 启用，并把当前 Claude Code 对话的 session ID 放入 `CSM_PROTECT_CLAUDE_ID`，测试不会选中该对话。官方 CLI 测试使用真实 `claude` 和 `codex` 可执行文件，只验证精确参数、真实 Terminal 原生标签、Provider 进程注册与清理；没有发送模型提示，没有读取或记录消息正文，没有修改项目 Trust、TCC 或系统安全设置。测试只清理自身记录的窗口、标签、TTY 和进程。

四项测试直接调用当前源码的测试二进制，不是对安装版 GUI 的点击验收；安装版由同一源码树构建，其 Git 面板已在上一节单独验证。

同一源码的普通回归也重新通过：Rust **199 项通过、0 项失败、13 项显式 ignored**；`cargo fmt --check` 与 `cargo clippy --all-targets -- -D warnings` 退出码均为 0；前端 Git、主流程、批次和审查回归分别得到 `FRONTEND_GIT_OK`、`FRONTEND_SMOKE_OK`、`FRONTEND_BATCH_OK`、`REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0`。

Windows 套件本轮未执行：Parallels MCP 返回 `Windows 11` 未注册，`prlctl list -a` 只有表头、没有虚拟机，`~/Parallels` 为空。没有启动、停止、重置、回滚或删除任何虚拟机，也没有 Windows 结果可以声称。

边界：官方 CLI 测试不证明官方账号下完整 TUI 历史或正文恢复；未生成 DMG、NSIS 或 Windows 构建；未点击 GitHub 深链。测试用时分别为 13.76 秒、115.75 秒、34.05 秒和 225.94 秒，日志与结果见 `backup/csm-deep-audit-20261201/multi-url-fix-20261202/install-20261202/full-terminal-20261202/`。

### 焦点、Git 重命名与当前源码真实窗口验收（2026-12-03）

本轮先修复审查发现，再对禁用控件和 DOM 重建的同类路径做实证扫描。新增回归均做过变异检查：回退对应修复后测试失败，恢复修复后通过，避免同步 mock 造成空通过。

修复范围：

- Git 提交详情启用 `diff.find_similar(None)`；状态查询启用 `renames_head_to_index(true)` 与 `renames_index_to_workdir(true)`。纯暂存重命名不再计为删除加新增，工作区重命名不再误计为未跟踪。
- 项目折叠后恢复到仍存在的项目控制或箭头；批次弹窗只在原本关闭时重捕获返回目标；异步操作后只清空仍连接的输入。
- 更新检查、聊天“加载更早”和自启动切换在禁用已聚焦按钮时保留有效焦点，完成后按条件恢复。
- Git 工具栏与提交列表的 `innerHTML` 重建前后保存焦点描述；等价控件存在则恢复，否则聚焦稳定的“关闭 Git 面板”。

当前源码只构建本地 debug，没有打包或替换 `/Applications`。使用全新隔离配置、450 条合成 Claude 消息、独立 Codex SQLite/rollout、65 个合成 Git 提交和一次纯暂存重命名，在真实 WKWebView 中完成 **11/11** 项检查：

1. Claude 与 Codex 隔离列表、详情及真实旧消息分页。
2. 聊天 DOM 重建后焦点回到新的加载按钮。
3. 纯暂存重命名显示 `1 项变更`、`暂存 1`，没有未暂存或未跟踪误计数。
4. Git 工具栏刷新与提交列表加载更早后，焦点均留在模态关闭控件。
5. 更新面板读取隔离配置；通过 Accessibility 关闭后，焦点返回“设置并检查 GitHub 新版本”。

六张窗口截图已逐张查看。测试进程按精确 PID 清理，原管理器保持存活，合成仓库 `.git` 元数据前后一致。证据位于交付目录 `backup/csm-deep-audit-20261201/code-review-fix-20261203/`，最终结果为 `runtime-current-source-20261203/evidence-run-v3/result.json` 中的 `PASS_CURRENT_SOURCE`。

前两轮当前源码驱动的 Escape/Tab 没有按预期送达，均保留失败证据，没有记为应用缺陷或通过项。最终轮使用 Accessibility 动作关闭更新面板，因此**原生 Tab 焦点遍历和 Escape 关闭仍未获得该轮真实窗口验证**。本轮没有发起更新网络检查、没有点击 GitHub 深链或自启动按钮，也没有运行真实 CLI/Terminal；真实更新网络期间的焦点与自启动操作仍由前端慢 mock 和变异测试覆盖。没有针对这些最新修改重跑 Windows，未生成 Release、DMG 或 NSIS。

### 推送前普通回归（2026-12-04）

在当前工作区重新执行 `cargo fmt --check`、普通 `cargo test`、严格 Clippy，以及四套前端测试：

- Rust：**202 项通过、0 项失败、13 项显式 ignored**；格式与严格 Clippy 退出码均为 0。
- 完整前端 **125 条 PASS**，批次定向 **69 条 PASS**，Git 定向 **121 条 PASS**，分别以 `FRONTEND_SMOKE_OK`、`FRONTEND_BATCH_OK`、`FRONTEND_GIT_OK` 结束。
- 独立审查 **53 条 PASS**，汇总 `REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0`。
- 四套前端均为 0 JavaScript 异常、0 意外外部 HTTP 资源；测试不读取真实会话、不打开 Terminal。

这些结果属于普通测试与前端 mock，不替代上述真实窗口记录，也不扩展为 Windows、安装版、真实网络或原生键盘路径已经通过。功能与修复的用户向摘要见根目录 [CHANGELOG.md](../CHANGELOG.md)。

### Rust 与静态检查（2026-11-26 基线）

实际执行：

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

结果：

- debug 与 `--release` 均为 **113 项通过，0 项失败，13 项显式 ignored**（2026-11-26 基线；2026-11-29 批次更新后为 120 项；2026-11-30 加入只读 Git 后当时源码为 151 项通过）。
- 严格 Clippy 退出码 0。
- ignored 项不计入通过数；真实 Terminal、真实 CLI、真实大文件等 opt-in 测试没有随普通测试自动执行。

新增更新模块覆盖：

- `owner/repository` 校验与 URL/凭据形式拒绝。
- 可选 `v` 前缀的语义化版本，同版本、旧版本和高版本。
- 草稿、预发布、外部 Release 地址拒绝。
- 忽略版本不改变版本可用性。
- 设置读写与损坏文件不被静默覆盖。
- 缺失或空仓库设置回退到内置公开仓库。
- GitHub API 地址固定到所选公开仓库。

这些普通测试没有访问真实 GitHub。真实只读检查的记录见下方 Windows 构建与安装小节。

### Git 源码专用边界

2026-11-26 在本地源码专用仓库实际执行：

- `scripts/check-source-only.sh --staged`：**67 个文件通过，0 个发布附件**。
- `.githooks/pre-commit` 与无 HEAD 时的 `.githooks/pre-push`：均通过同一暂存树检查。
- 在仓库外的独立临时 Git 仓库中，正常源码的 `--staged` / `--tracked` 均通过。
- 伪造 `.dmg`、无扩展名 Mach-O，以及已经提交到临时 HEAD 的无扩展名 Mach-O 均以退出码 1 被预期拒绝。
- 临时测试仓库已清理；上述负向夹具没有进入项目源码树。

这证明本地机械检查有效，但不等于 GitHub 远端 ruleset、分支保护或 CI 已经运行/配置。hooks 也可能被显式绕过，远端保护仍需所有者配置。

### 完整前端 mock 冒烟

实际执行：

```bash
./smoke-tests/run-frontend-smoke.sh
```

结果以 `FRONTEND_SMOKE_OK` 结束、退出码 0，**0 JavaScript 异常、0 外部 HTTP 资源**。

除既有 Provider、筛选、固定快照、收藏、导出、布局和恢复 IPC 外，更新场景覆盖：

- 保存仓库与自动检查开关。
- 高版本显示横幅。
- Release 名称中的 HTML 只作为文本，不执行。
- 打开发布页 IPC 传精确 URL。
- 忽略后后台不重复弹出，手动检查可重新查看。
- 同版本不显示升级横幅。
- 后台失败不弹全局错误 toast。
- 空仓库显示配置提示。
- 更新面板和新版本横幅截图已生成，并已逐张视觉复核后加入本地文档。

### 独立前端审查回归

实际执行：

```bash
./smoke-tests/run-frontend-smoke.sh ./frontend-review-regression.mjs
```

结果：

```text
REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0
```

新增 `update-panel-empty-startup-and-manual-failure` 验证空仓库启动不发起检查、手动失败只在自己的面板中显示。该 mock 会真实保存自己的模拟设置，不再出现“保存成功但读取永远为空”的不一致。

### 新 macOS App / DMG 构建

实际执行 `cargo tauri build`，退出码 0，生成：

```text
src-tauri/target/release/bundle/macos/Claude Session Manager.app
src-tauri/target/release/bundle/dmg/Claude Session Manager_0.1.0_aarch64.dmg
```

- `codesign --verify --deep --strict` 通过，`hdiutil verify` 报告 VALID。
- 只读挂载 DMG 后，内部 App 的 strict codesign 同样通过，且与构建目录中的完整 `.app` 逐文件一致；挂载点已卸载并删除。
- 没有覆盖 `/Applications` 中的现有安装版。
- 构建目录中的 App 使用隔离空 Claude/Codex 目录实际启动；只捕获该 PID 的 CGWindow，已查看白色主界面和左侧“更新”入口。
- 两个同 Bundle ID 管理器窗口位置重叠。第一次坐标驱动出现控件归属不一致，未据此认定点击成功；随后改为顶层窗口所有权校验，校验拒绝后不再发送点击。**真实 App 更新面板点击不记为通过**，前端 mock 点击结果不能冒充这一阶段。
- 测试 App 仅按精确 PID/路径终止，独立确认进程消失；隔离临时目录已删除。现有安装版进程保留，LaunchAgent 仍不存在，未创建或关闭 Terminal。
- 真实 GitHub 仓库、真实 App 更新面板和系统浏览器仍需后续验收。

### 新 Windows 构建、安装与真实更新检查

2026-11-26 从提交 `c625d3c` 在 Windows 11 ARM64 VM 实际执行：

- `tauri build --bundles nsis` 退出码 0，构建用时约 39 秒。
- NSIS 安装包 3,466,716 字节，独立 EXE 13,409,280 字节；两者 Authenticode 均为 `NotSigned`。
- NSIS 以 `/S` 静默安装，退出码 0；实际安装文件为 `%LOCALAPPDATA%\Claude Session Manager\csm-app.exe`，大小 13,409,280 字节。
- 安装后启动真实配置，左下角“⇧ 更新”可见；坐标点击打开更新面板，仓库输入框已预填 `zhumengkang/claude-session-manager`，没有手动输入。
- 面板显示“当前已是最新版本 0.1.0；GitHub 最新稳定 Release 为 0.1.0”。该响应来自公开仓库 `v0.1.0` 的真实 latest Release，未下载或安装任何 Release 附件。
- WebView2 的 UIA 树未向本次自动化暴露页面控件，因此按钮点击使用屏幕坐标；窗口归属已由截图核对。
- 应用保持运行；未操作 Terminal，未执行卸载、升级或干净重装。

## 2. 当前更新功能尚未完成的验收

以下不能由上述普通测试替代：

- Windows 更高版本 Release 的真实升级横幅；macOS 0.1.0 安装版已验证 `v0.1.1` 横幅，Windows 0.1.0 安装版未验证。
- 实际 GitHub 限流、代理、TLS、404 与非语义化标签的端到端表现。
- 在 macOS 新构建中通过系统浏览器打开发布页；更新面板点击已用真实窗口截图核对。
- macOS 新构建的安装、授权与完整真实 Terminal 回归。
- Windows NSIS 升级、卸载、干净重装、SmartScreen 与 WebView2 原生 UIA 控件验收。

**旧 `verified` 交付目录和旧二进制保持不变，不能声称其中已经包含 GitHub 更新功能。** mock 中的高版本与仓库名都是合成数据。

2026-11-26 的真实检查未下载、安装或上传任何 Release 附件；2026-11-28 的附件核对见第 0 节。

## 3. 既有真实 macOS 验收（历史构建）

先前 macOS Apple Silicon 安装版曾完成：

- `/Applications` strict codesign 与 DMG 校验。
- 当前构建 CDHash 对应的 Accessibility 授权核对。
- 独立安装版进程与合成会话数据。
- Claude 单开、Claude 双标签批量、Codex 双标签批量。
- 精确恢复 argv、cwd、TTY、环境和 1000 ms 稳定确认。
- 重复单开/批量没有新增 Provider 或 Terminal 对象。
- 原生 `AXTabGroup` / `AXRadioButton` 结构核验。
- 不相交批次形成多个原生窗口，不限制 Provider 窗口总数。
- 只按 owned ID + TTY 和精确 Provider 身份清理；未关闭当前对话或已有 Terminal。

同时保留这些边界：

- 桌面/iCloud 副本曾因 FinderInfo/resource fork 等 detritus 使 strict codesign 退出 1，不能写成桌面严格签名持续通过。
- 6.5 秒单开负向轮次没有稳定成功确认，但晚期驱动失败使错误 toast 未完成视觉验收。
- 随后单会话批量控制实际成功，不应误写成第二次也失败。
- macOS 后台 AppleScript 实验失败并已撤回；当前恢复仍是同步主线程 IPC。

这些记录属于旧安装版，不自动覆盖加入更新模块后的新源码或未来构建。

## 4. 既有真实 Windows 验收（历史构建）

先前 Windows 11 ARM64 构建曾完成：

- 真实 Rust 测试、Clippy、Release 与当前用户 NSIS。
- NSIS 更新、卸载、干净重装，以及最终安装路径完整 GUI。
- 真实 WebView2 的固定快照、消息分页、Markdown、收藏、导出和缓存。
- 真实 Windows Terminal 单窗多标签、跨 Provider 独立批次和不相交多窗口。
- 精确 argv/cwd/环境与完整集合 1000 ms 稳定确认。
- 同 UUID/不同 backing path 并发只启动一个 Provider 和一个 owned 标签。
- Codex CLI daemon 持有 rollout 时的关闭后重开，以及 VS Code 来源保守拦截对照。
- 缺失 CLI、失效 cwd、立即退出、Trust 未启动等负向保护。
- 只 Invoke owned 标签自己的关闭子按钮，不调用父窗口 Close；真实 Terminal 和 daemon 身份保留。

这些结果属于旧 ARM64 构建，不能扩展为：

- Windows x64 或 MSI 已支持。
- Explorer、自启动真实切换、原生标签聚焦已通过。
- 真实 `.ps1` Provider 完整恢复已通过。
- 官方账号完整 Claude/Codex TUI 历史与正文恢复已通过。
- 新 GitHub 更新功能已进入旧安装版。

## 5. 大文件与真实数据边界

历史 macOS/Windows 真实 8 GiB 合成 JSONL 验收证明：

- 冷解析、完整内容复核、追加和固定快照分页确实在大文件上运行。
- 当前一致性策略需要完整校验旧前缀，不能沿用旧版“追加只读少量字节”的性能声明。
- 大文件测试只输出大小、条数、offset、读取量和耗时等元数据。

真实 Codex 大 rollout 的只读分页只核对元数据，不输出真实正文。真实 CLI 自动发现和 `--version` 只证明定位与版本命令，不证明完整 TUI 恢复。

性能数据依赖具体机器、文件系统与构建，不应作为所有环境的固定延迟承诺。

## 6. 测试层级能证明什么

| 层级 | 能证明 | 不能证明 |
| --- | --- | --- |
| Rust 普通测试 | 解析、缓存、命令构造、身份与更新设置逻辑 | 真实 GUI、Terminal 或 GitHub 成功 |
| Clippy / fmt | 静态质量与格式 | 运行时行为 |
| 前端 CDP mock | 真实前端交互与模拟 IPC 契约 | 真实存储、CLI、TCC、GitHub、Terminal |
| macOS 本地构建 WKWebView | 当前源码 Git 面板的实际渲染、无障碍操作与 `.git` 元数据不变 | Windows、安装版与系统浏览器跳转 |
| 隔离 Provider GUI | 真实 App、精确 argv、原生标签与进程检测 | 官方账号完整 TUI 恢复 |
| 已安装 App GUI | 对应旧二进制的安装、授权和点击路径 | 新源码、新构建或其他平台 |
| 真实公开仓库检查 | GitHub latest Release 与版本提醒端到端响应 | 新安装包来源、签名或安装成功 |

## 7. 真实 Terminal 的强制约束

只有明确授权并能证明对象所有权时才运行 opt-in 测试：

- 永不关闭当前 Claude Code 对话窗口或用户已有 Terminal。
- 不通过“关闭全部 Terminal 窗口”清理，不重启 Terminal 或电脑。
- 不按进程名批量结束 CLI，不停止真实 Codex daemon。
- 不把前后 window ID 差集当作清理所有权。
- macOS 清理匹配当前脚本返回的对象 ID 与唯一 TTY。
- Windows 只 Invoke owned 标签自己的唯一关闭子按钮。
- 生产代码不得增加窗口关闭、失败自动清理或 AX 清理。
- 不修改真实项目 Trust/权限，不读取或打印真实会话正文作为测试日志。
- 恢复测试不发送模型提示，不绕过锁屏。
- 测试后及时清理本次拥有的对象；失败时如实保留并报告，不冒充已清理。

## 8. CI 与发布状态

2026-11-26 首轮源码导入已实际运行并通过：[source-only](https://github.com/zhumengkang/claude-session-manager/actions/runs/45785523418) 与 [windows-source-check](https://github.com/zhumengkang/claude-session-manager/actions/runs/45785521950) 均为 success。前者检查 Git 内容只允许源码及必要源码资源，后者完成 Windows 格式检查、普通 Rust 测试和严格 Clippy；二者均不上传构建附件。后续提交必须重新查看 Actions 状态，CI 通过也不能替代真实 Terminal 的隔离 GUI 验收。首轮 Windows 运行存在 `actions/checkout@v4` 的 Node.js 20 弃用提示，不影响该次 success 结论。

本地 `scripts/check-source-only.sh`、pre-commit 与 pre-push 是额外边界，不代表 GitHub 远端已经执行。详见 [GitHub 源码专用仓库与附件隔离](GITHUB_SOURCE_ONLY.md)。

项目自身 LICENSE 仍待补齐。发布前检查见 [RELEASE.md](RELEASE.md)。

**结论：当前普通回归通过，但仍存在上述未覆盖边界，不能声称“已经没有 bug”。**
