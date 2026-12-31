# 组件参考 · Component reference

从名称进入组件页面。示例链接定位到画廊中的真实渲染函数。完整的继承方法和类型定义见本地 Rustdoc。
Open a component for its constructor, callbacks, usage and live demo source. Run `cargo doc --locked --lib --no-deps` for inherited methods and supporting types.

[按任务选组件 · Choose by task](../tasks.md)

[默认尺寸与状态](../defaults.md) · [使用画廊](../gallery-guide.md) · [Gallery guide](../gallery-guide.en.md) · [Kit integration](../kit-guide.en.md)

| Component | 示例 · Example | 用法 · Usage |
| --- | --- | --- |
| [AccordionItem](AccordionItem.md) | 手风琴 · Accordion | 初始关闭，未指定无障碍名称时使用标题<br>Set open for the initial row description, or supply expanded keys on the group. Use title, title_style and content_style to customize each row. Use accessibility_label for custom headers and accessibility_id for a stable automation identifier. |
| [Accordion](Accordion.md) | 手风琴 · Accordion | 默认单开，未指定展开键时读取子项 open<br>Store expanded keys in the host. Explicit group keys override individual open flags. on_toggle_click receives indices in display order. |
| [Alert](Alert.md) | 内联提示 · Alert | 中性，关闭后由宿主移除<br>Inline message with optional title and close action. The parent controls visibility. |
| [Attachment](Attachment.md) | 附件 · Attachment | 默认已完成，失败时可提供重试<br>Supply upload state, progress, retry and removal handlers. No network access is implied. |
| [AutoComplete](AutoComplete.md) | 自动补全 · Autocomplete | 提示项由宿主提供，组字时不确认候选。菜单按可用空间翻转、滚动<br>IME preedit never confirms a suggestion. Results flip above the field or scroll to fit the viewport. |
| [Avatar](Avatar.md) | 头像 · Avatar | 无图像时回退到名称缩写，默认无状态点<br>The name supplies fallback initials. Provide an optional image, status and activation handler. |
| [Badge](Badge.md) | 徽标 · Badge | 默认显示圆点，指定零计数时隐藏，默认上限 99<br>Choose a numeric count or a dot. Configure the count cap and whether zero should appear. Use inline(true) next to text. The default overlays the trailing corner of an icon. |
| [BreadcrumbItem](BreadcrumbItem.md) | 面包屑 · Breadcrumb | 可用祖先项可覆盖组回调<br>An enabled ancestor can own its on_click action. In that case the group does not dispatch a second navigation request. |
| [Breadcrumb](Breadcrumb.md) | 面包屑 · Breadcrumb | 最后一项代表当前页，祖先项可激活<br>The final crumb denotes the current location. Ancestors request navigation by key. |
| [Bubble](Bubble.md) | 消息气泡 · Chat bubble | 由宿主配置内容与朝向<br>Configure direction and presentation independently of the underlying message model. |
| [ButtonGroup](ButtonGroup.md) | 按钮组 · Button group | 子项提供选中值，默认单选，组内按钮可单独设置尺寸<br>Use GroupButton children and the Selectable trait. Selection is exclusive by default. Enable multiple(true) for independent choices. OnChange reports a slice of selected indices. |
| [Button](Button.md) | 按钮 · Button | 普通按钮，内容与图标均可选，加载时阻止重复激活<br>Plain, medium and enabled. Loading suppresses duplicate activation. Give icon-only actions an accessible label. |
| [Carousel](Carousel.md) | 轮播 · Carousel | 由状态保存当前页，宿主提供页面<br>The selected index determines which page is visible. Preserve the state across renders. |
| [Cascader](Cascader.md) | 级联选择器 · Cascader | 路径为空，从第一级开始<br>An empty path starts at the first level. Selecting an ancestor truncates the path. Lazy nodes request children from the host. |
| [Chart](Chart.md) | 通用图表 · Charts | 默认柱状图，空数据展示无数据提示<br>Set a label and unit, then use legend(true) to show category values. Use TimePlot for continuous time data. Use scatter for numeric pairs and radial_bars with a positive maximum for concentric rings. Empty data displays a placeholder. |
| [Checkbox](Checkbox.md) | 复选框 · Checkbox | 未选中，半选需要显式设置<br>Unchecked by default. Use indeterminate for a partially selected group. |
| [Clipboard](Clipboard.md) | 复制按钮 · Clipboard | 复制值由宿主提供，成功后暂时显示反馈<br>Set a fixed value or compute it on demand. Activation changes the system clipboard. |
| [Collapsible](Collapsible.md) | 独立折叠区 · Collapsible section | 初始收起<br>Initially closed. A single boolean controls expansion. |
| [ColorPicker](ColorPicker.md) | 颜色选择器 · Color picker | 已提交颜色可为空，未选时使用占位<br>The committed color can be absent. Supply featured colors to match the active theme. |
| [Combobox](Combobox.md) | 可搜索选择框 · Combo box | 已选键由状态提供，默认等高，搜索无结果显示空提示<br>Search is enabled by the state helper. A custom render_trigger owns its contents, including the clear button. Listen for committed keys separately from free text. Enable variable_item_height(true) for individually sized rows. |
| [CommandItem](CommandItem.md) | 命令面板 · Command palette | 宿主提供稳定键与文字，禁用项不可确认<br>Keep a stable command key. Use label for filtering and child to render custom content. Disabled commands cannot be confirmed. |
| [Command](Command.md) | 命令面板 · Command palette | 初始没有条目，高亮与确认分离<br>Use header, footer and empty for custom slots. on_change reports the highlighted key. Only on_confirm executes a command. |
| [DataGrid](DataGrid.md) | 可编辑表格 · Editable grid | 光标从首格开始，组字期间不提交单元格。宿主验证整批编辑<br>Use numeric_columns([1]) to align quantities. Enter or F2 starts editing. After composition, Tab commits and advances, Shift+Tab goes back. A failed paste leaves all original values in place. |
| [DataTable](DataTable.md) | 通用数据表 · Data table | 委托提供行列，范围选择需显式启用<br>Implement the table delegate for column metadata, sorting and cell rendering. For a small, manually composed table, use Table. For controlled cell edits, use DataGrid. |
| [DatePicker](DatePicker.md) | 日期选择 · Date picker | 由日期实体决定单日或范围，未选时显示占位<br>Keep DatePickerState outside render. Use range state to collect two dates. |
| [DateTimePicker](DateTimePicker.md) | 日期时间选择器 · Date and time | 由日期实体提供初值和时间精度<br>Set minute or second precision when creating the underlying calendar state. |
| [DescriptionList](DescriptionList.md) | 属性列表 · Description list | 按字段与值成对展示<br>Pair field labels with values. The host controls width and wrapping. |
| [Dialog](Dialog.md) | 窗口对话框 · Window dialog | 调用 show 或触发器打开，基础面板默认宽 456 px<br>Basic panels use the Fluent host. Modal options such as on_ok and on_cancel select the Kit dialog stack. Return false to keep the dialog open. Provide footer buttons explicitly. |
| [Diff](Diff.md) | 代码差异 · Code changes | 从 DiffState 读取补丁，只读展示<br>Read-only patch comparison with optional sticky headers, line annotations and gutter markers. Text click handlers return whether they consumed the event. |
| [Dock](Dock.md) | 停靠面板 · Dock panels | 从持久化实体恢复布局，窗格内容由宿主提供<br>Create the dock state once. Layout serialization and restoring panel types are host responsibilities. |
| [DropdownButton](DropdownButton.md) | 下拉按钮 · Split button | 主按钮和菜单分别触发，未选择时不提交菜单键<br>Supply keyed items and on_change for a Fluent menu. For a Kit popup, provide dropdown_menu and optionally a primary button with its own action. |
| [Editor](Editor.md) | 代码编辑器 · Code editor | 原文来自 EditorState，默认可编辑，语言服务由宿主提供<br>Keep an EditorState alive. Syntax highlighting is a default feature that can be disabled. Language services such as rename and signature help require providers registered by the host. |
| [Empty](Empty.md) | 空状态 · Empty state | 使用本地化默认标题，说明和操作可选<br>Supply a title and optionally a description, icon and recovery action. |
| [FileDropZone](FileDropZone.md) | 文件拖放区 · Drop zone | 等待路径或选择请求，文件读取及上传由宿主完成<br>The callback receives local paths only. Browsing, reads, retries and uploads belong to the host. |
| [FontChooser](FontChooser.md) | 字体选择器 · Font chooser | 由调用方提供当前字体与候选范围<br>The default constructor previews fonts. The role-aware constructor filters incompatible faces. |
| [FormField](FormField.md) | 表单 · Form | 必填标记仅作提示，字段组关联名称与必填说明。非空错误通过状态区域报告<br>Group the field label, required hint and validation status with the control. The host validates the value. |
| [Form](Form.md) | 表单 · Form | 字段按传入顺序排列，组字和编辑不会触发表单提交<br>Add fields in reading order. Enter submits after composition ends, unless a child handles it. |
| [GridLayout](GridLayout.md) | 自由网格 · Freeform grid | 从布局实体读取区域与选中项<br>The host applies changes to pane positions and dimensions. Respect minimum dimensions. |
| [Grid](Grid.md) | 两万行表格 · Large grid | 选择依赖稳定行键。筛选与折叠保留选择，删除记录清除对应选择<br>The first column stays pinned. Filtering preserves selected keys. Deleting rows clears their selection. |
| [GroupBox](GroupBox.md) | 分组框 · Group box | 由宿主组合标题和内容<br>Keep grouped controls in a titled container and choose a visual variant. |
| [HoverCard](HoverCard.md) | 悬停卡片 · Hover card | 等待悬停，触发器和内容分别配置<br>Configure independent opening and closing delays. Keep important commands accessible by keyboard. |
| [InputGroup](InputGroup.md) | 组合输入框 · Input group | 由子输入实体提供内容，禁用传给输入与直接附属按钮<br>Use one InputGroupInput or InputGroupTextarea with a host-owned editing entity. Place addons at logical inline or block edges. Direct InputGroupButton children inherit disabled state. |
| [Keycaps](Keycaps.md) | 快捷键 · Keycaps | 按输入的按键序列显示，空序列无键帽<br>Supply key labels or resolve a binding for an action in the current focus context. A missing shortcut returns None. |
| [Label](Label.md) | 字段标签 · Label | 默认明文，启用遮盖后不泄露原文<br>Plain text by default. Connect the target focus handle for keyboard and pointer activation. |
| [Link](Link.md) | 链接 · Link | 无目标和回调时没有跳转动作<br>Provide a trusted URL or an application callback. Without either the link is disabled. |
| [ListItem](ListItem.md) | 可搜索列表 · Searchable list | 未选中，文字和辅助内容按行排列<br>Use stable keys. A suffix builder runs when the row renders. Use cx.listener or a Send and Sync callback for row actions. |
| [List](List.md) | 可搜索列表 · Searchable list | 选择与搜索由列表状态维护，空结果可定制<br>Search is off by default in the helper. Disabled rows are skipped by keyboard navigation. |
| [LiveRegion](LiveRegion.md) | 动态播报 · Live region | 由宿主发布可访问消息，不转移焦点<br>Publish concise changes to assistive technology without moving focus. |
| [Marker](Marker.md) | 内容标记 · Content marker | 由宿主指定位置，指示器和加载状态可选<br>Choose a position, optional indicator and loading state. |
| [MaskedInput](MaskedInput.md) | 掩码输入框 · Input mask | 从状态读取掩码，未输入时显示格式提示<br>Pass the input pattern to state once. Kit handles separators, selection and undo. |
| [Menu](Menu.md) | 窗口菜单 · Menu | 调用方给定菜单项，激活可用叶项才提交<br>Use stable command keys. Disabled rows cannot commit a selection. on_change reports activation of a leaf. Use Command when highlighting and confirming must be handled separately. |
| [MessageScroller](MessageScroller.md) | 消息滚动 · Message history | 滚动位置、尾随和历史加载由状态管理<br>Manage history loading and tail following separately. |
| [Message](Message.md) | 消息 · Message | 消息正文由宿主提供，头像与页脚可选<br>Compose author, avatar, content and footer. The host owns message identity. |
| [MetricTable](MetricTable.md) | 数据表格 · Metrics table | 默认未选中行，列摘要存在时共享摘要行<br>Keep the scroll handle and rows outside render. Use height_for_rows to fit complete rows. The header reserves a summary line only if a column has a summary. |
| [NativeMenu](NativeMenu.md) | 原生菜单 · System menu | 由操作系统绘制，应用提供菜单项与动作<br>Bind GPUI actions to platform menu commands. Appearance depends on the host OS. |
| [Notification](Notification.md) | 通知中心 · Notification | 推入当前窗口后显示，独立于系统通知<br>Kit queues app-local notices. This does not send an operating system notification. |
| [NumberInput](NumberInput.md) | 数字输入框 · Number input | 由实体决定范围、精度和初值，清空时报告 None<br>Pass inclusive bounds, step and precision to state. An empty edit is reported as None. |
| [OtpInput](OtpInput.md) | 验证码输入 · One-time code | 位数和掩码由 OtpState 提供，未输入时保留空格轮廓<br>Create OtpState with a fixed digit count. Keyboard entry emits on_change then on_complete at capacity. Programmatic updates are silent. Masking only affects display. |
| [Pagination](Pagination.md) | 分页 · Pagination | 由调用方提供当前页和总页数，边界箭头禁用<br>Apply requested page changes in the host. Compact mode shows only previous and next controls. |
| [PlotGrid](PlotGrid.md) | 多图网格 · Plot grid | 按宿主提供的单元格进行排列<br>Supply plot cells from the host. Keep sample buffers separate from the view layout. |
| [Plot](Plot.md) | 绘图原语 · Plot primitives | 由宿主定义数据及图形元素<br>Implement drawing through Kit plot primitives when a custom chart needs its own scales. |
| [Popover](Popover.md) | 浮层 · Popover | 默认关闭，显式 open 时由宿主控制<br>Content is built lazily. An explicit open flag makes the popover controlled. A custom trigger should implement Selectable and Disableable. |
| [ProgressCircle](ProgressCircle.md) | 环形进度 · Circular progress | 初值零，默认确定进度<br>Set a percentage from zero to 100 or use loading(true) for indeterminate work. Provide an accessibility label. Set a larger size when displaying text inside the ring. |
| [Progress](Progress.md) | 进度条 · Progress bar | 初值零，限制在 0–100<br>Values are clamped to 0 through 100. Indeterminate movement follows the motion preference. |
| [PropertyGrid](PropertyGrid.md) | 属性编辑器 · Property grid | 初始值随属性项，分组控制折叠状态<br>Use group_with_id for dynamic groups. Group keys survive translation and reordering. Match edits by property key. |
| [Questionnaire](Questionnaire.md) | 问卷 · Questionnaire | 由问卷实体保存步骤与答案，提交由宿主处理<br>Kit owns step state and validation. Handle submission in the application. |
| [RadioGroup](RadioGroup.md) | 单选框 · Radio buttons | 按子项状态导航，跳过不可用项<br>Groups radio controls for keyboard traversal. Keep related options in one group. |
| [Radio](Radio.md) | 单选框 · Radio buttons | 未选中，宿主维护组内互斥<br>Unchecked by default. Keep the selected key in the parent and group related choices. |
| [Rating](Rating.md) | 评分 · Rating | 初值为零，未选中星标<br>Starts at zero out of five. The maximum is at least one. Store the requested rating in the host and pass it back through value. |
| [Resizable](Resizable.md) | 可调面板 · Resizable panes | 各面板初始尺寸和约束来自宿主<br>Keep panel state and size constraints in the host. Persist sizes only when needed. |
| [SearchField](SearchField.md) | 搜索框 · Search field | 初始查询由宿主提供，空闲且无文本时可显示快捷键<br>The shortcut hint is only visible while the field is empty and unfocused. |
| [SearchableList](SearchableList.md) | 分组搜索列表 · Grouped search | 委托提供查询、分组和空结果<br>Provide a Kit delegate that can filter and group data. |
| [Segments](Segments.md) | 分段控件 · Segmented control | 未选或键失效时回退到首项，空集合不绘制滑块<br>Use stable keys. Give every icon-only Segment a localized accessibility_label. Arrow keys follow the layout direction. |
| [Select](Select.md) | 下拉选择 · Select | 默认无选中值，空集合或全禁用时不可展开，自定义空视图除外<br>The host commits stable keys. Set search_placeholder to filter by key or label. Empty lists are disabled unless an empty builder is supplied. The clear button needs on_clear. Use variable_item_height(true) for multiline options. The default virtual list uses one uniform row height. |
| [Separator](Separator.md) | 分隔线 · Separator | 默认用于视觉分隔，文字按需提供<br>Choose orientation and optional caption. Treat it as decorative unless it carries information. |
| [SettingCard](SettingCard.md) | 设置卡片 · Setting card | 标题必填，描述、错误、操作和展开内容按需提供<br>A title is required. Description, error, controls and body are optional slots. |
| [Settings](Settings.md) | 设置页 · Settings page | 页面与查询由 SettingsState 保存<br>Use SettingsState to hold pages, query and selection. |
| [Sheet](Sheet.md) | 多方向抽屉 · Sheet placement | 由窗口打开，方向和尺寸可配置<br>Attach a sheet to the current window. Choose placement and size in the host. |
| [ShimmerText](ShimmerText.md) | 文字流光 · Shimmer text | 由宿主提供文本，静止时保留文字<br>Use for transient loading or emphasis. Avoid continuously animating offscreen content. |
| [ShortcutRecorder](ShortcutRecorder.md) | 快捷键录制 · Shortcut recorder | 调用方给定原始组合键，等待用户启动录制<br>The application owns shortcut registration. Recording and validation do not install system hotkeys. |
| [Sidebar](Sidebar.md) | 可折叠侧栏 · Sidebar | 未指定选中项，默认宽 196 px<br>Use stable selection and expansion keys when changing the item hierarchy. |
| [Skeleton](Skeleton.md) | 骨架屏 · Skeleton | 默认显示占位，加载完毕后显示子内容<br>Keep a loading placeholder mounted until the real content is ready. |
| [Slider](Slider.md) | 滑块 · Slider | 范围、步进和当前值来自 SliderState<br>Keep SliderState in the host. Set bounds and step on the state. A vertical slider needs a parent height. Reverse only changes the fill of a single-value slider. Use on_release for the final value. |
| [SpeechButton](SpeechButton.md) | 语音输入 · Speech input | 识别状态由实体提供，音频和识别器由宿主提供<br>Provide an audio source and recognizer. Gallery uses simulated input. |
| [Spinner](Spinner.md) | 加载指示器 · Loading indicator | 默认运行，减少动效时保留静态提示<br>Use running to pause rotation. Customize the icon or easing curve. Reduced motion shows a static indicator. |
| [StatusBar](StatusBar.md) | 状态栏 · Status bar | 左右区域由宿主填充<br>Place current status and optional controls in separate slots. |
| [StatusPill](StatusPill.md) | 状态标签 · Status pill | 中性，默认仅展示状态<br>Neutral by default. Use button to make the entire rounded face interactive. |
| [Stepper](Stepper.md) | 数字步进 · Numeric stepper | 调用方给定初值与范围，越界时限制到端点，步长为一<br>Pass inclusive limits and an initial integer. The default step is one. Use StepIndicator for a sequence of workflow steps. |
| [Switch](Switch.md) | 开关 · Switch | 默认关闭。高对比模式优先使用主题强调色<br>Initially unchecked. Write the next bool back to the model. High contrast takes priority over custom colors. |
| [TabBar](TabBar.md) | 标签栏 · Tab bar | 默认未指定选中索引，由宿主维护选项<br>Keep a stable selected tab key even when dragging tabs into a different order. |
| [Tag](Tag.md) | 标签 · Tag | 中性，未提供操作时没有移除行为<br>Stable ID and optional removal action. Handle removal in the parent collection. |
| [TextField](TextField.md) | 输入框 · Text input | 输入实体提供原文，默认空占位，可编辑<br>Own an InputState per field. Prefix, suffix and tokens are separate from typed text. Use appearance, bordered and focus_bordered to control the frame. |
| [TextView](TextView.md) | 富文本 · Rich text | 静态源或持久实体提供文档，无编辑行为<br>Choose static Markdown or HTML, or retain a state entity. Use plugins for custom Markdown blocks and builders for table and code actions. Call measure(width, window, cx) during render or prepaint. It parses synchronously and uses the same typography as rendering. |
| [Textarea](Textarea.md) | 多行输入框 · Multiline input | 由 TextareaState 决定行数和原文，默认可编辑<br>Keep TextareaState across frames. Configure rows on the state, set h for an explicit height and use token to render inline content. |
| [TimeField](TimeField.md) | 时间输入 · Time field | 新建实体默认到分钟，程序赋值不发送用户变更<br>Kit owns the active time segment. Changes are user edits. Programmatic updates are silent. |
| [TimePlot](TimePlot.md) | 折线图 · Time plot | 宿主给定时间范围和上限，缺失值断开曲线<br>The domain is a time range and ceiling. Missing samples split the line. Reuse Series handles between frames. |
| [Timeline](Timeline.md) | 事件时间线 · Event timeline | 初始折叠，展开键由宿主维护<br>Items start collapsed unless expanded keys are supplied. Use timestamps and semantic status variants. |
| [Toast](Toast.md) | 通知 · Toast | 调用 show 后展示，成功默认 3 秒，其他默认 5 秒<br>Show through the root overlay. An action can dismiss or update the notice. |
| [ToggleGroup](ToggleGroup.md) | 切换按钮组 · Toggle group | 初值由各子项提供，单选和分段布局需要显式启用<br>The host owns a bool per Toggle. OnChange reports all flags in child order. Use segmented() for joined edges or single() to allow at most one checked child. |
| [Toggle](Toggle.md) | 切换按钮 · Toggle button | 未按下，宿主写回 checked<br>A controlled pressed button. Pass checked and store the next bool from OnChange. Keep the label stable as the state changes. |
| [Toolbar](Toolbar.md) | 分组工具栏 · Toolbar groups | 默认小号，子控件保留各自操作<br>Group related actions together and provide accessible names for icon-only buttons. |
| [Tooltip](Tooltip.md) | 自定义提示 · Rich tooltip | 触发后显示，移出后关闭<br>Attach to a trigger and keep keyboard equivalents available without hover. |
| [Tour](Tour.md) | 分步引导 · Guided tour | 步骤索引由宿主提供，None 表示关闭<br>Keep step anchors in the view model. None closes the tour. Arrow keys navigate and Escape closes. |
| [TransferList](TransferList.md) | 穿梭框 · Transfer list | 目标键集合初始为空，勾选和移动是两个动作<br>The selected collection contains the destination keys. Checkmarks are temporary until a transfer is requested. |
| [TreeSelect](TreeSelect.md) | 树形选择器 · Tree select | 默认没有选中叶，分支初始展开<br>Branches start expanded. Multi-select reports leaf keys and skips disabled descendants. |
| [Tree](Tree.md) | 树形控件 · Tree | 节点、展开键与选择来自树状态<br>Keep tree state outside render. Selection and expansion have distinct callbacks. |
| [VirtualList](VirtualList.md) | 虚拟列表 · Virtual list | 行高由宿主给定，按视口构造行<br>Supply row sizes and render only the requested index range. |
| [WindowFrame](WindowFrame.md) | 窗口标题栏 · Window title bar | 默认卡片式，标题栏与侧栏可单独覆盖<br>Choose Card (default), Separated or Integrated. Use WindowChrome for per-window overrides. The host owns persistence and platform window options. |
