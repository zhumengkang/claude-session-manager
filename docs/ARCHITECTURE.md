# 架构与源码结构

[文档中心](README.md) · [源码编译](BUILD.md) · [Windows 实现](WINDOWS.md) · [GitHub 更新](UPDATES.md) · [验证记录](VALIDATION.md)

## 1. 总体结构

![静态 UI、Tauri IPC、共享 Rust、本地数据与平台集成](images/architecture.svg)

```text
静态 UI（src/index.html）
          │ Tauri IPC
          ▼
共享 Rust 后端（src-tauri/src/main.rs）
          ├── Claude / Codex 本地存储、收藏、批次记忆、缓存、反向分页
          ├── 批开预检、逐项结果与进程去重
          ├── 内嵌 rusqlite / SQLite 只读访问 Codex 状态库
          ├── git/（types / engine_git2 / commands）：只读 Git 概览、提交与引用
          ├── update_checker.rs：GitHub Release 检查与更新设置
          ├── macOS：OSAScript、Terminal、launchctl、open -R
          └── Windows：sysinfo / Restart Manager、wt.exe、HKCU Run、Explorer
```

前端为静态 HTML/CSS/JavaScript，Tauri 直接加载 `src/`，没有 Node 前端打包步骤。Node 与 Chrome 只用于 mock 测试或作为某些 CLI 的运行时。

## 2. 目录结构

```text
csm-app/
├── README.md
├── docs/
│   ├── README.md                  # 任务式文档索引
│   ├── INSTALL.md / USAGE.md      # 二进制安装、授权与使用
│   ├── UPDATES.md                 # GitHub 更新检查与提醒
│   ├── DEPLOYMENT.md / BUILD.md   # 部署生命周期与编译
│   └── images/                    # 本地截图与示意图
├── src/
│   ├── index.html                 # UI、交互、更新面板与前端状态
│   └── vendor/tabler/             # 本地 Tabler CSS 与许可证
├── src-tauri/
│   ├── Cargo.toml / Cargo.lock
│   ├── build.rs
│   ├── Info.plist                 # Apple Events 用途说明
│   ├── tauri.conf.json            # 窗口、CSP、bundle 与签名配置
│   ├── capabilities/default.json
│   └── src/
│       ├── main.rs                # 共享存储、解析、恢复分发与 Rust 测试
│       ├── provider_cli.rs        # 两平台 CLI / Node 自动定位
│       ├── provider_process.rs    # Provider 身份、精确 argv、启动时间核对
│       ├── git/                   # 只读 Git 子目录
│       │   ├── mod.rs             # 子模块声明
│       │   ├── types.rs           # DTO、错误、分页/文本上限与 URL 校验
│       │   ├── engine_git2.rs     # 唯一导入 git2 的只读仓库引擎
│       │   └── commands.rs        # Tauri 命令、并发限制、超时与内存缓存
│       ├── update_checker.rs      # 更新设置、Release 校验、网络与发布页
│       └── windows_platform.rs    # Windows Terminal、进程、Explorer 与 Run
├── smoke-tests/
│   ├── run-frontend-smoke.sh
│   ├── cdp.mjs
│   ├── frontend-smoke.mjs
│   ├── frontend-git.mjs
│   ├── frontend-review-regression.mjs
│   └── windows/                   # 合成 Provider、UIA 与 owned 清理
├── scripts/
│   └── check-source-only.sh       # 检查暂存树/HEAD，拒绝附件与本地数据
├── .githooks/                     # pre-commit 与 pre-push 源码边界
└── .github/workflows/
    ├── source-only.yml            # GitHub 侧源码专用检查
    └── windows-source-check.yml   # 只测试源码，不构建/上传安装附件
```

## 3. 主要依赖

