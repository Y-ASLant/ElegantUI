# 按任务选组件 · Choose by task

适用版本为 ElegantUI 0.1.1 候选与 GPUI Kit 1.2.0。已发布的 0.1.0 请先看[版本差异](../CHANGELOG.md)。首次接入请从 [最小应用](../examples/minimal.rs) 开始。在 [Gallery](gallery-guide.md) 中按 Ctrl+F 搜索下表的类型或示例 ID。

For the ElegantUI 0.1.1 candidate and GPUI Kit 1.2.0, start with the [minimal app](../examples/minimal.rs). For the published version, check [changes since 0.1.0](../CHANGELOG.md). Press Ctrl+F in the [Gallery](gallery-guide.en.md) to find an example by name. Each linked component page contains a minimal snippet and a link to its rendering code.

## 选择入口 · Imports

| 任务 · Task | 首选路径 · Start here | 何时切换 · When to switch |
| --- | --- | --- |
| 新应用 · New application | [ElegantApp](../src/app.rs) + `elegant_ui::prelude::basic::*` | 已有事件循环和窗口时参考 [workbench](../examples/workbench.rs)。Use explicit initialization for an existing host. |
| 常规操作 · Actions | [Button](components/Button.md) | 组合按钮的子项用 GroupButton。Use the Kit builder for [ButtonGroup](components/ButtonGroup.md) children. |
| 开关与选项 · Controlled values | [Switch](components/Switch.md)、[Checkbox](components/Checkbox.md)、[Radio](components/Radio.md) | `bind` 适合直接回写。Use an explicit callback to validate or reject a change. |
| 数值与步骤 · Numbers and steps | [NumberInput](components/NumberInput.md) 支持输入，[Stepper](components/Stepper.md) 用于增减 | 流程进度用 StepIndicator。Use StepIndicator for workflow progress. |
| 搜索选择 · Search and pick | [Select](components/Select.md) 按稳定键确认，[Combobox](components/Combobox.md) 支持可编辑输入 | 保留自由文本并提供建议时用 [AutoComplete](components/AutoComplete.md)。Use AutoComplete to suggest values without requiring a choice. |
| 原生能力 · Kit interoperability | [Fluent 与 Kit 入口对照](../GPUI_KIT.md) | 原始泛型、委托与插槽从具体模块导入。Use named module imports for native generics, delegates and slots. |

## 设置页 · Preferences

运行 `cargo run --locked --example minimal`。主题预览参考 [themed](../examples/themed.rs)，输入和读屏参考 [accessibility](../examples/accessibility.rs)。

1. [TextField](components/TextField.md) 的 InputState 由宿主持有。Keep the entity between renders to preserve composition, focus and selection.
2. [Form](components/Form.md) 组合 [FormField](components/FormField.md)。在宿主校验必填内容，错误放在字段旁并将焦点移到首个错误。Validate in the host and focus the first invalid field.
3. [Dialog](components/Dialog.md) 用于必须确认的变更，[Popover](components/Popover.md) 用于就地编辑。Esc 先取消组字，再收起选择器，最后关闭弹窗。Escape dismisses one active layer at a time.
4. [Toast](components/Toast.md) 提示结果。阻止重复提交，避免同一消息重复播报。Guard against duplicate writes and repeated announcements.

## 库存与表格 · Inventory and data views

运行 `cargo run --locked --example workbench`。参考 [库存测试](../tests/inventory.rs) 核对筛选、编辑、重试和焦点。

| 需要 · Need | 选择 · Component | 状态归属 · State |
| --- | --- | --- |
| 少量自定义行 · Custom rows | [Table](kit-guide.md) | 宿主按行组合 TableRow 和 TableCell。Compose the cells yourself. |
| 指标读数 · Compact metrics | [MetricTable](components/MetricTable.md) | 选择与排序由调用方控制。The host supplies selection and sort order. |
| 自定义数据委托 · Delegate-backed table | [DataTable](components/DataTable.md) | 保留 TableState，提供 TableDelegate 和 TableColumn。Keep the delegate state between renders. |
| 分层数据、增量刷新 · Hierarchy and patches | [Grid](components/Grid.md) | 用稳定行键，后台更新完成后读取可见顺序。Use stable keys and check is_updating before reading the final order. |
| 区域选择与批量粘贴 · Range editing | [DataGrid](components/DataGrid.md) | DataGridState 负责本地整批校验，远端写入与冲突由宿主处理。Local validation and server persistence are separate steps. |
| 自绘列表 · Custom list | [VirtualList](components/VirtualList.md) | 只构造请求范围。Render only the requested range. |

