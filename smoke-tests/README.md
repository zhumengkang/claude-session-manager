# 测试与验证入口

[项目首页](../README.md) · [文档中心](../docs/README.md) · [验证记录](../docs/VALIDATION.md) · [Windows 原生测试](windows/README.md)

> 普通 Rust/前端测试与真实 Terminal/安装版验收是不同层级。实际测试输入、产物版本、架构和证据范围以当次交付记录为准。

## 1. 普通 Rust 测试与静态检查

在项目根目录：

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

2026-11-30 当时源码 debug 结果：**151 项通过、0 项失败、13 项显式 ignored**，严格 Clippy 退出码 0。ignored 不计入通过数。

2026-12-01 加入项目内嵌套仓库发现后：**154 项通过、0 项失败、13 项显式 ignored**；`cargo fmt --check` 与严格 Clippy 通过。

2026-12-01 第二轮 Git 边界审查后：**158 项通过、0 项失败、13 项显式 ignored**；其中 `cargo test git::` 为 **38 项通过**。新增覆盖 unborn HEAD 下其他本地分支的提交、候选截断、分页安全上限，以及工作区状态损坏时保留概览与提交读取。

2026-12-01 第三轮深度审查后，macOS debug 与 release 均为：**171 项通过、0 项失败、13 项显式 ignored**；其中每轮 Git Rust 为 **50 项通过**。`cargo fmt --check` 与严格 Clippy 通过。新增覆盖原始路径空格、exact-home 向上发现、移动 HEAD 的分页快照、远程部分失败与截断、引用处理硬上限、批次完整身份、预检竞态和 capped reader。

2026-12-01 多 GitHub 远程归属修复后，当时源码 macOS debug 与 release 均为：**175 项通过、0 项失败、13 项显式 ignored**；其中每轮 Git Rust 为 **54 项通过**。`cargo fmt --check` 与严格 Clippy 通过。新增覆盖非 origin 跟踪远程、分支与全局 push 配置优先级、同仓库重复远程、多仓库默认关联抑制和提交链接不猜测。

2026-12-01 同 UUID 文件身份与 GitHub 关联状态深度复查后的当前结果为：macOS debug 与 release 均 **187 项通过、0 项失败、13 项显式 ignored**；关联状态修改后的 Git 定向 Rust 为 **63 项通过**。严格 Clippy 与最终 `cargo fmt --check` 均退出 0。新增覆盖完整文件身份预检、无效前置文件不占用 UUID 启动键、有效别名显式选择、重复结果行，以及显式关联不可读时禁止后备。

2026-12-01 更新设置隔离修正前，当时 Windows 11 ARM64 Release 实测为：**168 项通过、0 项失败、8 项显式 ignored**；全量日志中的 `git::` 测试为 **59 项通过**。`cargo clippy --release --all-targets -- -D warnings` 退出码 0。首次全量运行实际得到 165 通过、3 失败、8 ignored，失败来自三项同 UUID 测试把 Unix `/bin/sh` 作为 Windows CLI 夹具；改用当前平台存在的测试可执行文件后，定向 5/5 通过，再完成全量通过，生产校验与断言未放宽。Windows Rust 1.100 Clippy 另促使远程 URL 解析与命名批次排序做了等价简化。当时独立 EXE 为 **15,506,944 字节**、0.1.1、PE machine `0xAA64`，依赖清单无 libgit2 动态库。VM 没有安装 rustfmt 组件，因此 Windows `cargo fmt --check` 未执行；macOS 格式检查通过。未生成安装器，第三轮 156 / Git 50 仅保留为历史结果。

随后发现 Windows `dirs` 不跟随子进程 `APPDATA`，新增 `CSM_UPDATE_CONFIG_DIR` 作为真实隔离入口。该轮结果为：macOS debug / release 均 **188 项通过、0 项失败、13 项显式 ignored**；Windows Release **169 项通过、0 项失败、8 项显式 ignored**，Git Rust 仍为 59 项，更新模块定向 9/9 通过。两边严格 Clippy 通过，macOS 格式检查通过。该轮独立 EXE 为 **15,507,456 字节**、0.1.1、ARM64。真实 WebView2 完成 5 次公开 GitHub 后端检查，覆盖同版本、高版本、忽略和手动重看；同一 EXE 重跑 3 项 Git 交叉场景，哨兵更新设置保持 `auto_check=false`，120 条 `.git` 元数据不变。八张该轮截图均已逐张查看，未调用发布页打开 IPC，未下载附件。

