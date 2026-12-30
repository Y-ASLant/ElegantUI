# GPUI Kit 与 ElegantUI 入口对照

按[十二项质量标准](QUALITY.md)分别核对公开入口、独立用例、组合行为和无障碍。各项证据范围在对应清单中列出。

[GPUI Component 1.2.0](https://docs.rs/gpui-component/1.2.0/gpui_component/#modules) 公开 75 个模块。这里用 1.2.0 作为模块对照目录。[Cargo.lock](Cargo.lock) 中的 GPUI Kit、Base 和 Component 统一使用 1.2.0。下表按模块归类，每项只计算一次，末尾另列 5 个基础设施模块。

从 [逐模块接口对照](docs/kit-parity.md) 查看公开名称、构造器、属性和事件入口。75 个模块都按原名从 `elegant_ui::component` 导出，包含 70 个功能模块和 5 个基础设施模块。Gallery 的 216 个示例包含组合页面、动效和性能案例，示例数与组件数分开统计。

[官方主题清单](docs/kit-catalog.tsv)记录 80 个文档主题的代表入口、使用说明和可运行示例。清单按主题计数，同一模块可以包含多个主题。其中 71 个主题对应可独立导出的 Gallery 示例，另 9 个使用[标准控件](examples/standard_controls.rs)和[导出流程](examples/export_review.rs)。参见[标准组件接入指南](docs/kit-guide.md)。

运行 `mise dx` 可核对[配置面板](docs/inspector-coverage.md)、组件文档和最小示例，在独立宿主编译程序与组件片段，并测试表单中的键鼠操作。验收结论按可导入、可编译、交互回放和实机验证分别记录。

`mise api-check` 会检查清单中的文件与示例 ID，并编译仅依赖 ElegantUI 的外部项目。升级时运行 `python -B -X utf8 tools/kit_catalog.py --upstream` 对比官方目录。CI 在锁文件或清单变动时执行同一检查。新旧 Kit 的公开签名差异保存在 `target/api-check/kit-<提交号>.json`，需逐项复核新增方法与回调的行为。

### 如何选择入口

| 需要 | 推荐写法 | 能力边界 |
| --- | --- | --- |
| Fluent 外观、统一的受控回调 | `component::Button`、`component::Select` | 使用项目的设计令牌、稳定键和事件约定 |
| 原生类型、委托或自定义插槽 | `component::button::Button`、`component::select::Select` | 直接使用 Kit 原类型，保留原泛型、trait、事件和平台行为 |
| 保留 Fluent 输入外框，配置底层编辑器 | `TextField::configure_input` | 可配置原生 token、输入建议和编辑行为。宿主仍需保留同一个输入实体 |

例如，导入 `use elegant_ui::component::{Button, button::Button as KitButton};` 后可以在同一视图使用两种按钮。按钮组的子项为 `KitButton`，也可用别名 `GroupButton`。使用命名导入可以避免 `component::*` 与应用自己的 `theme`、`input` 等模块重名。

### 同名类型如何选

[导出预览](examples/export_review.rs) 将步骤、单选组、带搜索的选择框和确认弹窗放在同一窗口。运行 `cargo run --locked --example export_review`。下列五组分别校验实际的 Kit 类型路径，原有数值、列表和表格 API 保持可用。

| 用途 | Kit 模块 | 扁平入口 | 相关入口 |
| --- | --- | --- | --- |
| 流程步骤 | `stepper::Stepper` | `StepIndicator`、`StepperItem` | 数字增减用 `Stepper` |
| 受控单选组 | `radio::RadioGroup` | `RadioButtonGroup`，子项用 `GroupRadio` | 基础交互用 `RadioGroup` |
| 搜索选择状态 | `searchable_list::SearchableListState` | `SearchableSelectionState` | 虚拟列表的委托状态用 `SearchableListState` |
| 组合式表格 | `table::Table` | `Table`、`TableHead`、`TableRow`、`TableCell` 等 | 大数据委托用 `DataTable` |
| 数据列选项 | `table::Column` | `TableColumn` | 指标表用 `Column` |

### 行为对照

| 任务 | Fluent 入口 | 回归验证 |
| --- | --- | --- |
| 输入间隔 | [带单位输入](examples/gallery/families.rs#L327) 的前后缀与可编辑文本分开。输入错误时显示校验边框 | 检查输入值、重复渲染后的 Change 次数和 Enter 通知 |
| 选择格式 | [可用格式选择](examples/gallery/families.rs#L362) 用 `search_placeholder` 启用键名和标签筛选，重新打开清空查询。默认保留首字符定位。多选使用 `Combobox` | 鼠标禁用项、方向键跳过、首字符定位、Esc 取消、清除与展开次数 |
| 搜索命令 | [命令面板](examples/gallery/advanced.rs#L301) 支持标题、页脚、空结果插槽和分隔线。`on_change` 报告高亮键，`on_confirm` 执行命令 | [回放](tests/advanced.rs) 检查空结果、过滤后的分组键和一次确认 |
| 路径与展开 | `BreadcrumbItem::on_click` 优先于路径的统一回调。手风琴的 `expanded` 覆盖单项 `open` | 同时检查 `on_toggle_click` 的显示索引和 `on_change` 的稳定键，跳过禁用项 |
| 应用预设 | `Dialog::trigger` 包住没有自身操作的按钮，`on_ok` 或 `on_cancel` 返回 false 保留弹窗 | [整窗回放](examples/export_review.rs) 检查筛选、取消、重新打开和应用。专项测试还覆盖拒绝关闭、焦点与嵌套 |
| 说明浮层 | [常驻说明](examples/gallery/families.rs#L393) 关闭外部点击收起，保留 Esc | 检查点击外部后内容保留、Esc 后消失 |
| 同步开关 | [状态文字与颜色](examples/gallery/families.rs#L411) 保留布尔回调，按阅读方向放置开关文字 | 输入回放断言模型更新，状态矩阵验证选中与禁用效果 |

[专项测试](tests/kit_parity.rs) 在虚拟窗口中验证以上交互。[矩阵说明](VISUAL.md#控件状态矩阵) 区分了像素验证、交互回放和需实机检查的行为。引用同一原生模块能保证类型相同，不能证明每个 Fluent 封装的所有行为都与原生版本相同。

### 配置与回调约定

- `Select::cleanable` 控制清除按钮的可见性。用 `on_clear` 清除宿主键，清除不会伪造一次选择。自定义 `Combobox::render_trigger` 时由触发器绘制清除操作。
- `TextField`、`Textarea` 可直接设置 `token`、`on_token_hover`、`on_token_click` 和边框。实体持有文本与选区。数字输入的前缀、后缀和步进器独立配置。
- `Dialog::show` 的基本面板和 `sheet()` 沿用 Fluent 宿主。设置 `centered`、`keyboard`、`content`、`on_ok` 等 Kit 模态选项后使用 Kit 对话框栈，优先于侧边面板样式。按钮由 `footer` 提供。Enter 先交给当前焦点控件。
- `DropdownButton` 可以用 `items` 和 `on_change` 接收稳定键。若指定 `button` 或 `dropdown_menu`，使用 Kit 的拆分按钮和菜单回调，请在菜单构造器中定义条目。自定义 `Popover` 触发器支持箭头、边界和触发器样式。
- `ListItem`、`BreadcrumbItem` 的行级闭包接受 `cx.listener`，捕获的数据需满足 `Send + Sync`。列表后缀每帧构建。仅在界面线程上持有的状态可以放到视图实体中。进度环 `Spinner::ease` 接受可跨线程共享且可安全展开的缓动函数。
- `Diff` 的标题、标记、批注和行内装饰共享同一个 `DiffState`。用 `on_line_hover` 获取悬停行，用 `on_text_click` 决定是否消费文本点击。`TextView` 支持自定义 Markdown 块、插件、代码块与表格操作。

### 如何复核差异

上一版对照表共列出 274 个「类型与方法名」差异。其中 214 项由 Fluent 新增同名入口，11 项由 `Disableable`、`Sizable` 提供，49 项属于上面的五组类型映射。使用 `elegant_ui::prelude::*` 会同时导入这两个 trait。对于需要原始签名的场景，可直接使用各模块的同名类型。

在仓库根目录运行 `python -B tools/kit_parity.py --check`，CI 会核对 75 个模块、51 个独立封装的公开方法名和 5 个对应原类型。更新报告无法绕过缺失入口检查。方法名相同不保证签名、默认值或所有交互相同。运行 `cargo test --locked --features ui-tests --test kit_parity --test advanced --example export_review` 验证上表中的具体行为。

## 同一模块中的组合控件

下表按具体任务列出同一模块中的其他入口，不重复计入模块总数。示例可直接生成独立的 Rust 程序。

| 模块 | 入口与示例 | 交互约定 |
| --- | --- | --- |
| button | [ButtonGroup](examples/gallery/families.rs#L112) | 复用 Kit 的连排边框和焦点行为。子项使用 `GroupButton`，`OnChange` 返回选中索引 |
| button | [Toggle](examples/gallery/families.rs#L150)、[ToggleGroup](examples/gallery/families.rs#L165) | Kit 处理激活与组内导航，ElegantUI 统一选中底色和禁用反馈。组内事件返回布尔切片 |
| input | [InputGroup](examples/gallery/families.rs#L191) | `InputGroupInput` 和 `InputGroupTextarea` 复用宿主的编辑实体。附加区支持文本和按钮 |
| input | [OtpInput](examples/gallery/families.rs#L226) | 复用 `OtpState`，输入变化和填满最后一格分别通知宿主 |
| slider | [Slider](examples/gallery/families.rs#L263) | 支持纵向、反向填充、Tab 顺序和焦点停靠 |
| progress | [ProgressCircle](examples/gallery/families.rs#L294) | 共用主题强调色，支持定值、加载状态与中央内容 |

## 使用 ElegantUI 约定的新控件（8）

这组控件接入现有主题、事件约定和 GPUI Kit 行为。组合式消息和问卷也保留了底层插槽接口。

| 官方模块 | 入口 | Gallery | 使用说明 |
| --- | --- | --- | --- |
| [`attachment`](https://docs.rs/gpui-component/1.2.0/gpui_component/attachment/) | `Attachment` | [附件](examples/gallery/communication.rs#L51) | 传输状态、进度、重试和移除由宿主驱动。 |
| [`breadcrumb`](https://docs.rs/gpui-component/1.2.0/gpui_component/breadcrumb/) | `Breadcrumb`、`BreadcrumbItem` | [面包屑](examples/gallery/general.rs#L25) | 回调返回稳定键，最后一段表示当前位置。 |
| [`clipboard`](https://docs.rs/gpui-component/1.2.0/gpui_component/clipboard/) | `Clipboard` | [复制按钮](examples/gallery/general.rs#L190) | 复制固定值或在点击时求值，支持复制回调。 |
| [`collapsible`](https://docs.rs/gpui-component/1.2.0/gpui_component/collapsible/) | `Collapsible` | [独立折叠区](examples/gallery/integrations.rs#L74) | 单区受控展开，复用手风琴的焦点和过渡。 |
| [`link`](https://docs.rs/gpui-component/1.2.0/gpui_component/link/) | `Link` | [链接](examples/gallery/general.rs#L54) | 支持键盘、本地回调和显式 URL。 |
| [`message`](https://docs.rs/gpui-component/1.2.0/gpui_component/message/) | `Message`、`MessageGroup` | [消息](examples/gallery/communication.rs#L131) | 支持头像、作者、气泡和页脚。 |
| [`questionnaire`](https://docs.rs/gpui-component/1.2.0/gpui_component/questionnaire/) | `Questionnaire` | [问卷](examples/gallery/communication.rs#L217) | 复用问卷状态、校验、前后导航和提交事件。 |
| [`rating`](https://docs.rs/gpui-component/1.2.0/gpui_component/rating/) | `Rating` | [评分](examples/gallery/general.rs#L298) | 星数、禁用状态和选值回调。 |

## 直接接入的 GPUI Kit 能力（22）

[公开入口](src/component/catalog.rs) 保留原类型、状态、委托和事件。举例来说，`TableColumn` 是通用表格的列定义，`Column` 是现有指标表的列定义。

| 官方模块 | 入口 | Gallery | 使用说明 |
| --- | --- | --- | --- |
| [`bubble`](https://docs.rs/gpui-component/1.2.0/gpui_component/bubble/) | `Bubble`、`BubbleContent` | [消息气泡](examples/gallery/communication.rs#L97) | 消息方向、外观和内容插槽。 |
| [`calendar`](https://docs.rs/gpui-component/1.2.0/gpui_component/calendar/) | `Calendar`、`CalendarState` | [日历面板](examples/gallery/integrations.rs#L46) | 独立日历面板，可与日期选择器共享日期类型。 |
| [`description_list`](https://docs.rs/gpui-component/1.2.0/gpui_component/description_list/) | `DescriptionList` | [属性列表](examples/gallery/general.rs#L154) | 支持行列布局、标签宽度与跨列。 |
| [`group_box`](https://docs.rs/gpui-component/1.2.0/gpui_component/group_box/) | `GroupBox` | [分组框](examples/gallery/general.rs#L126) | 支持标题、子元素、页脚和边框变体。 |
| [`hover_card`](https://docs.rs/gpui-component/1.2.0/gpui_component/hover_card/) | `HoverCard` | [悬停卡片](examples/gallery/general.rs#L205) | 独立触发器，可设置进入与离开延时。 |
| [`live_region`](https://docs.rs/gpui-component/1.2.0/gpui_component/live_region/) | `LiveRegion` | [动态播报](examples/gallery/general.rs#L278) | 显示变化文字并向辅助技术发布公告。 |
| [`marker`](https://docs.rs/gpui-component/1.2.0/gpui_component/marker/) | `Marker` | [内容标记](examples/gallery/general.rs#L317) | 内容位置、分隔线和加载状态。 |
| [`message_scroller`](https://docs.rs/gpui-component/1.2.0/gpui_component/message_scroller/) | `MessageScroller` | [消息滚动](examples/gallery/communication.rs#L178) | 支持分页插入、尾部跟随和跳转。 |
| [`native_menu`](https://docs.rs/gpui-component/1.2.0/gpui_component/native_menu/) | `NativeMenu` | [原生菜单](examples/gallery/communication.rs#L329) | 接收 GPUI Action，菜单外观由平台提供。 |
| [`notification`](https://docs.rs/gpui-component/1.2.0/gpui_component/notification/) | `Notification`、`WindowExt` | [通知中心](examples/gallery/integrations.rs#L91) | 应用内消息队列与通知操作。 |
| [`plot`](https://docs.rs/gpui-component/1.2.0/gpui_component/plot/) | `Plot`、`PlotElement` | [绘图原语](examples/gallery/integrations.rs#L132) | 开放比例尺、图形与自定义绘制接口。 |
| [`searchable_list`](https://docs.rs/gpui-component/1.2.0/gpui_component/searchable_list/) | `SearchableList`、`ListDelegate` | [分组搜索列表](examples/gallery/integrations.rs#L249) | 基于可搜索的 Kit List，支持分组委托，底层下拉框接口见 searchable_list 模块。 |
| [`separator`](https://docs.rs/gpui-component/1.2.0/gpui_component/separator/) | `Separator` | [分隔线](examples/gallery/general.rs#L77) | 水平、垂直、虚线与带标签的分隔线。 |
| [`setting`](https://docs.rs/gpui-component/1.2.0/gpui_component/setting/) | `Settings`、`SettingPage` | [设置页](examples/gallery/integrations.rs#L278) | 按页组织字段和分组，支持搜索与重置。 |
| [`sheet`](https://docs.rs/gpui-component/1.2.0/gpui_component/sheet/) | `Sheet`、`WindowExt` | [多方向抽屉](examples/gallery/integrations.rs#L342) | 可从四个方向打开，大小可调整。 |
| [`shimmer`](https://docs.rs/gpui-component/1.2.0/gpui_component/shimmer/) | `ShimmerText`、`ShimmerStyle` | [文字流光](examples/gallery/general.rs#L353) | 支持一次播放、反向和高亮颜色。 |
| [`speech`](https://docs.rs/gpui-component/1.2.0/gpui_component/speech/) | `SpeechButton`、`SpeechState` | [语音输入](examples/gallery/communication.rs#L292) | 音频源和识别器均可注入，Gallery 使用模拟输入。 |
| [`status_bar`](https://docs.rs/gpui-component/1.2.0/gpui_component/status_bar/) | `StatusBar` | [状态栏](examples/gallery/general.rs#L245) | 左右区域可放置任意控件。 |
| [`tab`](https://docs.rs/gpui-component/1.2.0/gpui_component/tab/) | `TabBar`、`Tab` | [标签栏](examples/gallery/integrations.rs#L398) | 支持点击切换和拖动重排。 |
| [`table`](https://docs.rs/gpui-component/1.2.0/gpui_component/table/) | `Table`、`TableColumn`、`DataTable`、`TableDelegate` | [通用数据表](examples/gallery/integrations.rs#L528) | 委托负责单元格、排序和可访问文本，列类型为 TableColumn。 |
| [`toolbar`](https://docs.rs/gpui-component/1.2.0/gpui_component/toolbar/) | `Toolbar`、`ToolbarGroup` | [分组工具栏](examples/gallery/integrations.rs#L562) | 按组组织操作并统一尺寸。 |
| [`tooltip`](https://docs.rs/gpui-component/1.2.0/gpui_component/tooltip/) | `Tooltip` | [自定义提示](examples/gallery/integrations.rs#L605) | 支持自定义内容和按键提示。 |

## 已有组件与能力（40）

| 官方模块 | ElegantUI 入口 | Gallery |
| --- | --- | --- |
| [`accordion`](https://docs.rs/gpui-component/1.2.0/gpui_component/accordion/) | `Accordion` | [手风琴](examples/gallery/controls.rs#L90) |
| [`alert`](https://docs.rs/gpui-component/1.2.0/gpui_component/alert/) | `Alert` | [内联提示](examples/gallery/essentials.rs#L297) |
| [`avatar`](https://docs.rs/gpui-component/1.2.0/gpui_component/avatar/) | `Avatar` | [头像](examples/gallery/controls.rs#L117) |
| [`badge`](https://docs.rs/gpui-component/1.2.0/gpui_component/badge/) | `Badge` | [徽标](examples/gallery/essentials.rs#L265) |
| [`button`](https://docs.rs/gpui-component/1.2.0/gpui_component/button/) | `Button`、`DropdownButton` | [按钮](examples/gallery/samples.rs#L1761) |
| [`carousel`](https://docs.rs/gpui-component/1.2.0/gpui_component/carousel/) | `Carousel` | [轮播](examples/gallery/advanced.rs#L613) |
| [`chart`](https://docs.rs/gpui-component/1.2.0/gpui_component/chart/) | `Chart` | [通用图表](examples/gallery/advanced.rs#L499) |
| [`checkbox`](https://docs.rs/gpui-component/1.2.0/gpui_component/checkbox/) | `Checkbox` | [复选框](examples/gallery/essentials.rs#L73) |
| [`color_picker`](https://docs.rs/gpui-component/1.2.0/gpui_component/color_picker/) | `ColorPicker` | [颜色选择器](examples/gallery/patterns.rs#L206) |
| [`combobox`](https://docs.rs/gpui-component/1.2.0/gpui_component/combobox/) | `Combobox` | [可搜索选择框](examples/gallery/essentials.rs#L160) |
| [`command`](https://docs.rs/gpui-component/1.2.0/gpui_component/command/) | `Command` | [命令面板](examples/gallery/advanced.rs#L301) |
| [`date_picker`](https://docs.rs/gpui-component/1.2.0/gpui_component/date_picker/) | `DatePicker` | [日期选择](examples/gallery/patterns.rs#L180) |
| [`dialog`](https://docs.rs/gpui-component/1.2.0/gpui_component/dialog/) | `Dialog` | [窗口对话框](examples/gallery/api.rs#L187) |
| [`diff`](https://docs.rs/gpui-component/1.2.0/gpui_component/diff/) | `Diff` | [代码差异](examples/gallery/advanced.rs#L235) |
| [`dock`](https://docs.rs/gpui-component/1.2.0/gpui_component/dock/) | `Dock` | [停靠面板](examples/gallery/advanced.rs#L130) |
| [`empty`](https://docs.rs/gpui-component/1.2.0/gpui_component/empty/) | `Empty` | [空状态](examples/gallery/controls.rs#L244) |
| [`form`](https://docs.rs/gpui-component/1.2.0/gpui_component/form/) | `Form`、`FormField` | [表单](examples/gallery/essentials.rs#L200) |
| [`grid_layout`](https://docs.rs/gpui-component/1.2.0/gpui_component/grid_layout/) | `GridLayout` | [自由网格](examples/gallery/advanced.rs#L395) |
| [`input`](https://docs.rs/gpui-component/1.2.0/gpui_component/input/) | `TextField`、`Textarea`、`Editor` | [输入框](examples/gallery/samples.rs#L1826) |
| [`kbd`](https://docs.rs/gpui-component/1.2.0/gpui_component/kbd/) | `Keycaps` | [快捷键](examples/gallery/samples.rs#L1951) |
| [`label`](https://docs.rs/gpui-component/1.2.0/gpui_component/label/) | `Label` | [字段标签](examples/gallery/essentials.rs#L242) |
| [`list`](https://docs.rs/gpui-component/1.2.0/gpui_component/list/) | `List`、`VirtualList` | [可搜索列表](examples/gallery/controls.rs#L448) |
| [`menu`](https://docs.rs/gpui-component/1.2.0/gpui_component/menu/) | `Menu`、`Surface::show_menu` | [操作菜单](examples/gallery/layers.rs#L18) |
| [`pagination`](https://docs.rs/gpui-component/1.2.0/gpui_component/pagination/) | `Pagination` | [分页](examples/gallery/controls.rs#L154) |
| [`popover`](https://docs.rs/gpui-component/1.2.0/gpui_component/popover/) | `Popover` | [浮层](examples/gallery/essentials.rs#L390) |
| [`progress`](https://docs.rs/gpui-component/1.2.0/gpui_component/progress/) | `Progress` | [进度条](examples/gallery/essentials.rs#L329) |
| [`radio`](https://docs.rs/gpui-component/1.2.0/gpui_component/radio/) | `Radio`、`RadioGroup`、`RadioButtonGroup` | [单选框](examples/gallery/essentials.rs#L109) |
| [`resizable`](https://docs.rs/gpui-component/1.2.0/gpui_component/resizable/) | `Resizable` | [可调面板](examples/gallery/controls.rs#L389) |
| [`scroll`](https://docs.rs/gpui-component/1.2.0/gpui_component/scroll/) | `scrollbar::scrollbar` | [滚动滑块](examples/gallery/inputs.rs#L445) |
| [`select`](https://docs.rs/gpui-component/1.2.0/gpui_component/select/) | `Select` | [下拉选择](examples/gallery/samples.rs#L1903) |
| [`sidebar`](https://docs.rs/gpui-component/1.2.0/gpui_component/sidebar/) | `Sidebar` | [可折叠侧栏](examples/gallery/controls.rs#L325) |
| [`skeleton`](https://docs.rs/gpui-component/1.2.0/gpui_component/skeleton/) | `Skeleton` | [骨架屏](examples/gallery/controls.rs#L279) |
| [`slider`](https://docs.rs/gpui-component/1.2.0/gpui_component/slider/) | `Slider` | [滑块](examples/gallery/essentials.rs#L137) |
| [`spinner`](https://docs.rs/gpui-component/1.2.0/gpui_component/spinner/) | `Spinner` | [加载指示器](examples/gallery/samples.rs#L2059) |
| [`stepper`](https://docs.rs/gpui-component/1.2.0/gpui_component/stepper/) | `StepIndicator`、`Stepper` | [流程步骤](examples/export_review.rs)、[数字步进](examples/gallery/inputs.rs#L169) |
| [`switch`](https://docs.rs/gpui-component/1.2.0/gpui_component/switch/) | `Switch` | [开关](examples/gallery/samples.rs#L1786) |
| [`tag`](https://docs.rs/gpui-component/1.2.0/gpui_component/tag/) | `Tag` | [标签](examples/gallery/essentials.rs#L428) |
| [`text`](https://docs.rs/gpui-component/1.2.0/gpui_component/text/) | `TextView` | [富文本](examples/gallery/advanced.rs#L464) |
| [`time_field`](https://docs.rs/gpui-component/1.2.0/gpui_component/time_field/) | `TimeField` | [时间输入](examples/gallery/controls.rs#L214) |
| [`tree`](https://docs.rs/gpui-component/1.2.0/gpui_component/tree/) | `Tree` | [树形控件](examples/gallery/controls.rs#L438) |

## 基础设施（5）

[`animation`](https://docs.rs/gpui-component/1.2.0/gpui_component/animation/)、[`global_state`](https://docs.rs/gpui-component/1.2.0/gpui_component/global_state/)、[`highlighter`](https://docs.rs/gpui-component/1.2.0/gpui_component/highlighter/)、[`history`](https://docs.rs/gpui-component/1.2.0/gpui_component/history/)、[`theme`](https://docs.rs/gpui-component/1.2.0/gpui_component/theme/) 分别负责动画、全局状态、语法高亮、编辑历史和主题。图标及虚拟列表通过公开类型提供，不另外增加模块数。
