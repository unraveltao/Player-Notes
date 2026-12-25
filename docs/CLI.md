# pn.exe · 本地命令手册

与 `playernotes.exe` 使用同一个 Windows 用户目录，桌面程序关闭时也能运行。直接从便携包目录调用，无需注册服务、配置 API Key 或启动 MCP。桌面端首次启动、首次写入或导入会建库。只读命令不会创建空库。

## 先跑通一次

在解压目录打开 **PowerShell 7.3+**。以下示例用一个新的临时目录，退出此段后恢复原环境变量。测试文件留在打印出的路径，方便检查。

```powershell
$original = $env:PLAYER_NOTES_HOME
try {
    $env:PLAYER_NOTES_HOME = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
    $env:PLAYER_NOTES_HOME
    $p = (.\pn.exe players add Mira "偏保守" | ConvertFrom-Json).player
    $key = "id:$($p.id)"
    .\pn.exe players pin $key
    $o = (.\pn.exe observations add $key "河牌跟注" | ConvertFrom-Json).observation
    .\pn.exe observations update $key $o.id "河牌跟了小注"
    .\pn.exe players rename $key "Mira Lee"
    .\pn.exe players summary $key "面对小注时跟注较多"
    .\pn.exe players search "小注"
    .\pn.exe observations get $key $o.id
    .\pn.exe backup
    .\pn.exe observations delete $key $o.id
    .\pn.exe players delete $key
    .\pn.exe stats
} finally {
    $env:PLAYER_NOTES_HOME = $original
}
```

最后的 `stats` 应显示 `players`、`observations`、`pins` 均为 0。真实使用时去掉测试目录设置。**所有写入立即生效，不弹确认框。** 批量修改前先 `backup`。外部工具有权运行该程序就可以改写资料库。

## 命令速查

`P` 表示玩家名字或 `id:玩家ID`。姓名查找忽略大小写，字面名字以 `id:` 或 `name:` 开头时使用 `name:原名`。名字最多 80 个 UTF-16 单元，不能重复、为空或包含换行和 `,，、`。`O` 是该玩家的观察 ID，原样传入，不加前缀。带空格的参数请加引号。

| 在 `.\pn.exe` 后输入 | 结果或作用 |
| --- | --- |
| `--help` | JSON 字段 `usage` |
| `players list` | 全部玩家和有序 `pins` 名字数组，包含草稿 |
| `players search 关键词` | 名字、已保存总结、已保存观察中的子串，不搜草稿 |
| `players get P` | `player` 和 `pinned` |
| `players add 名字 [总结]` | 创建并返回 `player`，CLI 新建默认不固定 |
| `players rename P 新名` | 保留玩家 ID、笔记和固定顺序 |
| `players summary P 文本` | 替换长期总结，传空字符串可清空。已有总结草稿独立保留 |
| `players pin P` / `players unpin P` | 置顶 / 取消固定 |
| `players delete P` | 删除玩家、所有观察、草稿和固定项，返回 `deleted` ID |
| `observations list P` | `observations` 数组，新增记录在前 |
| `observations get P O` | 返回单条 `observation` |
| `observations add P 文本` | 追加非空观察，返回带 ID 的 `observation` |
| `observations update P O 文本` | 修正原文，保留 ID、创建时间和位置 |
| `observations delete P O` | 删除一条，返回 `deleted` ID。若正编辑此条，则保留输入作为独立草稿 |
| `stats` / `doctor` | 数量统计 / SQLite 快速检查及应用数据校验 |
| `export` | 输出完整快照 JSON，含草稿和固定顺序 |
| `backup` | 写一份手动快照，返回 `path` |
| `import 文件 [旧版固定列表文件]` | 只导入空库，返回 `imported` 数量。详见[数据手册](DATA.md) |

## 返回值与调用约定

每次启动只执行一条命令。成功退出码 0，stdout 为一行 UTF-8 JSON。失败退出码 1，stderr 为 `{"error":"…"}`。例如找不到玩家时返回 `{"error":"Player not found"}`。默认就是 JSON，可在命令前写 `--json`。除帮助和备份外，成功结果包含整个资料库的 `revision`。

```json
{"player":{"id":"demo01","name":"Mira","summary":"偏保守","text":"","observations":[{"id":"obs01","text":"河牌跟注","createdAt":1735689600000,"updatedAt":1735689600000}],"createdAt":1735689500000,"updatedAt":1735689600000},"pinned":true,"revision":3}
```

`text` 在玩家对象中表示**尚未提交的观察输入**，在观察对象中才是记录原文。可选 `summaryDraft` 和 `editingId` 分别表示未提交的总结和正在修改的观察。时间为 Unix 毫秒。需要分析已保存内容时读取 `summary` 和 `observations`。改名前后用同一 ID 引用，勿按列表位置更新。

## AI 或 Python 脚本示例

在解压目录运行。下面读取指定玩家，并把整理好的多行总结写回。把示例总结换成实际整理结果。`--stdin` 把完整标准输入作为最后一个参数，包含末尾换行。避免经过 shell 拼接笔记文本。使用 Python 3 标准库即可。

```python
import json
import subprocess
from pathlib import Path

exe = Path("pn.exe").resolve()

def pn(*args, body=None):
    cmd = [str(exe), *args]
    data = None if body is None else body.encode("utf-8")
    r = subprocess.run(cmd, input=data, capture_output=True)
    if r.returncode:
        raise RuntimeError(json.loads(r.stderr)["error"])
    return json.loads(r.stdout)

current = pn("players", "get", "Mira")
player = current["player"]
if "summaryDraft" in player:
    raise RuntimeError("已有总结草稿，请先处理草稿")
summary = "河牌倾向跟小注。\n大注样本不足。"
result = pn("--if-revision", str(current["revision"]), "--stdin",
            "players", "summary", "id:" + player["id"], body=summary)
print(result["revision"])
```

- 参数顺序为 `pn [--json] [--if-revision N] [--stdin] 命令 …`。`--stdin` 要放在其他选项之后。Windows PowerShell 5.1 可能改变输出编码或吞掉空参数，推荐 Python 或 PowerShell 7.3+。
- `--if-revision` 可选，检查全库版本。发生 `CONFLICT` 时重新读取数据并重新计算。返回状态不明时先查询，直接重试 `add` 可能重复追加。多条 CLI 命令不构成一个事务。
- 桌面端在非编辑、无菜单、无待写入数据时约每 1.5 秒刷新，也会在获得焦点时检查。桌面提示冲突时参阅[恢复步骤](DATA.md#conflict)。