2026-12-02 真实 `.ps1` Provider 修复后的历史结果为：macOS debug / release 均 **193 项通过、0 项失败、13 项显式 ignored**；Windows Release **174 项通过、0 项失败、8 项显式 ignored**。macOS 与 Windows Release 严格 Clippy 均通过，macOS 格式检查通过。当时独立 EXE 为 **15,521,792 字节**、0.1.1、ARM64。Windows Clippy 初次指出 `chunks_exact(2)` 写法后改为 `chunks(2)`，因此 15,523,328 字节二进制的两轮 GUI 结果只保留为 `pre-clippy` 历史证据；当时的 PS1 与完整 GUI／Terminal 均在该 EXE 上执行。

2026-12-03 加入 Git 状态重命名检测及两条回归后，macOS 普通测试为 **202 项通过、0 项失败、13 项显式 ignored**。2026-12-04 在当前工作区重新执行同一普通测试、格式检查和严格 Clippy，结果保持为 **202 / 0 / 13**，三个命令退出码均为 0。这两个数字只代表对应源码；没有据此声称最新修改已重新通过 Windows 或安装版验收。

普通测试覆盖解析、缓存、固定快照、导出、命令构造、Provider 身份、启动稳定门，以及 GitHub 更新的仓库/版本/URL 校验、忽略版本和设置持久化，还包括 Git DTO、仓库发现、状态计数、提交分页、提交详情、引用、URL 校验与摘要缓存。它不访问真实 GitHub，也不证明真实 Terminal GUI 成功。

**不要直接对所有 ignored 测试使用 `--include-ignored`。** 其中包含真实 Terminal、真实存储、真实 CLI 和大型文件测试，必须按各自条件单独选择。

### Git 源码专用检查

提交和推送前还必须检查 Git 实际内容，不允许上传安装包、压缩附件、构建产物或真实会话：

```bash
./scripts/check-source-only.sh --staged
./scripts/check-source-only.sh --tracked
```

首次提交前没有 HEAD，只运行 `--staged`；`--tracked` 用于已有提交的源码树。本地 hooks 与 GitHub `source-only` workflow 使用同一检查器。2026-11-26 首轮 67 个暂存文件通过；2026-12-01 第二轮审查后 `--tracked` 为 **78 个文件、0 个发布附件**；历史 HEAD 的 `--tracked` 再次通过 **78 个文件、0 个发布附件**。本轮新增 PS1 驱动及文档同步后，在独立临时 Git 索引中纳入当前未提交改动，最终 `--staged` 为 **89 个文件、0 个发布附件**，没有向用户仓库写入树对象；被 Git 忽略的主机生成 Schema 不计入该数字。伪造 DMG、无扩展名 Mach-O 和临时 HEAD 中的二进制均在独立临时仓库中被预期拒绝。完整规则见 [../docs/GITHUB_SOURCE_ONLY.md](../docs/GITHUB_SOURCE_ONLY.md)。

## 2. 完整前端 mock 冒烟

依赖本机 Node 和 Chrome，默认 Chrome 位于 `/Applications/Google Chrome.app`：

```bash
./smoke-tests/run-frontend-smoke.sh
```

无执行权限时：

```bash
zsh smoke-tests/run-frontend-smoke.sh
```

可通过 `CSM_CHROME_PATH` 指定 Chrome，通过 `CSM_CDP_PORT` 指定调试端口；未指定端口时自动选择空闲端口。

运行器加载真实 `src/index.html`，注入模拟 Tauri IPC，覆盖：

- Claude/Codex 切换、搜索、过滤、目录分组和选择集。
- 最新消息、固定快照反向分页、Markdown、HTML 转义。
- 收藏、单开参数、单窗多标签和跨 Provider 独立批次。
- 短/长/并发导出、清理警告和路径操作。
- 自启动失败回读、Windows UA 快捷键分支，以及自启按钮“不恢复 Terminal”文案。
- GitHub 更新设置、高版本横幅、纯文本 Release 名称、精确发布页 IPC。
- 忽略版本后后台不重复提示、手动重新查看、同版本无横幅。
- 后台更新失败静默、空仓库提示与手动错误显示。
- 桌面和 900px 布局、无 JavaScript 异常、无外部 HTTP 资源。

