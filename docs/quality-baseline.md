# R0 · 首发范围与可复现基线

[总计划](../TODO.md) · [组件矩阵](quality-matrix.md) · [质量标准](../QUALITY.md)

## 首发支持表

基准为 `27c64a334ff4272a7bd20b5c3a71a28a994f17d1`。下表区分**预定承诺**与**复测状态**。正式支持以 R4、R7 的候选提交实机验收为准。设备协调由平台维护者负责，R0 建立需求，R4 前复查，R7 逐台登记。未取得设备的行不计入通过。

| 平台和输入 | 目标 | 现有证据 | 复测人和时机 |
| --- | --- | --- | --- |
| Windows 11 x64，D3D11，键鼠、微软拼音 | G1 首发范围 | 三组 Windows CI，历史原生拼音与讲述人记录，当前基线回放 | SDK 维护者每次合并做自动回放，平台维护者在候选包和渲染改动后做原生复核 |
| Windows 11，硬件加速、混合显卡与跨屏 | G1 实机验收 | 参考机检测到两种 GPU，CI 使用软件 Direct3D | 平台维护者 R4 记录实际渲染适配器，验证切屏、待机、DWM 回退与减少动效 |
| macOS，Metal、VoiceOver、输入法 | 预览 | macOS runner 通过构建和受控输入测试 | 平台维护者 R7 取得原生设备后复核，当前待验证 |
| Linux，X11、Orca、IBus | 预览 | Ubuntu CI 与历史隔离 X11 软件渲染记录 | 平台维护者 R7 复核原生 X11 图形会话 |
| Linux，Wayland、Orca、输入法 | 待验证 | Ubuntu CI 未覆盖真实 Wayland 桌面 | 平台维护者 R7 单列桌面环境及驱动 |
| 触摸、混合输入与软键盘 | 待验证 | GPUI 触点与取消回放 | 平台维护者 R7 复核实体触屏、第二触点和系统手势 |

每次发布前按 [原生验收步骤](accessibility.md) 复查目标平台，缺陷修复后重跑原操作顺序。设备未落实时保留测试需求和限制说明。

### R7 本机复核 · 2026-12-31

