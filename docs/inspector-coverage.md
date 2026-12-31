# Gallery 参数覆盖清单

按 Rustdoc 核对 108 个公开类型，登记 1,417 个方法。面板可配置 621 个，207 个是同一尺寸编辑器的快捷写法，533 个由代码接入，56 个为运行时调用。

面板占比以该类型全部登记方法为分母，包含常用属性、选项编辑和专用状态预览。预览状态不会写入组件代码。可视化配置包含组合子项和文本插槽。复杂渲染、状态实体、泛型和回调通过 Rust 接入。查询、绘制、提交等运行时操作由宿主调用。

按签名共登记 1,337 个具名参数（不含接收者），构造与回调单独归类。533 个代码接口提供可复制的 Rust 函数，均在独立项目编译。

| 组件 | 已登记 | 面板 | 面板占比 | 尺寸简写 | 代码接入 | 运行时 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Accordion](components/Accordion.md) | 13 | 4 | 31% | 3 | 6 | 0 |
| [AccordionItem](components/AccordionItem.md) | 10 | 6 | 60% | 0 | 4 | 0 |
| [Alert](components/Alert.md) | 16 | 6 | 38% | 3 | 7 | 0 |
| [Attachment](components/Attachment.md) | 18 | 7 | 39% | 3 | 8 | 0 |
| [AutoComplete](components/AutoComplete.md) | 12 | 5 | 42% | 3 | 4 | 0 |
| [Avatar](components/Avatar.md) | 11 | 4 | 36% | 3 | 4 | 0 |
| [Badge](components/Badge.md) | 14 | 9 | 64% | 3 | 2 | 0 |
| [Breadcrumb](components/Breadcrumb.md) | 13 | 2 | 15% | 3 | 8 | 0 |
| [BreadcrumbItem](components/BreadcrumbItem.md) | 3 | 1 | 33% | 0 | 2 | 0 |
| [Bubble](components/Bubble.md) | 5 | 2 | 40% | 0 | 3 | 0 |
| [Button](components/Button.md) | 41 | 27 | 66% | 3 | 9 | 2 |
| [ButtonGroup](components/ButtonGroup.md) | 14 | 6 | 43% | 3 | 5 | 0 |
| [Carousel](components/Carousel.md) | 8 | 3 | 38% | 0 | 5 | 0 |
| [Cascader](components/Cascader.md) | 11 | 2 | 18% | 3 | 6 | 0 |
| [Chart](components/Chart.md) | 13 | 7 | 54% | 0 | 6 | 0 |
| [Checkbox](components/Checkbox.md) | 21 | 12 | 57% | 3 | 6 | 0 |
| [Clipboard](components/Clipboard.md) | 13 | 7 | 54% | 3 | 3 | 0 |
| [Collapsible](components/Collapsible.md) | 13 | 5 | 38% | 3 | 5 | 0 |
| [ColorPicker](components/ColorPicker.md) | 14 | 9 | 64% | 3 | 2 | 0 |
| [Combobox](components/Combobox.md) | 24 | 16 | 67% | 3 | 5 | 0 |
| [Command](components/Command.md) | 29 | 16 | 55% | 3 | 10 | 0 |
| [CommandItem](components/CommandItem.md) | 8 | 6 | 75% | 0 | 2 | 0 |
| [DataGrid](components/DataGrid.md) | 8 | 2 | 25% | 3 | 3 | 0 |
| [DataTable](components/DataTable.md) | 14 | 10 | 71% | 3 | 1 | 0 |
| [DatePicker](components/DatePicker.md) | 15 | 9 | 60% | 3 | 3 | 0 |
| [DateTimePicker](components/DateTimePicker.md) | 10 | 4 | 40% | 3 | 3 | 0 |
| [DescriptionList](components/DescriptionList.md) | 15 | 6 | 40% | 3 | 6 | 0 |
| [Dialog](components/Dialog.md) | 25 | 14 | 56% | 0 | 9 | 2 |
| [Diff](components/Diff.md) | 35 | 22 | 63% | 0 | 13 | 0 |
| [Dock](components/Dock.md) | 4 | 0 | 0% | 0 | 4 | 0 |
| [DropdownButton](components/DropdownButton.md) | 19 | 7 | 37% | 3 | 9 | 0 |
| [Editor](components/Editor.md) | 18 | 7 | 39% | 3 | 8 | 0 |
| [Empty](components/Empty.md) | 11 | 5 | 45% | 3 | 3 | 0 |
| [FileDropZone](components/FileDropZone.md) | 11 | 5 | 45% | 3 | 3 | 0 |
| [FontChooser](components/FontChooser.md) | 3 | 0 | 0% | 0 | 2 | 1 |
| [Form](components/Form.md) | 17 | 8 | 47% | 3 | 6 | 0 |
| [FormField](components/FormField.md) | 15 | 14 | 93% | 0 | 1 | 0 |
| [Grid](components/Grid.md) | 22 | 1 | 5% | 0 | 1 | 20 |
| [GridLayout](components/GridLayout.md) | 7 | 2 | 29% | 0 | 5 | 0 |
| [GroupBox](components/GroupBox.md) | 6 | 2 | 33% | 0 | 4 | 0 |
| [HoverCard](components/HoverCard.md) | 9 | 4 | 44% | 0 | 5 | 0 |
| [InputGroup](components/InputGroup.md) | 12 | 6 | 50% | 3 | 3 | 0 |
| [Keycaps](components/Keycaps.md) | 14 | 5 | 36% | 3 | 6 | 0 |
| [Label](components/Label.md) | 13 | 6 | 46% | 3 | 4 | 0 |
| [Link](components/Link.md) | 9 | 3 | 33% | 3 | 3 | 0 |
| [List](components/List.md) | 12 | 4 | 33% | 3 | 5 | 0 |
| [ListItem](components/ListItem.md) | 20 | 8 | 40% | 0 | 8 | 4 |
| [LiveRegion](components/LiveRegion.md) | 2 | 1 | 50% | 0 | 1 | 0 |
| [Marker](components/Marker.md) | 11 | 3 | 27% | 0 | 8 | 0 |
| [MaskedInput](components/MaskedInput.md) | 10 | 3 | 30% | 3 | 4 | 0 |
| [Menu](components/Menu.md) | 4 | 0 | 0% | 0 | 3 | 1 |
| [Message](components/Message.md) | 12 | 6 | 50% | 0 | 6 | 0 |
| [MessageScroller](components/MessageScroller.md) | 11 | 5 | 45% | 0 | 6 | 0 |
| [MetricTable](components/MetricTable.md) | 4 | 0 | 0% | 0 | 3 | 1 |
| [NativeMenu](components/NativeMenu.md) | 11 | 0 | 0% | 0 | 9 | 2 |
| [Notification](components/Notification.md) | 23 | 7 | 30% | 0 | 15 | 1 |
| [NumberInput](components/NumberInput.md) | 18 | 11 | 61% | 3 | 4 | 0 |
| [OtpInput](components/OtpInput.md) | 11 | 4 | 36% | 3 | 4 | 0 |
| [Pagination](components/Pagination.md) | 13 | 5 | 38% | 3 | 5 | 0 |
| [Plot](components/Plot.md) | 10 | 0 | 0% | 0 | 0 | 10 |
| [PlotGrid](components/PlotGrid.md) | 2 | 1 | 50% | 0 | 1 | 0 |
| [Popover](components/Popover.md) | 26 | 13 | 50% | 3 | 10 | 0 |
| [Progress](components/Progress.md) | 13 | 9 | 69% | 3 | 1 | 0 |
| [ProgressCircle](components/ProgressCircle.md) | 10 | 6 | 60% | 3 | 1 | 0 |
| [PropertyGrid](components/PropertyGrid.md) | 10 | 2 | 20% | 3 | 5 | 0 |
| [Questionnaire](components/Questionnaire.md) | 6 | 1 | 17% | 3 | 2 | 0 |
| [Radio](components/Radio.md) | 19 | 10 | 53% | 3 | 6 | 0 |
| [RadioGroup](components/RadioGroup.md) | 2 | 1 | 50% | 0 | 1 | 0 |
| [Rating](components/Rating.md) | 13 | 5 | 38% | 3 | 5 | 0 |
| [Resizable](components/Resizable.md) | 7 | 1 | 14% | 0 | 6 | 0 |
| [SearchField](components/SearchField.md) | 24 | 10 | 42% | 3 | 11 | 0 |
| [SearchableList](components/SearchableList.md) | 8 | 4 | 50% | 3 | 1 | 0 |
| [Segments](components/Segments.md) | 13 | 3 | 23% | 3 | 7 | 0 |
| [Select](components/Select.md) | 32 | 22 | 69% | 3 | 7 | 0 |
| [Separator](components/Separator.md) | 7 | 3 | 43% | 0 | 4 | 0 |
| [SettingCard](components/SettingCard.md) | 6 | 4 | 67% | 0 | 2 | 0 |
| [Settings](components/Settings.md) | 16 | 3 | 19% | 3 | 10 | 0 |
| [Sheet](components/Sheet.md) | 8 | 6 | 75% | 0 | 2 | 0 |
| [ShimmerText](components/ShimmerText.md) | 8 | 4 | 50% | 0 | 4 | 0 |
| [ShortcutRecorder](components/ShortcutRecorder.md) | 11 | 2 | 18% | 3 | 1 | 5 |
| [Sidebar](components/Sidebar.md) | 18 | 7 | 39% | 3 | 8 | 0 |
| [Skeleton](components/Skeleton.md) | 10 | 5 | 50% | 3 | 2 | 0 |
| [Slider](components/Slider.md) | 17 | 10 | 59% | 3 | 4 | 0 |
| [SpeechButton](components/SpeechButton.md) | 7 | 3 | 43% | 3 | 1 | 0 |
| [Spinner](components/Spinner.md) | 9 | 3 | 33% | 3 | 3 | 0 |
| [StatusBar](components/StatusBar.md) | 3 | 2 | 67% | 0 | 1 | 0 |
| [StatusPill](components/StatusPill.md) | 7 | 2 | 29% | 3 | 2 | 0 |
| [Stepper](components/Stepper.md) | 12 | 4 | 33% | 3 | 1 | 4 |
| [Switch](components/Switch.md) | 22 | 13 | 59% | 3 | 6 | 0 |
| [TabBar](components/TabBar.md) | 25 | 13 | 52% | 3 | 9 | 0 |
| [Tag](components/Tag.md) | 21 | 8 | 38% | 3 | 10 | 0 |
| [TextField](components/TextField.md) | 36 | 20 | 56% | 3 | 13 | 0 |
| [TextView](components/TextView.md) | 28 | 8 | 29% | 0 | 19 | 1 |
| [Textarea](components/Textarea.md) | 25 | 11 | 44% | 3 | 11 | 0 |
| [TimeField](components/TimeField.md) | 9 | 3 | 33% | 3 | 3 | 0 |
| [TimePlot](components/TimePlot.md) | 7 | 4 | 57% | 0 | 3 | 0 |
| [Timeline](components/Timeline.md) | 10 | 2 | 20% | 3 | 5 | 0 |
| [Toast](components/Toast.md) | 6 | 3 | 50% | 0 | 2 | 1 |
| [Toggle](components/Toggle.md) | 15 | 6 | 40% | 3 | 6 | 0 |
| [ToggleGroup](components/ToggleGroup.md) | 14 | 6 | 43% | 3 | 5 | 0 |
| [Toolbar](components/Toolbar.md) | 10 | 3 | 30% | 3 | 4 | 0 |
| [Tooltip](components/Tooltip.md) | 5 | 0 | 0% | 0 | 4 | 1 |
| [Tour](components/Tour.md) | 11 | 2 | 18% | 3 | 6 | 0 |
| [TransferList](components/TransferList.md) | 11 | 3 | 27% | 3 | 5 | 0 |
| [Tree](components/Tree.md) | 10 | 2 | 20% | 3 | 5 | 0 |
| [TreeSelect](components/TreeSelect.md) | 11 | 3 | 27% | 3 | 5 | 0 |
| [VirtualList](components/VirtualList.md) | 2 | 0 | 0% | 0 | 2 | 0 |
| [WindowFrame](components/WindowFrame.md) | 7 | 4 | 57% | 0 | 3 | 0 |

