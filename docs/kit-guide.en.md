# Integrating GPUI Kit controls

[中文](kit-guide.md) · [Topic map](kit-catalog.tsv) · [Component reference](components/README.md) · [Gallery](../GALLERY.en.md)

Prefix the paths in the map with `elegant_ui::`. Each row links a native Kit entry, the recommended SDK entry and an example. A short example name is a Gallery ID. A file path denotes a standalone program.

Run `cargo run --locked --example standard_controls` to try the [import review](../examples/standard_controls.rs). Scroll, preview a row and try both cancelling and confirming. Only in-memory data changes.

| Topic | Entry | Integration |
| --- | --- | --- |
| AlertDialog | `component::dialog::AlertDialog` | Open in a button callback. Commit in `on_ok` and return false to keep the dialog open after a validation error. |
| Table | `component::Table` | Compose small tables from headers, bodies, rows and cells. Use [DataTable](components/DataTable.md) for a large delegated dataset and [DataGrid](components/DataGrid.md) for editable cells. |
| Scrollable | `component::scroll::ScrollableElement` | Bound the container, let the body shrink, and call `overflow_y_scrollbar()`. A virtual list manages its own scroll position. |
| Icon | `elegant_ui::icon` | Choose a semantic color and a registered icon name. Give icon-only actions an accessible name. `kit::component::Icon` is also available. |
| Image | `kit::img` | Register assets, reserve dimensions and provide a fallback for missing images. |
| Root View | `kit::component::Root` | `ElegantApp` and `kit::open_window` install a root. In a low-level host install one root per window. |
| Focus Trap | `kit::component::FocusTrapElement` | Confine Tab to an open custom modal. Restore focus to its trigger when closed. Kit dialogs already manage focus. |
| Theme | `ThemeStyle` | Apply the window style at startup, read `Palette::current(cx)` during rendering and refresh after changes. See the [themed app](../examples/themed.rs). |

## Advanced use

- **Editor** shares one `EditorState` across editing, undo and search. Configure `set_search_regex` and `set_search_query`, then navigate with `next_search_match`. The [local provider tests](../tests/advanced/services.rs) cover signature help, rename, UTF-16 positions, cancellation and undo.
- **DataTable** enables range selection with `cell_selectable(true).multiple(true)`. Supply stable `row_key` values and return copyable text in `cell_text`. See the [file list](../examples/gallery/integrations.rs).
- **Calendar** uses a host-owned `CalendarState`. Render `Calendar::new(&state)` inline or use [DatePicker](components/DatePicker.md) for a trigger and popup.
- **Stepper** shows workflow steps through `StepIndicator` and `StepperItem` in the [export example](../examples/export_review.rs). Use [Stepper](components/Stepper.md) for numeric increments.

For keyboard, touch, screen reader and input method checks, run the [desktop test form](../examples/accessibility.rs).
