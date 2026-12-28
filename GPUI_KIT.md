# GPUI Kit 与 ElegantUI 入口对照

[GPUI Component 1.1.0](https://docs.rs/gpui-component/1.1.0/gpui_component/#modules) 公开 75 个模块。这里用 1.1.0 作为模块对照目录。[Cargo.lock](Cargo.lock) 中的 GPUI Kit、Base 和 Component 统一使用 1.1.0。下表按模块归类，每项只计算一次，末尾另列 5 个基础设施模块。

从 [逐模块接口对照](docs/kit-parity.md) 查看公开名称、构造器、属性和事件入口。75 个模块都按原名从 `elegant_ui::component` 导出，包含 70 个功能模块和 5 个基础设施模块。Gallery 的 216 个示例包含组合页面、动效和性能案例，示例数与组件数分开统计。

### 如何选择入口

| 需要 | 推荐写法 | 能力边界 |
| --- | --- | --- |
| Fluent 外观、统一的受控回调 | `component::Button`、`component::Select` | 使用项目的设计令牌、稳定键和事件约定 |
| 原生类型、委托或自定义插槽 | `component::button::Button`、`component::select::Select` | 直接使用 Kit 原类型，保留原泛型、trait、事件和平台行为 |
| 保留 Fluent 输入外框，配置底层编辑器 | `TextField::configure_input` | 可配置原生 token、输入建议和编辑行为。宿主仍需保留同一个输入实体 |

例如，导入 `use elegant_ui::component::{Button, button::Button as KitButton};` 后可以在同一视图使用两种按钮。按钮组的子项为 `KitButton`，也可用别名 `GroupButton`。使用命名导入可以避免 `component::*` 与应用自己的 `theme`、`input` 等模块重名。

### 行为对照

| 任务 | Fluent 入口 | 回归验证 |
| --- | --- | --- |
| 输入间隔 | [带单位输入](examples/gallery/families.rs#L285) 的前后缀与可编辑文本分开。输入错误时显示校验边框 | 检查输入值、重复渲染后的 Change 次数和 Enter 通知 |
| 选择格式 | [可用格式选择](examples/gallery/families.rs#L308) 用稳定键，禁用项保留在菜单中。可搜索多选使用 `Combobox` | 鼠标禁用项、方向键跳过、首字符定位、Esc 取消、清除与展开次数 |
| 说明浮层 | [常驻说明](examples/gallery/families.rs#L332) 关闭外部点击收起，保留 Esc | 检查点击外部后内容保留、Esc 后消失 |
| 同步开关 | [状态文字与颜色](examples/gallery/families.rs#L350) 保留布尔回调，按阅读方向放置开关文字 | 输入回放断言模型更新，状态矩阵验证选中与禁用效果 |

[专项测试](tests/kit_parity.rs) 在虚拟窗口中验证以上交互。[矩阵说明](VISUAL.md#控件状态矩阵) 区分了像素验证、交互回放和需实机检查的行为。引用同一原生模块能保证类型相同，不能证明每个 Fluent 封装的所有行为都与原生版本相同。

## 同一模块中的组合控件

下表按具体任务列出同一模块中的其他入口，不重复计入模块总数。示例可直接生成独立的 Rust 程序。

| 模块 | 入口与示例 | 交互约定 |
| --- | --- | --- |
| button | [ButtonGroup](examples/gallery/families.rs#L97) | 复用 Kit 的连排边框和焦点行为。子项使用 `GroupButton`，`OnChange` 返回选中索引 |
| button | [Toggle](examples/gallery/families.rs#L123)、[ToggleGroup](examples/gallery/families.rs#L138) | Kit 处理激活与组内导航，ElegantUI 统一选中底色和禁用反馈。组内事件返回布尔切片 |
| input | [InputGroup](examples/gallery/families.rs#L164) | `InputGroupInput` 和 `InputGroupTextarea` 复用宿主的编辑实体。附加区支持文本和按钮 |
| input | [OtpInput](examples/gallery/families.rs#L195) | 复用 `OtpState`，输入变化和填满最后一格分别通知宿主 |
| slider | [Slider](examples/gallery/families.rs#L229) | 支持纵向、反向填充、Tab 顺序和焦点停靠 |
| progress | [ProgressCircle](examples/gallery/families.rs#L256) | 共用主题强调色，支持定值、加载状态与中央内容 |

## 使用 ElegantUI 约定的新控件（8）

这组控件接入现有主题、事件约定和 GPUI Kit 行为。组合式消息和问卷也保留了底层插槽接口。

| 官方模块 | 入口 | Gallery | 使用说明 |
| --- | --- | --- | --- |
| [`attachment`](https://docs.rs/gpui-component/1.1.0/gpui_component/attachment/) | `Attachment` | [附件](examples/gallery/communication.rs#L49) | 传输状态、进度、重试和移除由宿主驱动。 |
| [`breadcrumb`](https://docs.rs/gpui-component/1.1.0/gpui_component/breadcrumb/) | `Breadcrumb`、`BreadcrumbItem` | [面包屑](examples/gallery/general.rs#L23) | 回调返回稳定键，最后一段表示当前位置。 |
| [`clipboard`](https://docs.rs/gpui-component/1.1.0/gpui_component/clipboard/) | `Clipboard` | [复制按钮](examples/gallery/general.rs#L188) | 复制固定值或在点击时求值，支持复制回调。 |
| [`collapsible`](https://docs.rs/gpui-component/1.1.0/gpui_component/collapsible/) | `Collapsible` | [独立折叠区](examples/gallery/integrations.rs#L72) | 单区受控展开，复用手风琴的焦点和过渡。 |
| [`link`](https://docs.rs/gpui-component/1.1.0/gpui_component/link/) | `Link` | [链接](examples/gallery/general.rs#L52) | 支持键盘、本地回调和显式 URL。 |
| [`message`](https://docs.rs/gpui-component/1.1.0/gpui_component/message/) | `Message`、`MessageGroup` | [消息](examples/gallery/communication.rs#L129) | 支持头像、作者、气泡和页脚。 |
| [`questionnaire`](https://docs.rs/gpui-component/1.1.0/gpui_component/questionnaire/) | `Questionnaire` | [问卷](examples/gallery/communication.rs#L211) | 复用问卷状态、校验、前后导航和提交事件。 |
| [`rating`](https://docs.rs/gpui-component/1.1.0/gpui_component/rating/) | `Rating` | [评分](examples/gallery/general.rs#L282) | 星数、禁用状态和选值回调。 |

## 直接接入的 GPUI Kit 能力（22）

[公开入口](src/component/catalog.rs) 保留原类型、状态、委托和事件。举例来说，`TableColumn` 是通用表格的列定义，`Column` 是现有指标表的列定义。

| 官方模块 | 入口 | Gallery | 使用说明 |
| --- | --- | --- | --- |
| [`bubble`](https://docs.rs/gpui-component/1.1.0/gpui_component/bubble/) | `Bubble`、`BubbleContent` | [消息气泡](examples/gallery/communication.rs#L95) | 消息方向、外观和内容插槽。 |
| [`calendar`](https://docs.rs/gpui-component/1.1.0/gpui_component/calendar/) | `Calendar`、`CalendarState` | [日历面板](examples/gallery/integrations.rs#L44) | 独立日历面板，可与日期选择器共享日期类型。 |
| [`description_list`](https://docs.rs/gpui-component/1.1.0/gpui_component/description_list/) | `DescriptionList` | [属性列表](examples/gallery/general.rs#L152) | 支持行列布局、标签宽度与跨列。 |
| [`group_box`](https://docs.rs/gpui-component/1.1.0/gpui_component/group_box/) | `GroupBox` | [分组框](examples/gallery/general.rs#L124) | 支持标题、子元素、页脚和边框变体。 |
| [`hover_card`](https://docs.rs/gpui-component/1.1.0/gpui_component/hover_card/) | `HoverCard` | [悬停卡片](examples/gallery/general.rs#L200) | 独立触发器，可设置进入与离开延时。 |
| [`live_region`](https://docs.rs/gpui-component/1.1.0/gpui_component/live_region/) | `LiveRegion` | [动态播报](examples/gallery/general.rs#L262) | 显示变化文字并向辅助技术发布公告。 |
| [`marker`](https://docs.rs/gpui-component/1.1.0/gpui_component/marker/) | `Marker` | [内容标记](examples/gallery/general.rs#L301) | 内容位置、分隔线和加载状态。 |
| [`message_scroller`](https://docs.rs/gpui-component/1.1.0/gpui_component/message_scroller/) | `MessageScroller` | [消息滚动](examples/gallery/communication.rs#L172) | 支持分页插入、尾部跟随和跳转。 |
| [`native_menu`](https://docs.rs/gpui-component/1.1.0/gpui_component/native_menu/) | `NativeMenu` | [原生菜单](examples/gallery/communication.rs#L323) | 接收 GPUI Action，菜单外观由平台提供。 |
| [`notification`](https://docs.rs/gpui-component/1.1.0/gpui_component/notification/) | `Notification`、`WindowExt` | [通知中心](examples/gallery/integrations.rs#L89) | 应用内消息队列与通知操作。 |
| [`plot`](https://docs.rs/gpui-component/1.1.0/gpui_component/plot/) | `Plot`、`PlotElement` | [绘图原语](examples/gallery/integrations.rs#L129) | 开放比例尺、图形与自定义绘制接口。 |
| [`searchable_list`](https://docs.rs/gpui-component/1.1.0/gpui_component/searchable_list/) | `SearchableList`、`ListDelegate` | [分组搜索列表](examples/gallery/integrations.rs#L244) | 基于可搜索的 Kit List，支持分组委托，底层下拉框接口见 searchable_list 模块。 |
| [`separator`](https://docs.rs/gpui-component/1.1.0/gpui_component/separator/) | `Separator` | [分隔线](examples/gallery/general.rs#L75) | 水平、垂直、虚线与带标签的分隔线。 |
| [`setting`](https://docs.rs/gpui-component/1.1.0/gpui_component/setting/) | `Settings`、`SettingPage` | [设置页](examples/gallery/integrations.rs#L273) | 按页组织字段和分组，支持搜索与重置。 |
| [`sheet`](https://docs.rs/gpui-component/1.1.0/gpui_component/sheet/) | `Sheet`、`WindowExt` | [多方向抽屉](examples/gallery/integrations.rs#L337) | 可从四个方向打开，大小可调整。 |
| [`shimmer`](https://docs.rs/gpui-component/1.1.0/gpui_component/shimmer/) | `ShimmerText`、`ShimmerStyle` | [文字流光](examples/gallery/general.rs#L333) | 支持一次播放、反向和高亮颜色。 |
| [`speech`](https://docs.rs/gpui-component/1.1.0/gpui_component/speech/) | `SpeechButton`、`SpeechState` | [语音输入](examples/gallery/communication.rs#L286) | 音频源和识别器均可注入，Gallery 使用模拟输入。 |
| [`status_bar`](https://docs.rs/gpui-component/1.1.0/gpui_component/status_bar/) | `StatusBar` | [状态栏](examples/gallery/general.rs#L236) | 左右区域可放置任意控件。 |
| [`tab`](https://docs.rs/gpui-component/1.1.0/gpui_component/tab/) | `TabBar`、`Tab` | [标签栏](examples/gallery/integrations.rs#L393) | 支持点击切换和拖动重排。 |
| [`table`](https://docs.rs/gpui-component/1.1.0/gpui_component/table/) | `DataTable`、`TableDelegate` | [通用数据表](examples/gallery/integrations.rs#L517) | 委托负责单元格、排序和可访问文本，列类型为 TableColumn。 |
| [`toolbar`](https://docs.rs/gpui-component/1.1.0/gpui_component/toolbar/) | `Toolbar`、`ToolbarGroup` | [分组工具栏](examples/gallery/integrations.rs#L549) | 按组组织操作并统一尺寸。 |
| [`tooltip`](https://docs.rs/gpui-component/1.1.0/gpui_component/tooltip/) | `Tooltip` | [自定义提示](examples/gallery/integrations.rs#L592) | 支持自定义内容和按键提示。 |

## 已有组件与能力（40）

| 官方模块 | ElegantUI 入口 | Gallery |
| --- | --- | --- |
| [`accordion`](https://docs.rs/gpui-component/1.1.0/gpui_component/accordion/) | `Accordion` | [手风琴](examples/gallery/controls.rs#L85) |
| [`alert`](https://docs.rs/gpui-component/1.1.0/gpui_component/alert/) | `Alert` | [内联提示](examples/gallery/essentials.rs#L277) |
| [`avatar`](https://docs.rs/gpui-component/1.1.0/gpui_component/avatar/) | `Avatar` | [头像](examples/gallery/controls.rs#L112) |
| [`badge`](https://docs.rs/gpui-component/1.1.0/gpui_component/badge/) | `Badge` | [徽标](examples/gallery/essentials.rs#L248) |
| [`button`](https://docs.rs/gpui-component/1.1.0/gpui_component/button/) | `Button`、`DropdownButton` | [按钮](examples/gallery/samples.rs#L1760) |
| [`carousel`](https://docs.rs/gpui-component/1.1.0/gpui_component/carousel/) | `Carousel` | [轮播](examples/gallery/advanced.rs#L568) |
| [`chart`](https://docs.rs/gpui-component/1.1.0/gpui_component/chart/) | `Chart` | [通用图表](examples/gallery/advanced.rs#L467) |
| [`checkbox`](https://docs.rs/gpui-component/1.1.0/gpui_component/checkbox/) | `Checkbox` | [复选框](examples/gallery/essentials.rs#L71) |
| [`color_picker`](https://docs.rs/gpui-component/1.1.0/gpui_component/color_picker/) | `ColorPicker` | [颜色选择器](examples/gallery/patterns.rs#L193) |
| [`combobox`](https://docs.rs/gpui-component/1.1.0/gpui_component/combobox/) | `Combobox` | [可搜索选择框](examples/gallery/essentials.rs#L147) |
| [`command`](https://docs.rs/gpui-component/1.1.0/gpui_component/command/) | `Command` | [命令面板](examples/gallery/advanced.rs#L287) |
| [`date_picker`](https://docs.rs/gpui-component/1.1.0/gpui_component/date_picker/) | `DatePicker` | [日期选择](examples/gallery/patterns.rs#L167) |
| [`dialog`](https://docs.rs/gpui-component/1.1.0/gpui_component/dialog/) | `Dialog` | [窗口对话框](examples/gallery/api.rs#L185) |
| [`diff`](https://docs.rs/gpui-component/1.1.0/gpui_component/diff/) | `Diff` | [代码差异](examples/gallery/advanced.rs#L226) |
| [`dock`](https://docs.rs/gpui-component/1.1.0/gpui_component/dock/) | `Dock` | [停靠面板](examples/gallery/advanced.rs#L129) |
| [`empty`](https://docs.rs/gpui-component/1.1.0/gpui_component/empty/) | `Empty` | [空状态](examples/gallery/controls.rs#L220) |
| [`form`](https://docs.rs/gpui-component/1.1.0/gpui_component/form/) | `Form`、`FormField` | [表单](examples/gallery/essentials.rs#L187) |
| [`grid_layout`](https://docs.rs/gpui-component/1.1.0/gpui_component/grid_layout/) | `GridLayout` | [自由网格](examples/gallery/advanced.rs#L369) |
| [`input`](https://docs.rs/gpui-component/1.1.0/gpui_component/input/) | `TextField`、`Textarea`、`Editor` | [输入框](examples/gallery/samples.rs#L1821) |
| [`kbd`](https://docs.rs/gpui-component/1.1.0/gpui_component/kbd/) | `Keycaps` | [快捷键](examples/gallery/samples.rs#L1945) |
| [`label`](https://docs.rs/gpui-component/1.1.0/gpui_component/label/) | `Label` | [字段标签](examples/gallery/essentials.rs#L225) |
| [`list`](https://docs.rs/gpui-component/1.1.0/gpui_component/list/) | `List`、`VirtualList` | [可搜索列表](examples/gallery/controls.rs#L423) |
| [`menu`](https://docs.rs/gpui-component/1.1.0/gpui_component/menu/) | `Menu`、`Surface::show_menu` | [操作菜单](examples/gallery/layers.rs#L17) |
| [`pagination`](https://docs.rs/gpui-component/1.1.0/gpui_component/pagination/) | `Pagination` | [分页](examples/gallery/controls.rs#L149) |
| [`popover`](https://docs.rs/gpui-component/1.1.0/gpui_component/popover/) | `Popover` | [浮层](examples/gallery/essentials.rs#L366) |
| [`progress`](https://docs.rs/gpui-component/1.1.0/gpui_component/progress/) | `Progress` | [进度条](examples/gallery/essentials.rs#L309) |
| [`radio`](https://docs.rs/gpui-component/1.1.0/gpui_component/radio/) | `Radio`、`RadioGroup` | [单选框](examples/gallery/essentials.rs#L99) |
| [`resizable`](https://docs.rs/gpui-component/1.1.0/gpui_component/resizable/) | `Resizable` | [可调面板](examples/gallery/controls.rs#L365) |
| [`scroll`](https://docs.rs/gpui-component/1.1.0/gpui_component/scroll/) | `scrollbar::scrollbar` | [滚动滑块](examples/gallery/inputs.rs#L409) |
| [`select`](https://docs.rs/gpui-component/1.1.0/gpui_component/select/) | `Select` | [下拉选择](examples/gallery/samples.rs#L1897) |
| [`sidebar`](https://docs.rs/gpui-component/1.1.0/gpui_component/sidebar/) | `Sidebar` | [可折叠侧栏](examples/gallery/controls.rs#L301) |
| [`skeleton`](https://docs.rs/gpui-component/1.1.0/gpui_component/skeleton/) | `Skeleton` | [骨架屏](examples/gallery/controls.rs#L255) |
| [`slider`](https://docs.rs/gpui-component/1.1.0/gpui_component/slider/) | `Slider` | [滑块](examples/gallery/essentials.rs#L124) |
| [`spinner`](https://docs.rs/gpui-component/1.1.0/gpui_component/spinner/) | `Spinner` | [加载指示器](examples/gallery/samples.rs#L2048) |
| [`stepper`](https://docs.rs/gpui-component/1.1.0/gpui_component/stepper/) | `Stepper` | [数字步进](examples/gallery/inputs.rs#L143) |
| [`switch`](https://docs.rs/gpui-component/1.1.0/gpui_component/switch/) | `Switch` | [开关](examples/gallery/samples.rs#L1781) |
| [`tag`](https://docs.rs/gpui-component/1.1.0/gpui_component/tag/) | `Tag` | [标签](examples/gallery/essentials.rs#L404) |
| [`text`](https://docs.rs/gpui-component/1.1.0/gpui_component/text/) | `TextView` | [富文本](examples/gallery/advanced.rs#L432) |
| [`time_field`](https://docs.rs/gpui-component/1.1.0/gpui_component/time_field/) | `TimeField` | [时间输入](examples/gallery/controls.rs#L194) |
| [`tree`](https://docs.rs/gpui-component/1.1.0/gpui_component/tree/) | `Tree` | [树形控件](examples/gallery/controls.rs#L413) |

## 基础设施（5）

[`animation`](https://docs.rs/gpui-component/1.1.0/gpui_component/animation/)、[`global_state`](https://docs.rs/gpui-component/1.1.0/gpui_component/global_state/)、[`highlighter`](https://docs.rs/gpui-component/1.1.0/gpui_component/highlighter/)、[`history`](https://docs.rs/gpui-component/1.1.0/gpui_component/history/)、[`theme`](https://docs.rs/gpui-component/1.1.0/gpui_component/theme/) 分别负责动画、全局状态、语法高亮、编辑历史和主题。图标及虚拟列表通过公开类型提供，不另外增加模块数。
