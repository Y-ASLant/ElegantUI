# ElegantUI

Fluent 风格的 Rust 桌面组件库，基于 GPUI Kit，提供表单、导航、弹层、数据表格、图表和主题。
ElegantUI brings Fluent-style controls, forms, navigation, overlays, tables, charts and themes to GPUI Kit.

## 快速接入 · Quick start

请先确认所选版本已在 [crates.io](https://crates.io/crates/elegant-ui) 发布。For an existing 0.1.0 application, see the [upgrade notes](https://github.com/Y-ASLant/ElegantUI/blob/main/API.md).

```sh
cargo add elegant-ui@0.1.1
```

```toml
[dependencies]
elegant-ui = "0.1.1"
```

```rust
use elegant_ui::prelude::*;

struct Home;

impl Render for Home {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Label::new("Hello, ElegantUI!")
    }
}

fn main() {
    ElegantApp::new().title("ElegantUI").run(|_, _| Home);
}
```

## 示例与文档 · Examples and documentation

解压后可直接运行最小应用和生成本地 API 文档。无需语法高亮时，可设置 `default-features = false`。
Run the minimal example and build the API docs from the unpacked crate. Use `default-features = false` to omit syntax highlighting.

```sh
cargo run --locked --example minimal
cargo doc --locked --no-deps --open
```

Gallery 是独立的演示应用。在源码仓库运行 `cargo gallery` 可搜索组件、调整属性并复制代码。
The Gallery is a separate application. Run `cargo gallery` from the source checkout to browse, configure and copy examples.

```sh
git clone https://github.com/Y-ASLant/ElegantUI.git
cd ElegantUI
cargo gallery
```

[API reference](https://docs.rs/elegant-ui) · [Source repository](https://github.com/Y-ASLant/ElegantUI)

MIT · 有关第三方许可，请参阅包内的 `NOTICE.md`。See `NOTICE.md` in the crate for third-party notices.
