# Windows 原生隔离集成测试

[测试总入口](../README.md) · [Windows 实现](../../docs/WINDOWS.md) · [验证记录](../../docs/VALIDATION.md) · [源码编译](../../docs/BUILD.md)

这些脚本验证 **Windows 中实际构建的 Tauri 应用、真实 WebView2、真实 Windows Terminal 和原生 UI Automation**。它们使用合成 Provider，不是生产 Claude/Codex 账号或完整会话恢复的替代验收。

## 1. 前置条件

- Windows 10/11、Windows Terminal、WebView2 Runtime。
- Windows PowerShell 5.1 或兼容版本。
- Node.js 22.5+（夹具使用内置 `node:sqlite`）。
- 已构建的 `src-tauri/target/release/csm-app.exe`。
- 当前登录且未锁屏的 Windows 桌面会话。
- 明确授权本次测试创建和清理自己的 Terminal 标签。

不要在锁屏、无人交互会话或无法证明测试对象所有权时运行。

## 2. 运行

选择一个**尚不存在**的全新夹具目录。生成器会创建随机 UUID、唯一标签标题和合成数据，不读取用户真实的 `~/.claude` 或 `~/.codex`。

```powershell
node smoke-tests/windows/setup-fixtures.mjs C:\csm-fixture-new
node smoke-tests/windows/windows-gui-smoke.mjs `
  C:\csm-fixture-new\fixture.json `
  "$PWD\src-tauri\target\release\csm-app.exe"
```

可用 `CSM_WINDOWS_CDP_PORT` 修改测试专用的本地 WebView2 CDP 端口，默认 `19337`。CDP 参数只传给本次启动的测试应用进程，不修改浏览器或 WebView2 全局设置。

加入 GitHub 更新功能后的新 Windows 构建仍需重新执行此套件；旧 Release 的通过记录不能自动继承。

生成器同时创建隔离 `update-config/update-settings.json`，写入 `auto_check=false` 和 `example-owner/terminal-isolation-sentinel`。驱动显式向测试 App 传入 `CSM_UPDATE_CONFIG_DIR`，通过真实 `get_update_settings` IPC 核对哨兵，结束时要求 0 次显式 `check_for_updates` / `open_update_release` 调用且隔离文件字节不变。不要再以修改 `APPDATA` 代替该入口。

`terminal-baseline.ps1` 在 App 启动前与全部 owned 清理后捕获非执行通道 Terminal 的顶层 UIA HWND、进程身份、离屏状态及标签 Runtime ID，不读取既有标签标题。普通交互运行可从当前 console 的 `GA_ROOTOWNER` 识别本执行通道；Parallels 中 Node 子进程没有 console 时，由外层 PowerShell 计算同一 owner HWND，并通过 `CSM_TEST_EXCLUDE_TERMINAL_HWND` 传入。若环境值与可读取的实际 console owner 冲突，基线脚本直接失败。成功标记只有在外部窗口与标签身份前后一致后才会输出。

## 3. 验证范围

### 列表、详情与导出

- Claude/Codex 隔离列表、Codex SQLite、收藏、固定快照和反向分页。
- 首页后真实追加一条记录，加载更早仍得到 205 条唯一消息，不混入追加内容。
- Windows 反斜杠、普通、verbatim 与 UNC 路径显示和缓存键一致。
- 2 条短会话、1005 条长会话和两个并发导出通过真实 WebView2 调用统一后端。
- 导出核对数量、时间顺序、无重复、不同最终路径和不覆盖；`cleanup_warning` 必须为空。
- 只删除返回路径中同时匹配本次 run ID、会话 ID 和固定导出目录名的文件。

### 启动、负向保护与身份

- 非空失效 cwd 在创建终端前报错，不回退 home。
- Provider 立即退出、Trust 未确认且 Provider 未启动，都返回 `0/1` 和“未执行自动清理”。
- 完整启动集合连续稳定匹配 1000 ms；任何不完整观察重新计时。
- Claude/Codex 精确恢复 argv、中文/空格/单引号/`&`/分号 cwd 和环境继承。
- 工作目录由编码 PowerShell 内的 `Set-Location -LiteralPath` 设置，不作为 `wt --startingDirectory` 传递。
- 收藏按当前 Provider 隔离；Claude 运行不阻塞首次 Codex 批次。
- 不相交批次形成新窗口；重复 Provider/session 不重复启动。
- 8 路同 UUID、不同 backing path 并发只能产生 1 个交互 Provider 和 1 个 owned 标签。

