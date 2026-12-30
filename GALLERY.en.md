# Gallery example index

[中文](GALLERY.md) · [Using the Gallery](docs/gallery-guide.en.md) · [Component reference](docs/components/README.md)

Browse 14 categories, 216 examples and 143 searchable icon names. Several examples may demonstrate different uses of one control.

Run `cargo run --locked --example gallery`. Choose English in Settings, press `Ctrl+F` or `Ctrl+K` to search, then open a card for a live preview and the Rust source. Press `Esc` to dismiss a popup or return to the index.

See the [minimal application](examples/minimal.rs) for an independent view. Reports, system actions and device readings use demo data. Copy actions write to the clipboard.

## Common controls (12)

| Example | API | Try it |
| --- | --- | --- |
| [Breadcrumb](examples/gallery/general.rs#L25) | Breadcrumb | Follow a path and return to a parent folder. |
| [Link](examples/gallery/general.rs#L54) | Link | Open the in-app explanation. |
| [Separator](examples/gallery/general.rs#L77) | Separator | Compare horizontal and vertical dividers. |
| [Group box](examples/gallery/general.rs#L126) | GroupBox | Group related content under a heading. |
| [Description list](examples/gallery/general.rs#L154) | DescriptionList | Switch between horizontal and vertical field labels. |
| [Clipboard](examples/gallery/general.rs#L190) | Clipboard | Copy a value to the system clipboard. |
| [Hover card](examples/gallery/general.rs#L205) | HoverCard | Hover over a profile for more information. |
| [Status bar](examples/gallery/general.rs#L245) | StatusBar | Inspect the document state and toggle the connection. |
| [Live region](examples/gallery/general.rs#L278) | LiveRegion | Add a reminder to announce a change without moving focus. |
| [Rating](examples/gallery/general.rs#L298) | Rating | Preview a rating on hover and confirm with the keyboard or pointer. |
| [Content marker](examples/gallery/general.rs#L317) | Marker | Mark the boundary between old and new content. |
| [Shimmer text](examples/gallery/general.rs#L353) | ShimmerText | Play an animated highlight across a line of text. |

## Messaging (7)

| Example | API | Try it |
| --- | --- | --- |
| [Attachment](examples/gallery/communication.rs#L51) | Attachment | Preview an upload, failure and retry using local state. |
| [Chat bubble](examples/gallery/communication.rs#L97) | Bubble | Change the alignment of a conversation bubble. |
| [Message](examples/gallery/communication.rs#L131) | Message | Compose an author, avatar and body. |
| [Message history](examples/gallery/communication.rs#L178) | MessageScroller | Scroll the conversation and return to recent messages. |
| [Questionnaire](examples/gallery/communication.rs#L217) | Questionnaire | Choose answers and submit a short survey. |
| [Speech input](examples/gallery/communication.rs#L292) | SpeechButton | Try the simulated recognizer without using the microphone. |
| [System menu](examples/gallery/communication.rs#L329) | NativeMenu | Open a platform menu to change the sample sort order. |

## APIs & performance (10)

| Example | API | Try it |
| --- | --- | --- |
| [Control sizes](examples/gallery/api.rs#L57) | Control Size | Compare the same action at different sizes. |
| [Keyed selection](examples/gallery/api.rs#L88) | Keyed Select | Persist a selection using a stable key. |
| [Input events](examples/gallery/api.rs#L118) | Input Change | Inspect how editing changes the value. |
| [Loading button](examples/gallery/api.rs#L143) | Loading Button | Prevent duplicate activation while a task is pending. |
| [Menu](examples/gallery/api.rs#L170) | Menu | Open a menu and select a view. |
| [Window dialog](examples/gallery/api.rs#L187) | Dialog | Confirm or cancel an action in the current window. |
| [Window sheet](examples/gallery/api.rs#L211) | Dialog Sheet | Open and dismiss a sheet attached to the window. |
| [Notification action](examples/gallery/api.rs#L235) | Toast Action | Show a notification with an action. |
| [Dense plot](examples/gallery/api.rs#L251) | Dense Plot | Inspect ten thousand samples without drawing every vertex. |
| [Large grid](examples/gallery/api.rs#L288) | Virtual Grid | Scroll and sort a grid with twenty thousand records. |

## Advanced (20)

| Example | API | Try it |
| --- | --- | --- |
| [Dock panels](examples/gallery/advanced.rs#L130) | Dock | Open the workspace, rearrange tabs and restore the layout. |
| [Code editor](examples/gallery/advanced.rs#L167) | Editor | Edit Rust source in a window with line numbers and search. |
| [Code changes](examples/gallery/advanced.rs#L235) | Diff | Review added and removed lines in a patch. |
| [Command palette](examples/gallery/advanced.rs#L301) | Command | Filter commands. Move the highlight and press Enter to run one. |
| [Freeform grid](examples/gallery/advanced.rs#L395) | GridLayout | Move and resize tiles, then restore the initial arrangement. |
| [Rich text](examples/gallery/advanced.rs#L464) | TextView | Switch between Markdown and HTML and inspect text selection. |
| [Charts](examples/gallery/advanced.rs#L499) | Chart | Switch chart types and inspect the values. |
| [Carousel](examples/gallery/advanced.rs#L613) | Carousel | Move through the slides with the controls or keyboard. |
| [Tree select](examples/gallery/suite.rs#L105) | TreeSelect | Expand the hierarchy and choose a node. |
| [Cascader](examples/gallery/suite.rs#L125) | Cascader | Choose an item through a series of levels. |
| [Transfer list](examples/gallery/suite.rs#L159) | TransferList | Move selected items between two lists. |
| [Property grid](examples/gallery/suite.rs#L178) | PropertyGrid | Edit named properties in a group. |
| [Editable grid](examples/gallery/suite.rs#L201) | DataGrid | Edit a cell, then confirm or cancel the change. |
| [Date and time](examples/gallery/suite.rs#L215) | DateTimePicker | Choose a date and a time down to the minute. |
| [Input mask](examples/gallery/suite.rs#L235) | MaskedInput | Enter a code that follows the displayed format. |
| [Drop zone](examples/gallery/suite.rs#L246) | FileDropZone | Drop files into the zone and inspect the selection. |
| [Number input](examples/gallery/suite.rs#L283) | NumberInput | Use arrows or type a bounded decimal value. |
| [Autocomplete](examples/gallery/suite.rs#L295) | AutoComplete | Type to filter suggestions and confirm a match. |
| [Guided tour](examples/gallery/suite.rs#L333) | Tour | Follow the highlighted steps or dismiss the tour. |
| [Event timeline](examples/gallery/suite.rs#L364) | Timeline | Expand an event to inspect its details. |

## Basics (16)

| Example | API | Try it |
| --- | --- | --- |
| [Button](examples/gallery/samples.rs#L1761) | Button | Trigger an action with a primary or standard button. |
| [Avatar](examples/gallery/controls.rs#L117) | Avatar | See how a name or status appears when a photo is missing. |
| [Split button](examples/gallery/controls.rs#L190) | DropdownButton | Choose an export format and activate the primary action. |
| [Label](examples/gallery/essentials.rs#L242) | Label | Compare plain, masked and selectable text. |
| [Tag](examples/gallery/essentials.rs#L428) | Tag | Compare status colors and remove a tag. |
| [Icon buttons](examples/gallery/samples.rs#L1918) | Icon Button | Inspect tooltips and accessible names on icon-only actions. |
| [Keycaps](examples/gallery/samples.rs#L1951) | Keycaps | Display shortcuts using platform-specific key names. |
| [Inline shortcuts](examples/gallery/samples.rs#L2044) | Inline Text | Display key combinations within an instruction. |
| [Button styles](examples/gallery/inputs.rs#L60) | Tone | Compare standard, primary, destructive and transparent styles. |
| [Compact button](examples/gallery/inputs.rs#L87) | Small Button | Check a small action alongside normal controls. |
| [Disabled control](examples/gallery/inputs.rs#L131) | Disabled | Verify a disabled action does not submit. |
| [Text scaling](examples/gallery/more.rs#L541) | Type Scale | Inspect the layout at different text sizes. |
| [Toolbar groups](examples/gallery/integrations.rs#L562) | Toolbar | Activate related text formatting actions. |
| [Button group](examples/gallery/families.rs#L112) | ButtonGroup | Choose a text alignment. |
| [Toggle button](examples/gallery/families.rs#L150) | Toggle | Pin or unpin an item. |
| [Toggle group](examples/gallery/families.rs#L165) | ToggleGroup | Choose any combination of text styles. |

## Forms (30)

| Example | API | Try it |
| --- | --- | --- |
| [Switch](examples/gallery/samples.rs#L1786) | Switch | Toggle a setting and read the new value. |
| [Text input](examples/gallery/samples.rs#L1826) | Input | Type a name, then clear the value. |
| [Search field](examples/gallery/api.rs#L322) | SearchField | Filter files as you type and clear the query to show every result. |
| [Time field](examples/gallery/controls.rs#L214) | TimeField | Select a time segment and adjust it using the keyboard. |
| [Checkbox](examples/gallery/essentials.rs#L73) | Checkbox | Change a checked or mixed value. |
| [Radio buttons](examples/gallery/essentials.rs#L109) | Radio | Choose a density with the arrow keys. Disabled options are skipped. |
| [Slider](examples/gallery/essentials.rs#L137) | Slider | Drag the thumb or use the keyboard to change volume. |
| [Combo box](examples/gallery/essentials.rs#L160) | Combobox | Search for a city and select or clear an option. |
| [Multiline input](examples/gallery/essentials.rs#L172) | Textarea | Write a note and check the character count. |
| [Form](examples/gallery/essentials.rs#L200) | Form | Submit an empty name to see validation, then correct it and save. |
| [Select](examples/gallery/samples.rs#L1903) | Select | Choose a format using the pointer or arrow keys. Escape cancels. |
| [Setting card](examples/gallery/samples.rs#L2099) | Setting Card | Toggle a preference with an icon, title and description. |
| [Compact select](examples/gallery/samples.rs#L2119) | Compact Select | Choose a value from a compact menu. |
| [Toggle](examples/gallery/inputs.rs#L157) | Switch · Label | Change a Boolean value and inspect the visual feedback. |
| [Numeric stepper](examples/gallery/inputs.rs#L169) | Stepper | Increase or decrease a bounded value. |
| [Shortcut recorder](examples/gallery/inputs.rs#L173) | Shortcut Recorder | Record a key combination and clear it. |
| [Overridden setting](examples/gallery/inputs.rs#L182) | Superseded Select | Keep a manual choice while a system preference takes precedence. |
| [Dynamic options](examples/gallery/inputs.rs#L209) | Relisted Select | Change the available options without losing a valid selection. |
| [Password input](examples/gallery/inputs.rs#L261) | Masked Input | Show or conceal the current value. |
| [Date picker](examples/gallery/patterns.rs#L180) | Date Picker | Pick or clear a calendar date. |
| [Date range](examples/gallery/patterns.rs#L193) | Date Range | Choose a start and end date. |
| [Color picker](examples/gallery/patterns.rs#L206) | Color Picker | Select a color and preview the new swatch. |
| [Font chooser](examples/gallery/dialogs.rs#L50) | Font Chooser | Select and preview an interface font. |
| [Calendar](examples/gallery/integrations.rs#L46) | Calendar | Open the calendar and pick a day. |
| [Input group](examples/gallery/families.rs#L191) | InputGroup | Edit a field with a prefix and a clear action. |
| [One-time code](examples/gallery/families.rs#L226) | OtpInput | Enter digits into grouped fields. |
| [Vertical slider](examples/gallery/families.rs#L263) | Vertical Slider | Adjust a reversed vertical scale. |
| [Validated interval](examples/gallery/families.rs#L327) | TextField · Prefix & Suffix | Enter an integer from 1 to 60 and correct invalid input. |
| [Searchable formats](examples/gallery/families.rs#L362) | Select · Disabled Options | Search export formats and skip unavailable options. |
| [Sync switch](examples/gallery/families.rs#L411) | Switch · Label Side | Toggle a setting with a custom color and label placement. |

## Navigation & layout (13)

| Example | API | Try it |
| --- | --- | --- |
| [Segmented control](examples/gallery/samples.rs#L1812) | Segments | Choose one period and move the selection with the arrow keys. |
| [Accordion](examples/gallery/controls.rs#L90) | Accordion | Expand sections and try single and multiple selection. |
| [Pagination](examples/gallery/controls.rs#L154) | Pagination | Move between pages and inspect the first and last page states. |
| [Sidebar](examples/gallery/controls.rs#L325) | Sidebar | Navigate between sections and expand a group. |
| [Resizable panes](examples/gallery/controls.rs#L389) | Resizable | Drag the divider and check the minimum pane size. |
| [Tabs](examples/gallery/samples.rs#L2021) | Navigation | Switch between views without losing the current selection. |
| [Collapsible content](examples/gallery/samples.rs#L2130) | Folding | Show or hide details without leaving the current view. |
| [Section navigation](examples/gallery/patterns.rs#L142) | Section Rail | Jump between sections and follow the current scroll position. |
| [Navigation rail](examples/gallery/patterns.rs#L247) | Side Navigation | Choose a category and inspect the active indicator. |
| [Action toolbar](examples/gallery/patterns.rs#L292) | Toolbar | Try grouped commands and inspect their state. |
| [Window title bar](examples/gallery/patterns.rs#L386) | Caption | Open a separate window to try the window presets. |
| [Collapsible section](examples/gallery/integrations.rs#L74) | Collapsible | Show or hide optional information. |
| [Tab bar](examples/gallery/integrations.rs#L398) | TabBar | Select, close and rearrange tabs. |

## Status & feedback (17)

| Example | API | Try it |
| --- | --- | --- |
| [Status pill](examples/gallery/samples.rs#L1839) | State Pill | Compare normal, warning and pending indicators. |
| [Empty state](examples/gallery/controls.rs#L244) | Empty | Show a message and the next available action when there is no data. |
| [Skeleton](examples/gallery/controls.rs#L279) | Skeleton | Switch from loading placeholders to content. |
| [Badge](examples/gallery/essentials.rs#L265) | Badge | Inspect counts, overflow and notification indicators. |
| [Alert](examples/gallery/essentials.rs#L297) | Alert | Compare severity levels and dismiss the message. |
| [Progress bar](examples/gallery/essentials.rs#L329) | Progress | Change the progress value and preview an indeterminate state. |
| [Toast](examples/gallery/samples.rs#L1965) | Toast | Show a short notification in the current window. |
| [Dialog](examples/gallery/samples.rs#L1989) | Dialog | Confirm or cancel an action and verify focus returns to the trigger. |
| [Tooltip](examples/gallery/samples.rs#L2010) | Tooltip | Hover over the control to reveal a short hint. |
| [Loading indicator](examples/gallery/samples.rs#L2059) | Spinner | Compare running and paused activity indicators. |
| [Multiline hint](examples/gallery/inputs.rs#L293) | Wrapping Tooltip | Inspect a long hint in a narrow area. |
| [Action toast](examples/gallery/inputs.rs#L310) | Action Toast | Use an action inside a temporary notification. |
| [Status indicator](examples/gallery/inputs.rs#L331) | State Pill | Observe how the label and color change together. |
| [Locate a setting](examples/gallery/inputs.rs#L349) | Setting Highlight | Highlight a setting to draw attention to it. |
| [Notification](examples/gallery/integrations.rs#L91) | Notification | Send a notification within the app. |
| [Rich tooltip](examples/gallery/integrations.rs#L605) | Tooltip | Hover over the trigger to see formatted help. |
| [Circular progress](examples/gallery/families.rs#L294) | ProgressCircle | Switch between progress and loading indicators. |

## Charts & time (18)

| Example | API | Try it |
| --- | --- | --- |
| [Time plot](examples/gallery/samples.rs#L1865) | TimePlot | Inspect a time series and compare values under the pointer. |
| [Progress tile](examples/gallery/samples.rs#L2168) | Gauge | Change the completion percentage and compare the transitions. |
| [Treemap](examples/gallery/samples.rs#L2197) | Treemap | Select rectangles sized by their values. |
| [Plot legend](examples/gallery/plots.rs#L48) | Legend | Toggle a series from its legend. |
| [Hover readout](examples/gallery/plots.rs#L83) | Readout | Move over the chart to inspect individual samples. |
| [Missing data](examples/gallery/plots.rs#L93) | Hatch | Inspect a gap in a series without interpolating across it. |
| [Stepped line](examples/gallery/plots.rs#L110) | Step Chart | Display discrete changes as steps. |
| [Range brush](examples/gallery/plots.rs#L162) | Range Brush | Drag the brush to select a time interval. |
| [Rate scale](examples/gallery/plots.rs#L250) | Rate Scale | Change units on a rate axis. |
| [Metric summary](examples/gallery/plots.rs#L278) | Vital | Inspect a value with a compact trend chart. |
| [Background rendering](examples/gallery/plots.rs#L300) | Prepared Series | Prepare chart samples away from the UI thread. |
| [Composition bar](examples/gallery/monitors.rs#L154) | Composition | Compare the share of each category. |
| [Plot grid](examples/gallery/more.rs#L92) | Plot Grid | Compare multiple time series in a responsive grid. |
| [Plot labels](examples/gallery/more.rs#L125) | Core Caption | Toggle the captions on a set of charts. |
| [Activity heatmap](examples/gallery/more.rs#L175) | Activity Map | Explore activity over time using color intensity. |
| [History buckets](examples/gallery/more.rs#L298) | History Series | Group recorded values into time buckets. |
| [Time presets](examples/gallery/more.rs#L577) | Range Presets | Choose a preset interval. |
| [Plot primitives](examples/gallery/integrations.rs#L132) | Plot | Draw a custom series and change its data. |

## Menus & overlays (10)

| Example | API | Try it |
| --- | --- | --- |
| [Popover](examples/gallery/essentials.rs#L390) | Popover | Open supporting information and dismiss it with Escape. |
| [Action menu](examples/gallery/layers.rs#L18) | Menu | Choose an available item and skip disabled actions. |
| [Nested menu](examples/gallery/layers.rs#L46) | Submenu | Open the export submenu and choose an image format. |
| [Tabbed submenu](examples/gallery/layers.rs#L78) | Tabbed Menu | Switch between layout and sorting options. |
| [Context menu](examples/gallery/layers.rs#L116) | Context Menu | Right-click the target to open contextual actions. |
| [Modal panel](examples/gallery/layers.rs#L159) | Modal | Check focus traversal, confirmation and cancellation. |
| [Sheet](examples/gallery/layers.rs#L199) | Sheet | Open the side pane and dismiss it. |
| [Scrim transition](examples/gallery/layers.rs#L239) | Scrim | Press Escape as the overlay opens to reverse the animation. |
| [Sheet placement](examples/gallery/integrations.rs#L342) | Sheet | Choose which side to open and drag the edge to resize. |
| [Export details](examples/gallery/families.rs#L393) | Popover · Dismissal | Open the description and press Escape to close it. |

## Tables & lists (16)

| Example | API | Try it |
| --- | --- | --- |
| [Tree](examples/gallery/controls.rs#L438) | Tree | Expand folders and select a document. |
| [Searchable list](examples/gallery/controls.rs#L448) | List | Search by project or type and select a row. |
| [Virtual list](examples/gallery/controls.rs#L476) | VirtualList | Scroll 10,000 rows or jump to either end of the list. |
| [Metrics table](examples/gallery/samples.rs#L2224) | Metric Table | Select a folder and change the sort order. |
| [Column resizing](examples/gallery/tables.rs#L135) | Resize Column | Drag a header divider to resize a column. |
| [Hierarchical table](examples/gallery/tables.rs#L139) | Tree Grid | Expand a row to inspect child records. |
| [Grouped rows](examples/gallery/tables.rs#L143) | Group Row | Expand a group and compare its child records. |
| [Pinned column](examples/gallery/tables.rs#L147) | Pinned Column | Scroll horizontally while the first column stays visible. |
| [Column settings](examples/gallery/tables.rs#L156) | Column Manager | Change column visibility and order. |
| [Column filters](examples/gallery/tables.rs#L187) | Column Filter | Enter a query and inspect the filtered rows. |
| [Multiple selection](examples/gallery/tables.rs#L218) | Multi Select | Select several rows with the keyboard or pointer. |
| [Copy table](examples/gallery/tables.rs#L240) | Copy TSV | Copy visible rows in a spreadsheet-friendly format. |
| [Heatmap cells](examples/gallery/tables.rs#L275) | Heat Cell | Compare background intensity across numeric values. |
| [Stable sorting](examples/gallery/more.rs#L474) | Held Order | Keep the current order while interacting with changing values. |
| [Grouped search](examples/gallery/integrations.rs#L249) | SearchableList | Filter results across sections and confirm a choice. |
| [Data table](examples/gallery/integrations.rs#L528) | DataTable | Inspect sortable columns and row selection. |

## Motion & gestures (15)

| Example | API | Try it |
| --- | --- | --- |
| [Favorite animation](examples/gallery/inputs.rs#L371) | Star Burst | Toggle the star and inspect the burst animation. |
| [Icon transition](examples/gallery/inputs.rs#L393) | Icon Motion | Switch between two icons on the same button. |
| [Reorder list](examples/gallery/inputs.rs#L408) | Reorder | Drag a row or use the move buttons to change the order. |
| [Wrapping reorder](examples/gallery/inputs.rs#L415) | Flow Lines | Rearrange items across multiple lines. |
| [Elastic scroll](examples/gallery/inputs.rs#L422) | Scroll Bounce | Scroll past a boundary and observe the return motion. |
| [Scrollbar](examples/gallery/inputs.rs#L445) | Scrollbar | Scroll a long list and drag its thumb. |
| [Split divider](examples/gallery/inputs.rs#L465) | Divider | Adjust the width allocated to each pane. |
| [Animated scale](examples/gallery/plots.rs#L127) | Rescale | Change the upper limit and inspect the vertical transition. |
| [Timeline zoom](examples/gallery/plots.rs#L208) | Zoom | Change the visible interval and inspect the transition. |
| [Page slide](examples/gallery/patterns.rs#L214) | Page Slide | Switch pages and observe the direction of the transition. |
| [Staggered expansion](examples/gallery/patterns.rs#L332) | Stagger | Expand or collapse several settings in sequence. |
| [Layer fade](examples/gallery/more.rs#L147) | Kernel Fade | Change the visibility of a secondary series. |
| [Continuous sampling](examples/gallery/more.rs#L219) | Live Clock | Observe a rolling time series and its frame rate. |
| [Follow latest](examples/gallery/more.rs#L267) | Reveal | Move the viewport as new samples arrive. |
| [Range crossfade](examples/gallery/more.rs#L614) | Crossfade | Compare animated changes between time ranges. |

## Patterns (20)

| Example | API | Try it |
| --- | --- | --- |
| [Welcome tour](examples/gallery/patterns.rs#L63) | Onboarding | Follow a short introduction to the component gallery. |
| [Core picker](examples/gallery/patterns.rs#L112) | Core Picker | Choose a subset of processor cores using sample data. |
| [Rule editor](examples/gallery/patterns.rs#L127) | Rule Editor | Create a rule and review the resulting conditions. |
| [Detail row](examples/gallery/patterns.rs#L269) | Detail | Expand a document row for additional information. |
| [Window material](examples/gallery/patterns.rs#L373) | Window Material | Toggle the native backdrop. Choose the material in Settings. |
| [Watchlist](examples/gallery/more.rs#L411) | Featured | Keep selected records available for quick access. |
| [Watch state](examples/gallery/more.rs#L506) | Watch Status | Follow selected records across updates. |
| [System accent](examples/gallery/more.rs#L529) | System Accent | Preview the system accent and the theme fallback. |
| [Property inspector](examples/gallery/more.rs#L652) | Inspector | Review the properties of a selected item. |
| [Diagnostic summary](examples/gallery/more.rs#L724) | Support Report | Inspect a simulated report. |
| [Release notes](examples/gallery/more.rs#L762) | Release Notes | Browse a summary of changes. |
| [Action results](examples/gallery/more.rs#L826) | Outcomes | Inspect successful, pending and unsuccessful actions. |
| [Task form](examples/gallery/dialogs.rs#L69) | Task Form | Edit the details of a simulated task. |
| [File usage](examples/gallery/dialogs.rs#L81) | Lock Report | Review a sample list of files in use. |
| [Tray visibility](examples/gallery/dialogs.rs#L126) | Tray Visibility | Review the consequences of hiding a tray icon. |
| [Close behavior](examples/gallery/dialogs.rs#L170) | Close Prompt | Choose what closing the example window should do. |
| [Cleanup options](examples/gallery/dialogs.rs#L219) | Cleanup | Select items and review the simulated cleanup. |
| [Support report](examples/gallery/dialogs.rs#L263) | Report Preview | Review a sample support report before copying. |
| [Property sheet](examples/gallery/dialogs.rs#L312) | Property Sheet | Switch between groups of settings. |
| [Settings page](examples/gallery/integrations.rs#L278) | Settings | Search settings and update a switch or checkbox. |

## Monitoring (12)

| Example | API | Try it |
| --- | --- | --- |
| [Taskbar layout](examples/gallery/monitors.rs#L48) | Taskbar Strip | Preview a narrow strip of sample metrics. |
| [Metric matrix](examples/gallery/monitors.rs#L67) | Matrix | Compare several readings in a compact layout. |
| [Device list](examples/gallery/monitors.rs#L84) | Device Rail | Inspect sample devices and their readings. |
| [Threshold alert](examples/gallery/monitors.rs#L105) | Threshold | See how a warning is displayed when a value crosses a limit. |
| [Alert settings](examples/gallery/monitors.rs#L133) | Threshold Editor | Edit the threshold used for a sample alert. |
| [Desktop background](examples/gallery/monitors.rs#L189) | Backdrop | Preview a widget over a simulated desktop. |
| [Monitor layout](examples/gallery/monitors.rs#L216) | Monitor Editor | Arrange the fields in a monitoring panel. |
| [Tray popup](examples/gallery/monitors.rs#L237) | Tray Panel | Preview a tray layout inside the app. |
| [Floating window](examples/gallery/monitors.rs#L351) | Floating Monitor | Open the compact metrics window and inspect its layout. |
| [Byte units](examples/gallery/more.rs#L336) | Byte Unit | Switch between units for a byte quantity. |
| [Value formatting](examples/gallery/more.rs#L357) | Value Format | Compare precision and display units. |
| [Rolling average](examples/gallery/more.rs#L387) | Recent Average | Smooth short-term changes with a moving average. |