成功标志：`FRONTEND_SMOKE_OK`，退出码 0。2026-12-04 当前完整冒烟为 **125 条 PASS 记录**，0 JavaScript 异常、0 外部 HTTP 资源。新增慢更新检查、慢消息加载和慢自启动切换覆盖禁用按钮期间的焦点保持及完成后的恢复。

测试不读取真实会话、收藏、权限或 GitHub，不打开 Terminal。运行器只结束自己捕获的 Chrome PID，并删除自己的临时 Chrome profile 和下载目录。

### 批次功能定向测试

```bash
./smoke-tests/run-frontend-smoke.sh ./frontend-batch.mjs
```

使用独立 mock 覆盖批次记忆与批开交互：启动时显示上次批次；混合预检中不可用项禁选、已运行项在打开时自动跳过；确认后只提交剩余项且跳过重复预检；结果清单、自动记录上次批次、命名批次保存/恢复/删除；平台警告、取消不发请求、失败清单与重试；预检 IPC 失败中止启动、预检期间阻止单开竞态、零启动不覆盖上次批次、同 UUID 不同文件不互相替换，以及关闭窗口取消跨 Provider 恢复；自启按钮标题和 ARIA 都明确“只启动管理器，不恢复 Terminal”。同 UUID 别名场景还覆盖无效前置文件与有效后续文件同时保留、两个有效文件强制预检、默认只选一个、改选互斥，以及只把改选后的完整文件身份提交给 `open_sessions_terminal`。

成功标志：`FRONTEND_BATCH_OK`。2026-11-29 历史结果为 44 项，2026-12-01 第三轮历史结果为 53 条，同 UUID 文件身份深度复查后的历史结果为 62 条；2026-12-04 当前结果为 **69 条 PASS 记录**、0 JavaScript 异常、0 外部 HTTP 资源。它仍不创建 Terminal，也不能替代真实批开验收。

Rust 启动计划另有注入 fake launcher 的测试，核对无效前置别名不阻塞后续有效文件、后续有效别名返回显式 `duplicate` 结果及 `duplicates` 数量。该测试只验证计划与结果，不调用 AppleScript、不创建 Terminal；前端结果清单另覆盖“重复，未启动”的显示。

### Git 面板定向测试

```bash
./smoke-tests/run-frontend-smoke.sh ./frontend-git.mjs
```

使用独立 mock 覆盖只读 Git 面板：

- 启动时 0 次 Git IPC；项目标题的 Git 按钮、会话详情标题栏的 Git 按钮与右键菜单的 Git 项，点击后才打开对话框；后两个入口打开同一项目面板。
- 概览分支、HEAD、上游领先/落后、暂存/未暂存/未跟踪、stash 与远程显示。
- 提交列表分页、加载更早、分支范围切换与刷新保留范围。
- 提交详情、文件状态、重命名路径、复制完整提交 ID。
- GitHub 仓库与提交按钮使用精确 URL 和 `open_external_url`，不发起页面网络请求。多个 GitHub 远程分别保留自己的入口；当前分支明确关联时顶部按钮显示实际 `owner/repo`，没有配置且仓库不唯一时不生成默认按钮或猜测的提交链接。
- 提交详情的局部失败与重试、提交列表失败重试、非 Git 项目的空状态与“未发现仓库”工具栏。
- 项目本身不是仓库时，项目内最多 3 层的单个嵌套仓库自动打开，多个候选列出并可选择，空仓库不会遮住已有提交的候选；嵌套仓库标记、说明文字和焦点返回。
- 自动选择后可重新打开候选列表并改选；候选之外可手动输入实际路径，Enter 可打开，手动路径失败后扫描该路径本身。
- 当前分支为 unborn HEAD、其他本地分支已有提交时自动切到全部本地分支；文案只说明当前分支无提交。
- 引用列表、提交历史分页和嵌套仓库扫描达到安全上限时显示截断提示；历史截断后不再显示“加载更早”。部分扫描不自动选择唯一候选，警告保持可见；手动路径保留合法尾部空格。
- 后续提交页携带首次 `walkTips`；注入外部 HEAD 移动后仍不重复、不漏项。远程读取错误、部分错误和 32 项截断与真正无远程分开显示；origin 仅为显示上限的排序保留规则，不代表关联或推送目标。完整概览失败后的轻量摘要强制刷新，避免与旧 HEAD 缓存混用。
- 工作区状态错误只显示局部降级并保留提交；完整概览失败时调用轻量摘要、继续读取引用与提交，重试后可恢复完整概览。引用截断提示同时说明提交标记可能不完整。
- Escape 关闭、焦点返回到项目 Git 按钮 / 详情 Git 按钮 / 右键触发的会话行、Tab 焦点循环、提交标题 HTML 转义，以及 0 JavaScript 异常。
- 异步 refs 重建保留分支选择器焦点；加载更早、失败重试和嵌套仓库返回造成 DOM 重建时，焦点留在对话框内并恢复到等价控件或稳定关闭按钮。

