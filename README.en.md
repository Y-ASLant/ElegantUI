# ElegantUI

[中文](README.md) · [Component reference](docs/components/README.md) · [Interactive examples](GALLERY.md) · [Fluent design guidelines (中文)](DESIGN.md) · [State matrix](VISUAL.md#控件状态矩阵)

ElegantUI is a Fluent-style component library for Rust desktop apps. It uses GPUI Kit 1.2.0 and resolves all dependencies from crates.io.

## Install in an application

Once version 0.1.0 is published on crates.io, run `cargo add elegant-ui@0.1.0` or add this entry to your application's `Cargo.toml`.

```toml
[dependencies]
elegant-ui = "0.1.0"
```

Use `elegant_ui::prelude::*` in Rust. To omit syntax highlighting, use `elegant-ui = { version = "0.1.0", default-features = false }`. See the [changelog and migration notes](CHANGELOG.md) for the transition from a local checkout.

## Start a project

Use `elegant_ui::component::Button` for the Fluent control or `elegant_ui::component::button::Button` for the original Kit builder. The [module and method inventory](docs/kit-parity.md) compares both paths against the locked GPUI Kit dependency.

Use a stable Rust toolchain with the native development libraries required by GPUI. On Windows use MSVC and the Windows SDK. On macOS use Xcode. For Linux see the dependency list in the repository CI workflow.

Run these commands from the checkout. The generator creates a **new** directory and refuses to overwrite an existing project. The generated manifest refers to the local checkout. Adjust the dependency path if you move it.

```sh
cargo new-ui my-workspace workbench
cargo run --manifest-path my-workspace/Cargo.toml
```

| Template | Working example |
| --- | --- |
| `settings` | [Controlled form, input state and toast](examples/minimal.rs) |
| `themed` | [Light and dark themes, density and accent colors](examples/themed.rs) |
| `workbench` | [Navigation, asynchronous search and editable data](examples/workbench.rs) |

For a sibling checkout add the dependency directly.

```toml
[dependencies]
elegant-ui = { path = "../ElegantUI", default-features = false }
```

## Build a view

Import `elegant_ui::prelude::*`. Use `kit::application().with_assets(Assets)` and call `elegant_ui::init(cx)` once. Inside `kit::open_window`, call `elegant_ui::theme::follow_system(window, cx).detach()` and create your view. See the [minimal app](examples/minimal.rs) for the full window lifecycle.

```rust
use elegant_ui::prelude::*;

struct Preferences { enabled: bool }

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Switch::new("notifications")
            .label("Notifications")
            .checked(self.enabled)
            .on_change(cx.listener(|view, value: &bool, _, cx| {
                view.enabled = *value;
                cx.notify();
            }))
    }
}
```

Keep an ID stable for the lifetime of each control. Store long-lived text, date, tree and grid state in entities. Controlled callbacks request changes. Update the host value and call `cx.notify()` to render the result. Use `on_confirm` for accepting a suggestion and `on_change` for edits.

## Explore the Gallery

Run `cargo gallery --release` to evaluate animation and scrolling. With Mise installed, `mise build` builds the library and Gallery in release mode, and `mise gallery` builds and launches the Gallery. Use `mise dev` for a debug session and `mise tasks` to list all tasks.

Use Ctrl+F or Ctrl+K to search, Ctrl+, for preferences, and Escape to dismiss overlays. On macOS use Command. The Gallery shell is in Chinese. The reusable controls have English and Simplified Chinese strings selectable with `elegant_ui::set_locale`.

Click a card title and choose **配置组件** to preview changes to the component and its Rust code. **重置** restores the defaults. **返回原示例** discards the edits. Enable **设置 → 开发工具 → 开发者模式** to see the last 40 events under **事件**. Turning developer mode off or leaving the editor clears the log.

Choose **复制代码** to copy the Rust program and paste it into a new project's `src/main.rs`. When it refers to `elegant_ui::showcase`, enable the optional `showcase` feature to supply the demo models. Do not include it in production unless you need the sample host.

The Gallery includes 216 interactive entries across 14 categories. Use the [reference index](docs/components/README.md) to find the exact public type, builder signatures and callbacks. Run `cargo doc --locked --lib --no-deps --open` for complete Rustdoc, including trait implementations.

## Features and runtime

- `syntax-highlighting` is enabled by default. Disable default features to omit the syntax engine.
- `models` enables application-specific demo models. General components work without it.
- `showcase` enables the optional example host and includes `models`.
- `ui-tests` enables virtual GPUI windows and the native audit commands.
- `cargo gallery` runs the Gallery with whole-surface transitions and spring scrolling. Windows also supports automatic device selection, explicit adapters and software rendering.

Gallery follows the system appearance by default. On Windows, choose Solid, Mica, Mica Alt or Acrylic under Appearance. High contrast and custom background colors take precedence over translucent materials.

The [window frame](API.md#窗口外观) offers Card (default), Separated and Integrated. Each preset uses a 36 px caption by default. Appearance changes apply immediately and persist across restarts. Override the caption, navigation and workspace independently. Search lives in the page toolbar below the caption. The optional split detail view places the preview and Rust code side by side when space permits.

Use `ThemeStyle` and `FluentTokens` for geometry, surface colors and typography. Use `MotionPreferences` to adjust icon animation, wheel scrolling and chart refresh. `set_reduce_motion` takes priority. The [animation lab](examples/gallery/lab.rs) supports stepping, pausing and inspecting a composed motion track.

Gallery follows the current display refresh rate for animations. Under Animation, choose Auto, Power saver (30 FPS), Balanced (60 FPS), Smooth (120 FPS) or a custom ceiling from 10 to 1000 FPS. Charts can request a lower 60 FPS ceiling. The sidebar reports draw rate, average CPU frame work and estimated missed animation slots. It goes idle without requesting frames.

## Check a checkout

```sh
cargo test --locked --all-features --all-targets
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo run --locked --features ui-tests --example gallery -- --motion-tour
cargo run --locked --features ui-tests --example gallery -- --inspect-tour
cargo run --locked --features ui-tests --example gallery -- --check-snapshots
cargo run --release --locked --features ui-tests --example gallery -- --check-frames
```

The last four commands need a graphical desktop. They isolate the run from the user's preferences. The screenshot baselines cover two color schemes and four simulated scale factors. A native display change or a screen reader still requires verification on the target OS.

Licensed under [MIT](LICENSE). See the [notices](NOTICE.md) for source and attribution.
