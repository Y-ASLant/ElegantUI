# 组件范围与验收矩阵

[执行进度](../TODO.md) · [十二项质量标准](../QUALITY.md) · [上游入口](kit-parity.md) · [状态清单](../tests/visual/control-states.txt)

## 首批 24 项

基准 `27c64a3`。主责按 [TODO](../TODO.md) 中的任务角色分配。SDK 负责交互实现，质量负责复现与证据，平台负责真实设备。下表给出首选检查位置。测试入口表示从哪里开始核对，具体分支的结果以验收记录为准。

每行共同检查明暗、高对比、窄窗与字号、禁用或只读、键盘焦点与无障碍名称。对可编辑组件加组字，对可选择组件加高亮与确认分离，对浮层加取消与焦点恢复。无对应行为的项目标出不适用原因。每次变更记录操作、结果和剩余风险。

| 类型 | 检查入口 | 验收重点 | 组合或实机复核 |
| --- | --- | --- | --- |
| [Button](components/Button.md) | [ordinary](../tests/ordinary.rs) | 禁用或加载时不触发，回车与鼠标单次激活 | 双击后立即卸载，旧回调不再执行 |
| [Switch](components/Switch.md) | [experience](../tests/experience.rs) | 受控值只回写一次，焦点可见 | 讲述人切换与回焦只读一次 |
| [Checkbox](components/Checkbox.md) | [essentials](../tests/essentials.rs) | 空格与指针切换 | 半选切换与禁用交叉 |
| [Radio](components/Radio.md) | [essentials](../tests/essentials.rs) | 同组只选一个 | 重排并禁用当前项后的方向键 |
| [TextField](components/TextField.md) | [boundaries](../tests/boundaries.rs) | 组字期间回车不保存 | 混合表情、缩放中取消预编辑 |
| [SearchField](components/SearchField.md) | [ordinary](../tests/ordinary.rs) | 焦点底线与快捷提示切换 | 清空后迟到的查询不能覆盖输入 |
| [NumberInput](components/NumberInput.md) | [contracts](../tests/contracts.rs) | 受控回写接口 | 上下限、非法文本、失焦及提交次数 |
| [Select](components/Select.md) | [ordinary](../tests/ordinary.rs) | 方向键高亮、Esc 取消、Enter 确认稳定键 | 对话框内选择、移除触发器及读屏 |
| [AutoComplete](components/AutoComplete.md) | [boundaries](../tests/boundaries.rs) | 临边翻转与末项可见 | 候选乱序后取消与重试 |
| [Combobox](components/Combobox.md) | [kit_parity](../tests/kit_parity.rs) | 清除只通知一次，禁用时无效 | 重开后旧选项不得提交 |
| [Form](components/Form.md) | [experience](../tests/experience.rs) | 校验顺序、重复提交、保留草稿 | 并发请求与关闭弹层 |
| [FormField](components/FormField.md) | [boundaries](../tests/boundaries.rs) | 必填和旧错误清理 | 重排行时关联状态和焦点 |
| [Dialog](components/Dialog.md) | [kit_parity](../tests/kit_parity.rs) | 拒绝关闭不丢焦点 | 内层弹窗逐层退出并归还焦点 |
| [Menu](components/Menu.md) | [ordinary](../tests/ordinary.rs) | 只在确认叶项时提交 | 多级菜单关闭后焦点与锚点 |
| [Popover](components/Popover.md) | [kit_parity](../tests/kit_parity.rs) | 外部点击策略与 Esc | 跨窗口焦点、滚动及触发器消失 |
| [Sidebar](components/Sidebar.md) | [controls](../tests/controls.rs) | 选择与分隔条拖动互不干扰 | 区分 Sidebar 与 layout::navigation 的方向和键盘行为 |
| [TabBar](components/TabBar.md) | [design](../tests/design.rs) | 默认几何与控件混排 | 核对原生 TabBar 和布局助手的方向及读屏序号 |
| [Tree](components/Tree.md) | [controls](../tests/controls.rs) | 事件携带稳定键 | 折叠、删除焦点子节点与左右键 |
| [Toolbar](components/Toolbar.md) | [design](../tests/design.rs) | 同排几何、输入策略 | 窄窗口和 RTL 排序、键盘与溢出 |
| [VirtualList](components/VirtualList.md) | [controls](../tests/controls.rs) | 末行跳转与有限绘制 | 跳转时刷新数据，检查焦点和预取范围 |
| [Grid](components/Grid.md) | [boundaries](../tests/boundaries.rs) | 删除子树清理选择 | 后台查询乱序与跨页主键 |
| [DataGrid](components/DataGrid.md) | [boundaries](../tests/boundaries.rs) | 组字期间不修改单元格 | 多行粘贴失败整批撤销，冲突恢复 |
| [DataTable](components/DataTable.md) | [kit_parity](../tests/kit_parity.rs) | 原生类型与委托接入 | 分页重排、空态、失败和重试 |
| [Toast](components/Toast.md) | [ordinary](../tests/ordinary.rs) | 窗口服务及通知宿主 | 去重、过期后点击穿透和辅助播报 |

