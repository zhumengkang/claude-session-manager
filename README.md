<p align="center">
  <img src="src-tauri/icons/icon.svg" width="96" alt="Claude Session Manager 应用图标">
</p>

<h1 align="center">Claude Session Manager</h1>

<p align="center">
  <b>Claude Code 与 Codex 的本地会话管理器</b><br>
  把散落在各个项目里的历史会话收进一个干净、快速的白色桌面应用：<br>
  浏览、搜索、收藏、查看完整消息、导出 Markdown；重启电脑后收藏还在，<br>
  把收藏或任意勾选的会话收进同一个 Terminal 窗口的多标签里继续。
</p>

<p align="center">
  <img alt="平台：macOS Apple Silicon / Windows 11 ARM64" src="https://img.shields.io/badge/平台-macOS%20Apple%20Silicon%20%7C%20Windows%2011%20ARM64-2f6fed">
  <img alt="技术栈：Rust + Tauri 2" src="https://img.shields.io/badge/技术栈-Rust%20%2B%20Tauri%202-24C8DB">
  <img alt="源码版本：0.1.1" src="https://img.shields.io/badge/源码版本-0.1.1-informational">
  <img alt="安装版：0.1.1" src="https://img.shields.io/badge/安装版-0.1.1-2ea043">
</p>

<p align="center">
  <img src="docs/images/csm-macos-live-ui.png" alt="Claude Session Manager 的 macOS 安装版主界面：按项目分组浏览 Claude Code 与 Codex 会话，支持搜索、收藏、全选、详情与恢复">
</p>

## 这是什么

**Claude Session Manager** 是一个用 **Rust + Tauri 2** 编写的本地桌面应用，用来管理 **Claude Code** 和 **Codex** 的会话历史。它自动扫描本机所有项目目录，把散落的会话集中到一个白色 GUI 里，让你不用记 Session ID、不用翻目录，就能找到、看懂并继续任意一次对话。

### 最常用的场景

| 场景 | 怎么操作 | 得到什么 |
| --- | --- | --- |
| **电脑关机或重启后，继续上次的工作** | 先把要保留的会话点星收藏；下次打开管理器，点底部 **“打开收藏（单窗多标签）”** | 当前 Provider 的全部收藏（已运行的自动跳过）恢复到**一个新 Terminal 窗口**，每个会话一个顶部标签 |
| **只打开指定的几条会话** | 在列表里勾选任意多条**已停止**会话，点 **“单窗多标签”** | 只为选中的会话新建**一个**窗口和对应标签（已运行会话自动跳过）；不会混入另一个 Provider，也不会关闭已有终端 |
| **只继续一条会话** | 点 **“打开会话”**，或在会话上右键打开 | 在原项目目录启动对应 CLI；macOS 会优先尝试聚焦已运行标签，Windows 会阻止重复启动 |
| **反复打开同一组会话** | 批开后点结果里的 **“保存这批”**，或在 **“批次”** 面板保存当前勾选；以后点 **“↺ 上次批次”** 或 **“批次 → 恢复”** | 按保存的会话引用重新预检并打开，不用每次重新勾选；只保存引用，不改动会话文件 |

> 收藏保存在本机，关机或重启不会丢失。管理器不会在登录后自动恢复收藏；需要时点上面的批量按钮即可。

- **统一会话库**：Claude Code 与 Codex 双来源，按项目自动分组。
- **找得到**：关键词搜索、时间 / 收藏过滤、全选与多选。
- **看得清**：最新消息优先，向上加载更早历史，支持 Markdown、代码块与会话内搜索。
- **带得走**：一键导出 Markdown，复制 Session ID、项目路径或文件路径。
- **项目 Git 记录**：目录视图每个项目旁有 **Git 提交** 按钮；选中会话后，详情标题栏和右键菜单也提供同一入口。按需只读打开本地仓库，显示 HEAD、上游、工作区计数、分支、标签与提交详情。项目本身不是仓库时，会检查项目内最多向下 3 层的嵌套仓库（包括 worktree），完整扫描只发现一个时直接打开，多个时列出候选；若只有一个候选已有提交则优先打开它。自动选择后可返回候选并切换，也可手动输入其他本地仓库路径；当前分支无提交但其他本地分支有提交时自动显示全部本地分支历史。多个 GitHub 远程分别显示自己的入口，同一远程的多个 `url` / `pushurl` 也会逐条显示并标注抓取或推送用途；不会把 `origin` 或第一个地址当作必然的推送目标。没有明确关联且仓库不唯一时不生成默认仓库按钮或猜测的提交链接。GitHub 远程只提供在浏览器打开的深链，不调用 GitHub API。
- **批量恢复**：收藏或勾选的会话只新建一个 Terminal 窗口，多个顶部标签；已运行会话自动过滤，不重复启动旧快照。
- **批次记忆**：自动记录上次成功批开；可保存最多 20 个命名批次，重启管理器后仍能一键恢复同一组会话。
- **批开预检与结果清单**：有不可用会话、同 UUID 多文件候选或平台提示时先逐项确认；同 UUID 别名默认只选一个，可切换选择。结果明确列出已打开、已运行跳过与重复未启动，并核对进程工作目录，未确认不会报告成功。
- **本地优先**：没有远程服务后端，UI 不加载运行时 CDN；除更新检查外不联网。
- **有更新提醒**：内置公开仓库，发现更高稳定版本时显示横幅并打开发布页，不自动下载或安装。