| 依赖 | 用途 |
| --- | --- |
| Tauri 2 / tauri-plugin-shell | 桌面窗口、IPC 与平台能力 |
| Serde / serde_json | 本地数据与 IPC 序列化 |
| Tokio | 异步命令与阻塞任务调度 |
| rusqlite bundled | Codex SQLite 只读访问，无需外置 sqlite3 |
| BLAKE3 | 缓存、固定快照和内容完整性校验 |
| sysinfo | Provider 进程身份、参数与启动时间 |
| Chrono / dirs | 时间与当前用户系统目录 |
| reqwest blocking + native-tls | 固定 GitHub HTTPS 更新检查 |
| git2 + vendored libgit2 | 只读本地仓库发现、状态、提交、引用与树差异 |
| semver | 比较可选 `v` 前缀的语义化 Release 标签 |
| open | 在系统默认浏览器打开已验证的 GitHub Release |
| objc2 / OSAKit | macOS 进程内 OSAScript |
| winreg / windows-sys | Windows Run 注册表与 Restart Manager |

具体版本由 `Cargo.lock` 固定；应用构建应提交锁文件。

## 4. 会话数据流

1. 根据当前用户和 `CLAUDE_CONFIG_DIR` / `CODEX_HOME` 确定存储根。
2. 枚举 Claude JSONL、Codex rollout、索引和 SQLite 元数据。
3. 缓存只保存标题、计数、路径等元数据，不持久化消息正文。
4. 详情首页记录文件长度和完整内容指纹，返回最新消息与快照令牌。
5. 向上翻页携带同一令牌，并校验固定前缀；正常追加不移动分页基准。
6. 导出沿用验证后的后端路径，流式/分段写入，不经过前端预取整段历史。
7. 恢复前重新验证项目目录、CLI、Provider、session ID 和运行状态。

缓存与快照更重视一致性，因此大型文件的未变化复核和追加仍可能需要完整读取旧前缀。

## 5. 恢复与重复保护

- Claude 固定参数：`--dangerously-skip-permissions -r <session-id>`。
- Codex 固定参数：`--dangerously-bypass-approvals-and-sandbox resume <session-id>`。
- CLI 先解析为自动发现的绝对路径，工作目录单独校验。
- 已运行判断要求 Provider 角色、完整恢复参数与 session ID 精确匹配，不是任意子串。
- 启动前记录既有匹配进程身份，启动后只计算新身份。
- 完整启动集合需连续稳定匹配 1000 ms；匹配项同时要求精确恢复参数、本次新 TTY，以及进程 cwd 与项目目录一致（canonicalize 后比较）。任何不完整观察都会重置稳定计时。
- 批量只作用于当前 Provider；每个剩余非空批次创建一个新原生 Terminal 窗口。
- 生产路径不批量关闭 Terminal、不终止既有 CLI，也不在失败后自动清理。

### macOS 路径

单开和批量使用进程内 `OSAScript`，通过 Terminal Apple Events 与 System Events 创建窗口/标签。`executeAndReturnError` 的可空返回和 `OSAScriptErrorMessageKey` 必须正确处理。

**当前保持同步主线程 IPC。** 曾尝试移入 `spawn_blocking`，真实 Terminal 中出现命令停留于提示符及 Apple Event 超时，因此实验已撤回。自动化期间仍可能阻塞 UI。

AppleScript 对象模型可能把一个可见窗口中的多个标签暴露成多个 window ID；真实原生结构需另行检查 AX，不能只数 AppleScript 对象。

### Windows 路径

阻塞启动通过 `tokio::task::spawn_blocking` 执行。`wt.exe -w new` 与多个 `new-tab` 通过逐项 argv 调用，不用 `cmd /c` 拼接整段命令。工作目录在 UTF-16LE Base64 编码的 PowerShell 中用 `Set-Location -LiteralPath` 设置。

Restart Manager 只读查询 rollout 持有者，不调用 `RmShutdown` / `RmRestart`。详细规则见 [WINDOWS.md](WINDOWS.md)。

## 6. 批次记忆与批开预检