### Codex daemon 与重开

- 两个隔离 `app-server-daemon` 分别持有 `source=cli` 与 `source=vscode` rollout。
- 修复后 CLI daemon 场景可重开，VS Code 对照仍保守阻止；精确恢复进程检查不得削弱。
- 关闭带随机 run ID 的 owned Codex 批量标签后等待交互 Provider 退出。
- daemon 仍持有 rollout 时重开，必须得到新交互 Provider PID 和一个 owned 原生标签。
- 无效 cwd 负向检查在对应 Provider 尚未运行时执行，避免运行中保护先行返回。

### 原生结构、网络与证据

- UIA 核实 Claude 多标签和 Codex 标签位于预期的新 HWND。
- 初始 Claude 双标签、并发单标签、初始 Codex 单标签和 Codex 重开单标签分别保存独立 JSON/PNG，不允许后阶段覆盖。
- WebView2 的 `ipc.localhost` 与 `tauri.localhost` 是精确内部豁免；其他 HTTP(S) 请求仍计为外部。
- 请求清单在完整 GUI 流程末尾再次保存和断言。
- JavaScript 异常、意外外部请求和模型提示都必须为 0。

## 4. 所有权与清理

- 不使用窗口前后差集，不按进程名批量结束，不操作已有 Terminal 标签。
- 每次清理前重新枚举随机 run ID 标签，核实父窗口进程为 `WindowsTerminal`。
- 目标标签必须只有一个可 Invoke 的关闭子按钮。
- **只 Invoke 标签自己的关闭子按钮，不调用父窗口 `WindowPattern.Close`。**
- 混合归属窗口本身不关闭，其中其他标签保持不动。
- 清理后本次 run ID 标签必须为 0；另只读核对记录的纯测试 HWND 已消失。
- 无法证明所有权时保留对象并报告，不扩大清理范围。
- Provider 清理同时匹配日志 PID、Node 可执行文件、唯一夹具脚本路径和会话 UUID。
- daemon 还必须匹配本次唯一 daemon exe 与 `app-server` 角色。
- 区分标签关闭导致的自然退出和测试主动停止，不能混报。
- 测试 App 由驱动直接创建，只结束这个直接子进程。
- 不停止真实 Codex daemon、WindowsTerminal、当前对话或其他用户进程。
- 失败后也只尝试上述受限清理；不得改成全局关闭。

## 5. 输出

夹具目录包含：

```text
providers.jsonl
launch.log
first-batch-result.json
sequential-codex-batch-result.json
codex-daemon-guard-result.json
concurrent-alias-open-result.json
invalid-cwd-result.json
codex-reopen-result.json
network-requests.json
update-settings-probe.json
update-isolation-result.json
update-settings-final.json
terminal-external-baseline-before.json
terminal-external-baseline-after.json
terminal-external-baseline-result.json
export-result.json
gui-smoke-result.json
windows-app.png
windows-codex-detail.png
```

原生证据分别保存：

```text
native-validation-claude-batch.json / terminal-tabs-claude-batch.png
native-validation-claude-concurrent-alias.json / terminal-tabs-claude-concurrent-alias.png
native-validation-codex-batch.json / terminal-tabs-codex-batch.png
native-validation-codex-reopen.json / terminal-tabs-codex-reopen.png
```

所有正文和截图都应是合成夹具内容。不要对混合归属窗口或含真实凭据、真实会话的屏幕截图。

## 6. 成功判据

除具体场景断言外，至少要求：

```text
WINDOWS_GUI_SMOKE_OK
OWNED_TERMINAL_TABS_REMAINING=0
OWNED_PROVIDER_PROCESSES_REMAINING=0
EXTERNAL_TERMINAL_UIA_BASELINE_OK
```

并独立确认：

