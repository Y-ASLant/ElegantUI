# ElegantUI

基于 GPUI Kit 的 Rust 桌面组件库，提供 Fluent 风格的表单、导航、弹层、表格和图表。

[English](README.en.md) · [按任务选组件](docs/tasks.md) · [组件索引](docs/components/README.md) · [API 指南](API.md) · [交互示例](GALLERY.md) · [变更记录](CHANGELOG.md)

需要按版本查找组件、方法或平台限制时，可在本机[生成可搜索的离线文档](docs/maintenance.md#离线查阅--offline-reference)。缺陷复现与维护安排见[版本与反馈](docs/maintenance.md)。

## 快速开始

使用 Rust stable，在仓库根目录任选一条命令。Windows 需要 MSVC 和 Windows SDK。

```sh
cargo run --locked --example minimal
cargo gallery --release
```

[最小应用](examples/minimal.rs)演示表单和通知。[Gallery](gallery) 是独立应用，随源码仓库提供，SDK 下载包中不含画廊。打开画廊后，按 `Ctrl+F` 搜索组件，点击卡片标题即可[配置组件并复制代码](docs/gallery-guide.md)。

新建项目时，运行 `cargo new-ui my-app settings` 创建 `my-app` 目录，再执行 `cargo run --manifest-path my-app/Cargo.toml`。也可选用 [themed](examples/themed.rs) 或 [workbench](examples/workbench.rs) 模板。需要在仓库外创建项目时，先在仓库内运行 `cargo install --path tools/new-app --locked`，再用 `elegant-new` 传入相同参数。

## 接入已有项目

源码目录与应用目录同级时，在应用的 `Cargo.toml` 中添加依赖。

```toml
[dependencies]
elegant-ui = { path = "../ElegantUI" }
```

已发布的 [0.1.0](https://crates.io/crates/elegant-ui/0.1.0) 可用 `cargo add elegant-ui@0.1.0` 安装。需要固定该版本时使用 `elegant-ui = "=0.1.0"` 并保留锁文件。

本分支为 0.1.1 候选。体验新增的分页与异步校验时先使用上述路径依赖。发布后可改为 `cargo add elegant-ui@0.1.1` 或 `elegant-ui = "0.1.1"`。无需语法高亮时可设置 `default-features = false`。详见[功能开关](API.md#功能开关)。

## 使用组件

[最小应用](examples/minimal.rs)使用 `ElegantApp` 创建窗口。导入 `use elegant_ui::prelude::basic::*;`，在视图的 `render` 中绑定布尔字段 `enabled`。

```rust
Switch::new("alerts")
    .label("允许提醒")
    .bind(self, cx, |view| &mut view.enabled)
```

[十二项质量标准](QUALITY.md) · [Fluent 设计规范](DESIGN.md) · [GPUI Kit 对照](GPUI_KIT.md) · [性能测量](PERFORMANCE.md) · [MIT 许可](LICENSE) · [第三方声明](NOTICE.md)
