# ElegantUI 组件接口

[组件索引](docs/components/README.md) · [默认值与尺寸](docs/defaults.md) · [GPUI Kit 入口](GPUI_KIT.md) · [标准组件接入](docs/kit-guide.md) · [兼容与迁移](#兼容与迁移)

公开接口按[十二项质量标准](QUALITY.md)中的 API 设计、组件可组合性、功能正确性与长期可维护性验收。

## 组合、输入与辅助功能

- [配置面板](docs/gallery-guide.md)按类型显示构造参数、公开方法和扩展特征。选择组合子项后按稳定键编辑。面板与导出的片段共用构建参数，复制接入示例可得到独立的 Rust 函数。
- `Select` 的高亮和确认分开处理。普通列表把当前候选报告为活动后代。搜索列表保留输入焦点，用状态区域报告键盘高亮。没有正在组字的文本时，`Esc` 关闭列表并恢复触发器焦点，取消时不提交新键。自定义行使用 `aria_position_in_set` 时从零计数，`base::Tab::set_position` 从一计数。
- `Surface::select` 将焦点保留在触发器，向辅助工具提供当前值和展开状态。键盘移动单独报告高亮。常规下拉框打开后，触发器被禁用、移除或选项快照失效时自动撤销。异步重列用 `select_relisted` 和 `OpenSelect::relist`。手动 `open_select` 的弹层由宿主管理。
- `Surface::focus_for` 在挂载期间复用焦点。每次构建控件都按稳定键请求句柄。需要跨卸载保留焦点身份时，由宿主持有 `FocusHandle`。
- 输入法组字时，Enter 不提交表单、自动补全候选或单元格。Esc 取消标记文本并保留已输入的前缀。
- `AutoComplete` 在下方空间不足且上方空间更大时向上展开。菜单限高后可滚动，键盘移动会让活动候选进入可见区域。
- `Grid::selected()` 返回仍存在的选中键，包含临时筛选隐藏或折叠的记录。删除记录或移除其祖先时同步清理失效键，选择发生变化时发送一次 `GridEvent::Selection`。`export_tsv(true)` 只导出可见的选中行。
- `Grid::set_selected_key(Some(key), cx)` 按当前可见行恢复单选和键盘锚点，不滚动、不回发选择事件。键不存在或已过滤时返回 `false` 并保留原选择。传 `None` 清空。切页或拒绝离开时由宿主以已确认的业务 ID 同步。
- `gesture::grip` 从手柄内捕获鼠标与触摸。释放后提交，丢失按压、`Esc` 和触摸取消走 `Phase::Cancel`。表格列宽恢复时不发送 `GridEvent::ColumnsChanged`。`gesture::split` 支持 Tab 聚焦和左右方向键，按住 Shift 微调。
- [文档设置示例](examples/accessibility.rs)演示输入实体、只在确认后提交、状态播报与键盘调整窗格。查看[平台验证记录](docs/accessibility.md)。

## 公共接口约定

[最小应用](examples/minimal.rs)使用 `ElegantApp` 自动注册资源、设置窗口与主题并在最后一个窗口关闭时退出。默认跟随系统，`theme(ThemeMode::Dark)` 可指定固定外观，`follow_system()` 恢复跟随。可用 `style` 传入完整主题，之后调用 `material` 单独覆盖材质。

```rust
use elegant_ui::prelude::basic::*;

struct SettingsView { alerts: bool }
impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("alerts").label("允许提醒")
            .bind(self, cx, |view| &mut view.alerts)
    }
}
fn main() {
    ElegantApp::new().title("设置").size(480., 320.).locale("zh-CN")
        .run(|_, _| SettingsView { alerts: true });
}
```

已有应用可以调用 `ElegantApp::open` 创建根视图，资源、语言与退出策略留给宿主。也可以继续使用 `kit::application().with_assets(Assets)`、`elegant_ui::init(cx)` 和 `kit::open_window`。应用主题由窗口共享。

在视图中导入 `use elegant_ui::prelude::*;`。需要单个控件或委托时从 `elegant_ui::component` 导入。通过 `kit::` 访问框架类型，避免同名冲突。

| 操作 | 首选写法 | 约定 |
| --- | --- | --- |
| 创建交互控件 | `new(id)` 或 `new(&state)` | 同一父元素下的 ID 唯一，更新值、文字和图标时保持不变。输入与复杂控件在视图构造时创建实体 |
| 配置尺寸 | `.small()`、`.large()`、`.with_size(size)` | 使用 Kit 的 `Sizable`。默认四档高度为 20、24、32、40 逻辑像素。字号和行高增大时，命名尺寸为文字扩展空间。指示器和定制图标使用自己的绘制尺寸。见 [Fluent 设计规范](DESIGN.md) |
| 禁用 | `.disabled(true)` | 使用 `Disableable`。也可泛型配置单个 `Segment`、`SidebarItem`、`AccordionItem`、`BreadcrumbItem` 和 `ListItem` |
| 配置集合 | `.item(item)`、`.items(iter)` | 分段、手风琴、侧栏和面包屑采用相同的增量构建方式。重排时保持键不变 |
| 更新值 | `.on_change(handler)` | 形如 `Fn(&Value, &mut Window, &mut App)`。受控组件由宿主写回并请求重绘，实体组件通过事件通知变更 |
| 执行动作 | `.on_click(...)`、`.on_confirm(...)`、`.on_submit(...)` | 动作和数值变化分别绑定，移动焦点不应误执行提交操作 |

`OnChange` 使用关联类型 `Value`。例如开关和复选框返回 `bool`，分段选项和侧栏返回稳定键 `SharedString`，手风琴与多选框返回键切片，分页和标签栏返回 `usize`。日期、颜色、时间、差异视图与布局保留各自的 Kit 事件。下方的辅助函数可以同时用于开关与复选框。

```rust
use elegant_ui::prelude::*;

fn observe<T: OnChange<Value = bool>>(control: T) -> T {
    control.on_change(|value, _, _| println!("changed to {value}"))
}

let switch = observe(Switch::new("sync"));
let checkbox = observe(Checkbox::new("send"));
```

### 功能开关

| Cargo 功能 | 用途 |
| --- | --- |
| `syntax-highlighting` | 唯一默认功能。用 `default-features = false` 关闭语法高亮，仍可编辑文本、查看差异和使用通用控件 |
| `models` | 提供 `elegant_ui::models` 中的设备、历史和监控等业务模型 |
| `ui-tests` | 开发时启用 GPUI 虚拟窗口、输入回放和绘制检查 |

[Gallery](gallery) 是工作区中的独立应用。在仓库根目录运行 `cargo gallery` 或 `mise gallery`。普通示例只依赖 `elegant-ui`，使用演示数据的组合示例依赖本地 `elegant-ui-gallery`。复制时请按面板中的 Cargo 配置选择依赖。

### Fluent 设计与界面语言

窗口默认使用实色。要启用系统材质，先设置 `style.tokens.material`，再用 `window_background: style.preferred_background()` 创建窗口。依次调用 `style.apply(mode, window, cx)` 和 `elegant_ui::theme::mica(true, window, cx)`。使用 `elegant_ui::set_reduce_motion(enabled, cx)` 同步动效偏好和滚动曲线。有关平台回退及示例配置见[视觉与动效](VISUAL.md)。

自定义控件可以使用 [设计常量](src/design.rs) 和 `Palette::current(cx)`。例如 `design::radius::CONTROL` 控制圆角，`design::space::RELATED` 用于相关元素间距，`design::typography::body()` 跟随文字缩放，`design::timing::control(cx)` 在开启减少动效后直接到达目标值。边框内侧的对齐量使用 `design::space::inside`。成功、警告、危险和强调色分别由 `Palette` 的 `success`、`warning`、`danger` 和 `accent` 提供。

应用启动时，在 `elegant_ui::init(cx)` 之后调用 `elegant_ui::set_locale("zh-CN", cx)` 或 `elegant_ui::set_locale("en", cx)`。切换会同步 GPUI Kit 的应用语言与 `LayoutDirection` 并请求重绘，内置文案由[中文](resources/locales/zh-CN.json)和[英文](resources/locales/en.json)资源提供。未匹配到中文的语言使用英文作为 ElegantUI 默认文案。宿主提供的标签、占位符和业务内容由宿主管理。

### 字体和动效偏好

在视图构造时创建 `cx.new(|cx| FontChooser::for_role(FontRole::Interface, window, cx))`。用 `FontRole::Mono` 只列出抽样字符等宽的字体。选择时发出 `SharedString` 预览事件。点击应用时从实体读取 `selected()`，再调用以下接口。传入 `None` 会恢复该角色的默认字体。

```rust
use elegant_ui::{prelude::*, theme};

fn apply_code_font(family: Option<String>, mode: ThemeMode, w: &mut Window, cx: &mut App) {
    theme::choose_font(FontRole::Mono, family);
    theme::set_font_size(14.);
    elegant_ui::apply(mode, w, cx);
    cx.refresh_windows();
}
```

`theme::chosen_font(role)` 区分已应用、默认、缺失和不合适的字体。找不到字体时会回退。界面字体同步给标题和提示，等宽字体同步给 Kit 的代码字体和示例源码。字号参数为逻辑像素。

- `MotionPreferences::current(cx)` 返回当前图标、平滑滚动和图表偏好。修改 `icons`、`smooth_scroll` 或 `charts` 后调用 `apply(cx)`。使用 `elegant_ui::set_reduce_motion(true, cx)` 可临时关闭这些动效，单项选择保留。
- 用 `FrameRate::Auto.apply(cx)` 跟随窗口所在屏幕。也可选择 `PowerSaver`、`Balanced`、`Smooth` 或 `Custom(75)`。策略独立于 `MotionPreferences` 和播放速度，每个窗口按自己的刷新周期调度。用 `FrameRate::current(cx).interval(w.refresh_interval(cx))` 取得目标帧间隔。
- 组件在渲染、布局或绘制时用 `elegant_ui::motion::request_frame(w, cx)` 申请下一帧。不再调用即停止。输入事件直接通知视图。对需要在目标值之间插值的控件，使用 `motion::transition(id, target, duration, w, cx)`，传入稳定 ID 和正常速度下的时长。
- `motion::request_chart_frame(w, cx)` 只调度图表重绘。`Mode::Fluid` 跟随全局，`Mode::Balanced` 额外限制到 60 FPS，`Mode::Off` 不申请连续帧。更快的界面动画可以重绘同一视图。
- 可在宿主主窗口调用 `motion::measure_frames(true, w, cx)` 开始统计，用 `motion::frame_totals(w, cx)` 读取累计值。传入 `false` 关闭。统计本身不产生动画帧请求。详见[测量说明](PERFORMANCE.md#全局帧调度)。
- `theme::window_transitions(enabled, window, cx)` 控制单个 Windows 窗口是否允许系统过渡，不更改系统设置。
- 使用 `elegant_ui::section_search::parse_query` 解析搜索词，传给 `elegant_ui::settings::Group::new(title, &tokens)`，用 `add(id, icon, title, description, control)` 添加设置卡片。`build()` 在没有匹配项时返回 `None`，方便隐藏整个分组。详见[设置页示例](gallery/src/settings_page.rs)。

### 主题与运行时

`ThemeStyle` 包含可序列化的颜色和外观参数。在已经初始化的 UI 线程上应用主题，同一线程的窗口共享风格。见[完整示例](examples/themed.rs)。

```rust
use elegant_ui::{motion::Speed, prelude::*};

fn apply_style(mode: ThemeMode, w: &mut Window, cx: &mut App) {
    let mut style = ThemeStyle::default();
    style.radius = 6;
    style.density = Density::Compact;
    style.speed = Speed::Fast;
    style.light.accent = Some(ThemeColor::rgb(0, 116, 88));
    style.dark.accent = Some(ThemeColor::rgb(81, 214, 163));
    style.apply(mode, w, cx);
}
```

`design::radius::control()` 与 `design::radius::surface()` 返回当前半径。小号、标准和大号控件按 `Density` 修改高度，自定义像素保留其明确尺寸。使用 `motion::duration` 转换动画时长，或用 `motion::elapsed` 转换已过去的时间。同一段动画只转换一次。自绘控件在 `cx.reduce_motion()` 下直接进入结束状态，并停止申请动画帧。

Gallery 文件示例可保存为 `forest.theme.json`，在“设置”中导入。文件使用 UTF-8，支持 64 KiB 以内的版本 1 文档。颜色为六位 RGB，基础字号为 12 至 16 px，圆角为 0 至 14 px。按两种模式检查正文与背景的对比度，低于 4.5 比 1 会拒绝导入。字体缺失时沿用平台回退。自定义背景或高对比度生效期间使用实色背景，暂停云母和亚克力效果。设备 ID、硬件加速与 FPS 偏好不随文件迁移。

```json
{
  "version": 1,
  "scheme": "system",
  "fontSize": 13,
  "families": [null, null],
  "style": {
    "light": { "accent": "#007458", "background": "#F4F8F6" },
    "dark": { "accent": "#51D6A3", "background": "#19241E" },
    "density": "standard",
    "radius": 6,
    "highContrast": false,
    "speed": "normal"
  }
}
```

### 渲染和滚动

应用使用 `elegant_ui::application()` 或 `elegant_ui::kit::application()` 创建窗口平台，并在启动回调中调用 `elegant_ui::init(cx)`。如果宿主直接调用外部依赖的 `gpui_kit::application()`，需要切换到以上入口才能启用整层绘制变换和设备管理。

`renderer::capabilities()` 返回当前平台提供的能力。Windows 上用 `renderer::adapters()` 枚举硬件适配器，使用 `renderer::Graphics::Auto`、`Graphics::Software` 或 `Graphics::Adapter(id)` 的 `.select()` 在 UI 线程选择设备。运行中切换后调用 `cx.refresh_windows()`。用 `renderer::active_adapter(window)` 和 `window.gpu_specs()` 确认窗口实际使用的设备，设备不可用时会回退。软件绘制使用 WARP，桌面合成仍由 Windows 管理。

可在纵向 `overflow_y_scroll()` 容器中用 `renderer::scroll_body("items", &handle, content)` 包住内容。容器需用 `track_scroll(&handle)` 跟踪相同的句柄。子控件优先接收输入，触控板像素滚动和滚动条跳转会接管进行中的过渡。与自定义滚动条组合时，对外层滚动条调用 `.track_only()`，让内层列表优先处理滚轮输入。

## 动画和大型视图

`animation::Track::new(from).to(target, duration, curve).hold(duration)` 组合关键帧。传入绝对时间调用 `at` 进行双向采样。支持 `Curve::Linear`、`Fluent`、`Cubic([x1,y1,x2,y2])` 和 `Spring`。使用 `motion::elapsed` 按播放速度调整时间，减少动效时直接绘制最终状态。

对大表使用 `Grid::set_filter_background`、`Grid::sort_by_background` 和 `Grid::patch_rows`，检查 `is_updating()` 后读取 `visible_rows()`。新增和替换操作使用稳定键，删除在更新之前执行。自绘等高或等宽视图可用 `viewport::AxisWindow::visible` 计算可见索引范围。

## 高级输入与工作流

[12 个完整示例](gallery/src/suite.rs)都支持 `Sizable`、`Disableable` 和 `OnChange`。在视图中长期保留输入状态与数据模型，渲染时构造控件。异步查询、文件传输和数据保存由宿主控制。

| 控件 | 构造与交互 |
| --- | --- |
| TreeSelect | `new(id).items(nodes).selected(keys)`，搜索、折叠、父级半选和叶节点多选，禁用节点不参与批量修改 |
| Cascader | 同一套 `ChoiceNode`，值是从根开始的路径。用 `lazy(true)` 和 `on_request` 异步获取子项 |
| TransferList | `selected` 是右栏键集合。两侧各自可全选并批量移动 |
| PropertyGrid | 固定字段可用 `group(name, rows)`。可重排、可筛选的分组使用 `group_with_id(key, name, rows)`。分组键在同一面板内唯一，字段键由宿主管理。事件返回更新后的 `Property` |
| DataGrid | `new(&state)`，`DataGridState::new(columns, rows, w, cx)`。用 `.numeric_columns([1, 3])` 将第 2、4 列的表头和数值右对齐，保留原始字符串。Enter 或 F2 编辑，Esc 取消，编辑中 Tab 提交并前进，Shift+Tab 后退，校验失败仍停在原格。非编辑时 Shift 配合方向键扩选，复制粘贴使用 TSV。校验失败时整批回滚 |
| DateTimePicker | 通过 `DateTimePicker::state(TimePrecision::Minute, w, cx)` 建立带时间编辑的 Kit 状态 |
| MaskedInput | `MaskedInput::state("AA-9999", w, cx)` 中 A 代表字母、9 代表数字、# 代表字母或数字 |
| FileDropZone | `on_change` 只传递本地路径。宿主决定是否读取，提供 `progress`、`error` 和点击操作 |
| NumberInput | `NumberInput::state(0.0..=120.0, 0.25, 2, w, cx)` 指定范围、步长和小数位，`unit` 指定后缀 |
| AutoComplete | 在 `on_change` 中查询，更新 `items` 后高亮匹配文本。`on_confirm` 处理点击或回车选中 |
| Tour | 保留 `TourStep` 并用 `target` 包住真实控件，`current(Some(index))` 定位，`None` 结束 |
| Timeline | 使用 `TimelineItem` 定义时间与状态，`expanded` 和 `on_change` 控制展开的事件 |

### Fluent 2.0

主窗口创建时可调用 `elegant_ui::theme::follow_system(window, cx)`，立即同步外观并订阅后续变化。始终跟随系统的应用可以对返回值调用 `.detach()`。支持手动切换模式的应用应持有返回的订阅，固定浅色或深色之前先释放订阅，再调用 `elegant_ui::apply`。

`ThemeStyle.tokens` 接受 `FluentTokens`。默认间距和阴影为 100%，描边为 1 px，行高为 140%，字重为 400。`Material` 可选 `Solid`（默认）、`Mica`、`MicaAlt` 或 `Acrylic`。系统无法提供材质时使用实色。可为浅色和深色分别覆盖 `success`、`warning`、`danger` 和强调色。高对比度和减少动效优先。自定义绘制可用 `design::space::scaled` 和 `design::border_width` 跟随设置。

## 选择组件

可在同一个窗口混用 [Fluent 控件和 Kit 原生模块](GPUI_KIT.md#如何选择入口)，具体路径见[GPUI Kit 1.2.0 组件清单](docs/kit-catalog.tsv)，交互差异见[组件与行为](PORTING.md)。`component::theme` 是 Kit 的主题模块。项目的 Fluent 令牌仍从 `elegant_ui::theme` 获取。

### 常用属性与交互

| 控件 | 属性与交互 |
| --- | --- |
| `Button`、`Checkbox`、`Radio`、`Switch` | `track_focus` 使用外部焦点句柄，`tab_stop`、`tab_index` 控制遍历，`accessibility_id` 与 `accessibility_label` 分开设置标识和朗读名称。可指定 `tooltip_show_delay` |
| `Button` | `selected` 控制选中外观，`toggled` 用于无障碍按下状态。`aria_expanded` 描述浮层展开状态。`on_hover` 与原有动效共存。支持 `outline`、`compact`、`rounded`、`active`、`loading_icon` 和 `dropdown_caret` |
| `TextField`、`SearchField`、`Textarea`、`Editor` | `on_event` 观察原生输入事件，`on_change` 接收文本。使用 `on_paste` 返回 true 可消费粘贴内容。`context_menu` 替换菜单。`configure_input` 用于底层选项，外观、字号和只读设置由外层统一应用 |
| `TextField` | `prefix` 和 `suffix` 不进入输入值，`invalid(true)` 显示校验状态。使用 `mask_toggle()` 前先在输入实体上启用掩码，`content_type` 指定输入用途 |
| `Select`、`Combobox` | 默认等高。选项需要折行时启用 `variable_item_height(true)` |
| `Select` | `item_disabled(key, label, disabled)` 跳过禁用项。单个字符按标签或键的前缀循环定位。`title_prefix` 只改变显示，`on_open_change` 观察用户开关菜单，`on_clear` 请求宿主清除选择，不向 `on_change` 发送占位键 |
| `Combobox` | `menu_width`、`menu_max_h`、`highlight_matches`、`icon`、`check_icon` 和 `footer` 配置列表。启用 `clearable(true)` 后清除会提交空切片 |
| `Popover` | `default_open` 只设置初始值。受控值 `open` 优先。可指定触发鼠标键、偏移、窗口坐标边界和焦点句柄。设置 `overlay_closable(false)` 后保留 Esc 关闭 |
| 日期和颜色选择 | `DatePicker::presets` 使用 `DateRangePreset`。`ColorPicker` 的 `anchor`、`placeholder` 分别控制浮层锚点和空值展示 |
| 展示与表单 | `Label` 支持遮盖和高亮，遮盖优先于选择复制。徽标支持图标和颜色，标签支持描边与圆角，提示条支持横幅和可见性。手风琴可隐藏边框或给条目设置图标，表单可批量添加字段 |

| 组件 | 所有者与构造 | 交互约定 |
| --- | --- | --- |
| `Button` | `Button::new(id).label(...).icon(...)` | `on_click` 收到 `&ClickEvent`。加载时禁止重复触发，图标按钮可提供 `accessibility_label` 和 `tooltip` |
| `ButtonGroup` | `ButtonGroup::new(id).child(GroupButton::new(key).label(text).selected(active))` | 默认单选，`multiple(true)` 允许多选。导入 `Selectable` 和 `OnChange` 后用 `on_change` 接收选中索引切片 `&[usize]`。可用 `layout(kit::Axis::Vertical)` 纵向排列 |
| `Toggle` | `Toggle::new(id).label(text).checked(active)` | 可保持按下的按钮。通过 `OnChange` 接收 `&bool`，由宿主回写。开关设置可使用 `Switch` |
| `ToggleGroup` | `ToggleGroup::new(id).child(Toggle::new(key).label(text))` | `OnChange` 按子项顺序返回 `&[bool]`。`segmented()` 拼接外观，`single()` 限制最多选中一项，允许全部取消 |
| `Checkbox` | `Checkbox::new(id).label(text).checked(value)` | `indeterminate(true)` 显示部分选中。用户激活后 `on_change` 请求选中 |
| `Radio` | `Radio::new(id).label(text).checked(value)` | 同组控件放入 `RadioGroup`。方向键跳过禁用项，`on_change` 请求选中，宿主保存当前键 |
| `Slider` | `Slider::new(&slider).label(text)` | 默认水平，`vertical()` 使用父容器高度。`reverse()` 仅改变单值滑块的填充方向。可用 `tab_index` 和 `tab_stop` 控制焦点遍历。`on_change` 提供连续值，`on_release` 提交最终值 |
| `InputGroup` | `InputGroup::new(id).input(InputGroupInput::new(&state))` | 支持 `InputGroupTextarea`、前后缀、上下附加区及 `invalid(true)`。附加区的直属 `InputGroupButton` 继承禁用态，自定义子元素自行处理禁用 |
| `OtpInput` | `OtpInput::new(&code).groups(2)` | 用 `cx.new(\|cx\| OtpState::new(6, w, cx).masked(true))` 持有状态。按键编辑触发 `on_change`，填满最后一格再触发 `on_complete`。`set_value` 不触发回调。掩码只影响显示 |
| `Combobox` | `Combobox::new(&city).placeholder(text)` | `ComboItem` 由稳定键与标题组成，可用 `.trailing(text)` 在右侧显示附加信息。支持搜索和多选。`on_change` 收到选中键的切片 |
| `Textarea` | `Textarea::new(&notes).label(text)` | 使用 `TextareaState`。`rows` 和 `auto_grow` 在创建状态时设置，`readonly`、`disabled` 和 `on_change` 与单行输入一致 |
| `Form` | `Form::new(id).child(field)` | 接受 `FormField`，支持 `horizontal`、`columns`、`footer` 和 `on_submit`。必填标记、校验结果和保存逻辑由宿主提供 |
| `Label` | `Label::new(text).for_control(&handle)` | 支持点击聚焦、必填标记、次要文字和选择复制。关联的控件应另设无障碍名称 |
| `Badge` | `Badge::new().count(n).child(view)` | 支持圆点、计数、上限和零值隐藏。没有子元素时单独显示 |
| `Alert` | `Alert::new(id, message).title(title)` | 用 `variant(Status)` 区分状态，`on_close` 交给宿主移除。没有定时关闭 |
| `Progress` | `Progress::new(id).value(percent)` | 百分比范围 0 到 100。`indeterminate(true)` 在可见时扫动，减少动效时静止。自定义像素尺寸表示轨道厚度 |
| `ProgressCircle` | `ProgressCircle::new(id).accessibility_label(text).value(percent)` | 进度范围 0 到 100，`loading(true)` 显示不定进度。可用 `size` 给中央的百分比文字预留空间 |
| `Popover` | `Popover::new(id).label(text).child(view)` | 默认自管开关，可用 `open` 和 `on_change` 受控。支持 `anchor`、`width`、Esc、外部点击和焦点恢复 |
| `Tag` | `Tag::new(id).label(text)` | 可用 `variant(Status)` 着色。提供 `on_remove` 时显示移除按钮，宿主更新集合 |
| `AccordionItem` | `AccordionItem::new(key, label, body)` | 默认朗读条目文字。用 `accessibility_label` 指定朗读名称，用 `accessibility_id` 设置独立标识 |
| `Accordion` | `Accordion::new(id).item(AccordionItem::new(key, label, body))` | `expanded` 接收展开键集合，`on_change` 返回新的键切片。默认仅展开一项，`multiple(true)` 可同时展开 |
| `Avatar` | `Avatar::new(id).name(text)` | `src` 设置图片，加载失败时回退至缩写或默认图标。支持 `status`、`on_click` 和禁用态 |
| `Empty` | `Empty::new(id).title(title)` | 通过 `icon`、`description`、`action` 组合空状态和操作 |
| `Skeleton` | `Skeleton::new(id).lines(2).avatar(true)` | `loading(false)` 显示 `child`，加载阶段仅绘制占位内容。减少动效时静止 |
| `Pagination` | `Pagination::new(id, page, total_pages)` | 页码从 1 开始。`visible_pages` 控制页码窗口，`on_change` 返回请求页码 |
| `DropdownButton` | `DropdownButton::new(id).label(text).item(menu_item)` | `on_change` 接收菜单键。添加 `on_click` 后成为分裂按钮，正文执行主操作。需要窗口根插件 |
| `TimeField` | `TimeField::new(&clock)` | `TimeFieldState` 保存时间、精度和时制，`on_change` 收到用户编辑产生的 `TimeFieldEvent::Change`。`set_time` 不发送事件 |
| `Tree` | `Tree::new(&tree)` | `TreeState` 管理展开、滚动和选择，`on_toggle` 接收展开与收起事件，`on_change` 接收选中节点键 |
| `List` | `List::new(&list)` | `List::state` 接受 `ListItem`，可开启搜索。`on_change` 返回选中键，`on_confirm` 用于点击或按 Enter 确认 |
| `VirtualList` | `VirtualList::new(id, cx.entity(), sizes, render_row)` | 按行高计算可见范围，使用 `track_scroll` 绑定 `VirtualListScrollHandle` |
| `Sidebar` | `Sidebar::new(id).item(SidebarItem::new(key, label))` | `SidebarItem::child` 组织子项，`collapsed` 控制图标模式，`selected` 与 `on_change` 读写选中键 |
| `Resizable` | `Resizable::new(id).with_state(&panels)` | 用 `child(resizable_panel().size_range(...).child(...))` 设置尺寸约束。支持 `vertical`、`on_change` 和跨视图保存宽度 |
| `Switch` | `Switch::new(id).checked(value)` | `on_change` 收到 `&bool`。用 `show_label(true)` 显示开关状态文字 |
| `Segments` | `Segments::new(id).item(Segment::new(key, label)).selected(key)` | `on_change` 收到 `&SharedString` 键。图标项使用 `Segment::accessibility_label` 提供操作名。方向键、Home 和 End 移动焦点并跳过禁用项，Enter 或空格确认 |
| `Select` | `Select::new(id).item(key, label).selected(key)` | `on_change` 收到选中的键。支持方向键、Home、End、Enter、Esc 和 Tab。搜索框组字期间，方向键和 Enter 不操作列表，Esc 只取消预编辑。长列表只绘制可见项。`compact(true)` 使用 18 像素的紧凑外观 |
| `TextField` | `TextField::new(&input_state)` | 持久的 `Entity<InputState>` 管理输入法、选区、撤销。组件可设置占位文字、只读和清除按钮 |
| `SearchField` | `SearchField::new(&input_state).placeholder("搜索项目").shortcut("Ctrl+F")` | 复用文本输入的事件接口，自带搜索图标、清除按钮和聚焦底线。快捷键提示可选，按键绑定由宿主管理 |
| `DatePicker` | `DatePicker::new(&date)` | `DatePickerState::new` 选择单日，`DatePickerState::range` 选择区间。可设置月份数量和清除按钮，通过 `DatePickerEvent` 订阅结果 |
| `ColorPicker` | `ColorPicker::new(&color)` | 由 `ColorPickerState` 保存颜色。支持 `featured_colors` 和十六进制读数，通过 `ColorPickerEvent` 订阅结果 |
| `Keycaps` | `Keycaps::new(["Ctrl", "K"])` | 展示组合键，支持 `inactive` 和 `flash` |
| `StatusPill` | `StatusPill::new(label).variant(Status::Busy)` | 支持 Neutral、Success、Warning、Error 和 Busy。可点击时追加 `.button(id).on_click(...)`，反馈沿用胶囊轮廓 |
| `Spinner` | `Spinner::new(id).running(active)` | 可指定颜色和尺寸。禁用动画或视口外时不继续请求帧 |
| `SettingCard` | `SettingCard::new(id, title)` | 添加 `icon`、`description`、`error`、多个 `control` 或 `body` |
| `Stepper`、`ShortcutRecorder`、`Sortable` | 用 `cx.new` 构造一次，渲染时传入实体 | 通过 `cx.subscribe` 接收数值、快捷键或排序结果。保留订阅 |
| `Grid`、`MetricTable` | 交互表格用 `Entity<Grid>`，由宿主控制的简单表格使用 `MetricTable`。`table.height_for_rows(n)` 返回表头、分隔线和 n 个完整数据行所需的高度。仅在列有摘要时为所有列保留第二行 | Grid 发送 `GridEvent`。列可用 `heat_by` 定义强度。两种表格都只绘制可见行 |
| `TimePlot`、`Series`、`PlotGrid` | 使用升序时间和稳定的图表 ID，长期保存数据并复用 `Series` | 探针读取原始序列。支持阶梯、虚线、区间、读数、量程过渡和后台几何准备 |
| `Menu`、`Dialog`、`Toast` | 由当前窗口的根插件持有 | 通过 `show_at` 或 `show` 打开。弹层仅影响所在窗口 |

## 通用组件的选用方式

控件可以从 `elegant_ui::component` 按需导入，也可以使用 `elegant_ui::prelude`。表格、问卷、消息和语音的专用类型分别在 `component::table`、`component::questionnaire`、`component::message` 和 `component::speech` 中。大部分 GPUI Kit 原生类型直接公开，状态和回调无需在两个库之间转换。完整映射见 [GPUI_KIT.md](GPUI_KIT.md)。

### 导航、展示与反馈

| 类型 | 推荐入口 | 状态与交互 |
| --- | --- | --- |
| `Breadcrumb` | `Breadcrumb::new(id).item(BreadcrumbItem::new(key, label))` | 末项表示当前位置。选中可用的上级路径后，`on_change` 返回键，宿主重建路径 |
| `Link` | `Link::new(id).label(text)` | 应用内操作使用 `on_click`。需要打开浏览器时传入宿主已确认的 `href`。两者同时设置会先打开 URL，再执行回调 |
| `Separator` | `Separator::horizontal().w_full().label(text)` | 也可使用 `vertical()` 和 `dashed()`。在主轴上提供可用空间 |
| `GroupBox` | `GroupBox::new().id(id).outline().title(title).child(content)` | 可放入表单或设置组。描边变体通过 `GroupBoxVariants` 提供 |
| `DescriptionList` | `DescriptionList::new().columns(2).item(label, value, 1)` | 最后一个参数为跨列数。支持横排、竖排、分隔和自定义内容 |
| `Clipboard` | `Clipboard::new(id).value(text)` | 动态内容使用 `value_fn`。点击后写入系统剪贴板，`on_copied` 接收实际复制的字符串 |
| `HoverCard` | `HoverCard::new(id).trigger(control).content(render)` | 内容可交互。用 `open_delay` 和 `close_delay` 调整进入与离开延时 |
| `Tooltip` | `Tooltip::new(text).build(w, cx)` | 自定义布局使用 `Tooltip::element`。提示内容需要按钮时优先选用 `HoverCard` |
| `StatusBar` | `StatusBar::new().left(content).right(actions)` | 嵌入窗口或面板的底部区域 |
| `LiveRegion` | `LiveRegion::new(id, text)` | 同一个 ID 下更新文字即可触发无障碍公告。紧急提示可用 `assertive()`，实际朗读由平台和读屏软件决定 |
| `Rating` | `Rating::new(id).max(5).value(stars)` | `on_change` 收到 `&usize`。最大值至少为 1，展示值限制在 0 到最大值之间 |
| `Marker` | `Marker::new().id(id).content(MarkerContent::new().text(label))` | 可用 `MarkerVariant::Separator` 标记内容边界。支持加载状态 |
| `ShimmerText` | `ShimmerText::new(text).id(id)` | 可调时长、方向和高亮。加载完成后换回普通文本，避免长期请求重绘 |
| `Collapsible` | `Collapsible::new(id).label(text).open(open).content(content)` | 由宿主保存布尔值，`on_change` 请求切换。多个互斥分区用 `Accordion` |
| `TabBar` | `TabBar::new(id).child(Tab::new().label(title))` | `on_click` 提供索引。Gallery 在单项上使用 `on_drag` 和 `on_drop` 重排，用稳定键保存选中项 |
| `Toolbar` | `Toolbar::new(id).child(ToolbarGroup::new(group_id))` | 组内可放置实现 `Sizable` 的控件。使用 `content` 放置任意元素 |

### 文件、消息和问卷

[消息与协作示例](gallery/src/communication.rs) 只改变本地数据。上传、删除、发送及持久化由应用实现。

- `Attachment::new(id).label(name).status(status)` 组合文件名、说明、媒体预览和操作按钮。上传时 `progress` 接收 0 到 100 的百分比，非有限值不显示进度。通过 `on_click`、`on_retry` 和 `on_remove` 接收操作。
- `Bubble` 提供气泡外观。`Message::new(id)` 在气泡之外组合 `author`、`avatar`、`content` 和 `footer`。使用 `MessageAlignment::Start` 或 `End` 适配阅读方向。
- `MessageScroller::new(id, state, render)` 使用 `Entity<MessageScrollerState>`。向数据源追加或前插后，同步调用状态的 `append`、`prepend` 或 `splice`，保证索引与条目数量一致。按需调用 `scroll_to_end`。
- 问卷用 `QuestionnaireItemDefinition` 声明问题，`QuestionnaireChoiceDefinition` 声明候选值。先处理 `QuestionnaireState::new` 返回的模式错误，再把状态交给 `Questionnaire::new(&state)`。单选题可自动前进，最后一题可触发提交。`on_submit` 接收 `QuestionnaireSubmission`，按稳定问题键读取答案。需要额外确认的业务操作请在宿主里另行确认。

### 平台能力与状态所有权

| 场景 | 类型与用法 |
| --- | --- |
| 系统菜单 | `NativeMenu` 接受 GPUI Action。弹出前将焦点放到注册了对应动作的区域。平台外观和支持范围由 GPUI Kit 决定。需要统一自绘菜单时使用 `Menu` |
| 语音 | `SpeechButton`、`SpeechIndicator`、`SpeechWaveform` 共享 `Entity<SpeechState>`。可以注入 `AudioInput` 和 `SpeechRecognizer`。本库默认不启用系统采集。宿主需要系统后端时，按目标平台为同版本 `gpui-kit` 启用 `speech` 功能，处理权限、可用性和错误事件 |
| 通知 | 通过 `WindowExt::push_notification` 推送 `Notification`。默认使用应用内通知，系统通知另需平台支持。轻量反馈也可以用 `Toast` |
| 抽屉 | `WindowExt::open_sheet_at` 配合 `Placement` 选择方向。构造回调接收 `Sheet`，支持 `resizable`、`footer` 和 `overlay_closable`。使用 `close_sheet` 关闭 |
| 日历 | `Calendar::new(&state)` 直接显示日历，状态由 `CalendarState::new(window, cx)` 创建。仅需要一个日期输入框时使用 `DatePicker` |
| 设置 | `Settings` 组织 `SettingPage`、`SettingGroup` 与 `SettingItem`。字段用 `SettingField` 绑定宿主值，搜索和当前页面放入 `SettingsState` |
| 搜索列表 | `SearchableList` 和 `SearchableListState<D>` 是 Kit 的列表和状态，`D` 实现 `ListDelegate`。状态使用 `searchable(true)` 打开搜索框。用于下拉选择器的 `SearchableListDelegate` 是另一套接口 |
| 通用表格 | `DataTable::new(&state)` 使用 `TableState<D>`。委托实现 `TableDelegate` 并返回 `TableColumn`，可提供排序、无障碍文本和虚拟行。指标表仍使用 `Column` 和 `MetricTable` |
| 自定义绘图 | 实现 `Plot` 和 `IntoElement`，用 `PlotElement::new(self)` 接入绘制周期。比例尺、轴、图形和标签位于 `component::plot` |

[集成示例](gallery/src/integrations.rs) 包含可运行的委托、窗口扩展和设置字段。示例中的 `ui.model()`、`View` 和 `Panel` 属于 Gallery 宿主，独立视图只需保存相应实体并绑定回调。

## 高级组件

| 入口 | 状态与使用方式 | 事件与边界 |
| --- | --- | --- |
| `Dock::new(&state)` | 用 `Dock::state(id, layout, window, cx)` 安装皮肤。由 `Dock::tabs`、`DockLayout::h_split` 和 `v_split` 组合真实面板 | `on_change` 监听 `DockEvent`。若需保存布局，在 `LayoutChanged` 后读取 `dump(cx)`，由宿主决定如何存储 |
| `Editor::new(&state)` | `EditorState::new(window, cx).language("rust").line_number(true).searchable(true)` | 支持 `readonly`、`disabled` 和 `on_change`。大文档无需全文回调时可直接订阅 `InputEvent` |
| `Diff::new(&state)` | 用 `DiffFile::parse(patch)?` 解析统一补丁，再创建 `DiffState` | `set_mode` 切换 `Unified` 和 `Split`。支持 `on_change`、`on_line_click` 与 `selected_text`。组件只读，不会写文件 |
| `Command::new(&state)` | `CommandState::new(window, cx)` 保存搜索和高亮。用 `CommandItem::new(key, label)` 和 `group` 设置命令 | `on_select` 和 `on_confirm` 使用原始键。支持关键词、禁用态、动作派发和取消 |
| `GridLayout::new(id, &state)` | 在 `GridLayoutState` 上设置列数和 `default_areas`。`GridItem` 与 `GridArea` 使用相同的键 | `on_change` 返回 `GridLayoutEvent`。方向键移动，Shift 加方向键调整尺寸，`set_areas` 恢复布局 |
| `TextView::new(&state)` | 动态文档保留 `TextViewState`，静态内容可用 `markdown(id, source)` 或 `html(id, source)` | 支持选择、滚动、链接和任务复选框回调。`stream_fade` 遵循减少动效偏好。`TextView::measure` 按渲染样式同步解析文档，仅在渲染或预绘时调用，避免在输入时重复测量长文档 |
| `Chart::new(id)` | `data` 接收标签和 `f64` 数值，`variant` 选择柱状图、折线图、面积图、环形图或雷达图。散点图和径向条形图用 `Chart::scatter` 和 `Chart::radial_bars`，无需改动 `ChartKind` 匹配 | `candlesticks` 接收 `Candle`，`sankey` 接收节点及 `SankeyLink`。可关闭 `interactive` 或 `animate` |
| `Carousel::new(id, &state)` | 一次创建 `CarouselState::new(count).with_looping(true)`，通过 `child` 或 `children` 放入内容 | `on_change` 收到从零开始的索引。支持方向键、Home、End、圆点和前后翻页按钮 |

为编辑器、差异视图、图表、轮播和停靠区提供明确的可用高度。命令面板弹出后可在下一轮窗口更新中调用 `CommandState::focus`，避免焦点被外层对话框接管。

```rust
use elegant_ui::prelude::*;

fn workspace(window: &mut Window, cx: &mut App) -> Entity<DockState> {
    let panes = ["Notes", "Preview"].map(|name| {
        cx.new(|cx| DockPane::new(name, name, cx, move |_, _| div().child(name)))
    });
    let tabs = Dock::tabs(panes, cx);
    Dock::state("workspace", tabs, window, cx)
}

fn weekly() -> impl IntoElement {
    div().h(px(180.)).child(
        Chart::new("weekly").label("每周文档数")
            .variant(ChartKind::Bar).data([("第一周", 8.), ("第二周", 12.)])
    )
}
```

应用示例见 [高级组件画廊](gallery/src/advanced.rs)，独立宿主和事件测试见 [advanced.rs](tests/advanced.rs)。

## 值、回调与身份

文本控件的 `on_change` 接收本次编辑完成时的值。连续排队的两次编辑按各自的快照回调，`set_value` 仍用于无通知同步。没有插入或移除任何内容的空编辑不触发值回调，避免回车后的空通知清掉刚出现的错误。需要处理原生按键、焦点和其他通知时继续使用 `on_event`。

- **受控值**　`BindValue::bind(self, cx, |view| &mut view.enabled)` 在渲染时读取字段，用户更改后通过弱引用回写，仅在值变化时通知视图。支持 Switch、Checkbox、Radio、Toggle、Select、Segments、Collapsible 和 Rating。绑定和显式回调共用一个处理器，后设置的生效。需要拒绝、转换或延迟提交时使用显式回调。
- **实体状态**　滑块的范围、拖动和键盘由 `SliderState` 管理。使用 `Slider::new(&self.volume).write_to(cx, |view| &mut view.last_volume)` 将变化写入 `SliderValue` 字段，初始值由实体提供。写回不会反向重设实体。提交最终值使用 `on_release`。
- **表单与异步**　`flow::FormModel` 持有草稿、按字段标识索引的错误和上次保存值。提交时用返回的首个错误定位焦点，保存后调用 `finish`，重置时把草稿同步回输入实体。`flow::Resource` 的 `begin` 为每次请求创建令牌，`resolve` 拒绝过期结果。取消或销毁宿主会使弱令牌失效，后台操作自行检查取消信号。
- **组合与阅读方向**　使用 `layout::column()`、`stack()` 和 `spacer()` 组合收缩布局。工具栏和表单行分别用 `layout::toolbar_for(cx)`、`layout::row_for(cx)` 跟随当前语言。时间轴等固定顺序可用 `layout::toolbar()` 或 `layout::row()`。`layout::navigation` 的数组顺序和回调索引始终保持稳定。RTL 下顶部从右向左排列，侧栏指示条靠右，垂直方向仍从上向下。方向键移动焦点，Enter 确认选择。
- **局部样式**　用 `ThemeStyle::with_accent`、`with_density` 和 `with_radius` 构造主题。调用 `preview_palette(cx)` 获取副本，显式应用到需要预览的控件，其他窗口沿用原配置。启用高对比度时，局部预览保留当前无障碍配色。

通用的 `OnChange` 统一了回调签名。业务代码应根据控件选择提交时机。

| 控件 | 回调约定 |
| --- | --- |
| `Command` | `on_change` 报告高亮键。执行命令放在 `on_confirm`，过滤后仍返回原始键 |
| `Menu` | `on_change` 只在激活可用叶项时提交。移动、进入子菜单和取消均不提交 |
| `Slider` | `on_change` 用于实时预览，`on_release` 用于结束拖动时提交 |
| `TabBar` | `OnChange` 转发点击索引。重排后用业务键重新计算索引 |

对开关、分段选择和选择器，当前值由调用方传入。组件请求变更，业务视图决定是否接受。使用 `cx.listener` 时更新模型并调用 `cx.notify()`。交互回调还会收到 `&mut Window` 和 `&mut App`，可以直接打开弹层。不要在 render 中执行保存、加载或回调。

同一父元素下的交互组件必须使用不同的稳定 ID。动态列表应使用业务主键。给每个选择项一个独立键，翻译或重排标签时保留键。若标签就是唯一且稳定的值，可用 `Select::items` 简写。未选中时显示 `placeholder`。加载状态或禁用状态仍需提供能说明用途的文字。

文本由单独的输入实体保留。创建示例为 `cx.new(|cx| InputState::new(window, cx))`。`TextField::on_change` 跟随框架的 `InputEvent::Change`。调用 `set_value` 回填不触发回调，`replace_all` 会记录编辑并触发回调。请只在输入状态或组件其中一处配置占位文字。

### 新建表单状态

在视图构造时创建实体，后续渲染复用同一实体。`Combobox::state` 默认启用本地搜索。需要多选时，在构造器末尾追加 `.multiple(true)`。

```rust
use elegant_ui::prelude::*;

fn fields(w: &mut Window, cx: &mut App)
    -> (Entity<ComboboxState>, Entity<TextareaState>, Entity<SliderState>)
{
    let city = cx.new(|cx| Combobox::state([
        ComboItem::new("hz", "杭州"),
        ComboItem::new("sh", "上海"),
    ], w, cx));
    let notes = cx.new(|cx| TextareaState::new(w, cx).rows(3));
    let volume = cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(42.));
    (city, notes, volume)
}
```

`Combobox` 按标题和键筛选，忽略大小写。`ComboItem::new("sh", "上海").trailing("华东")` 的“华东”只显示在选项右侧，不参与搜索。`search_placeholder`、`empty_text` 和 `menu_max_h` 分别设置搜索提示、空结果提示和列表最大高度。

使用 `on_open_change(|open, window, cx| ...)` 监听展开和关闭。回调在触发器渲染结束后执行。需要动态数据的视图可以在展开时请求数据，在关闭时取消请求。使用 `state.set_items(SearchableVec::new(items), window, cx)` 更新列表。如果加载期间用户已经输入文字，用 `state.query(cx)` 读取搜索词，更新列表后调用 `state.set_query(query, window, cx)` 重新筛选。

在 `FormField::new().label("名称").required(true)` 后追加 `.child(TextField::new(&name))`。输入无效时设置 `.error("请输入名称")`。`Form::on_submit` 添加提交按钮，子控件未处理的 Enter 也会触发该操作。可参考 [Gallery 的表单和选择控件](gallery/src/essentials.rs) 及 [独立视图交互测试](tests/essentials.rs)。

### 图标与按压反馈

普通 `Button` 的图标根据名称选择悬停动作。同一按钮更换图标时请保持按钮 ID 不变，例如在 `EyeIcon` 和 `EyeOffIcon` 之间切换。不同控件的 ID 需要在各自的父元素内唯一。开启“减少动效”时直接显示目标状态。

自定义可点击内容可以保留 GPUI Kit 的 `base::Button`。导入 `elegant_ui::ButtonExt`，在设置好内容和禁用状态后调用 `.with_feedback()`，为整个点击区域添加悬停和按压反馈。该方法保留原控件的焦点、热区和点击处理。可参考 [Gallery 中的键帽示例](gallery/src/samples.rs)。

### 加载按钮

```rust
use elegant_ui::prelude::*;

fn check_button(checking: bool) -> Button {
    Button::new("check-update")
        .icon("RefreshIcon")
        .label("检查更新")
        .loading(checking)
}
```

`checking` 由宿主管理，操作开始时置为 `true`，结束后置为 `false` 并通知视图重绘。普通和幽灵按钮的加载环使用主题强调色，强调和危险按钮沿用各自的前景色。默认图标占位为 16 像素，加载环为 14 像素。开启“减少动效”后仅显示静态图标和加载环。

### 搜索框

使用空占位的 `InputState`，通过组件传入提示文案，避免与编辑器的内置占位文字重叠。快捷键只在未输入、未聚焦且宽度足够时显示。使用 `clearable(false)` 可以关闭清除按钮。Gallery 顶栏的快捷键处理见 [shortcuts](gallery/src/lib.rs)。

```rust
use elegant_ui::prelude::*;

fn search(state: &Entity<InputState>) -> impl IntoElement {
    div().w_full().max_w(px(384.)).child(
        SearchField::new(state)
            .placeholder("搜索项目")
            .shortcut("Ctrl+F")
    )
}
```

### 列表、树和可调面板

初始化时创建状态，渲染时复用实体。列表和树的 `on_change` 在有效选中键变化时调用，包含宿主主动变更。需要每次点击都执行的动作可使用列表的 `on_confirm`。

```rust
use elegant_ui::prelude::*;

fn views(w: &mut Window, cx: &mut App) -> (Entity<ListState>, Entity<TreeState>, Entity<ResizableState>) {
    let list = cx.new(|cx| List::state([
        ListItem::new("intro", "简介").detail("文档"),
        ListItem::new("design", "设计稿").icon("FolderIcon"),
    ], w, cx).searchable(true));
    let tree = cx.new(|cx| TreeState::new(cx).items(vec![
        TreeItem::new("docs", "文档").child(TreeItem::new("readme", "使用说明")),
    ]));
    let panels = cx.new(|_| ResizableState::default());
    (list, tree, panels)
}
```

`List`、`Tree`、`VirtualList` 和 `Resizable` 需要父级提供可用高度。虚拟列表接收 `Rc<Vec<Size<Pixels>>>`，每条尺寸的高度要与实际行高一致。尺寸不变时复用同一个 `Rc`。框架可能为测量提前构建一行，请把业务操作留在事件回调里。完整示例见 [controls.rs](gallery/src/controls.rs)。

### 复用有状态的片段

`layout::instance(id, cx, build)` 在父元素的 ID 生效后执行构建闭包。Gallery 的有状态示例通过它隔离 `use_keyed_state`。单个实例使用 `sample(w, cx)`，循环内用 `sample_with_id(key, cx)` 传入稳定业务键。需要跨页面保留草稿时，请由宿主持有实体。

### 动态明细与异步校验

[库存编辑器](tools/acceptance/inventory.rs)用商品 ID 找到详情，再按批次 ID 生成 `A/stock`、`A/reserved` 这样的稳定字段路径。位置只用于当前投影中的点击和定位。

1. `FormModel::edit_fields` 一次修改一个批次，同时传入关联和已删除的字段路径。改库存时也清除依赖它的预留量错误。只重排时保留对应批次的错误。筛选暂时隐藏的字段仍参与整单校验。永久删除或明确不参与提交的字段同时从草稿和错误集合移除。
2. `begin_validation` 返回请求令牌。检查开始时保存草稿快照，收到结果时先调用 `resolve_validation`。只有返回 `true` 才处理结果。编辑、取消、重置、后续检查和销毁都会使旧令牌失效。复制表单保留已确定的错误，副本不继承在途校验。
3. `submit` 在检查未结束或保存中返回 `Ok(None)`，不发起写入。校验失败时先返回本地首错，再考虑异步错误。界面按显示顺序合并多类提示时，焦点与文字应使用同一字段。先恢复该字段所在的页和折叠区域，再用 `DataGridState::focus_cell` 定位。已有单元格输入时先确认或取消，避免覆盖组字。
4. 整单写入成功才调用 `finish(Ok(()))`。服务端回传新版本时也可用该快照重建表单。失败用 `finish(Err(...))` 保留草稿。离开前同时检查 `is_dirty()` 和 `DataGridState::is_editing()`。确认放弃后先 `reset` 再同步输入实体。保存中不可重置。

### 分页数据源

[商品目录](tools/acceptance/inventory/catalog.rs)用 Grid 呈现商品，[告警记录](tools/acceptance/monitor/alerts.rs)用 DataTable 委托呈现告警。它们都需要把请求范围、查询条件和总量关联起来，用同一套规则拒绝迟到的结果。业务查询、稳定键、认证和实际 I/O 由应用负责。

| 操作 | `flow::PagedResource<Q, T, E>` 的约定 |
| --- | --- |
| 定位行 | `request(query, row)` 按非零页长对齐，任务读取 `query()` 和左闭右开区间 `range()`。查询值应包含数据源、过滤、排序和影响顺序的版本。相同在途请求与命中缓存均返回 `None`，由 `state()` 区分。 |
| 更新视图 | 发出请求后就按 `rows()` 更新可操作的数据，加载时清除旧页。用商品键或 `TableDelegate::row_key` 恢复选择，不能沿用行号。 |
| 接收结果 | `resolve(job, Ok((total, rows)))` 中总量是过滤后全部记录数，最后一页允许不足一页。长度不符返回 `PageError::RowCount` 状态，加载失败不会显示半页。返回值仅表示是否接收了本次结果。 |
| 快速跳转 | 只有最新请求可改变总量、错误与缓存。后台可检查 `is_cancelled()` 提前停止。应用仍需终止可取消的网络任务。`cancel` 取消未决请求，`retry` 绕过缓存重试当前页。 |
| 缓存失效 | 限定最近使用的页数，容量 0 仅保留当前结果。换查询或总量变化时清空旧缓存。同总量的数据被写入或重排后，调用 `invalidate` 再重试，或更换查询版本。 |

完整接入步骤见[独立应用](CONTRIBUTING.md#解包后的独立应用)，可执行的小型示例见[分页模块](src/flow/pages.rs)和[状态测试](tests/flow.rs)。

## 尺寸和变体

使用 GPUI Kit 的 `Sizable` 与 `Disableable`。按钮、输入框和选择器的标准高度按 `xsmall()`、`small()`、`medium()`、`large()` 分别为 20、24、32、40 逻辑像素。也可用 `with_size(px(28.))`。开关、键帽和状态标签按同一档位调整原始比例。Spinner 接收像素时按直径处理。

- `Button::variant(Tone::Accent)` 指定主操作，其余为 Plain、Ghost 和 Danger。
- `StatusPill::variant(Status::Success)` 指定状态，`Toast::variant(ToastKind::Success)` 指定通知类型。
- `disabled(true)` 阻止受支持控件触发操作。对已创建的数字框或快捷键实体调用 `set_disabled` 时，也会结束长按或录制。

## 窗口外观

`SettingCard` 和 `Surface::setting_card` 会把绘制的卡片底色限定在该窗口的子树内。自绘卡片可通过 `theme::card_content` 让内部手风琴、分段控件和可编辑表格按实际层次计算亚克力对比度。下面的 `fill` 必须与容器实际绘制的颜色一致。透明布局不应假定存在卡片底色。

```rust
use elegant_ui::{prelude::*, theme};

fn card(fill: kit::Hsla, child: impl IntoElement) -> impl IntoElement {
    div().bg(fill).child(theme::card_content(fill, child))
}
```

`WindowFrame`、`WindowStyle` 和 `WindowChrome` 从 `elegant_ui::prelude` 导出。Windows 自绘标题栏使用 `kit::component::TitleBar::window_options()`。宿主在每次渲染时传入窗口自己的配置，切换样式无需重建窗口。

```rust
use elegant_ui::prelude::*;

fn workspace(chrome: WindowChrome) -> impl IntoElement {
    WindowFrame::new("workspace")
        .chrome(chrome)
        .title_bar(div().px_4().child("工作区"))
        .sidebar(div().w(px(200.)).child("项目"))
        .content(div().p_4().child("最近的文档"))
}
```

| 预设 | 标题栏 | 分隔线 | 侧栏边框 | 布局 |
| --- | ---: | --- | --- | --- |
| `Card` 卡片式 | 36 px | 关 | 关 | 默认，无整页底色和外框，左右和底部各留 8 px |
| `Separated` 分隔式 | 36 px | 开 | 开 | 标题栏和工作区使用不同底色 |
| `Integrated` 一体式 | 36 px | 关 | 关 | 标题栏、侧栏与内容共享底色 |

只用预设时调用 `.chrome(WindowStyle::Card)`。宿主可将下列配置传给 `.chrome(...)`，切换预设时只改 `style` 即可保留手动选择。可选字段设置为 `None` 时重新跟随样式。使用结构体字面量时以 `..Default::default()` 补齐未指定的字段。

```rust
use elegant_ui::prelude::*;

let chrome = WindowChrome {
    style: WindowStyle::Card,
    title_bar: Some(TitleBarStyle::Separated),
    title_bar_height: Some(36),
    sidebar: Some(WindowSidebar::Floating),
    sidebar_border: Some(false),
    content: Some(WindowContent::Card),
    content_radius: Some(12),
    ..Default::default()
};
```

- `title_bar` 可选 `Integrated` 或 `Separated`。高度使用 32～56 逻辑像素。`divider` 控制横线。用 `.title_bar_actions(...)` 放置始终可见的操作，系统按钮与拖动区由窗口组件处理。
- `sidebar` 可选 `Inline` 或 `Floating`。`sidebar_collapsed` 收起侧栏且不占空间。内嵌侧栏贴合窗口左侧。三种预设下，悬浮侧栏与内容区上下对齐，默认左、中、右及底部各留 8 px，顶部紧接标题栏。两块面板共用圆角和外边距。悬浮侧栏边框默认跟随内容边框，可用 `sidebar_border` 独立覆盖。相邻区域贴合时只绘制一条分隔线。
- 卡片式预设默认将 `content` 解析为 `Plain`。显式选择 `Layer` 时绘制连续内容层，选择 `Card` 时为整个工作区添加卡片底色和默认边框。可用 `content_margin`、`content_radius`（均为 0～24 逻辑像素）及 `content_border` 单独覆盖。默认卡片的顶部不再额外留白，显式指定 `content_margin` 时四边使用同一边距。圆角在内容区有底色或边框时可见。分栏时在 `.content(...)` 传入 `Resizable`。虚拟列表用 `content_size(window_size, sidebar_width)` 计算可用尺寸，传入侧栏自身宽度，不含悬浮边距，无侧栏时传入 `px(0.)`。
- Windows 原生材质由宿主通过 `ThemeStyle`、`Material` 和 `theme::mica` 应用，可与所有预设搭配。固定大小的工具窗口可搭配 `.show_maximize(false)` 和原生窗口选项 `is_resizable: false`。

Gallery 的布局覆盖项存放在 `gallery.json` 的 `chrome` 字段中，详情分栏偏好为 `splitDetails`。旧版预设会在读取时映射为兼容样式，并在下次保存时写入新值。主题文件不包含布局偏好。

## 窗口层

关闭窗口前可用 `Dialog::is_open(w, cx)` 检查当前窗口是否已有 Fluent 面板、侧边面板或 Kit 对话框，防止连续 Alt+F4 重建确认层。默认面板退出动画结束前仍视为打开。初始焦点在弹窗内部，Tab 可访问关闭按钮与内容，Esc 在内层选择器或菜单收起后才关闭弹窗并返回原焦点。

先调用 `elegant_ui::init(cx)`，再用 `kit::open_window` 打开窗口。若自行调用底层开窗接口，需用 `kit::base::Root` 包裹视图。基础控件不要求业务视图继承或嵌套 `Surface<T>`。独立弹层在内部复用原有的弹层处理逻辑，宿主无需提供业务模型。未找到插件时，`Dialog::show` 与 `Menu::show_at` 返回 false，`Toast::show` 返回 None。

```rust
use elegant_ui::prelude::*;

fn open_editor(w: &mut Window, cx: &mut App) {
    Dialog::new("说明", |_, _| div().child("可滚动的正文"))
        .footer(|_, _| {
            Button::new("close").label("关闭").variant(Tone::Accent)
                .on_click(|_, w, cx| dismiss_dialog(w, cx))
        })
        .on_enter(dismiss_dialog)
        .sheet().width(px(360.)).show(w, cx);
}
```

`footer` 固定在滚动区域外。`on_enter` 只在面板自身聚焦时执行，嵌套输入框和下拉框可单独处理 Enter。窗口层在反复渲染时可能多次调用内容构造器。应预先创建需要跨帧保存的实体，在构造器中克隆句柄。通知可使用 `duration`、`action`、`title`，也可保留返回的 ID 后调用 `dismiss_toast`。

## 兼容与迁移

在 0.x 兼容版本线内保留已发布入口。弃用时保留旧实现或转发到新入口，使用 `#[deprecated(since = "版本号", note = "迁移方法")]`，在本节记录替代调用。至少经过一个包含弃用提示的发布版本，才考虑在下一条不兼容版本线移除。1.0 起移除需要主版本升级。当前自动检查按兼容变更执行，单独修改版本号不会放宽检查。版本规划和弃用窗口由维护者审核。

### 从 0.1.0 升级到 0.1.1 候选

保留原有 GPUI Kit 1.2.0 依赖、默认功能、主题格式和已有调用。只有采用新能力时才需修改宿主。可以先使用路径依赖指向候选包解压目录。升级前保留宿主清单、锁文件和一份可恢复的配置。检查下列变化后，再按[独立宿主验证步骤](CONTRIBUTING.md#升级与回退演练)运行。

- 输入控件的 `on_change` 按编辑时的值发送。空操作不产生更改通知。依赖未更改按键的代码应使用 `on_event`。原有 Enter 提交路径保留。
- 动态表单与分页均为可选项，简单表单继续使用 `edit`、`submit` 和 `finish`。恢复选择时如需按业务键回填可用 `Grid::set_selected_key`，该操作不会额外派发用户选择事件。
- 使用 `layout::toolbar_for(cx)` 获得跟随阅读方向的工具栏。固定物理顺序的时间轴仍用 `layout::toolbar()`。密集阶梯曲线、材质回退与错误文字会有可见差异，按新版本重新核对截图。
- 回退时一并恢复尚未使用新接口的应用代码、旧清单和锁文件，再执行 `cargo build --locked`。直接依赖可用 `elegant-ui = "=0.1.0"` 精确锁定。不要把候选源码里的新 API 复制到仍使用 0.1.0 的宿主。

### 0.1.0 首发前的调整

- `FormField` 现在封装 Kit 字段。链式设置、布局与插槽照常使用。字段组提供名称和本地化必填说明，非空错误通过状态区域报告。自定义标签请为控件提供可读名称，必填校验由宿主执行。
- `Form::child` 和 `Form::children` 同时接受 `FormField` 和原生 `kit::component::form::Field`。以前依赖类型别名的显式赋值可写成 `let field: kit::component::form::Field = FormField::new().into();`。混合数组先转换成同一类型。调用 `child` 时直接传字段。

- **结构体初始化有源码兼容性变化**。对外公开字段的结构体使用 `#[non_exhaustive]`。其他 crate 无法再用结构体字面量或 `..Default::default()` 构造这类值，模式匹配要保留 `..`。已有字段仍可读写。配置文件格式保持不变。
- 主题从 `ThemeStyle::default()` 起步，然后设置 `style.radius`、`style.density` 和 `style.tokens.spacing`。颜色和动效同理。样例见 [themed.rs](examples/themed.rs)。数据和事件可用 `Property::new`、`CellEdit::new`、`Candle::new`、`Spring::new`、`treemap::Item::new` 等。应用应通过 `Palette::current` 获取正在使用的色板。
- `PropertyGrid::group` 用字段中最小的稳定键标识固定分组，忽略空集合。字段可能增删或多个组使用相同字段键时，显式指定不同的组键。字段回调仍返回原始键值，跨组同名的属性应由宿主在字段键上区分。
- `AutoComplete` 按建议文本保留当前项，在一批结果中去重。输入变化重置高亮，结果异步重排不会改变正在确认的建议。
- `Chart::unit("件")` 添加读屏单位，`legend(true)` 为分类图添加带数值的换行图例。环形图忽略非正值，图例和扇区使用相同的序列索引。宿主负责预留图例高度，连续时间序列仍使用 `TimePlot`。
- 在 `Root` 下，GPUI 的 rem 布局与主题字号同步。默认字号 13 时每 rem 仍是 16 逻辑像素。自定义控件已经使用 rem 时，避免再乘一次字号比例。

- 旧的 `Surface::btn`、`switch`、`segments`、`state_pill`、`keycaps`、`text_field` 和 `setting_card` 可以继续使用。迁移时用链式配置替代位置参数。
- 旧的 `Surface::select` 系列以索引为值，保留动态重列和被覆盖设置等行为。迁移到 `Select` 时将索引映射换成稳定键。
- 业务扩展默认关闭。需要设备、监控、历史或任务表单的项目可启用 `features = ["models"]`，从 `elegant_ui::models` 导入。业务模块路径和 `patterns::CorePicker`、`dialogs::TaskForm` 等入口在此功能下提供。默认库与精简库都提供完整的通用控件。
- 表格列在所有配置下都只使用显式热力规则。原有项目可以写 `Column::new("cpu", "CPU", px(80.)).heat_by(|v| elegant_ui::models::heat::heat_alpha("cpu", v))`。通用应用可提供自己的 `heat_by` 函数，值域为 0 到 1。
- `Popover::on_open_change`、`Command::on_select`、`Resizable::on_resize` 继续可用，新代码推荐 `on_change`。Kit 的 `TabBar` 在导入 `OnChange` 后也支持该方法。命令真正执行时使用 `on_confirm`。
- `prelude` 不再传递所有底层模块名。原先通过通配导入使用 `questionnaire::QuestionnaireSubmission` 的项目，加上 `use elegant_ui::component::questionnaire;` 即可。组件样式助手可显式导入 `elegant_ui::widgets`。原始主题配置、菜单焦点记录和插件安装函数属于内部实现。
- [最小程序](examples/minimal.rs) 展示完整的普通视图接入。[画廊](GALLERY.md) 展示两种接口并存，画廊代码片段中的 `View` 是示例宿主类型。