- 成功启动均记录 `stable_ms=1000`。
- 负向路径没有 opened 假成功。
- 并发别名只有一个 Provider 与一个 owned 标签。
- Codex 关闭重开得到新交互 PID。
- 导出与缓存工作区按证据清理。
- 对声明纳入基线的已有对象，必须按明确身份字段前后一致；PID 探针失败不能改写为通过。
- 所有截图逐张查看，且没有被后续阶段覆盖。

## 7. 历史实机结果的范围

先前 Windows 11 ARM64 构建已记录：

- 普通 Rust、Clippy、Release/NSIS 和真实大文件测试通过。
- NSIS 更新、卸载、干净重装和最终安装路径完整 GUI 通过。
- 真实 WebView2 的分页、导出、收藏、SQLite/缓存和合成会话详情通过。
- 原生单窗多标签、不相交多窗口、跨 Provider 独立批次、daemon 对照与 Codex 重开通过。
- 同 UUID 并发保护、三种负向保护和严格 owned 清理通过。
- 合成截图逐张查看，0 JavaScript 异常、0 意外外部 HTTP 请求、0 模型提示。

这些记录属于旧构建。具体 run ID 与证据范围见 [../../docs/VALIDATION.md](../../docs/VALIDATION.md)，产物版本、架构与安装状态以当次交付记录为准。

### 当前源码 Git-only 补验（2026-12-01）

这次补验没有启动上述完整 Terminal/daemon 套件，而是使用独立 Release EXE、三个合成仓库、三条合成 Claude 会话和测试专用 CDP 端口，只驱动真实 Windows WebView2 的 Git 面板：

- Release 全量 Rust 为 **168 通过 / 0 失败 / 8 ignored**，全量日志中的 Git Rust 为 **59 项通过**；`cargo clippy --release --all-targets -- -D warnings` 通过。
- 独立 EXE 为 **15,506,944 字节**、0.1.1、PE machine `0xAA64`，`dumpbin /dependents` 没有 libgit2 动态库依赖。
- `unique-unreadable`、`unique-explicit-nongithub`、`explicit-github-ambiguous` 三场景均通过，结束标记为 `WINDOWS_GIT_WEBVIEW2_ALL_OK`。
- 三张 WebView2 页面截图已逐张查看；120 条 `.git` 元数据记录前后一致，0 JavaScript 异常、WebView 页面 0 意外外部 HTTP 资源请求、0 次 `open_external_url` 调用。该 Git 驱动未审计 Rust 后端更新请求。
- 当时用 `APPDATA` 隔离更新设置的假设后经实测不成立：Windows `dirs` 使用 Known Folder；该轮不能证明更新设置已隔离，需使用后续的 `CSM_UPDATE_CONFIG_DIR` 覆盖入口。
- 首次驱动因额外重定向 `LOCALAPPDATA` / `USERPROFILE` / `HOME` 而没有 CDP 监听，已失败退出并保留证据；改用与既有套件一致的环境后才完成上述通过结果，首次尝试不计为通过。
- VM 未安装 rustfmt 组件，Windows 格式检查未执行；macOS 的格式检查已通过。本次没有安装组件，没有生成 NSIS，也没有创建 Terminal 或 daemon。
- 证据在交付目录 `backup/csm-deep-audit-20261201/windows-current-source-20261201/`；VM 临时源码、测试 EXE、夹具和共享传输目录已清理。

### 更新设置隔离与真实更新网络补验（2026-12-01）

后续实测发现 Windows `dirs` 通过 `SHGetKnownFolderPath` 获取 Roaming 目录，不跟随子进程 `APPDATA`。为避免读写真实更新设置，产品新增显式 `CSM_UPDATE_CONFIG_DIR` 覆盖入口，未设置时保持原路径行为；路径单元测试已加入。