本轮只有当前 Windows 电脑。硬件适配器为 NVIDIA GeForce RTX 3050 Laptop GPU 和 AMD Radeon Graphics，软件适配器为 Microsoft Basic Render Driver。Gallery 在同一会话从自动选择切换到软件、两块 GPU，再回到自动，验证实际启用的设备与窗口绘制。DWM 材质验证和 [Windows UI Automation 回放](accessibility.md#windows-ui-automation-原生回放)通过。TrueType 字体、物理显示器实际刷新率和系统朗读语音不由这些回放测量。

Windows 当前会话的 `SM_DIGITIZER` 为 193，`SM_MAXIMUMTOUCHES` 为 10。操作系统报告的触点数不能区分本地实体触屏与远程或虚拟输入。实体多点、系统滚动接管及软键盘仍待真机操作。没有把 Windows 的自动化结果外推至 macOS、X11 或 Wayland。

### 0.1.1 候选的支持范围复核

仅将下列 Windows 已实测组合列入下一次发布评审。候选采用 Rust 1.101.0 和 GPUI Kit 1.2.0。范围复核由平台维护者负责，SDK 维护者负责行为与文档回归。具体发布批准人仍待指定。现有 0.1.0 由注册表直接安装过，新功能与修复需要 0.1.1 的候选源码或解包 SDK。

| 环境与输入 | 已核对的范围 | 限制、替代路径与责任角色 |
| --- | --- | --- |
| Windows 11 10.0.26300 x64，100%，D3D11 键鼠 | [方向与焦点](../VISUAL.md#组合页面参考)、中文长标签、RTL 顺序、两块显示器往返、最小化恢复 | 平台维护者另测异 DPI 和整机睡眠。当前可先用相同比例的屏幕。应用内缩放与挂起通知模拟单列。 |
| 中文拼音、讲述人 10.0.26100.10075 | [组合输入](accessibility.md#组合输入和语音复核)、必填错误、候选位置、开关与[模态确认](accessibility.md#windows-离开确认弹窗) | SDK 维护者复核实际焦点与声音。自动化焦点摘要偶尔保留旧值，结合语音、焦点框和回车目标确认。其他语言语音与读屏器尚无承诺。 |
| 浅深主题、强对比与减少动效 | [主题回退](../VISUAL.md#原生材质与失败回退)、局部覆盖、强对比配色、静态和动效回放 | SDK 维护者负责应用内偏好与回退。未覆盖所有 Windows 系统主题和全局动画选项。材质失败时退回实色。 |
| 独显、核显与软件后端 | [分后端记录](../PERFORMANCE.md#多后端图表与呈现边界)，已核对实际 GPU 身份与绘制 | 性能维护者复核回调偏慢的会话。软件模式可用于排除特定显卡故障。无有效刷新时间戳时不承诺物理显示帧率。 |

**待设备**　macOS、两个真实 Linux 会话与实体混合触摸保留 R7.1–R7.3。**需到场复测**　整机睡眠、解锁及实际异 DPI 切屏继续归 R4.2。**已知限制**　读屏检查器的焦点摘要与跨会话调度差异按上表跟踪。故障注入验证了拒绝 DWM 请求时的回退，未人为触发真实驱动崩溃。

2027-01-01 以[候选验证提交](release-review.md#候选包核对)复测。两个显示输出可以获得[部分 DXGI 刷新时刻](../PERFORMANCE.md#交换链记录)。NVIDIA、AMD 和软件渲染在显示配置稳定时均通过三轮 60 秒图表检查。显示模式重新枚举时出现过长回调间隔，改变输出期间有一次桌面输入测试失焦。发布前另需复核显示拓扑切换后的连续操作。

**隔离平台补测**　[WSL 2 的 X11 与嵌套 Wayland](accessibility.md#wsl-2-隔离窗口与朗读)完成了应用启动与读屏回放。扩展 Linux 库级 UI 测试时发现旧用例无条件查找 Windows 标题栏按钮。新用例始终检查标题内容和短通知的中心线。Windows 继续核对三个 46 像素宽的命中区，其他平台检查没有重复创建这三个 Windows 按钮。没有更改生产标题栏行为。

## 可重放的最短任务

| 场景和执行入口 | 正常路径 | 故障注入与判据 | 范围 |
| --- | --- | --- | --- |
| 设置 · [最小窗口](../examples/minimal.rs)、[文档设置](../examples/accessibility.rs)、[接入测试](../tests/experience.rs) | 输入名称、选格式、切选项、保存，重开时核对固定或系统主题 | 组字中按键不提前确认，取消不改选择。校验失败保留输入，重复提交只触发一次 | 公开 API 与测试窗口，R4 补独立安装、实际存储和原生读屏 |
| 管理 · [工作台](../examples/workbench.rs)、[库存回放](../tests/inventory.rs) | 键鼠两路过滤、选择记录、改数量、纠错后保存 | 无效数量提示错误，确认后的主键与数值匹配，保存只一次。另测 [删除子树与重用键](../tests/boundaries.rs) | 宿主持有选择和保存结果。R5 补服务端版本冲突和批量保存 |
| 监控 · [监控回放](../tests/monitor.rs)、[图表性能](../tests/performance.rs) | 公开 Resource 与 TimePlot 在普通视图中切换数据源，展示新曲线 | 旧源迟到的失败不能覆盖新曲线。断线显示错误，重试恢复。取消后的响应不得发布 | 确定性本地响应，不用 Gallery 私有状态。R6 再测持续数据流、积压、探针及原生资源 |

### 复现命令

在 Windows 仓库根目录使用锁定依赖。第一组涵盖业务边界与窗口回放，第二组单独验证 Gallery 中的监控展示。性能测量应等待编译任务结束后单独运行。

```sh
cargo test --locked --features ui-tests --test experience --test inventory --test boundaries --test contracts --test design --test ordinary --test monitor --example accessibility -- --test-threads=1
cargo test --locked -p elegant-ui-gallery --features ui-tests --lib -- frame_check:: monitors::tests:: chart_mounts_only --test-threads=1
cargo test --locked --release --features ui-tests --test performance grid_and_chart -- --ignored --nocapture --test-threads=1
```

## 基线快照

- **验证环境**　2026-12-31，Windows 11 专业工作站版 10.0.26300，Ryzen 7 6800H，16 个逻辑处理器，约 31.2 GiB 可见内存。RTX 3050 Laptop GPU 驱动 32.0.16.1062、AMD Radeon 驱动 32.0.21045.29003。系统报告 2560 × 1440 和 1920 × 1080，用户配置 AppliedDPI 96。实际窗口所在屏的 DPI 和渲染适配器需另记。
- **工具链**　rustc 1.101.0，x86_64-pc-windows-msvc，Cargo 1.102.0（huacnlee/cargo 0.103.0-6），GPUI Kit 1.2.0。使用 [默认主题](../resources/theme.json) 13 px、Segoe UI Variable Text、Segoe UI 与 Microsoft YaHei UI 回退顺序。
- **固定输入**　2 万行表格，6 个数值字段由行号与列号确定性生成，另有标题列。1 万点正弦曲线，视口 320 × 100。单进程预热后各跑 9 次取中位数。仅度量虚拟窗口和数据处理，不能由此推出原生帧率。

### 基准提交的 CI 证据

[GitHub Actions 第 3 次运行](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653) 对应上述完整 SHA。以下为已读取的远端结果，未包含本次新增文件。

| 任务 | 结论 | 证据 |
| --- | --- | --- |
| Windows · all | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987262) |
| Native · ubuntu-latest | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987588) |
| Native · macos-latest | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987611) |
| Public API and state contracts | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987612) |
| Windows · minimal | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987662) |
| Windows · default | 通过 | [日志](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/job/163732987749) |

Windows 默认配置验证 108 个参考页、173 个独立程序与片段及 43 个依赖 Gallery 的程序，状态图 1,620 张、展开关闭 77 组，共 1,774 张。[截图产物](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653/artifacts/18298915264) 可能随 CI 保存期到期。按 [视觉验证说明](../VISUAL.md) 使用 `mise states` 重建。旧版 1,728 张多 DPI 快照是另一组历史检查。

### 当前工作区验收

2026-12-31，基于上述提交。首轮在修改 SDK 前实跑 64 项既有 SDK、示例和业务测试，新增的独立监控用例 1 项通过，Gallery 监控 3 项通过。两项默认跳过的压力用例中另行执行了 `grid_and_chart`，未运行百万逻辑行用例。以上是 R0 的选定样本。

| Release 用例 | 并发编译时 5 个进程的中位数（µs） | 编译后 5 个进程的中位数（µs） | 后组中位数（µs） |
| --- | --- | --- | ---: |
| 2 万行排序 | 279、341、647、283、415 | 252、236、237、365、235 | 237 |
| 过滤与清除 | 3164、2838、3488、925、3983 | 743、721、716、1148、740 | 740 |
| 万点曲线命中缓存 | 255、266、272、210、256 | 152、140、145、236、142 | 145 |
| 万点曲线改量程 | 561、503、586、465、499 | 270、271、238、394、256 | 270 |

第一组采样时有编译活动。第二组复用同一个基准二进制，采样前后均未检测到 rustc 进程，仍有一轮明显偏慢。两组用于估计同版本的测量波动，不可用于判定版本退化或作为首发预算。R4 与 R6 在目标机器按 [性能对照方法](../PERFORMANCE.md) 复查。

**本轮结论**　范围、角色、复现方法和首批风险已登记。首发的候选包、平台真机体验和持续负载需要后续逐项验收。
