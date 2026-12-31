# Gallery 视觉与动效验证

按[十二项质量标准](QUALITY.md)区分视觉、交互、组合和可访问性证据。键鼠回放、触摸设备、无障碍树和系统读屏分别验收。

## 0.1.1 候选视觉复核

2027-01-01，Windows 11 x64。使用[独立验证提交](docs/release-review.md#候选包核对)的 Release Gallery 和 `ui-tests`。复测时系统仅报告 GameViewer 虚拟输出。以下缩放由测试程序设置，异 DPI 的实屏迁移另案验证。

| 场景 | 结果 |
| --- | --- |
| 快照 | 216 个示例 × 两种主题 × 100%、125%、150%、200%，共 1,728 个基线项，差异为 0。辅助悬停图片单列。 |
| 卡片与窗口 | 网格、列表各 216 张，标题悬停 864 次，窗口布局和颜色组合 38 项通过。 |
| 状态与展开关闭 | WARP 软件渲染完成 1,620 个常规状态，异常标记为 0。77 组额外的展开和关闭检查通过，图册校验 216 个条目、1,774 张图。 |
| 切换与材质 | 3,456 条记录均通过。复算 7 类重点控件后，浅色列表的 DataGrid 最低 53.5%，深色网格的 DataGrid 最低 90.8%。三种失败注入和 16 组浮层检查通过。 |
| 实窗巡检 | 动效 216 项，中英文配置面板各 216 项。通过检查只表示相应的加载、状态与绘制断言成立。 |

本机可在 `target/rc-win/target/visual/states/index.html` 查看状态图册，在 `target/roadmap/windows/rc-win/visual/` 查看材质 CSV 和各主题复算结果。命令及手工复核要点见下文。

## 原生材质与失败回退

在 `--check-materials` 中，216 个示例按浅深主题、网格与列表、4 种材质交叉采样，共 3,456 条。重点检查有大面积内嵌底色的 7 类控件，背景保留率按 `(255 - 区域平均 alpha) / (255 - 卡片最低 alpha)` 计算，浅色至少 50%，深色至少 70%。这是局部背景透过量的比例，不代表整窗透明度或文字对比度。

独立分段控件增加对比度保护后，浅色亚克力网格中的手风琴也重复叠加了保护色，保留率降到 49.3%。限定父卡片底色后，实测回到 70.1%。两种布局下 7 类控件的亚克力保留率最低为浅色 53.5%、深色 90.8%。卡片背景只在本窗口的当前子树内生效。另以单元测试覆盖独立轨道、普通卡片、悬停卡片、七档不透明度和黑白极值。

`cargo run --locked --release -p elegant-ui-gallery --features ui-tests -- --check-materials` 除了检查透明效果、焦点和主题转换，还在当前窗口的材质提交位置注入一次失败。分别从 Mica 切到 Acrylic、从 Acrylic 切到 Mica Alt、从 Mica Alt 切到 Mica。每次检查 DWM 恢复 `DWMSBT_NONE`、整个客户区 alpha 为 255、接下来三帧不自行重试，显式重试能恢复目标效果。模拟的是调用返回失败，驱动本身不受操作。

在 Windows 11 图形会话使用 PowerShell 7 运行下面的命令。在测试结束前保持测试窗口位于前台，遮挡或移动会中断截图。脚本只采集该进程的客户区。两个纯色衬底由 [测试应用](gallery/examples/material_probe.rs) 自行绘制，脚本不更改系统壁纸、主题或历史记录。

```powershell
cargo build --locked -p elegant-ui-gallery --features ui-tests --example material_probe
./tools/check_windows_wallpaper.ps1
```

在 `target/visual/desktop` 比较 16 张 `backing-*` 原图。每种衬底包括浅深主题下的实色、Mica、Mica Alt、Acrylic。核对标题、辅助文字、错误、选中分段、勾选菜单、Kit 与 Fluent 按钮。Mica 的效果还受系统壁纸及激活状态影响。另用 `cargo test --locked --lib acrylic_text_is_protected` 在纯黑与纯白的最不利背景下分别核对文字对比度，包括直接贴在窗口上的分段控件。

## 组合页面参考

运行 `cargo run --locked -p elegant-ui-gallery --features ui-tests --example quality_pages`。使用 [独立示例](gallery/examples/quality_pages.rs) 在真实窗口依次绘制 480 × 360 和 960 × 640 两档内容区域，分别应用浅色、深色。16 张原图在 `target/visual/pages`，文件名为页面、主题与宽度，例如 `inventory-dark-480.png`。这些页面用于视觉核对，使用固定本地数据。命令检查视口与非空图像，仍需审核截图中的文字、焦点、边界和操作位置。

| 页面 | 核对重点 |
| --- | --- |
| settings | 图标、标题和说明共用起边，短说明和开关不重叠，开关状态不影响行高 |
| inventory | 搜索框和主操作垂直居中。小于 640 逻辑像素时隐藏导出，保留编辑。表头与数值列共用边界 |
| edit | 真实弹窗中显示错误及恢复路径，错误靠近字段，禁用保存后按钮位置不变，底部操作完整可见 |
| monitor | 曲线、读数与标题层次分明，窄窗缩短图表，保留采样说明 |

### 三档视口复查

2027-01-01 在独立测试工程中复用 `f673e0b` 的四个页面。保留原库代码，在页面容器上增加测试定位标记。Windows 当前为 100% 缩放，原生窗口分别取 480 × 360、960 × 640、1440 × 900。每档用 12、13、16 px 正文和两种主题，核对 72 张图的尺寸与完整性。与上方参考集重叠的 16 张 13 px 原图均逐字节相同。抽查 16 px 窄窗，库存页隐藏导出，编辑弹窗的错误、取消和保存完整可见。宽窗恢复导出。

同一工程另用 GPUI 的测试窗口分别模拟 100%、125%、150%、200%，合计 288 组。核验有效正文大小与比例、开关可见、搜索和编辑居中偏差不超过 1 个逻辑像素、按钮与表格不相交、弹窗关闭后状态清零、错误文字位于底栏上方，以及曲线与说明的边界。这组检查没有改变显示器 DPI。

测试工程、原图和 SHA-256 清单位于本机 `target/roadmap/windows/rc-win/page-matrix/`。该工程引用独立验证目录 `target/rc-win`。保留这两个目录时，可在测试工程内用以下命令复测。默认的 16 张参考图仍用上方仓库命令重建。

```sh
cargo test --locked --features ui-tests -- --test-threads=1 --nocapture
cargo run --locked --features ui-tests
```

方向布局回归使用 `cargo test --locked --features ui-tests --test fluent navigation_`。核对 LTR、RTL、切换后再回到 LTR，以及 100%、125%、150%、200% 四档缩放。布局测试检查几何、焦点和键盘，`mise states` 还在 680 × 368 原图核对侧栏指示条与按钮焦点环。用 `cargo test --locked -p elegant-ui-gallery --features ui-tests --lib displacing_the_indicator` 验证向内偏移 1 px 和裁去部分焦点环均会报错。

## Windows 跨屏与唤醒通知

2027-01-01，干净候选 `f673e0b` 先在单个虚拟输出上通过尺寸和恢复流程，随后在 AMD 与 NVIDIA 两个活动显示器之间往返，同一窗口保留输入、焦点和画面。两块显示器实际缩放均为 100%，绘制设备为 RTX 3050 Laptop。两次脚本均收到 12 次模拟电源通知回调。显示模式重新枚举时观测到[图表短暂停顿](PERFORMANCE.md#分后端稳态与显示模式变化)，未测试异 DPI 或整机睡眠。

运行 `cargo run --locked -p elegant-ui-gallery --features ui-tests --example display_cycle`。示例只移动自己的原生窗口，依次检查 Win32 监视器与 GPUI 显示器 ID、编辑值、焦点、视口与非空帧。每块屏分别测试 480 × 400 和 720 × 400，返回首屏后最小化再还原。只有一块屏时不计作跨屏验收。

[测试程序](gallery/examples/display_cycle.rs)向本进程 GPUI 平台窗口发送挂起和恢复通知，检查两个回调按顺序各触发一次，并复核窗口。未广播到其他进程，也不让主机进入待机。GPUI 更新平台窗口类名后需要复核定位逻辑。此用例不能检验物理睡眠导致的设备或驱动重建。

## 在 Windows 桌面运行

在仓库根目录依次运行。重新链接 Gallery 前请关闭已有的同名示例窗口。

```powershell
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib -- branches:: visual::
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --motion-tour
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --inspect-tour
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-snapshots
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-cards
```

- 第一条使用 GPUI 测试时钟。使用 `--check-cards`、`--motion-tour`、`--inspect-tour`、`--record-snapshots` 或 `--check-snapshots` 时会跳过本地用户设置，避免已保存的字体、主题和显卡偏好改变基准。测试覆盖绘制后的菜单和模态框尺寸、入场时关闭、级联方向、键盘焦点、拖动、滚轮改向、触控板接管和减少动效。重复切换主题、窗口尺寸与缩放时会检查标题栏和预览位置。
- 第二条在实窗打开每个示例，检查预览 ID、尺寸和入场帧数，向预览发送悬停事件，记录后续绘制次数。静态控件允许没有后续动画。巡检不点击会执行操作的按钮。
- 第三条逐个打开“配置组件”面板，并切换边框属性。每项都检查 Rust 代码是否改变、画面是否有绘制结果。输出保存在 `target/visual/inspector`，其中有 216 个 Rust 文件、检查清单和代表性窗口截图。单独运行 `./tools/check-codegen.ps1` 校验生成代码的编译。
- 第四条通过 GPUI 从渲染目标读回 216 个预览。浅色、深色各跑 100%、125%、150%、200%，共 1,728 张，另存 8 张状态标签悬停图。比例由 GPUI 窗口设置，不修改系统显示设置。需可用的桌面与图形设备，渲染目标至少为 1120 × 560 物理像素。提前关闭窗口的运行无效，确认终端打印 `SNAPSHOTS 1728 passed`。

- 第五条在实窗绘制 216 张浅色网格卡片和 216 张深色列表卡片。网格按最小卡宽 258 px 绘制，列表采用 820 px 窗口下的可用宽度。程序检查预览内容、源码和收藏图标的可见性与间隔，并依次悬停两个按钮，核对反馈区域的四边。原图保存在 `target/visual/grid/` 和 `target/visual/list/`，面包屑、分组框与异常项的悬停截图保存在 `target/visual/card-actions/`，索引与异常记录写入 `target/visual/cards.json`。卡片检查不修改详情页基准。

### 冷启动、持续动画与空闲测量

先构建 Release 版本。保持窗口位于同一台显示器、处于前台。每条命令都会打开新进程，使用默认配置，不改动个人设置。

```powershell
cargo build --release --locked --features ui-tests -p elegant-ui-gallery
$gallery = ".\target\release\gallery.exe"
& $gallery --check-frames --catalog
& $gallery --check-frames --startup-only
& $gallery --check-frames
```

- `--chart-only` 单独测量自动帧率下的均衡档连续图表。详见[性能对照](PERFORMANCE.md#连续图表均衡档专项复测)。
- `--catalog` 保留默认目录，记录入场的前 450 毫秒和随后 850 毫秒的绘制次数。目录动画提前结束时，窗口会停止请求帧。此时整段平均 FPS 会降低，需同时看 `draws`、`ticks` 和帧间隔。空闲时 FPS 显示可能刷新一次。
- `--startup-only` 自动打开加载圆环，记录打开后的前 450 毫秒和随后 2 秒。首段包含示例布局、等宽字体首次排版与入场动效。短模式适合在相同条件下多轮交替运行两个版本。
- 完整模式还会测量节能、均衡、流畅、自定义 75 FPS 和图表调度，最后在同一个窗口重测自动模式。结束后保存 `target/visual/loading-active.png`。
- `work` 是根视图准备到 GPUI 更新结束的平均 CPU 墙钟耗时，包含提交等待。这项统计无法测出 GPU 执行耗时和显示器物理呈现间隔。调度错过率为 `skipped / (ticks + skipped)`，统计前台窗口的调度期限。窗口输入和 Kit 自有动画也可能触发绘制，所以 `draws` 与 `ticks` 可不同。
- 帧检查将时间点缓存在内存中，采样结束后写入 `target/perf/trace.csv`。每行记录从跟踪启动算起的微秒数和阶段。若要比较多轮，请在下一次启动前保留该文件。首个 `root` 可能是窗口显示前的预布局，`draw` 表示开始提交场景，Windows 自有渲染器的 `present` 标记调用交换链呈现前的时刻。`done` 表示本次更新结束。`open`、`begin`、`end` 分别标记场景起点、持续采样起点和终点，`tick` 是调度回调。
- 冷启动按重新创建进程定义。系统、字体和驱动缓存可能跨进程保留。比较时建议同时报告每轮的帧率、平均帧耗时、最长间隔和汇总调度错过率，注明显示器刷新率及轮数。

### 截图与检查数据

详情页索引位于 `target/visual/index.json`，失败项另存为 `target/visual/differences.txt`。原始截图位于 `target/visual/<主题>-<比例>/<示例 ID>.png`。例如，`target/visual/dark-125/button.png` 是深色模式 125% 缩放下的按钮。

`index.json` 和 `cards.json` 的 `entries` 数组依次记录示例 ID、中文名、API 名称和分类。`failures` 保存异常，`cards` 区分卡片和详情检查。`scales` 列出详情检查使用的缩放比例。

### 预览布局检查

用 `cargo test --locked -p elegant-ui-gallery --features ui-tests --lib all_samples_fit_the_preview` 运行 [Gallery 布局检查](gallery/src/layout_audit.rs)。它会遍历实时注册的示例，在最小网格卡宽、最小窗口的列表宽度和详情宽度下分别应用 12、13、16 px 字号。检查预览内容的左右、上下留白和居中误差，失败时输出示例 ID、字号、布局模式和四边距离。

检查对象包括示例内容的根元素、卡片标题区、源码与收藏按钮。滚动区内的半行、文本截断、图标与多行文字的对齐仍需看原图。使用 `mise visual` 和 `mise states` 比较卡片及大字号详情。可选文案为空时不保留空文本行，表格中至少一列有摘要时所有列共用摘要行。调整示例高度后同时检查键盘定位和滚动终点。

### 基准与误差

[截图程序](gallery/src/visual.rs)复用详情页的预览函数。固定画布为 560 × 280 逻辑像素，关闭动效和窗口材质，将鼠标移出预览，待异步布局回调执行后读回下一帧。比较范围排除了系统标题栏、壁纸、FPS 和光标。主题色、字体、语言和图形驱动仍可影响像素。建议在同一环境复核差异。

[基准目录](tests/visual)保存注册顺序和 8 张拼图。每个示例占 70 × 35 格，每格对 8 × 8 逻辑像素的 RGB 取均值。在最大通道色差超过 24 的格子多于 32 个，或整张预览平均色差大于 2 时，检查失败。状态标签还会对原图与悬停图的差异区域检查高度、四角和反馈是否存在。网格平均值可能忽略微小文字、细线和局部圆角变化，需要结合原图和交互测试。

有意修改样式时先检查差异，再运行以下命令。第一条会改写仓库内的基准。提交时同时检查注册表和拼图变更。

```powershell
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --record-snapshots
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-snapshots
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-cards
```

常规 CI 检查注册表、拼图尺寸、非空内容、差异算法和 GPUI 虚拟窗口交互。实窗截图依赖桌面环境，独立运行。基准来自 ElegantUI，用于发现其后续变化。具体交互分支见[组件与交互](PORTING.md#菜单弹层和拖拽分支验证)。

## 渲染配置

运行 `cargo gallery` 打开画廊。应用从 `elegant_ui::application()` 或 `elegant_ui::kit::application()` 启动，使用官方 GPUI Kit 1.2.0 的窗口、输入和布局接口。窗口绘制阶段统一处理弹层缩放，命中区域保持最终尺寸。普通滚动条支持连续滚动、反向接管和按页移动。

Windows 的显卡选择和软件渲染位于“设置 → 渲染”。多个显示路径指向同一渲染 GUID 时只列出一次，优先使用直接路径。同型号的独立显卡仍可分别选择。运行 `cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-graphics`，检查自动、WARP 软件设备、各物理显卡以及返回自动选择。记录来自当前窗口的实际渲染设备，读回图像保存在 `target/visual/devices`。测试使用临时偏好。

Windows 构建默认使用 Windows SDK 的 FXC。可用 `GPUI_FXC_PATH` 指定编译器路径。若从其他系统交叉编译 Windows 发布包，`ELEGANT_UI_SHADERS_DIR` 应指向同版本 ElegantUI 在 Windows 构建生成的着色器目录。上游 GPUI 的着色器路径单独配置，两者的常量布局不同。

### 材质与高 DPI

窗口默认实色。要使用系统材质，在 `ThemeStyle` 中选择材质，按 [API 指南](API.md#fluent-设计与界面语言)初始化窗口。Windows 11 构建号 22621 及以上通过 DWM 合成材质。云母、云母 Alt 和整窗亚克力均使用原生背景。系统关闭透明效果、启用高对比度、自定义背景色、旧版系统或 DWM 设置失败时使用实色。

在支持系统材质的 Windows 桌面上运行 `mise materials`。检查程序使用临时设置，分别在深浅色、开关动画下切换实色、云母、云母 Alt 和亚克力，覆盖快速反向选择、高对比度、模拟关闭透明效果及重新启用后的恢复。模拟仅在测试进程内生效。它读取 DWM 背景类型和 GPUI 画面透明度，检查撤掉系统背景前是否已画好实色底。日志中的 alpha 来自系统合成前的画面，0 表示完全显示底材，255 表示完全遮挡底材。

每种材质和主题都运行完整的网格与列表预览。核对卡片间隙直接显示窗口底材、卡片使用[对应材质的填充](DESIGN.md#系统材质的分层)、卡片标题区没有叠加底色后，将每个预览的最小、平均和最大 alpha 写入 `target/visual/materials/coverage.csv`。平均值含文字、图形和交互控件。对比同一示例时应区分背景填充与绘制内容，壁纸与图表等图形可使用实色。最终壁纸染色和桌面模糊需在激活的实窗中观察。

`mise materials` 还会执行 `--check-flyouts`。测试在黑白交界处打开实际下拉列表，按 100% 与 150% 缩放检查两侧亮度和中间过渡。开启高对比度或模拟关闭透明效果时，弹层底色应均匀。输出位于 `target/visual/materials/`。

用 `mise gallery -- --defaults` 检查首次启动和恢复默认。在“设置 → 外观”确认颜色模式跟随系统、窗口材质为实色，依次选择四种材质。让窗口跨过明暗背景的交界处，检查标题栏、导航文字与设置说明。

实机复查时，保持 Gallery 激活，切换深浅主题并悬停“正常”标签，检查胶囊外无矩形底色。再将窗口移到其他缩放比例的屏幕，核对标题按钮、文本底线、菜单定位和滚动条。模拟 DPI 和静态截图不覆盖显示器切换时的系统合成过程。

## 窗口样式

运行 `mise windows`，用独立配置打开 Release 画廊。`target/visual/windows/` 中保存三种预设的深浅色画廊、设置页、悬浮侧栏、导航滚动、混合样式、侧栏收起、详情分栏与选色弹窗，共 34 张截图。`*-layout-hover.png` 可检查「网格」选中时相邻「列表」的悬停间隔。`*-navigation-bottom-*.png` 展示内嵌和悬浮侧栏滚到底部后的选中行。`*-color-palette.png` 与 `*-color-hsla.png` 展示选色弹窗的两个等宽分段及各自的内容。`*-favorite-burst.png` 记录分栏详情页收藏动画约 300 毫秒时的画面，检查五颗小星星能否完整显示。实窗布局截图使用实色背景，原生材质单独运行 `mise materials` 验证。

子目录 `combinations/` 另含 36 张截图，覆盖三种窗口预设、内嵌与悬浮侧栏、透明与独立底色及卡片内容区、深浅两种主题。每组都反转标题栏分隔线、侧栏边框和内容边框，比较直边和圆角处的像素。Gallery 虚拟窗口测试 `window_combinations_preserve_gutters_and_toolbar_alignment` 还覆盖两档窗口尺寸、四档 DPI、默认及自定义边距和圆角。`window_navigation_leading_space_scrolls_with_the_first_row` 验证首行留白会随列表滚动。

## 控件状态矩阵

`mise tour` 依次执行动效巡检和中英文配置面板巡检。分别在 `target/visual/inspector` 和 `target/visual/inspector-en` 检查生成的程序、属性编辑和接入示例。两种语言的布局回放会在最小窗口测量网格、列表、详情及 12、13、16 三档字号。

运行 `mise states`，或用以下命令在独立的 Gallery 进程内采样。检查器使用临时配置，关闭系统材质与动效，不读写用户的偏好文件。

```powershell
cargo run --locked --release --features ui-tests -p elegant-ui-gallery -- --check-states
```

在 `target/visual/states/matrix.json` 中查看各示例的采样状态、总数和异常记录。每个 `rows` 条目的 `cases` 列出实际写入的状态，对应同目录下的 `<示例 ID>-<状态>.png`。例如，可以对照 `search_field-light.png` 和 `search_field-zoom.png` 检查搜索框在默认字号和 16 px 正文下的布局。

### 展开与关闭

`mise states` 依次生成默认状态、实窗展开回放和离线对照页。完成后打开 `target/visual/states/index.html`，按名称或 API 搜索。选择“仅显示可展开示例”，切换“打开后”和“关闭后”，对照同一次操作的两帧。单独运行时用以下命令补齐展开记录和索引。

```powershell
cargo run --locked --release --features ui-tests -p elegant-ui-gallery -- --check-expanded
python -B -X utf8 tools/state_gallery.py
```

[展开清单](tests/visual/expanded.txt)记录 77 个示例。回放按实际触发方式操作面板、菜单、下拉框、提示、通知和独立子窗口。面板与菜单同时核对宿主状态，普通弹层比较打开前、展开时和返回后的画面。子窗口只关闭本次回放创建的窗口。对话框用 Esc 取消，不执行确认操作。报告与原图位于 `target/visual/states/expanded/`。这 154 张截图与状态矩阵分开计数。

悬停和按下用例对真实目标发送指针事件，在控件外释放以避免提交。按钮另有构造器状态预览。打开选择菜单、聚焦编辑器、查看只读文本、零计数及溢出徽标等均有独立记录。新增示例时更新相应清单，再检查回放结果。

### 覆盖范围和回归检查

- [示例清单](tests/visual/entries.txt) 中每项都接受六种环境渲染和虚拟窗口输入回放。目前共 216 个示例。回放检查悬停、释放或模型值变化，具体断言见 [motion_audit.rs](gallery/src/motion_audit.rs)。`target/visual/states/interactions.json` 记录各阶段的绘制变化和模型断言。纯文字变化可能不会改变绘制矩形。
- [控件清单](tests/visual/control-states.txt) 为 74 个示例另列 324 次基准及独立状态渲染。两类渲染合计 1,620 次。子项禁用和整组禁用分别验证。控制台、图表等组合示例按实际交互验证，不能以六种环境计作六种控件状态。
- 新增状态时先改 [构造与状态应用](gallery/src/inspector/states.rs)。运行下面的虚拟测试，比较 `target/visual/control-states.txt` 和已提交的清单，复核每个变化后更新清单。CI 还会对照 PR 目标或推送前的原清单，防止同时删掉测试和预期。
- 虚拟窗口逐项核对实际挂载与非空布局。Windows CI 另以软件 Direct3D 执行实窗采样并上传矩阵。实窗运行需要可用的桌面会话。

```powershell
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib state_matrix_mounts -- --nocapture
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib motion_audit::motion_sweep -- --exact
cargo run --locked --features ui-tests -p elegant-ui-gallery -- --check-states --software
```

| 证据 | 含义 | 仍需复查 |
| --- | --- | --- |
| 每个示例的六组实窗图 | 使用示例本身绘制，逐组切换主题、字号和方向。所有采样启用减少动效 | 同一面板在窄窗口下是否截断，壁纸和系统材质是否影响可读性 |
| 控件基准与独立状态 | 使用组件构造器和输入实体设置禁用、选中、展开、边界值、焦点、加载、只读、错误色或长文本 | 焦点预览不执行键盘导航，错误色不代表真实的校验失败 |
| 交互测试 | 用模拟窗口执行键盘、鼠标、重排、焦点、快速反向与减少动效测试 | 实机输入法、读屏播报、操作系统焦点切换 |
| 未列入 `cases` 的状态 | 该组合未独立采样。部分示例只有打开对话框的入口 | 进入实际业务页面操作，不能从采样记录推断支持状态 |

该检查会报告整帧单色、要求变化的控件状态与基准完全相同等异常。选中图可以等于默认基准，但必须与未选中图不同。检查结果需结合原图判断。控件状态图不覆盖 `tests/visual` 的多 DPI 基准。高对比度、放大字号、RTL 分开采样，不代表所有参数笛卡尔积。

### 关键区域与组合用例

[局部检查](gallery/src/state_checks.rs)使用状态矩阵的 680 × 368 固定画布，检查验证码六格的左右边界、组合输入框外框、按钮组选中底色与文字、附件错误文字及按钮焦点环四角。失败时在 `matrix.json` 查看文件名和原因。布局有意调整后，先确认采样区域仍落在对应控件上。保留“计数文案可见但输入格消失”的反例。

`cargo test --locked -p elegant-ui-gallery --features ui-tests --lib state_matrix_mounts` 还检查窄窗口与大字号、高对比度与禁用、RTL 与长文本、紧凑密度与焦点等组合。它们在虚拟窗口单独运行，不计入 1,620 张实窗图。执行 `cargo test --locked --features ui-tests --test inventory` 验证过滤、选择、输入纠错和单次提交。

### 键盘与无障碍

运行 `mise accessibility-check` 回放输入法组合、焦点恢复、键鼠和触摸取消。使用 `mise accessibility` 启动独立窗口。平台范围、操作步骤及实机缺口见[验收记录](docs/accessibility.md)。

```powershell
cargo test --locked --features ui-tests --test fluent --test ordinary --test design
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib gallery_selects_share_the_option_gutter
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib previews_do_not_expose_icon_asset_names_as_actions
```

在虚拟窗口中检查 AccessKit 树的角色和名称。批量检查只排查示例中显式提供的操作标签是否为空或误用已知图标资源名。另有独立测试断言按钮、面包屑、开关和分段项的预期语义。人工验收时启用读屏器，只用键盘完成搜索、选中、修改、校验失败、修正、提交和关闭。检查关闭后焦点是否回到触发器，禁用动作是否被跳过，提示是否读了两遍。

选项回归覆盖下拉选择、设置页和自动补全的首尾留白及相邻行间隔。选中行测试在浅色和深色模式下模拟悬停与按下，检查强调色和行高。比较绘制结果时先按窗口缩放比例将逻辑坐标转换为设备像素。

### Windows 强调色订阅

在支持 Windows 系统强调色的桌面运行 `cargo run --locked --release --features ui-tests -p elegant-ui-gallery -- --check-accent`。临时进程执行订阅、取消、重新订阅，然后带着活跃监听器关闭窗口。需核对进程退出码为 0，仅看到进度日志不足以确认释放成功。该操作不修改 Windows 个性化设置。