- 最新 macOS debug / release 均为 **188 通过 / 0 失败 / 13 ignored**；最新 Windows Release 为 **169 通过 / 0 失败 / 8 ignored**，更新模块定向 **9/9 通过**，两边严格 Clippy 通过，macOS 格式检查通过。
- 最终独立 EXE 为 **15,507,456 字节**、0.1.1、ARM64，依赖清单无 libgit2 动态库。Windows rustfmt 组件仍未安装，因此该平台格式检查未执行。
- 真实更新网络流程共 5 次独立后端检查：默认仓库 `v0.1.1` 同版本、`cli/cli` `v2.106.0` 高版本、忽略后的后台检查、手动重看、切回默认仓库。结束标记为 `WINDOWS_UPDATE_REAL_NETWORK_ALL_OK`；0 次发布页打开调用，未下载附件。
- 五张更新截图已逐张查看。WebView 页面资源请求与 Rust 后端更新请求分别记录，不再把前者写成整个应用无网络。
- 同一最终 EXE 重跑三项 Git 交叉场景，通过 `example-owner/isolation-sentinel` 和 `auto_check=false` 证明读取的是隔离更新设置；0 次更新检查，120 条 `.git` 元数据不变。三张新截图已逐张查看。
- 最终更新测试 PID 6840、Git 测试 PID 2044 及各自 WebView2 子进程均已退出。VM 与主机临时传输目录已清理。
- 证据在交付目录 `backup/csm-deep-audit-20261201/windows-update-real-network-20261201/`。本次仍未运行完整 Terminal/daemon 套件，未生成安装器或更新安装版。

### 当前源码真实 Terminal/daemon 隔离套件（2026-12-01）

随后使用同一产品源码重新构建 Windows Release，并实际执行本页完整套件。独立 EXE 为 **15,507,456 字节**、0.1.1、ARM64，run ID 为 `CSM-WIN-1796135967190-8437e8`。

- 真实 WebView2 的列表、详情、固定快照分页、收藏、SQLite、并发/长短导出均通过。
- 4 次成功启动调用均记录 `stable_ms=1000`，共核实 5 个交互 Provider；三个并存原生窗口分别包含 Claude 双标签、并发单标签和 Codex 单标签，Codex 关闭后重开另有独立 HWND 证据。
- 8 路同 UUID、不同 backing path 的直接 IPC 并发只产生 1 个 Provider 和 1 个 owned 标签；失效 cwd、立即退出和 Trust 未启动 3 种保护均未误报 opened。
- CLI 来源隔离 daemon 不阻止 Codex 重开，VS Code 来源对照仍保守阻止；重开得到新交互 PID。
- 更新哨兵由真实后端读回，`auto_check=false`；0 次显式更新检查/发布页 IPC，隔离设置字节不变。0 JavaScript 异常、0 意外 WebView 外部资源请求、0 模型提示。
- 两张 WebView 截图和四张原生 Terminal 截图均已逐张查看。最终关闭 6 个 owned 标签，2 个隔离 daemon 按精确身份停止，交互 Provider 已随标签关闭自然退出；owned 标签与 Provider 均为 0。

```text
WINDOWS_GUI_SMOKE_OK run=CSM-WIN-1796135967190-8437e8 nativeWindow=3 nativeTabs=4 providers=5 sequence=claude_then_codex negativeLaunchGuards=3 codexReopen=1 daemonSourceGuards=2 concurrentAliasRequests=8 concurrentAliasOpened=1 updateNetworkCalls=0 updateSettingsUnchanged=1
OWNED_TERMINAL_TABS_REMAINING=0
OWNED_PROVIDER_PROCESSES_REMAINING=0
```

独立 postflight 的 owned 检查同样为 0，但最初记录的 WindowsTerminal PID 4732 未保持不变。后续只读探针显示 Parallels 命令通道会出现随命令生命周期变化的短暂 `WindowsTerminal.exe -Embedding` PID，因此该初始 PID 不能作为持久用户 Terminal 基线；不能声称已经证明既有 Terminal 进程身份不变。没有按 PID 或进程名停止 WindowsTerminal，也没有调用父窗口 Close。初始 postflight 失败和该边界均保留在证据中。

主机证据复核通过后，VM `C:\CSM-Windows-Terminal-20261201` 已删除；未停止或回滚 VM，未生成安装器或更新安装版。证据在 `backup/csm-deep-audit-20261201/windows-terminal-current-20261201/`。

### 持久 Terminal UIA 基线补验（2026-12-01）

