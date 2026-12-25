# 开发、验证与发布

## 从源码复现

Windows x64，Node.js 24、npm、Rust stable MSVC（含 rustfmt）、Visual Studio C++ 生成工具、Windows SDK、WebView2 Runtime、Python 3。使用仓库中的 npm 与两个 Cargo 锁文件。请在独立检出目录构建，避免覆盖正在使用的 EXE。

```powershell
git clone --branch v0.2.0-preview.1 https://github.com/unraveltao/Player-Notes.git Player-Notes-build
cd Player-Notes-build
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"
npm ci --ignore-scripts --no-audit --no-fund
npm run test:frontend
npm run build
cargo fmt --manifest-path spike-core/Cargo.toml --check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --manifest-path spike-core/Cargo.toml --locked
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo build --release --locked --manifest-path spike-core/Cargo.toml --bins
python scripts/check_mcp_stdio.py spike-core/target/release/pn-mcp-spike.exe
cargo build --release --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
```

每步都应退出 0。默认产物为 `src-tauri/target/release/playernotes.exe` 和 `spike-core/target/release/pn.exe`。设置 `CARGO_TARGET_DIR` 时路径随之改变。CI 使用 `npm run tauri:build -- --ci`，见 [Windows 验证流程](../.github/workflows/verify.yml)。仓库里的 `design/quick-preview.html` 只用于早期设计参考。

## 代码入口

| 位置 | 职责 |
| --- | --- |
| `src/QuickPanel.tsx`、`players.ts` | 搜索和编辑、固定顺序、记录与总结的独立状态 |
| `src/useNotebook.ts` | 初始读取、草稿延迟写入、按顺序提交、空闲刷新、冲突恢复与退出握手 |
| `src/App.tsx`、`Orb.tsx`、`usePanelDrag.ts` | 快捷键偏好、悬浮球与拖动手势 |
| `src-tauri/src/main.rs` | 托盘、桌面单实例锁、快捷面板 IPC、共享 Store |
| `src-tauri/src/{binding,double_tap,orb,placement}.rs` | Windows 按键、监听生命周期和工作区位置 |
| `spike-core/src/store.rs` | SQLite 版本、约束校验、快照、事务和修订号 |
| `spike-core/src/bin/pn.rs` | CLI 参数解析、旧版转换与 JSON 响应 |
| `tests/`、`spike-core/tests/cli.rs` | 前端与真实 CLI 子进程回归。其余单测与实现同文件 |

SQLite `user_version=1`。`library` 单行保存全库修订号、按序名字数组和上次日备份标记。`players` 用稳定 ID 作主键，位置单列，正文是含观察数组的 JSON。观察 ID 在单个玩家内唯一。改名同步固定名字。读操作按事务取一致快照。保存时先比较基准版本，在 IMMEDIATE 事务内重新核对，仅更新有变化的行和顺序，最后递增修订号。无变化不递增。未知版本或异常结构报错，不静默重建。

## 实机验收清单

在新的 PowerShell 窗口中设置测试环境，再启动程序。WebView2 目录用于隔离偏好，系统快捷键仍可能和已运行实例冲突。

```powershell
$env:PLAYER_NOTES_HOME = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $env:PLAYER_NOTES_HOME "webview"
.\src-tauri\target\release\playernotes.exe
```

1. 用两个虚构玩家验证默认搜索、新建、勾号继续写、返回置顶、跨玩家对照、取消固定后再编辑、菜单取消和重名拒绝。
2. 保存总结、连续新增观察再修改旧条目。保留未完成输入，Esc 隐藏、托盘 Quit、重开，核对草稿和历史顺序。
3. 在同一环境运行 CLI。空闲时改名，校验界面刷新。在编辑时由 CLI 修改，再输入，确认冲突可见、退出受阻、外部更新不丢失。
4. 导出并在新空库还原，比较 players 和 pins。确认非空库拒绝导入，旧版不同版本的总结和草稿都保留。
5. 验证常规与字母快捷键、关闭监听后的打字、拖动和文字选择。记录操作系统、缩放和未覆盖场景。

## 再次发布

同步 npm、两个 Cargo 包及 Tauri 版本并更新锁文件。用虚构数据拍图，检查 git diff、公开文件和 ZIP 清单。只打包桌面 EXE、CLI、许可证、README、变更记录和公开 docs。不要打包测试库、备份、WebView2 目录、个人日志或开发用 MCP。更新 README 的固定版本链接与报告，标记通过验证的提交。用 `Get-FileHash` 生成 SHA-256。发布后回下载校验并用独立目录复测。保留旧标签及还原说明。
