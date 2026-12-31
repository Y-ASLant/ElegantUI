# 参与 ElegantUI 开发

使用 Rust stable 和 Python 3.11+。在仓库根目录执行命令。Mise 可选，运行 `mise tasks` 查看完整列表，或直接使用[构建矩阵](#构建矩阵)中的 Cargo 命令。

## 质量评审

按[十二项质量标准](QUALITY.md)评估变更。提交说明列出受影响的组件和维度、对应测试与实际结果、未覆盖的平台和风险。修改公共控件时同时验证组合场景、旧调用和外部项目接入。维护任务与历史验收记录见 [TODO](TODO.md)。

## Mise 任务

| 目标 | 命令 |
| --- | --- |
| 运行画廊 | `mise gallery` 启动 Release，`mise dev` 启动 Debug。详见[画廊指南](docs/gallery-guide.md) |
| 只构建或检查 | `mise build` 构建 Release 库和画廊，`mise check` 检查库和示例 |
| 格式化 | `mise format` 写回 Rust 源码，`mise fmt-check` 只检查。`mise fmt` 用于 TOML |
| 提交前检查 | `mise ci` 依次检查格式、Clippy、全功能测试、文档测试和 [API 兼容性](#api-兼容性检查)。单独运行可用 `mise lint`、`mise test`、`mise api-check` |
| 文档与外部接入 | `mise docs` 生成 Rustdoc，`mise dx` 校验组件参考、参数、模板和导出的独立应用。变更后按[生成步骤](#组件参考页)更新 |
| 视觉与交互 | `mise visual` 检查卡片和多 DPI 截图，`mise states` 生成状态对照页，`mise tour` 巡检动效和配置面板 |
| 桌面交互 | `mise accessibility` 启动[独立测试窗口](examples/accessibility.rs)，`mise accessibility-check` 运行组合输入、焦点和手势回放 |
| 窗口与材质 | `mise windows` 检查窗口组合，`mise materials` 检查 Windows 材质与高对比度回退 |
| 性能 | `mise perf` 串行测量表格和图表，`mise soak` 循环开关窗口，`mise frames` 测量实窗帧率 |
| 发布包 | `mise pack` 允许未提交的改动，检查包内容、元数据和文档链接。正式发布见[版本与发布](#版本与发布) |

实窗检查需要桌面会话。Windows 重新链接前先关闭已运行的 Gallery。用 `mise frames -- --chart-only` 单测连续图表均衡档，换用 `--catalog` 测目录空闲绘制，`--startup-only` 测启动。保持窗口在前台，详见[性能测量](PERFORMANCE.md)。

## 代码边界

- [通用控件](src/component)通过 GPUI Kit 处理焦点、键盘、状态和无障碍。复用 Kit 类型参考 [catalog.rs](src/component/catalog.rs)，受控回调参考 [change.rs](src/component/change.rs) 和[接口测试](tests/contracts.rs)。
- [设计参数](src/design.rs)管理尺寸、间距、阴影和时长，[主题](src/theme.rs)管理颜色与字体。视觉变更遵循 [Fluent 设计规范](DESIGN.md)。
- 业务模型和专用适配放在 [models](src/models)，演示数据与回放放在 [Gallery](gallery)。

## 添加一个组件

1. 在 [component](src/component/mod.rs) 公开控件，常用类型按需加入 [prelude](src/prelude.rs)。使用稳定 ID 或宿主持有的实体。受控组件通过 `on_change` 请求宿主写回。
2. 用 `Palette::current(cx)` 和 `design` 设置外观。处理禁用、键盘焦点、快速反向操作与减少动效。仅在需要可见帧时请求重绘。
3. 同步[中英文文案](resources/locales)和 [Labels](src/i18n.rs)。Gallery 文案见 [locale.rs](gallery/src/locale.rs) 和 [entries.en.tsv](gallery/src/entries.en.tsv)。动态文本使用 `local_fmt!`。独立示例的 `sample_text!` 和 `local_fmt!` 会在复制前转换为普通 Rust。运行 `python -B -X utf8 tools/check_gallery_locale.py` 校验键、占位符和示例顺序。
4. 在[示例表](gallery/src/samples.rs)注册唯一英文标识和渲染函数，按需提供测试选择器。通过真实输入覆盖高亮、确认、取消、禁用、焦点及重绘后的订阅次数。参考[分支测试](gallery/src/branches.rs)和[动效回放](gallery/src/motion_audit.rs)。
5. 实现 `Disableable` 时更新[状态清单](tests/visual/control-states.txt)。仅作为子项使用的类型在 `check_disabled` 中关联父控件并增加 `item-disabled`。
6. 样式变更运行 `cargo test --locked --features ui-tests --test design`。按[视觉回归说明](VISUAL.md)复核深浅主题和各档 DPI 后再更新基准。`target/visual` 中的完整截图无需提交。

## 模板与外部接入

仓库内运行 `cargo new-ui my-app settings`，或用 `cargo install --path tools/new-app --locked` 安装生成器后在仓库外运行 `elegant-new my-app settings --local`。另有 `themed` 和 `workbench`。本地模式优先写入相对路径，跨盘时使用绝对路径。两种入口都默认使用本地源码。传 `--registry` 可生成不含本地路径的项目，需要对应版本已经发布。

## 组件参考页

示例变动时，用 PowerShell 7 更新 [Gallery 索引](GALLERY.md)，核对 [Kit 对照表](GPUI_KIT.md)中的源码行号。组件默认行为取自 [components.tsv](docs/components.tsv)，公开签名取自 Rustdoc。

```powershell
cargo run --locked -p elegant-ui-gallery -- --index | Set-Content -Encoding utf8 GALLERY.md
cargo run --locked -p elegant-ui-gallery -- --index-en | Set-Content -Encoding utf8 GALLERY.en.md
cargo doc --locked --lib --no-deps
python -B -X utf8 tools/inspector.py
python -B -X utf8 tools/reference.py
mise dx
```

新增参数时更新 [API 双语名称](tools/inspector-names.tsv)，在[类型定义](tools/inspector_fields.py)登记可视化编辑器。闭包、泛型或复杂状态在[接入示例](tools/inspector_contracts.py)中处理。组合子项用固定槽位区分。不要直接编辑生成的 `catalog.rs`、`methods.tsv` 或参考页。

组件片段、预览及完整程序由同一批示例构造。调整 SDK 后先从 Rustdoc 更新可配置参数，再从 Gallery 生成参考页。两个生成器均支持 `--check`。运行 `python -B -X utf8 tools/test_exports.py` 在临时项目中分别验证默认、精简功能与组合流程。依赖演示数据的程序在仅引用 `elegant-ui-gallery` 的独立项目里验证。

改动项目模板后运行 `cargo test --locked --manifest-path tools/new-app/Cargo.toml`。改动配置面板的代码生成器后运行 `./tools/check-codegen.ps1` 编译所有示例。

## API 兼容性检查

首次检查需要完整 Git 历史和 `cargo install --locked cargo-semver-checks --version 0.52.0`。运行 `mise api-check`，或直接执行 [mise.toml](mise.toml) 中 `api-check` 的命令。

- [检查器](tools/check_api.py)按兼容补丁检查公开签名、字段、关联类型、功能开关和弃用提示。覆盖精简、默认、仅 `models` 和全功能四种 SDK 配置。独立 Gallery 在工作区测试中检查。可用 `python -X utf8 tools/check_api.py --profile minimal` 单独排查。
- 两版使用同一工具链和各自锁文件生成 Rustdoc JSON。工具链升级导致格式变化时，更新检查器并运行 `python -B -X utf8 tools/test_api.py`。行为变更另按[事件约定](API.md#值回调与身份)补回放测试。
- Windows CI 对比[固定基线](tools/api-baseline.txt)和 PR 目标提交或推送前的提交。更新基线时仍会检查原基线。公开镜像从 `3246f65` 开始，找不到旧固定基线 `ff2eed1` 时使用该镜像起点，两者的 SDK 源码、构建脚本、资源、清单和锁文件一致。推送前的提交和 PR 目标提交必须按原 SHA 检查，其他缺失的历史需补齐。发布后通过独立 PR 将基线更新为已验证的发布提交。
- 升级 GPUI Kit 后执行 `python -B -X utf8 tools/kit_parity.py` 更新[属性和事件对照](docs/kit-parity.md)，运行 `python -B -X utf8 tools/kit_catalog.py --upstream` 核对官方目录。同步[交互测试](tests/kit_parity.rs)。

## 构建矩阵

[Windows CI](.github/workflows/ci.yml) 按下表构建。下方命令采用默认配置，切换配置时分别替换构建和测试参数。

| 配置 | 构建 | Clippy 与测试 |
| --- | --- | --- |
| 默认 | 无额外参数 | `--features ui-tests` |
| 精简 | `--no-default-features` | `--no-default-features --features ui-tests` |
| 完整 | `--all-features` | `--all-features` |

```sh
cargo fmt --all --check
cargo build --locked --workspace --lib --bins --examples
cargo clippy --locked --workspace --all-targets --features ui-tests -- -D warnings
cargo test --locked --workspace --all-targets --features ui-tests --no-fail-fast
cargo test --locked --doc
cargo doc --locked --lib --no-deps
```

[Gallery](gallery/Cargo.toml) 是不发布的工作区成员，显式启用 SDK 的 `models` 功能。运行 `cargo gallery` 启动画廊。使用 `cargo test --locked -p elegant-ui-gallery --features ui-tests` 单测画廊。检查普通应用的依赖可用 `cargo build --locked --lib` 和[最小应用](examples/minimal.rs)。

macOS 和 Linux CI 检查库与示例，以精简功能运行库测试和 [experience 接入测试](tests/experience.rs)，再启用 `ui-tests` 回放文档窗体和输入用例。Linux 开发库见工作流。系统菜单、读屏、输入法、窗口材质、GPU 切换和跨显示器迁移仍需实机验证。

## Linux 隔离桌面复测

[桌面验证脚本](tools/check_linux_desktop.py)在临时 HOME、Xvfb 和独立 D-Bus 会话里运行，只向测试窗口发送按键。Orca 的语音送到临时文件，脚本同时检查播报文本、音频、输入值、焦点、缩放和保存次数。退出后移除临时目录。

在 Ubuntu 24.04 准备工作流列出的编译依赖、`en_US.UTF-8` 语言环境与下面的软件包，使用系统 Python 运行。

```sh
sudo apt install python3-pyatspi python3-gi at-spi2-core orca speech-dispatcher \
  speech-dispatcher-espeak-ng xdotool openbox xvfb xauth dbus-x11 ibus \
  ibus-libpinyin locales fonts-noto-cjk libegl1 libegl-mesa0 libgles2 mesa-vulkan-drivers
cargo build --locked --example accessibility --no-default-features
/usr/bin/python3 tools/check_linux_desktop.py target/debug/examples/accessibility --scale 1.25
/usr/bin/python3 tools/check_linux_desktop.py target/debug/examples/accessibility --scale 1.5 --ime
```

使用自定义 Cargo 输出目录时请传入对应的二进制路径。若隔离环境的 Vulkan 无法启动，可仅为单条命令设置 `VK_DRIVER_FILES=/dev/null WGPU_BACKEND=gl EGL_PLATFORM=x11`，改用 EGL 软件渲染。记录使用的后端、AT-SPI 警告和[尚待实机确认的行为](docs/accessibility.md)。

## 业务边界复测

运行 `cargo test --locked --features ui-tests --test boundaries` 验证组字、动态菜单、选择与删除、字号、高对比和错误语义。运行 `mise dx` 验证导出的双实例表单在重复渲染与重排时保留独立状态。适配 Kit 字段时，`Form::child` 和 `Form::children` 必须继续接受原生 `Field`。接口检查只接受从该类型到 `impl Into<Field>` 的单向扩展，并验证接收者、返回类型和约束。另有[实际调用测试](tests/contracts.rs)。

## 版本与发布

`Cargo.toml` 用 `include` 指定发布内容。包中保留库源码、构建资源、SDK 示例和测试源码。Gallery 的源文件、演示数据表和视觉测试清单只保留在仓库中。crates.io 展示[精简的双语说明](CRATE.md)。组件参考、设计规范、截图基准和维护脚本留在源码仓库。新增运行时资源时同步更新发布清单与[包内容检查](tools/check_package.py)。

1. 按[兼容与迁移](API.md#兼容与迁移)记录弃用和替代方案。同步 SDK 的 `Cargo.toml`、工作区 `Cargo.lock`、中英文 README、`CRATE.md` 和[变更记录](CHANGELOG.md)的版本号。首次发布前确认仓库公开可读、包名可用且有发布权限。
2. 运行 `python -B -X utf8 tools/release.py` 核对版本、依赖来源和文档。完成[构建矩阵](#构建矩阵)后，在干净工作区执行 `cargo package -p elegant-ui --locked`。
3. 运行 `python -B -X utf8 tools/check_package.py`，在独立宿主中使用解压后的 SDK 编译包说明示例、三个模板和全部独立导出程序。另用 `mise dx` 检查依赖 Gallery 的演示程序。用 `mise publish -- --dry-run` 预演。
4. 经维护者确认后执行 `mise publish`。发布成功后记录日期、提交和版本标签，移除 README 中的待发布提示。
