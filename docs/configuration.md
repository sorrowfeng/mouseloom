# 配置参考

Mouseloom 的配置是一份 UTF-8 JSON 文件。

| 平台 | 默认路径 |
| --- | --- |
| Windows 10/11 | `%APPDATA%\Mouseloom\config.json` |

可以用 `--config <路径>` 覆盖。推荐通过界面修改；手动编辑后请重启 Mouseloom。每次保存都会规范化字段并以原子方式替换文件。

## 顶层结构

```json
{
  "version": 1,
  "enabled": true,
  "settings": { "scrolling": {}, "buttons": {} },
  "profiles": []
}
```

| 字段 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `version` | 整数 | `1` | 配置格式版本。当前仅支持 `1`；大于 `1` 会拒绝加载并备份原文件。 |
| `enabled` | 布尔 | `true` | 总开关。为 `false` 时所有滚轮和按键事件原样放行；已有规则保留。 |
| `settings` | 对象 | 见下 | 全局默认鼠标设置，也是应用场景创建时的复制来源。 |
| `profiles` | 数组 | `[]` | 应用场景列表。数组顺序有意义：靠后的匹配场景优先。 |

不认识的字段会被忽略（不会报错）；保存时只写回当前版本认识的字段。所有嵌套对象都使用默认值填充缺省字段。

## `settings`

```json
{
  "scrolling": {
    "reverse_vertical": false,
    "reverse_horizontal": false,
    "speed": 1.0
  },
  "buttons": {
    "middle": "default",
    "back": "default",
    "forward": "default"
  }
}
```

### `scrolling`

| 字段 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `reverse_vertical` | 布尔 | `false` | 反转垂直滚轮（`WM_MOUSEWHEEL`）。 |
| `reverse_horizontal` | 布尔 | `false` | 反转水平滚动（`WM_MOUSEHWHEEL`，如倾斜滚轮）。 |
| `speed` | 浮点数 | `1.0` | 滚轮倍率，允许范围 **0.25–3.0**。越界值会被夹到范围内，非有限值回退到 `1.0`，保留两位小数。界面提供 0.5/0.75/1/1.25/1.5/2/3 预设与 0.05 步进的微调。 |

速度按每个原始增量成比例缩放，并把小数部分保留在下一次同轴事件中。例如原始增量 15、速度 0.75× 时，连续四次的输出是 11、11、11、12，总和 45，等于 60 × 0.75。垂直和水平轴的余量互不影响。每次配置更新（包括暂停/恢复、切换任何设置）都会把余量清零。

当速度 1.0 且该轴没有反转时，事件直接放行，不做合成。凡是修改了增量的事件都由工作线程用 `SendInput` 合成替换事件。

### `buttons`

三个字段分别对应：

| 字段 | 物理来源 | 说明 |
| --- | --- | --- |
| `middle` | `WM_MBUTTONDOWN` / `WM_MBUTTONUP` | 滚轮中键。 |
| `back` | `WM_XBUTTONDOWN` / `WM_XBUTTONUP`，`XBUTTON1` | 鼠标后退侧键。 |
| `forward` | `WM_XBUTTONDOWN` / `WM_XBUTTONUP`，`XBUTTON2` | 鼠标前进侧键。 |

鼠标左键和右键**不可配置**，也不会被拦截。每个字段的值为下表中的动作字符串。全部动作都可以映射到任意一个可定制按键，包括把“中键”映射成“鼠标中键”（相当于不改，但会多走一次合成路径，建议直接用 `default`）。

#### 鼠标按键类

| 值 | 界面名称 | 行为 |
| --- | --- | --- |
| `default` | 保持默认 | 不拦截，保留原始功能。 |
| `disabled` | 禁用此键 | 吞掉按下与抬起，不发送任何事件。 |
| `left_click` | 鼠标左键 | 按下发左键按下，抬起发左键抬起。 |
| `right_click` | 鼠标右键 | 同上，右键。 |
| `middle_click` | 鼠标中键 | 同上，中键。 |
| `back` | 后退 | 发 XBUTTON1 的按下/抬起。 |
| `forward` | 前进 | 发 XBUTTON2 的按下/抬起。 |

这些动作完整保留物理按键的按住时间：按住映射后的鼠标键期间，目标程序看到的是持续的按下状态；物理按键抬起时，合成的抬起事件也会发出。即使中途暂停规则或切换了前台场景，抬起也会按按下时记录的动作补齐。

#### 编辑快捷键

| 值 | 界面名称 | 快捷键 |
| --- | --- | --- |
| `copy` | 复制 | `Ctrl + C` |
| `paste` | 粘贴 | `Ctrl + V` |
| `cut` | 剪切 | `Ctrl + X` |
| `undo` | 撤销 | `Ctrl + Z` |
| `redo` | 重做 | `Ctrl + Y` |
| `find` | 查找 | `Ctrl + F` |

#### 标签页快捷键

| 值 | 界面名称 | 快捷键 |
| --- | --- | --- |
| `new_tab` | 新建标签页 | `Ctrl + T` |
| `close_tab` | 关闭标签页 | `Ctrl + W` |
| `reopen_tab` | 恢复关闭的标签页 | `Ctrl + Shift + T` |
| `next_tab` | 下一个标签页 | `Ctrl + Tab` |
| `previous_tab` | 上一个标签页 | `Ctrl + Shift + Tab` |