成功标志：`FRONTEND_GIT_OK`。2026-12-01 第二轮审查历史结果为 73 项，第三轮历史结果为 81 项，多 GitHub 远程归属修复后的历史结果为 90 条，关联状态初修后的历史结果为 104 条；分支关联 / 提交归属交叉场景修复后的历史结果为 107 条。2026-12-04 当前结果为 **121 条 PASS 记录**、0 JavaScript 异常、0 外部 HTTP 资源。除独立远程入口、明确关联、无配置歧义与提交链接抑制外，还覆盖 `githubAssociation=unreadable` 时不后备、不生成猜测链接、显示配置不可读原因，显式非 GitHub 目标与不可读配置使用不同文案，以及唯一仓库提交链接不被分支关联状态错误否认、显式 GitHub 关联的提交歧义不误报成非 GitHub 目标。它使用模拟 IPC，不读取真实仓库，也不替代安装版 Git 面板验收。

2026-12-01 第三轮初次真实 GUI 尝试因锁屏未完成；同日解锁后，使用当时本地 Release App、隔离配置和 6 个合成仓库补做真实 WKWebView 验收。普通 / 尾部空格路径、部分扫描手动选择、非 UTF-8 远程、33 个远程、移动 HEAD 的旧快照分页与手动刷新、Escape / 关闭按钮和焦点恢复均已完成；9 张窗口截图已逐张查看。除明确创建的一个外部提交外，各仓库 `.git` 元数据对照不变。证据在交付目录 `backup/csm-deep-audit-20261201/gui-resume-macos/`；该结果不覆盖 Windows WebView2、安装版旧进程或系统浏览器深链。

多远程修复另使用当前 debug 二进制、隔离配置和七条合成会话，对 7 个真实多 GitHub 远程项目完成 WKWebView 验证。报告项目在当前分支没有关联配置时不再默认选择 origin；其余六个项目均显示当前分支实际跟踪的仓库。3 张关键截图已查看，七组 `.git` 元数据前后逐字节一致。证据仅保存在本地 `backup/csm-deep-audit-20261201/remote-selection-real-gui/`，不作为公开图片；本轮未运行 Windows、未生成新的 Release App、未点击 GitHub 深链。

最后的交叉场景文案修正前，关联状态复查使用当时的 debug 二进制、隔离 HOME / Claude / Codex / 缓存目录、三个合成仓库和三条合成 Claude 会话，完成显式配置不可读、远程清单部分失败、33 个远程截断为 32 项三种 WKWebView 场景。不可读配置不后备且与显式非 GitHub 目标区分；部分错误和截断均披露，未生成猜测的提交链接。三张当时窗口的截图已查看，**126 条仓库元数据记录**前后一致。证据在 `backup/csm-deep-audit-20261201/remote-followup-audit-20261201/final-gui/`；关联状态初修的完整回归日志在同目录 `final-regression-v3/`。测试 App 已按精确 PID 关闭，安装版未更新或重启。