## 界面预览

| macOS 实机：更新面板 | macOS 实机：0.1.0 发现新版本 |
| --- | --- |
| ![macOS 安装版的应用更新面板，内置 GitHub 仓库与版本检查](docs/images/csm-macos-live-update.png) | ![macOS 0.1.0 安装版显示发现新版本 0.1.1 的升级横幅](docs/images/csm-macos-live-banner.png) |

| Windows 11 ARM64 实机界面 | Windows 实机：更新面板 |
| --- | --- |
| ![Windows 11 ARM64 安装版的白色会话管理界面](docs/images/csm-windows-live-ui.png) | ![Windows 安装版的更新面板与真实版本检查结果](docs/images/csm-windows-live-update.png) |

| 勾选多条会话，准备批量打开 | 一个批次，一个新窗口，多个顶部标签（结构示意） |
| --- | --- |
| ![勾选多条已停止会话后，底部显示“打开收藏（单窗多标签）”和“单窗多标签”按钮](docs/images/csm-ui-selection.png) | ![一个 Terminal 原生窗口包含多个顶部会话标签](docs/images/terminal-tabs.svg) |

| 会话详情、Markdown 与代码块 | Codex 主会话与子线程 |
| --- | --- |
| ![Claude 会话详情：消息、元数据、Markdown 与代码块](docs/images/csm-ui-detail.png) | ![Codex 会话、子线程与消息计数](docs/images/csm-ui-codex.png) |

> 实机截图来自作者本机的 macOS / Windows 安装版，只显示会话标题，不含消息正文、凭据或完整路径；其余截图为前端渲染的演示数据，`terminal-tabs.svg` 是结构示意，不是 Terminal 截图。

## 快速开始

