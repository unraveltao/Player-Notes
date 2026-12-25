<div align="center">

<img src="docs/images/logo.png" width="124" alt="Player Notes 黑金扑克牌徽标">

# Player Notes

**游戏中的玩家速记工具**

一个快捷键唤出，输入名字看笔记。把几位玩家固定在一起，随时对照。

[**下载 Windows x64 便携版**](https://github.com/unraveltao/Player-Notes/releases/download/v0.1.0-preview.2/Player-Notes-v0.1.0-preview.2-windows-x64.zip)　·　[更新说明](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.2)　·　[反馈问题](https://github.com/unraveltao/Player-Notes/issues)

<img src="docs/images/search.png" width="520" alt="唤出时只显示一条黑金搜索栏">

</div>

> [!IMPORTANT]
> **P0 预览版只在本次运行中暂存笔记。** 按 Esc 隐藏面板会保留草稿。退出软件、重启或重新加载会清空全部玩家和笔记。请勿用它保存重要资料。

## 当前版本与路线

当前可下载版本是 **v0.1.0-preview.2**，不是 v0.2.0。开发中的 Quick Panel 源码位于发布标签和 `feat/quick-panel`；从源码构建发布版请使用下文的标签。

[版本状态、真实测试证据与 v0.2.0 验收计划](docs/STATUS.md) · [Windows CI](https://github.com/unraveltao/Player-Notes/actions/runs/51635162211)

下一阶段先实现 SQLite 持久化、人工确认保存、退出重开后检索和备份恢复；不以版本号替代实际功能。

## v0.1.0-preview.2 更新

- **长按拖动**　鼠标左键按住面板任意位置约 0.28 秒，再移动鼠标。搜索框、笔记区、玩家行和按钮都能拖动。要选中文字，按下后直接划选即可。
- **暂存后继续写**　点击「确认暂存」后，面板保持打开，光标回到当前玩家的笔记框。补写后可再次暂存，按 <kbd>Esc</kbd> 收起面板。

## 第一次使用

1. 解压 ZIP，运行 `playernotes.exe`。程序启动后驻留在 Windows 系统托盘。
2. 按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>P</kbd> 唤出搜索栏。要改键，右键托盘图标，选择「打开设置」，点击键帽后按下新组合。
3. 输入 `RiverFox`，按 <kbd>Enter</kbd> 新建，写一条观察后点击「确认暂存」。看到「已暂存」后，可以接着写。
4. 点击「继续搜人」，输入 `r` 就能找到刚才的笔记。试着再添加一位 `RiverSong`，用 <kbd>Enter</kbd> 分别固定两人。

## 搜索与对照

匹配顺序为完整名字、开头相同、名字中包含。输入 `River,Blue` 可以同时查找两组玩家。鼠标移到名字上即可预览，固定的卡片在切换搜索词后仍然保留。

<p align="center">
  <img src="docs/images/compare.png" width="520" alt="输入 r 匹配五位玩家，固定 RiverSong 和 River88 后对照两条笔记">
  <br>
  <sub>Windows 实机截图 · 示例玩家仅用于演示，首次运行名单为空</sub>
</p>

| 操作 | 效果 |
| --- | --- |
| 空搜索框按 <kbd>↓</kbd> | 查看本次运行的玩家 |
| <kbd>↑</kbd> / <kbd>↓</kbd> 或鼠标悬停 | 切换预览 |
| <kbd>Enter</kbd> 或点击已有玩家 | 固定或取消固定 |
| <kbd>F2</kbd> 或「编辑笔记」 | 编辑选中的玩家 |
| 长按面板拖动，或直接拖动左侧手柄 | 默认在鼠标附近唤出，拖动后本次运行记住位置 |
| <kbd>Esc</kbd> 或再次按唤出键 | 收起面板，保留草稿 |

快捷键也支持双击 Ctrl、Alt 或 Shift。部分系统和游戏会先响应修饰键，遇到冲突时建议改用组合键。关闭设置窗口仍会驻留托盘，右键托盘图标选择「退出软件」才会结束运行。

## 运行与开发

适用于 Windows x64，需要 Microsoft Edge WebView2 Runtime。预览包未做代码签名，可对照发布页提供的 SHA-256 校验下载文件。

<details>
<summary>从源码构建 Quick Panel</summary>

使用 Node.js 24、Rust stable MSVC、Visual Studio C++ 生成工具和 Windows SDK。以下命令检出与预览包对应的源码。

```powershell
git clone --branch v0.1.0-preview.2 https://github.com/unraveltao/Player-Notes.git
cd Player-Notes
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"
npm ci
npm run test:frontend
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run tauri:build
```

生成文件位于 `src-tauri/target/release/playernotes.exe`。桌面端使用 Tauri 2、Rust 和 React / TypeScript。快捷面板尚未接入正式数据库或审批流程。

</details>

[MIT License](LICENSE) · [预览版源码](https://github.com/unraveltao/Player-Notes/tree/v0.1.0-preview.2)
