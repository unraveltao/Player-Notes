# Player Notes 变更记录

## [v0.2.0-preview.1](https://github.com/unraveltao/Player-Notes/releases/tag/v0.2.0-preview.1) · 2026-12-25

- 新增本机 SQLite 持久化。重新启动后保留玩家、长期总结、带时间的观察、草稿和固定顺序。
- 默认输入追加观察。勾号、Ctrl+Enter 和返回可保存，书签编辑总结，时钟查看和修正历史。
- 便携包加入 `pn.exe`，支持 JSON 增删改查、按修订号写入、资料库检查、导入导出和备份。写入直接生效。
- 每日滚动快照和手动备份。桌面与 CLI 同时修改时报告版本冲突。
- **升级变化**：Copy JSON 从旧玩家数组改为完整快照对象。玩家 `text` 现在是观察草稿，已保存内容见 `summary` 和 `observations`。[旧版迁移步骤](docs/DATA.md#legacy)
- 默认分支包含本次完整桌面端与 CLI 源码。旧的审批式 AI 写入设计已由本地直写 CLI 取代。

## [v0.1.0-preview.3](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.3) · 2026-12-25

加入悬浮球字母绑定、细线图标、改名、清空与删除。新建返回时自动置顶，已取消固定的玩家不会因再次编辑而重新固定。

## [v0.1.0-preview.2](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.2) · 2026-12-24

支持长按拖动，暂存后可继续编辑。[历史 Windows CI](https://github.com/unraveltao/Player-Notes/actions/runs/51635162211)

## [v0.1.0-preview.1](https://github.com/unraveltao/Player-Notes/releases/tag/v0.1.0-preview.1) · 2026-12-24

托盘快捷搜索、预览、多人固定对照和自定义快捷键。所有 0.1 预览版都只在内存中保存玩家数据。
