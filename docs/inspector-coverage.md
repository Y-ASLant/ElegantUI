# Gallery 参数覆盖清单

按 Rustdoc 核对 108 个公开类型，登记 1,154 个方法。面板可配置 493 个，其余 614 个由代码接入，47 个为运行时调用。

面板占比以该类型全部登记方法为分母，包含常用属性、选项编辑和专用状态预览。预览状态不会写入组件代码。构造参数、闭包、实体、插槽、组合子项和未提供编辑器的属性通过 Rust 接入。查询、绘制、提交等运行时操作由宿主调用。

| 组件 | 已登记 | 面板 | 面板占比 | 代码接入 | 运行时 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Accordion](components/Accordion.md) | 10 | 4 | 40% | 6 | 0 |
| [AccordionItem](components/AccordionItem.md) | 10 | 0 | 0% | 10 | 0 |
| [Alert](components/Alert.md) | 13 | 6 | 46% | 7 | 0 |
| [Attachment](components/Attachment.md) | 15 | 6 | 40% | 9 | 0 |
| [AutoComplete](components/AutoComplete.md) | 8 | 3 | 38% | 5 | 0 |
| [Avatar](components/Avatar.md) | 8 | 4 | 50% | 4 | 0 |
| [Badge](components/Badge.md) | 11 | 8 | 73% | 3 | 0 |
| [Breadcrumb](components/Breadcrumb.md) | 9 | 2 | 22% | 7 | 0 |
| [BreadcrumbItem](components/BreadcrumbItem.md) | 3 | 0 | 0% | 3 | 0 |
| [Bubble](components/Bubble.md) | 5 | 0 | 0% | 5 | 0 |
| [Button](components/Button.md) | 32 | 24 | 75% | 8 | 0 |
| [ButtonGroup](components/ButtonGroup.md) | 11 | 6 | 55% | 5 | 0 |
| [Carousel](components/Carousel.md) | 7 | 3 | 43% | 4 | 0 |
| [Cascader](components/Cascader.md) | 8 | 2 | 25% | 6 | 0 |
| [Chart](components/Chart.md) | 13 | 6 | 46% | 7 | 0 |
| [Checkbox](components/Checkbox.md) | 16 | 11 | 69% | 5 | 0 |
| [Clipboard](components/Clipboard.md) | 10 | 7 | 70% | 3 | 0 |
| [Collapsible](components/Collapsible.md) | 8 | 4 | 50% | 4 | 0 |
| [ColorPicker](components/ColorPicker.md) | 11 | 8 | 73% | 3 | 0 |
| [Combobox](components/Combobox.md) | 21 | 14 | 67% | 7 | 0 |
| [Command](components/Command.md) | 25 | 12 | 48% | 13 | 0 |
| [CommandItem](components/CommandItem.md) | 8 | 0 | 0% | 8 | 0 |
| [DataGrid](components/DataGrid.md) | 5 | 2 | 40% | 3 | 0 |
| [DataTable](components/DataTable.md) | 11 | 8 | 73% | 3 | 0 |
| [DatePicker](components/DatePicker.md) | 12 | 9 | 75% | 3 | 0 |
| [DateTimePicker](components/DateTimePicker.md) | 7 | 4 | 57% | 3 | 0 |
| [DescriptionList](components/DescriptionList.md) | 12 | 5 | 42% | 7 | 0 |
| [Dialog](components/Dialog.md) | 24 | 12 | 50% | 11 | 1 |
| [Diff](components/Diff.md) | 35 | 7 | 20% | 28 | 0 |
| [Dock](components/Dock.md) | 4 | 0 | 0% | 4 | 0 |
| [DropdownButton](components/DropdownButton.md) | 15 | 7 | 47% | 8 | 0 |
| [Editor](components/Editor.md) | 14 | 7 | 50% | 7 | 0 |
| [Empty](components/Empty.md) | 8 | 4 | 50% | 4 | 0 |
| [FileDropZone](components/FileDropZone.md) | 8 | 5 | 62% | 3 | 0 |
| [FontChooser](components/FontChooser.md) | 3 | 0 | 0% | 2 | 1 |
| [Form](components/Form.md) | 14 | 6 | 43% | 8 | 0 |
| [FormField](components/FormField.md) | 15 | 0 | 0% | 15 | 0 |
| [Grid](components/Grid.md) | 20 | 0 | 0% | 2 | 18 |
| [GridLayout](components/GridLayout.md) | 6 | 2 | 33% | 4 | 0 |
| [GroupBox](components/GroupBox.md) | 6 | 1 | 17% | 5 | 0 |
| [HoverCard](components/HoverCard.md) | 9 | 4 | 44% | 5 | 0 |
| [InputGroup](components/InputGroup.md) | 9 | 6 | 67% | 3 | 0 |
| [Keycaps](components/Keycaps.md) | 11 | 5 | 45% | 6 | 0 |
| [Label](components/Label.md) | 10 | 6 | 60% | 4 | 0 |
| [Link](components/Link.md) | 6 | 3 | 50% | 3 | 0 |
| [List](components/List.md) | 8 | 4 | 50% | 4 | 0 |
| [ListItem](components/ListItem.md) | 15 | 0 | 0% | 13 | 2 |
| [LiveRegion](components/LiveRegion.md) | 2 | 1 | 50% | 1 | 0 |
| [Marker](components/Marker.md) | 11 | 1 | 9% | 10 | 0 |
| [MaskedInput](components/MaskedInput.md) | 6 | 3 | 50% | 3 | 0 |
| [Menu](components/Menu.md) | 3 | 0 | 0% | 2 | 1 |
| [Message](components/Message.md) | 12 | 1 | 8% | 11 | 0 |
| [MessageScroller](components/MessageScroller.md) | 11 | 5 | 45% | 6 | 0 |
| [MetricTable](components/MetricTable.md) | 4 | 0 | 0% | 3 | 1 |
| [NativeMenu](components/NativeMenu.md) | 11 | 0 | 0% | 9 | 2 |
| [Notification](components/Notification.md) | 23 | 5 | 22% | 17 | 1 |
| [NumberInput](components/NumberInput.md) | 14 | 9 | 64% | 5 | 0 |
| [OtpInput](components/OtpInput.md) | 7 | 4 | 57% | 3 | 0 |
| [Pagination](components/Pagination.md) | 9 | 5 | 56% | 4 | 0 |
| [Plot](components/Plot.md) | 10 | 0 | 0% | 0 | 10 |
| [PlotGrid](components/PlotGrid.md) | 2 | 1 | 50% | 1 | 0 |
| [Popover](components/Popover.md) | 22 | 12 | 55% | 10 | 0 |
| [Progress](components/Progress.md) | 10 | 9 | 90% | 1 | 0 |
| [ProgressCircle](components/ProgressCircle.md) | 7 | 6 | 86% | 1 | 0 |
| [PropertyGrid](components/PropertyGrid.md) | 6 | 2 | 33% | 4 | 0 |
| [Questionnaire](components/Questionnaire.md) | 3 | 1 | 33% | 2 | 0 |
| [Radio](components/Radio.md) | 14 | 10 | 71% | 4 | 0 |
| [RadioGroup](components/RadioGroup.md) | 2 | 0 | 0% | 2 | 0 |
| [Rating](components/Rating.md) | 8 | 5 | 62% | 3 | 0 |
| [Resizable](components/Resizable.md) | 7 | 1 | 14% | 6 | 0 |
| [SearchField](components/SearchField.md) | 20 | 10 | 50% | 10 | 0 |
| [SearchableList](components/SearchableList.md) | 5 | 4 | 80% | 1 | 0 |
| [Segments](components/Segments.md) | 8 | 3 | 38% | 5 | 0 |
| [Select](components/Select.md) | 27 | 21 | 78% | 6 | 0 |
| [Separator](components/Separator.md) | 7 | 2 | 29% | 5 | 0 |
| [SettingCard](components/SettingCard.md) | 6 | 3 | 50% | 3 | 0 |
| [Settings](components/Settings.md) | 13 | 3 | 23% | 10 | 0 |
| [Sheet](components/Sheet.md) | 8 | 5 | 62% | 3 | 0 |
| [ShimmerText](components/ShimmerText.md) | 8 | 4 | 50% | 4 | 0 |
| [ShortcutRecorder](components/ShortcutRecorder.md) | 7 | 0 | 0% | 3 | 4 |
| [Sidebar](components/Sidebar.md) | 14 | 4 | 29% | 10 | 0 |
| [Skeleton](components/Skeleton.md) | 7 | 4 | 57% | 3 | 0 |
| [Slider](components/Slider.md) | 13 | 10 | 77% | 3 | 0 |
| [SpeechButton](components/SpeechButton.md) | 4 | 3 | 75% | 1 | 0 |
| [Spinner](components/Spinner.md) | 6 | 3 | 50% | 3 | 0 |
| [StatusBar](components/StatusBar.md) | 3 | 0 | 0% | 3 | 0 |
| [StatusPill](components/StatusPill.md) | 4 | 2 | 50% | 2 | 0 |
| [Stepper](components/Stepper.md) | 8 | 0 | 0% | 5 | 3 |
| [Switch](components/Switch.md) | 17 | 13 | 76% | 4 | 0 |
| [TabBar](components/TabBar.md) | 21 | 9 | 43% | 12 | 0 |
| [Tag](components/Tag.md) | 18 | 7 | 39% | 11 | 0 |
| [TextField](components/TextField.md) | 32 | 15 | 47% | 17 | 0 |
| [TextView](components/TextView.md) | 28 | 4 | 14% | 23 | 1 |
| [Textarea](components/Textarea.md) | 21 | 11 | 52% | 10 | 0 |
| [TimeField](components/TimeField.md) | 5 | 3 | 60% | 2 | 0 |
| [TimePlot](components/TimePlot.md) | 7 | 4 | 57% | 3 | 0 |
| [Timeline](components/Timeline.md) | 7 | 2 | 29% | 5 | 0 |
| [Toast](components/Toast.md) | 6 | 3 | 50% | 2 | 1 |
| [Toggle](components/Toggle.md) | 10 | 6 | 60% | 4 | 0 |
| [ToggleGroup](components/ToggleGroup.md) | 11 | 5 | 45% | 6 | 0 |
| [Toolbar](components/Toolbar.md) | 7 | 2 | 29% | 5 | 0 |
| [Tooltip](components/Tooltip.md) | 5 | 0 | 0% | 4 | 1 |
| [Tour](components/Tour.md) | 7 | 2 | 29% | 5 | 0 |
| [TransferList](components/TransferList.md) | 8 | 3 | 38% | 5 | 0 |
| [Tree](components/Tree.md) | 6 | 2 | 33% | 4 | 0 |
| [TreeSelect](components/TreeSelect.md) | 8 | 3 | 38% | 5 | 0 |
| [VirtualList](components/VirtualList.md) | 2 | 0 | 0% | 2 | 0 |
| [WindowFrame](components/WindowFrame.md) | 7 | 0 | 0% | 7 | 0 |

## 核对方式

接口签名和组件参考页均取自 Rustdoc，扩展入口包含 Sizable、Disableable 和 OnChange。以方法名为单位统计，支持同一方法的全部参数组合需另做行为验证。逐项状态见 [methods.tsv](../examples/gallery/inspector/methods.tsv)。

修改公开构建方法后，先运行 `mise docs`，再执行 `python -B -X utf8 tools/inspector.py`。CI 同时校验 Rustdoc、目录、预览构建调用与独立示例。
