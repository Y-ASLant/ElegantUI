# ElegantUI

Fluent 风格的 Rust 桌面组件库，基于 GPUI Kit，提供表单、导航、弹层、数据表格、图表和主题。
ElegantUI brings Fluent-style controls, forms, navigation, overlays, tables, charts and themes to GPUI Kit.

## 快速接入 · Quick start

```sh
cargo add elegant-ui@0.1.0
```

```toml
[dependencies]
elegant-ui = "0.1.0"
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

解压源码包后，在包目录运行以下命令。打开 Gallery 可搜索组件、调整属性并复制 Rust 代码。
Run these commands from the unpacked crate. In the Gallery, open a component and choose **Configure** to edit its properties and copy a working example.

```sh
cargo run --locked --example minimal
cargo run --locked --example gallery
cargo doc --locked --no-deps --open
```

无需语法高亮时可设置 `default-features = false`。仅使用演示宿主的程序需要 `showcase`。
Disable syntax highlighting with `default-features = false`. Enable `showcase` for examples that use the demo host.

[API reference](https://docs.rs/elegant-ui) · [Source repository](https://github.com/Y-ASLant/ElegantUI)

MIT · 有关第三方许可，请参阅包内的 `NOTICE.md`。See `NOTICE.md` in the crate for third-party notices.
