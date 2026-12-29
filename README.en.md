# ElegantUI

Fluent-style forms, navigation, overlays, tables and charts for Rust desktop apps built with GPUI Kit.

[中文](README.md) · [Components](docs/components/README.md) · [API guide](API.md) · [Examples](GALLERY.md) · [Changelog](CHANGELOG.md)

## Quick start

Use stable Rust and run either command from the repository root. Windows requires MSVC and the Windows SDK.

```sh
cargo run --locked --example minimal
cargo run --locked --release --example gallery
```

The [minimal app](examples/minimal.rs) shows a form and a notification. In the Chinese-language Gallery, press `Ctrl+F` to search, click a card title, then choose **配置组件** to customize it and **复制代码** to copy the program. See the [Gallery guide](docs/gallery-guide.md).

To create a project, run `cargo new-ui my-app settings`, then `cargo run --manifest-path my-app/Cargo.toml`. Other templates include [themed](examples/themed.rs) and [workbench](examples/workbench.rs).

## Add to an existing project

For an app next to the ElegantUI checkout, add this dependency to the app’s `Cargo.toml`.

```toml
[dependencies]
elegant-ui = { path = "../ElegantUI" }
```

Once `0.1.0` is on crates.io, use `cargo add elegant-ui@0.1.0` or `elegant-ui = "0.1.0"`. Set `default-features = false` to omit syntax highlighting. See [Cargo features](API.md#功能开关).

## Use a component

Follow the [minimal app](examples/minimal.rs) for window setup. Import `use elegant_ui::prelude::*;` and add this switch to your view’s `render` method. The view stores `enabled` as a `bool`.

```rust
Switch::new("alerts")
    .label("Allow notifications")
    .checked(self.enabled)
    .on_change(cx.listener(|view, next: &bool, _, cx| {
        view.enabled = *next;
        cx.notify();
    }))
```

[Fluent design](DESIGN.md) · [GPUI Kit comparison](GPUI_KIT.md) · [Performance](PERFORMANCE.md) · [MIT license](LICENSE) · [Notices](NOTICE.md)
