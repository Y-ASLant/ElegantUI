# 组件默认行为与组合布局

按 [组件索引](components/README.md) 的公开类型逐项核对。下面的尺寸表示构造器使用的尺寸档，实际高度取决于字号、密度、边框和内容。默认主题中标准单行输入和按钮的 Medium 高度为 32 个逻辑像素。图标、进度环等自绘控件使用自己的几何比例。

- **尺寸**　“内容”表示布局由父容器、内容或专用尺寸参数控制。“随子项”表示默认没有覆盖子项的尺寸。
- **禁用和只读**　“可用”和“可编辑”分别表示有对应的公开开关且默认关闭限制。“—”表示此入口没有该通用开关。查看器或只读内容仍可选择、复制文本。行项目的禁用、宿主加载和数据缺失另按该行说明处理。
- **组合**　表单按同一尺寸档排列标签、输入和提交操作，字段错误放在控件下方。工具栏默认 Small，同排操作显式共用 Small 或 Medium。表格头、行和内嵌编辑器共享列边界，数值靠右。行高与可点击范围不随选中标记变化。
- **复核**　运行 `cargo test --locked --features ui-tests --test design` 复查布局和配色。运行 `mise docs` 后用 `python -B -X utf8 tools/reference.py --check` 对照构建产物核查索引及公开开关。构造器、初值、空值和尺寸档由维护者核对。

