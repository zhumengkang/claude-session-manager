# 功能与界面示例

[文档中心](README.md) · [安装与授权](INSTALL.md) · [使用指南](USAGE.md) · [GitHub 更新](UPDATES.md) · [验证记录](VALIDATION.md)

> 以下第 1–7 节为 Chrome 前端图片，使用模拟 IPC 与 `/mock/...` 路径；第 8–9 节为 Windows 隔离夹具与原生标签；第 10 节为 macOS 本地构建与合成仓库的 Git 面板实拍。`docs/images/` 另含作者本机 macOS / Windows 安装版实机截图（`csm-macos-live-*.png`、`csm-windows-live-*.png`），只显示会话标题，不含消息正文。示例截图证明对应记录的界面渲染，不等于所有平台或真实账号恢复均已验收。

## 1. Claude 会话管理

![Claude 主界面、目录分组、搜索、收藏与详情](images/csm-ui-claude.png)

- Claude / Codex 顶部切换。
- 搜索、过滤、收藏筛选和目录分组。
- 全选、多选与收藏批量入口。
- 会话标题、项目路径、消息数量与更新时间。

## 2. 最新消息与 Markdown 详情

![最新消息、元数据、Markdown 和代码块](images/csm-ui-detail.png)

- 默认定位最新消息。
- 向上加载更早历史，固定首页快照避免后续追加打乱分页。
- Markdown、代码块与 HTML 转义。
- 消息内搜索只针对当前已加载内容。

## 3. 全选、多选与单窗多标签

![全选、多选和单窗多标签按钮](images/csm-ui-selection.png)

每个非空批次创建一个新的原生 Terminal 窗口，窗口内包含所选数量的顶部标签。完全重复的批次不新增窗口；不相交的后续批次可继续创建新窗口。

- 收藏保存在本机；电脑重启后点“打开收藏（单窗多标签）”可恢复当前 Provider 的全部收藏。
- 也可勾选任意多条已停止会话，点“单窗多标签”只打开选中的这一批。
- 批开前自动预检；不可用项、平台提示或同 UUID 多文件别名会触发确认。预检保留每个文件身份，别名默认只选一个，可切换选择且互斥；无效的前置文件不会遮住后续有效文件。
- 已运行项在打开时自动跳过；完成后显示逐项结果清单，包括“重复，未启动”和重复数量，并自动记录“上次批次”。
- 结果弹窗或“批次”面板可保存命名批次；命名批次支持恢复和删除，最多保存 20 个。
- “上次批次”按钮直接恢复最近一次成功批开，不需要重新勾选。

![一个 Terminal 原生窗口包含多个顶部标签](images/terminal-tabs.svg)

上图是结构示意。macOS 的真实 AX 和 Windows UIA 验收边界见 [VALIDATION.md](VALIDATION.md)。

## 4. Codex 主会话与子线程

![Codex 主会话、子线程、消息计数与详情](images/csm-ui-codex.png)

- 主会话与子线程标识。
- 消息数量异步补充，不阻塞整个列表。
- Codex 使用独立筛选、选择和收藏批量。
- 读取 rollout 与内嵌 SQLite 状态库，不需要外置 `sqlite3`。

## 5. 右键操作

![打开、导出、复制路径与文件管理器菜单](images/csm-ui-context-menu.png)

支持打开会话、导出 Markdown、复制 Session ID / 项目路径 / 文件路径，以及在 Finder / Explorer 中显示文件。Windows Explorer 的真实系统行为仍未完成实机验收。

## 6. GitHub 更新面板与新版本横幅

![GitHub 更新设置和检查结果](images/csm-ui-update.png)

左侧“更新”可配置公开仓库、自动检查和手动检查。当前版本由运行程序提供；Release 名称以纯文本显示。

![发现更高稳定版本后的升级横幅](images/csm-ui-update-banner.png)

更高稳定版本会显示“查看发布页升级”“忽略此版本”和“稍后提醒”。这两张图来自前端模拟高版本场景；不是某个真实 GitHub 仓库已有新版本的证据，也不表示应用会自动下载安装。

## 7. 最小宽度布局

![900px 最小宽度附近的白色布局](images/csm-ui-900.png)

窗口最小宽度为 900px、最小高度为 600px。前端 mock 检查 900px 布局无横向页面溢出；这不是所有系统缩放和字号的完整兼容性保证。

## 8. Windows 11 ARM64 真实 WebView2

![Windows 11 ARM64 Release App 的白色界面与合成会话详情](images/csm-windows-webview2.png)

来自真实 Windows Release App + WebView2 + 合成夹具，不是 Chrome 修改 User-Agent 的截图。新增 GitHub 更新功能尚未在该旧 Windows 二进制中验收。

## 9. Windows Terminal 原生标签

![Claude 收藏批开创建的 Windows Terminal 两个顶部标签](images/csm-windows-terminal-tabs.png)

![Claude 已运行后 Codex 在另一原生窗口创建的标签](images/csm-windows-codex-terminal-tab.png)

两张图片分别来自已验证所有权的 Terminal HWND。测试只操作并清理自己的合成标签，不操作用户已有 Terminal。当前 Windows 已运行会话仍不能聚焦原标签。

## 10. 项目 Git 提交记录

目录视图的每个项目标题右侧有 **Git 提交** 按钮；会话详情标题栏和会话右键菜单也提供 Git 入口。点击后才读取该项目的本地仓库，启动和列表渲染不访问 Git。

