# 组件参考 · Component reference

从名称进入组件页面。示例链接定位到画廊中的真实渲染函数。完整的继承方法和类型定义见本地 Rustdoc。
Open a component for its constructor, callbacks, usage and live demo source. Run `cargo doc --locked --lib --no-deps` for inherited methods and supporting types.

[默认尺寸、空值、选择和编辑状态](../defaults.md)

| Component | 示例 | Usage |
| --- | --- | --- |
| [AccordionItem](AccordionItem.md) | 手风琴 | Set open for the initial row description, or supply expanded keys on the group. Use title, title_style and content_style to customize each row. Use accessibility_label for custom headers and accessibility_id for a stable automation identifier. |
| [Accordion](Accordion.md) | 手风琴 | Store expanded keys in the host. Explicit group keys override individual open flags. on_toggle_click receives indices in display order. |
| [Alert](Alert.md) | 内联提示 | Inline message with optional title and close action. The parent controls visibility. |
| [Attachment](Attachment.md) | 附件 | Supply upload state, progress, retry and removal handlers. No network access is implied. |
| [AutoComplete](AutoComplete.md) | 自动补全 | The host supplies suggestions. Changes start queries and confirmation accepts a match. |
| [Avatar](Avatar.md) | 头像 | The name supplies fallback initials. Provide an optional image, status and activation handler. |
| [Badge](Badge.md) | 徽标 | Choose a numeric count or a dot. Configure the count cap and whether zero should appear. Use inline(true) next to text. The default overlays the trailing corner of an icon. |
| [BreadcrumbItem](BreadcrumbItem.md) | 面包屑 | An enabled ancestor can own its on_click action. In that case the group does not dispatch a second navigation request. |
| [Breadcrumb](Breadcrumb.md) | 面包屑 | The final crumb denotes the current location. Ancestors request navigation by key. |
| [Bubble](Bubble.md) | 消息气泡 | Configure direction and presentation independently of the underlying message model. |
| [ButtonGroup](ButtonGroup.md) | 按钮组 | Use GroupButton children and the Selectable trait. Selection is exclusive by default. Enable multiple(true) for independent choices. OnChange reports a slice of selected indices. |
| [Button](Button.md) | 按钮 | Plain, medium and enabled. Loading suppresses duplicate activation. Give icon-only actions an accessible label. |
| [Carousel](Carousel.md) | 轮播 | The selected index determines which page is visible. Preserve the state across renders. |
| [Cascader](Cascader.md) | 级联选择器 | An empty path starts at the first level. Selecting an ancestor truncates the path. Lazy nodes request children from the host. |
| [Chart](Chart.md) | 通用图表 | Set a label and unit, then use legend(true) to show category values. Use TimePlot for continuous time data. Use scatter for numeric pairs and radial_bars with a positive maximum for concentric rings. Empty data displays a placeholder. |
| [Checkbox](Checkbox.md) | 复选框 | Unchecked by default. Use indeterminate for a partially selected group. |
| [Clipboard](Clipboard.md) | 复制按钮 | Set a fixed value or compute it on demand. Activation changes the system clipboard. |
| [Collapsible](Collapsible.md) | 独立折叠区 | Initially closed. A single boolean controls expansion. |
| [ColorPicker](ColorPicker.md) | 颜色选择器 | The committed color can be absent. Supply featured colors to match the active theme. |
| [Combobox](Combobox.md) | 可搜索选择框 | Search is enabled by the state helper. A custom render_trigger owns its contents, including the clear button. Listen for committed keys separately from free text. Enable variable_item_height(true) for individually sized rows. |
| [CommandItem](CommandItem.md) | 命令面板 | Keep a stable command key. Use label for filtering and child to render custom content. Disabled commands cannot be confirmed. |
| [Command](Command.md) | 命令面板 | Use header, footer and empty for custom slots. on_change reports the highlighted key. Only on_confirm executes a command. |
| [DataGrid](DataGrid.md) | 可编辑表格 | Use numeric_columns([1]) to align quantities. Enter or F2 starts editing. Tab commits and advances, Shift+Tab goes back. A failed paste leaves all original values in place. |
| [DataTable](DataTable.md) | 通用数据表 | Implement the table delegate for column metadata, sorting and cell rendering. For a small, manually composed table, use Table. For controlled cell edits, use DataGrid. |
| [DatePicker](DatePicker.md) | 日期选择 | Keep DatePickerState outside render. Use range state to collect two dates. |
| [DateTimePicker](DateTimePicker.md) | 日期时间选择器 | Set minute or second precision when creating the underlying calendar state. |
| [DescriptionList](DescriptionList.md) | 属性列表 | Pair field labels with values. The host controls width and wrapping. |
| [Dialog](Dialog.md) | 窗口对话框 | Basic panels use the Fluent host. Modal options such as on_ok and on_cancel select the Kit dialog stack. Return false to keep the dialog open. Provide footer buttons explicitly. |
| [Diff](Diff.md) | 代码差异 | Read-only patch comparison with optional sticky headers, line annotations and gutter markers. Text click handlers return whether they consumed the event. |
| [Dock](Dock.md) | 停靠面板 | Create the dock state once. Layout serialization and restoring panel types are host responsibilities. |
| [DropdownButton](DropdownButton.md) | 下拉按钮 | Supply keyed items and on_change for a Fluent menu. For a Kit popup, provide dropdown_menu and optionally a primary button with its own action. |
| [Editor](Editor.md) | 代码编辑器 | Keep an EditorState alive. Syntax highlighting is a default feature that can be disabled. Language services such as rename and signature help require providers registered by the host. |
| [Empty](Empty.md) | 空状态 | Supply a title and optionally a description, icon and recovery action. |
| [FileDropZone](FileDropZone.md) | 文件拖放区 | The callback receives local paths only. Browsing, reads, retries and uploads belong to the host. |
| [FontChooser](FontChooser.md) | 字体选择器 | The default constructor previews fonts. The role-aware constructor filters incompatible faces. |
| [FormField](FormField.md) | 表单 | Pair an accessible label with a child control. Keep validation errors with the field. |
| [Form](Form.md) | 表单 | Add fields in reading order. Submit actions are separate from field changes. |
| [GridLayout](GridLayout.md) | 自由网格 | The host applies changes to pane positions and dimensions. Respect minimum dimensions. |
| [Grid](Grid.md) | 两万行表格 | The first column remains pinned. Use background scheduling for large data and retain row keys. |
| [GroupBox](GroupBox.md) | 分组框 | Keep grouped controls in a titled container and choose a visual variant. |
| [HoverCard](HoverCard.md) | 悬停卡片 | Configure independent opening and closing delays. Keep important commands accessible by keyboard. |
| [InputGroup](InputGroup.md) | 组合输入框 | Use one InputGroupInput or InputGroupTextarea with a host-owned editing entity. Place addons at logical inline or block edges. Direct InputGroupButton children inherit disabled state. |
| [Keycaps](Keycaps.md) | 快捷键 | Supply key labels or resolve a binding for an action in the current focus context. A missing shortcut returns None. |
| [Label](Label.md) | 字段标签 | Plain text by default. Connect the target focus handle for keyboard and pointer activation. |
| [Link](Link.md) | 链接 | Provide a trusted URL or an application callback. Without either the link is disabled. |
| [ListItem](ListItem.md) | 可搜索列表 | Use stable keys. A suffix builder runs when the row renders. Use cx.listener or a Send and Sync callback for row actions. |
| [List](List.md) | 可搜索列表 | Search is off by default in the helper. Disabled rows are skipped by keyboard navigation. |
| [LiveRegion](LiveRegion.md) | 动态播报 | Publish concise changes to assistive technology without moving focus. |
| [Marker](Marker.md) | 内容标记 | Choose a position, optional indicator and loading state. |
| [MaskedInput](MaskedInput.md) | 掩码输入框 | Pass the input pattern to state once. Kit handles separators, selection and undo. |
| [Menu](Menu.md) | 窗口菜单 | Use stable command keys. Disabled rows cannot commit a selection. on_change reports activation of a leaf. Use Command when highlighting and confirming must be handled separately. |
| [MessageScroller](MessageScroller.md) | 消息滚动 | Manage history loading and tail following separately. |
| [Message](Message.md) | 消息 | Compose author, avatar, content and footer. The host owns message identity. |
| [MetricTable](MetricTable.md) | 数据表格 | Keep the scroll handle and rows outside render. Use height_for_rows to fit complete rows. The header reserves a summary line only if a column has a summary. |
| [NativeMenu](NativeMenu.md) | 原生菜单 | Bind GPUI actions to platform menu commands. Appearance depends on the host OS. |
| [Notification](Notification.md) | 通知中心 | Kit queues app-local notices. This does not send an operating system notification. |
| [NumberInput](NumberInput.md) | 数字输入框 | Pass inclusive bounds, step and precision to state. An empty edit is reported as None. |
| [OtpInput](OtpInput.md) | 验证码输入 | Create OtpState with a fixed digit count. Keyboard entry emits on_change then on_complete at capacity. Programmatic updates are silent. Masking only affects display. |
| [Pagination](Pagination.md) | 分页 | Apply requested page changes in the host. Compact mode shows only previous and next controls. |
| [PlotGrid](PlotGrid.md) | 多图网格 | Supply plot cells from the host. Keep sample buffers separate from the view layout. |
| [Plot](Plot.md) | 绘图原语 | Implement drawing through Kit plot primitives when a custom chart needs its own scales. |
| [Popover](Popover.md) | 浮层 | Content is built lazily. An explicit open flag makes the popover controlled. A custom trigger should implement Selectable and Disableable. |
| [ProgressCircle](ProgressCircle.md) | 环形进度 | Set a percentage from zero to 100 or use loading(true) for indeterminate work. Provide an accessibility label. Set a larger size when displaying text inside the ring. |
| [Progress](Progress.md) | 进度条 | Values are clamped to 0 through 100. Indeterminate movement follows the motion preference. |
| [PropertyGrid](PropertyGrid.md) | 属性编辑器 | Use group_with_id for dynamic groups. Group keys survive translation and reordering. Match edits by property key. |
| [Questionnaire](Questionnaire.md) | 问卷 | Kit owns step state and validation. Handle submission in the application. |
| [RadioGroup](RadioGroup.md) | 单选框 | Groups radio controls for keyboard traversal. Keep related options in one group. |
| [Radio](Radio.md) | 单选框 | Unchecked by default. Keep the selected key in the parent and group related choices. |
| [Rating](Rating.md) | 评分 | Starts at zero out of five. The maximum is at least one. Store the requested rating in the host and pass it back through value. |
| [Resizable](Resizable.md) | 可调面板 | Keep panel state and size constraints in the host. Persist sizes only when needed. |
| [SearchField](SearchField.md) | 搜索框 | The shortcut hint is only visible while the field is empty and unfocused. |
| [SearchableList](SearchableList.md) | 分组搜索列表 | Provide a Kit delegate that can filter and group data. |
| [Segments](Segments.md) | 分段控件 | Use stable keys. Give every icon-only Segment a localized accessibility_label. Arrow keys follow the layout direction. |
| [Select](Select.md) | 下拉选择 | The host commits stable keys. Set search_placeholder to filter by key or label. Empty lists are disabled unless an empty builder is supplied. The clear button needs on_clear. Use variable_item_height(true) for multiline options. The default virtual list uses one uniform row height. |
| [Separator](Separator.md) | 分隔线 | Choose orientation and optional caption. Treat it as decorative unless it carries information. |
| [SettingCard](SettingCard.md) | 设置卡片 | A title is required. Description, error, controls and body are optional slots. |
| [Settings](Settings.md) | 设置页 | Use SettingsState to hold pages, query and selection. |
| [Sheet](Sheet.md) | 多方向抽屉 | Attach a sheet to the current window. Choose placement and size in the host. |
| [ShimmerText](ShimmerText.md) | 文字流光 | Use for transient loading or emphasis. Avoid continuously animating offscreen content. |
| [ShortcutRecorder](ShortcutRecorder.md) | 快捷键录制 | The application owns shortcut registration. Recording and validation do not install system hotkeys. |
| [Sidebar](Sidebar.md) | 可折叠侧栏 | Use stable selection and expansion keys when changing the item hierarchy. |
| [Skeleton](Skeleton.md) | 骨架屏 | Keep a loading placeholder mounted until the real content is ready. |
| [Slider](Slider.md) | 滑块 | Keep SliderState in the host. Set bounds and step on the state. A vertical slider needs a parent height. Reverse only changes the fill of a single-value slider. Use on_release for the final value. |
| [SpeechButton](SpeechButton.md) | 语音输入 | Provide an audio source and recognizer. Gallery uses simulated input. |
| [Spinner](Spinner.md) | 加载指示器 | Use running to pause rotation. Customize the icon or easing curve. Reduced motion shows a static indicator. |
| [StatusBar](StatusBar.md) | 状态栏 | Place current status and optional controls in separate slots. |
| [StatusPill](StatusPill.md) | 状态标签 | Neutral by default. Use button to make the entire rounded face interactive. |
| [Stepper](Stepper.md) | 数字步进 | Pass inclusive limits and an initial integer. The default step is one. Use StepIndicator for a sequence of workflow steps. |
| [Switch](Switch.md) | 开关 | Initially unchecked. Write the next bool back to the model. The label names the control for assistive technology. |
| [TabBar](TabBar.md) | 标签栏 | Keep a stable selected tab key even when dragging tabs into a different order. |
| [Tag](Tag.md) | 标签 | Stable ID and optional removal action. Handle removal in the parent collection. |
| [TextField](TextField.md) | 输入框 | Own an InputState per field. Prefix, suffix and tokens are separate from typed text. Use appearance, bordered and focus_bordered to control the frame. |
| [TextView](TextView.md) | 富文本 | Choose static Markdown or HTML, or retain a state entity. Use plugins for custom Markdown blocks and builders for table and code actions. Call measure(width, window, cx) during render or prepaint. It parses synchronously and uses the same typography as rendering. |
| [Textarea](Textarea.md) | 多行输入框 | Keep TextareaState across frames. Configure rows on the state, set h for an explicit height and use token to render inline content. |
| [TimeField](TimeField.md) | 时间输入 | Kit owns the active time segment. Changes are user edits. Programmatic updates are silent. |
| [TimePlot](TimePlot.md) | 折线图 | The domain is a time range and ceiling. Missing samples split the line. Reuse Series handles between frames. |
| [Timeline](Timeline.md) | 事件时间线 | Items start collapsed unless expanded keys are supplied. Use timestamps and semantic status variants. |
| [Toast](Toast.md) | 通知 | Show through the root overlay. An action can dismiss or update the notice. |
| [ToggleGroup](ToggleGroup.md) | 切换按钮组 | The host owns a bool per Toggle. OnChange reports all flags in child order. Use segmented() for joined edges or single() to allow at most one checked child. |
| [Toggle](Toggle.md) | 切换按钮 | A controlled pressed button. Pass checked and store the next bool from OnChange. Keep the label stable as the state changes. |
| [Toolbar](Toolbar.md) | 分组工具栏 | Group related actions together and provide accessible names for icon-only buttons. |
| [Tooltip](Tooltip.md) | 自定义提示 | Attach to a trigger and keep keyboard equivalents available without hover. |
| [Tour](Tour.md) | 分步引导 | Keep step anchors in the view model. None closes the tour. Arrow keys navigate and Escape closes. |
| [TransferList](TransferList.md) | 穿梭框 | The selected collection contains the destination keys. Checkmarks are temporary until a transfer is requested. |
| [TreeSelect](TreeSelect.md) | 树形选择器 | Branches start expanded. Multi-select reports leaf keys and skips disabled descendants. |
| [Tree](Tree.md) | 树形控件 | Keep tree state outside render. Selection and expansion have distinct callbacks. |
| [VirtualList](VirtualList.md) | 虚拟列表 | Supply row sizes and render only the requested index range. |
| [WindowFrame](WindowFrame.md) | 窗口标题栏 | Choose Card (default), Separated or Integrated. Use WindowChrome for per-window overrides. The host owns persistence and platform window options. |