- 批次文件为 `<CLAUDE_CONFIG_DIR>/session-batches.json`，只保存 Provider、Session ID、文件路径、标题、项目路径和保存时间，不复制消息正文。
- 自动记录最近一次成功批开；另可保存最多 20 个命名批次，单个批次最多 500 个会话。
- 恢复前重新扫描会话并分类为“可打开 / 已运行，跳过 / 不可用”；预检只读身份和运行状态，不创建 Terminal。预检遍历每个 **Provider + Session ID + 文件路径** 的完整身份，不在校验前用 UUID-only 集合丢弃后续文件。
- 后端启动去重键为 Provider + 小写 UUID，但与预检身份分开处理：无效项延后返回，不提前占用启动键；有效或已运行别名取得启动键后，后续别名返回显式 `duplicate` 结果并计入 `duplicates`，不会静默消失。
- 前端检测到同 UUID 别名时，即使没有无效项也打开预检。默认只选择第一个可用别名，改选时取消同 UUID 的其他选择；只把明确勾选的完整身份提交给启动命令。
- 所有 Provider 先解析，Windows 为已解析键取得启动 guard；实际 launcher 在计划与校验完成后才调用。Rust 启动计划测试注入 fake launcher，只核对计划，不创建 Terminal。
- 打开时只提交仍勾选且未运行的会话，结果清单按实际启动确认逐项报告。
- 批次文件沿用原子写和文件锁；损坏文件保留原样，不静默覆盖。读取使用 capped reader，超过 2 MiB 的文件在完整分配前拒绝；持久化去重使用 Provider、Session ID 和文件路径的完整身份。
- 只有实际打开数大于 0 才更新“上次批次”。预检期间提前占用完整会话身份，避免与单开重复派发；只有后端明确不支持预检命令才走兼容路径，其他预检错误中止启动。
- 恢复严格匹配 Provider、Session ID 和文件路径，不用同 UUID 的其他文件替代。跨 Provider 异步恢复受 generation 控制，关闭或替换批次窗口后不再继续创建 Terminal。

## 7. 只读 Git 架构

```text
目录视图项目标题 / 会话详情标题栏 / 会话右键菜单的 Git 入口
          │ get_git_summary / find_git_repositories / overview / refs / commits / commit / open_external_url
          ▼
git/commands.rs
          ├── 4 个并发许可 + 每命令超时 + 60 秒内存摘要缓存（可强制刷新）
          ├── spawn_blocking 调用引擎，不阻塞 Tauri 主线程
          └── 仅允许校验过的 GitHub HTTPS 页面交给系统浏览器
          ▼
git/engine_git2.rs
          ├── 从项目目录向上发现仓库，止于用户主目录；项目不是仓库时扫描项目内最多 3 层的嵌套仓库
          ├── status / HEAD / upstream / stash / refs / commit 元数据
          └── 第一个父提交的树差异，只取路径与变更类型
          ▼
本地 .git 与工作区（只读）
```

分层职责：

- `git/types.rs` 只包含 serde DTO、错误文本、分页和文本上限、GitHub 远程解析、URL 显示清洗与外部链接白名单，不依赖 git2。
- `git/engine_git2.rs` 是唯一导入 git2 的模块，负责仓库发现、状态分类、引用标签、提交分页、详情和树差异。
- `git/commands.rs` 是 Tauri 命令层，负责参数夹取、`spawn_blocking`、信号量、超时与短时摘要缓存；缓存 key 保留原始路径中的合法首尾空格，不落盘。完整概览失败后的后备摘要使用 `forceRefresh: true`，绕过旧缓存重新核对 HEAD。

只读保证：