上述批次新增场景仍是前端 mock 加 Rust fake launcher，未执行真实 Terminal 批量恢复；未覆盖安装版或系统浏览器深链，未生成安装包。最后的分支关联 / 提交归属交叉场景先完成前端 mock 回归，随后重新构建当前 debug，并用三个合成仓库和三条合成会话补做真实 WKWebView 复验：唯一仓库提交链接在 unreadable / 显式非 GitHub 分支状态下保持可见，显式 GitHub 多仓库场景使用通用归属说明且无提交链接。三张新截图已逐张查看，**120 条 `.git` 元数据记录**前后一致，测试 PID 已关闭，隔离目录已删除。证据在 `backup/csm-deep-audit-20261201/remote-followup-audit-20261201/post-copy-macos-gui-20261201/`。首次空白启动未记为通过并已按 PID 关闭，记录保留在同一证据目录。

当前 Windows 11 ARM64 Release 已使用三个合成仓库和三条合成会话完成同样三场景的真实 WebView2 复验，三张截图已逐张查看，**120 条 `.git` 元数据记录**不变，0 JavaScript 异常、WebView 页面 0 意外外部 HTTP 资源请求、0 次 `open_external_url` 调用。证据在 `backup/csm-deep-audit-20261201/windows-current-source-20261201/`。首次驱动因测试环境额外重定向而没有 CDP 监听，已失败退出且未记为通过；最终运行的测试 App 与专属 WebView2 子进程均已退出。Windows 格式检查因 VM 未安装 rustfmt 组件而未执行，完整 Terminal/daemon GUI 套件仍未重跑。后续实测确认当时 `APPDATA` 并未隔离 Windows Known Folder 下的更新设置，该轮也未审计后端更新请求；这两个证明缺口由后续显式配置目录覆盖和真实更新网络测试分别补齐。

### 截图

成功运行写入 `/tmp`：

```text
csm-ui-claude.png
csm-ui-detail.png
csm-ui-selection.png
csm-ui-context-menu.png
csm-ui-update.png
csm-ui-update-banner.png
csm-ui-codex.png
csm-ui-900.png
```

失败时额外写入 `csm-ui-failure.png`；Git 面板定向测试失败时写入 `csm-git-ui-failure.png`。图片只含 `/mock/...` 路径、模拟消息、合成仓库与更新结果；更新图中的仓库与 `9.9.9` 不是真实 Release，Git 图中的 `owner/alpha` 也不是真实仓库。复制到文档前必须逐张查看，不能仅凭截图文件存在就宣称视觉通过。

## 3. 独立前端审查回归

```bash
./smoke-tests/run-frontend-smoke.sh ./frontend-review-regression.mjs
CSM_REVIEW_FILTER=duplicate-session-identity ./smoke-tests/run-frontend-smoke.sh ./frontend-review-regression.mjs
```

当前结果：

```text
REVIEW_REGRESSION_SUMMARY total=27 passed=27 failed=0
```

覆盖关键搜索/分页/收藏竞态、同会话失败重试、存储错误保留旧统计，以及 `update-panel-empty-startup-and-manual-failure`。更新 mock 会持久保存自己的模拟设置，确保保存后读取与真实后端契约一致。

## 4. macOS 无害 Terminal 原生标签测试

只有在明确授权操作 Terminal 后，才在 `src-tauri` 目录单独运行：

```bash
cargo test real_terminal_batch_smoke -- --ignored --nocapture
```

该测试创建自己的新窗口与 3 个原生标签，每页运行无害 `/bin/sleep 10`，不读取或恢复真实会话。成功标志包括：

```text
REAL_TERMINAL_SMOKE_OK
TERMINAL_SMOKE_VERIFIED 3 NATIVE_TABS 3
TEST_CLEANUP_CONFIRMED
```

它通过返回的对象 ID + TTY 核对测试对象，并用只读 AX 验证 `AXTabGroup` / `AXRadioButton`。AX 不可用、锁屏或身份不一致时必须失败，不能把 AppleScript 对象数冒充原生结构。

## 5. 隔离 Provider 启动确认与失败路径

明确授权后，在 `src-tauri` 目录：

```bash
CSM_ISOLATED_TERMINAL_SMOKE=1 \
cargo test tests::real_terminal_provider_confirmation_and_failures_smoke \
  -- --ignored --exact --nocapture
```

使用真实 Terminal 和合成 Node Provider，不调用官方 CLI、不读取真实会话、不发送模型提示。验证：

