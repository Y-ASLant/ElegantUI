# ElegantUI

ElegantUI 是面向 Rust 桌面应用的 Fluent 风格 GPUI 组件库。普通 `Render` 视图可直接使用输入、导航、对话框、表格、图表、消息和问卷等组件。所有组件共享一套颜色、字体、间距和动效设置。

[组件 API](API.md) · [画廊示例](GALLERY.md) · [GPUI Kit 对照](GPUI_KIT.md) · [组件与交互](PORTING.md) · [视觉回归](VISUAL.md) · [性能测量](PERFORMANCE.md) · [变更记录](CHANGELOG.md)

[English](README.en.md) · [组件参考](docs/components/README.md) · [Fluent 设计规范](DESIGN.md) · [状态矩阵](VISUAL.md#控件状态矩阵)

## 在应用中安装

`0.1.0` 发布到 crates.io 后，在应用目录执行 `cargo add elegant-ui@0.1.0`，或在 `Cargo.toml` 中添加以下依赖。

```toml
[dependencies]
elegant-ui = "0.1.0"
```

Rust 代码中使用 `use elegant_ui::prelude::*;`。默认启用语法高亮。只需要通用控件时可改用 `elegant-ui = { version = "0.1.0", default-features = false }`。从仓库版本迁移请参阅[升级说明](CHANGELOG.md#从源码版本迁移)。

## 快速开始

可从 [GPUI Kit 对照](GPUI_KIT.md) 选择入口。比如 `elegant_ui::component::Button` 提供 Fluent 样式，`elegant_ui::component::button::Button` 则保留 Kit 原生构造器。详见 [75 个模块的属性和事件索引](docs/kit-parity.md)。

使用 Rust stable。在 Windows 上安装 MSVC 和 Windows SDK。使用官方 GPUI Kit 1.2.0，所有依赖来自 crates.io。Windows 上使用系统 SDK 的 FXC 编译随库提供的着色器。详见[渲染配置](VISUAL.md#渲染配置)。在仓库根目录运行以下命令，先试用精简应用，再打开完整画廊。

```powershell
cargo run --locked --no-default-features --example minimal
cargo run --locked --release --example gallery
```

已安装 Mise 时，在仓库根目录运行 `mise build` 构建组件库和 Gallery，或直接用 `mise gallery` 构建并启动。两者默认使用 Release，适合体验高刷动效。调试时可用 `mise dev` 或 `cargo gallery`。运行 `mise tasks` 查看常用任务。贡献说明见源码仓库的 `CONTRIBUTING.md`。

主题接入可运行 `cargo run --locked --example themed`。

### 从模板创建应用

在仓库根目录运行 `cargo new-ui my-app workbench`，然后运行 `cargo run --manifest-path my-app/Cargo.toml`。目标目录必须尚未存在，名称使用英文字母开头的常规 Rust 包名。生成器使用当前 SDK 的本地路径，移动工程后请一起调整依赖路径。

| 模板 | 示例内容 |
| --- | --- |
| `settings` | [轻量表单、通知与输入状态](examples/minimal.rs) |
| `themed` | [主题、配色和密度](examples/themed.rs) |
| `workbench` | [导航、筛选和属性编辑](examples/workbench.rs) |

### 从本地源码接入

如果宿主项目和 ElegantUI 是同级目录，可在宿主的 `Cargo.toml` 加入以下依赖。请按实际目录调整路径。

```toml
[dependencies]
elegant-ui = { path = "../ElegantUI" }
```

[最小应用](examples/minimal.rs) 展示了启动、窗口生命周期、文本状态和通知。使用 `elegant_ui::prelude::*` 导入常用类型。框架类型通过 `kit` 访问，可避免项目混用两套 GPUI 类型。

1. 用 `kit::application().with_assets(Assets)` 注册资源。在启动闭包里调用 `elegant_ui::init(cx)`，之后可用 `set_locale("zh-CN", cx)` 设置界面语言。
2. 用 `kit::open_window` 创建含根插件的窗口，在主窗口构造回调中调用 `elegant_ui::theme::follow_system(window, cx).detach()` 跟随系统。需要固定外观时可直接调用 `elegant_ui::apply(mode, window, cx)`。
3. 把长期状态保存在视图或 `Entity` 中。渲染时传入值，在回调中写回并调用 `cx.notify()`。同级交互控件应使用稳定、唯一的 ID。

```rust
use elegant_ui::prelude::*;

struct Preferences {
    expanded: bool,
}

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Collapsible::new("details")
            .label("更多信息")
            .open(self.expanded)
            .content("这里可以放文字、表单或其他 GPUI 元素。")
            .on_change(cx.listener(|view, next: &bool, _, cx| {
                view.expanded = *next;
                cx.notify();
            }))
    }
}
```

### 功能开关

| 配置 | 适用场景 |
| --- | --- |
| `default-features = false` | 通用桌面应用。保留所有通用控件、主题、交互和绘图能力 |
| `syntax-highlighting` | 通过 Syntect 提供语法高亮。关闭后仍支持文本编辑和差异浏览 |
| `models` | 可选的设备、历史、监控和业务视图，入口为 `elegant_ui::models` |
| `showcase` | 画廊示例宿主与演示状态，会同时启用 `models`；仅用于运行生成代码 |
| `ui-tests` | GPUI 虚拟窗口、输入回放和画廊巡检，仅在开发时使用 |

默认只启用 `syntax-highlighting`。Gallery 自行加载所需的业务演示，`cargo run --example gallery` 仍可运行全部示例，关闭默认功能后也可构建画廊。普通应用直接在 GPUI `Render` 中使用组件即可。已有项目如果依赖专用模型或旧的热力着色规则，请阅读 [迁移说明](API.md#兼容与迁移)。

## 统一组件与样式

通过 `OnChange` 统一绑定值和事件，对应用动作使用 `on_click` 或 `on_submit`。控件尺寸与禁用状态使用 GPUI Kit 的 `Sizable`、`Disableable`。分段、侧栏、手风琴和面包屑都支持单项追加与批量传入。

[Fluent 设计参数](src/design.rs) 集中提供尺寸、间距、文字、阴影和动效时长。颜色取自 [主题资源](resources/theme.json)，深浅色使用同一组语义角色。[API 指南](API.md#公共接口约定) 给出了回调类型、主题和语言切换的用法。

## 探索画廊

运行 `cargo run --locked --example export_review` 体验[导出预览](examples/export_review.rs)。在格式框输入「位图」筛选 PNG 和 WebP，选择缩放倍数后点击「检查设置」。取消会保留选择，确认才更新预设。示例只操作窗口内的状态。

[Gallery](GALLERY.md) 按 14 类组织 216 个交互示例，另有 143 个可搜索的图标名称。示例数量包括控件变体和组合案例。[组件对照表](GPUI_KIT.md) 按官方模块列出封装、直接复用的类型及各自的示例入口。

| 想体验的功能 | 推荐入口 |
| --- | --- |
| 导航、链接、状态栏、附件、复制 | [通用控件](examples/gallery/general.rs) 和 [消息与协作](examples/gallery/communication.rs) |
| 应用内通知、多方向抽屉、分组搜索、设置页、表格委托 | [集成示例](examples/gallery/integrations.rs) |
| 输入校验、快捷键、选择器、拖拽 | [表单](examples/gallery/essentials.rs)、[输入与手势](examples/gallery/inputs.rs)、[布局和列表](examples/gallery/controls.rs) |
| 停靠、编辑器、补丁对比、命令面板、网格、富文本、图表、轮播 | [高级组件](examples/gallery/advanced.rs) |
| 三级菜单、弹窗、遮罩和返回焦点 | [菜单与弹层](examples/gallery/layers.rs) |
| 数据量、滚动和内存 | [性能示例](examples/gallery/api.rs) 和 [测量方法](PERFORMANCE.md) |

- 在“全部组件”按 `Ctrl+F` 或 `Ctrl+K` 搜索中文名称、英文标识或说明。点击卡片标题查看可操作的详情和对应 Rust 渲染函数。按 `Esc` 关闭当前层或返回目录。
- 点击图标名、复制按钮或“复制代码”会写入系统剪贴板。语音示例注入本地模拟输入和识别器，附件只切换本地状态。系统菜单调用平台菜单，选择结果仅改变示例排序。画廊不会采集进程数据、执行任务或修改系统托盘。
- 侧栏底部显示屏幕刷新率、绘制 FPS、平均绘制耗时和估算掉帧率。静止时显示空闲。统计口径与实窗检查命令见[帧调度验证](PERFORMANCE.md#全局帧调度)。

### 配置组件和复制 Rust 代码

点击卡片标题，选择右上角“配置组件”。216 个示例都能修改最大宽度、内边距、水平对齐、边框和强调底色。修改会立即反映在预览和 Rust 代码中。点击“复制代码”获取当前程序。“重置”恢复默认配置，“返回原示例”退出配置并丢弃本次修改。

- 52 个示例直接生成 SDK 程序。其余 164 项复用随库分发的演示状态，启用 `showcase` 后即可使用。每份代码都有 `main`，复制到应用的 `src/main.rs` 后用 `cargo run` 运行。常规应用无需启用 `showcase`，这个功能会额外编译画廊宿主和业务适配模块。
- “按钮状态”可预览悬停、按下、焦点和禁用效果。其他组件按各自支持的属性提供选项。
- 在“设置 → 开发工具”中开启“开发者模式”后，点击配置面板的“事件”可查看最近 40 条属性、输入和指针事件。日志仅保存在内存中，关闭开发者模式或退出配置时清空。
- 生成的代码由只读 Rust 编辑器显示，默认启用语法高亮。复制完整程序时应保留导入、闭包和状态初始化。

- 原示例模式保留最初的渲染函数，可能引用 Gallery 的内部类型。macOS 上用 Command 键替代目录快捷键的 Ctrl。

### 画廊设置

点击侧栏底部的“设置”或按 `Ctrl+,`。在设置页使用 `Ctrl+F` 搜索设置。按 `Esc` 先清空查询，再返回刚才的分类或示例。

| 分组 | 可以调整的内容 |
| --- | --- |
| 外观 | 颜色模式、窗口材质、系统强调色、帧率显示、窗口预设、标题栏、侧栏、内容区与详情分栏 |
| 字体 | 分别搜索、预览和应用界面字体与等宽字体，调整 12 至 16 px 的基础字号。可单独恢复某种字体 |
| 主题与布局 | 强调色、密度、圆角、间距、字重、行高、描边、阴影、不透明度、高对比度、导入与导出 JSON 主题 |
| 动画 | 主窗口的系统过渡、播放速度、全局帧率、界面动画开关、页面切换、图标反馈、平滑滚动、时序曲线动画 |
| 渲染 | Windows 下可切换硬件加速和软件渲染，并指定显卡或自动选择 |
| 开发工具 | 开发者模式，默认关闭。开启后可在配置组件时查看事件日志 |

“设置 → 外观”提供卡片式（默认）、分隔式和一体式。三种预设的标题栏默认均为 36 px。搜索框位于下方的页面工具栏。左上角的按钮可收起或展开侧栏，右上角的主题按钮可切换深浅色。Windows 上可独立选择实色、云母、云母 Alt 或亚克力。

可以分别指定标题栏样式、高度与分隔线，侧栏布局与边框，以及内容区底色、外边距、圆角与边框。手动设置跨预设保留，选择“跟随样式”或点击开关旁的重置按钮可取消覆盖。开启“详情分栏”后，可拖动预览与 Rust 代码之间的分隔条，窄窗口会自动上下排列。设置立即生效并自动保存。要在独立窗口中试用预设，打开“窗口标题栏”示例。详见 [WindowFrame](API.md#窗口外观)。

在设置页搜索“帧率”可以切换自动、节能（30 FPS）、均衡（60 FPS）、流畅（120 FPS）和自定义（10 至 1000 FPS）。默认跟随窗口所在屏幕。图表可独立选择跟随全局、限制到 60 FPS 或关闭。鼠标与键盘输入保持即时响应。

Windows 设置保存在 `%APPDATA%\ElegantUI\gallery.json`。macOS 使用 `~/Library/Application Support/ElegantUI/gallery.json`。Linux 使用 `$XDG_CONFIG_HOME/ElegantUI/gallery.json`，未设置时使用 `~/.config/ElegantUI/gallery.json`。主题按钮和命令面板使用同一份偏好。页面右上角可恢复默认。如需临时使用默认值，运行 `cargo run --locked --example gallery -- --defaults`，本次运行不读写设置文件。

实现见[设置页](examples/gallery/settings_page.rs)与[偏好存储](examples/gallery/preferences.rs)。普通应用可按 [API 指南](API.md#字体和动效偏好) 使用相同控件，配置文件位置由应用自行决定。

### 动效实验室

设置页搜索“动效实验室”即可选择曲线、单步前进或后退、慢放和重置。性能采样按需读取当前进程。接口见 `animation::Track`、`Curve`、`Spring`，表格压力测试结果见[性能记录](PERFORMANCE.md)。

## 验证

```powershell
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --no-default-features --features ui-tests --all-targets
cargo test --locked --doc
cargo doc --locked --no-deps --lib
```

在 Windows 上重新链接前请关闭正在运行的 Gallery。运行以下命令可重放交互、检查显示和更新索引。

```powershell
cargo test --locked --features ui-tests --example gallery branches:: -- --nocapture
cargo test --locked --features ui-tests --example gallery motion_sweep -- --nocapture
cargo run --locked --features ui-tests --example gallery -- --motion-tour
cargo run --locked --example gallery -- --index | Set-Content -Encoding utf8 GALLERY.md
```

前两条命令使用 GPUI 测试窗口。第三条在可见窗口中逐项检查入场和悬停绘制，结束后自动关闭。最后一条使用 PowerShell 7 生成 Markdown。变更示例后应同时检查 [GPUI Kit 对照表](GPUI_KIT.md) 中的源码链接。

实窗截图回归需要可用的桌面和图形设备。运行 `mise visual` 检查网格、列表和多 DPI 详情页。原始 PNG、`index.json`、`cards.json` 和 `differences.txt` 保存在 `target/visual/` 下。更新基准前请阅读[视觉回归说明](VISUAL.md)。

## 来源与许可

本仓库采用 [MIT](LICENSE)。来源、修改范围和第三方声明见 [NOTICE](NOTICE.md)。