## 通过宿主接入的参数

构造参数由应用决定 ID、实体和数据来源。自定义插槽、泛型和外部状态需要 Rust 类型。事件通过回调连接业务，面板不会执行输入的 Rust。运行时方法用于查询、绘制或提交。下表列出没有直接参数编辑器的入口，方法签名、参数名和所属特征见文末清单。

| 组件 | 构造 | 组合与宿主状态 | 回调 | 运行时 |
| --- | --- | --- | --- | --- |
| [Accordion](components/Accordion.md) | `new` | `items`、`item`、`expanded` | `on_toggle_click`、`on_change` | — |
| [AccordionItem](components/AccordionItem.md) | `new` | `title_style`、`content_style`、`hover` | — | — |
| [Alert](components/Alert.md) | `info`、`warning`、`error`、`success`、`new` | `with_variant` | `on_close` | — |
| [Attachment](components/Attachment.md) | `new` | `actions`、`id`、`content`、`media` | `on_click`、`on_retry`、`on_remove` | — |
| [AutoComplete](components/AutoComplete.md) | `new` | `write_to` | `on_change`、`on_confirm` | — |
| [Avatar](components/Avatar.md) | `new` | `placeholder`、`src` | `on_click` | — |
| [Badge](components/Badge.md) | `new` | `child` | — | — |
| [Breadcrumb](components/Breadcrumb.md) | `new` | `id`、`child`、`children`、`item`、`items`、`write_to` | `on_change` | — |
| [BreadcrumbItem](components/BreadcrumbItem.md) | `new` | — | `on_click` | — |
| [Bubble](components/Bubble.md) | `new` | `content`、`reactions` | — | — |
| [Button](components/Button.md) | `new` | `track_focus`、`tooltip_with_action`、`selected`、`secondary_selected`、`selected_neighbors`、`open` | `on_hover`、`on_click` | `is_selected`、`is_open` |
| [ButtonGroup](components/ButtonGroup.md) | `new` | `child`、`children` | `on_click`、`on_change` | — |
| [Carousel](components/Carousel.md) | `new` | `child`、`children`、`write_to` | `on_change` | — |
| [Cascader](components/Cascader.md) | `new` | `item`、`items`、`selected` | `on_request`、`on_change` | — |
| [Chart](components/Chart.md) | `new`、`scatter`、`radial_bars`、`candlesticks`、`sankey` | `data` | — | — |
| [Checkbox](components/Checkbox.md) | `new` | `track_focus`、`bind`、`write_to` | `on_click`、`on_change` | — |
| [Clipboard](components/Clipboard.md) | `new` | `value_fn` | `on_copied` | — |
| [Collapsible](components/Collapsible.md) | `new` | `motion_id`、`bind`、`write_to` | `on_change` | — |
| [ColorPicker](components/ColorPicker.md) | `new` | — | `on_change` | — |
| [Combobox](components/Combobox.md) | `state`、`new` | `render_trigger` | `on_open_change`、`on_change` | — |
| [Command](components/Command.md) | `new` | `item`、`items`、`group`、`write_to` | `on_query`、`on_cancel`、`on_select`、`on_change`、`on_confirm` | — |
| [CommandItem](components/CommandItem.md) | `new` | `action` | — | — |
| [DataGrid](components/DataGrid.md) | `new` | `numeric_columns` | `on_change` | — |
| [DataTable](components/DataTable.md) | `new` | — | — | — |
| [DatePicker](components/DatePicker.md) | `new` | `presets` | `on_change` | — |
| [DateTimePicker](components/DateTimePicker.md) | `state`、`new` | — | `on_change` | — |
| [DescriptionList](components/DescriptionList.md) | `new` | `vertical`、`horizontal`、`item`、`child`、`children` | — | — |
| [Dialog](components/Dialog.md) | `new` | `configure_dialog`、`button_props`、`content`、`trigger` | `on_enter`、`on_ok`、`on_cancel`、`on_close` | `is_open`、`show` |
| [Diff](components/Diff.md) | `new` | `annotations`、`decorations`、`span_highlights`、`gutter_markers`、`text_cursor`、`notice` | `on_add_annotation`、`on_line_hover`、`on_text_hover`、`on_text_click`、`on_line_click`、`on_change` | — |
| [Dock](components/Dock.md) | `state`、`new` | `tabs` | `on_change` | — |
| [DropdownButton](components/DropdownButton.md) | `new` | `button`、`dropdown_menu`、`dropdown_menu_with_anchor`、`item`、`items`、`write_to` | `on_click`、`on_change` | — |
| [Editor](components/Editor.md) | `new` | `configure_input`、`role`、`context_menu`、`write_to` | `on_paste`、`on_event`、`on_change` | — |
| [Empty](components/Empty.md) | `new` | `header`、`content` | — | — |
| [FileDropZone](components/FileDropZone.md) | `new` | — | `on_click`、`on_change` | — |
| [FontChooser](components/FontChooser.md) | `new`、`for_role` | — | — | `selected` |
| [Form](components/Form.md) | `vertical`、`new` | `children`、`child`、`field` | `on_submit` | — |
| [FormField](components/FormField.md) | `new` | — | — | — |
| [Grid](components/Grid.md) | `new` | — | — | `set_children`、`replace_rows`、`set_filter`、`set_visible`、`move_column`、`reset_columns`、`visible_columns`、`column_width`、`selected`、`set_selected_key`、`visible_rows`、`expand`、`sort_by`、`sort_by_background`、`set_filter_background`、`patch_rows`、`is_updating`、`is_sorting`、`export_tsv`、`focus_handle` |
| [GridLayout](components/GridLayout.md) | `new` | `item`、`items`、`write_to` | `on_change` | — |
| [GroupBox](components/GroupBox.md) | `new` | `id`、`title_style`、`content_style` | — | — |
| [HoverCard](components/HoverCard.md) | `new` | `trigger`、`trigger_style`、`content` | `on_open_change` | — |
| [InputGroup](components/InputGroup.md) | `new` | `input`、`addon` | — | — |
| [Keycaps](components/Keycaps.md) | `label`、`new` | `format`、`binding_for_action`、`binding_for_action_in`、`global_binding_for_action` | — | — |
| [Label](components/Label.md) | `new` | `id`、`highlights`、`for_control` | — | — |
| [Link](components/Link.md) | `new` | `href` | `on_click` | — |
| [List](components/List.md) | `state`、`new` | `write_to` | `on_change`、`on_confirm` | — |
| [ListItem](components/ListItem.md) | `new` | `check_icon`、`secondary_selected`、`selected_neighbors`、`open` | `on_click`、`on_mouse_down`、`on_mouse_enter` | `key`、`label`、`is_selected`、`is_open` |
| [LiveRegion](components/LiveRegion.md) | `new` | — | — | — |
| [Marker](components/Marker.md) | `new` | `id`、`role`、`with_loading_style`、`with_shimmer_style`、`separator_style`、`icon`、`content` | — | — |
| [MaskedInput](components/MaskedInput.md) | `state`、`new` | `write_to` | `on_change` | — |
| [Menu](components/Menu.md) | `new` | `write_to` | `on_change` | `show_at` |
| [Message](components/Message.md) | `new` | `role`、`with_stack_style`、`id`、`header`、`avatar_slot` | — | — |
| [MessageScroller](components/MessageScroller.md) | `new` | `with_content_style`、`with_list_style`、`with_row_style`、`with_jump_button_style`、`with_jump_button_renderer` | — | — |
| [MetricTable](components/MetricTable.md) | `new` | `selection`、`sorting` | — | `height_for_rows` |
| [NativeMenu](components/NativeMenu.md) | `new` | `menu`、`menu_with_disabled`、`menu_with_check`、`menu_with_icon`、`menu_with_icon_disabled`、`menu_with_icon_and_disabled`、`separator`、`submenu` | — | `is_empty`、`show` |
| [Notification](components/Notification.md) | `new` | `info`、`success`、`warning`、`error`、`id`、`id1`、`icon`、`delivery`、`system`、`in_app_and_system`、`action`、`content` | `on_click`、`on_close` | `dismiss` |
| [NumberInput](components/NumberInput.md) | `state`、`new` | `write_to` | `on_change` | — |
| [OtpInput](components/OtpInput.md) | `new` | `write_to` | `on_change`、`on_complete` | — |
| [Pagination](components/Pagination.md) | `new` | `current_page`、`write_to` | `on_click`、`on_change` | — |
| [Plot](components/Plot.md) | — | — | — | `paint`、`prepaint`、`id`、`accessibility_label`、`interactive`、`appear`、`appear_generation`、`tooltip_state`、`hover`、`tooltip` |
| [PlotGrid](components/PlotGrid.md) | `new` | — | — | — |
| [Popover](components/Popover.md) | `new` | `trigger`、`trigger_style`、`boundary`、`track_focus`、`content`、`child`、`write_to` | `on_open_change`、`on_change` | — |
| [Progress](components/Progress.md) | `new` | — | — | — |
| [ProgressCircle](components/ProgressCircle.md) | `new` | — | — | — |
| [PropertyGrid](components/PropertyGrid.md) | `new` | `group`、`group_with_id`、`write_to` | `on_change` | — |
| [Questionnaire](components/Questionnaire.md) | `new` | — | `on_submit` | — |
| [Radio](components/Radio.md) | `new` | `track_focus`、`bind`、`write_to` | `on_click`、`on_change` | — |
| [RadioGroup](components/RadioGroup.md) | `new` | — | — | — |
| [Rating](components/Rating.md) | `new` | `bind`、`write_to` | `on_click`、`on_change` | — |
| [Resizable](components/Resizable.md) | `new` | `with_state`、`child`、`panel` | `on_resize`、`on_change` | — |
| [SearchField](components/SearchField.md) | `new` | `token`、`configure_input`、`role`、`context_menu`、`write_to` | `on_token_click`、`on_token_hover`、`on_paste`、`on_event`、`on_change` | — |
| [SearchableList](components/SearchableList.md) | `new` | — | — | — |
| [Segments](components/Segments.md) | `new` | `items`、`item`、`selected`、`bind`、`write_to` | `on_change` | — |
| [Select](components/Select.md) | `new` | `id`、`bind`、`write_to` | `on_clear`、`on_open_change`、`on_change` | — |
| [Separator](components/Separator.md) | — | `vertical`、`horizontal`、`vertical_dashed`、`horizontal_dashed` | — | — |
| [SettingCard](components/SettingCard.md) | `new` | `control` | — | — |
| [Settings](components/Settings.md) | `new` | `sidebar_size_range`、`page`、`pages`、`section`、`with_group_variant`、`sidebar_style`、`default_selected_index`、`header_style`、`state` | — | — |
| [Sheet](components/Sheet.md) | `new` | — | `on_close` | — |
| [ShimmerText](components/ShimmerText.md) | `new` | `id`、`with_shimmer_style`、`spread` | — | — |
| [ShortcutRecorder](components/ShortcutRecorder.md) | `new` | — | — | `value`、`set_disabled`、`set_value`、`active`、`focus_handle` |
| [Sidebar](components/Sidebar.md) | `new` | `child`、`children`、`items`、`item`、`selected`、`write_to` | `on_change` | — |
| [Skeleton](components/Skeleton.md) | `new` | `child` | — | — |
| [Slider](components/Slider.md) | `new` | `write_to` | `on_change`、`on_release` | — |
| [SpeechButton](components/SpeechButton.md) | `new` | — | — | — |
| [Spinner](components/Spinner.md) | `new` | `icon`、`ease` | — | — |
| [StatusBar](components/StatusBar.md) | `new` | — | — | — |
| [StatusPill](components/StatusPill.md) | `new` | `button` | — | — |
| [Stepper](components/Stepper.md) | `new` | — | — | `set_disabled`、`value`、`set_value`、`focus_handle` |
| [Switch](components/Switch.md) | `new` | `track_focus`、`bind`、`write_to` | `on_click`、`on_change` | — |
| [TabBar](components/TabBar.md) | `new` | `track_scroll`、`children`、`child`、`context_menu`、`write_to` | `on_click`、`on_reorder`、`on_change` | — |
| [Tag](components/Tag.md) | `primary`、`secondary`、`success`、`warning`、`info`、`danger`、`custom`、`new` | `with_variant` | `on_remove` | — |
| [TextField](components/TextField.md) | `new` | `token`、`configure_input`、`role`、`context_menu`、`id`、`list`、`write_to` | `on_token_click`、`on_token_hover`、`on_paste`、`on_event`、`on_change` | — |
| [TextView](components/TextView.md) | `new`、`markdown`、`html` | `image_source`、`style`、`list_style`、`blockquote_style`、`link`、`link_tooltip`、`markdown_extensions`、`markdown_block_parser`、`motion`、`plugin`、`inline_code_style`、`markdown_block_renderer` | `on_link_hover`、`on_reveal`、`on_link_click`、`on_task_toggle` | `measure` |
| [Textarea](components/Textarea.md) | `new` | `token`、`configure_input`、`role`、`context_menu`、`write_to` | `on_token_click`、`on_token_hover`、`on_paste`、`on_event`、`on_change` | — |
| [TimeField](components/TimeField.md) | `new` | `write_to` | `on_change` | — |
| [TimePlot](components/TimePlot.md) | `new` | `line`、`gap` | — | — |
| [Timeline](components/Timeline.md) | `new` | `item`、`items`、`expanded` | `on_change` | — |
| [Toast](components/Toast.md) | `new` | `action` | — | `show` |
| [Toggle](components/Toggle.md) | `new` | `checked`、`bind`、`write_to` | `on_click`、`on_change` | — |
| [ToggleGroup](components/ToggleGroup.md) | `new` | `child`、`children` | `on_click`、`on_change` | — |
| [Toolbar](components/Toolbar.md) | `new` | `child`、`children`、`contents` | — | — |
| [Tooltip](components/Tooltip.md) | `new` | `element`、`action`、`key_binding` | — | `build` |
| [Tour](components/Tour.md) | `new` | `item`、`items`、`current`、`write_to` | `on_change` | — |
| [TransferList](components/TransferList.md) | `new` | `item`、`items`、`selected` | `on_change` | — |
| [Tree](components/Tree.md) | `new` | `context_menu`、`write_to` | `on_change`、`on_toggle` | — |
| [TreeSelect](components/TreeSelect.md) | `new` | `item`、`items`、`selected` | `on_change` | — |
| [VirtualList](components/VirtualList.md) | `new` | `track_scroll` | — | — |
| [WindowFrame](components/WindowFrame.md) | `new` | `chrome`、`sidebar` | — | — |

## 核对方式

接口签名和组件参考页均取自 Rustdoc，扩展入口包含 Sizable、Disableable、Selectable、Focusable、OnChange、BindValue 和 WriteValue。以方法名为单位统计，支持同一方法的全部参数组合需另做行为验证。逐项状态见 [methods.tsv](../gallery/src/inspector/methods.tsv)。

修改公开构建方法后，先运行 `mise docs`，再执行 `python -B -X utf8 tools/inspector.py`。CI 同时校验 Rustdoc、目录、预览构建调用与独立示例。