- `Repository::open_ext` 只在现有目录上打开仓库，不从空目录初始化；发现范围以用户主目录为上限，防止把主目录误识别成项目仓库。项目路径恰好是主目录时使用 `NO_SEARCH`，不会继承更上层仓库。项目本身不是仓库时，检查项目内最多向下 3 层的 `.git`（目录或 worktree gitfile），最多检查 2,000 个目录、返回 30 个候选，不进入已识别仓库内部继续扫描，也不跟随目录符号链接。搜索 DTO 的 `truncated` 表示结果并非穷尽，包括达到安全上限、权限或目录项错误、非 UTF-8 名称和候选打开失败；部分结果不会自动选中唯一候选，并保留手动路径入口。
- 候选读取 HEAD；若 HEAD 为 unborn，则检查其他本地分支的提交元数据，避免空当前分支遮住真实历史。自动打开候选后仍保留候选数组，允许重新选择和手动输入路径。
- Windows 普通 Win32 路径会静默去掉目录组件尾部的空格和句点；这类别名在 canonicalize 前拒绝，避免打开同名的无空格仓库。探针确认当前 libgit2 也不能只读打开 NT 扩展路径下真实存在的尾部空格仓库，因此 Windows 不声称支持这种目录名；Unix 的合法首尾空格路径保持原样。
- 状态使用显式选项，只统计已跟踪改动、未跟踪文件和冲突，不展开未跟踪目录，不包含 ignored 文件。状态错误通过 `status_error` 局部降级；完整概览 IPC 失败时，前端尝试轻量 `get_git_summary`，再独立读取引用和提交，不用一个失败步骤遮住整个面板。
- 提交按时间排序，分页读取；首次 revwalk 记录本地分支端点 `walkTips`，后续页传回同一快照，避免外部提交移动 HEAD 后改变 offset 的含义。快照无效时要求刷新，最多接受 500 个端点。分页 DTO 用 `history_truncated` 区分历史结束与安全上限截断，避免重复请求被夹取的 offset。分支、标签和提交引用标记采用硬处理上限；“全部本地分支”超过 500 个分支时明确报错并引导选择单分支。引用或扫描截断都在界面显示，引用截断同时说明提交标记可能不完整。
- 详情比较第一个父提交的树与当前提交树，根提交比较空树；只读取树对象和提交元数据，不读取 blob 正文，不生成逐行补丁，不启用重命名相似度检测。
- 全程不调用 `fetch`、`checkout`、`commit`、`push`、`stash`、`merge` 或 `rebase`，不写索引、引用、配置或工作区。
- 远程 URL 只用于显示和生成本地 GitHub 链接。读取 `remote.<name>.url` 与 `remote.<name>.pushurl` 的全部值：第一个 `url` 是抓取主地址；存在 `pushurl` 时推送目标为全部 `pushurl`，否则为全部 `url`。DTO 保留每个地址的显示形式和 GitHub 身份，前端按 `fetch` / `push` 标注并分别生成入口。HTTP/SSH 地址去掉凭据与查询片段，scheme 端口保留；本地文件路径按路径处理，不改写 `.git` 或截断 `#`/`?`；含空白或控制字符的地址不显示。最多显示 32 项，`origin` 仅在该显示上限的排序中优先保留，不代表推送目标；读取失败、非 UTF-8 名称、部分 URL 或 `pushurl` 不可读与真正“无远程”分开显示。`open_external_url` 只接受 `https://github.com/...` 仓库或提交页面，不接受任意 URL。
- 当前分支仓库关联依次采用 `branch.<current>.pushRemote`、`remote.pushDefault`、`branch.<current>.remote`。明确关联存在时只解析该远程，不以其他 GitHub 远程替代；该远程的全部推送目标必须可读、全部是 GitHub 且指向同一仓库，才生成顶部按钮，多 `pushurl` 中任一不同或非 GitHub 则抑制。没有明确关联时，抓取主地址（每个远程第一个 `url`）必须给出同一个 GitHub 仓库，且所有可读取的 GitHub 推送目标都一致；任一远程名称、`url` 或 `pushurl` 不可读，或抓取主地址 / GitHub 推送目标不同，都返回无默认关联，由前端列出全部远程及各自入口。
- `GitSummary.github_association` 与 `github` 分开序列化：`explicit` 表示显式关联名称可读取；即使目标不是 GitHub、推送目标不可读或推送目标不一致，也仍为 `explicit`，只是 `summary.github` 为空。`unique` 表示唯一仓库后备，`unresolved` 表示没有无歧义关联，`unreadable` 表示显式配置读取失败。`NotFound` 才表示配置缺失；读取错误不会进入唯一仓库后备。前端据此区分“显式关联但未能确定唯一 GitHub 地址”和“显式配置不可读”，两者都不生成顶部默认关联。前者在 `summary.github` 为空时显示目标不是 GitHub、推送目标不一致或不可读的通用说明；显式 GitHub 关联遇到提交归属歧义时，不能误报成非 GitHub 目标。
- 提交详情的 `github_commit_url` 使用更严格的唯一仓库选择，不读取当前分支关联配置。任意远程名称、`url` 或 `pushurl` 不可读都会使清单不完整并抑制猜测；抓取主地址必须给出唯一 GitHub 仓库，所有可读取的 GitHub 推送目标必须与它一致；多个不同 GitHub 仓库同样返回空链接。远程 URL 只编码仓库根，不从本地元数据推导历史推送目标、分支页面或工作区子目录。
- 不调用 GitHub API；应用自身不为 Git 面板新增网络请求。

