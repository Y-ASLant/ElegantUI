# 变更记录

## 0.1.0（未发布）

首个计划发布到 crates.io 的版本，基于 GPUI Kit 1.2.0。

- 提供 [Fluent 组件](docs/components/README.md)、[主题配置](DESIGN.md)和 [Kit 原生入口](GPUI_KIT.md)。
- 新增动态选项行高、富文本测量、手风琴条目无障碍标识、散点图和径向条形图。
- 改善高对比度下的控件状态和深色主题下的错误提示，修复 RTL 图文顺序与徽标遮挡。
- 窗口默认实色，保留已保存的材质。深浅主题采用 [WinUI 默认画刷](DESIGN.md#系统材质的分层)，卡片式布局移除默认整页底色与外框。
- 修复 Windows 间接显示设备导致渲染 GPU 重复列出的问题。
- Gallery 复用侧栏布局，`TimePlot` 减少实线绘制顶点并保留原始读数。见[性能复测](PERFORMANCE.md#连续图表均衡档专项复测)。

### 从源码版本迁移

发布后将路径依赖改为 `elegant-ui = "0.1.0"`，保留所需的[功能开关](API.md#功能开关)。优先通过 `elegant_ui::kit` 使用框架类型，必要时用 `cargo tree -d` 排查重复版本。

按 [API 迁移说明](API.md#兼容与迁移)检查结构体构造、选择键和回调。流程步骤用 `StepIndicator`，数值步进用 `Stepper`。命令高亮变化用 `on_change`，确认执行用 `on_confirm`。