| 组件 | 尺寸 | 禁用 | 只读 | 初值、空值或宿主约定 |
| --- | --- | --- | --- | --- |
| [Accordion](components/Accordion.md) | Medium | 可用 | — | 默认单开，未指定展开键时读取子项 open |
| [AccordionItem](components/AccordionItem.md) | 内容 | 可用 | — | 初始关闭，未指定无障碍名称时使用标题 |
| [Alert](components/Alert.md) | Medium | — | — | 中性，关闭后由宿主移除 |
| [Attachment](components/Attachment.md) | Medium | — | — | 默认已完成，失败时可提供重试 |
| [AutoComplete](components/AutoComplete.md) | Medium | 可用 | — | 提示项由宿主提供，组字时不确认候选。菜单按可用空间翻转、滚动 |
| [Avatar](components/Avatar.md) | Medium | 可用 | — | 无图像时回退到名称缩写，默认无状态点 |
| [Badge](components/Badge.md) | Medium | — | — | 默认显示圆点，指定零计数时隐藏，默认上限 99 |
| [Breadcrumb](components/Breadcrumb.md) | Medium | 可用 | — | 最后一项代表当前页，祖先项可激活 |
| [BreadcrumbItem](components/BreadcrumbItem.md) | 内容 | 可用 | — | 可用祖先项可覆盖组回调 |
| [Bubble](components/Bubble.md) | 内容 | — | — | 由宿主配置内容与朝向 |
| [Button](components/Button.md) | Medium | 可用 | — | 普通按钮，内容与图标均可选，加载时阻止重复激活 |
| [ButtonGroup](components/ButtonGroup.md) | 随子项 | 可用 | — | 子项提供选中值，默认单选，组内按钮可单独设置尺寸 |
| [Carousel](components/Carousel.md) | 内容 | — | — | 由状态保存当前页，宿主提供页面 |
| [Cascader](components/Cascader.md) | Medium | 可用 | — | 路径为空，从第一级开始 |
| [Chart](components/Chart.md) | 内容 | — | — | 默认柱状图，空数据展示无数据提示 |
| [Checkbox](components/Checkbox.md) | Medium | 可用 | — | 未选中，半选需要显式设置 |
| [Clipboard](components/Clipboard.md) | Medium | — | — | 复制值由宿主提供，成功后暂时显示反馈 |
| [Collapsible](components/Collapsible.md) | Medium | 可用 | — | 初始收起 |
| [ColorPicker](components/ColorPicker.md) | Medium | 可用 | — | 已提交颜色可为空，未选时使用占位 |
| [Combobox](components/Combobox.md) | Medium | 可用 | — | 已选键由状态提供，默认等高，搜索无结果显示空提示 |
| [Command](components/Command.md) | Medium | — | — | 初始没有条目，高亮与确认分离 |
| [CommandItem](components/CommandItem.md) | 内容 | 可用 | — | 宿主提供稳定键与文字，禁用项不可确认 |
| [DataGrid](components/DataGrid.md) | Medium | 可用 | — | 光标从首格开始，组字期间不提交单元格。宿主验证整批编辑 |
| [DataTable](components/DataTable.md) | Medium | — | — | 委托提供行列，范围选择需显式启用 |
| [DatePicker](components/DatePicker.md) | Medium | 可用 | — | 由日期实体决定单日或范围，未选时显示占位 |
| [DateTimePicker](components/DateTimePicker.md) | Medium | 可用 | — | 由日期实体提供初值和时间精度 |
| [DescriptionList](components/DescriptionList.md) | Medium | — | — | 按字段与值成对展示 |
| [Dialog](components/Dialog.md) | 内容 | — | — | 调用 show 或触发器打开，基础面板默认宽 456 px |
| [Diff](components/Diff.md) | 内容 | — | — | 从 DiffState 读取补丁，只读展示 |
| [Dock](components/Dock.md) | 内容 | — | — | 从持久化实体恢复布局，窗格内容由宿主提供 |
| [DropdownButton](components/DropdownButton.md) | Medium | 可用 | — | 主按钮和菜单分别触发，未选择时不提交菜单键 |
| [Editor](components/Editor.md) | Medium | 可用 | 可编辑 | 原文来自 EditorState，默认可编辑，语言服务由宿主提供 |
| [Empty](components/Empty.md) | Medium | — | — | 使用本地化默认标题，说明和操作可选 |
| [FileDropZone](components/FileDropZone.md) | Medium | 可用 | — | 等待路径或选择请求，文件读取及上传由宿主完成 |
| [FontChooser](components/FontChooser.md) | 内容 | — | — | 由调用方提供当前字体与候选范围 |
| [Form](components/Form.md) | Medium | — | — | 字段按传入顺序排列，组字和编辑不会触发表单提交 |
| [FormField](components/FormField.md) | 内容 | — | — | 必填标记仅作提示，字段组关联名称与必填说明。非空错误通过状态区域报告 |
| [Grid](components/Grid.md) | 内容 | — | — | 选择依赖稳定行键。筛选与折叠保留选择，删除记录清除对应选择 |
| [GridLayout](components/GridLayout.md) | 内容 | — | — | 从布局实体读取区域与选中项 |
| [GroupBox](components/GroupBox.md) | 内容 | — | — | 由宿主组合标题和内容 |
| [HoverCard](components/HoverCard.md) | 内容 | — | — | 等待悬停，触发器和内容分别配置 |
| [InputGroup](components/InputGroup.md) | Medium | 可用 | 可编辑 | 由子输入实体提供内容，禁用传给输入与直接附属按钮 |
| [Keycaps](components/Keycaps.md) | Medium | — | — | 按输入的按键序列显示，空序列无键帽 |
| [Label](components/Label.md) | Medium | 可用 | — | 默认明文，启用遮盖后不泄露原文 |
| [Link](components/Link.md) | Medium | 可用 | — | 无目标和回调时没有跳转动作 |
| [List](components/List.md) | Medium | — | — | 选择与搜索由列表状态维护，空结果可定制 |
| [ListItem](components/ListItem.md) | Medium | 可用 | — | 未选中，文字和辅助内容按行排列 |
| [LiveRegion](components/LiveRegion.md) | 内容 | — | — | 由宿主发布可访问消息，不转移焦点 |
| [Marker](components/Marker.md) | 内容 | — | — | 由宿主指定位置，指示器和加载状态可选 |
| [MaskedInput](components/MaskedInput.md) | Medium | 可用 | — | 从状态读取掩码，未输入时显示格式提示 |
| [Menu](components/Menu.md) | 内容 | — | — | 调用方给定菜单项，激活可用叶项才提交 |
| [Message](components/Message.md) | 内容 | — | — | 消息正文由宿主提供，头像与页脚可选 |
| [MessageScroller](components/MessageScroller.md) | 内容 | — | — | 滚动位置、尾随和历史加载由状态管理 |
| [MetricTable](components/MetricTable.md) | 内容 | — | — | 默认未选中行，列摘要存在时共享摘要行 |
| [NativeMenu](components/NativeMenu.md) | 内容 | — | — | 由操作系统绘制，应用提供菜单项与动作 |
| [Notification](components/Notification.md) | 内容 | — | — | 推入当前窗口后显示，独立于系统通知 |
| [NumberInput](components/NumberInput.md) | Medium | 可用 | — | 由实体决定范围、精度和初值，清空时报告 None |
| [OtpInput](components/OtpInput.md) | Medium | 可用 | — | 位数和掩码由 OtpState 提供，未输入时保留空格轮廓 |
| [Pagination](components/Pagination.md) | Medium | 可用 | — | 由调用方提供当前页和总页数，边界箭头禁用 |
| [Plot](components/Plot.md) | 内容 | — | — | 由宿主定义数据及图形元素 |
| [PlotGrid](components/PlotGrid.md) | 内容 | — | — | 按宿主提供的单元格进行排列 |
| [Popover](components/Popover.md) | Medium | 可用 | — | 默认关闭，显式 open 时由宿主控制 |
| [Progress](components/Progress.md) | Medium | — | — | 初值零，限制在 0–100 |
| [ProgressCircle](components/ProgressCircle.md) | Medium | — | — | 初值零，默认确定进度 |
| [PropertyGrid](components/PropertyGrid.md) | Medium | 可用 | — | 初始值随属性项，分组控制折叠状态 |
| [Questionnaire](components/Questionnaire.md) | Medium | — | — | 由问卷实体保存步骤与答案，提交由宿主处理 |
| [Radio](components/Radio.md) | Medium | 可用 | — | 未选中，宿主维护组内互斥 |
| [RadioGroup](components/RadioGroup.md) | 内容 | — | — | 按子项状态导航，跳过不可用项 |
| [Rating](components/Rating.md) | Medium | 可用 | — | 初值为零，未选中星标 |
| [Resizable](components/Resizable.md) | 内容 | — | — | 各面板初始尺寸和约束来自宿主 |
| [SearchField](components/SearchField.md) | Medium | 可用 | 可编辑 | 初始查询由宿主提供，空闲且无文本时可显示快捷键 |
| [SearchableList](components/SearchableList.md) | Medium | — | — | 委托提供查询、分组和空结果 |
| [Segments](components/Segments.md) | Medium | 可用 | — | 未选或键失效时回退到首项，空集合不绘制滑块 |
| [Select](components/Select.md) | Medium | 可用 | — | 默认无选中值，空集合或全禁用时不可展开，自定义空视图除外 |
| [Separator](components/Separator.md) | 内容 | — | — | 默认用于视觉分隔，文字按需提供 |
| [SettingCard](components/SettingCard.md) | 内容 | — | — | 标题必填，描述、错误、操作和展开内容按需提供 |
| [Settings](components/Settings.md) | Medium | — | — | 页面与查询由 SettingsState 保存 |
| [Sheet](components/Sheet.md) | 内容 | — | — | 由窗口打开，方向和尺寸可配置 |
| [ShimmerText](components/ShimmerText.md) | 内容 | — | — | 由宿主提供文本，静止时保留文字 |
| [ShortcutRecorder](components/ShortcutRecorder.md) | Medium | 可用 | — | 调用方给定原始组合键，等待用户启动录制 |
| [Sidebar](components/Sidebar.md) | Medium | — | — | 未指定选中项，默认宽 196 px |
| [Skeleton](components/Skeleton.md) | Medium | — | — | 默认显示占位，加载完毕后显示子内容 |
| [Slider](components/Slider.md) | Medium | 可用 | — | 范围、步进和当前值来自 SliderState |
| [SpeechButton](components/SpeechButton.md) | Medium | 可用 | — | 识别状态由实体提供，音频和识别器由宿主提供 |
| [Spinner](components/Spinner.md) | Medium | — | — | 默认运行，减少动效时保留静态提示 |
| [StatusBar](components/StatusBar.md) | 内容 | — | — | 左右区域由宿主填充 |
| [StatusPill](components/StatusPill.md) | Medium | — | — | 中性，默认仅展示状态 |
| [Stepper](components/Stepper.md) | Medium | 可用 | — | 调用方给定初值与范围，越界时限制到端点，步长为一 |
| [Switch](components/Switch.md) | Medium | 可用 | — | 默认关闭。高对比模式优先使用主题强调色 |
| [TabBar](components/TabBar.md) | Medium | — | — | 默认未指定选中索引，由宿主维护选项 |
| [Tag](components/Tag.md) | Medium | 可用 | — | 中性，未提供操作时没有移除行为 |
| [TextField](components/TextField.md) | Medium | 可用 | 可编辑 | 输入实体提供原文，默认空占位，可编辑 |
| [TextView](components/TextView.md) | 内容 | — | — | 静态源或持久实体提供文档，无编辑行为 |
| [Textarea](components/Textarea.md) | Medium | 可用 | 可编辑 | 由 TextareaState 决定行数和原文，默认可编辑 |
| [TimeField](components/TimeField.md) | Medium | 可用 | — | 新建实体默认到分钟，程序赋值不发送用户变更 |
| [TimePlot](components/TimePlot.md) | 内容 | — | — | 宿主给定时间范围和上限，缺失值断开曲线 |
| [Timeline](components/Timeline.md) | Medium | 可用 | — | 初始折叠，展开键由宿主维护 |
| [Toast](components/Toast.md) | 内容 | — | — | 调用 show 后展示，成功默认 3 秒，其他默认 5 秒 |
| [Toggle](components/Toggle.md) | Medium | 可用 | — | 未按下，宿主写回 checked |
| [ToggleGroup](components/ToggleGroup.md) | Medium | 可用 | — | 初值由各子项提供，单选和分段布局需要显式启用 |
| [Toolbar](components/Toolbar.md) | Small | 可用 | — | 默认小号，子控件保留各自操作 |
| [Tooltip](components/Tooltip.md) | 内容 | — | — | 触发后显示，移出后关闭 |
| [Tour](components/Tour.md) | Medium | 可用 | — | 步骤索引由宿主提供，None 表示关闭 |
| [TransferList](components/TransferList.md) | Medium | 可用 | — | 目标键集合初始为空，勾选和移动是两个动作 |
| [Tree](components/Tree.md) | Medium | — | — | 节点、展开键与选择来自树状态 |
| [TreeSelect](components/TreeSelect.md) | Medium | 可用 | — | 默认没有选中叶，分支初始展开 |
| [VirtualList](components/VirtualList.md) | 内容 | — | — | 行高由宿主给定，按视口构造行 |
| [WindowFrame](components/WindowFrame.md) | 内容 | — | — | 默认卡片式，标题栏与侧栏可单独覆盖 |