**阻塞取消边界：** 命令超时只停止等待，不能强制取消已经运行的 libgit2 或文件系统阻塞工作；并发许可会一直持有到任务实际结束。四个真正卡死的任务可能耗尽全部许可，使后续健康仓库请求得到 Busy。当前保留这种有界背压，不在超时后伪造释放许可而产生无界后台工作；进程隔离或协作取消仍是后续架构工作。

## 8. GitHub 更新架构

```text
前端“更新”面板 / 启动与 6 小时周期任务
          │ get/save/check/dismiss/open IPC
          ▼
update_checker.rs
          ├── 原子读写 update-settings.json
          ├── 内置默认公开仓库 + owner/repository 严格校验
          ├── spawn_blocking 执行 GitHub HTTPS 请求
          ├── latest stable Release + semver 比较
          └── 校验当前仓库的发布页后交给系统浏览器
```

请求边界：

- 默认内置 `zhumengkang/claude-session-manager`；只接受公开 `owner/repository`，空值回退内置仓库后联网。
- API 固定为 `https://api.github.com/repos/.../releases/latest`。
- 连接超时 5 秒、总超时 12 秒、最多 3 次重定向、仅 HTTPS、响应最大 1 MiB。
- 拒绝草稿、预发布、非语义化标签和外部发布地址。
- 设置互斥、唯一临时文件与原子保存；损坏文件不静默覆盖。
- 前端同仓库并发检查复用一个 Promise；切换仓库后忽略旧响应。
- 后台失败静默，手动失败在面板中显示。
- 不自动下载、替换、安装或重启。

## 9. 前端状态与安全

- Provider 各自维护搜索、过滤、选择和详情状态。
- 收藏批量显式携带 Provider，启动时不会自动读取收藏进行恢复。
- 批次存储与预检使用同一 Provider 身份和文件路径；批次文件沿用原子写与文件锁，损坏时拒绝覆盖。
- 批开存在不可用项、平台提示或同 UUID 文件别名时打开预检对话框；别名默认单选且改选互斥。结果项来自后端实际返回，包含显式 `duplicate` 行与 `duplicates` 汇总，旧后端缺少 `items` 时回退为原 toast。
- Release 名称、版本和会话正文使用文本节点/转义，不作为 HTML 执行。
- Git 面板只在点击任一 Git 入口后读取，启动和列表渲染不触发 Git IPC；三个入口共享同一面板和 generation 令牌。
- Git 概览、引用、提交列表和提交详情分别维护加载/错误状态；关闭面板或切换项目后，旧响应由 generation 令牌丢弃。
- Git 提交标题、作者、引用和文件路径全部转义；GitHub 按钮只传递后端校验过的链接。
- 更新对话框和 Git 对话框支持 Escape、焦点返回和基本 Tab 焦点循环。
- 本地 Tabler，无运行时 CDN。
- 当前 `csp: null` 且 `dangerousDisableAssetCspModification: true`，这是发布前需要收紧的明确安全边界。

## 10. 测试架构

| 层级 | 入口 | 范围 |
| --- | --- | --- |
| Rust 普通测试 | `cargo test` | 解析、缓存、命令构造、版本与设置逻辑，以及 Git DTO/引擎/缓存 |
| 前端 CDP mock | `run-frontend-smoke.sh` | 真实前端 + 模拟 IPC，不访问真实会话/GitHub |
| 批次前端 mock | `frontend-batch.mjs` | 完整文件身份预检、同 UUID 别名互斥选择、重复结果与批次窗口竞态 |
| Git 前端 mock | `frontend-git.mjs` | Git 面板懒加载、分页、分支切换、多远程关联与歧义处理、错误重试、链接白名单与焦点 |
| 独立审查回归 | `frontend-review-regression.mjs` | 关键竞态、失败重试与更新空配置 |
| macOS opt-in | 指定 ignored 测试 | 真实 Terminal、合成 Provider、严格 owned 清理 |
| Windows 隔离 GUI | `smoke-tests/windows/` | WebView2、UIA、合成 Provider 与唯一标签清理 |

不能对所有 ignored 测试直接使用 `--include-ignored`。真实测试的授权、对象所有权与清理约束见 [../smoke-tests/README.md](../smoke-tests/README.md)。