| 我想 | 去哪里 |
| --- | --- |
| 第一次安装，照着做 | [docs/INSTALL.md](docs/INSTALL.md)（含安装前检查、逐步骤操作和常见卡点） |
| 安装 macOS Apple Silicon 版 | [docs/INSTALL.md · macOS 安装 DMG](docs/INSTALL.md#2-macos-安装-dmg) |
| 安装 Windows 11 ARM64 版 | [docs/INSTALL.md · Windows 安装](docs/INSTALL.md#3-windows-11-arm64-安装与首次启动) |
| 第一次从源码编译 | [docs/BUILD.md · 从零开始](docs/BUILD.md#0-从零开始第一次编译照着做) |
| 更新已安装的旧版本 | [docs/DEPLOYMENT.md · 已有安装如何更新到新版本](docs/DEPLOYMENT.md#已有安装如何更新到新版本) |
| 从源码编译（环境已就绪） | [docs/BUILD.md](docs/BUILD.md) |

> **安装包由作者在 [GitHub Releases](https://github.com/zhumengkang/claude-session-manager/releases) 页单独上传，本仓库只托管源码。** 当前 `v0.1.1` 已提供 macOS Apple Silicon DMG、Windows 11 ARM64 NSIS 和独立 EXE；源码 main 与安装版的版本字段均为 `0.1.1`。发布页暂时没有附件时，可等待上传或按 [源码编译](docs/BUILD.md) 自行构建。
>
> 相同版本字段不表示后续源码提交已经进入既有安装附件。当前分支的功能、修复、验证结果和未发布边界见 **[更新日志](CHANGELOG.md)**；本次源码更新不会自动改变既有 Release 或生成新安装包。

**GitHub 仓库边界：** 本目录是源码专用 Git 根目录，只允许提交源码、锁文件、测试、文档及必要源码资源；DMG、App、EXE、MSI、压缩包、构建产物和真实会话数据不得进入 Git。二进制附件只由项目所有者在 GitHub Release 单独上传，规则见 [GitHub 源码专用仓库与附件隔离](docs/GITHUB_SOURCE_ONLY.md)。

## 文档导航

| 需求 | 文档 |
| --- | --- |
| **按任务查找全部文档** | **[docs/README.md](docs/README.md)** |
| **安装文件、macOS/Windows 首次启动与授权** | **[docs/INSTALL.md](docs/INSTALL.md)** |
| 浏览、收藏、详情、单开、单窗多标签、批次记忆、导出 | **[docs/USAGE.md](docs/USAGE.md)** |
| 查看项目本地 Git 提交与 GitHub 提交链接 | **[docs/USAGE.md · 查看项目 Git 提交记录](docs/USAGE.md#7-查看项目-git-提交记录)** |
| **GitHub 新版本检查、升级横幅与忽略版本** | **[docs/UPDATES.md](docs/UPDATES.md)** |
| 更新、自启动、卸载、回滚、数据保留 | [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md) |
| macOS / Windows 源码编译 | [docs/BUILD.md](docs/BUILD.md) |
| CLI/Node 自动发现、数据目录、环境变量、隐私 | [docs/CONFIGURATION.md](docs/CONFIGURATION.md) |
| 列表为空、只有 shell、权限或重复运行问题 | [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) |
| 功能与界面截图 | [docs/FEATURES.md](docs/FEATURES.md) |
| 架构与源码结构 | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| Windows 实现细节 | [docs/WINDOWS.md](docs/WINDOWS.md) |
| 测试与历史验收记录 | [docs/VALIDATION.md](docs/VALIDATION.md) · [smoke-tests/README.md](smoke-tests/README.md) |
| 功能、修复与未发布范围 | **[CHANGELOG.md](CHANGELOG.md)** |
| 开源发布与许可证 | [docs/RELEASE.md](docs/RELEASE.md) |
| **GitHub 只上传源码、附件隔离与提交前检查** | **[docs/GITHUB_SOURCE_ONLY.md](docs/GITHUB_SOURCE_ONLY.md)** |

**阅读顺序：** [二进制安装与授权](docs/INSTALL.md) → [使用指南](docs/USAGE.md) → 出现问题时查 [故障排查](docs/TROUBLESHOOTING.md)。开发者再阅读 [源码编译](docs/BUILD.md)。

---

## 1. 二进制安装与授权

### 选择安装包

| 平台 | 安装文件 | 当前核对范围 |
| --- | --- | --- |
| macOS Apple Silicon | `Claude.Session.Manager_0.1.1_aarch64.dmg` | `v0.1.1` Release 提供；版本、arm64 架构与 ad hoc 签名结构已核对 |
| Windows 11 ARM64 | `Claude.Session.Manager_0.1.1_arm64-setup.exe` | `v0.1.1` Release 提供；安装器与内置应用的 0.1.1 / ARM64 已核对 |
| Windows 11 ARM64（免安装） | `csm-app.exe` | `v0.1.1` Release 提供；独立 0.1.1 / ARM64 可执行文件 |

直接下载：**[macOS Apple Silicon DMG](https://github.com/zhumengkang/claude-session-manager/releases/download/v0.1.1/Claude.Session.Manager_0.1.1_aarch64.dmg)** · **[Windows 11 ARM64 NSIS](https://github.com/zhumengkang/claude-session-manager/releases/download/v0.1.1/Claude.Session.Manager_0.1.1_arm64-setup.exe)** · **[Windows 11 ARM64 独立 EXE](https://github.com/zhumengkang/claude-session-manager/releases/download/v0.1.1/csm-app.exe)**

安装前确认文件来自项目所有者的 Release 或明确交付目录，并核对平台、架构、版本和文件名。不要运行来源不明的转载包、证书修复包或历史备份。

> GitHub Release 同时提供自动生成的源码归档和项目所有者单独上传的 DMG / NSIS；Git 仓库本身仍然只包含源码。不要使用来源不明的转载包。

### macOS 安装与首次授权

1. 退出旧版，挂载 DMG。
2. 将完整的 **Claude Session Manager.app** 拖入 `/Applications`，推出 DMG。
3. 当前是 ad hoc 签名、未 Developer ID、未公证。首次启动如果被拦截，先尝试启动一次，再打开“系统设置 → 隐私与安全性 → 安全性”，确认对象后点击“仍要打开”，并在后续窗口确认“打开”。
4. **当前构建不需要在钥匙串中“信任开发者”或添加证书信任。** 不要全局关闭 Gatekeeper、SIP 或 SmartScreen。
5. 首次恢复时按实际提示允许：
   - **自动化 / Apple Events：Claude Session Manager → Terminal**。
   - **辅助功能 / Accessibility：Claude Session Manager 本身**。
6. 项目位于桌面、文稿、下载或外置磁盘时，按需允许对应文件夹访问；不需要直接开启完全磁盘访问。
7. 授权后完全退出并重开 App，再用可信测试会话验证。

```bash
codesign --verify --deep --strict --verbose=2 \
  "/Applications/Claude Session Manager.app"
```

严格签名检查只证明应用包结构完整，不等于 Apple 已公证。替换构建后系统开关仍打开，不代表旧授权一定认可新副本。完整的 Gatekeeper、权限和重新授权步骤见 **[docs/INSTALL.md](docs/INSTALL.md)**。

### Windows 安装与首次启动

1. 确认 WebView2 Runtime、Windows Terminal、`powershell.exe` 和相应 CLI 已在同一 Windows 用户环境中安装。
2. 关闭旧管理器，以安装旧版的同一用户运行 NSIS，不需要管理员 PowerShell。
3. 当前没有 Authenticode 发布者签名。SmartScreen 出现提示时，只有确认来源和文件名后，才由你决定是否点击“更多信息 → 仍要运行”；不要关闭 SmartScreen、Defender 或添加排除项。
4. 从开始菜单启动，默认安装位置：

   ```text
   %LOCALAPPDATA%\Claude Session Manager\csm-app.exe
   ```

5. 不要通过全局修改 PowerShell 执行策略解决安装问题，也不要为了读取其他用户会话而以管理员身份运行。

完整安装、SmartScreen、独立可执行文件、权限与首次验证见 **[docs/INSTALL.md](docs/INSTALL.md)**。

---

## 2. 使用

1. 顶部切换 **Claude / Codex**。
2. 按项目目录分组、搜索、过滤、收藏、全选或多选。
3. 点击会话查看详情；默认定位最新消息，可向上加载更早历史。
4. 右键可导出 Markdown、复制 Session ID/项目路径/文件路径，或在文件管理器中显示。
5. 点击“打开会话”恢复单个会话。
6. 选择多个会话后点击“单窗多标签”：**本次非空批次创建一个新的原生 Terminal 窗口，其中包含所选数量的顶部标签**。有不可用会话、同 UUID 文件别名或平台提示时会先显示预检，普通批次直接打开；完成后显示逐项结果（包括重复未启动），并可保存为命名批次。
7. 切到 **目录** 视图，点项目名旁的 **Git 提交** 按钮；也可以选中会话后点详情标题栏的 **Git 提交**，或在会话上右键选择 **Git 提交记录**。面板显示该项目的本地提交、分支、标签、工作区状态和 GitHub 深链，只在点击后读取，不会在启动或渲染列表时访问仓库。项目本身不是仓库时，面板会检查项目内最多向下 3 层的嵌套仓库：完整扫描只发现一个时直接打开，多个时列出候选；若只有一个候选已有提交则优先打开它。自动选择后可点“选择仓库”改选，候选之外可输入实际路径；扫描、引用或历史分页达到安全上限时会明确提示。

![Claude 主界面、目录分组、搜索、收藏与详情](docs/images/csm-ui-claude.png)

### 固定恢复命令

```bash
claude --dangerously-skip-permissions -r <session-id>
```

```bash
codex --dangerously-bypass-approvals-and-sandbox resume <session-id>
```

> **安全提示：** 这些参数会跳过 Claude Code 权限提示，或绕过 Codex 审批与沙箱。只恢复理解和信任的本地项目；会话历史可能包含继续执行命令或修改文件的内容。本管理器不提供额外沙箱。macOS 单开还会处理本次新窗口中的目录 Trust 提示，具体边界见 [使用指南](docs/USAGE.md#2-恢复命令与安全提示)。

### 批量与重复保护

- 一个批次一个**新窗口**，不是限制每个 Provider 只能有一个窗口。
- 不相交的后续批次继续形成新窗口。
- 完全相同 Provider/session 已运行时不重复启动旧快照。
- 不同 Provider、不同 session 不互相阻塞。
- 部分会话已运行时，新窗口只承载其余停止会话。
- macOS 沿用系统 Terminal 默认设置；Windows 不覆盖默认字体、配色或布局。
- 生产批量代码不批量关闭窗口，也不在失败后自动清理其他对象。

详细规则见 **[docs/USAGE.md](docs/USAGE.md)**。

---

## 3. 部署、更新与卸载

### 应用内 GitHub 更新提醒

1. 点击左侧底部 **“⇧ 更新”**。面板已内置公开仓库 `zhumengkang/claude-session-manager`，无需手动填写。
2. 按需开启自动检查，点击“保存并检查更新”。
3. 发现更高稳定 Release 时，顶部横幅提供“查看发布页升级”“忽略此版本”和“稍后提醒”。
4. 当前只检查、提醒并打开 GitHub 发布页，**不会自动下载、替换、安装或重启**。

启动时自动检查和运行期间每 6 小时检查均可配置。使用 fork 时可在面板改成自己的 `owner/repository`。详见 **[docs/UPDATES.md](docs/UPDATES.md)**。

> 当前公开仓库的 latest stable 为 `v0.1.1`，提供 macOS Apple Silicon DMG、Windows 11 ARM64 NSIS 和独立 EXE，源码与安装版均为 0.1.1。安装版 0.1.0 在 latest 为 `v0.1.0` 时完成过真实只读同版本检查；现在 0.1.0 检查会显示 0.1.1 升级横幅，可用于验证更高版本提醒。应用不会自动下载、替换或安装。

### 平台部署与数据

- macOS 更新：退出 App，完整替换 `/Applications` 中的应用包，再检查 strict codesign、CDHash 和授权。
- Windows 更新：关闭旧管理器，运行已核验的新 NSIS，再核对 `%LOCALAPPDATA%` 中的实际安装文件。
- 已有安装更新：看到升级横幅或手动检查后，按 [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md#已有安装如何更新到新版本) 的步骤替换；仅源码发布、没有安装附件的版本无需更新。
- 登录自启动只打开管理器，**不会自动批量恢复收藏或创建 Terminal**。
- 卸载时可处理本应用自己的缓存、日志和自启动项；**不要删除整个 `~/.claude` 或 `~/.codex`**。
- 收藏、导出和真实 CLI 会话数据应与管理器程序文件分开处理。

完整步骤、数据保留表与回滚说明见 **[docs/DEPLOYMENT.md](docs/DEPLOYMENT.md)**。

---

## 4. 从源码编译

> 本节特意放在二进制安装和使用之后。只想使用应用时无需安装开发环境。

### macOS

准备 Xcode Command Line Tools、stable Rust、CMake 和 Tauri CLI 2。构建会通过 `libgit2-sys` 调用 CMake 编译 vendored libgit2，不需要系统 libgit2：

```bash
xcode-select --install
cmake --version
cargo install tauri-cli --version "^2.0.0" --locked
cargo tauri build
```

输出：

```text
src-tauri/target/release/bundle/macos/Claude Session Manager.app
src-tauri/target/release/bundle/dmg/Claude Session Manager_<version>_<arch>.dmg
```

### Windows

准备 stable Rust MSVC、Visual Studio C++ 工作负载、Windows SDK、CMake、Tauri CLI 2 和 WebView2。CMake 必须可从 `PATH` 调用，用于编译 vendored libgit2：

```powershell
cmake --version
cargo tauri build --bundles nsis
```

输出目录：

```text
src-tauri/target/release/bundle/nsis/
```

### 普通检查

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
./smoke-tests/run-frontend-smoke.sh
```

前端是静态 HTML/CSS/JavaScript，没有前端构建步骤；Node/Chrome 只用于前端 mock 冒烟。真实 Terminal 测试为独立 opt-in，不能直接对所有 ignored 测试使用 `--include-ignored`。

完整环境、架构、签名、公证、Windows 构建和 CI 边界见 **[docs/BUILD.md](docs/BUILD.md)**。

---

## 5. 功能与界面

- Claude / Codex 切换，扫描本机所有已发现项目目录。
- 目录分组、搜索、过滤、收藏、全选和多选。
- 最新消息优先、反向历史分页、消息内搜索、Markdown 和代码块。
- 单会话恢复与每批一个新窗口的原生多标签恢复。
- 上次批次、最多 20 个命名批次、批开预检与逐项结果清单。
- 目录视图每项目 Git 面板：项目标题、会话详情标题栏和右键菜单三个入口；只读本地 HEAD、上游、工作区计数、分支、标签、提交详情和 GitHub 深链。
- 精确重复保护、跨 Provider 独立启动、1000 ms 稳定启动确认。
- Markdown 导出、路径复制和文件管理器显示。
- 可选登录后启动管理器本身。
- GitHub latest stable Release 检查、GUI 新版本横幅、忽略版本与发布页跳转。
- 本地 Tabler 1.4.0，无运行时 CDN。

![Windows 11 ARM64 中真实 Release App 的白色界面与合成会话详情](docs/images/csm-windows-webview2.png)

更多 Claude/Codex、选择、右键菜单、最小宽度及 Terminal 截图见 **[docs/FEATURES.md](docs/FEATURES.md)**。图片包含作者本机实机截图与前端渲染图；实机截图只显示会话标题，不含消息正文、凭据或完整路径。

---

## 6. 数据、自动发现与隐私

默认位置：

| 数据 | 默认位置 |
| --- | --- |
| Claude 会话 | `~/.claude/projects/<project-slug>/<session-uuid>.jsonl` |
| Codex rollout | `~/.codex/sessions/YYYY/MM/DD/rollout-...-<uuid>.jsonl` |
| Codex SQLite | `~/.codex/state_5.sqlite` |
| 批次记忆 | `~/.claude/session-batches.json`（随 `CLAUDE_CONFIG_DIR` 变化） |

`~` 按当前用户动态解析，Windows 对应 `%USERPROFILE%`。支持 `CLAUDE_CONFIG_DIR`、`CODEX_HOME`，以及 `CSM_CLAUDE_CLI`、`CSM_CODEX_CLI`、`CSM_NODE_CLI` 的**绝对路径**覆盖；未覆盖时自动搜索 PATH 和常见用户安装位置，不写死用户名。

除用户配置的 GitHub 更新检查外，管理器没有远程服务后端，UI 不加载运行时 CDN。恢复后的 Claude/Codex 按自己的配置联网。收藏、批次记忆、缓存、更新设置和日志仍可能包含 Session ID、标题、项目路径、仓库名或 TTY，分享前必须脱敏。

详见 **[docs/CONFIGURATION.md](docs/CONFIGURATION.md)**。

---

## 7. 架构与实现

```text
静态 UI（src/index.html）
          │ Tauri IPC
          ▼
共享 Rust 后端（src-tauri/src/main.rs）
          ├── Claude / Codex 本地存储、收藏、缓存、反向分页
          ├── 内嵌 rusqlite / SQLite 只读访问 Codex 状态库
          ├── git/（types / engine_git2 / commands）：只读 Git 概览、提交与引用
          ├── update_checker.rs：公开 GitHub Release 检查与更新设置
          ├── macOS：OSAScript、Terminal、launchctl、open -R
          └── Windows：sysinfo / Restart Manager、wt.exe、HKCU Run、Explorer
```

- Tauri 2、Rust 2021、Serde、Chrono、Tokio、rusqlite、BLAKE3、sysinfo。
- 只读 Git 使用 git2 / 静态链接的 libgit2；关闭默认网络特性，不执行 fetch、checkout、commit 或 push。
- 更新模块使用 reqwest + native-tls、semver 和 open；固定访问 GitHub 官方 API，不自动下载或替换应用。
- macOS 单开和批量恢复保持同步主线程 IPC；自动化期间仍可能阻塞 UI。
- Windows 阻塞启动通过 `spawn_blocking` 执行。
- 生产批量不关闭 Terminal，不执行失败自动清理。

详见 **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** 和 **[docs/WINDOWS.md](docs/WINDOWS.md)**。

---

## 8. 验证状态与已知边界

2026-12-02 真实 `.ps1` Provider 修复与最终复验后，当前源码 macOS debug / release Rust 均为 **193 通过 / 0 失败 / 13 项显式 ignored**；Windows 11 ARM64 Release 为 **174 通过 / 0 失败 / 8 项显式 ignored**，全量日志中的 Git Rust 仍为 **59 项通过**。macOS 严格 Clippy 与最终 `cargo fmt --check` 退出码 0；Windows `cargo clippy --release --all-targets -- -D warnings` 退出码 0。完整前端 mock **114 条 PASS 记录**、Git 面板前端 **107 条 PASS**、批次功能前端 **62 条 PASS**；独立审查前端 **53 条 PASS**，汇总 **27/27 通过**。新增覆盖持久 `.ps1` Provider 的无 Node 子进程识别、完整 owned PowerShell 包装、精确恢复参数，以及 recorded PID 遇到不同编码 UUID 时拒绝误判；此前的文件身份、GitHub 关联和更新设置隔离覆盖保持。

关联状态初修后，使用当时的 debug 二进制、三个合成仓库和三条隔离合成会话完成真实 WKWebView 复验：显式关联配置不可读时不后备、不生成猜测链接；部分远程错误与 32 项截断均如实披露。三张当时窗口的截图已实际查看，三个仓库的 **126 条元数据记录**前后一致。随后重新构建当前 debug，另用三个合成仓库完成这三种交叉场景的真实 WKWebView 复验；三张新截图已逐张查看，120 条 `.git` 元数据记录前后一致。最终 Windows 11 ARM64 Release 也使用三个合成仓库完成同样三场景的真实 WebView2 复验，三张截图已逐张查看，120 条 `.git` 元数据记录不变，0 JavaScript 异常、WebView 页面 0 意外外部 HTTP 资源请求、0 次外部链接调用；最终复验以 `CSM_UPDATE_CONFIG_DIR` 哨兵设置证明更新目录隔离，`auto_check=false` 且 0 次更新检查。独立 EXE 为 **15,507,456 字节**、0.1.1、PE machine `0xAA64`，依赖清单无 libgit2 动态库。Windows VM 没有 rustfmt 组件，因此 Windows 格式检查未执行。上述 Git 场景本身不创建 Terminal；当前真实 Terminal/daemon 覆盖见下段。未生成新的 macOS Release App、未覆盖或重启 `/Applications` 安装版，也未点击系统浏览器深链。此前第三轮 Windows **156 通过 / Git 50 通过**仅保留为历史普通测试数字，不与该轮 169 / Git 59 或当前 174 / Git 59 混写。

2026-12-02 后续按用户授权完成了针对 GitHub 地址归属的 macOS 安装版更新：`private` 改为 `https://github.com/zhumengkang/anything-analyze.git`，当前源码以 `cargo tauri build --bundles app` 构建为 17,002,992 字节、0.1.1 的 App，strict codesign 通过并替换 `/Applications/Claude Session Manager.app`；旧 App 与旧 Git 配置均有完整备份。新安装版用真实仓库本地元数据和隔离合成会话完成真实 WKWebView 验证：顶部为 `zhumengkang/anything-analyze`，`origin` 保持 `Mouseww/anything-analyzer`，多个 GitHub 远程时不生成跨仓库提交链接，0 次外链点击。该轮只覆盖 Git 地址面板和安装包身份，未重跑安装版完整 Terminal、官方账号 CLI 或 Windows 套件；除用户授权的 remote URL 更新外，未执行 fetch、push、checkout 或提交操作，也未生成 DMG 或点击 GitHub 深链。详细证据见 `backup/csm-deep-audit-20261201/github-address-audit-20261202/install-20261202/README.md`。

2026-12-02 稍后又完成同一远程多值 fetch / push 地址修复：同一远程的多个 `url` / `pushurl` 逐条显示并标注用途；推送目标按全部 `pushurl` 计算，没有 `pushurl` 时按全部 `url` 计算；显式关联与唯一仓库后备都要求可读且一致，不再挑选单个地址猜测。当前源码 Rust 为 **199 通过 / 0 失败 / 13 项显式 ignored**，严格 Clippy 与 `cargo fmt --check` 通过；前端 Git、主流程、批次与审查回归全部通过。17,009,200 字节 App 已替换 `/Applications` 安装版，并用隔离合成仓库和七个真实本地仓库完成真实 WKWebView 的打开与刷新验证。随后同一源码的四项 opt-in 真实 Terminal / CLI 测试全部通过且 `cleanup=true`，其中官方 CLI 测试使用真实 `claude` 和 `codex`；这些测试直接调用当前源码，不是安装版 GUI 的 Terminal 点击验收，也不等于官方账号下完整 TUI 历史或正文恢复。Windows 套件因没有注册的 Parallels 虚拟机未执行。详细证据见 `backup/csm-deep-audit-20261201/multi-url-fix-20261202/`。

同一最终 Windows EXE 另完成 **5 次有独立时间戳的真实 GitHub 后端检查**：默认仓库 `v0.1.1` 同版本无横幅，公开 `cli/cli` `v2.106.0` 高版本显示横幅，忽略后后台不重复提示、手动可重看，切回默认仓库清除旧忽略。五张更新场景截图已逐张查看；没有调用 `open_update_release`，没有下载附件或打开系统浏览器。

当前产品源码随后重新构建同身份的 Windows 独立 EXE，并完成真实 WebView2 / Terminal / UIA / 隔离 daemon 全套测试，run ID 为 `CSM-WIN-1796135967190-8437e8`。4 次成功启动调用均稳定核实 1000 ms，覆盖 5 个交互 Provider 和三个并存原生窗口；8 路同 UUID 直接 IPC 并发只启动 1 个 Provider 和 1 个 owned 标签，3 种负向保护、两种 daemon 来源对照及 Codex 关闭后重开均通过。真实后端读回隔离更新哨兵与 `auto_check=false`，0 次显式更新/发布页 IPC，设置字节不变。六张截图已逐张查看，owned 标签和 Provider 均为 0，VM 临时根目录已删除。独立 postflight 的初始 WindowsTerminal PID 基线受 Parallels 短暂 `-Embedding` 进程影响，不能证明持久用户 Terminal 身份不变；该失败与限制已保留，没有按 PID/名称停止 WindowsTerminal。完整证据见 `backup/csm-deep-audit-20261201/windows-terminal-current-20261201/`。

上述 PID 证据缺口随后用新 run `CSM-WIN-1796140214193-c97f46` 补验：外层 PowerShell 以 console 的 `GA_ROOTOWNER` 精确识别 Parallels 执行通道窗口，并通过环境变量把 HWND 传给无 console 的 Node 子进程。完整套件启动前和 owned 清理后分别记录其他 Terminal 顶层 UIA HWND、PID、进程启动时间、可执行路径、离屏状态及排序后的标签 Runtime ID；两次均明确排除同一 runner HWND，外部窗口列表完全一致且均为 0，输出 `EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=0`。本轮其余全套结果、六张截图查看、独立证据复核和 owned=0 清理也均通过，最终 EXE 仍为 15,507,456 字节、0.1.1、PE machine `0xAA64`，新 VM 临时根目录已删除。该结果只证明本次捕获范围内没有非执行通道 Terminal UIA 窗口及其前后变化，不覆盖纯后台进程、其他终端程序或两次捕获之间短暂出现又消失的外部窗口。证据见 `backup/csm-deep-audit-20261201/windows-terminal-uia-baseline-20261201/`。

2026-12-02 又真实复现并修复 `.ps1` Provider 已运行却误报 `0/1`：当脚本持续运行在同一个 owned PowerShell 中而不派生 Node 子进程时，旧进程识别看不到它。修复严格核对本应用生成的编码 PowerShell 包装和其中的精确恢复 UUID，不做任意 Base64 子串匹配。最终 **15,521,792 字节**、0.1.1、ARM64 EXE 上，新 PS1 run `CSM-WIN-1796145917677-07216b` 得到 `opened=1`、1000 ms 稳定确认和 owned 清理 0；新完整 run `CSM-WIN-1796146172129-1e402e` 重跑完整 WebView2／Terminal／daemon 套件，6 个 owned 标签与 owned Provider 剩余均为 0，外部 UIA 基线不变。1 张 PS1 与 6 张完整套件截图均已逐张查看，独立复核通过。15,523,328 字节 `pre-clippy` 二进制的旧成功结果只作历史证据，不继承给最终 EXE。证据见 `backup/csm-deep-audit-20261201/windows-ps1-provider-20261202/`。

同日较早的多 GitHub 远程归属修复另对 7 个真实多远程项目完成 WKWebView 验证，3 张关键窗口截图已实际查看，七组 `.git` 元数据前后逐字节一致；该记录与本轮三个合成仓库场景属于不同测试输入，不能互相替代。

**仍需明确：**

- 合成 Provider 集成不等于官方账号完整 Claude/Codex TUI 历史和正文恢复。
- macOS 6.5 秒负向错误 toast 未完成视觉验收。
- macOS 桌面/iCloud 副本存在 strict-codesign detritus；`/Applications` 通过严格验证。
- macOS 恢复 IPC 仍为同步主线程路径。
- 批次记忆、批开预检和结果清单有历史真实 GUI 批开记录（隔离配置、合成会话与本地 CLI 夹具）；同 UUID 文件别名的预检互斥选择仍由 Rust 普通测试、fake launcher 与前端模拟 IPC 覆盖。本次真实 Windows 套件另验证 8 路直接 IPC 并发只启动 1 个 Provider 和 1 个 owned 标签，但未用真实 Claude/Codex CLI 或安装版重跑完整批开与原生标签结构验收。
- Windows x64、MSI、Explorer、自启动真实切换和原生标签聚焦未覆盖；合成 `.ps1` Provider 已在最终独立 Release 上验证，但不替代官方账号 CLI 完整 TUI 或安装版验收。
- Windows 已运行会话会阻止重复，但不能聚焦原标签。
- Git 面板只读本地已有仓库，不初始化仓库，不执行 fetch / checkout / commit / push，不读取文件正文或生成 diff 补丁；不调用 GitHub API，不显示 PR、Issue 或 Actions 状态。GitHub 按钮只打开经过校验的提交或仓库页面。
- 当前分支没有上游或推送配置且存在多个不同 GitHub 仓库时，应用只列出各远程，不推断历史推送目标。远程 URL 只标识仓库根，无法从本地元数据得出 `/tree/<branch>/<directory>` 形式的子目录页面；提交归属有歧义时不生成提交链接。
- 完整概览失败后的轻量摘要后备在原请求失败或超时后触发，并非立即并发显示；超时后的 blocking Git 任务不能被强制取消，四个真正卡死的任务可能占满许可并使后续请求得到 Busy。本轮未用真实超大仓库做压力测试，也未实际点击 GitHub 深链打开系统浏览器。
- Unix 合法首尾空格路径原样解析；Windows 普通路径中尾部空格或句点的别名会被拒绝，避免误开另一个仓库。当前 libgit2 不能只读打开 NT 扩展路径下真实存在的尾部空格仓库，Windows 不声称支持这种目录名。
- 第三轮 macOS 真实 GUI 初次因锁屏未执行，未绕过系统锁屏；同日解锁后已补做六场景并通过。该结果只覆盖本地构建和隔离合成数据，不覆盖 `/Applications` 中仍在运行的旧进程、Windows WebView2 或系统浏览器深链。
- GitHub 更新：已用真实公开仓库完成同版本只读检查；macOS 0.1.0 安装版已验证 `v0.1.1` 的升级横幅；当前 Windows 独立 EXE 已完成同版本、高版本横幅、忽略和手动重看验收，旧 Windows 安装版尚未更新或重验。`v0.1.1` Release 的三份安装附件已核对版本、架构、签名结构与下载可访问性。
- 当前没有 Developer ID / Apple 公证或 Authenticode 发布流程。
- 首轮 `source-only` 与 `windows-source-check` 已实际运行并通过；历史 HEAD 的 `./scripts/check-source-only.sh --tracked` 为 **78 个文件、0 个发布附件**。本轮最终在独立临时 Git 索引中纳入当前未提交改动，`--staged` 检查为 **89 个文件、0 个发布附件**，未向用户仓库写入树对象；该 89 不包含被 Git 忽略的主机生成 Schema。后续远端状态以 GitHub Actions 为准，CI 不代替真实 GUI/Terminal 验收。
- 不能据现有测试声称“已经没有 bug”。

当前测试数字、run ID、历史记录和证据边界见 **[docs/VALIDATION.md](docs/VALIDATION.md)**；产物身份以当次发布清单为准，运行测试见 **[smoke-tests/README.md](smoke-tests/README.md)**。

---

## 9. 开源发布与许可证

项目自身许可证仍待所有者选择并添加根目录 `LICENSE`。Tabler 的 MIT 许可证只覆盖 Tabler，原文位于 `src/vendor/tabler/LICENSE`，不能据此直接声明整个项目采用 MIT。只读 Git 新增的 git2、libgit2-sys、libgit2 与 libz-sys 声明见根目录 **[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)**；其中 libgit2 采用 GPL-2.0 链接例外，发布二进制前仍须由所有者完成整体许可证审查和声明打包。

发布前还应完成第三方声明、敏感内容排除、干净克隆构建、真实测试边界和许可证检查。详见 **[docs/RELEASE.md](docs/RELEASE.md)**。

本项目是独立本地工具，不代表 Anthropic、OpenAI、Apple 或 Microsoft 的官方产品。