#### 媒体键

| 值 | 界面名称 | 虚拟键 |
| --- | --- | --- |
| `volume_up` | 音量加 | `VK_VOLUME_UP` |
| `volume_down` | 音量减 | `VK_VOLUME_DOWN` |
| `toggle_mute` | 静音 / 取消静音 | `VK_VOLUME_MUTE` |
| `play_pause` | 播放 / 暂停 | `VK_MEDIA_PLAY_PAUSE` |
| `next_track` | 下一曲 | `VK_MEDIA_NEXT_TRACK` |
| `previous_track` | 上一曲 | `VK_MEDIA_PREV_TRACK` |

快捷键/媒体动作在**按下时触发一次**，不会因为按住而重复。它们由输入合成线程通过 `SendInput` 发送虚拟键：修饰键依次按下，主键按下后抬起，再逆序释放修饰键。仅支持标准 Windows 虚拟键，不能自定义任意按键序列或宏。

## `profiles`

```json
{
  "id": "chrome-demo",
  "name": "Chrome",
  "apps": ["chrome.exe"],
  "settings": {
    "scrolling": {
      "reverse_vertical": true,
      "reverse_horizontal": false,
      "speed": 1.0
    },
    "buttons": {
      "middle": "paste",
      "back": "default",
      "forward": "default"
    }
  }
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | 字符串 | 唯一标识，用于 UI 选中和删除。界面创建时生成 UUID；校验时，空 ID 或重复 ID 会被重新分配 UUID。 |
| `name` | 字符串 | 展示名称；空名称会回退为第一个应用的 exe 名。 |
| `apps` | 字符串数组 | 用于匹配前台进程可执行文件名的模式。校验时只取文件名（去掉路径）、转小写、去首尾空白、去重，并剔除空项。没有任何应用的模式会使整个场景被丢弃，日志中不会保留空场景。 |
| `settings` | 对象 | 与全局 `settings` 同构的**完整**设置。不能只写一部分来“继承”全局；缺失的字段会取默认值（`speed: 1.0`，其余见上）。 |

### 匹配规则

- 规则基于前台窗口进程的**可执行文件名**，不读取应用标题、不做路径前缀匹配、不支持通配符或正则。
- 匹配时把配置项和前台 exe 名都取 basename 并转 ASCII 小写；因此 `C:\Program Files\Google\Chrome\chrome.exe` 与 `chrome.exe` 等价，`Chrome.EXE` 也能匹配。
- `code.exe` 不会匹配 `code_helper.exe`：这是精确 basename 比较，不是子串。
- 按数组顺序，从后往前找第一个匹配的场景；只有最新匹配的场景生效。**不做 LinearMouse 式的多场景合并**。
- 早先版本的 UI 会阻止添加同一 exe 的第二个场景；手动编辑可以写出重叠的 `apps`，此时后一个生效。
- 场景在其应用位于前台时生效；其他时间使用全局 `settings`。前台进程无法查询（例如权限不足）时也回退全局。

### 创建、同步与删除

- 界面从当前可见窗口枚举出的运行应用里选择一个，利用全局设置的值创建新场景，并立即保存。
- 修改全局设置不会自动回溯已有场景。在滚轮或按键页选中某个场景后，可以点“同步当前全局设置”，把全局的完整设置复制进该场景。
- 删除场景只影响该 exe 的后续匹配；如果当前正在编辑被删除的场景，编辑目标会切回全局。
- 恢复默认设置会清空全部场景并把全局设置重置为默认值。

## 完整示例

```json
{
  "version": 1,
  "enabled": true,
  "settings": {
    "scrolling": {
      "reverse_vertical": true,
      "reverse_horizontal": false,
      "speed": 1.25
    },
    "buttons": {
      "middle": "paste",
      "back": "copy",
      "forward": "default"
    }
  },
  "profiles": [
    {
      "id": "chrome-demo",
      "name": "Chrome",
      "apps": ["chrome.exe"],
      "settings": {
        "scrolling": {
          "reverse_vertical": true,
          "reverse_horizontal": false,
          "speed": 1.0
        },
        "buttons": {
          "middle": "paste",
          "back": "default",
          "forward": "default"
        }
      }
    },
    {
      "id": "vscode-demo",
      "name": "VS Code",
      "apps": ["code.exe"],
      "settings": {
        "scrolling": {
          "reverse_vertical": false,
          "reverse_horizontal": true,
          "speed": 1.25
        },
        "buttons": {
          "middle": "find",
          "back": "copy",
          "forward": "play_pause"
        }
      }
    }
  ]
}
```

## 错误与恢复

- **JSON 语法错误、字段类型错误、版本大于 1**：启动时把原文件复制到同目录 `config.backup-<unix秒>.json`（重名时加 `-1`、`-2` 等后缀），随后写入默认配置，并在界面顶部显示提示和备份路径。
- **备份失败**：保留原文件不覆盖，仅以内存中的默认配置运行；界面同样提示。
- **保存失败**：界面顶部显示错误横幅；本次会话中的修改仍然会立即应用到鼠标引擎，但不会写入磁盘。
- **保存是原子的**：先写同目录 `config.json.tmp`，再重命名替换目标文件。你不需要手动避免读到半截 JSON。
- **手动编辑后**：请退出并重启 Mouseloom。当前版本不监视配置文件的外部改动，界面中的修改会覆盖手动写入的磁盘内容。

