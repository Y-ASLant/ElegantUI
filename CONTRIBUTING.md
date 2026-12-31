# 参与 ElegantUI 开发

使用 Rust stable 和 Python 3.11+。在仓库根目录执行命令。Mise 可选，运行 `mise tasks` 查看完整列表，或直接使用[构建矩阵](#构建矩阵)中的 Cargo 命令。

## 质量评审

按[十二项质量标准](QUALITY.md)评估变更。提交说明列出受影响的组件和维度、对应测试与实际结果、未覆盖的平台和风险。修改公共控件时同时验证组合场景、旧调用和外部项目接入。维护任务与历史验收记录见 [TODO](TODO.md)。

### 反馈与版本复核

[版本与反馈](docs/maintenance.md)提供离线文档构建步骤、每周分级和每月上游复盘的责任分工。[缺陷表单](.github/ISSUE_TEMPLATE/bug_report.yml)与[变更模板](.github/pull_request_template.md)分别记录问题和修复证据。

请从对应提交或版本标签查看 [按任务选组件](docs/tasks.md)、[组件参考](docs/components/README.md)、[兼容与迁移](API.md#兼容与迁移)和[平台记录](docs/quality-baseline.md)。复现问题时先缩小到一个宿主、一个窗口和一组操作。标出问题发生在 SDK、Kit 原生入口还是示例宿主。

紧急处理数据丢失、崩溃、键盘无法退出和错误提交。每个修复附修改前失败、修改后通过的回归用例，按需要更新迁移提示和变更记录。以下模板可用于仓库问题或内部试点记录。

```text
标题 / 受影响的工作流程 / 发生频率
首次失败版本 / 最后正常版本 / Cargo.lock 与 feature 组合
平台与后端 / GPU / DPI / 语言、输入法和辅助技术
不含真实业务数据的最小代码 / 操作顺序
期望 / 实际 / 错误日志或已脱敏截图
临时规避方法 / 数据是否可恢复
回归用例 / 修复版本 / 实机复核范围
```

## Mise 任务

| 目标 | 命令 |
| --- | --- |
| 运行画廊 | `mise gallery` 启动 Release，`mise dev` 启动 Debug。详见[画廊指南](docs/gallery-guide.md) |
| 只构建或检查 | `mise build` 构建 Release 库和画廊，`mise check` 检查库和示例 |
| 格式化 | `mise format` 写回 Rust 源码，`mise fmt-check` 只检查。`mise fmt` 用于 TOML |
| 提交前检查 | `mise ci` 依次检查格式、Clippy、全功能测试、文档测试和 [API 兼容性](#api-兼容性检查)。单独运行可用 `mise lint`、`mise test`、`mise api-check` |
| 文档与外部接入 | `mise docs` 生成 Rustdoc，`mise docs-offline` 构建离线文档，`mise dx` 校验组件参考、参数、模板和导出的独立应用。变更后按[生成步骤](#组件参考页)更新 |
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

双语 Markdown 是离线文档的数据来源。使用 `python -B -X utf8 tools/build_docs.py --check` 检查整份索引，使用 `python -B -X utf8 tools/test_docs.py` 检查锚点、源码引用、代码转义、多个版本共存与写入保护。生成依赖见[离线查阅](docs/maintenance.md#离线查阅--offline-reference)。如需界面回归，可在单独的 Python 环境安装 Playwright，运行 `python -B -X utf8 tools/test_docs_browser.py --browser <Chromium浏览器可执行文件>`。该测试使用临时配置、断网模式和测试剪贴板，覆盖全量页面窄屏与桌面宽度、键盘搜索、深浅配色、源码定位和版本切换。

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

独立宿主会把按钮和开关的默认片段、非默认片段分别放入 GPUI 测试窗口。点击后检查回调次数，避免禁用配置只改变预览、没有写入复制结果。入口选型与宿主演示的范围见[任务指南](docs/tasks.md)。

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
  ibus-libpinyin locales fonts-noto-cjk libegl1 libegl-mesa0 libgles2 mesa-vulkan-drivers weston
cargo build --locked --example accessibility --no-default-features
/usr/bin/python3 tools/check_linux_desktop.py target/debug/examples/accessibility --scale 1.25
/usr/bin/python3 tools/check_linux_desktop.py target/debug/examples/accessibility --scale 1.5 --ime
/usr/bin/python3 tools/check_linux_desktop.py target/debug/examples/accessibility --nested-wayland --scale 1
```

使用自定义 Cargo 输出目录时请传入对应的二进制路径。若隔离环境的 Vulkan 无法启动，可仅为单条命令设置 `VK_DRIVER_FILES=/dev/null WGPU_BACKEND=gl EGL_PLATFORM=x11`，改用 EGL 软件渲染。记录使用的后端、AT-SPI 警告和[尚待实机确认的行为](docs/accessibility.md)。

### 隔离 X11 和 Wayland 的宿主启动

可在 Linux 中使用 Xvfb 与嵌套 Weston 13，分别拉起[导出的三个应用](#保留可运行的宿主--export-runnable-apps)。Weston 的纯无头模式缺少 GPUI 所需的 `wl_seat`，这里仅让合成器接入临时 Xvfb。Wayland 应用不接收 X11 的 DISPLAY，必须出现配置确认和 Wayland 表面提交。传 `--session x11` 或 `--session wayland` 只测一种会话。软件输出无法证明实际 GPU、原生桌面输入、跨屏和系统缩放。

GPUI 0.3.0 的 Linux 窗口没有实现 `render_to_image`，所以宿主在第二帧报告绘制数量并短暂保留画面。测试程序读取独立 Xvfb 的帧缓冲，要求存在多种颜色。Wayland 还要与启动应用前的合成器底图比较。输出目录包含原始 XWD 文件和协议日志，均来自本次独立会话。若使用自定义 Cargo 输出目录，请指定实际的二进制目录。

```sh
cargo build --locked --manifest-path ../elegant-samples/Cargo.toml --bins --features ui-tests
python3 -B tools/check_linux_apps.py ../elegant-samples/target/debug --output target/linux-apps
```

## 业务边界复测

运行 `cargo test --locked --features ui-tests --test boundaries` 验证组字、动态菜单、选择与删除、字号、高对比和错误语义。运行 `mise dx` 验证导出的双实例表单在重复渲染与重排时保留独立状态。适配 Kit 字段时，`Form::child` 和 `Form::children` 必须继续接受原生 `Field`。接口检查只接受从该类型到 `impl Into<Field>` 的单向扩展，并验证接收者、返回类型和约束。另有[实际调用测试](tests/contracts.rs)。

## 版本与发布

### 解包后的独立应用

生成本地 `.crate` 后，选择以下一种验证。默认检查仍包括三个模板、包说明和独立导出的程序。临时宿主只引用解包后的 SDK，三个应用的业务代码不进入 SDK 发布包。使用 `--offline` 需要本机已缓存对应依赖。

- `python -B -X utf8 tools/check_package.py --acceptance` 运行三个宿主的测试。[设置](tools/acceptance/settings.rs)回放跨页草稿、搜索、主题预览、保存失败、撤销及重开。[库存](tools/acceptance/inventory.rs)检验粘贴、重排、超时重试及版本冲突。[监控](tools/acceptance/monitor.rs)验证容量限制、断线、切源、隐藏窗口及关闭后的计时器回收。
- `python -B -X utf8 tools/check_package.py --desktop` 包含上述测试，每个宿主还会启动一次原生窗口，检查非空绘制并在第二帧退出。Windows 另读回画面到 `target/visual/consumers`，Linux 需用[隔离显示测试](#隔离-x11-和-wayland-的宿主启动)验证像素。此模式需要图形会话。启动检查不涵盖原生输入法、读屏或跨屏。
- `python -B -X utf8 tools/check_package.py --workloads` 在 Release 模式下单独运行[填充表格与分页样本](tools/acceptance/workloads.rs)，记录构建、绘制、跳转与后台更新耗时。见[测量说明](PERFORMANCE.md#独立宿主的表格负载)。

### 保留可运行的宿主 · Export runnable apps

在仓库根目录指定一个新目录，验证成功后会保留三个应用、共享模块、解包后的 SDK 和宿主锁文件。已有目录不会被覆盖。可加 `--desktop` 一并核对原生帧。Run the following from the checkout after packaging. The new directory is self-contained and can be moved. Cargo still needs cached or downloadable dependencies.

```sh
python -B -X utf8 tools/check_package.py --export-apps ../elegant-samples
cd ../elegant-samples
cargo test --locked --features ui-tests --bins
cargo run --locked --bin inventory
cargo run --locked --bin monitor
cargo run --locked --bin settings -- ./demo-settings.bin
```

逐一运行并关闭窗口。库存和监控使用本地模拟数据。设置应用的第一个参数是应用专用的设置文件，省略时默认写入工作目录的 `workspace-settings.bin`。建议选用新的文件名。The settings example writes to the path you supply. Inventory and monitoring run against local fixtures.

### 升级与回退演练

[注册表记录](tools/published.toml)将已发布的完整提交、版本与 crates.io 校验值分开保存。用该提交的干净工作区生成一次 `cargo run --locked -p elegant-ui-gallery --features ui-tests -- --emit-inspector-catalog` 的 JSON 输出，保存到候选工作区的 `target/released-catalog.json`。然后在候选工作区运行下列命令。可用 `--offline` 复用已缓存的注册表包及依赖。

```sh
cargo package --locked -p elegant-ui
python -B -X utf8 tools/rehearse_upgrade.py --catalog target/released-catalog.json --output target/upgrade-report
```

脚本在新临时目录中固定设置应用和文档表单的源码，依次验证注册表包、解包候选和恢复旧锁文件。每阶段分别检查默认功能和精简配置，再用 `ui-tests` 复测搜索、保存失败、重开、主题读写、键盘与事件次数。旧版本直接通过 crates.io 精确锁定，脚本核对独立宿主锁文件中的校验值。第三方版本漂移、宿主源码改变、配置字节变化或漏跑测试都会失败。输出包含各阶段清单、锁文件、合成配置与日志。未传 `--catalog` 时只验证当前示例在两个版本上的行为，不能证明旧版示例升级。

要恢复应用依赖，先回退使用候选新增 API 的业务代码，再还原原清单、锁文件和配置备份，用 `cargo build --locked` 和原操作序列复测。不要在回退时重新生成锁文件。兼容策略见 [API 指南](API.md#兼容与迁移)。

### 正式发布流程

`Cargo.toml` 用 `include` 指定发布内容。包中保留库源码、构建资源、SDK 示例和测试源码。Gallery 的源文件、演示数据表和视觉测试清单只保留在仓库中。crates.io 展示[精简的双语说明](CRATE.md)。组件参考、设计规范、截图基准和维护脚本留在源码仓库。新增运行时资源时同步更新发布清单与[包内容检查](tools/check_package.py)。

1. 按[兼容与迁移](API.md#兼容与迁移)记录弃用和替代方案。同步 SDK 的 `Cargo.toml`、工作区 `Cargo.lock`、中英文 README、`CRATE.md` 和[变更记录](CHANGELOG.md)的版本号。首次发布前确认仓库公开可读、包名可用且有发布权限。
2. 运行 `python -B -X utf8 tools/release.py` 核对版本、依赖来源和文档。完成[构建矩阵](#构建矩阵)后，在干净工作区执行 `cargo package -p elegant-ui --locked`。
3. 运行 `python -B -X utf8 tools/check_package.py`，在独立宿主中使用解压后的 SDK 编译包说明示例、三个模板和全部独立导出程序。另用 `mise dx` 检查依赖 Gallery 的演示程序。用 `mise publish -- --dry-run` 预演。
4. 经维护者确认后执行 `mise publish`。发布成功后下载注册表包，核对 SHA-256、包内提交、版本、标签与独立安装。另行更新 `tools/published.toml`、README 和变更记录。`--registry` 脚手架使用这份已发布记录。兼容检查同时保护它和原有 API 基线。缺失标签时单独记录，不从当前分支推断。
