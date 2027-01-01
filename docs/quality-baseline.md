# R0 · 首发范围与可复现基线

[总计划](../TODO.md) · [组件矩阵](quality-matrix.md) · [质量标准](../QUALITY.md)

## 首发支持表

基准为 `27c64a334ff4272a7bd20b5c3a71a28a994f17d1`。下表区分**预定承诺**与**复测状态**。正式支持以 R4、R7 的候选提交实机验收为准。设备协调由平台维护者负责，R0 建立需求，R4 前复查，R7 逐台登记。未取得设备的行不计入通过。

Windows 11 x64 的 D3D11 键鼠与微软拼音为首发目标。SDK 维护者在每次合并时跑自动化回归，平台维护者在发布前和渲染修改后复核真实设备。macOS 和 Linux X11 处于预览阶段，Wayland 与触摸待验。CI 或隔离测试不能替代真实设备，见[现场复测表](release-review.md#r42-与-r7--现场复测)。

### 0.1.1 候选的支持范围复核

仅将下列 Windows 已实测组合列入下一次发布评审。候选采用 Rust 1.101.0 和 GPUI Kit 1.2.0。范围复核由平台维护者负责，SDK 维护者负责行为与文档回归。具体发布批准人仍待指定。现有 0.1.0 由注册表直接安装过，新功能与修复需要 0.1.1 的候选源码或解包 SDK。

| 环境与输入 | 已核对的范围 | 限制、替代路径与责任角色 |
| --- | --- | --- |
| Windows 11 10.0.26300 x64，100%，D3D11 键鼠 | [方向与焦点](../VISUAL.md#组合页面参考)、中文长标签、RTL 顺序、两块显示器往返、最小化恢复 | 平台维护者另测异 DPI 和整机睡眠。当前可先用相同比例的屏幕。应用内缩放与挂起通知模拟单列。 |
| 中文拼音、讲述人 10.0.26100.10075 | [组合输入](accessibility.md#组合输入和语音复核)、必填错误、候选位置、开关与[模态确认](accessibility.md#windows-离开确认弹窗) | SDK 维护者复核实际焦点与声音。自动化焦点摘要偶尔保留旧值，结合语音、焦点框和回车目标确认。其他语言语音与读屏器尚无承诺。 |
| 浅深主题、强对比与减少动效 | [主题回退](../VISUAL.md#原生材质与失败回退)、局部覆盖、强对比配色、静态和动效回放 | SDK 维护者负责应用内偏好与回退。未覆盖所有 Windows 系统主题和全局动画选项。材质失败时退回实色。 |
| 独显、核显与软件后端 | [分后端记录](../PERFORMANCE.md#多后端图表与呈现边界)，已核对实际 GPU 身份与绘制 | 性能维护者复核回调偏慢的会话。软件模式可用于排除特定显卡故障。无有效刷新时间戳时不承诺物理显示帧率。 |

Windows 报告的触点数不能证明当前连接实体触屏。[WSL 隔离回放](accessibility.md#wsl-2-隔离窗口与朗读)覆盖键盘、Orca 和模拟桌面。真实设备、显示切换与唤醒仍按 R4.2、R7.1–R7.3 分别复核。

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

[GitHub Actions 第 3 次运行](https://github.com/Y-ASLant/ElegantUI/actions/runs/52888045653) 对应 `27c64a3`。Windows 三套配置、Ubuntu、macOS 及公开 API 检查通过。候选提交的验证范围另见[发布评审](release-review.md#候选包核对)和[性能记录](../PERFORMANCE.md#011-候选复测)。
