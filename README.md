<div align="center">
<img src="docs/images/logo.png" width="100" alt="Player Notes">
<h1>Player Notes</h1>

在游戏中搜人、记一条观察，下一次遇见时继续补写。

[**Download Windows x64 Installer**](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/Player-Notes-v0.2.0-preview.1-windows-x64-setup.exe) · [**下载 Windows x64 便携包**](https://github.com/unraveltao/Player-Notes/releases/download/v0.2.0-preview.1/Player-Notes-v0.2.0-preview.1-windows-x64.zip) · [发布说明与校验值](https://github.com/unraveltao/Player-Notes/releases/tag/v0.2.0-preview.1) · [CLI 手册](docs/CLI.md) · [维护交接](docs/STATUS.md) · [项目归档与重启指南](ARCHIVE.md)

<img src="docs/images/search.png" width="520" alt="默认只显示紧凑搜索栏">
</div>

**v0.2.0-preview.1** 开始将玩家、长期总结、逐条观察、草稿和固定顺序保存在本机。桌面端与 `pn.exe` 共用 SQLite。免登录，无需订阅或配置 AI。项目暂缓新增功能，当前可用范围和遗留问题见[验收报告](docs/STATUS.md)。

> [!IMPORTANT]
> **从 0.1 预览版升级时请先别退出旧版。** 旧版数据只在内存里。支持 Copy JSON 的 0.1 版本：空搜索框按 ↓，点 **Copy JSON**，将剪贴板另存为 UTF-8 文件；最早的 0.1.0-preview.1 没有该按钮，需要保持运行并先恢复可见记录。见[迁移说明](docs/DATA.md#legacy)。已有持久化数据库的用户可先运行 `.\pn.exe backup`，退出原程序后打开新版。

## 一分钟上手

1. Use the Windows x64 installer or extract the ZIP. Both require WebView2 and are unsigned previews. Verify the published checksum; see [installer packaging and verification](docs/INSTALLER.md).
2. 运行 `playernotes.exe`，左键单击托盘图标，或按 **Ctrl + Alt + Shift + P**。已有自定义快捷键会沿用。
3. 输入 `Mira`，按 Enter 新建，写下观察。点勾或 **Ctrl + Enter** 保存并继续写下一条。点左箭头也会保存当前内容，刚新建的玩家自动置顶。
4. 下次搜到 Mira，按 **F2** 补写。点书签编辑长期总结，点时钟展开历史，点某条记录可修正原文。时间按本地时区显示。

<p align="center"><img src="docs/images/history.png" width="520" alt="Mira 的长期总结和三条带时间的观察"><br><sub>Windows 11 实机截图，全部使用虚构玩家</sub></p>

## 游戏中速记

| 操作 | 效果 |
| --- | --- |
| 空搜索框按 ↓ | 浏览全部玩家。名字按完全匹配、前缀、包含关系排序 |
| 输入 `Mira,River` | 同时搜索多个名字，方向键切换预览 |
| Enter 或点已有玩家 | 固定或取消固定。老玩家取消固定后再编辑不会自动置顶 |
| 铅笔或 F2 | 默认新增观察。已有草稿会重新打开 |
| 书签 / 时钟 | 切换总结 / 展开观察。修改历史前先完成当前输入 |
| 编辑器叉号 | 撤销进入编辑器或上次保存后的修改 |
| 卡片 `⋯` | 改名、清空笔记或删除人物。桌面清空和删除需要确认 |
| Esc / 托盘 Quit | Esc 收起菜单或隐藏面板，Quit 等待写入完成后退出 |
| 拖动空搜索框、手柄或卡片标题 | 移动面板。在文字区按住约 0.2 秒再拖动，立即划动可选字 |

<p align="center"><img src="docs/images/edit.png" width="520" alt="默认观察输入框"><br><img src="docs/images/compare.png" width="520" alt="两个固定玩家的对照卡片"></p>

右键托盘选 **Change shortcut** 更改常规快捷键，也可双击 Ctrl、Alt 或 Shift。右键悬浮球或选 **Orb letters**，按住一个或多个字母再松开。单击球切换监听，按住可拖动。灰色关闭，金色开启，金色描边表示面板打开时暂停。每次启动默认关闭。

<p align="center"><img src="docs/images/orb-keys.png" width="520" alt="悬浮球字母绑定示例"></p>

开启监听并隐藏面板后，每个绑定字母都会被占用。如 `A+W` 需同时按下才唤出，但单按 A 或 W 也会被占用。请避开移动键，打字前关闭监听。部分游戏仍可能收到松键事件。

## 交给脚本或 AI 整理

先打开一次桌面端，在解压目录打开 PowerShell 7。以下命令只读取数据。

```powershell
.\pn.exe stats
.\pn.exe players search Mira
.\pn.exe observations list Mira
```

**CLI 写入直接生效，包括删除，没有二次确认。** [完整示例](docs/CLI.md)覆盖独立练习库、人物与观察的增删改查、JSON 字段、标准输入、冲突处理和 Python 调用。应用不内置模型，外部工具能否读取或发送数据取决于它的权限和配置。

## 数据与维护

- [迁移、备份、换电脑与故障恢复](docs/DATA.md) · 默认目录 `%LOCALAPPDATA%\PlayerNotes`，数据库和 JSON 均为明文。
- [版本变更记录](CHANGELOG.md) · [验收结果、设计取舍与后续事项](docs/STATUS.md) · [构建与发布步骤](docs/DEVELOPMENT.md)
- [反馈问题](https://github.com/unraveltao/Player-Notes/issues)时只附虚构示例，请勿上传个人数据库、笔记或备份。
- [MIT License](LICENSE)
