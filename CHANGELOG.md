# 更新日志

本文记录 Claude Session Manager 的功能、修复、验证和发布边界。版本号遵循语义化版本；正式发布同时需要对应的 Git 标签与 GitHub Release。

## [Unreleased]

整理日期：2026-12-04。

本节汇总当前分支中尚未通过新 GitHub Release 单独发布的变更。应用包版本字段仍为 `0.1.1`，但这不表示本次源码改动已经进入既有安装附件。本次源码提交不生成新的 DMG、NSIS 或独立 EXE，也不会改变既有 `v0.1.1` Release 的内容。

### 新增

- **批次记忆与管理**：自动保存上次成功批次，支持最多 20 个命名批次、重启后恢复、删除和重复会话处理。
- **批开预检与结果清单**：打开前区分可启动、已运行、无效文件、同 UUID 文件别名和平台提示；完成后逐项显示已打开、已运行跳过、重复未启动与失败原因。
- **项目只读 Git 面板**：按需显示 HEAD、上游、工作区状态、分支、标签、提交分页、提交详情和文件变更；提供项目、详情标题栏与右键菜单入口。
- **嵌套仓库发现**：项目自身不是仓库时，可在有界扫描范围内发现嵌套仓库与 linked worktree，支持候选切换和手动路径。
- **GitHub 地址展示**：逐个显示远程及其 fetch/push 地址，按本地配置表达明确关联；只有归属唯一时才生成提交链接。
- **更新设置隔离入口**：`CSM_UPDATE_CONFIG_DIR` 可显式指定更新配置目录，供隔离测试使用；未设置时保持原用户配置路径。
- **Windows 隔离测试**：补充真实 `.ps1` Provider、持久 Terminal UIA 基线、更新设置哨兵和 owned 对象清理检查。
- **第三方声明**：新增 `THIRD_PARTY_NOTICES.md`，记录只读 Git 功能涉及的 git2、libgit2 等组件及许可证边界。

### 修复

- **批次身份与启动保护**：使用 Provider、Session ID 和文件路径的完整身份；无效前置文件不再遮住同 UUID 的有效文件，两个有效别名必须显式选择，后续别名返回明确的重复结果。
- **批开工作目录核对**：启动确认同时核对进程 cwd，并规范化 `/tmp` 与 `/private/tmp` 等等价路径；目录不一致时不再静默报告成功。
- **批次竞态与持久化**：预检期间占用会话键，关闭窗口可取消跨 Provider 恢复；零启动不覆盖上次成功批次，超限或损坏的批次元数据不会被静默替换。
- **Windows `.ps1` Provider 识别**：只接受本应用生成的完整 PowerShell 包装，核对精确 argv、环境、执行策略、项目目录、Provider 与 Session ID；不再要求必须派生 Node 子进程。
- **Git 提交重命名**：提交详情在 tree diff 上启用相似项检测，纯重命名不再退化为删除加新增。
- **Git 状态重命名计数**：状态查询启用 HEAD→index 与 index→workdir 重命名检测；纯暂存重命名计为一项暂存变更，工作区重命名不再误计为未跟踪。
- **多远程与多地址归属**：不再把 `origin` 或第一个 URL 当作必然的推送目标；不可读地址、多个不同仓库和不同 pushurl 会抑制猜测的默认关联或提交链接。
- **Git 分页与降级**：固定提交分页快照，避免外部 HEAD 移动造成重复或漏项；概览失败时保留可读的提交与引用，并明确未确认的状态。
- **项目折叠焦点**：折叠项目后把焦点放回仍然存在的项目控制或箭头，不再落到已销毁的节点。
- **批次弹窗返回焦点**：只有弹窗原本关闭时才重新捕获返回目标，避免重入覆盖原始触发控件。
- **异步输入清理**：`await` 后仅清空仍连接到文档的输入框，避免操作已被替换的节点。
- **禁用按钮焦点**：慢更新检查、聊天加载更早和自启动切换期间，避免已聚焦按钮禁用后焦点落到 `<body>`；完成后在条件允许时恢复焦点。
- **Git DOM 重建焦点**：工具栏和提交列表通过 `innerHTML` 重建前后保存焦点描述；优先恢复到等价控件，找不到或控件不可用时停靠到稳定的关闭按钮。

### 验证

2026-12-04 在当前工作区重新执行：

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
./smoke-tests/run-frontend-smoke.sh ./frontend-smoke.mjs
./smoke-tests/run-frontend-smoke.sh ./frontend-batch.mjs
./smoke-tests/run-frontend-smoke.sh ./frontend-git.mjs
./smoke-tests/run-frontend-smoke.sh ./frontend-review-regression.mjs
```

结果：

- Rust：**202 项通过、0 项失败、13 项显式 ignored**；格式检查与严格 Clippy 退出码均为 0。
- 完整前端：**125 条 PASS**，以 `FRONTEND_SMOKE_OK` 结束。
- 批次定向：**69 条 PASS**，以 `FRONTEND_BATCH_OK` 结束。
- Git 定向：**121 条 PASS**，以 `FRONTEND_GIT_OK` 结束。
- 独立审查：**53 条 PASS、27/27 场景通过**。
- 四套前端均为 0 JavaScript 异常、0 意外外部 HTTP 资源。
- 新增焦点与重命名回归做过变异检查：回退对应修复后测试失败，恢复后通过。

2026-12-03 使用当前源码构建的本地 debug 二进制和全新合成数据，在真实 macOS WKWebView 中完成 **11/11** 项检查，覆盖 Claude/Codex 列表与详情、聊天分页焦点、纯暂存重命名计数、Git 工具栏与列表重建焦点，以及更新面板关闭后的返回焦点。六张窗口截图已逐张查看；测试进程全部退出，合成仓库 `.git` 元数据前后不变。

### 尚未覆盖

- 本次没有生成或发布新安装包，也没有用最新修改重新验收 Windows。
- 最终真实 WKWebView 轮次中，CGEvent 的原生 Tab/Escape 未成功投递；更新面板改用 Accessibility 动作关闭，因此原生键盘路径仍需另行验证。
- 最终真实窗口轮次没有发起更新网络检查，也没有点击自启动按钮；相应慢操作焦点路径由前端 mock 与变异测试覆盖。
- 普通测试不会自动执行真实 Terminal、官方 CLI、大文件或其他显式 ignored 场景；历史结果不能自动扩展为当前源码结果。
- 项目根 `LICENSE` 仍需由项目所有者选择；公开可读不等于已经授予完整开源许可。

详细证据范围和历史记录见 [验证记录](docs/VALIDATION.md)，测试入口见 [smoke-tests/README.md](smoke-tests/README.md)。