- 单开和混合批量在新 TTY 上匹配 Provider 角色、精确恢复 argv、session ID 和项目工作目录。
- Claude 已运行时，未打开的 Codex 仍可启动。
- 缺失 CLI、立即退出、Trust 未启动均返回 `0/1`，不能报告 opened。
- 完整启动集合连续稳定匹配 1000 ms。
- 只清理匹配本次夹具、PID、TTY、argv 和对象 ID 的测试对象。

成功标志：

```text
REAL_TERMINAL_PROVIDER_CONFIRMATION_OK single=1 batch=2 negative=3 cleanup=true
OWNED_PROVIDER_PROCESSES_REMAINING=0
OWNED_TERMINALS_REMAINING=0
```

## 6. 真实 Claude + Codex 混合恢复测试

这是更敏感的 opt-in 测试，只有明确授权并能选定停止会话时才运行：

```bash
CSM_REAL_TERMINAL_SMOKE=1 \
CSM_PROTECT_CLAUDE_ID=<current-session-id> \
cargo test real_claude_codex_native_tabs_smoke -- --ignored --nocapture --test-threads=1
```

约束：

- `CSM_PROTECT_CLAUDE_ID` 用于排除当前对话，不得选择当前会话。
- 选择已停止、目录有效且已接受 Trust 的测试目标。
- 不修改 Trust、真实权限或认证配置。
- 不发送模型提示，不读取或输出真实会话正文。
- 只按本次新 TTY + session ID + 精确 argv 识别和清理 Provider。
- 只关闭本次返回且 ID + TTY 匹配的 Terminal 对象。

成功标志：

```text
REAL_PROVIDER_MIXED_SMOKE_OK exact_flags=true native_tabs=2 claude_registered=true codex_registered=true cleanup=true
```

即使通过，也只证明恢复进程与原生标签，不等于完整历史正文已验收。

## 7. CLI 自动发现与版本

### 只解析，不执行 Provider

macOS 示例：

```bash
CARGO_BIN="$(command -v cargo)"
RUSTC_BIN="$(command -v rustc)"
env -u CSM_CLAUDE_CLI -u CSM_CODEX_CLI \
  PATH="/usr/bin:/bin" RUSTC="$RUSTC_BIN" CSM_REAL_CLI_DISCOVERY=1 \
  "$CARGO_BIN" test provider_cli::tests::real_provider_cli_auto_discovery_smoke \
  -- --ignored --exact --nocapture
```

Windows PowerShell 示例：

```powershell
$cargo = (Get-Command cargo.exe).Source
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:SystemRoot\System32"
Remove-Item Env:CSM_CLAUDE_CLI,Env:CSM_CODEX_CLI -ErrorAction SilentlyContinue
$env:CSM_REAL_CLI_DISCOVERY = '1'
& $cargo test provider_cli::tests::real_provider_cli_auto_discovery_smoke -- --ignored --exact --nocapture
```

成功标志：`REAL_PROVIDER_CLI_DISCOVERY_OK claude=1 codex=1 executed=0`。自动 Node PATH 的成功标志为 `REAL_PROVIDER_RUNTIME_PATH_OK prepared=1 executed=0`。

### 只执行 `--version`

设置 `CSM_REAL_CLI_VERSION=1` 后单独运行 `provider_cli::tests::real_provider_cli_version_with_runtime_path_smoke`，使用 `--ignored --exact --nocapture`。成功标志：

```text
REAL_PROVIDER_CLI_VERSION_OK claude=1 codex=1 prompts=0
```

该测试不发送模型提示、不打印认证配置；`--version` 通过不等于完整恢复通过。

## 8. Windows 原生 WebView2 / Terminal 测试

使用实际 Release App、真实 WebView2 和 UIA，不是 Chrome 修改 Windows UA。运行方法和输出见 **[windows/README.md](windows/README.md)**。

核心成功标志为 `WINDOWS_GUI_SMOKE_OK`，并要求：

- 原生窗口和 owned 标签数量符合场景。
- 精确 argv/cwd/环境与 1000 ms 稳定确认。
- 负向路径不误报 opened。
- 0 JavaScript 异常、0 意外外部 HTTP 请求、0 模型提示。
- `OWNED_TERMINAL_TABS_REMAINING=0`、`OWNED_PROVIDER_PROCESSES_REMAINING=0`。

