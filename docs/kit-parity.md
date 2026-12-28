# GPUI Kit 组件接口对照

从 Windows 默认构建的 gpui-component 1.1.0 与 ElegantUI 0.1.0 Rustdoc 生成。共核对 75 个公开模块的来源路径。

表中的原生类型保留 Kit 的属性、委托、键盘和事件实现。子模块、外部类型与扩展 trait 通过对应模块访问。方法表统计组件包内类型的公开固有方法及 trait 声明，单列 on_ 回调。不同签名、别名和等价行为需要单独验证，名称差集只用于导航。

交互契约及测试说明见 [GPUI_KIT.md](../GPUI_KIT.md)。使用 `python -B tools/kit_parity.py` 更新，追加 `--check` 只做校验。

| 模块 | 直接公开的名称 |
| --- | --- |
| [`accordion`](#accordion) | `Accordion` `AccordionItem` |
| [`alert`](#alert) | `Alert` `AlertVariant` |
| [`animation`](#animation) | 上游外部模块 |
| [`attachment`](#attachment) | `Attachment` `AttachmentActions` `AttachmentContent` `AttachmentDescription` `AttachmentGroup` `AttachmentMedia` `AttachmentStatus` `AttachmentTitle` |
| [`avatar`](#avatar) | `Avatar` `AvatarGroup` |
| [`badge`](#badge) | `Badge` |
| [`breadcrumb`](#breadcrumb) | `Breadcrumb` `BreadcrumbItem` |
| [`bubble`](#bubble) | `Bubble` `BubbleContent` `BubbleGroup` `BubbleReactionSide` `BubbleReactions` `BubbleVariant` |
| [`button`](#button) | `Button` `ButtonCustomVariant` `ButtonGroup` `ButtonRounded` `ButtonVariant` `ButtonVariants` `DropdownButton` `Toggle` `ToggleGroup` `ToggleVariant` `ToggleVariants` |
| [`calendar`](#calendar) | `Calendar` `CalendarEvent` `CalendarState` `Date` `Matcher` |
| [`carousel`](#carousel) | `Carousel` `CarouselContent` `CarouselEvent` `CarouselItem` `CarouselNext` `CarouselPagination` `CarouselPaginationItem` `CarouselPrevious` `CarouselState` |
| [`chart`](#chart) | `AreaChart` `BarChart` `CandlestickChart` `LineChart` `PieChart` `RadarChart` `RadarLabel` `SankeyChart` `SankeyLabel` |
| [`checkbox`](#checkbox) | `Checkbox` |
| [`clipboard`](#clipboard) | `Clipboard` |
| [`collapsible`](#collapsible) | `Collapsible` |
| [`color_picker`](#color_picker) | `ColorPicker` `ColorPickerEvent` `ColorPickerState` `ColorSelect` |
| [`combobox`](#combobox) | `Caret` `Combobox` `ComboboxChange` `ComboboxEvent` `ComboboxState` `ComboboxTriggerContext` |
| [`command`](#command) | `Command` `CommandEntry` `CommandGroup` `CommandItem` `CommandState` |
| [`date_picker`](#date_picker) | `DatePicker` `DatePickerEvent` `DatePickerState` `DateRangePreset` `DateRangePresetValue` `DateTime` |
| [`description_list`](#description_list) | `DescriptionItem` `DescriptionList` `DescriptionText` |
| [`dialog`](#dialog) | `ANIMATION_DURATION` `AlertDialog` `Cancel` `Confirm` `Dialog` `DialogAction` `DialogButtonProps` `DialogClose` `DialogContent` `DialogDescription` `DialogEntrance` `DialogFooter` `DialogFooterButton` `DialogHeader` `DialogId` `DialogTitle` |
| [`diff`](#diff) | `Diff` `DiffAnnotation` `DiffChangeIndicator` `DiffConflict` `DiffConflictResolution` `DiffDecoration` `DiffEvent` `DiffFile` `DiffFileStatus` `DiffGutterMarker` `DiffHoverHighlight` `DiffHunkSeparator` `DiffInlineUnit` `DiffLinePosition` `DiffLineRange` `DiffMode` `DiffParseError` `DiffParseOptions` `DiffSide` `DiffSpanHighlight` `DiffState` `DiffTextPosition` |
| [`dock`](#dock) | `AnyDrag` `BasePanel` `BasePanelView` `CLOSED_BOTTOM_STRIP` `ClosePanel` `DockArea` `DockAreaRenderer` `DockAreaState` `DockContext` `DockEvent` `DockLayout` `DockPlacement` `DockSizing` `DockSkin` `DockState` `DockToggleEvent` `DragPanel` `DragPanelPreview` `DropIndicator` `DropPlaceholderBounds` `DropTarget` `EditResult` `InsertTarget` `NodeId` `PaneNode` `PaneRef` `PaneTree` `Panel` `PanelBuildContext` `PanelBuilder` `PanelControl` `PanelEvent` `PanelHandle` `PanelId` `PanelInfo` `PanelRegistry` `PanelSource` `PanelState` `PanelStyle` `PanelView` `RootKind` `TabGroup` `TabGroupConstraints` `TabGroupContext` `TabGroupEvent` `TabGroupRenderer` `TitleStyle` `ToggleZoom` `panel_handle` `register_panel` |
| [`empty`](#empty) | `Empty` `EmptyContent` `EmptyDescription` `EmptyHeader` `EmptyMedia` `EmptyMediaVariant` `EmptyTitle` |
| [`form`](#form) | `Field` `FieldBuilder` `Form` `field` `h_form` `v_form` |
| [`global_state`](#global_state) | `GlobalState` |
| [`grid_layout`](#grid_layout) | `grid_layout` |
| [`group_box`](#group_box) | `GroupBox` `GroupBoxVariant` `GroupBoxVariants` |
| [`highlighter`](#highlighter) | `Diagnostic` `DiagnosticEntry` `DiagnosticRelatedInformation` `DiagnosticSet` `DiagnosticSeverity` `DiagnosticSummary` `DiagnosticTag` `FontStyle` `FontWeightContent` `GrammarConfig` `HighlightTheme` `HighlightThemeStyle` `Language` `LanguageConfig` `LanguageRegistry` `RelatedInformation` `StatusColors` `SyntaxColors` `SyntaxHighlighter` `ThemeStyle` |
| [`history`](#history) | `History` `UndoHistory` |
| [`hover_card`](#hover_card) | `HoverCard` `HoverCardState` |
| [`input`](#input) | `ActivateToken` `AnyInputState` `AutoClosingPair` `Backspace` `BracketPair` `BufferPoint` `CodeActionItem` `CodeActionProvider` `CompletionHighlighter` `CompletionMenuOptions` `CompletionProvider` `Copy` `CorrectSpelling` `CursorBlink` `Cut` `DefinitionProvider` `Delete` `DeleteToBeginningOfLine` `DeleteToEndOfLine` `DeleteToNextWordEnd` `DeleteToPreviousWordStart` `DisplayMap` `DisplayPoint` `DocumentColorProvider` `DocumentRangeSemanticTokensProvider` `Editor` `EditorMode` `EditorState` `Enter` `Escape` `FoldRange` `GoToDefinition` `GutterColumn` `GutterDecoration` `GutterDecorationCollection` `GutterStyle` `HighlightStyleResolver` `HoverPopoverState` `HoverProvider` `Indent` `IndentInline` `IndentationRules` `InlayHintProvider` `InlineToken` `InlineTokenClickEvent` `InlineTokenContext` `InlineTokenError` `InlineTokenHoverEvent` `InlineTokenSpan` `Input` `InputContent` `InputContentType` `InputEdit` `InputEditsEvent` `InputEvent` `InputGroup` `InputGroupAddon` `InputGroupAddonAlignment` `InputGroupButton` `InputGroupControl` `InputGroupInput` `InputGroupText` `InputGroupTextarea` `InputHighlighter` `InputHighlighterFactory` `InputHit` `InputHitArea` `InputMode` `InputModeKind` `InputState` `InputToken` `LanguageProvider` `LearnSpelling` `LineDecoration` `LineDecorationCollection` `LineDecorationProvider` `Lsp` `MaskPattern` `Misspelling` `MoveDown` `MoveEnd` `MoveHome` `MoveLeft` `MovePageDown` `MovePageUp` `MoveRight` `MoveToEnd` `MoveToEndOfLine` `MoveToNextWord` `MoveToPreviousWord` `MoveToStart` `MoveToStartOfLine` `MoveUp` `NumberInput` `NumberInputEvent` `NumberStep` `OtpEvent` `OtpInput` `OtpState` `Outdent` `OutdentInline` `OverviewRulerDecoration` `OverviewRulerDecorationCollection` `OverviewRulerLane` `Paste` `Point` `Position` `RangeDecoration` `RangeDecorationCollection` `RangeDecorationStyle` `Redo` `Replace` `ReplaceAll` `ReplaceNext` `Rope` `RopeExt` `RopeLines` `Search` `SelectAll` `SelectToEnd` `SelectToEndOfLine` `SelectToNextWordEnd` `SelectToPreviousWordStart` `SelectToStart` `SelectToStartOfLine` `Selection` `ShowCharacterPalette` `ShowCompletions` `ShowDocumentHandler` `ShowHover` `Spacer` `SpacerProvider` `SpellChecker` `StepAction` `SyntaxContext` `SyntaxContextProvider` `TabSize` `TextDecoration` `TextDecorationCollection` `Textarea` `TextareaMode` `TextareaState` `ToggleCodeActions` `Tree` `Undo` `WrappingIndent` `default_context_menu` `highlight_characters` `highlight_contains` `highlight_prefix` `language_config` `set_language_config` `set_language_provider` `set_native_touch_selection` `spelling_context_menu` |
| [`kbd`](#kbd) | `Kbd` |
| [`label`](#label) | `HighlightsMatch` `Label` |
| [`link`](#link) | `Link` |
| [`list`](#list) | `List` `ListDelegate` `ListEvent` `ListItem` `ListSeparatorItem` `ListSettings` `ListState` |
| [`live_region`](#live_region) | `LiveRegion` |
| [`marker`](#marker) | `Marker` `MarkerAlignment` `MarkerContent` `MarkerIcon` `MarkerLoadingStyle` `MarkerVariant` |
| [`menu`](#menu) | `AppMenuBar` `ContextMenu` `ContextMenuExt` `ContextMenuState` `DropdownMenu` `PopupMenu` `PopupMenuItem` `ShowContextMenu` |
| [`message`](#message) | `Message` `MessageAlignment` `MessageAvatar` `MessageContent` `MessageFooter` `MessageGroup` `MessageHeader` |
| [`message_scroller`](#message_scroller) | `MessageScroller` `MessageScrollerState` |
| [`native_menu`](#native_menu) | `NativeMenu` |
| [`notification`](#notification) | `Notification` `NotificationDelivery` `NotificationList` `NotificationSettings` `NotificationType` |
| [`pagination`](#pagination) | `Pagination` |
| [`plot`](#plot) | `IntoPlot` `tooltip` |
| [`popover`](#popover) | `Popover` `PopoverState` |
| [`progress`](#progress) | `Progress` `ProgressCircle` |
| [`questionnaire`](#questionnaire) | `Questionnaire` `QuestionnaireActions` `QuestionnaireAnswer` `QuestionnaireAnswerChange` `QuestionnaireAnswers` `QuestionnaireChoice` `QuestionnaireChoiceDefinition` `QuestionnaireChoiceDescription` `QuestionnaireChoiceState` `QuestionnaireChoices` `QuestionnaireDescription` `QuestionnaireError` `QuestionnaireEvent` `QuestionnaireInput` `QuestionnaireInputDefinition` `QuestionnaireItem` `QuestionnaireItemDefinition` `QuestionnaireItemState` `QuestionnaireItemStatus` `QuestionnaireNavigationState` `QuestionnaireNext` `QuestionnairePrevious` `QuestionnaireProgress` `QuestionnaireProgressState` `QuestionnaireSchemaError` `QuestionnaireShortcutMode` `QuestionnaireSkip` `QuestionnaireState` `QuestionnaireSubmission` `QuestionnaireSubmissionItem` `QuestionnaireSubmit` `QuestionnaireTitle` `QuestionnaireValidationContext` `QuestionnaireValidationError` `QuestionnaireValidator` |
| [`radio`](#radio) | `Radio` `RadioGroup` |
| [`rating`](#rating) | `Rating` |
| [`resizable`](#resizable) | `HandleEdge` `ResizablePanel` `ResizablePanelEvent` `ResizablePanelGroup` `ResizableState` `ResizeHandle` `h_resizable` `resizable_panel` `resize_handle` `resize_handle_appearance` `v_resizable` |
| [`scroll`](#scroll) | `AutoScroll` `Scrollable` `ScrollableElement` `ScrollableMask` `Scrollbar` `ScrollbarAxis` `ScrollbarEntrance` `ScrollbarHandle` `ScrollbarMode` `ScrollbarMotion` `ScrollbarPlacement` `ScrollbarStyles` `ScrollbarThumbStyle` `ScrollbarTrackStyle` |
| [`searchable_list`](#searchable_list) | `SearchableGroup` `SearchableListChange` `SearchableListDelegate` `SearchableListItem` `SearchableListItemElement` `SearchableListState` `SearchableVec` `change` `state` |
| [`select`](#select) | `Caret` `SearchableVec` `Select` `SelectDelegate` `SelectEvent` `SelectGroup` `SelectItem` `SelectListItem` `SelectState` |
| [`separator`](#separator) | `Separator` `SeparatorStyle` |
| [`setting`](#setting) | `AnySettingField` `NumberFieldOptions` `RenderOptions` `SelectIndex` `SettingField` `SettingFieldElement` `SettingFieldType` `SettingGroup` `SettingItem` `SettingPage` `SettingSection` `Settings` `SettingsState` |
| [`sheet`](#sheet) | `Sheet` `SheetSettings` |
| [`shimmer`](#shimmer) | `ShimmerSpread` `ShimmerStyle` `ShimmerText` |
| [`sidebar`](#sidebar) | `COLLAPSED_WIDTH` `Sidebar` `SidebarCollapsible` `SidebarFooter` `SidebarGroup` `SidebarHeader` `SidebarItem` `SidebarMenu` `SidebarMenuItem` `SidebarToggleButton` |
| [`skeleton`](#skeleton) | `Skeleton` |
| [`slider`](#slider) | `Slider` `SliderEvent` `SliderScale` `SliderState` `SliderValue` `ValueMapping` |
| [`speech`](#speech) | `AudioFormat` `AudioInput` `AudioSink` `RecognitionSession` `SpeechButton` `SpeechError` `SpeechEvent` `SpeechIndicator` `SpeechRecognizer` `SpeechSink` `SpeechState` `SpeechStatus` `SpeechWaveform` |
| [`spinner`](#spinner) | `Spinner` |
| [`status_bar`](#status_bar) | `StatusBar` |
| [`stepper`](#stepper) | `Stepper` `StepperItem` |
| [`switch`](#switch) | `Switch` |
| [`tab`](#tab) | `Tab` `TabBar` `TabVariant` |
| [`table`](#table) | `Column` `ColumnFixed` `ColumnGroup` `ColumnSort` `DataTable` `Table` `TableBody` `TableCaption` `TableCell` `TableDelegate` `TableEvent` `TableFooter` `TableHead` `TableHeader` `TableRow` `TableSelection` `TableState` `TableVisibleRange` |
| [`tag`](#tag) | `Tag` `TagVariant` |
| [`text`](#text) | `CaretAffinity` `FrontmatterPlugin` `InlineElement` `InlineRenderContext` `MarkdownBlockParserFn` `MarkdownBlockRenderFn` `MarkdownExtensions` `MarkdownNode` `MarkdownParseContext` `MarkdownPlugin` `RangeHighlight` `RangeHighlightError` `RenderedText` `SelectionFormat` `SourceHit` `TableData` `TaskToggleEvent` `Text` `TextView` `TextViewLayoutState` `TextViewMotion` `TextViewPlugin` `TextViewPrepaintState` `TextViewState` `TextViewStyle` `html` `markdown` `markdown_ast` |
| [`theme`](#theme) | `ActiveTheme` `ColorName` `ColorTokens` `Colorize` `MotionTokens` `RadiusTokens` `SemanticColorConfig` `SemanticRadiusConfig` `SemanticShadowConfig` `SemanticSpacingConfig` `SemanticTextStyleConfig` `SemanticThemeConfig` `SemanticThemeConfigFile` `SemanticThemeTokens` `SemanticTypographyConfig` `ShadowTokens` `SpacingTokens` `TextStyleToken` `Theme` `ThemeColor` `ThemeConfig` `ThemeConfigColors` `ThemeLoadError` `ThemeMode` `ThemeRegistry` `ThemeSet` `ThemeToken` `ThemeTokens` `TypographyTokens` `amber` `amber_100` `amber_200` `amber_300` `amber_400` `amber_50` `amber_500` `amber_600` `amber_700` `amber_800` `amber_900` `amber_950` `black` `blue` `blue_100` `blue_200` `blue_300` `blue_400` `blue_50` `blue_500` `blue_600` `blue_700` `blue_800` `blue_900` `blue_950` `cyan` `cyan_100` `cyan_200` `cyan_300` `cyan_400` `cyan_50` `cyan_500` `cyan_600` `cyan_700` `cyan_800` `cyan_900` `cyan_950` `emerald` `emerald_100` `emerald_200` `emerald_300` `emerald_400` `emerald_50` `emerald_500` `emerald_600` `emerald_700` `emerald_800` `emerald_900` `emerald_950` `fuchsia` `fuchsia_100` `fuchsia_200` `fuchsia_300` `fuchsia_400` `fuchsia_50` `fuchsia_500` `fuchsia_600` `fuchsia_700` `fuchsia_800` `fuchsia_900` `fuchsia_950` `gray` `gray_100` `gray_200` `gray_300` `gray_400` `gray_50` `gray_500` `gray_600` `gray_700` `gray_800` `gray_900` `gray_950` `green` `green_100` `green_200` `green_300` `green_400` `green_50` `green_500` `green_600` `green_700` `green_800` `green_900` `green_950` `hsl` `indigo` `indigo_100` `indigo_200` `indigo_300` `indigo_400` `indigo_50` `indigo_500` `indigo_600` `indigo_700` `indigo_800` `indigo_900` `indigo_950` `init` `lime` `lime_100` `lime_200` `lime_300` `lime_400` `lime_50` `lime_500` `lime_600` `lime_700` `lime_800` `lime_900` `lime_950` `neutral` `neutral_100` `neutral_200` `neutral_300` `neutral_400` `neutral_50` `neutral_500` `neutral_600` `neutral_700` `neutral_800` `neutral_900` `neutral_950` `oklch` `orange` `orange_100` `orange_200` `orange_300` `orange_400` `orange_50` `orange_500` `orange_600` `orange_700` `orange_800` `orange_900` `orange_950` `pink` `pink_100` `pink_200` `pink_300` `pink_400` `pink_50` `pink_500` `pink_600` `pink_700` `pink_800` `pink_900` `pink_950` `purple` `purple_100` `purple_200` `purple_300` `purple_400` `purple_50` `purple_500` `purple_600` `purple_700` `purple_800` `purple_900` `purple_950` `red` `red_100` `red_200` `red_300` `red_400` `red_50` `red_500` `red_600` `red_700` `red_800` `red_900` `red_950` `rose` `rose_100` `rose_200` `rose_300` `rose_400` `rose_50` `rose_500` `rose_600` `rose_700` `rose_800` `rose_900` `rose_950` `sky` `sky_100` `sky_200` `sky_300` `sky_400` `sky_50` `sky_500` `sky_600` `sky_700` `sky_800` `sky_900` `sky_950` `slate` `slate_100` `slate_200` `slate_300` `slate_400` `slate_50` `slate_500` `slate_600` `slate_700` `slate_800` `slate_900` `slate_950` `stone` `stone_100` `stone_200` `stone_300` `stone_400` `stone_50` `stone_500` `stone_600` `stone_700` `stone_800` `stone_900` `stone_950` `teal` `teal_100` `teal_200` `teal_300` `teal_400` `teal_50` `teal_500` `teal_600` `teal_700` `teal_800` `teal_900` `teal_950` `try_parse_background` `try_parse_color` `violet` `violet_100` `violet_200` `violet_300` `violet_400` `violet_50` `violet_500` `violet_600` `violet_700` `violet_800` `violet_900` `violet_950` `white` `yellow` `yellow_100` `yellow_200` `yellow_300` `yellow_400` `yellow_50` `yellow_500` `yellow_600` `yellow_700` `yellow_800` `yellow_900` `yellow_950` `zinc` `zinc_100` `zinc_200` `zinc_300` `zinc_400` `zinc_50` `zinc_500` `zinc_600` `zinc_700` `zinc_800` `zinc_900` `zinc_950` |
| [`time_field`](#time_field) | `HourCycle` `TimeField` `TimeFieldEvent` `TimeFieldState` `TimePrecision` `TimeSegment` |
| [`toolbar`](#toolbar) | `Toolbar` `ToolbarGroup` |
| [`tooltip`](#tooltip) | `Tooltip` `TooltipDefaults` |
| [`tree`](#tree) | `Tree` `TreeEntry` `TreeEvent` `TreeItem` `TreeState` `tree` |

## accordion

原生路径 `elegant_ui::component::accordion`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Accordion` | `bordered` `disabled` `item` `multiple` `new` | `on_toggle_click` | `Accordion` 独立封装。原生独有方法名 `disabled` `on_toggle_click`。封装独有方法名 `expanded` `items` `on_change` |
| `AccordionItem` | `content_style` `disabled` `hover` `icon` `new` `open` `title` `title_style` | — | `AccordionItem` 独立封装。原生独有方法名 `content_style` `hover` `open` `title` `title_style`。封装独有方法名 — |

## alert

原生路径 `elegant_ui::component::alert`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Alert` | `banner` `error` `icon` `info` `new` `success` `title` `visible` `warning` `with_variant` | `on_close` | `Alert` 独立封装。原生独有方法名 `error` `info` `success` `warning` `with_variant`。封装独有方法名 `variant` |

## animation

原生路径 `elegant_ui::component::animation`。

可用导出见上表，外部依赖的实现请查阅原模块。

## attachment

原生路径 `elegant_ui::component::attachment`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Attachment` | `actions` `axis` `content` `id` `media` `new` `progress` `status` `tooltip` | `on_click` `on_remove` `on_retry` | `Attachment` 独立封装。原生独有方法名 `actions` `axis` `content` `id` `tooltip`。封装独有方法名 `description` `label` |
| `AttachmentActions` | `new` | — | 使用模块路径 |
| `AttachmentContent` | `description` `new` `title` | — | 使用模块路径 |
| `AttachmentDescription` | `new` `status` | — | 使用模块路径 |
| `AttachmentGroup` | `new` `track_scroll` `with_edge_fade` | — | 使用模块路径 |
| `AttachmentMedia` | `new` `overlay` `src` | — | 使用模块路径 |
| `AttachmentStatus` | `is_complete` `is_failed` `is_in_progress` `is_pending` `is_processing` `is_uploading` | — | `AttachmentStatus` 原类型 |
| `AttachmentTitle` | `new` `status` `with_shimmer_style` | — | 使用模块路径 |

## avatar

原生路径 `elegant_ui::component::avatar`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Avatar` | `name` `new` `placeholder` `src` | — | `Avatar` 独立封装。原生独有方法名 `placeholder`。封装独有方法名 `on_click` `status` |
| `AvatarGroup` | `child` `children` `ellipsis` `limit` `new` | — | 使用模块路径 |

## badge

原生路径 `elegant_ui::component::badge`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Badge` | `color` `count` `dot` `icon` `max` `new` | — | `Badge` 独立封装。原生独有方法名 —。封装独有方法名 `child` `show_zero` `variant` |

## breadcrumb

原生路径 `elegant_ui::component::breadcrumb`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Breadcrumb` | `child` `children` `id` `new` | — | `Breadcrumb` 独立封装。原生独有方法名 `child` `children` `id`。封装独有方法名 `item` `items` `on_change` |
| `BreadcrumbItem` | `disabled` `new` | `on_click` | `BreadcrumbItem` 独立封装。原生独有方法名 `disabled` `on_click`。封装独有方法名 — |

## bubble

原生路径 `elegant_ui::component::bubble`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Bubble` | `alignment` `content` `new` `reactions` `with_variant` | — | `Bubble` 原类型 |
| `BubbleContent` | `new` | — | `BubbleContent` 原类型 |
| `BubbleGroup` | `new` | — | `BubbleGroup` 原类型 |
| `BubbleReactions` | `action` `alignment` `new` `side` | — | `BubbleReactions` 原类型 |

## button

原生路径 `elegant_ui::component::button`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Button` | `accessibility_id` `accessibility_label` `active` `aria_expanded` `aria_selected` `compact` `dropdown_caret` `icon` `label` `loading` `loading_icon` `new` `outline` `role` `rounded` `tab_index` `tab_stop` `toggled` `tooltip` `tooltip_placement` `tooltip_show_delay` `tooltip_with_action` `track_focus` | `on_click` `on_hover` | `Button` 独立封装。原生独有方法名 `tooltip_placement` `tooltip_with_action`。封装独有方法名 `accent` `corner_radius` `icon_size` `preview_state` `variant` |
| `ButtonCustomVariant` | `active` `color` `foreground` `hover` `hover_foreground` `new` `shadow` | — | 使用模块路径 |
| `ButtonGroup` | `child` `children` `compact` `layout` `multiple` `new` `outline` | `on_click` | `ButtonGroup` 原类型 |
| `ButtonVariant` | `is_ghost` `is_link` `is_text` | — | 使用模块路径 |
| `ButtonVariants` | `custom` `danger` `ghost` `info` `link` `primary` `secondary` `success` `text` `warning` `with_variant` | — | 使用模块路径 |
| `DropdownButton` | `button` `dropdown_menu` `dropdown_menu_with_anchor` `menu_accessibility_label` `new` `outline` | — | `DropdownButton` 独立封装。原生独有方法名 `button` `dropdown_menu` `dropdown_menu_with_anchor` `outline`。封装独有方法名 `icon` `item` `items` `label` `on_change` `on_click` `variant` |
| `Toggle` | `checked` `icon` `label` `new` `tooltip` `tooltip_show_delay` | `on_click` | `Toggle` 独立封装。原生独有方法名 `on_click`。封装独有方法名 `on_change` |
| `ToggleGroup` | `accessibility_id` `accessibility_label` `child` `children` `new` `segmented` `single` | `on_click` | `ToggleGroup` 独立封装。原生独有方法名 `on_click`。封装独有方法名 `on_change` |
| `ToggleVariants` | `ghost` `outline` `with_variant` | — | `ToggleVariants` 原类型 |

## calendar

原生路径 `elegant_ui::component::calendar`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Calendar` | `first_day_of_week` `new` `number_of_months` | — | `Calendar` 原类型 |

## carousel

原生路径 `elegant_ui::component::carousel`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Carousel` | `accessibility_id` `accessibility_label` `new` | — | `Carousel` 独立封装。原生独有方法名 `accessibility_id` `accessibility_label`。封装独有方法名 `child` `children` `label` `on_change` |
| `CarouselContent` | `new` `track_style` | — | 使用模块路径 |
| `CarouselItem` | `accessibility_id` `accessibility_label` `new` | — | 使用模块路径 |
| `CarouselNext` | `accessibility_id` `accessibility_label` `new` | — | 使用模块路径 |
| `CarouselPagination` | `accessibility_id` `accessibility_label` `new` | — | 使用模块路径 |
| `CarouselPaginationItem` | `accessibility_id` `accessibility_label` `new` | — | 使用模块路径 |
| `CarouselPrevious` | `accessibility_id` `accessibility_label` `new` | — | 使用模块路径 |
| `CarouselState` | `axis` `has_next` `has_previous` `is_looping` `item_count` `new` `select_first` `select_index` `select_last` `select_next` `select_previous` `selected_index` `set_axis` `set_item_count` `set_looping` `set_selected_index` `with_axis` `with_looping` `with_selected_index` | — | `CarouselState` 原类型 |

## chart

原生路径 `elegant_ui::component::chart`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AreaChart` | `accessibility_label` `appear` `appear_key` `fill` `grid` `grid_columns` `grid_dashed` `id` `interactive` `linear` `name` `natural` `new` `point_count` `reference_line` `step_after` `stroke` `tick_margin` `tooltip_content` `tooltip_title` `tooltip_value` `tooltip_value_color` `x` `x_axis` `x_tick_count` `y` `y_axis` `y_axis_label_placement` `y_domain` `y_padding` `y_tick_count` `y_tick_format` | — | 使用模块路径 |
| `BarChart` | `accessibility_label` `alignment` `appear` `appear_key` `band` `band_count` `band_tick_count` `corner_radii` `fill` `fill_gradient` `grid` `grid_dashed` `id` `interactive` `label` `label_axis` `label_color` `max_band_width` `min_length` `name` `new` `padding_inner` `padding_outer` `tick_margin` `tooltip_content` `tooltip_title` `tooltip_value` `tooltip_value_color` `value` `value_axis` `value_axis_label_placement` `value_tick_count` `value_tick_format` | — | 使用模块路径 |
| `CandlestickChart` | `accessibility_label` `appear` `appear_key` `bearish` `body_width_ratio` `bullish` `close` `grid` `high` `id` `interactive` `low` `max_band_width` `new` `open` `tick_margin` `tooltip_content` `tooltip_title` `tooltip_value` `tooltip_value_color` `x` `x_axis` | — | 使用模块路径 |
| `LineChart` | `accessibility_label` `appear` `appear_key` `dot` `grid` `grid_columns` `grid_dashed` `id` `interactive` `linear` `name` `natural` `new` `point_count` `reference_line` `step_after` `stroke` `tick_margin` `tooltip_content` `tooltip_title` `tooltip_value` `tooltip_value_color` `x` `x_axis` `x_tick_count` `y` `y_axis` `y_axis_label_placement` `y_domain` `y_padding` `y_tick_count` `y_tick_format` | — | 使用模块路径 |
| `PieChart` | `accessibility_label` `appear` `appear_key` `color` `id` `inner_radius` `inner_radius_fn` `inner_radius_ratio` `interactive` `label` `label_color` `label_gap` `label_line_color` `name` `new` `outer_radius` `outer_radius_fn` `pad_angle` `tooltip_name` `tooltip_value` `value` | — | 使用模块路径 |
| `RadarChart` | `accessibility_label` `appear` `appear_key` `dot` `fill` `grid` `grid_levels` `id` `interactive` `label` `label_color` `label_gap` `max_value` `name` `new` `outer_radius` `stroke` `tooltip_content` `tooltip_title` `tooltip_value` `tooltip_value_color` `value` | — | 使用模块路径 |
| `SankeyChart` | `accessibility_label` `appear` `appear_key` `id` `interactive` `iterations` `label_gap` `labels` `link_opacity` `min_link_width` `new` `node_align` `node_color` `node_corner_radius` `node_label` `node_padding` `node_width` `tooltip_name` `tooltip_value` `value_label` `value_scale` | — | 使用模块路径 |
| `SankeyLabel` | `color` `font_size` `new` | — | 使用模块路径 |

## checkbox

原生路径 `elegant_ui::component::checkbox`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Checkbox` | `accessibility_label` `checked` `indeterminate` `label` `new` `role` `tab_index` `tab_stop` `tooltip` `tooltip_show_delay` | `on_change` `on_click` | `Checkbox` 独立封装。原生独有方法名 `on_click` `role`。封装独有方法名 `accessibility_id` `track_focus` |

## clipboard

原生路径 `elegant_ui::component::clipboard`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Clipboard` | `accessibility_id` `accessibility_label` `label` `new` `tooltip` `tooltip_show_delay` `value` `value_fn` | `on_copied` | `Clipboard` 独立封装。原生独有方法名 —。封装独有方法名 — |

## collapsible

原生路径 `elegant_ui::component::collapsible`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Collapsible` | `content` `motion_id` `new` `open` | — | `Collapsible` 独立封装。原生独有方法名 `motion_id`。封装独有方法名 `label` `on_change` |

## color_picker

原生路径 `elegant_ui::component::color_picker`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `ColorPicker` | `accessibility_id` `accessibility_label` `anchor` `featured_colors` `icon` `label` `new` | — | `ColorPicker` 独立封装。原生独有方法名 `accessibility_label` `icon`。封装独有方法名 `on_change` `placeholder` |
| `ColorSelect` | `accessibility_id` `accessibility_label` `featured_colors` `new` `placeholder` | — | 使用模块路径 |

## combobox

原生路径 `elegant_ui::component::combobox`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Caret` | `new` `text_color` | — | 使用模块路径 |
| `Combobox` | `appearance` `check_icon` `cleanable` `disabled` `empty` `footer` `highlight_matches` `icon` `menu_max_h` `menu_width` `new` `placeholder` `render_trigger` `search_placeholder` | — | `Combobox` 独立封装。原生独有方法名 `appearance` `cleanable` `disabled` `empty` `render_trigger`。封装独有方法名 `clearable` `empty_text` `on_change` `on_open_change` `state` |
| `ComboboxState` | `add_selected_index` `clear_selection` `focus` `multiple` `new` `query` `remove_selected_index` `searchable` `selected_value` `selected_values` `selection` `set_items` `set_query` `set_selected_indices` `set_selected_values` | — | 使用模块路径 |
| `ComboboxTriggerContext` | `is_disabled` `is_open` `placeholder` `selection` `size` | — | 使用模块路径 |

## command

原生路径 `elegant_ui::component::command`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Command` | `accessibility_id` `aria_label` `bordered` `empty` `filterable` `footer` `group` `header` `highlight_matches` `item` `items` `max_h` `new` `placeholder` `scroll_bounce` `searchable` `separator` | `on_cancel` `on_confirm` `on_query` `on_select` | `Command` 独立封装。原生独有方法名 `accessibility_id` `aria_label` `bordered` `empty` `filterable` `footer` `header` `highlight_matches` `max_h` `scroll_bounce` `searchable` `separator`。封装独有方法名 `height` `max_height` `on_change` |
| `CommandGroup` | `heading` `item` `items` `label` `new` | — | 使用模块路径 |
| `CommandItem` | `action` `checked` `child` `icon` `keywords` `label` `new` | — | `CommandItem` 独立封装。原生独有方法名 `child` `label`。封装独有方法名 — |
| `CommandState` | `focus` `is_loading` `matched_count` `new` `query` `selected_index` `set_loading` `set_query` `set_selected_index` | — | `CommandState` 原类型 |

## date_picker

原生路径 `elegant_ui::component::date_picker`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `DatePicker` | `accessibility_id` `accessibility_label` `appearance` `cleanable` `new` `number_of_months` `placeholder` `presets` | — | `DatePicker` 独立封装。原生独有方法名 `appearance` `cleanable`。封装独有方法名 `clearable` `on_change` |
| `DatePickerState` | `date` `date_format` `date_time` `default_time` `disabled_matcher` `first_day_of_week` `hour_cycle` `new` `number_of_months` `range` `set_date` `set_date_time` `set_time_zone` `set_year_range` `time_precision` `time_zone` | — | `DatePickerState` 原类型 |
| `DateRangePreset` | `date_time` `range` `single` | — | `DateRangePreset` 原类型 |
| `DateTime` | `date` `end` `format` `is_complete` `is_some` `start` | — | 使用模块路径 |

## description_list

原生路径 `elegant_ui::component::description_list`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `DescriptionItem` | `new` `span` `value` | — | `DescriptionItem` 原类型 |
| `DescriptionList` | `bordered` `child` `children` `columns` `horizontal` `item` `label_width` `layout` `new` `separator` `vertical` | — | `DescriptionList` 原类型 |
| `DescriptionText` | — | — | `DescriptionText` 原类型 |

## dialog

原生路径 `elegant_ui::component::dialog`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AlertDialog` | `button_props` `cancel_text` `cancel_variant` `centered` `close_button` `confirm` `content` `description` `entrance` `footer` `icon` `keyboard` `margin_top` `new` `ok_text` `ok_variant` `overlay_closable` `show_cancel` `title` `trigger` `width` | `on_cancel` `on_close` `on_ok` | 使用模块路径 |
| `Dialog` | `button_props` `centered` `close_button` `content` `entrance` `footer` `keyboard` `margin_top` `max_w` `new` `overlay` `overlay_closable` `title` `trigger` `w` `width` | `on_cancel` `on_close` `on_ok` | `Dialog` 独立封装。原生独有方法名 `button_props` `centered` `close_button` `content` `entrance` `keyboard` `margin_top` `max_w` `on_cancel` `on_close` `on_ok` `overlay` `overlay_closable` `title` `trigger` `w`。封装独有方法名 `close_on_outside` `on_enter` `sheet` `show` |
| `DialogAction` | `new` | — | 使用模块路径 |
| `DialogButtonProps` | `cancel_text` `cancel_variant` `ok_text` `ok_variant` `show_cancel` | `on_cancel` `on_ok` | 使用模块路径 |
| `DialogClose` | `new` `trigger` | — | 使用模块路径 |
| `DialogContent` | `new` | — | 使用模块路径 |
| `DialogDescription` | `new` | — | 使用模块路径 |
| `DialogFooter` | `new` | — | 使用模块路径 |
| `DialogFooterButton` | `is_action` `is_cancel` | — | 使用模块路径 |
| `DialogHeader` | `new` | — | 使用模块路径 |
| `DialogTitle` | `new` | — | 使用模块路径 |

## diff

原生路径 `elegant_ui::component::diff`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Diff` | `annotation_content` `annotations` `change_background` `change_indicator` `decorations` `gutter_markers` `header` `header_prefix` `header_suffix` `header_title_suffix` `header_visible` `horizontal_scrollbar_mode` `hover_highlight` `hunk_separator` `line_number` `new` `notice` `render_annotation` `render_gutter_marker` `render_header` `render_header_prefix` `render_header_suffix` `render_header_title_suffix` `soft_wrap` `span_highlights` `split_ratio` `sticky_header` `syntax_highlight` `text_cursor` | `on_add_annotation` `on_line_click` `on_line_hover` `on_text_click` `on_text_hover` | `Diff` 独立封装。原生独有方法名 `annotation_content` `annotations` `change_background` `change_indicator` `decorations` `gutter_markers` `header` `header_prefix` `header_suffix` `header_title_suffix` `horizontal_scrollbar_mode` `hover_highlight` `hunk_separator` `notice` `on_add_annotation` `on_line_hover` `on_text_click` `on_text_hover` `render_annotation` `render_gutter_marker` `render_header` `render_header_prefix` `render_header_suffix` `render_header_title_suffix` `span_highlights` `sticky_header` `syntax_highlight` `text_cursor`。封装独有方法名 `on_change` |
| `DiffAnnotation` | `file` `id` `line` `path` `position` | — | 使用模块路径 |
| `DiffConflict` | `base_label` `base_lines` `current_label` `current_lines` `incoming_label` `incoming_lines` `lines` | — | 使用模块路径 |
| `DiffDecoration` | `background` `new` `range` `with_background` | — | 使用模块路径 |
| `DiffFile` | `additions` `conflicts` `deletions` `excerpts` `extended_headers` `has_changes` `is_binary` `is_truncated` `language` `modified_path` `original_path` `parse` `parse_conflicts` `parse_with` `path` `source_lines` `status` `unchanged` `with_language` | — | `DiffFile` 原类型 |
| `DiffGutterMarker` | `id` `label` `new` `position` `with_label` | — | 使用模块路径 |
| `DiffLinePosition` | `line` `new` `path` `side` | — | `DiffLinePosition` 原类型 |
| `DiffLineRange` | `end` `end_side` `new` `path` `side` `start` `with_end_side` | — | `DiffLineRange` 原类型 |
| `DiffParseError` | `line` `message` | — | `DiffParseError` 原类型 |
| `DiffParseOptions` | `has_truncated_hunks` `new` `truncated_hunks` | — | 使用模块路径 |
| `DiffSpanHighlight` | `background` `foreground` `new` `position` `span` `with_background` `with_foreground` `with_underline` | — | 使用模块路径 |
| `DiffState` | `clear_syntax_highlighter` `collapse_unchanged` `conflict_resolution` `context_lines` `expand_unchanged` `expansion_lines` `files` `has_line` `inline_max_line_length` `inline_unit` `is_file_collapsed` `min_collapsed_lines` `mode` `new` `next_change` `previous_change` `resolve_conflict` `resolved_text` `scroll_to_file` `scroll_to_line` `selected_lines` `selected_text` `set_all_files_collapsed` `set_context_lines` `set_expansion_lines` `set_file_collapsed` `set_files` `set_files_collapsed` `set_inline_max_line_length` `set_inline_unit` `set_min_collapsed_lines` `set_mode` `set_selected_lines` `set_syntax_highlighter` `set_syntax_max_line_length` `syntax_max_line_length` `top_visible_line` `with_context_lines` `with_expansion_lines` `with_inline_max_line_length` `with_inline_unit` `with_min_collapsed_lines` `with_mode` `with_syntax_highlighter` `with_syntax_max_line_length` | — | `DiffState` 原类型 |
| `DiffTextPosition` | `offset` `position` `text` | — | 使用模块路径 |

## dock

原生路径 `elegant_ui::component::dock`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `DockSkin` | `dock_area` `is_collapsed_tab_bar_visible` `is_split_divider_line_visible` `is_toggle_button_visible` `new` `panel_style` `set_close_button_visible` `set_collapsed_tab_bar_visible` `set_panel_style` `set_split_divider_line_visible` `set_tab_variant` `set_toggle_button_visible` | — | 使用模块路径 |
| `DockToggleEvent` | `is_open` `placement` | — | 使用模块路径 |
| `DragPanelPreview` | — | — | 使用模块路径 |
| `Panel` | `dropdown_menu` `inner_padding` `tab_name` `title` `title_bar` `title_style` `title_suffix` `toolbar_buttons` `zoom_control` | — | 使用模块路径 |
| `PanelControl` | `menu_visible` `toolbar_visible` | — | 使用模块路径 |
| `PanelHandle` | `from_view` `new` `of` `panel` | — | 使用模块路径 |
| `PanelView` | `dropdown_menu` `inner_padding` `tab_name` `title` `title_bar` `title_style` `title_suffix` `toolbar_buttons` `zoom_control` | — | 使用模块路径 |

## empty

原生路径 `elegant_ui::component::empty`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Empty` | `content` `header` `new` | — | `Empty` 独立封装。原生独有方法名 `content` `header`。封装独有方法名 `action` `description` `icon` `title` |
| `EmptyContent` | `new` | — | 使用模块路径 |
| `EmptyDescription` | `new` | — | 使用模块路径 |
| `EmptyHeader` | `description` `media` `new` `title` | — | 使用模块路径 |
| `EmptyMedia` | `new` `with_variant` | — | 使用模块路径 |
| `EmptyTitle` | `new` | — | 使用模块路径 |

## form

原生路径 `elegant_ui::component::form`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Field` | `col_end` `col_span` `col_start` `description` `description_fn` `error` `items_center` `items_end` `items_start` `label` `label_fn` `label_indent` `new` `required` `visible` | — | 使用模块路径 |
| `FieldBuilder` | — | — | 使用模块路径 |
| `Form` | `child` `children` `columns` `footer` `horizontal` `label_layout` `label_text_size` `label_width` `layout` `new` `vertical` | — | `Form` 独立封装。原生独有方法名 `label_text_size` `layout` `vertical`。封装独有方法名 `field` `on_submit` |

## global_state

原生路径 `elegant_ui::component::global_state`。

可用导出见上表，外部依赖的实现请查阅原模块。

## grid_layout

原生路径 `elegant_ui::component::grid_layout`。

可用导出见上表，外部依赖的实现请查阅原模块。

## group_box

原生路径 `elegant_ui::component::group_box`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `GroupBox` | `content_style` `footer` `id` `new` `title` `title_style` | — | `GroupBox` 原类型 |
| `GroupBoxVariant` | `as_str` `from_str` | — | `GroupBoxVariant` 原类型 |
| `GroupBoxVariants` | `fill` `normal` `outline` `with_variant` | — | `GroupBoxVariants` 原类型 |

## highlighter

原生路径 `elegant_ui::component::highlighter`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `HighlightTheme` | `default_dark` `default_light` | — | 使用模块路径 |
| `Language` | `all` `config` `from_str` `name` | — | 使用模块路径 |
| `LanguageConfig` | `has_grammar` | — | 使用模块路径 |
| `LanguageRegistry` | `language` `languages` `register` `singleton` | — | 使用模块路径 |
| `StatusColors` | `created` `deleted` `error` `error_background` `error_border` `hint` `hint_background` `hint_border` `info` `info_background` `info_border` `modified` `success` `success_background` `success_border` `warning` `warning_background` `warning_border` | — | 使用模块路径 |
| `SyntaxColors` | `style` `style_for_index` | — | 使用模块路径 |
| `SyntaxHighlighter` | `edit_tree` `highlight` `language` `new` `styles` `text` `tree` `update` | — | 使用模块路径 |

## history

原生路径 `elegant_ui::component::history`。

可用导出见上表，外部依赖的实现请查阅原模块。

## hover_card

原生路径 `elegant_ui::component::hover_card`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `HoverCard` | `anchor` `appearance` `close_delay` `content` `new` `open_delay` `trigger` `trigger_style` | `on_open_change` | `HoverCard` 原类型 |

## input

原生路径 `elegant_ui::component::input`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AnyInputState` | `as_editor` `as_input` `as_otp` `as_textarea` `focus_handle` `value` | — | 使用模块路径 |
| `GutterStyle` | `active_line_number_color` `gap` `line_number_color` `line_number_font_family` `line_number_font_size` `with_active_line_number_color` `with_gap` `with_line_number_color` `with_line_number_font_family` `with_line_number_font_size` | — | 使用模块路径 |
| `Input` | `accessibility_id` `appearance` `aria_label` `bordered` `cleanable` `content_type` `context_menu` `disabled` `focus_bordered` `h` `h_full` `id` `list` `mask_toggle` `new` `prefix` `readonly` `role` `suffix` `tab_index` `token` | `on_paste` `on_token_click` `on_token_hover` | `TextField` 独立封装。原生独有方法名 `appearance` `aria_label` `bordered` `cleanable` `disabled` `focus_bordered` `h` `h_full` `id` `list` `on_token_click` `on_token_hover` `role` `token`。封装独有方法名 `clearable` `configure_input` `invalid` `label` `on_change` `on_event` `placeholder` |
| `InputGroup` | `accessibility_id` `addon` `aria_label` `disabled` `input` `invalid` `new` `readonly` | — | `InputGroup` 原类型 |
| `InputGroupAddon` | `align` `new` | — | `InputGroupAddon` 原类型 |
| `InputGroupButton` | `accessibility_label` `dropdown_caret` `icon` `label` `loading` `loading_icon` `new` `outline` `tab_index` `tooltip` `tooltip_show_delay` | `on_click` | `InputGroupButton` 原类型 |
| `InputGroupText` | `new` | — | `InputGroupText` 原类型 |
| `InputToken` | `icon` `label` `new` | — | 使用模块路径 |
| `NumberInput` | `accessibility_id` `accessibility_label` `appearance` `new` `placeholder` `prefix` `stepper` `suffix` | — | `NumberInput` 独立封装。原生独有方法名 `accessibility_id` `accessibility_label` `appearance` `placeholder` `prefix` `stepper` `suffix`。封装独有方法名 `label` `on_change` `state` `unit` |
| `OtpInput` | `groups` `new` | — | `OtpInput` 独立封装。原生独有方法名 —。封装独有方法名 `label` `on_change` `on_complete` |
| `Textarea` | `accessibility_id` `appearance` `aria_label` `bordered` `context_menu` `disabled` `h` `new` `readonly` `role` `tab_index` `token` | `on_paste` `on_token_click` `on_token_hover` | `Textarea` 独立封装。原生独有方法名 `appearance` `aria_label` `bordered` `disabled` `h` `on_token_click` `on_token_hover` `role` `token`。封装独有方法名 `configure_input` `label` `on_change` `on_event` `placeholder` |

## kbd

原生路径 `elegant_ui::component::kbd`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Kbd` | `appearance` `binding_for_action` `binding_for_action_in` `format` `global_binding_for_action` `label` `new` `outline` | — | `Keycaps` 独立封装。原生独有方法名 `appearance` `binding_for_action` `binding_for_action_in` `format` `global_binding_for_action` `label` `outline`。封装独有方法名 `flash` `inactive` |

## label

原生路径 `elegant_ui::component::label`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `HighlightsMatch` | `as_str` `is_prefix` | — | 使用模块路径 |
| `Label` | `highlights` `id` `masked` `new` `secondary` `selectable` | — | `Label` 独立封装。原生独有方法名 —。封装独有方法名 `for_control` `required` |

## link

原生路径 `elegant_ui::component::link`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Link` | `disabled` `href` `new` | `on_click` | `Link` 独立封装。原生独有方法名 `disabled`。封装独有方法名 `label` |

## list

原生路径 `elegant_ui::component::list`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `List` | `new` `scroll_bounce` `scrollbar_visible` `search_placeholder` | — | `List` 独立封装。原生独有方法名 `scroll_bounce` `scrollbar_visible`。封装独有方法名 `on_change` `on_confirm` `state` |
| `ListDelegate` | `cancel` `confirm` `has_more` `is_item_disabled` `item_accessibility_label` `item_key` `items_count` `load_more` `load_more_threshold` `loading` `perform_search` `render_empty` `render_initial` `render_item` `render_loading` `render_section_footer` `render_section_header` `sections_count` `set_right_clicked_index` `set_selected_index` | — | `ListDelegate` 原类型 |
| `ListItem` | `accessibility_label` `check_icon` `confirmed` `disabled` `new` `selected` `separator` `suffix` | `on_click` `on_mouse_down` `on_mouse_enter` | `ListItem` 独立封装。原生独有方法名 `accessibility_label` `check_icon` `confirmed` `on_click` `on_mouse_down` `on_mouse_enter` `selected` `separator` `suffix`。封装独有方法名 `detail` `icon` `key` `label` |
| `ListSeparatorItem` | `new` | — | 使用模块路径 |
| `ListState` | `delegate` `delegate_mut` `focus` `multiple` `new` `right_clicked_index` `scroll_handle` `scroll_to_item` `scroll_to_selected_item` `searchable` `selectable` `selected_index` `selected_indices` `selection_events` `set_item_to_measure_index` `set_query` `set_right_clicked_index` `set_searchable` `set_selectable` `set_selected_index` `set_selected_indices` | — | 使用模块路径 |

## live_region

原生路径 `elegant_ui::component::live_region`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `LiveRegion` | `assertive` `new` | — | `LiveRegion` 原类型 |

## marker

原生路径 `elegant_ui::component::marker`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Marker` | `alignment` `content` `icon` `id` `loading` `new` `role` `separator_style` `with_loading_style` `with_shimmer_style` `with_variant` | — | `Marker` 原类型 |
| `MarkerContent` | `new` `text` | — | `MarkerContent` 原类型 |
| `MarkerIcon` | `new` | — | `MarkerIcon` 原类型 |

## menu

原生路径 `elegant_ui::component::menu`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AppMenuBar` | `new` `reload` | — | 使用模块路径 |
| `ContextMenu` | `new` `occlude` | — | 使用模块路径 |
| `ContextMenuExt` | `context_menu` | — | 使用模块路径 |
| `DropdownMenu` | `dropdown_menu` `dropdown_menu_with_anchor` | — | 使用模块路径 |
| `PopupMenu` | `accessibility_id` `accessibility_label` `action_context` `build` `check_side` `external_link_icon` `is_empty` `item` `label` `link` `link_with_disabled` `link_with_icon` `max_h` `max_w` `menu` `menu_element` `menu_element_with_check` `menu_element_with_disabled` `menu_element_with_icon` `menu_with_check` `menu_with_check_and_disabled` `menu_with_disabled` `menu_with_enable` `menu_with_icon` `menu_with_icon_and_disabled` `min_w` `rebuild` `scrollable` `separator` `submenu` `submenu_with_icon` | — | 使用模块路径 |
| `PopupMenuItem` | `accessibility_label` `action` `checked` `danger` `disabled` `element` `icon` `label` `link` `new` `separator` `submenu` | `on_click` | 使用模块路径 |

## message

原生路径 `elegant_ui::component::message`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Message` | `alignment` `avatar` `avatar_slot` `content` `footer` `header` `id` `new` `role` `with_stack_style` | — | `Message` 独立封装。原生独有方法名 `avatar_slot` `header` `id` `role` `with_stack_style`。封装独有方法名 `author` `variant` |
| `MessageAvatar` | `new` | — | `MessageAvatar` 原类型 |
| `MessageContent` | `bubble` `new` | — | `MessageContent` 原类型 |
| `MessageFooter` | `content_inset` `new` | — | `MessageFooter` 原类型 |
| `MessageGroup` | `new` | — | `MessageGroup` 原类型 |
| `MessageHeader` | `content_inset` `new` | — | `MessageHeader` 原类型 |

## message_scroller

原生路径 `elegant_ui::component::message_scroller`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `MessageScroller` | `jump_button` `new` `scrollbar` `with_bottom_fade` `with_content_style` `with_jump_button_label` `with_jump_button_renderer` `with_jump_button_style` `with_jump_button_transition` `with_list_style` `with_row_style` | — | `MessageScroller` 原类型 |
| `MessageScrollerState` | `append` `is_following_tail` `is_scrolled_up` `item_count` `logical_scroll_top` `new` `prepend` `remeasure` `remeasure_items` `reset` `scroll_to_end` `scroll_to_item` `scroll_to_offset` `splice` `with_alignment` `with_uniform_item_height` | — | `MessageScrollerState` 原类型 |

## native_menu

原生路径 `elegant_ui::component::native_menu`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `NativeMenu` | `is_empty` `menu` `menu_with_check` `menu_with_disabled` `menu_with_icon` `menu_with_icon_and_disabled` `menu_with_icon_disabled` `new` `separator` `show` `submenu` | — | `NativeMenu` 原类型 |

## notification

原生路径 `elegant_ui::component::notification`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Notification` | `action` `autohide` `closable` `content` `delivery` `dismiss` `error` `icon` `id` `id1` `in_app_and_system` `info` `message` `new` `placement` `success` `system` `title` `warning` `with_type` | `on_click` `on_close` | `Notification` 原类型 |
| `NotificationDelivery` | `includes_in_app` `includes_system` | — | `NotificationDelivery` 原类型 |
| `NotificationList` | `clear` `new` `notifications` `push` | — | `NotificationList` 原类型 |

## pagination

原生路径 `elegant_ui::component::pagination`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Pagination` | `compact` `current_page` `new` `total_pages` `visible_pages` | `on_click` | `Pagination` 独立封装。原生独有方法名 `compact` `current_page` `on_click` `total_pages`。封装独有方法名 `on_change` |

## plot

原生路径 `elegant_ui::component::plot`。

可用导出见上表，外部依赖的实现请查阅原模块。

## popover

原生路径 `elegant_ui::component::popover`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Popover` | `anchor` `appearance` `arrow` `boundary` `content` `default_open` `mouse_button` `new` `offset` `open` `overlay_closable` `track_focus` `trigger` `trigger_style` | `on_open_change` | `Popover` 独立封装。原生独有方法名 `appearance` `arrow` `trigger` `trigger_style`。封装独有方法名 `child` `icon` `label` `on_change` `width` |

## progress

原生路径 `elegant_ui::component::progress`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Progress` | `accessibility_id` `accessibility_label` `color` `loading` `new` `value` | — | `Progress` 独立封装。原生独有方法名 `accessibility_label` `loading`。封装独有方法名 `indeterminate` `label` `variant` |
| `ProgressCircle` | `accessibility_id` `accessibility_label` `color` `loading` `new` `value` | — | `ProgressCircle` 原类型 |

## questionnaire

原生路径 `elegant_ui::component::questionnaire`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Questionnaire` | `new` | — | `Questionnaire` 独立封装。原生独有方法名 —。封装独有方法名 `on_submit` |
| `QuestionnaireActions` | `new` | — | `QuestionnaireActions` 原类型 |
| `QuestionnaireChoice` | `content_style` `indicator_style` `new` `render_indicator` `render_shortcut` `shortcut_style` | — | `QuestionnaireChoice` 原类型 |
| `QuestionnaireChoiceDescription` | `new` | — | 使用模块路径 |
| `QuestionnaireChoices` | `new` | — | `QuestionnaireChoices` 原类型 |
| `QuestionnaireDescription` | `new` | — | 使用模块路径 |
| `QuestionnaireError` | `new` | — | `QuestionnaireError` 原类型 |
| `QuestionnaireInput` | `new` | — | `QuestionnaireInput` 原类型 |
| `QuestionnaireItem` | `new` | — | `QuestionnaireItem` 原类型 |
| `QuestionnaireNext` | `new` | — | `QuestionnaireNext` 原类型 |
| `QuestionnairePrevious` | `new` | — | `QuestionnairePrevious` 原类型 |
| `QuestionnaireProgress` | `new` | — | `QuestionnaireProgress` 原类型 |
| `QuestionnaireSkip` | `new` | — | `QuestionnaireSkip` 原类型 |
| `QuestionnaireSubmit` | `new` | — | `QuestionnaireSubmit` 原类型 |
| `QuestionnaireTitle` | `new` | — | 使用模块路径 |

## radio

原生路径 `elegant_ui::component::radio`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Radio` | `accessibility_label` `checked` `disabled` `label` `new` `tab_index` `tab_stop` `tooltip` `tooltip_show_delay` | `on_change` `on_click` | `Radio` 独立封装。原生独有方法名 `disabled` `on_click`。封装独有方法名 `accessibility_id` `track_focus` |
| `RadioGroup` | `child` `children` `disabled` `horizontal` `layout` `new` `selected_index` `vertical` | `on_change` `on_click` | `RadioGroup` 独立封装。原生独有方法名 `child` `children` `disabled` `horizontal` `layout` `new` `on_change` `on_click` `selected_index` `vertical`。封装独有方法名 — |

## rating

原生路径 `elegant_ui::component::rating`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Rating` | `color` `disabled` `max` `new` `value` `with_size` | `on_click` | `Rating` 独立封装。原生独有方法名 `disabled` `on_click` `with_size`。封装独有方法名 `on_change` |

## resizable

原生路径 `elegant_ui::component::resizable`。

可用导出见上表，外部依赖的实现请查阅原模块。

## scroll

原生路径 `elegant_ui::component::scroll`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Scrollable` | `id` `scroll_bounce` | — | 使用模块路径 |
| `ScrollableElement` | `horizontal_scrollbar` `overflow_scrollbar` `overflow_x_scrollbar` `overflow_y_scrollbar` `scrollbar` `vertical_scrollbar` | — | 使用模块路径 |

## searchable_list

原生路径 `elegant_ui::component::searchable_list`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `SearchableGroup` | `item` `items` `new` | — | `SearchableGroup` 原类型 |
| `SearchableListDelegate` | `is_item_checked` `is_item_enabled` `item` `items_count` `perform_search` `position` `render_item` `render_section_header` `section` `sections_count` | `on_confirm` `on_will_change` | `SearchableListDelegate` 原类型 |
| `SearchableListItem` | `disabled` `display_title` `matches` `render` `render_highlighted` `title` `value` | — | `SearchableListItem` 原类型 |
| `SearchableListItemElement` | `check_icon` `checked` `new` | — | 使用模块路径 |
| `SearchableListState` | `add_selected_index` `focus_handle` `is_open` `new` `remove_selected_index` `selected_values` `selection` `set_selected_indices` | — | `SearchableListState` 独立封装。原生独有方法名 `add_selected_index` `focus_handle` `is_open` `new` `remove_selected_index` `selected_values` `selection` `set_selected_indices`。封装独有方法名 — |
| `SearchableVec` | `new` `push` | — | `SearchableVec` 原类型 |

## select

原生路径 `elegant_ui::component::select`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Caret` | `new` `text_color` | — | 使用模块路径 |
| `SearchableVec` | `new` `push` | — | `SearchableVec` 原类型 |
| `Select` | `accessibility_id` `accessibility_label` `appearance` `cleanable` `disabled` `empty` `highlight_matches` `icon` `id` `menu_max_h` `menu_width` `new` `placeholder` `scroll_bounce` `search_placeholder` `title_prefix` | — | `Select` 独立封装。原生独有方法名 `accessibility_label` `appearance` `cleanable` `disabled` `empty` `highlight_matches` `id` `scroll_bounce` `search_placeholder`。封装独有方法名 `compact` `item` `item_disabled` `items` `label` `on_change` `on_clear` `on_open_change` `selected` |
| `SelectDelegate` | `is_item_checked` `is_item_enabled` `item` `items_count` `perform_search` `position` `render_item` `render_section_header` `section` `sections_count` | `on_confirm` `on_will_change` | 使用模块路径 |
| `SelectGroup` | `item` `items` `new` | — | 使用模块路径 |
| `SelectItem` | `disabled` `display_title` `matches` `render` `render_highlighted` `title` `value` | — | 使用模块路径 |
| `SelectListItem` | `check_icon` `checked` `new` | — | 使用模块路径 |
| `SelectState` | `focus` `new` `searchable` `selected_index` `selected_value` `set_items` `set_selected_index` `set_selected_value` | — | 使用模块路径 |

## separator

原生路径 `elegant_ui::component::separator`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Separator` | `color` `dashed` `horizontal` `horizontal_dashed` `label` `vertical` `vertical_dashed` | — | `Separator` 原类型 |

## setting

原生路径 `elegant_ui::component::setting`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AnySettingField` | `as_any` `field_type` `is_resettable` `reset` `style` `type_id` `type_name` | — | 使用模块路径 |
| `RenderOptions` | `group_ix` `group_variant` `is_disabled` `item_ix` `layout` `new` `page_ix` `size` `with_disabled` `with_group_ix` `with_group_variant` `with_item_ix` `with_layout` `with_page_ix` `with_size` | — | 使用模块路径 |
| `SettingField` | `checkbox` `default_value` `dropdown` `element` `input` `number_input` `render` `scrollable_dropdown` `switch` | `on_reset` | `SettingField` 原类型 |
| `SettingFieldElement` | `render_field` | — | 使用模块路径 |
| `SettingGroup` | `description` `footer` `item` `items` `new` `title` `variant` | — | `SettingGroup` 原类型 |
| `SettingItem` | `description` `disabled` `id` `keywords` `layout` `new` `render` | `on_reset` | `SettingItem` 原类型 |
| `SettingPage` | `default_open` `description` `group` `groups` `header_style` `icon` `new` `resettable` `title` `title_suffix` | — | `SettingPage` 原类型 |
| `SettingSection` | `new` `page` `pages` | — | `SettingSection` 原类型 |
| `Settings` | `default_selected_index` `header_style` `new` `page` `pages` `searchable` `section` `sidebar_size_range` `sidebar_style` `sidebar_width` `state` `with_group_variant` | — | `Settings` 原类型 |
| `SettingsState` | `new` `query` `reveal_item` `selected_index` `set_query` `set_selected_index` | — | `SettingsState` 原类型 |

## sheet

原生路径 `elegant_ui::component::sheet`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Sheet` | `footer` `new` `overlay` `overlay_closable` `resizable` `size` `title` | `on_close` | `Sheet` 原类型 |

## shimmer

原生路径 `elegant_ui::component::shimmer`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `ShimmerStyle` | `duration` `highlight_color` `new` `once` `reverse` `spread` | — | `ShimmerStyle` 原类型 |
| `ShimmerText` | `duration` `highlight_color` `id` `new` `once` `reverse` `spread` `with_shimmer_style` | — | `ShimmerText` 原类型 |

## sidebar

原生路径 `elegant_ui::component::sidebar`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Sidebar` | `child` `children` `collapsed` `collapsible` `footer` `header` `new` `side` | — | `Sidebar` 独立封装。原生独有方法名 `child` `children` `collapsible` `side`。封装独有方法名 `item` `items` `on_change` `selected` `width` |
| `SidebarFooter` | `new` | — | 使用模块路径 |
| `SidebarGroup` | `child` `children` `new` `suffix` | — | 使用模块路径 |
| `SidebarHeader` | `new` | — | 使用模块路径 |
| `SidebarItem` | `render` | — | 使用模块路径 |
| `SidebarMenu` | `child` `children` `new` | — | 使用模块路径 |
| `SidebarMenuItem` | `accessibility_id` `accessibility_label` `active` `children` `click_to_open` `click_to_toggle` `collapsed` `context_menu` `default_open` `disable` `icon` `id` `label_style` `new` `suffix` | `on_click` | 使用模块路径 |
| `SidebarToggleButton` | `accessibility_id` `accessibility_label` `collapsed` `new` `side` | `on_click` | 使用模块路径 |

## skeleton

原生路径 `elegant_ui::component::skeleton`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Skeleton` | `new` `secondary` | — | `Skeleton` 独立封装。原生独有方法名 `secondary`。封装独有方法名 `avatar` `child` `lines` `loading` |

## slider

原生路径 `elegant_ui::component::slider`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Slider` | `accessibility_id` `accessibility_label` `disabled` `horizontal` `new` `reverse` `tab_index` `tab_stop` `vertical` | — | `Slider` 独立封装。原生独有方法名 `accessibility_label` `disabled`。封装独有方法名 `label` `on_change` `on_release` |

## speech

原生路径 `elegant_ui::component::speech`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `AudioFormat` | `channels` `new` `sample_rate` | — | `AudioFormat` 原类型 |
| `AudioInput` | `start` | — | `AudioInput` 原类型 |
| `AudioSink` | `error` `push` | — | `AudioSink` 原类型 |
| `RecognitionSession` | `finish` `push_audio` | — | `RecognitionSession` 原类型 |
| `SpeechButton` | `new` `show_when_unsupported` | — | `SpeechButton` 原类型 |
| `SpeechError` | `input` `recognizer` | — | `SpeechError` 原类型 |
| `SpeechIndicator` | `new` | — | `SpeechIndicator` 原类型 |
| `SpeechRecognizer` | `audio_format` `is_available` `start` | — | `SpeechRecognizer` 原类型 |
| `SpeechSink` | `error` `finish` `hypothesis` `phrase` `ready` | — | `SpeechSink` 原类型 |
| `SpeechState` | `cancel` `has_recognizer` `input` `is_available` `levels` `new` `recognizer` `start` `status` `stop` `stop_timeout` `system_fallback` `toggle` `transcript` | — | `SpeechState` 原类型 |
| `SpeechStatus` | `is_active` `is_capturing` | — | `SpeechStatus` 原类型 |
| `SpeechWaveform` | `liquid` `new` | — | `SpeechWaveform` 原类型 |

## spinner

原生路径 `elegant_ui::component::spinner`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Spinner` | `color` `ease` `icon` `new` | — | `Spinner` 独立封装。原生独有方法名 `ease` `icon`。封装独有方法名 `running` |

## status_bar

原生路径 `elegant_ui::component::status_bar`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `StatusBar` | `left` `new` `right` | — | `StatusBar` 原类型 |

## stepper

原生路径 `elegant_ui::component::stepper`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Stepper` | `disabled` `item` `items` `layout` `new` `selected_index` `text_center` `vertical` | `on_click` | `Stepper` 独立封装。原生独有方法名 `disabled` `item` `items` `layout` `on_click` `selected_index` `text_center` `vertical`。封装独有方法名 `set_disabled` `set_value` `step` `unit` `value` |
| `StepperItem` | `disabled` `icon` `new` | — | 使用模块路径 |

## switch

原生路径 `elegant_ui::component::switch`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Switch` | `accessibility_id` `accessibility_label` `checked` `color` `label` `label_side` `new` `tab_index` `tab_stop` `tooltip` `tooltip_show_delay` | `on_change` `on_click` | `Switch` 独立封装。原生独有方法名 `on_click`。封装独有方法名 `show_label` `track_focus` |

## tab

原生路径 `elegant_ui::component::tab`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Tab` | `aria_label` `disabled` `folder` `icon` `label` `new` `outline` `pill` `prefix` `segmented` `suffix` `underline` `with_variant` | `on_click` | `Tab` 原类型 |
| `TabBar` | `child` `children` `context_menu` `folder` `last_empty_space` `max_width` `menu` `new` `outline` `pill` `prefix` `segmented` `selected_index` `suffix` `track_scroll` `underline` `with_variant` | `on_click` `on_reorder` | `TabBar` 原类型 |

## table

原生路径 `elegant_ui::component::table`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Column` | `ascending` `descending` `fixed` `fixed_left` `fixed_right` `max_width` `min_width` `movable` `new` `p_0` `paddings` `resizable` `selectable` `sort` `sortable` `text_center` `text_right` `width` | — | `Column` 独立封装。原生独有方法名 `ascending` `descending` `fixed` `fixed_left` `fixed_right` `max_width` `min_width` `movable` `p_0` `paddings` `resizable` `selectable` `sort` `sortable` `text_center` `text_right` `width`。封装独有方法名 `heat_by` `opacity` `summary` |
| `ColumnGroup` | `new` | — | 使用模块路径 |
| `DataTable` | `accessibility_id` `accessibility_label` `bordered` `fixed_cols_border` `header_row_height` `new` `scroll_bounce` `scrollbar_mode` `scrollbar_visible` `stripe` | — | `DataTable` 原类型 |
| `Table` | `accessibility_id` `accessibility_label` `child` `children` `id` `new` | — | `DataTable` 独立封装。原生独有方法名 `accessibility_id` `accessibility_label` `child` `children` `id` `new`。封装独有方法名 — |
| `TableBody` | `child` `children` `new` | — | 使用模块路径 |
| `TableCaption` | `new` | — | 使用模块路径 |
| `TableCell` | `col_span` `new` `text_center` `text_right` | — | 使用模块路径 |
| `TableDelegate` | `cell_label` `cell_text` `column` `columns_count` `context_menu` `fit_column` `group_headers` `has_more` `load_more` `load_more_threshold` `loading` `move_column` `perform_multi_sort` `perform_sort` `render_empty` `render_group_th` `render_header` `render_last_empty_col` `render_loading` `render_td` `render_th` `render_tr` `row_key` `row_label` `rows_count` `th_bg` `visible_columns_changed` `visible_rows_changed` | — | `TableDelegate` 原类型 |
| `TableFooter` | `child` `children` `new` | — | 使用模块路径 |
| `TableHead` | `col_span` `new` `text_center` `text_right` | — | 使用模块路径 |
| `TableHeader` | `child` `children` `new` | — | 使用模块路径 |
| `TableRow` | `child` `children` `hover` `id` `new` | — | 使用模块路径 |
| `TableState` | `cell_selectable` `clear_selection` `col_movable` `col_resizable` `col_selectable` `col_width` `delegate` `delegate_mut` `dump` `dump_range` `fit_col` `frozen_row_count` `frozen_rows` `headers` `is_row_selected` `loop_selection` `multi_sort` `multiple` `new` `refresh` `refresh_header_layout` `right_clicked_cell` `right_clicked_row` `row_header` `row_selectable` `scroll_to_col` `scroll_to_row` `select_on_modifier_click` `selected_cell` `selected_col` `selected_row` `selected_row_count` `selected_rows` `selection` `selection_events` `set_frozen_rows` `set_right_clicked_row` `set_selected_cell` `set_selected_col` `set_selected_row` `set_selected_rows` `set_selection` `sortable` `visible_range` | — | `TableState` 原类型 |
| `TableVisibleRange` | `cols` `rows` | — | 使用模块路径 |

## tag

原生路径 `elegant_ui::component::tag`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Tag` | `color` `custom` `danger` `info` `new` `outline` `primary` `rounded` `rounded_full` `secondary` `success` `warning` `with_variant` | — | `Tag` 独立封装。原生独有方法名 `custom` `danger` `info` `primary` `secondary` `success` `warning` `with_variant`。封装独有方法名 `label` `on_remove` `variant` |

## text

原生路径 `elegant_ui::component::text`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `FrontmatterPlugin` | `new` | — | 使用模块路径 |
| `Text` | `style` | — | 使用模块路径 |
| `TextView` | `blockquote_style` `code_block_actions` `html` `image_source` `inline_code_style` `link` `link_tooltip` `list_style` `markdown` `markdown_block_parser` `markdown_block_renderer` `markdown_extensions` `markdown_mdx` `max_lines` `motion` `new` `plugin` `scrollable` `selectable` `selection_format` `stream_fade` `style` `table_actions` | `on_link_click` `on_link_hover` `on_reveal` `on_task_toggle` | `TextView` 独立封装。原生独有方法名 `blockquote_style` `code_block_actions` `image_source` `inline_code_style` `link` `link_tooltip` `list_style` `markdown_block_parser` `markdown_block_renderer` `markdown_extensions` `markdown_mdx` `max_lines` `motion` `on_link_hover` `on_reveal` `plugin` `selection_format` `style` `table_actions`。封装独有方法名 — |
| `TextViewPlugin` | `setup` | — | 使用模块路径 |
| `TextViewStyle` | `code_block` `heading_font_size` `inline_code` `paragraph_gap` `table` `table_cell` `table_head` | — | 使用模块路径 |

## theme

原生路径 `elegant_ui::component::theme`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `ActiveTheme` | `theme` | — | 使用模块路径 |
| `ColorName` | `all` `scale` | — | 使用模块路径 |
| `Colorize` | `apply` `darken` `divide` `hue` `invert` `invert_l` `lighten` `lightness` `mix` `mix_oklab` `opacity` `parse_hex` `saturation` `to_hex` | — | 使用模块路径 |
| `Theme` | `apply_config` `apply_semantic_config` `apply_semantic_config_str` `apply_semantic_tokens` `change` `color_tokens` `global` `global_mut` `input_background` `is_dark` `motion_tokens` `radius_2xl` `radius_3xl` `radius_4xl` `radius_full` `radius_tokens` `resolve_semantic_config` `semantic_tokens` `set_scrollbar_mode` `shadow_tokens` `spacing_tokens` `sync_base` `sync_scrollbar_appearance` `sync_system_appearance` `theme_name` `typography_tokens` `update` | — | 使用模块路径 |
| `ThemeColor` | `dark` `light` | — | 使用模块路径 |
| `ThemeMode` | `is_dark` `name` | — | 使用模块路径 |
| `ThemeRegistry` | `default_dark_theme` `default_light_theme` `default_themes` `failed_files` `global` `global_mut` `load_themes_from_str` `sorted_themes` `theme_path` `themes` `watch_dir` | — | 使用模块路径 |
| `ThemeToken` | `new` | — | 使用模块路径 |

## time_field

原生路径 `elegant_ui::component::time_field`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `TimeField` | `invalid` `new` | — | `TimeField` 独立封装。原生独有方法名 —。封装独有方法名 `on_change` |

## toolbar

原生路径 `elegant_ui::component::toolbar`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Toolbar` | `child` `children` `content` `contents` `disabled` `new` | — | `Toolbar` 原类型 |
| `ToolbarGroup` | `child` `children` `content` `label` `new` | — | `ToolbarGroup` 原类型 |

## tooltip

原生路径 `elegant_ui::component::tooltip`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Tooltip` | `action` `build` `element` `key_binding` `new` | — | `Tooltip` 原类型 |

## tree

原生路径 `elegant_ui::component::tree`。

| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |
| --- | --- | --- | --- |
| `Tree` | `context_menu` `new` `scroll_bounce` | — | `Tree` 独立封装。原生独有方法名 `context_menu` `scroll_bounce`。封装独有方法名 `on_change` `on_toggle` |
