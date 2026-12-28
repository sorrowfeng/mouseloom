# 第三方致谢与许可

Mouseloom 自身代码以 [MIT License](LICENSE) 开源。下面是随源码或发布包一同使用的第三方项目与资产说明。

## 直接依赖与界面组件

| 项目 | 用途 | 许可 | 链接 |
| --- | --- | --- | --- |
| GPUI / GPUI Kit / GPUI Base / GPUI Component / GPUI Kit Assets | UI 渲染、组件、主题、图标与 Root 覆盖层 | Apache-2.0（GPUI Kit 生态） | [gpui.rs](https://gpui.rs/) · [GPUI Kit](https://gpui-kit.com) |
| still-gpui | 界面架构与视觉语言的主要参考；Still 主题 token 被改编为 Mouseloom Light / Dark | MIT | [sorrowfeng/still-gpui](https://github.com/sorrowfeng/still-gpui) |
| Lucide | GPUI Kit 资产中使用的图标集 | ISC（详见 [licenses/Lucide-ISC.txt](licenses/Lucide-ISC.txt)） | [lucide.dev](https://lucide.dev) |
| LinearMouse | 产品思路与功能优先级的灵感来源；本项目不包含其代码 | MIT | [linearmouse/linearmouse](https://github.com/linearmouse/linearmouse) |
| tray-icon（含依赖 muda） | Windows 任务栏通知区域图标与鼠标事件；快捷菜单本身由 Mouseloom 用 GPUI 自绘 | MIT OR Apache-2.0 | [tauri-apps/tray-icon](https://github.com/tauri-apps/tray-icon) |

GPUI 与 GPUI Kit 系列使用 Apache License 2.0，许可全文见 [licenses/Apache-2.0.txt](licenses/Apache-2.0.txt)。其余 Rust 依赖的许可信息可从 `Cargo.lock` 对应的 crate 元数据中查看。

## 主题来源说明

`themes/mouseloom.json` 的 token 结构、浅色/深色色彩数值和整体视觉方向改编自 still-gpui 的 `themes/still.json`：

```text
still-gpui
Copyright (c) 2026 sorrowfeng
MIT License — https://github.com/sorrowfeng/still-gpui
```

完整的 MIT 许可文本见 [licenses/still-gpui-MIT.txt](licenses/still-gpui-MIT.txt)。Mouseloom 的修改包括：将主题名称改为 “Mouseloom Light / Dark”、调整主题元数据，并在 Mouseloom 自己的界面中按语义 token 使用这些颜色。Still 的配色方向受到 [Flexoki](https://github.com/kepano/flexoki) 启发。

## 本项目原创内容

- 应用图标（`crates/mouseloom-app/assets/mouseloom.ico`、`mouseloom-icon.png`）由 `scripts/make_icon.py` 生成，属于本项目原创内容。
- 鼠标钩子、输入合成、配置模型、界面布局与文档为本项目贡献者编写，除非另有说明，均以 MIT License 授权。

## 许可文本

- [licenses/Apache-2.0.txt](licenses/Apache-2.0.txt) — GPUI 生态
- [licenses/still-gpui-MIT.txt](licenses/still-gpui-MIT.txt) — still-gpui 主题与界面参考
- [licenses/Lucide-ISC.txt](licenses/Lucide-ISC.txt) — Lucide 图标
- [LICENSE](LICENSE) — Mouseloom 自身

如你发现遗漏或归属不准确，欢迎提出 issue 或直接提交修正。