## R2 事件与数据验收

以下为 2026-12-31 的 GPUI 虚拟窗口和公开接口回放。每行只对应所列场景。真机读屏、跨进程输入法和实体触摸的验收范围见 [平台记录](accessibility.md)。

| 操作 | 事件与最终值 | 回归入口 |
| --- | --- | --- |
| 受控值、快捷绑定、显式回调 | 一次操作回写一次，禁用后不触发，重复渲染不累加订阅 | [experience](../tests/experience.rs)、[ordinary](../tests/ordinary.rs)、[contracts](../tests/contracts.rs) |
| 搜索列表和选项状态 | 移动只高亮，读屏状态随键盘移动，确认后提交一个稳定键。触发器移除时清理菜单，重新挂载不复用旧回调 | [kit_parity](../tests/kit_parity.rs)、[boundaries](../tests/boundaries.rs) |
| 弹窗中输入 `中🙂` 并预编辑 `wen` | 切换至 150%，Enter 不提交。第一次 Esc 恢复前缀和输入焦点，第二次关搜索，第三次关弹窗并回到原焦点。业务选择为零次 | [escape_cancels_preedit_then_the_search_then_the_dialog](../tests/kit_parity.rs) |
| 两个窗口分别在表格上打开菜单 | 在 A 窗口取消后焦点只回到 A 的表格，B 的菜单仍有焦点。在 B 确认后只有 B 提交一次。随后 A 的方向键不改变 B 的选中记录 | [inventory](../tests/inventory.rs) |
| 库存过滤和两次查询倒序返回 | 新结果按 B、A 排列，A 仍被选中。旧查询不能覆盖新集合。重复保存未发起第二次写入，删除 B 不改变 A。超时后保留 A 的数量，重试成功后重置到最后保存值 | [inventory](../tests/inventory.rs)、[v02](../tests/v02.rs) |
| 监控切源、断线、空数据和恢复 | 旧失败不替换新曲线。取消后忽略响应，窗口关闭后令牌失效，撤销、加载和错误分支互斥 | [monitor](../tests/monitor.rs) |

重放上述关联用例及标准控件检查。初次 107 项通过，随后补充双窗口用例并单独重跑 inventory 的 3 项。该命令使用默认 SDK 功能和 UI 测试接口。

```sh
cargo test --locked --features ui-tests --test monitor --test inventory --test kit_parity --test boundaries --test experience --test fluent --test controls --test essentials --test ordinary --test families --test contracts --test v02 --example accessibility -- --test-threads=1
```

## 登记范围

按 [components.tsv](components.tsv) 顺序核对。链接指向具体用途、默认值和示例。来源按公开入口归类，原生转出包括别名，独立封装以 [Kit 接口对照](kit-parity.md) 的方法校验范围为准。其他由 SDK 提供的扩展或适配可复用上游实现。组合子项单独标记，不增加总数。

