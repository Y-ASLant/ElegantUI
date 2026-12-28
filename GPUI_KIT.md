# GPUI Kit 与 ElegantUI 入口对照

[GPUI Component 1.1.0](https://docs.rs/gpui-component/1.1.0/gpui_component/#modules) 公开 75 个模块。这里用 1.1.0 作为模块对照目录。[Cargo.lock](Cargo.lock) 中的 GPUI Kit、Base 和 Component 统一使用 1.1.0。下表按模块归类，每项只计算一次，末尾另列 5 个基础设施模块。

70 个功能模块均可通过 `elegant_ui::component` 使用下表中的对应能力，每项均有独立示例。涉及平台服务、业务数据或渲染后端的行为取决于宿主。各模块的高级选项可由 `elegant_ui::kit::component` 访问。Gallery 还包含组合页面、动效和性能案例，212 个示例与组件数量分开统计。

## 同一模块中的组合控件

下表按具体任务列出同一模块中的其他入口，不重复计入模块总数。示例可直接生成独立的 Rust 程序。

| 模块 | 入口与示例 | 交互约定 |
| --- | --- | --- |
| button | [ButtonGroup](examples/gallery/families.rs#L73) | 复用 Kit 的连排边框和焦点行为。子项使用 `GroupButton`，`OnChange` 返回选中索引 |
| button | [Toggle](examples/gallery/families.rs#L99)、[ToggleGroup](examples/gallery/families.rs#L114) | Kit 处理激活与组内导航，ElegantUI 统一选中底色和禁用反馈。组内事件返回布尔切片 |
| input | [InputGroup](examples/gallery/families.rs#L140) | `InputGroupInput` 和 `InputGroupTextarea` 复用宿主的编辑实体。附加区支持文本和按钮 |
| input | [OtpInput](examples/gallery/families.rs#L171) | 复用 `OtpState`，输入变化和填满最后一格分别通知宿主 |
| slider | [Slider](examples/gallery/families.rs#L205) | 支持纵向、反向填充、Tab 顺序和焦点停靠 |
| progress | [ProgressCircle](examples/gallery/families.rs#L232) | 共用主题强调色，支持定值、加载状态与中央内容 |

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
| [`button`](https://docs.rs/gpui-component/1.1.0/gpui_component/button/) | `Button`、`DropdownButton` | [按钮](examples/gallery/samples.rs#L1728) |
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
| [`input`](https://docs.rs/gpui-component/1.1.0/gpui_component/input/) | `TextField`、`Textarea`、`Editor` | [输入框](examples/gallery/samples.rs#L1789) |
| [`kbd`](https://docs.rs/gpui-component/1.1.0/gpui_component/kbd/) | `Keycaps` | [快捷键](examples/gallery/samples.rs#L1913) |
| [`label`](https://docs.rs/gpui-component/1.1.0/gpui_component/label/) | `Label` | [字段标签](examples/gallery/essentials.rs#L225) |
| [`list`](https://docs.rs/gpui-component/1.1.0/gpui_component/list/) | `List`、`VirtualList` | [可搜索列表](examples/gallery/controls.rs#L423) |
| [`menu`](https://docs.rs/gpui-component/1.1.0/gpui_component/menu/) | `Menu`、`Surface::show_menu` | [操作菜单](examples/gallery/layers.rs#L17) |
| [`pagination`](https://docs.rs/gpui-component/1.1.0/gpui_component/pagination/) | `Pagination` | [分页](examples/gallery/controls.rs#L149) |
| [`popover`](https://docs.rs/gpui-component/1.1.0/gpui_component/popover/) | `Popover` | [浮层](examples/gallery/essentials.rs#L366) |
| [`progress`](https://docs.rs/gpui-component/1.1.0/gpui_component/progress/) | `Progress` | [进度条](examples/gallery/essentials.rs#L309) |
| [`radio`](https://docs.rs/gpui-component/1.1.0/gpui_component/radio/) | `Radio`、`RadioGroup` | [单选框](examples/gallery/essentials.rs#L99) |
| [`resizable`](https://docs.rs/gpui-component/1.1.0/gpui_component/resizable/) | `Resizable` | [可调面板](examples/gallery/controls.rs#L365) |
| [`scroll`](https://docs.rs/gpui-component/1.1.0/gpui_component/scroll/) | `scrollbar::scrollbar` | [滚动滑块](examples/gallery/inputs.rs#L409) |
| [`select`](https://docs.rs/gpui-component/1.1.0/gpui_component/select/) | `Select` | [下拉选择](examples/gallery/samples.rs#L1865) |
| [`sidebar`](https://docs.rs/gpui-component/1.1.0/gpui_component/sidebar/) | `Sidebar` | [可折叠侧栏](examples/gallery/controls.rs#L301) |
| [`skeleton`](https://docs.rs/gpui-component/1.1.0/gpui_component/skeleton/) | `Skeleton` | [骨架屏](examples/gallery/controls.rs#L255) |
| [`slider`](https://docs.rs/gpui-component/1.1.0/gpui_component/slider/) | `Slider` | [滑块](examples/gallery/essentials.rs#L124) |
| [`spinner`](https://docs.rs/gpui-component/1.1.0/gpui_component/spinner/) | `Spinner` | [加载指示器](examples/gallery/samples.rs#L2016) |
| [`stepper`](https://docs.rs/gpui-component/1.1.0/gpui_component/stepper/) | `Stepper` | [数字步进](examples/gallery/inputs.rs#L143) |
| [`switch`](https://docs.rs/gpui-component/1.1.0/gpui_component/switch/) | `Switch` | [开关](examples/gallery/samples.rs#L1749) |
| [`tag`](https://docs.rs/gpui-component/1.1.0/gpui_component/tag/) | `Tag` | [标签](examples/gallery/essentials.rs#L404) |
| [`text`](https://docs.rs/gpui-component/1.1.0/gpui_component/text/) | `TextView` | [富文本](examples/gallery/advanced.rs#L432) |
| [`time_field`](https://docs.rs/gpui-component/1.1.0/gpui_component/time_field/) | `TimeField` | [时间输入](examples/gallery/controls.rs#L194) |
| [`tree`](https://docs.rs/gpui-component/1.1.0/gpui_component/tree/) | `Tree` | [树形控件](examples/gallery/controls.rs#L413) |

## 基础设施（5）

[`animation`](https://docs.rs/gpui-component/1.1.0/gpui_component/animation/)、[`global_state`](https://docs.rs/gpui-component/1.1.0/gpui_component/global_state/)、[`highlighter`](https://docs.rs/gpui-component/1.1.0/gpui_component/highlighter/)、[`history`](https://docs.rs/gpui-component/1.1.0/gpui_component/history/)、[`theme`](https://docs.rs/gpui-component/1.1.0/gpui_component/theme/) 分别负责动画、全局状态、语法高亮、编辑历史和主题。图标及虚拟列表通过公开类型提供，不另外增加模块数。
