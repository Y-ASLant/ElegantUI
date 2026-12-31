# Using the Gallery

[中文](gallery-guide.md) · [Example index](../GALLERY.en.md) · [Component reference](components/README.md) · [Kit integration](kit-guide.en.md)

Run `mise gallery` or `cargo gallery` from a [source checkout](https://github.com/Y-ASLant/ElegantUI). The Gallery is a separate workspace application. In **设置 → 语言**, select **English**. Use `Ctrl+,` for Settings and `Ctrl+F` or `Ctrl+K` to search. On macOS use Command. Search accepts Chinese and English names as well as the Rust API name.

## Configure and reuse a control

1. Open a card and choose **Configure**. **Common** covers the most frequent settings. **Basics**, **Appearance** and **Behavior** list individual methods. The inspector shows argument types, the reset value, constraints and relevant features.
2. For a form, list, command palette, breadcrumb, accordion or radio control, choose the parent or child type. Repeated children use separate keys. Change a single item and check that the other items retain their settings.
3. For `Select`, open **Options** to add, reorder, disable or remove entries. Use stable keys. Duplicate keys and malformed values leave the last valid preview and export intact.
4. In **Events** and **Code**, use **Copy integration example** for a typed Rust function. The host owns event handlers, entities, validation and custom rendering. Replace the example action with business logic. The Gallery does not evaluate typed Rust.
5. Choose **Component**, **Program** or **Cargo** in the code toolbar. A component embeds into an existing view. Give sibling instances unique IDs. A program can be used as `src/main.rs`. Adjust the local dependency path. Standalone examples use `elegant-ui`. For examples marked as requiring the local Gallery, copy the complete program and point its `elegant-ui-gallery` dependency at the checkout’s `gallery` directory. The original source uses demo state.
6. For boolean and enum options, **Use example** removes the override. Choosing `false` explicitly writes it to the exported code. **Reset field** restores the active parameter. **Reset** restores the complete example. Simulation and outer layout never change copied component code. A real disabled or loading property is retained. The program includes the configured layout.

For stateful snippets, use `sample(w, cx)` for a single instance. In a loop, use `sample_with_id(key, cx)` with a stable record key. The builder runs inside the parent ID scope. Keep the input entity in your model when a draft must survive unmounting.

Editing a preset label and changing the display language keeps the user's wording. Localized demo datasets are initialized on demand and retained per language during the session. Closing the inspector discards its edits. Developer mode adds a 40-entry event log, cleared when the inspector closes or developer mode is disabled. Event documentation is always available.

## Check an interaction

| Control | Try | Expected result |
| --- | --- | --- |
| Button | Simulate focus and loading, then enable real loading | Only the real property appears in copied code |
| Select | Disable a row, move with arrows, press Escape, then confirm another row | The cursor skips the disabled row. Escape preserves the old key. Confirm commits once |
| FormField | Change the description and required marker | The form keeps its layout. The host validates submission |
| ListItem | Edit a suffix on one row and reset that row | Other rows and the parent retain their settings |

See the [coverage report](inspector-coverage.md) for the distinction between panel editors, size shortcuts, host integration and runtime operations. `mise dx` checks the indexes, both languages, parameter metadata and exported programs in a separate application.

## Preferences

Settings include color mode, window material, typography, frame rate and animation playback. Solid is the default material. The card preset leaves the content backdrop clear by default. Run `mise gallery -- --defaults` to skip personal preferences. To inspect English output without saving settings, use `cargo run --locked -p elegant-ui-gallery --features ui-tests -- --defaults --english`.

Preferences are stored under `%APPDATA%\ElegantUI` on Windows, `~/Library/Application Support/ElegantUI` on macOS, and `$XDG_CONFIG_HOME/ElegantUI` on Linux, falling back to `~/.config/ElegantUI`. The file is `gallery.json`.
