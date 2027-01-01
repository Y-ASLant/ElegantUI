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

[组件索引](components/README.md)链接到每个类型的用法和默认值。用[源表](components.tsv)中的 Gallery ID 查询[附加状态](../tests/visual/control-states.txt)和[展开清单](../tests/visual/expanded.txt)。同一示例可对应多个类型，组合子项只计一次。

以下按公开入口分组，封装方法见 [Kit 接口对照](kit-parity.md)。

**Fluent 封装**　`Accordion`、`Alert`、`Attachment`、`Avatar`、`Badge`、`Breadcrumb`、`Button`、`Carousel`、`Checkbox`、`Clipboard`、`Collapsible`、`ColorPicker`、`Combobox`、`Command`、`DatePicker`、`Dialog`、`Diff`、`DropdownButton`、`Empty`、`Form`、`Keycaps`、`Label`、`Link`、`List`、`Message`、`NumberInput`、`OtpInput`、`Pagination`、`Popover`、`Progress`、`Questionnaire`、`Radio`、`Rating`、`Select`、`Sidebar`、`Skeleton`、`Slider`、`Spinner`、`Switch`、`Tag`、`TextField`、`TextView`、`Textarea`、`TimeField`、`Toggle`、`ToggleGroup`、`Tree`。

**Kit 原生转出**　`Bubble`、`ButtonGroup`、`DataTable`、`DescriptionList`、`GroupBox`、`HoverCard`、`InputGroup`、`LiveRegion`、`Marker`、`MessageScroller`、`NativeMenu`、`Notification`、`Plot`、`ProgressCircle`、`SearchableList`、`Separator`、`Settings`、`Sheet`、`ShimmerText`、`SpeechButton`、`StatusBar`、`TabBar`、`Toolbar`、`Tooltip`。

**SDK 扩展或适配**　`AutoComplete`、`Cascader`、`Chart`、`DataGrid`、`DateTimePicker`、`Dock`、`Editor`、`FileDropZone`、`FontChooser`、`Grid`、`GridLayout`、`MaskedInput`、`Menu`、`MetricTable`、`PlotGrid`、`PropertyGrid`、`RadioGroup`、`Resizable`、`SearchField`、`Segments`、`SettingCard`、`ShortcutRecorder`、`StatusPill`、`Stepper`、`TimePlot`、`Timeline`、`Toast`、`Tour`、`TransferList`、`TreeSelect`、`VirtualList`、`WindowFrame`。

**SDK 扩展或适配 · 组合子项**　`FormField`。

**Fluent 封装 · 组合子项**　`AccordionItem`、`BreadcrumbItem`、`CommandItem`、`ListItem`。