所有示例均有六种基本渲染配置。附加状态来自 [构造器状态](../tests/visual/control-states.txt)，展开项来自 [开关清单](../tests/visual/expanded.txt)。同一示例可展示多个类型，状态数按示例记录，不代表每个子项均已独立验证。

| 类型与用途 | 公开入口 | Gallery ID | 附加状态数 | 开关对照 |
| --- | --- | --- | ---: | --- |
| [Button](components/Button.md) | Fluent 封装 | `button` | 7 | — |
| [ButtonGroup](components/ButtonGroup.md) | Kit 原生转出 | `button_group` | 5 | — |
| [Toggle](components/Toggle.md) | Fluent 封装 | `toggle_button` | 5 | — |
| [ToggleGroup](components/ToggleGroup.md) | Fluent 封装 | `toggle_group` | 5 | — |
| [Switch](components/Switch.md) | Fluent 封装 | `switch` | 8 | — |
| [Checkbox](components/Checkbox.md) | Fluent 封装 | `checkbox` | 8 | — |
| [Radio](components/Radio.md) | Fluent 封装 | `radio` | 7 | — |
| [RadioGroup](components/RadioGroup.md) | SDK 扩展或适配 | `radio` | 7 | — |
| [Slider](components/Slider.md) | Fluent 封装 | `slider` | 4 | — |
| [Rating](components/Rating.md) | Fluent 封装 | `rating` | 4 | — |
| [Segments](components/Segments.md) | SDK 扩展或适配 | `segments` | 7 | — |
| [TextField](components/TextField.md) | Fluent 封装 | `input` | 7 | — |
| [InputGroup](components/InputGroup.md) | Kit 原生转出 | `input_group` | 7 | — |
| [OtpInput](components/OtpInput.md) | Fluent 封装 | `otp_input` | 4 | — |
| [SearchField](components/SearchField.md) | SDK 扩展或适配 | `search_field` | 6 | — |
| [Textarea](components/Textarea.md) | Fluent 封装 | `textarea` | 5 | — |
| [MaskedInput](components/MaskedInput.md) | SDK 扩展或适配 | `masked_input` | 2 | — |
| [NumberInput](components/NumberInput.md) | Fluent 封装 | `number_input` | 2 | — |
| [AutoComplete](components/AutoComplete.md) | SDK 扩展或适配 | `auto_complete` | 2 | 有 |
| [Select](components/Select.md) | Fluent 封装 | `select` | 7 | 有 |
| [TreeSelect](components/TreeSelect.md) | SDK 扩展或适配 | `tree_select` | 2 | 有 |
| [Cascader](components/Cascader.md) | SDK 扩展或适配 | `cascader` | 2 | 有 |
| [TransferList](components/TransferList.md) | SDK 扩展或适配 | `transfer_list` | 3 | — |
| [Combobox](components/Combobox.md) | Fluent 封装 | `combobox` | 4 | 有 |
| [DatePicker](components/DatePicker.md) | Fluent 封装 | `date` | 3 | 有 |
| [DateTimePicker](components/DateTimePicker.md) | SDK 扩展或适配 | `date_time_picker` | 2 | 有 |
| [TimeField](components/TimeField.md) | Fluent 封装 | `time_field` | 3 | — |
| [ColorPicker](components/ColorPicker.md) | Fluent 封装 | `color` | 2 | 有 |
| [Stepper](components/Stepper.md) | SDK 扩展或适配 | `stepper` | 4 | — |
| [ShortcutRecorder](components/ShortcutRecorder.md) | SDK 扩展或适配 | `recorder` | 2 | — |
| [Keycaps](components/Keycaps.md) | Fluent 封装 | `keycaps` | 2 | — |
| [FontChooser](components/FontChooser.md) | SDK 扩展或适配 | `fonts` | 0 | 有 |
| [Form](components/Form.md) | Fluent 封装 | `form` | 0 | — |
| [FormField](components/FormField.md) | SDK 扩展或适配 · 组合子项 | `form` | 0 | — |
| [Label](components/Label.md) | Fluent 封装 | `label` | 4 | — |
| [PropertyGrid](components/PropertyGrid.md) | SDK 扩展或适配 | `property_grid` | 2 | — |
| [FileDropZone](components/FileDropZone.md) | SDK 扩展或适配 | `file_drop_zone` | 2 | — |
| [Avatar](components/Avatar.md) | Fluent 封装 | `avatar` | 3 | — |
| [Badge](components/Badge.md) | Fluent 封装 | `badge` | 5 | — |
| [Alert](components/Alert.md) | Fluent 封装 | `alert` | 4 | — |
| [StatusPill](components/StatusPill.md) | SDK 扩展或适配 | `pill` | 3 | — |
| [Tag](components/Tag.md) | Fluent 封装 | `tag` | 5 | — |
| [Progress](components/Progress.md) | Fluent 封装 | `progress` | 6 | — |
| [ProgressCircle](components/ProgressCircle.md) | Kit 原生转出 | `progress_circle` | 4 | — |
| [Spinner](components/Spinner.md) | Fluent 封装 | `loading` | 2 | — |
| [Skeleton](components/Skeleton.md) | Fluent 封装 | `skeleton` | 2 | — |
| [Empty](components/Empty.md) | Fluent 封装 | `empty_state` | 2 | — |
| [Toast](components/Toast.md) | SDK 扩展或适配 | `toast` | 0 | 有 |
| [Notification](components/Notification.md) | Kit 原生转出 | `notification` | 0 | 有 |
| [LiveRegion](components/LiveRegion.md) | Kit 原生转出 | `live_region` | 0 | — |
| [Tooltip](components/Tooltip.md) | Kit 原生转出 | `rich_tooltip` | 0 | 有 |
| [HoverCard](components/HoverCard.md) | Kit 原生转出 | `hover_card` | 0 | 有 |
| [Popover](components/Popover.md) | Fluent 封装 | `popover` | 5 | 有 |
| [Dialog](components/Dialog.md) | Fluent 封装 | `window_dialog` | 0 | 有 |
| [Sheet](components/Sheet.md) | Kit 原生转出 | `side_sheet` | 0 | 有 |
| [Menu](components/Menu.md) | SDK 扩展或适配 | `menu` | 0 | 有 |
| [DropdownButton](components/DropdownButton.md) | Fluent 封装 | `dropdown_button` | 3 | 有 |
| [Tour](components/Tour.md) | SDK 扩展或适配 | `tour` | 2 | 有 |
| [Timeline](components/Timeline.md) | SDK 扩展或适配 | `event_timeline` | 2 | — |
| [Accordion](components/Accordion.md) | Fluent 封装 | `accordion` | 5 | — |
| [AccordionItem](components/AccordionItem.md) | Fluent 封装 · 组合子项 | `accordion` | 5 | — |
| [Collapsible](components/Collapsible.md) | Fluent 封装 | `collapsible` | 6 | — |
| [Pagination](components/Pagination.md) | Fluent 封装 | `pagination` | 5 | — |
| [Sidebar](components/Sidebar.md) | Fluent 封装 | `side_menu` | 4 | — |
| [Breadcrumb](components/Breadcrumb.md) | Fluent 封装 | `breadcrumb` | 4 | — |
| [BreadcrumbItem](components/BreadcrumbItem.md) | Fluent 封装 · 组合子项 | `breadcrumb` | 4 | — |
| [TabBar](components/TabBar.md) | Kit 原生转出 | `tab_bar` | 0 | — |
| [Link](components/Link.md) | Fluent 封装 | `link` | 5 | — |
| [Clipboard](components/Clipboard.md) | Fluent 封装 | `clipboard` | 0 | — |
| [Resizable](components/Resizable.md) | SDK 扩展或适配 | `resizable` | 0 | — |
| [Dock](components/Dock.md) | SDK 扩展或适配 | `dock` | 0 | 有 |
| [GridLayout](components/GridLayout.md) | SDK 扩展或适配 | `grid_layout` | 0 | 有 |
| [Carousel](components/Carousel.md) | Fluent 封装 | `carousel` | 0 | — |
| [List](components/List.md) | Fluent 封装 | `list_view` | 7 | — |
| [ListItem](components/ListItem.md) | Fluent 封装 · 组合子项 | `list_view` | 7 | — |
| [Tree](components/Tree.md) | Fluent 封装 | `tree_view` | 0 | — |
| [VirtualList](components/VirtualList.md) | SDK 扩展或适配 | `virtual_list` | 0 | — |
| [SearchableList](components/SearchableList.md) | Kit 原生转出 | `searchable_list` | 0 | 有 |
| [Grid](components/Grid.md) | SDK 扩展或适配 | `large_grid` | 0 | 有 |
| [DataGrid](components/DataGrid.md) | SDK 扩展或适配 | `data_grid` | 2 | — |
| [MetricTable](components/MetricTable.md) | SDK 扩展或适配 | `table` | 0 | — |
| [DataTable](components/DataTable.md) | Kit 原生转出 | `data_table` | 0 | 有 |
| [Editor](components/Editor.md) | SDK 扩展或适配 | `editor` | 4 | 有 |
| [Diff](components/Diff.md) | Fluent 封装 | `diff` | 0 | 有 |
| [TextView](components/TextView.md) | Fluent 封装 | `text_view` | 0 | — |
| [Command](components/Command.md) | Fluent 封装 | `command` | 6 | 有 |
| [CommandItem](components/CommandItem.md) | Fluent 封装 · 组合子项 | `command` | 6 | 有 |
| [Chart](components/Chart.md) | SDK 扩展或适配 | `chart` | 0 | — |
| [TimePlot](components/TimePlot.md) | SDK 扩展或适配 | `plot` | 0 | — |
| [Plot](components/Plot.md) | Kit 原生转出 | `plot_primitives` | 0 | — |
| [PlotGrid](components/PlotGrid.md) | SDK 扩展或适配 | `core_grid` | 0 | — |
| [SettingCard](components/SettingCard.md) | SDK 扩展或适配 | `setting` | 0 | — |
| [Settings](components/Settings.md) | Kit 原生转出 | `settings` | 0 | 有 |
| [Separator](components/Separator.md) | Kit 原生转出 | `separator` | 0 | — |
| [GroupBox](components/GroupBox.md) | Kit 原生转出 | `group_box` | 0 | — |
| [DescriptionList](components/DescriptionList.md) | Kit 原生转出 | `description_list` | 0 | — |
| [Marker](components/Marker.md) | Kit 原生转出 | `marker` | 0 | — |
| [ShimmerText](components/ShimmerText.md) | Kit 原生转出 | `shimmer_text` | 0 | — |
| [StatusBar](components/StatusBar.md) | Kit 原生转出 | `status_bar` | 0 | — |
| [WindowFrame](components/WindowFrame.md) | SDK 扩展或适配 | `caption` | 0 | 有 |
| [Toolbar](components/Toolbar.md) | Kit 原生转出 | `toolbar_group` | 0 | — |
| [Attachment](components/Attachment.md) | Fluent 封装 | `attachment` | 0 | — |
| [Bubble](components/Bubble.md) | Kit 原生转出 | `bubble` | 0 | — |
| [Message](components/Message.md) | Fluent 封装 | `message` | 0 | — |
| [MessageScroller](components/MessageScroller.md) | Kit 原生转出 | `message_scroller` | 0 | — |
| [Questionnaire](components/Questionnaire.md) | Fluent 封装 | `questionnaire` | 0 | 有 |
| [SpeechButton](components/SpeechButton.md) | Kit 原生转出 | `speech_input` | 0 | — |
| [NativeMenu](components/NativeMenu.md) | Kit 原生转出 | `native_menu` | 0 | 有 |