新 run `CSM-WIN-1796140214193-c97f46` 重新构建并执行同一完整套件。外层 runner 记录 console owner HWND 1704622，基线脚本两次均通过环境精确排除该执行通道窗口；前后 `external_windows` 完全一致且均为 0，排除 HWND 与 `runner-harness.json` 对账一致。其余 GUI/Terminal/daemon 断言、六张截图查看和独立复核也全部通过：

```text
OWNED_TERMINAL_TABS_CLOSED=6
OWNED_TERMINAL_TABS_REMAINING=0
OWNED_PROVIDER_PROCESSES_REMAINING=0
EXTERNAL_TERMINAL_UIA_BASELINE_OK windows=0
WINDOWS_GUI_SMOKE_OK run=CSM-WIN-1796140214193-c97f46 nativeWindow=3 nativeTabs=4 providers=5 sequence=claude_then_codex negativeLaunchGuards=3 codexReopen=1 daemonSourceGuards=2 concurrentAliasRequests=8 concurrentAliasOpened=1 updateNetworkCalls=0 updateSettingsUnchanged=1 externalTerminalBaseline=1
```

最终 EXE 为 15,507,456 字节、0.1.1、PE machine `0xAA64`。主机证据复核通过后，VM `C:\CSM-Windows-Terminal-UIA-20261201` 已删除；未停止或回滚 VM。这里的空外部列表不覆盖纯后台进程、其他终端程序或两次捕获之间短暂出现又消失的外部窗口，也不把上一轮 PID 基线失败改写为通过。证据在 `backup/csm-deep-audit-20261201/windows-terminal-uia-baseline-20261201/`。

### 真实 `.ps1` Provider 回归（2026-12-02）

`windows-ps1-smoke.mjs` 使用独立合成会话和路径含空格、`&`、单引号的真实 `claude.ps1`。脚本持续运行在当前 PowerShell 中，不派生 Node 子进程；驱动核对精确恢复 argv、cwd、隔离配置、Process `Bypass`、一个 owned Terminal 窗口/标签、1000 ms 稳定确认和受限清理。当前源码使用 `expect-open`；`expect-unconfirmed` 只用于保留修复前误报 `0/1` 的回归，不是当前成功判据。

```powershell
node smoke-tests/windows/setup-fixtures.mjs C:\csm-ps1-fixture-new
node smoke-tests/windows/windows-ps1-smoke.mjs `
  C:\csm-ps1-fixture-new\fixture.json `
  "$PWD\src-tauri\target\release\csm-app.exe" `
  expect-open
```

最终 15,521,792 字节 ARM64 EXE 的 PS1 run 为 `CSM-WIN-1796145917677-07216b`，得到 `opened=1`、`stable_ms=1000`、无 Node 子进程、owned 标签剩余 0 和外部 UIA 基线不变。随后完整 GUI run `CSM-WIN-1796146172129-1e402e` 也在同一最终 EXE 上通过；Windows Release 为 **174 通过 / 0 失败 / 8 ignored**，严格 Clippy 通过。PS1 截图和完整套件六张截图均已逐张查看，独立复核通过。主机复核后 VM 测试根和误放的 17 文件副本已按精确身份清理，最终 owned 标签为 0。证据在 `backup/csm-deep-audit-20261201/windows-ps1-provider-20261202/`，其中 `after-pre-clippy/` 与 `full-after-pre-clippy/` 只是旧二进制历史结果。

## 8. 明确未覆盖边界

- 新 GitHub 更新功能尚未进入旧 Windows 安装版；当前独立 EXE 的真实公开仓库检查已完成，但安装版更新检查仍未覆盖。
- Windows x64、MSI、Explorer、自启动真实切换和原生标签聚焦未覆盖。
- 合成 `.ps1` Provider 已在最终独立 Release 上覆盖；官方账号 `.ps1` 的完整 TUI 与安装版新二进制仍未覆盖。
- 模拟 CLI 不连接 Anthropic/OpenAI，不发送提示，不测试真实账号或配额。
- 合成 TrustPending 不修改或通过真实项目 Trust/权限。
- 官方 CLI 自动定位和 `--version` 不等于完整 TUI 历史与正文恢复。
- 真实官方 Codex Terminal 的关闭后重开未被自动化操作。
- 测试通过不等于“已经没有 bug”。