- 概览：当前分支 / detached HEAD / 尚未提交、HEAD 短对象 ID、上游领先与落后、暂存 / 未暂存 / 未跟踪 / 冲突计数、stash 数量、合并或变基状态、浅克隆与 worktree 标记。
- 提交列表：当前 HEAD、全部本地分支或指定本地分支；显示短对象 ID、标题、作者、时间和引用标签；分页加载更早提交。
- 提交详情：完整说明、作者、父提交、按第一个父提交比较的文件路径与变更类型；支持复制完整提交 ID。
- GitHub 深链：每个 `github.com` 远程都显示自己的仓库入口；同一远程的多个 `url` / `pushurl` 会逐条列出并标注 `fetch`、`push`、`fetch / push` 或 `其他`，不会把第一个地址当成唯一推送目标。顶部关联按钮依次遵循当前分支 `pushRemote`、全局 `remote.pushDefault` 和当前分支跟踪远程，且只有该远程的全部推送目标都可读、为 GitHub 且同仓库时才生成；无明确配置时，只有抓取主地址唯一且 GitHub 推送目标一致才生成后备入口。不可读的 `pushurl`、多个不同仓库或非 GitHub 推送目标都不会被合并成一个猜测目标。提交链接也只在仓库唯一时生成，不能用当前分支配置推断任意提交的远程归属。其他远程只显示清洗后的地址，不生成 GitHub 按钮。
- 关联状态：`githubAssociation` 区分 `explicit`、`unique`、`unresolved` 和 `unreadable`。显式配置存在但不可读、目标不是 GitHub、或推送目标不一致时不后备、不生成顶部默认仓库按钮，并显示对应说明。提交归属独立按完整远程清单中的唯一仓库判断，不会被当前分支状态越权决定。
- 只读：不执行 fetch、checkout、commit、push、stash、merge 或 rebase；不写 `.git`；不读取文件正文或生成逐行 diff；不调用 GitHub API。
- 非 Git 项目只显示空状态，不会自动初始化；项目本身不是仓库时，会检查项目内最多向下 3 层的嵌套仓库，完整扫描只发现一个时直接打开，多个时列出候选；若多个候选中只有一个已有提交则优先打开它。最多检查 2,000 个目录、列出 30 个候选，达到扫描上限或遇到不可读条目会提示结果不完整，部分结果不自动选择。自动选择后可重新打开候选并切换，也能手动输入更深层或其他本地仓库路径。
- 当前分支无提交但其他本地分支有提交时，自动切到“全部本地分支”；状态读取失败只显示降级提示，不再遮住可读取的提交。后续分页固定第一页的本地分支端点，避免外部移动 HEAD 后重复或漏项。分支 / 标签、提交分页与仓库扫描达到安全上限时均有明确提示，远程错误或截断不会显示成“无远程”。

![Git 的三个入口：项目标题、会话详情标题栏与右键菜单](images/csm-macos-git-entries.png)

> 上图来自 2026-12-01 macOS 本地构建，使用隔离配置和 `/private/tmp` 下的合成项目；项目、会话、提交与远程均为测试数据，不是安装版截图，也不含真实会话内容。

![macOS 本地构建的只读 Git 面板：合成仓库 alpha 的分支、工作区计数、提交列表、提交详情与 GitHub 按钮](images/csm-macos-git-panel.png)

> 上图来自 2026-12-01 macOS 本地构建，使用隔离配置和 `/private/tmp` 下的合成仓库；仓库名、提交、作者与远程均为测试数据，不是安装版截图，也不含真实会话内容。

当前 Git 面板的三个入口已在前端 mock、Rust 合成仓库测试和 macOS 本地构建的真实 WKWebView 上核对；关联状态初修后的真实复验还覆盖显式配置不可读、远程部分失败和 32 项显示截断。最后的分支关联 / 提交归属交叉场景已在重新构建的当前 macOS debug 上完成真实 WKWebView 复验，也在当前 Windows 11 ARM64 Release 的真实 WebView2 上完成同样三场景复验；两边各三张场景截图均已逐张查看，Windows 场景的 120 条 `.git` 元数据记录前后一致。旧安装版未包含本次 GitHub 地址修复，不能作为当前 Git 面板的验收证据。2026-12-02 用户授权后，当前源码构建已替换 `/Applications` 安装版，并在真实 WKWebView 中用真实仓库本地元数据和隔离合成会话验证 GitHub 地址面板。随后同一源码的四项 opt-in 真实 Terminal / CLI 测试全部通过，其中官方 CLI 测试使用真实 `claude` 和 `codex`；但没有对安装版 GUI 做 Terminal 点击验收，这些测试也不等于官方账号下完整 TUI 历史或正文恢复。Windows 套件因没有注册的 Parallels 虚拟机未执行。本文没有把 mock 或本地测试构建截图当作真实安装版截图。界面和只读边界见 [USAGE.md · 查看项目 Git 提交记录](USAGE.md#7-查看项目-git-提交记录)，最终测试数字与未覆盖项见 [VALIDATION.md](VALIDATION.md)。

## 11. 视觉与资源约束

- 白色卡片式 GUI，使用系统窗口装饰。
- 本地 Tabler 1.4.0，无运行时 CDN。
- 不通过界面覆盖 Terminal 默认字体、字号、配色或布局。
- 更新提示、会话详情和导出提示使用文本渲染，不把 Release 或会话内容当 HTML 执行。

更多图片生成方式见 [images/README.md](images/README.md)。
