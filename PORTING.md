# ElegantUI 的 Fluent 组件与交互

从[画廊示例](GALLERY.md)查找控件和操作说明，从[组件 API](API.md)查看接入方式。基础控件和扩展控件均可独立使用。`models` 提供可选的数据模型，平台与渲染能力见[渲染配置](VISUAL.md#渲染配置)。

按[十二项质量标准](QUALITY.md)核对迁移后的默认值、键盘与指针行为、无障碍信息、组合布局和性能。公开接口调整及替代写法见[兼容与迁移](API.md#兼容与迁移)。

## 可以直接接入的组件与行为

| ElegantUI | 已实现的细节 |
| --- | --- |
| theme、fonts | 深浅色角色、控件底边叠色、字体回退、等宽数字、字号比例、热力阈值和缓动 |
| Assets、Surface::moving_icon | 143 个图标名称，含别名。描边粗细、实心变体、悬停旋转、摇摆、平移、缩放、眨眼和图标替换 |
| Surface、widgets | 32/24 像素按钮、四种色调、图标按钮、键帽、状态标签、进度环、输入框占位及焦点底线、中文编辑菜单、两种提示框 |
| switch、toggle、segments | 40 × 20 开关、悬停和按压时滑块尺寸变化、167 毫秒滑动、250 毫秒分段选择过渡 |
| select、select_compact、select_superseded、select_relisted | 向上或向下展开，167 毫秒展开、83 毫秒收起，键盘移动、取消、重新列出选项、焦点恢复 |
| Surface::notify_toast、toast_titled | 成功、信息、错误、操作按钮、悬停停留、最多四条活动通知、进出动画 |
| caption、layout | Windows 标题栏命中区、导航标记、横纵向页面切换、工具栏、详情行和确认对话框 |
| settings、section_search | 设置卡片、错误文案、定位高亮、展开折叠、逐项延迟、跨字段多词搜索 |
| scrollbar、inline、flip、reorder | 滚动条拖动和按住翻页、行内元素、重排行为与回弹位移。宿主连接拖动事件 |
| recorder、hotkey | 按键录制、松键提交、保留组合校验、键盘布局标签。库不注册全局热键 |
| charts、motion | 单调三次插值、缺测分段、多曲线、虚线、网格、悬停标记、图例、量程线、指标卡、暂停和时钟 |
| table、treemap | 虚拟行、按数值排序、选择条、分组着色、热力单元格、矩形树图布局和稳定配色 |
| monitor、heat、units | 自适应磁贴、数值和单位拆分、进度条和曲线、阈值保持和迟滞、三种字节单位制 |

## 扩展控件与行为

下表列出独立控件和可复用的行为。各 Gallery 条目的中文名称、操作说明和实际渲染函数见 [交互示例索引](GALLERY.md)。画廊的 216 项按示例计数，同一控件可以有多种用法。

| ElegantUI | 交互细节 |
| --- | --- |
| menu | 30 像素行高、10 像素间距、250 毫秒悬停、167 毫秒淡入、靠边翻转。标签子菜单的上下键在标签和选项之间移动，左右键在标签之间切换 |
| panel、presence | 96% 起始宽度、250 毫秒进入、83 毫秒淡入、100 毫秒淡出、167 毫秒遮罩。20 像素标题，页脚固定，支持中途关窗和焦点恢复 |
| star、controls、bounce、gesture | 五颗星分时发射、回弹、栈式与折行拖动、抓取后越界跟随、按住翻页、触控板边缘弹性 |
| controls、dialogs | 快捷键录制和分键反馈、长按步进器和 SVG 箭头、字体搜索和预览。日期与颜色选择器保留 GPUI Kit 的日历和调色板，使用 ElegantUI 外观及宿主持有的状态 |
| grid、selection、held_order | 树形与分组、首列冻结、列宽拖动和复位、隐藏与重排、列过滤、Shift 范围、Ctrl 增减、TSV 复制 |
| charts、history、transition、rate_scale | 时间桶合并与拼接、阶梯保持、缺测断线、斜纹、宽于 58 像素的区间名称、渐变填充、读数框、范围刷选、时间缩放、420 毫秒纵轴过渡与路径缓存 |
| core_grid、dashboard、kernel_fade | 网格选列与防抖、标题缩减、260 毫秒位置过渡、图层分级淡入、可选热图 |
| cores、patterns::CorePicker | 线程和核心组、多组掩码、缓存拓扑、预设、区间解析与反选。界面不向系统写入限制 |
| patterns、featured | 章节定位、滚动联动、分步引导、规则草稿、还原与保存、关注词条增删和去重 |
| stage、monitor、heat、value_format | 昼夜与白色背景、拖动偏移、五种条带、矩阵、占比、设备行、平均与单位格式、浮动预览 |
| dialogs、Gallery 组合示例 | 任务表单事件、属性复制、操作确认、诊断和占用报告预览、更新说明、操作结果重试 |
| theme::mica、accent::follow | 按窗口切换背景材质，订阅 Windows 强调色，切换回默认色时释放订阅 |

## 基础控件与对齐

- 复选框使用 17 像素方框、4 像素圆角和 12 像素对勾。`Checkbox` 补充混合状态。`Radio` 使用 GPUI Base 的互斥选项与键盘焦点管理。
- 滑块使用主题强调色。`Progress` 使用 3 像素轨道、40% 滑块和 1.4 秒扫动周期。减少动效时保留静态进度提示。
- `Combobox`、`Textarea`、`Form`、`Label` 和 `Popover` 复用 GPUI Kit 的搜索、文本编辑、布局和浮层机制。`Tag`、`Badge` 和 `Alert` 采用 ElegantUI 主题色。
- Windows 原生窗口按钮保留 46 像素宽度，纵向填满标题栏，中心线对齐窗口标题和主题按钮。Gallery 的搜索框在下方页面工具栏内。按钮与标题栏在同一层绘制，抽屉和遮罩可以覆盖按钮及其点击区域。简短通知的图标、正文和关闭按钮居中，带标题或操作的通知按顶部对齐。

## 通用控件与 GPUI Kit 对应关系

| ElegantUI | 交互来源 | Fluent 外观与示例 |
| --- | --- | --- |
| `Accordion` | GPUI Base 的手风琴标题、触发器和内容区域 | 与设置章节共用高度、淡入和位移动效，支持单项或多项展开 |
| `Avatar`、`Empty`、`Skeleton` | GPUI Kit 头像回退、空状态容器，GPUI 画布 | 姓名缩写、状态点、可替换操作、可见区域内的占位动画 |
| `Pagination`、`DropdownButton` | GPUI Base 分页和按钮，ElegantUI 窗口菜单 | 省略号跳页，主操作和格式菜单分别触发 |
| `TimeField` | GPUI Base 时间状态、焦点和分段操作 | 13 像素等宽数字，聚焦底线，支持 12 和 24 小时制 |
| `List`、`Tree` | GPUI Kit 列表委托和 GPUI Base 树状态 | 稳定键、禁用项、方向键导航、选中标记与缩进 |
| `VirtualList` | GPUI Base 的可变行高虚拟列表 | 复用内容尺寸与滚动句柄，只按需创建行，接入 ElegantUI 滚动条 |
| `Sidebar`、`Resizable` | GPUI Kit 侧栏菜单、GPUI Base 可调面板组 | 图标折叠模式、多级菜单、分隔线悬停与拖动反馈 |

树形表格、固定侧边导航、单分隔条仍保留原入口。

## 高级组件

`Dock`、`GridLayout` 和 `Carousel` 沿用 GPUI Kit 的布局与输入机制，外层使用 ElegantUI 的边框、圆角、字体、强调色和动效设置。`DockPane` 是可复用的内容容器，示例只在进程内保存布局。宿主需要跨会话恢复时，应按 GPUI Kit 的面板注册与布局加载流程处理。

`Editor`、`Diff` 和 `Command` 分别复用代码编辑、统一补丁解析和命令列表。富文本支持 Markdown 与 HTML 渲染。`Chart` 支持分类数据、蜡烛数据与流向数据，原有时序图 `TimePlot` 保留独立的采样与缓存路径。

## 搜索框

`component::SearchField` 默认高 32 像素，左侧带搜索图标。空闲时显示快捷键提示，聚焦后显示 2 像素强调底线，有筛选条件但失焦时保留 1 像素底线。空间不足时先隐藏快捷键，再缩短占位文字。Gallery 顶栏、字体选择器和表格筛选共用这个组件。

## 通用组件与业务扩展

- [通用接口](API.md) 可在任意 GPUI 视图中使用，组件外观和原有 `Surface<T>` 接法共享实现。窗口插件管理独立弹层。原有下拉框的按需重列与覆盖状态仍可通过兼容接口使用。
- [业务适配模块](src/models/mod.rs) 默认关闭。Gallery 自行加载适配模块，启用 `models` 后则使用库内的同一份实现。通用表格只按宿主传入的规则显示热度。
- [性能验证](PERFORMANCE.md) 覆盖按曲线缓存、峰值保留、表格行复用和按视图合并帧请求。

## 使用限制

- 菜单、弹窗与抽屉使用统一的绘制变换。滚动条在滚轮输入时采用弹簧曲线。Windows 的云母、亚克力和设备选择见[渲染配置](VISUAL.md#渲染配置)。
- **图表性能**。`Prepared::background` 在后台构造插值几何，`TimePlot` 逐条复用数据、大小与范围相同的路径。不包含后台纹理栅格化、显存调度和跨帧纹理平移。图表气泡、历史日历、网格重排和设备切换为可复用实现。
- **桌面与业务宿主**。独立浮窗可运行。任务栏和托盘条带在窗口内预览，不向系统任务栏注入内容。规则编辑、占用查询、运行任务、清理、更新、核心分配等展示的是交互或示例数据，未接入系统服务、采样、系统操作或持久化。
- **交互边界**。固定首列、树形、选择和列管理可用。跨表拖列、右键菜单命令和监控编辑器取决于宿主。从右到左的镜像布局和辅助功能仍需按目标平台验证。

## 验证

`cargo test --locked --all-targets --all-features` 会运行算法测试、GPUI 输入事件测试和画廊检查。画廊测试检查独立 ID 与示例源码，验证目录滚动、搜索和返回，在 820 × 560 下用深浅两套主题逐个渲染详情，在网格和列表中滚动至每个示例并检查卡片边界。浅色网格会逐一点击源码入口并用 Esc 返回。另有交互测试模拟打开和关闭使用 `show_panel` 的示例，以及分段选择、长对话框、键盘菜单和减少动效时的通知关闭。

### 菜单、弹层和拖拽分支验证

[Gallery 分支测试](examples/gallery/branches.rs) 通过 GPUI 测试窗口发送鼠标与键盘事件。每个场景都从新窗口开始，按控件位置、动画中间帧、选择结果及关闭后的页面状态检查。

按标准速度播放时，对话框在 250 毫秒内由 96% 整体放大，菜单在 167 毫秒内完成同样的缩放。内容按最终尺寸布局，避免分栏在入场时记录临时尺寸。菜单等待 250 毫秒打开子层，父层与子层分别判断待执行的悬停操作。取消拖拽使用 Esc 或失去鼠标按压状态，不提交新顺序。

| Gallery 标识 | 复查范围 |
| --- | --- |
| `breadcrumb`、`clipboard`、`live_region`、`hover_card` | 路径返回、模拟剪贴板内容、连续更新、延时出现及离开后关闭 |
| `speech_input`、`message_scroller`、`attachment` | 模拟语音开始与停止、滚动定位、尾部跟随、附件重试和完成 |
| `toolbar_group`、`collapsible`、`side_sheet` | 工具组切换与重置、反向折叠、四个方向抽屉的打开与关闭 |
| `native_menu`、`questionnaire`、`calendar`、`searchable_list`、`settings`、`data_table` | 打开、宽度稳定、关闭与退场。原生菜单的系统选项另在 Windows 实窗验证 |
| `flyout` | 鼠标选择、键盘跳过禁用项、点外部、调整窗口大小和失焦关闭 |
| `submenu` | 移入 249 ms、取消、跨层、三级选择、逐层 Esc、窄窗口向左展开和遮挡检查 |
| `tabbed_menu` | 左右键、Page Up 与 Page Down、点击标签、选择结果和面板位置 |
| `context_menu` | 右键打开、点击勾选、键盘取消勾选 |
| `menu` | 窗口级菜单键盘选择与 Esc 关闭 |
| `modal` | 遮罩不关闭、Enter、开关、关闭按钮、入场反向退出和重复 Esc |
| `sheet`、`window_sheet`、`scrim`、`window_dialog` | 入场、点击遮罩退出、快速 Esc、减少动效和关闭按钮 |
| `popover` | 修改开关、Esc、重开和外部关闭 |
| `hide_tray`、`cleanup`、`exit_prompt` | 切换选项、取消、重开、确认和关闭 |
| `welcome` | 首步回退边界、下一步、返回、完成与关闭 |
| `fold` | 展开、收起中途反向、开启减少动效后收起 |
| `accordion` | 展开互斥项、中途反向、再点当前项关闭 |
| `stagger` | 首项与末项延迟、展开终点与同步收起 |
| `select`、`keyed` | 下拉初始展开、快速收起、重开、End 与 Enter 选择、外部关闭 |
| `reorder`、`wrap_order` | 按下、跨槽跟随、Esc 取消、松手最终位置、反向拖回、箭头让位动画 |
| `timeline` | 平移、两端调整、最小范围与 Esc 还原 |
| `divider` | 拖出边界、按键丢失取消、宽度上下限 |
| `resizable` | 拖动面板边界、还原尺寸 |
| `resize` | 列宽拖动、Esc 回滚、松手提交、双击复位 |
| `tree`、`groups` | 折叠、重新展开、可见行数与树形子分支 |
| `dock` | 页签跨面板拖放、还原布局及分栏宽度 |
| `grid_layout` | 卡片移动、还原、右下角缩放、再次还原 |
| `editor`、`diff`、`command`、`column_manager`、`filters`、`multiple`、`export_rows`、`cores`、`rules`、`rail`、`editor_panel`、`tray`、`featured`、`facts`、`release`、`outcomes`、`fonts`、`task`、`locks`、`support`、`property_sheet` | 面板入口、动画中间态、内容宽度稳定、边界、关闭和退场 |

在 Windows 实窗中抽查了标题栏、网格、列表、数字步进、日历、配色、图表、弹窗、标签子菜单、列管理、列宽拖动、核心选择、跨行拖动、分隔条和监控样式切换。[截图回归](VISUAL.md)逐项检查两套主题和四档 GPUI 缩放下的预览。这些检查仅覆盖预览和指定的交互分支，其他平台仍需单独验证。