工具栏用 [Toolbar](components/Toolbar.md) 或 `layout::toolbar_for(cx)`。用 [SearchField](components/SearchField.md) 筛选，[Menu](components/Menu.md) 处理行命令。选择栏可组合 [Sidebar](components/Sidebar.md)、[TabBar](components/TabBar.md) 和 [Tree](components/Tree.md)。

Keep the edited record's key when a query reorders the rows. A new row at the same index may represent a different record. Use arrow keys for focus, Enter for confirmation and Escape to cancel edits.

用[库存宿主](../tools/acceptance/inventory.rs)练习跨页查询、批量粘贴、撤销、超时和版本冲突。商品与明细分别使用稳定键。保存前检查[动态字段和异步校验](../API.md#动态明细与异步校验)，切换商品时保留未确认的单元格。

Run the [standalone apps](../CONTRIBUTING.md#解包后的独立应用) with the unpacked SDK. In the inventory grid, paste two rows, switch products and cancel the switch. The draft and selection should stay together. Try a timeout, retry once, then verify the saved version in the history.

## 实时监控 · Monitoring

[TimePlot](components/TimePlot.md) 适合时间序列，[Chart](components/Chart.md) 适合离散图表。保留样本和 Series，避免每帧重建。加载、空数据、失败、重试由 [Resource](../src/flow.rs) 管理。可运行的切源与关窗用例见 [monitor](../tests/monitor.rs)。

Reuse Series for unchanged data. When the user switches sources, stale responses must not overwrite the new chart. Keep the stream, retry policy and retention limit in the host. See the [four page compositions](../gallery/examples/quality_pages.rs) for reproducible screenshots using fixed data.

[告警表](../tools/acceptance/monitor/alerts.rs)和[商品目录](../tools/acceptance/inventory/catalog.rs)共享[分页数据源](../API.md#分页数据源)。两种宿主分别限制为 2 页和 3 页缓存。Include filter, sort and source in the query key. Use `PagedResource::request` to fetch a page, `resolve` to accept a complete response and `retry` to bypass the cache. Invalidate after a write, even if the total row count stays the same.

```sh
cargo test --locked --features ui-tests --test inventory --test monitor --test kit_parity
```

## 导出与升级 · Export and upgrade

在配置面板中先检查依赖，再复制片段或完整程序。只依赖 `elegant-ui` 的程序可以移到独立 SDK 项目。标明 `elegant-ui-gallery` 的演示需要仓库内的展示宿主。同一页面反复使用有状态片段时，给每个实例稳定且不同的 ID。

Check the copied Cargo dependency first. Gallery-hosted scenarios require the local Gallery crate. Use a distinct, stable key for every stateful snippet instance, including after reordering. Recheck the [migration notes](../API.md#兼容与迁移) before upgrading and re-export affected snippets.

### 需要 Gallery 的示例 · Hosted scenarios

0.1.1 候选的导出清单有 43 个依赖本地 Gallery 的场景。下表按示例 ID 列出使用的宿主状态。单个构建器能独立使用时，可从右列指向的 SDK 示例起步。当前清单记录了依赖关系，后续仍可把通用逻辑迁出。

These 43 examples include scenario data or window state. For the SDK alone, use the component links in the last column. The generated dependency block identifies the required host.

| 场景 · Scenario | Gallery ID | 接入建议 · SDK entry |
| --- | --- | --- |
| 采样与指标（14） | `gauge` `zoom` `rate` `worker` `threshold` `composition` `kernel` `clock` `reveal` `recording` `format` `average` `change_range` `crossfade` | 保留单位换算、采样历史、后台任务和动画时间。基础绘图可独立使用 [TimePlot](components/TimePlot.md)。 |
| 窗口与系统（8） | `mica` `theme_accent` `stage` `tray` `floating` `strip` `hide_tray` `exit_prompt` | 保留窗口管理、系统偏好和托盘模拟。应用主题参考 [themed](../examples/themed.rs)。 |
| 面板与设备（6） | `cores` `matrix` `device` `editor_panel` `rail` `locate` | 保留处理器拓扑、设备选中、面板拖动和章节位置。通用导航与属性编辑分别使用 [Sidebar](components/Sidebar.md)、[PropertyGrid](components/PropertyGrid.md)。 |
| 业务草稿（8） | `rules` `threshold_editor` `featured` `order_hold` `watch` `task` `cleanup` `welcome` | 保留演示的草稿、去重、排序、步骤和确认规则。通用字段从 [Form](components/Form.md) 或 [Select](components/Select.md) 开始。 |
| 报告与诊断（7） | `facts` `report` `release` `outcomes` `locks` `support` `property_sheet` | 保留示例记录、脱敏、局部重试和复制流程。简单描述列表使用 [DescriptionList](components/DescriptionList.md)。 |