2026-12-01 当前 Windows 11 ARM64 独立 Release 已重新执行完整套件，run ID 为 `CSM-WIN-1796135967190-8437e8`。4 次成功启动调用均为 1000 ms 稳定确认，5 个交互 Provider、三个并存原生窗口、Codex 关闭后重开、两种 daemon 来源对照、3 种负向保护和 8 路同 UUID 并发均通过；后者只启动 1 个 Provider 和 1 个 owned 标签。真实后端读取隔离更新哨兵且 `auto_check=false`，0 次显式更新/发布页 IPC，设置字节不变。六张截图均已逐张查看，owned 标签和 Provider 清理后为 0。初始 postflight 的 WindowsTerminal PID 基线受 Parallels 短暂 `-Embedding` 进程影响，不能证明持久用户 Terminal 身份不变，该限制单独保留。证据在 `backup/csm-deep-audit-20261201/windows-terminal-current-20261201/`，详细范围见 [windows/README.md](windows/README.md)。

后续以新 run `CSM-WIN-1796140214193-c97f46` 补齐 UIA 基线：通过外层 console 的 `GA_ROOTOWNER` 和环境传递精确排除 Parallels 执行通道，在 App 启动前与 owned 清理后比较其他 Terminal 顶层 HWND、进程身份及标签 Runtime ID。两次外部窗口列表完全一致且均为 0，输出 `EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=0`；完整套件、六张截图查看、独立复核和 VM 临时根目录清理均通过。该空列表不覆盖纯后台进程、其他终端程序或捕获间隔内短暂外部窗口。证据在 `backup/csm-deep-audit-20261201/windows-terminal-uia-baseline-20261201/`。

2026-12-02 的 `.ps1` 回归另覆盖无 Node 子进程的持久 Provider。最终 15,521,792 字节 EXE 上，PS1 run `CSM-WIN-1796145917677-07216b` 得到 `opened=1` 和 1000 ms 稳定确认；完整 run `CSM-WIN-1796146172129-1e402e` 重跑本页全套件，关闭 6 个 owned 标签后 owned 标签与 Provider 均为 0，外部 UIA 基线不变。七张最终截图均已查看，独立复核通过；`pre-clippy` 旧二进制结果不继承。详见 [windows/README.md](windows/README.md)。

## 9. GitHub 更新的真实验收

普通 Rust 与前端 mock 不访问真实 GitHub。项目有真实公开仓库后，另行进行只读验收：

1. 配置真实 `owner/repository`。
2. 同版本安装手动检查，不应显示升级横幅。
3. 旧版本安装检查更高 latest stable Release，应显示横幅。
4. 核对发布页属于同一仓库，Release 名称只作为文本。
5. 验证忽略、稍后提醒、后台失败和手动重试。
6. 不需要下载或安装新包，不伪造高版本 Release。

真实公开仓库的同版本只读检查，以及 macOS 0.1.0 安装版对 `v0.1.1` 的升级横幅已有历史验收记录，详见 [../docs/VALIDATION.md](../docs/VALIDATION.md)。当前 Windows 11 ARM64 独立测试 EXE 已补做同版本与更高版本横幅的真实公开网络验收；本轮新构建的完整安装与授权回归仍未覆盖，这些边界不能由前端 mock 或独立 EXE 结果替代。

## 10. 不可违反的真实测试清理规则

- 永不关闭当前 Claude Code 对话窗口或用户已有 Terminal。
- 不通过“关闭全部 Terminal 窗口”清理，不重启 Terminal 或电脑。
- 只创建、检查和清理当前测试拥有的对象。
- 不把前后 window ID 差集当作清理所有权。
- macOS 清理匹配当前脚本返回的对象 ID 与唯一 TTY。
- Windows 只 Invoke owned 标签自己的唯一关闭子按钮，不调用父窗口 Close。
- 生产代码不得增加窗口关闭、失败自动清理或 AX 清理。
- 不按进程名批量结束 CLI，不停止真实 Codex daemon 或 WindowsTerminal。
- 不修改真实项目 Trust/权限，不直接编辑 TCC 或重置系统安全设置。
- 不读取/打印真实会话正文作为测试日志，不发送模型提示，不绕过锁屏。
- 测试后及时清理；无法证明所有权时保留并报告，不扩大清理范围。

历史实机范围与未覆盖项见 [../docs/VALIDATION.md](../docs/VALIDATION.md)。测试通过不等于“已经没有 bug”。
