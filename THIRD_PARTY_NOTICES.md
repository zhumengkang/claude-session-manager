# 第三方组件与许可证声明

本文件记录 Claude Session Manager 源码中直接引入、并会随应用静态链接分发的第三方组件。它不是本项目自身的许可证；项目根目录 `LICENSE` 仍待所有者选择并添加。

## 1. 只读 Git 视图新增组件

| 组件 | 固定版本 | 许可证 | 上游 |
| --- | --- | --- | --- |
| `git2` | 0.21.0 | MIT OR Apache-2.0 | <https://github.com/rust-lang/git2-rs> |
| `libgit2-sys` | 0.18.8+1.9.7 | MIT OR Apache-2.0 | <https://github.com/rust-lang/git2-rs> |
| `libgit2` | 1.9.7（由 `libgit2-sys` vendored 构建） | GPL-2.0，附 libgit2 linking exception | <https://github.com/libgit2/libgit2> |
| `libz-sys` | 1.1.33 | MIT OR Apache-2.0 | <https://github.com/rust-lang/libz-sys> |

`git2` 以 `default-features = false`、`vendored-libgit2` 引入：

- 不启用 SSH、HTTPS、OpenSSL 或系统 libgit2 特性。
- `libgit2-sys` 在构建时编译随 crate 提供的 libgit2 源码，并静态链接进应用。
- Git 面板只读本地仓库，不执行需要远程认证或网络传输的 Git 操作。

## 2. libgit2 链接例外

libgit2 的 `COPYING` 明确只适用 GPL 第 2 版，并附有以下链接例外（原文摘要）：

> In addition to the permissions in the GNU General Public License, the authors give you unlimited permission to link the compiled version of this library into combinations with other programs, and to distribute those combinations without any restriction coming from the use of this file. The General Public License restrictions do apply in other respects; for example, they cover modification of the file, and distribution when not linked into a combined executable.

该例外不改变 libgit2 自身及修改版本的 GPL 义务，也不替本项目选择整体许可证。

## 3. 许可证文本位置

在 Cargo 构建缓存或发布包中，应同时保留：

- `git2-0.21.0/LICENSE-APACHE`、`LICENSE-MIT`
- `libgit2-sys-0.18.8+1.9.7/LICENSE-APACHE`、`LICENSE-MIT`
- `libgit2-sys-0.18.8+1.9.7/libgit2/COPYING`（含完整 GPLv2 与链接例外）
- `libz-sys-1.1.33/LICENSE-APACHE`、`LICENSE-MIT`
- `src/vendor/tabler/LICENSE`（界面样式，MIT）

发布源码或二进制前，项目所有者仍需完成整体许可证选择、第三方声明打包和实际分发内容复核。不要把本文件当作法律意见，也不要在根 `LICENSE` 缺失时宣称整个项目采用某一许可证。
