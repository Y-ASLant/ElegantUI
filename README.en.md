# ElegantUI

Fluent-style forms, navigation, overlays, tables and charts for Rust desktop apps built with GPUI Kit.

[中文](README.md) · [Choose by task](docs/tasks.md) · [Components](docs/components/README.md) · [Kit integration](docs/kit-guide.en.md) · [Examples](GALLERY.en.md) · [Changelog](CHANGELOG.md)

Build a [searchable offline reference](docs/maintenance.md#离线查阅--offline-reference) for a specific checkout. See [versions and feedback](docs/maintenance.md) for platform coverage, issue reports and the maintenance schedule.

## Quick start

Use stable Rust and run either command from the repository root. Windows requires MSVC and the Windows SDK.

```sh
cargo run --locked --example minimal
cargo gallery --release
```

The [minimal app](examples/minimal.rs) shows a form and a notification. The [Gallery](gallery) runs from a source checkout and is distributed separately from the SDK. Open **设置 → 语言 → English** to switch to English. Press `Ctrl+F` to search, open a card and choose **Configure** to export a component, program or dependency. See the [Gallery guide](docs/gallery-guide.en.md).

To create a project, run `cargo new-ui my-app settings`, then `cargo run --manifest-path my-app/Cargo.toml`. Other templates include [themed](examples/themed.rs) and [workbench](examples/workbench.rs). To use the same arguments outside the checkout, install `elegant-new` with `cargo install --path tools/new-app --locked`.

## Add to an existing project

For an app next to the ElegantUI checkout, add this dependency to the app’s `Cargo.toml`.

```toml
[dependencies]
elegant-ui = { path = "../ElegantUI" }
```

Install the published [0.1.0](https://crates.io/crates/elegant-ui/0.1.0) with `cargo add elegant-ui@0.1.0`. To pin that exact version use `elegant-ui = "=0.1.0"` and keep your lockfile.

This checkout targets 0.1.1. Use the path dependency above for new pagination and validation APIs until publication. After publication use `cargo add elegant-ui@0.1.1` or `elegant-ui = "0.1.1"`. Set `default-features = false` to omit syntax highlighting. See [Cargo features](API.md#功能开关).

## Use a component

Use `ElegantApp` to start the [minimal app](examples/minimal.rs). Import `use elegant_ui::prelude::basic::*;` and bind a Boolean field in your view’s `render` method.

```rust
Switch::new("alerts")
    .label("Allow notifications")
    .bind(self, cx, |view| &mut view.enabled)
```

[12 quality standards](QUALITY.md) · [Fluent design](DESIGN.md) · [GPUI Kit comparison](GPUI_KIT.md) · [Performance](PERFORMANCE.md) · [MIT license](LICENSE) · [Notices](NOTICE.md)
