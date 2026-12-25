# 数据、迁移与恢复

## 文件在哪里

| 默认位置 | 内容 |
| --- | --- |
| `%LOCALAPPDATA%\PlayerNotes\player-notes.db` | SQLite 主库。不要在程序运行时复制单个数据库文件作备份 |
| 同目录 `backups\daily-*.json` | 按 UTC 日，在当天首次修改已有数据前保存，最多 7 个轮换位置 |
| 同目录 `backups\manual-*.json` | `pn backup` 生成，不自动轮换 |
| 同目录 `desktop.lock` | 桌面端占用的文件锁，文件存在不代表程序仍在运行 |

数据库、剪贴板和 JSON 是明文。本地备份与数据库位于同一磁盘，请将重要快照另存到可信位置。删除主库记录不会同步擦除旧备份。快捷键偏好由 WebView2 本地存储管理，不随笔记快照迁移。`PLAYER_NOTES_HOME` 可指定绝对目录，需在启动相应进程**之前**设置。不要把活动库放进多机同时写入的同步目录。

<a id="legacy"></a>
## 从 0.1 预览版迁移

1. **保持旧版运行。** 支持导出的版本：清空搜索框，按 ↓ 展开列表，点击 **Copy JSON**。每个旧版进程只有自己的会话。分别导出，避免覆盖文件。Already-exited, unexported sessions cannot be recovered. The earliest v0.1.0-preview.1 did not contain Copy JSON; keep it running, open the Quick Panel using its configured shortcut, and recover each visible full record and pin membership before exiting. Never invent timestamps or prior confirmed text that the old UI does not expose.
2. 解压新版，在解压目录打开 PowerShell 7，执行以下命令。文件使用随机名字，记录打印出的路径。复制后不要先复制别的内容。

```powershell
$file = Join-Path $HOME ("PlayerNotes-" + [guid]::NewGuid() + ".json")
Get-Clipboard -Raw | Set-Content -Encoding utf8 -LiteralPath $file
$file
(Get-Content -Raw -LiteralPath $file | ConvertFrom-Json -NoEnumerate).Count
.\pn.exe import $file
.\pn.exe doctor
.\pn.exe stats
.\pn.exe backup
```

3. 比对人数，再用 `.\pn.exe players get "玩家名"` 核对原文。确认备份可读后才从托盘退出旧版，启动 `playernotes.exe`。若导出后继续在旧版写过，请先另存最新快照，两版不会自动同步。
4. 旧数组中的 `confirmed` 优先作为总结，若没有则使用 `text`。两者不同时保留 `text` 为总结草稿。沿用旧 `updatedAt`，缺失时用导入时间。不会把旧文猜拆成带时间的观察。旧版复制不含固定列表，可手动创建 UTF-8 数组文件如 `["Mira","RiverFox"]`，导入时作为第二个文件传入，按顺序列出精确名字。

**已有玩家的库会拒绝导入。** 多份旧会话请分别导入不同的空目录，核对后再用 CLI 按需整理。没有自动合并同名人物的功能。

## 备份、换机和回退

从桌面空搜索按 ↓ 后点 Copy JSON 可复制完整快照。它包含所有玩家，和当前筛选无关。也可在 PowerShell 7 中使用 `.\pn.exe backup`，按返回的 `path` 取文件。`export` 只写标准输出，应先确认退出码再保存，避免重定向覆盖旧备份。

恢复演练时保留原库和原快照，在新的 PowerShell 窗口执行下列命令。先退出已有桌面实例以避免热键冲突。将第一行改为实际快照路径。

```powershell
$snapshot = (Resolve-Path .\snapshot.json).Path
$env:PLAYER_NOTES_HOME = Join-Path $env:LOCALAPPDATA ("PlayerNotes-Restore-" + [guid]::NewGuid())
$env:PLAYER_NOTES_HOME
.\pn.exe import $snapshot
if ($LASTEXITCODE) { throw "Import failed" }
.\pn.exe doctor
if ($LASTEXITCODE) { throw "Check failed" }
.\pn.exe stats
.\playernotes.exe
```

此窗口下的程序使用恢复目录。以后从资源管理器双击仍使用默认库。新电脑可直接在空的默认库执行导入。要长期使用恢复目录，可在 Windows 用户环境变量中设置同一绝对路径，再重新启动桌面端和命令行。保留旧目录便于回退。0.1 版不识别新库，重新运行旧版不会显示持久化记录。

新版快照根对象为 `{version, revision, players, pins}`。格式版本 1。导入保留 ID、顺序、草稿、时间，使用目标库自己的修订号。拒绝未知字段、重复 ID、重名、悬空固定项和非法草稿引用。详见 [CLI 字段](CLI.md)。

<a id="conflict"></a>
## 保存异常

- **Library changed** 表示其他进程已写入。点击 **Copy edits & reload** 会将本地待保存快照复制到剪贴板，再加载磁盘版本。立刻把剪贴板另存为新的 UTF-8 文件，对照后只补回所需内容。剪贴板失败时保留当前输入。
- **Save failed** 时先检查目录权限、磁盘空间和备份目录，解除占用后点 Retry。写入失败时不要强制退出。输入停顿约 300 毫秒后保存，强制结束可能丢失最后尚未写入的输入。
- **无法启动或读取** 时检查是否已有同一目录的实例、当前用户和环境变量。运行 `.\pn.exe doctor`。遇到数据库损坏或不支持的版本，保留原件并在空目录恢复。不要直接编辑 SQLite 内的 JSON。
