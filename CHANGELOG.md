# ElegantUI 变更记录

本文件记录使用者可见的变化和升级步骤。版本号与 [Cargo.toml](Cargo.toml) 保持一致。

## 0.1.0（未发布）

首个计划发布到 crates.io 的版本。使用 Rust 2024 版次和 GPUI Kit 1.2.0，采用 MIT 许可证。第三方声明见 [NOTICE.md](NOTICE.md)。

- 提供 Fluent 风格控件、表单、弹层、布局、表格与图表，并保留 [Kit 原生入口](GPUI_KIT.md)。[组件索引](docs/components/README.md)列出构造方法、状态与可运行示例。
- 支持动态行高、富文本测量、手风琴条目的无障碍标识、散点图和径向条形图。流程步骤用 `StepIndicator`，数值步进用 `Stepper`。
- 修复高对比度下输入框和按钮组的状态辨识、深色附件错误文字、RTL 图文顺序以及徽标遮挡。
- Gallery 复用静态侧栏布局。`TimePlot` 简化近似共线的连续实线路径，保留原始数据供指针读取。详见[均衡档复测](PERFORMANCE.md#连续图表均衡档专项复测)。
- 主题支持字号、密度、间距、动效和窗口外观。自定义配置参阅[设计规范](DESIGN.md)。

### 从源码版本迁移

1. 发布后将应用中的本地路径依赖改为 `elegant-ui = "0.1.0"`，保留实际需要的功能开关。若应用直接依赖 GPUI Kit，请用 `cargo tree -d` 排查重复版本，优先从 `elegant_ui::kit` 访问框架类型。
2. 新建视图可直接导入 `elegant_ui::prelude::*`。主题配置从 `ThemeStyle::default()` 开始，公开的非穷尽结构体使用构造器或默认值初始化。
3. 选择控件使用稳定键。命令面板的高亮变化在 `on_change` 处理，执行操作在 `on_confirm` 处理。复核已有的受控回调与焦点行为。
4. 检查 [API 迁移说明](API.md#兼容与迁移)，运行宿主测试并核对浅色、深色与高对比度主题。
