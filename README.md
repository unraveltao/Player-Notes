<div align="center">

<img src="docs/images/logo.png" width="124" alt="Player Notes 黑金扑克牌徽标">

# Player Notes

**游戏中的玩家速记工具**

按快捷键搜人，随手记下观察。新玩家点返回就固定在最上方，下一次补写不用再搜。

[**下载 Windows x64 便携版**](https://github.com/unraveltao/Player-Notes/releases/download/v0.1.0-preview.3/Player-Notes-v0.1.0-preview.3-windows-x64.zip)　·　[更新说明](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.3)　·　[反馈问题](https://github.com/unraveltao/Player-Notes/issues)

<img src="docs/images/search.png" width="520" alt="唤出时只显示一条黑金搜索栏">

</div>

> [!IMPORTANT]
> **笔记仅保留到本次运行结束。** 按 Esc 隐藏面板会保留内容，退出、重载或重启会清空所有玩家和笔记。升级前请先另存重要内容，再从托盘退出旧版。

## 第一次使用

1. 解压 [Windows x64 便携包](https://github.com/unraveltao/Player-Notes/releases/download/v0.1.0-preview.3/Player-Notes-v0.1.0-preview.3-windows-x64.zip)，运行一次 `playernotes.exe`。程序驻留在系统托盘。
2. 左键单击托盘图标，或按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>P</kbd>。升级后会沿用已保存的快捷键。
3. 输入新名字 `RiverFox`，按 <kbd>Enter</kbd> 写下笔记。点勾号暂存后可以接着写，点左箭头返回搜索。
4. 再添加 `Mira`。返回后，Mira 排在 RiverFox 上面。点击卡片上的铅笔即可补写，点金色图钉取消固定。

<p align="center">
  <img src="docs/images/compare.png" width="520" alt="新建 Mira 后返回，Mira 自动固定在 RiverFox 上方">
  <br>
  <sub>Windows 实机截图 · 示例玩家仅用于演示</sub>
</p>

## v0.1.0-preview.3 的变化

**新建后自动固定。** 只要在新建时点击返回，新玩家就会置顶，无需先点勾号。其他卡片保持原顺序。取消固定后仍能搜到笔记，再编辑也不会自动固定。

**英文图标界面。** 悬停查看提示。编辑器的返回箭头保留草稿，叉号撤销进入编辑器或上次暂存以来的修改。点卡片上的 `⋯` 可以改名、清空笔记或删除玩家。改名保留笔记和固定位置，清空保留玩家，删除会同时移除玩家和笔记。清空和删除都需要再次确认。

<p align="center">
  <img src="docs/images/edit.png" width="520" alt="Mira 笔记编辑器，左侧返回，右侧取消和暂存">
</p>

**可拖动的悬浮球。** 适合在游戏中用字母快速唤出搜索。悬浮球默认关闭，单击切换开关，按住可拖动。灰色表示关闭，金色表示监听，金色描边表示面板打开时暂停。红色表示出错，悬停可查看原因。

右键悬浮球，或在托盘菜单选 **Orb letters**。点击键帽，按住一个字母或同时按住多个不同字母，松开即可完成绑定。默认是 `V`。下次启动保留绑定，但监听仍默认关闭。

<p align="center">
  <img src="docs/images/orb-keys.png" width="520" alt="悬浮球快捷键设置示例，同时按 A 和 W 唤出搜索">
</p>

> [!NOTE]
> 开启监听并隐藏面板后，Windows 会分别占用每个绑定字母。例如绑定 `A+W` 时，单按 A 或 W 也会占用该键，只有同时按住才唤出。请避开游戏移动键。要正常打字，点击悬浮球使其变灰，或打开面板。部分游戏可能仍会收到松键事件。

## 搜索和操作

按完整名字、前缀、包含关系依次匹配，同一组内最近编辑的优先。输入 `River,Blue` 可以同时查找两组玩家。切换搜索词时，固定卡片仍然可见。

| 操作 | 效果 |
| --- | --- |
| 空搜索框按 <kbd>↓</kbd> | 查看本次运行的玩家 |
| <kbd>↑</kbd> / <kbd>↓</kbd> 或鼠标悬停 | 切换预览 |
| <kbd>Enter</kbd> 或点击已有玩家 | 固定或取消固定 |
| <kbd>F2</kbd> | 编辑选中的玩家 |
| 直接拖动空搜索框、手柄或卡片标题 | 移动面板 |
| 在文字区按住约 0.2 秒再拖动 | 移动面板，立即划动仍可选字 |
| <kbd>Esc</kbd> | 取消菜单操作或返回，普通状态下隐藏面板 |
| 右键托盘图标 → **Change shortcut** | 更改常规唤出键，也可双击 Ctrl、Alt 或 Shift 绑定 |
| 右键托盘图标 → **Quit** | 退出并清空会话 |

### 复制笔记

空搜索框按 <kbd>↓</kbd>，点击结果下方的 **Copy JSON**。剪贴板会收到本次运行的**所有玩家和草稿**，不受当前筛选限制。复制后可在 PowerShell 中读取：

```powershell
Get-Clipboard -Raw | ConvertFrom-Json | Select-Object name, text
```

`name` 是名字，`text` 是当前内容。可选的 `confirmed` 和 `updatedAt` 分别是最近暂存的内容和 Unix 毫秒时间。剪贴板副本不会跟随后续修改或删除而更新。需要长期保存时，请粘贴到自己的文件中。

## 运行与开发

适用于 Windows x64，需要 Microsoft Edge WebView2 Runtime。预览包未做代码签名，可对照发布页提供的 SHA-256 校验下载文件。

<details>
<summary>从源码构建 Quick Panel</summary>

使用 Node.js 24、Rust stable MSVC、Visual Studio C++ 生成工具和 Windows SDK。以下命令检出与预览包对应的源码。

```powershell
git clone --branch v0.1.0-preview.3 https://github.com/unraveltao/Player-Notes.git
cd Player-Notes
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-msvc"
npm ci
npm run test:frontend
npm run build
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run tauri:build
```

生成文件位于 `src-tauri/target/release/playernotes.exe`。桌面端使用 Tauri 2、Rust 和 React / TypeScript。快捷面板不使用数据库，仓库中的实验工具不能直接读取面板会话。

</details>

[MIT License](LICENSE) · [预览版源码](https://github.com/unraveltao/Player-Notes/tree/v0.1.0-preview.3)
