# 参与 ElegantUI 开发

修改外观和交互前请阅读 [Fluent 设计规范](DESIGN.md)。变更共享样式时，用 `cargo test --locked --features ui-tests --test design` 检查对比度和布局，再按[视觉回归说明](VISUAL.md)核对真实窗口。

## Mise 任务

仓库中的 `mise.toml` 调用当前环境中的 Cargo，沿用项目的 Rust stable 和平台 SDK。Mise 是可选的，也可直接使用下文的 Cargo 命令。运行 `mise tasks` 可列出所有任务。

| 命令 | 用途 |
| --- | --- |
| `mise build` | 构建 Release 组件库和 Gallery，Windows 默认生成 `target/release/examples/gallery.exe` |
| `mise gallery` 或 `mise run` | 构建并启动 Release 画廊。用 `mise gallery -- --defaults` 临时忽略本地偏好 |
| `mise dev` | 启动 Debug 画廊，方便开发调试 |
| `mise check` | 快速检查组件库和所有示例 |
| `mise format` / `mise fmt-check` | 用 rustfmt 格式化 Rust 代码或只检查格式。Mise 自带的 `mise fmt` 处理 TOML 配置 |
| `mise lint` 或 `mise clippy` | 检查所有目标和功能，将警告视作错误 |
| `mise test` | 测试所有目标和功能，包含 Gallery 虚拟窗口 |
| `mise ci` | 依次运行格式检查、Clippy、全功能测试、文档测试和 API 检查 |
| `mise api-check` | 执行兼容性反例，比较五组功能配置的公开 API，核对禁用状态清单 |
| `mise docs` | 生成组件库 Rustdoc |
| `mise states` | 生成状态矩阵、展开与关闭回放和离线对照页，见 [VISUAL.md](VISUAL.md) |
| `mise soak` | 在单个测试进程循环开关窗口并记录内存，默认运行 30 万轮 |
| `mise perf` | 串行运行大表与图表压力测试，建议在机器空闲时使用 |
| `mise frames` | 检查[实窗帧率](PERFORMANCE.md)。追加 `-- --catalog` 检查目录空闲绘制，追加 `-- --startup-only` 测量加载页启动 |
| `mise windows` | 检查三种窗口样式、组合配置和边框开关，输出深浅色截图 |
| `mise materials` | 在支持系统材质的 Windows 设备检查四种背景、快速切换和高对比度回退 |
| `mise visual` | 检查卡片和多 DPI 截图，保留原基准 |
| `mise tour` | 逐项巡检 Gallery 动效和组件配置面板 |
| `mise pack` | 本地打包，验证 crate 内容、元数据与文档链接，包含打包范围内尚未提交的改动，不发布 |

