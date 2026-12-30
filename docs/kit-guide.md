# GPUI Kit 标准组件接入

[English](kit-guide.en.md) · [使用画廊](gallery-guide.md) · [桌面无障碍验证](accessibility.md)

[标准组件清单](kit-catalog.tsv)按官方主题记录原生路径、常用路径、文档和示例。导入路径前加 `elegant_ui::`。示例列中的短名称为 [Gallery](../GALLERY.md) 示例 ID，文件路径指向可单独运行的示例。

## 检查导入内容

运行 `cargo run --locked --example standard_controls` 打开[导入预览](../examples/standard_controls.rs)。滚动查看文件、预览首项，再分别尝试取消和确认导入。操作只更新内存中的示例状态。

| 官方主题 | 常用入口 | 用法与边界 |
| --- | --- | --- |
| AlertDialog | `component::dialog::AlertDialog` | 在按钮回调中调用 `open_alert_dialog`，由根视图管理浮层。仅在 `on_ok` 写入提交结果。保留取消路径，校验失败时返回 false。 |
| Table | `component::Table` | 用 `TableHeader` 和 `TableBody` 组合少量行。大量委托数据用 [DataTable](components/DataTable.md)，可编辑单元格用 [DataGrid](components/DataGrid.md)。 |
| Scrollable | `component::scroll::ScrollableElement` | 为有边界的容器启用 `overflow_y_scrollbar()`。让内容区占剩余高度，避免给已有滚动的列表叠加同方向滚动条。 |
| Icon | `elegant_ui::icon` | 用语义前景色和项目图标名。仅显示图标的按钮需要可访问名称。需要 Kit 原生图标时使用 `kit::component::Icon`。 |
| Image | `kit::img` | 在应用上注册资源，提供确定尺寸来保留加载空间。用 `with_fallback` 处理无效资源。 |
| Root View | `kit::component::Root` | `kit::open_window` 已安装根视图。使用底层窗口 API 时，参考[导出示例的虚拟窗口](../examples/export_review.rs)，每个窗口只挂载一次根视图。 |
| Focus Trap | `kit::component::FocusTrapElement` | 仅在自定义区域打开时约束 Tab 导航。使用稳定 ID，关闭后把焦点交回触发器。Kit 对话框已有焦点管理。 |
| Theme | `ThemeStyle`、`component::theme::Theme` | 在应用初始化后应用窗口外观。读 `Palette::current(cx)` 获取 Fluent 语义色，切换后重新渲染。自定义配色见[主题示例](../examples/themed.rs)。 |

## 在宿主中启用编辑与表格操作

- **Editor**　让输入、撤销与搜索共用同一个 `EditorState`。在该实体上设置 `set_search_regex(true, cx)` 和 `set_search_query` 后，可用 `next_search_match` 切换结果。签名帮助和符号重命名分别依赖 `SignatureHelpProvider`、`RenameProvider`。宿主提供文档位置、当前项目的语义分析和可应用的编辑结果。[语言服务回放](../tests/advanced/services.rs)实现了单行表达式的本地宿主，使用 `EditorState::lsp_mut()` 登记两个提供者，检查当前参数、取消、确认及单次撤销。提供者接收字节偏移，返回的单行编辑范围按 UTF-16 列计数。多处选择另用 `SelectNextOccurrence` 与 `SelectAllOccurrences` 验证独立单词。测试不连接外部语言服务器。
- **DataTable**　在 `TableState` 开启 `cell_selectable(true).multiple(true)` 后，用 Shift 与方向键扩选。委托的 `cell_text` 决定复制内容，`row_key` 应返回稳定且唯一的记录标识。见[文件列表示例](../examples/gallery/integrations.rs)。

## 日期与步骤

- **Calendar**　在 Gallery 打开[日历面板](../examples/gallery/integrations.rs)。宿主持有 `CalendarState`，用 `Calendar::new(&state)` 内嵌显示。需要带触发器的浮层时使用 [DatePicker](components/DatePicker.md)。
- **Stepper**　运行 `cargo run --locked --example export_review` 查看[导出流程](../examples/export_review.rs)。流程步骤用 `StepIndicator` 和 `StepperItem`，由宿主保存当前步骤。`component::Stepper` 是[数值增减控件](components/Stepper.md)。
