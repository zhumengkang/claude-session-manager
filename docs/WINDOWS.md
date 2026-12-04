# Windows 实现与验收边界

[文档中心](README.md) · [Windows 编译](BUILD.md#windows-构建) · [安装与授权](INSTALL.md#3-windows-11-arm64-安装与首次启动) · [使用指南](USAGE.md) · [验证记录](VALIDATION.md)

> 当前已有 Windows 11 ARM64 的真实 Release、NSIS、WebView2 与原生 Terminal 隔离验收，但这不等于所有 Windows 架构、真实账号或最新更新功能均已完成验证。实现针对原生 Windows，不把 WSL 文件系统和进程混作原生 Windows 会话。

## 1. 当前实现范围

| 模块 | 实现 | 已有验证与缺口 |
| --- | --- | --- |
| 会话列表与详情 | 共享 JSONL、收藏、搜索、目录分组和固定快照分页 | 真实 WebView2 + 合成数据通过；完整官方 TUI 恢复未完全验收 |
| Codex SQLite | `rusqlite` bundled，只读 `state_5.sqlite` | 内嵌 SQLite 与合成数据库通过，不需要外置 sqlite3 |
| CLI 查找 | 显式绝对路径、PATH/PATHEXT、当前用户安装目录 | 特殊目录 `.cmd` 和不在 PATH 的用户安装目录已实测 |
| 单会话恢复 | 一个新 Terminal 标签，精确 argv 与稳定进程确认 | 停止态单开和同 UUID 并发保护已测；原生聚焦未实现 |
| 批量恢复 | 每次 `wt.exe -w new`，多个 `new-tab` | 真实 UIA 已核实一个窗口多个顶部标签 |
| 工作目录 | PowerShell `Set-Location -LiteralPath` + EncodedCommand | 中文、空格、单引号、`&`、分号路径已测 |
| 已运行会话 | Claude 记录/PID、精确 argv；Codex 另有 Restart Manager | daemon 与 VS Code 来源对照已测，未知来源仍保守拦截 |
| 文件管理器 | `explorer.exe /select,<canonical-path>` | 尚未实机验收 |
| 登录自启动 | 当前用户 HKCU Run | 尚未实机切换验收，只启动管理器 |
| 安装包 | 当前用户 NSIS | ARM64 更新、卸载、干净重装和安装路径 GUI 已有记录 |
| GitHub 更新 | 共享 Rust 更新模块 + 前端面板 | 当前源码 Windows Release 构建及真实公开网络验收通过：同版本、高版本横幅、忽略/手动重看共 5 次检查；未下载附件或打开浏览器 |
| 只读 Git 面板 | 共享 git2 + vendored libgit2；本机仓库只读 | 当前源码 Windows Release 为 174 项通过（全量日志中 Git 59 项），严格 Clippy、独立 EXE 静态链接及真实 WebView2 三交叉场景通过；见 [VALIDATION.md](VALIDATION.md) |

已有安装版结果属于先前构建，不能自动继承给当前源码或之后的新二进制。

## 2. 环境与运行时

需要：

1. stable Rust MSVC（仅源码构建需要）。
2. Visual Studio C++ 工作负载与 Windows SDK（仅源码构建需要）。
3. CMake 在 `PATH` 中（仅源码构建需要，用于 `libgit2-sys` vendored 构建）。
4. WebView2 Runtime。
5. Windows Terminal，`wt.exe` 应用执行别名可用。
6. Windows PowerShell `powershell.exe`，当前不是自动改用 `pwsh`。
7. 原生 Windows Claude Code / Codex CLI，按官方流程安装和登录。
8. CLI 需要时自动发现 Node；可用 `CSM_NODE_CLI` 指定绝对路径。

人工诊断：

```powershell
where.exe claude
where.exe codex
where.exe wt
where.exe powershell
claude --version
codex --version
```

### 首次安装与启动排查

完整操作见 [INSTALL.md](INSTALL.md#3-windows-11-arm64-安装与首次启动)，常见症状按下表区分：

| 症状 | 检查与处理 |
| --- | --- |
| 双击后没有窗口或 WebView 内容空白 | 从 Microsoft 官方页面安装匹配架构的 WebView2 Evergreen Runtime，完全退出并重开管理器 |
| 提示找不到 `wt.exe` | 安装 Windows Terminal，并在“设置 → 应用 → 高级应用设置 → 应用执行别名”中启用 `wt.exe` |
| SmartScreen 显示未知发布者 | 当前没有 Authenticode 签名；确认来源和文件名后，由用户决定是否进行“更多信息 → 仍要运行”的单次确认 |
| 安装位置或会话目录属于其他用户 | 以安装旧版和登录 CLI 的同一用户运行，不使用管理员身份跨用户读取 |
| Provider 列表为空 | 确认原生 Windows CLI 已登录，并检查 `%USERPROFILE%\.claude`、`%USERPROFILE%\.codex` 及自定义目录 |
| `.ps1` 启动策略问题 | 不执行全局 `Set-ExecutionPolicy Unrestricted`；当前实现只使用本次进程的 `Process` 作用域，合成 `.ps1` Provider 的独立 Release 恢复已实测 |

不要通过关闭 SmartScreen、Defender、防火墙或添加排除项处理安装问题。WebView2 与 Windows Terminal 的官方安装入口集中在 [INSTALL.md](INSTALL.md#31-检查运行组件)。

应用内部不解析 `where.exe` 文本，而是直接遍历 PATH/PATHEXT 和用户安装目录，避免控制台代码页破坏 Unicode 路径。PATH 之外还会检查常见 Node、npm、Volta、Bun、Cargo、asdf、mise、pnpm、WinGet Links 等当前用户位置。

支持 `.exe`、`.cmd`、`.bat`、`.ps1` 等可执行形态。`.ps1` 只在本次恢复 PowerShell 进程内使用 `Process` 作用域执行策略；最终独立 Release 已验证无 Node 子进程的合成 `.ps1` Provider，官方账号 CLI 完整 TUI 与安装版新二进制仍未覆盖。shell 函数或别名不等于应用可定位的可执行文件。

## 3. 数据、缓存、更新与日志

```text
Claude 配置：%USERPROFILE%\.claude\
Codex 配置：%USERPROFILE%\.codex\
收藏：%CLAUDE_CONFIG_DIR%\favorites.json（未设置时使用默认 Claude 目录）
缓存：%LOCALAPPDATA%\com.claude.sessionmanager\session-metadata-v1.json
更新设置：%APPDATA%\com.claude.sessionmanager\update-settings.json
日志：%LOCALAPPDATA%\Claude Session Manager\Logs\launch.log
```

仍支持 `CLAUDE_CONFIG_DIR`、`CODEX_HOME`、`CSM_CLAUDE_CLI`、`CSM_CODEX_CLI`、`CSM_NODE_CLI`、`CSM_CACHE_DIR`、`CSM_DEBUG_LOG` 和 `CSM_UPDATE_CONFIG_DIR`。路径按实际用户环境解析，不写死某个验收机器用户名。更新设置的覆盖值是独立目录，应用在其中读写 `update-settings.json`；Windows `dirs` 通过 Known Folder 获取 Roaming 路径，隔离测试不能只修改 `APPDATA`。

更新面板只保存公开仓库和检查偏好，不需要 GitHub Token。当前独立 Windows Release 已完成真实公开网络检查，覆盖同版本、高版本横幅和忽略/重看；该结果仍不能推导为 Windows 安装版已更新或通过完整安装验收。

## 4. Windows Terminal 单窗多标签

逻辑结构：

```text
wt.exe -w new
  new-tab --title <title-A>
          --suppressApplicationTitle --inheritEnvironment
          powershell.exe -NoLogo -NoExit -EncodedCommand <command-A>
  ;
  new-tab --title <title-B>
          --suppressApplicationTitle --inheritEnvironment
          powershell.exe -NoLogo -NoExit -EncodedCommand <command-B>
```

真实代码通过 `std::process::Command` 逐项传 argv，分号也是独立参数，不用 `cmd /c` 拼接整段命令。`-w new` 是刻意选择，不复用 `0`、`last`、固定窗口名或用户已有数字 ID。

工作目录不交给 `wt new-tab --startingDirectory`，因为含分号目录会影响 Windows Terminal 子命令解析。改为在编码后的 PowerShell 中：

```powershell
$env:CLAUDE_CODE_CHILD_SESSION = $null
$env:CLAUDECODE = $null
Set-Location -LiteralPath '<validated-cwd>' -ErrorAction Stop
& '<resolved-cli>' '<provider-flags...>' '<session-id>'
```

单引号按 PowerShell 规则转为 `''`，完整脚本编码为 UTF-16LE Base64。标签标题移除控制字符，ASCII `;` 替换为全角 `；`，避免子命令分隔冲突。

Provider 参数保持：

```text
Claude: --dangerously-skip-permissions -r <session-id>
Codex:  --dangerously-bypass-approvals-and-sandbox resume <session-id>
```

应用不传字体、字号、配色或布局覆盖参数，沿用 Windows Terminal 默认 profile。两个启动 IPC 使用后台阻塞任务，避免稳定核实期间冻结 WebView2；macOS 的同步主线程实现不能套用到 Windows。

Microsoft 命令行参考：<https://learn.microsoft.com/en-us/windows/terminal/command-line-arguments>。

## 5. 已运行会话与 Codex daemon

判断顺序：

1. Claude 读取会话运行记录中的 Session ID / PID，并核实进程属于 Claude。
2. 扫描 sysinfo 进程 argv，要求 Provider 标记、独立且精确的 Session ID 参数和完整恢复 flags。
3. Codex argv 不含可识别 Session ID 时，用 Restart Manager 只读查询 rollout 文件占用，再核实 PID 属于 Codex。

Restart Manager 只调用 `RmStartSession`、`RmRegisterResources`、`RmGetList`、`RmEndSession`，不调用 `RmShutdown`、`RmRestart`，也不按进程名终止。

CLI 来源 rollout 被精确 `app-server-daemon` 路径组件持有时，该后台句柄不单独阻止重开；真正的交互恢复进程仍优先阻止重复。`source=vscode`、未知来源、普通 Codex exe 或路径不可得的持有者仍保守拦截。

启动前记录已有 `(PID, start_time)`，启动后只把新身份计入结果。完整集合连续匹配 1000 ms 才算成功。进程核实不等于窗口结构证明，窗口/标签由独立只读 UIA 验收。

## 6. 失败与重复操作行为

- 失效的非空 cwd 在创建终端前报错。
- Provider 立即退出或 Trust 未启动不能误报 opened。
- 相同 Provider/session 已运行时，Windows 返回不能聚焦原标签并阻止重复，不静默再开一份。
- 不相交批次继续调用 `wt -w new`，不限制 Provider 窗口总数。
- 部分会话已运行时，只为剩余停止会话创建新批次。
- 生产路径不关闭窗口、不自动清理失败对象、不终止既有 CLI。

## 7. 自启动、安装与卸载

自启动位置：

```text
HKCU\Software\Microsoft\Windows\CurrentVersion\Run
值名：ClaudeSessionManager
```

只读检查：

```powershell
reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v ClaudeSessionManager
```

登录只启动管理器，不自动批量恢复收藏。自启动真实系统切换仍未验收。

NSIS 为 `installMode = currentUser`，默认安装到 `%LOCALAPPDATA%\Claude Session Manager\csm-app.exe`。独立 Release、NSIS 内层载荷与最终安装文件应按实际路径、版本、架构和签名状态分别核对，不要只根据文件名或图标判断。

当前没有 Authenticode 发布者签名。不要通过关闭 SmartScreen 解决来源不明问题。安装、更新、卸载与数据保留见 [DEPLOYMENT.md](DEPLOYMENT.md)。

## 8. 真实测试的 owned 规则

Windows 隔离 GUI 测试必须：

- 使用全新的随机 run ID 与合成 Provider，不连接模型服务、不发送提示。
- 不读取真实会话正文，不修改真实 Trust、认证或权限。
- 只读 UIA 核对完整唯一标题、ControlType、Runtime ID、进程和 HWND。
- 只 Invoke 已确认所有权标签自己的唯一关闭子按钮。
- 不调用父窗口 `WindowPattern.Close`，不关闭混合归属窗口。
- 不按进程名结束 Claude/Codex，不停止真实 Codex daemon 或 WindowsTerminal。
- 测试结束后确认 owned 标签、Provider、测试 App 与临时 root 按证据清理。
- 不把前后窗口差集当作所有权，不用全屏截图暴露真实窗口。

运行入口见 [../smoke-tests/windows/README.md](../smoke-tests/windows/README.md)。

## 9. 当前源码真实 Terminal/daemon 验收（2026-12-01）

当前产品源码已重新构建独立 Windows Release，并完成真实 WebView2、Windows Terminal、UIA 和隔离 daemon 全套测试。EXE 为 **15,507,456 字节**、0.1.1、ARM64，run ID 为 `CSM-WIN-1796135967190-8437e8`。

- 4 次成功启动调用均稳定核实 1000 ms，覆盖 5 个交互 Provider 和三个并存原生窗口；Claude 双标签、同 UUID 并发单标签、Codex 单标签及 Codex 重开分别保留 UIA/PNG 证据。
- 8 路同 UUID、不同文件身份并发只启动 1 个 Provider 和 1 个 owned 标签；失效 cwd、立即退出、Trust 未启动均未误报成功。
- CLI 来源 daemon 允许关闭后重开，VS Code 来源保持保守拦截；重开 Provider PID 更新。
- 测试显式使用 `CSM_UPDATE_CONFIG_DIR`，真实后端读回 `auto_check=false` 哨兵，0 次显式更新/发布页 IPC，设置字节不变。
- 六张截图已逐张查看；owned 标签与 Provider 最终均为 0，VM 临时根目录已删除。

独立 postflight 另暴露一个证据边界：Parallels 命令通道可产生短暂的 `WindowsTerminal.exe -Embedding` 进程，最初记录的 PID 不能证明持久用户 Terminal 身份不变。没有按 PID/名称停止 WindowsTerminal，也没有调用父窗口 Close；初始 postflight 失败未改写为通过。

完整结果和失败过程见交付目录 `backup/csm-deep-audit-20261201/windows-terminal-current-20261201/`。该结果仍属于独立 EXE 与合成 Provider，不覆盖安装版、官方 CLI 完整 TUI 或真实账号。

### 持久 Terminal UIA 基线补验（2026-12-01）

新一轮完整套件 run ID 为 `CSM-WIN-1796140214193-c97f46`。不再以 Parallels 可能短暂创建的 Terminal PID 为基线：外层 PowerShell 从 `GetConsoleWindow()` 取得 console，再用 `GetAncestor(..., GA_ROOTOWNER)` 得到当前执行通道的 Terminal 顶层 HWND；该值经 `CSM_TEST_EXCLUDE_TERMINAL_HWND` 传给没有继承 console 的 Node 子进程。`terminal-baseline.ps1` 在 App 启动前与全部 owned 清理后，对其余 Terminal 窗口记录 HWND、PID、启动时间、可执行路径、离屏状态、标签数量及排序后的 Runtime ID，不读取或输出既有标签标题。

本轮两次基线均确认 `exclusion_source=environment`、`excluded_terminal_window=true`，排除的 HWND 与 `runner-harness.json` 一致；`external_windows` 前后完全一致且均为空，得到 `EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=0`。完整 GUI/Terminal/daemon 套件、六张截图查看、独立证据复核和 owned 清理均再次通过；最终 EXE 为 15,507,456 字节、0.1.1、PE machine `0xAA64`，新 VM 临时根目录已删除。

这里的 0 表示两次捕获时均不存在非执行通道的 Terminal 顶层 UIA 窗口，因而本次没有可遗留的外部 UIA 窗口或标签身份变化；它不证明纯后台进程、其他终端程序或捕获间隔内短暂外部窗口的情况，也不把上一轮失败改写为通过。证据位于 `backup/csm-deep-audit-20261201/windows-terminal-uia-baseline-20261201/`。

### 真实 `.ps1` Provider 修复与最终复验（2026-12-02）

旧实现遗漏了一类真实进程形态：`.ps1` 可以持续运行在 owned `powershell.exe -EncodedCommand` 内而不派生 Node 子进程。修复前 run `CSM-WIN-1796143127604-5840e9` 已证明 Provider、精确 argv/cwd/config、Process `Bypass` 和 owned Terminal 标签都存在，应用却误报 `0/1`。当前实现严格解析本应用生成的完整 PowerShell 包装，核对 Provider、`.ps1` 路径与精确恢复参数；不会把任意编码命令中的 UUID 子串当作身份，也不会让 recorded PID 的无明文 UUID 后备接受另一个编码会话。

Windows Clippy 修正后的最终 EXE 为 **15,521,792 字节**、0.1.1、ARM64。新 PS1 run `CSM-WIN-1796145917677-07216b` 得到 `opened=1`、无 Node 子进程、稳定核实 1000 ms、owned 标签剩余 0 和外部 UIA 基线不变；新完整 run `CSM-WIN-1796146172129-1e402e` 重跑完整 WebView2／Terminal／daemon 套件，6 个 owned 标签与 owned Provider 剩余均为 0，更新设置不变且外部 UIA 基线一致。最终 Windows Release 为 **174 通过 / 0 失败 / 8 ignored**，严格 Clippy 通过；PS1 与完整套件共七张截图均已逐张查看并独立复核。15,523,328 字节二进制的旧结果保存在 `after-pre-clippy/` 与 `full-after-pre-clippy/`，不冒充最终二进制覆盖。

证据位于 `backup/csm-deep-audit-20261201/windows-ps1-provider-20261202/`。主机复核后，受限清理删除 VM 测试根及路径映射错误产生的 17 文件副本，最终 postflight 为两个目标均不存在、owned 标签 0；未停止或回滚 VM。该结果使用合成 `.ps1` Provider，不覆盖官方账号完整 TUI、安装版新二进制或其他未实测平台。

## 10. 扩大支持声明前的门槛

1. 对加入更新功能的新 Windows 构建重新运行普通测试、NSIS 与真实 WebView2/Terminal 验收。
2. 用真实公开 GitHub 仓库分别验证同版本和更高版本，只读检查，不必下载或安装。
3. 用明确选择的真实会话验证官方 CLI 完整历史和正文恢复，不复制 macOS 认证秘密。
4. 分别验证 Explorer、自启动和运行中标签聚焦；未实现的功能不能写成已支持。
5. 在 Windows x64 和其他受支持版本上重复构建与原生结构测试；MSI 单独验收。
6. 实际运行 Windows 源码 CI，保存 Actions URL 与测试日志；CI 文件存在不是绿色证据。源码 CI 不构建或上传安装附件，Release 附件由所有者以后单独发布。