`mise frames -- --chart-only` 可单独测量连续图表均衡档，运行前保持窗口在前台。跨版本比较方法见[专项复测](PERFORMANCE.md#连续图表均衡档专项复测)。

`mise frames`、`mise visual` 和 `mise tour` 需要可用的桌面会话，使用开启 `ui-tests` 的 Release 画廊。Windows 上重新链接前请关闭正在运行的同名程序。完整的跨平台和功能组合检查见[构建矩阵](#构建矩阵)。

## 代码边界

| 位置 | 职责 |
| --- | --- |
| [src/component](src/component) | 普通 GPUI 视图可直接使用的组件、状态和委托 |
| [src/prelude.rs](src/prelude.rs) | 常用控件和构建器扩展的显式导出 |
| [src/design.rs](src/design.rs)、[src/theme.rs](src/theme.rs) | Fluent 度量、阴影、时长、调色板与字体 |
| [resources/locales](resources/locales) | 默认标签、无障碍名称和空状态文字 |
| [src/models](src/models) | 可选业务模型、适配控件和资源着色规则 |
| [examples/gallery](examples/gallery) | 独立示例、演示状态与交互回放 |
| [tests](tests) | 从公开 API 使用组件的测试 |

通用组件通过 GPUI Kit 处理焦点、键盘、状态实体和无障碍。已有类型能直接满足需求时，参考 [catalog.rs](src/component/catalog.rs) 复用其 API。需要统一值或回调时，参考 [change.rs](src/component/change.rs) 及 [接口测试](tests/contracts.rs)。产品字段、术语和默认数据放在适配层或示例中。

## 添加一个组件

1. 选择稳定 ID 或由宿主持有的实体。渲染时保持实体和交互键稳定。受控组件通过 `on_change` 发出变更请求，避免在绘制时写回宿主。
2. 通过 `Palette::current(cx)` 获取颜色，使用 `design` 的圆角、间距和时长。处理禁用、键盘聚焦、快速反向操作及减少动效。持续动画仅在需要可见帧时请求重绘。
3. 为默认文案在两份语言资源里加入同名字段，并更新 [Labels](src/i18n.rs)。动态文案使用相同数量的 `{}` 占位符。
4. 在 [component](src/component/mod.rs) 公开控件。常用入口按需加入 [prelude](src/prelude.rs)，高级接口保留在所属模块中。
5. 在 Gallery 中编写独立的渲染函数，使用唯一的英文标识注册到 [示例表](examples/gallery/samples.rs)。为需要精确点击的控件提供测试选择器。运行 `cargo run --locked --example gallery -- --index | Set-Content -Encoding utf8 GALLERY.md` 更新索引，并同步 [组件对照表](GPUI_KIT.md) 中的源码行号。
6. 使用真实输入事件验证回调、重绘、焦点和禁用状态。只改变文字或 SVG 的行为可直接断言模型结果。[Gallery 回放](examples/gallery/motion_audit.rs) 与 [分支检查](examples/gallery/branches.rs) 提供了示范。
7. 有意更改示例、主题或绘制时，按[视觉回归说明](VISUAL.md)检查深浅主题和各档 DPI，复核差异后再更新基准。不要提交 `target/visual` 内的完整截图。

## 组件参考页

运行 `cargo doc --locked --lib --no-deps` 后执行 `python tools/reference.py`。工具从 Rustdoc 提取公开构造方法、属性与事件，从 `docs/components.tsv` 读取默认行为说明，并校验 Gallery 源码行号和截图注册表。用 `python tools/reference.py --check` 检查页面是否需要更新。增删控件时同步维护索引与中英文指南。生成器与示例模板共享源码，模板回归命令为 `cargo test --locked --manifest-path tools/new-app/Cargo.toml`。

## API 兼容性检查

同步 GPUI Kit 时执行 `python -B -X utf8 tools/kit_parity.py`。脚本用同一工具链分别读取锁定的组件包和本项目的 Rustdoc JSON，校验原生模块的完整来源路径并生成 [属性和事件对照](docs/kit-parity.md)。CI 运行 `--check`，缺少模块、来源不符或清单过期都会失败。公开的扁平类型通过重导出路径比较，移动私有实现后仍需通过签名及兼容性反例。行为变更同时更新 [交互测试](tests/kit_parity.rs)。

需要完整 Git 历史、Python 3.11+、Rust stable 和 [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)。首次安装后运行以下命令。

```powershell
cargo install --locked cargo-semver-checks --version 0.52.0
python -B -X utf8 tools/test_api.py
python -X utf8 tools/check_api.py
```

本机已有检查器时可直接运行 `mise api-check`。定位问题可追加 `--profile minimal` 等参数。完整检查覆盖无默认功能、默认功能、单独 models、默认功能加 showcase 和全功能。脚本把 [基线提交](tools/api-baseline.txt) 解到临时目录，两边使用同一套工具链和各自的锁文件生成 Rustdoc JSON。仅为该子进程的 `elegant_ui` 启用 Rustdoc 的实验性 JSON 输出。工具链更新时若格式不兼容，升级检查器并重跑反例。

CI 在 Windows 检查本机目标。PR 同时比较目标分支提交，推送时比较推送前的提交。更新基线的变更还要通过原基线检查。首发前使用 `ff2eed1`，以后在发布后用独立 PR 把完整提交号更新为最近一次已验证的发布提交。缺少历史时获取完整历史，不要把基线改成当前工作区。

- [检查器](tools/check_api.py) 固定以兼容补丁要求运行语义检查，并比较函数与方法签名、字段与关联类型，检查功能删除、默认功能移除以及弃用版本和迁移提示。签名检查比较 Rustdoc 中的结构，某些等价的泛型改写也会要求复核。
- 公开行为遵照 [API 约定](API.md#值回调与身份)。更改事件分发时补充真实输入回放，覆盖高亮、确认、取消、禁用、重绘后的订阅次数。类型检查无法发现这些行为变化。
- 有意移除接口需要按 [弃用流程](API.md#兼容与迁移) 提交迁移方案，并单独审核下一条版本线的兼容策略。当前检查没有跳过开关。运行这些检查不会发布包或修改 Git 历史。
- 新增实现 `Disableable` 的公开控件时同步登记参考页和 [状态清单](tests/visual/control-states.txt)。只作为子选项出现的类型在 `check_disabled` 中关联父控件，并增加 `item-disabled`。详见 [状态矩阵](VISUAL.md#控件状态矩阵)。

## 版本与发布

1. 在 [CHANGELOG.md](CHANGELOG.md) 的未发布部分记录新增能力、修复和迁移方式。修改公开 API 前对照 [兼容与迁移](API.md#兼容与迁移)，在兼容版本中保留旧调用。
2. 准备版本时同步根清单、锁文件、中英文 README 的依赖示例和变更记录。首次发布前，确认仓库地址能由目标读者访问，检查 crates.io 名称和发布权限。
3. 执行 `mise pack` 检查本地包。正式发布前在干净工作区执行 `cargo package --locked` 和 `python -B tools/check_package.py`。检查通过后用 `mise publish -- --dry-run` 预演。预演不会上传。
4. 经维护者确认后再执行 `mise publish`。发布成功后记录发布日期、对应提交和版本标签，并移除 README 中的待发布提示。

## 验证与打包

用 Python 3.11 或更新版本运行 `python tools/release.py`，检查根清单与锁文件的包名和版本、依赖来源及本地依赖覆盖。各功能组合由下方构建矩阵验证。

在干净工作区运行下方构建矩阵。在打包后运行 `python tools/check_package.py`，用独立宿主编译模板和全部生成代码。执行 `./tools/check-codegen.ps1` 生成全部示例的 Rust 构建函数并编译，脚本退出时清理独立的临时示例。发布前运行 `cargo package --locked` 并检查压缩包，发布包不应含 Git 依赖或依赖工作区配置。正式发布与创建 Git 标签由维护者另行决定。

CI 同时运行 Windows、macOS 和 Linux 编译与测试。Linux 需要字体和图形开发库，依赖列表见工作流。跨编译通过只代表目标代码可通过类型检查。DWM、VoiceOver、Orca、输入法、GPU 设备切换和物理显示器迁移需分别实机验证。

## 构建矩阵

仓库中的 Windows CI 工作流（`.github/workflows/ci.yml`）在推送、拉取请求或手动运行时检查三种配置。每行测试都单独启用 GPUI 的虚拟窗口支持。

| 配置 | 库与示例构建参数 | 测试参数 |
| --- | --- | --- |
| 默认 | 默认参数 | `--features ui-tests` |
| 精简 | `--no-default-features` | `--no-default-features --features ui-tests` |
| 完整 | `--all-features` | `--all-features` |

在仓库根目录可执行以下 PowerShell 命令，按需要替换表中对应参数。

```powershell
cargo fmt --all --check
cargo build --locked --lib --examples
cargo clippy --locked --all-targets --features ui-tests -- -D warnings
cargo test --locked --all-targets --features ui-tests --no-fail-fast
cargo test --locked --doc
cargo doc --locked --lib --no-deps
cargo package --locked
```

运行 `cargo run --locked --features ui-tests --example gallery -- --motion-tour` 可在可见窗口中依次检查示例入场与悬停绘制。此检查需要桌面会话。CI 使用虚拟窗口，系统菜单和读屏软件等平台集成需在对应平台复核。

默认和精简配置下，Gallery 自己编译适配模块，完整配置下则从库导入。查看测试输出时，适配层的单元测试可能出现在 Gallery 或库的测试目标中。检查普通项目的依赖边界时，使用 `cargo build --locked --lib` 和 [最小应用](examples/minimal.rs)。
