# 使用 Gallery

在源码仓库运行 `mise gallery` 或 `cargo run --locked --release --example gallery`。可按[示例索引](../GALLERY.md)查找源文件。

## 配置组件并复制代码

1. 按 `Ctrl+F` 或 `Ctrl+K` 搜索中文名称或英文标识。macOS 使用 Command 键。
2. 点击卡片标题，再选“配置组件”。调整属性后可同时查看预览和 Rust 代码。“重置”恢复默认值，“返回原示例”丢弃更改。
3. 点击“复制代码”，将完整程序粘贴到应用的 `src/main.rs`，运行 `cargo run`。若代码引用 `elegant_ui::showcase`，在依赖中加入 `features = ["showcase"]`。原示例的渲染函数可能依赖画廊内部状态。

在“设置 → 开发工具”开启开发者模式后，配置面板的“事件”页会显示最近 40 条事件。退出配置或关闭开发者模式会清空记录。

## 调整外观与动效

按 `Ctrl+,` 打开设置，按 `Ctrl+F` 搜索设置项。`Esc` 先清空搜索，再返回上一页。

| 搜索词 | 用途 |
| --- | --- |
| 窗口材质 | 默认实色。云母和云母 Alt 取色于壁纸，亚克力模糊窗口背后的内容。关闭系统透明效果时临时使用实色，恢复后沿用原来的选择 |
| 窗口样式 | 卡片式默认让卡片之间露出窗口背景。手动设置过内容区时，选择“跟随样式”可恢复[窗口预设](../API.md#窗口外观) |
| 详情分栏 | 并排显示预览和代码，拖动分隔条调整宽度。窄窗口自动改为上下排列 |
| 字体 | 预览界面字体和等宽字体，调整字号 |
| 帧率 | 设置全局上限和图表刷新策略。侧栏指标见[帧调度说明](../PERFORMANCE.md#全局帧调度) |
| 动效实验室 | 选择曲线，慢放或逐帧检查动画 |
| 硬件加速 | 在 Windows 上[切换渲染设备](../VISUAL.md#渲染配置) |

## 恢复默认设置

设置会自动保存。要临时跳过读写，运行 `mise gallery -- --defaults` 或 `cargo run --locked --example gallery -- --defaults`。点击设置页右上角的“恢复默认”可重置设置，保留收藏和示例内容。

- Windows 使用 `%APPDATA%\ElegantUI\gallery.json`。
- macOS 使用 `~/Library/Application Support/ElegantUI/gallery.json`。
- Linux 使用 `$XDG_CONFIG_HOME/ElegantUI/gallery.json`，未设置时使用 `~/.config/ElegantUI/gallery.json`。
