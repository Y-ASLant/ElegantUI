# Gallery 交互示例索引

[English](GALLERY.en.md) · [使用画廊](docs/gallery-guide.md) · [组件参考](docs/components/README.md)

画廊含 14 类、216 个独立示例。同一控件可展示多种组合和交互。另有 143 个可搜索的图标名称。

运行 `cargo run --locked --example gallery`。在“全部组件”下按 `Ctrl+F` 或 `Ctrl+K` 搜索示例名或英文标识，点击卡片名称查看放大预览和渲染函数。使用 `Esc` 退出弹层或返回目录。

示例引用的状态定义在相应源文件和 [画廊主程序](examples/gallery.rs) 内。独立接入可参考 [普通 GPUI 视图](examples/minimal.rs)。系统操作、设备指标和报告使用示例数据。复制按钮会写入剪贴板。

## 通用控件（12）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [面包屑](examples/gallery/general.rs#L25) | Breadcrumb | 点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。 |
| [链接](examples/gallery/general.rs#L54) | Link | 点击或聚焦后按 Enter 打开应用内说明。示例不访问外部网址。 |
| [分隔线](examples/gallery/general.rs#L77) | Separator | 切换带文字的实线与虚线。也支持垂直分隔线。 |
| [分组框](examples/gallery/general.rs#L126) | GroupBox | 切换自动同步。外框为标题和一组相关控件提供边界。 |
| [属性列表](examples/gallery/general.rs#L154) | DescriptionList | 点击切换横排和竖排，比较标签与值在窄区域内的布局。 |
| [复制按钮](examples/gallery/general.rs#L190) | Clipboard | 点击将 elegant-ui 写入剪贴板，复制成功后显示反馈。 |
| [悬停卡片](examples/gallery/general.rs#L205) | HoverCard | 悬停在成员名上 250 毫秒，移入卡片即可切换关注状态。移出后延迟关闭。 |
| [状态栏](examples/gallery/general.rs#L245) | StatusBar | 点击右侧的连接状态切换离线和已连接。仅在当前会话生效。 |
| [动态播报](examples/gallery/general.rs#L278) | LiveRegion | 点击新增提醒。内容变化会通过无障碍树通知屏幕阅读器，不转移焦点。 |
| [评分](examples/gallery/general.rs#L298) | Rating | 移入星星预览分值，单击或使用键盘更改评分。 |
| [内容标记](examples/gallery/general.rs#L317) | Marker | 在阅读位置和加载状态之间切换。 |
| [文字流光](examples/gallery/general.rs#L353) | ShimmerText | 点击开始播放文字流光，完成后停止。开启减少动效可查看静态显示。 |

## 消息与协作（7）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [附件](examples/gallery/communication.rs#L51) | Attachment | 预览失败、重试、进度和完成状态。点击移除后可还原，不访问磁盘。 |
| [消息气泡](examples/gallery/communication.rs#L97) | Bubble | 切换收到和发出的气泡，观察对齐方向和背景。 |
| [消息](examples/gallery/communication.rs#L131) | Message | 切换发送者，头像、作者、正文和发送方向随之更新。 |
| [消息滚动](examples/gallery/communication.rs#L178) | MessageScroller | 向上滚动后追加消息，观察阅读位置。使用回到底部按钮继续跟随最新消息。 |
| [问卷](examples/gallery/communication.rs#L217) | Questionnaire | 完成两个问题，测试必填校验、上一步和提交。答案仅在示例内保存。 |
| [语音输入](examples/gallery/communication.rs#L292) | SpeechButton | 点击语音按钮启动本地模拟，再次点击停止。使用固定句子，不读取麦克风。 |
| [原生菜单](examples/gallery/communication.rs#L329) | NativeMenu | 打开预览后点击系统菜单，用操作项切换排序方式。由当前平台绘制菜单。 |

## 接口与性能（10）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [统一尺寸](examples/gallery/api.rs#L57) | Control Size | 点击按钮切换小、中、大三档，开关和按钮使用同一套尺寸。 |
| [稳定选项](examples/gallery/api.rs#L88) | Keyed Select | 先选择一项，再反转显示顺序。选中值使用稳定键，顺序变化不会改变选中项。 |
| [输入事件](examples/gallery/api.rs#L118) | Input Change | 输入、粘贴或清空文本，查看字符数更新。 |
| [加载按钮](examples/gallery/api.rs#L143) | Loading Button | 悬停时刷新箭头旋转一圈。点击“检查更新”后蓝色圆环持续旋转，2.4 秒后恢复，期间无法重复点击。仅做本地演示。 |
| [窗口菜单](examples/gallery/api.rs#L170) | Menu | 打开菜单并选择视图。回调使用选项键显示通知。 |
| [窗口对话框](examples/gallery/api.rs#L187) | Dialog | 在普通 GPUI 视图的窗口层确认，关闭后显示通知。 |
| [窗口抽屉](examples/gallery/api.rs#L211) | Dialog Sheet | 打开侧边抽屉，按 Esc 或点击遮罩关闭。 |
| [窗口通知](examples/gallery/api.rs#L235) | Toast Action | 点击通知里的撤销，触发下一条通知。 |
| [万点曲线](examples/gallery/api.rs#L251) | Dense Plot | 在一万个样本中检查尖峰和缺口，悬停查看原值，切换量程观察过渡。 |
| [两万行表格](examples/gallery/api.rs#L288) | Virtual Grid | 点击打开数据，拖动滚动条或点击表头排序。评分列使用自定义热力规则。 |

## 高级组件（20）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [停靠面板](examples/gallery/advanced.rs#L130) | Dock | 打开工作区，拖动页签到边缘拆分面板，或移入另一个标签组。点击还原可重置布局。 |
| [代码编辑器](examples/gallery/advanced.rs#L167) | Editor | 编辑示例代码，试用缩进、撤销和查找。可切换只读模式或还原示例。 |
| [代码差异](examples/gallery/advanced.rs#L235) | Diff | 对照修改前后的文本，切换统一视图与左右分栏，点击行号选择代码。 |
| [命令面板](examples/gallery/advanced.rs#L301) | Command | 按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。 |
| [自由网格](examples/gallery/advanced.rs#L395) | GridLayout | 拖动卡片重新排列，拖右下角调整尺寸，或使用键盘移动。点击还原重置布局。 |
| [富文本](examples/gallery/advanced.rs#L464) | TextView | 切换 Markdown 与 HTML 内容。在预览中选中并复制文字。 |
| [通用图表](examples/gallery/advanced.rs#L499) | Chart | 点击箭头切换图表，悬停查看数据。支持柱状、折线、面积、环形、雷达、蜡烛、桑基、散点和径向条形图。 |
| [轮播](examples/gallery/advanced.rs#L613) | Carousel | 点击箭头或圆点切换，聚焦后可用左右键、Home 和 End 导航。 |
| [树形选择器](examples/gallery/suite.rs#L105) | TreeSelect | 展开工作区，搜索并勾选分支或叶子。父级显示部分选中。 |
| [级联选择器](examples/gallery/suite.rs#L125) | Cascader | 选择设计后异步加载下一级。切换父项会清除后续路径。 |
| [穿梭框](examples/gallery/suite.rs#L159) | TransferList | 勾选列，使用箭头批量移动。顶部复选框可全选当前列表。 |
| [属性编辑器](examples/gallery/suite.rs#L178) | PropertyGrid | 展开和折叠属性组，编辑标题显示与对齐选项。 |
| [可编辑表格](examples/gallery/suite.rs#L201) | DataGrid | 选中单元格后按 Enter 编辑，Esc 取消。按住 Shift 选择区域，支持复制和粘贴。 |
| [日期时间选择器](examples/gallery/suite.rs#L215) | DateTimePicker | 选择截止日期后编辑时分，也可清空。 |
| [掩码输入框](examples/gallery/suite.rs#L235) | MaskedInput | 输入两位字母与四位数字，分隔符自动补全。 |
| [文件拖放区](examples/gallery/suite.rs#L246) | FileDropZone | 拖入文件后仅显示名称。点击模拟传输进度，不读取或上传文件。 |
| [数字输入框](examples/gallery/suite.rs#L283) | NumberInput | 范围 0 到 120，步长 0.25，可编辑两位小数。 |
| [自动补全](examples/gallery/suite.rs#L295) | AutoComplete | 输入前缀等待异步匹配。使用上下方向键选择，回车确认。 |
| [分步引导](examples/gallery/suite.rs#L333) | Tour | 点击开始引导，左右方向键切换步骤，Esc 退出。 |
| [事件时间线](examples/gallery/suite.rs#L364) | Timeline | 点击事件标题展开状态说明，可同时查看多个阶段。 |

## 基础元素（16）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [按钮](examples/gallery/samples.rs#L1761) | Button | 主按钮强调关键操作，普通按钮用于次要操作。点击可查看反馈。 |
| [头像](examples/gallery/controls.rs#L117) | Avatar | 点击头像切换用户，查看姓名缩写、默认头像和在线状态。 |
| [下拉按钮](examples/gallery/controls.rs#L190) | DropdownButton | 使用右侧箭头选择导出格式，点击左侧主操作预览结果。不会写入文件。 |
| [字段标签](examples/gallery/essentials.rs#L242) | Label | 点击必填标签，让关联的输入框获得焦点。 |
| [标签](examples/gallery/essentials.rs#L428) | Tag | 点击标签上的关闭按钮移除标签。点击还原恢复所有标签。 |
| [图标按钮](examples/gallery/samples.rs#L1918) | Icon Button | 悬停查看图标动效和提示。点击图标可以切换选中状态。 |
| [快捷键](examples/gallery/samples.rs#L1951) | Keycaps | 用独立键帽展示组合键。按下这组快捷键可以聚焦画廊搜索。 |
| [行内元素](examples/gallery/samples.rs#L2044) | Inline Text | 把键帽嵌入一句话中，组件随文字换行。 |
| [按钮色调](examples/gallery/inputs.rs#L60) | Tone | 分别点击四种按钮，比较普通、强调、危险和幽灵状态。 |
| [小号按钮](examples/gallery/inputs.rs#L87) | Small Button | 点击加减按钮，比较 24 像素按钮与自定义图标尺寸。 |
| [禁用状态](examples/gallery/inputs.rs#L131) | Disabled | 切换按钮可用状态，禁用时点击不会触发回调。 |
| [文字比例](examples/gallery/more.rs#L541) | Type Scale | 切换局部排版样本的字号，检查标题和正文之间的比例。 |
| [分组工具栏](examples/gallery/integrations.rs#L562) | Toolbar | 点击工具栏中的按钮切换编辑状态，工具组共享控件尺寸。 |
| [按钮组](examples/gallery/families.rs#L112) | ButtonGroup | 切换左对齐、居中和右对齐。组内只保留一个选中项。 |
| [切换按钮](examples/gallery/families.rs#L150) | Toggle | 点击置顶，再次点击取消。也可用空格键切换。 |
| [切换按钮组](examples/gallery/families.rs#L165) | ToggleGroup | 分别切换粗体、斜体和下划线，可以同时启用多项。 |

## 表单输入（30）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [开关](examples/gallery/samples.rs#L1786) | Switch | 切换布尔状态。悬停时滑块会变大，最右侧展示禁用状态。 |
| [输入框](examples/gallery/samples.rs#L1826) | Input | 单行文本输入，支持清空、右键编辑和焦点强调线。 |
| [搜索框](examples/gallery/api.rs#L322) | SearchField | 输入名称筛选示例。点开详情后按 Ctrl+F 聚焦此框，输入后可点击清除按钮。 |
| [时间输入](examples/gallery/controls.rs#L214) | TimeField | 点击时、分或秒后输入数字，左右键切换分段，上下键调整时间。可切换 12 和 24 小时制。 |
| [复选框](examples/gallery/essentials.rs#L73) | Checkbox | 切换图片和文档。全选项会显示部分选中状态，按空格也可以切换。 |
| [单选框](examples/gallery/essentials.rs#L109) | Radio | 选择显示密度，使用方向键切换选项。禁用项会被跳过。 |
| [滑块](examples/gallery/essentials.rs#L137) | Slider | 拖动滑块或按方向键调整音量，右侧同步显示百分比。 |
| [可搜索选择框](examples/gallery/essentials.rs#L160) | Combobox | 按名称或英文标识搜索城市。用方向键选择，回车确认，Esc 关闭。 |
| [多行输入框](examples/gallery/essentials.rs#L172) | Textarea | 输入多行备注，按 Enter 换行，查看实时字符数。 |
| [表单](examples/gallery/essentials.rs#L200) | Form | 留空提交可查看校验提示。填写名称后按 Enter 或点击保存。 |
| [下拉选择](examples/gallery/samples.rs#L1903) | Select | 打开列表，用方向键移动、Enter 确认或 Esc 取消。 |
| [设置卡片](examples/gallery/samples.rs#L2099) | Setting Card | 将标题、说明和控件组合成一行，窄屏下自动换行。 |
| [紧凑选择](examples/gallery/samples.rs#L2119) | Compact Select | 紧凑型选择器适合工具栏，悬停和展开时才显示底色。 |
| [文字开关](examples/gallery/inputs.rs#L157) | Switch · Label | 文字与滑块同步切换，悬停后可见滑块尺寸变化。 |
| [数字步进](examples/gallery/inputs.rs#L169) | Stepper | 长按箭头连续调整，或使用上下键和 Page Up、Page Down。 |
| [快捷键录制](examples/gallery/inputs.rs#L173) | Shortcut Recorder | 点击后按组合键，松开主键提交。Esc 取消，退格键清空。只在示例内生效。 |
| [被覆盖的选择](examples/gallery/inputs.rs#L182) | Superseded Select | 左侧开关控制是否被覆盖。被覆盖的选项仍可更改。 |
| [动态选项](examples/gallery/inputs.rs#L209) | Relisted Select | 重新打开可看到当前选项。试着切换可用集合。 |
| [隐私输入](examples/gallery/inputs.rs#L261) | Masked Input | 输入演示文本，通过眼睛按钮显示或隐藏。请勿输入真实密码。 |
| [日期选择](examples/gallery/patterns.rs#L180) | Date Picker | 打开日历，切换月份并选取日期。 |
| [历史日期范围](examples/gallery/patterns.rs#L193) | Date Range | 打开双月日历，依次选择开始和结束日期。 |
| [颜色选择器](examples/gallery/patterns.rs#L206) | Color Picker | 点击色块选择调色板颜色或输入十六进制颜色。 |
| [字体选择器](examples/gallery/dialogs.rs#L50) | Font Chooser | 打开本机已安装字体列表，用输入框筛选后点击预览。 |
| [日历面板](examples/gallery/integrations.rs#L46) | Calendar | 打开内嵌日历，切换月份并选取日期，完成后可重新打开。 |
| [组合输入框](examples/gallery/families.rs#L191) | InputGroup | 编辑域名，协议前缀保持固定。点击清空可重新输入。 |
| [验证码输入](examples/gallery/families.rs#L226) | OtpInput | 输入六位示例数字，填满后显示提示。退格可修改，示例不会发送数据。 |
| [纵向滑块](examples/gallery/families.rs#L263) | Vertical Slider | 上下拖动调整用量。反向填充显示剩余比例，键盘方向保持不变。 |
| [带单位的输入框](examples/gallery/families.rs#L327) | TextField · Prefix & Suffix | 输入 1 到 60 之间的刷新间隔。超出范围时显示错误边框，前后缀不写入数值。 |
| [可用格式选择](examples/gallery/families.rs#L362) | Select · Disabled Options | 输入 SVG 或位图筛选，回车提交。方向键跳过不可用的 PDF，Esc 取消。 |
| [状态文字与颜色](examples/gallery/families.rs#L411) | Switch · Label Side | 点击开关模拟自动同步。状态文字跟随界面阅读方向，悬停查看说明。 |

## 导航与布局（13）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [分段控件](examples/gallery/samples.rs#L1812) | Segments | 在互斥选项之间切换，选中标记会跟随目标位置和宽度移动。 |
| [手风琴](examples/gallery/controls.rs#L90) | Accordion | 点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。 |
| [分页](examples/gallery/controls.rs#L154) | Pagination | 切换页码，点击省略号跳过一组页码。到达边界时禁用相应箭头。 |
| [可折叠侧栏](examples/gallery/controls.rs#L325) | Sidebar | 点击菜单按钮在图标和文字模式间切换。展开项目查看子项，方向键可移动焦点。 |
| [可调面板](examples/gallery/controls.rs#L389) | Resizable | 拖动中间分隔线调整两侧宽度。点击还原重置左侧宽度。 |
| [标签导航](examples/gallery/samples.rs#L2021) | Navigation | 切换标签，观察下划线指示器的移动。 |
| [折叠面板](examples/gallery/samples.rs#L2130) | Folding | 按内容高度展开或收起，动态效果关闭时立即完成。 |
| [设置章节联动](examples/gallery/patterns.rs#L142) | Section Rail | 从侧栏跳转到某个章节，也可以在右侧滚动查看联动标记。 |
| [侧边导航](examples/gallery/patterns.rs#L247) | Side Navigation | 点击不同项目，竖向指示条会沿着侧栏移动。 |
| [工具栏](examples/gallery/patterns.rs#L292) | Toolbar | 切换列表排列方式或显示筛选状态。 |
| [窗口标题栏](examples/gallery/patterns.rs#L386) | Caption | 打开独立窗口预览三种 Fluent 样式，拖动标题栏或使用系统窗口按钮。 |
| [独立折叠区](examples/gallery/integrations.rs#L74) | Collapsible | 点击标题或按 Enter 展开与收起，快速反向操作时平滑过渡。 |
| [标签栏](examples/gallery/integrations.rs#L398) | TabBar | 切换或拖动标签调整顺序，当前选中项随同移动。 |

## 状态与反馈（17）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [状态标签](examples/gallery/samples.rs#L1839) | State Pill | 用文字和不同颜色的指示点区分状态。 |
| [空状态](examples/gallery/controls.rs#L244) | Empty | 点击新建显示第一条记录，移除后返回空状态。 |
| [骨架屏](examples/gallery/controls.rs#L279) | Skeleton | 切换加载和就绪状态。减少动效时占位图保持静止。 |
| [徽标](examples/gallery/essentials.rs#L265) | Badge | 点击铃铛清空未读数量，点击加号增加数量，超过 99 显示 99+。 |
| [内联提示](examples/gallery/essentials.rs#L297) | Alert | 关闭提示，再点击下一条切换提示类型。 |
| [进度条](examples/gallery/essentials.rs#L329) | Progress | 逐步增加进度，或切换到不确定进度，观察扫动和减少动效时的表现。 |
| [通知](examples/gallery/samples.rs#L1965) | Toast | 点击触发不同类型的通知。悬停可暂停自动关闭。 |
| [对话框](examples/gallery/samples.rs#L1989) | Dialog | 在确认或取消之前保留当前选择。Esc 可关闭对话框。 |
| [工具提示](examples/gallery/samples.rs#L2010) | Tooltip | 将指针停留在帮助按钮上，查看补充说明。 |
| [加载指示器](examples/gallery/samples.rs#L2059) | Spinner | 点击预览三种尺寸的加载动画，3 秒后自动停止。减少动效时显示静态标签。 |
| [换行提示](examples/gallery/inputs.rs#L293) | Wrapping Tooltip | 悬停查看限制宽度的长提示，点击可以复制说明。 |
| [操作通知](examples/gallery/inputs.rs#L310) | Action Toast | 点击后显示带标题、正文和撤销按钮的通知。 |
| [状态切换](examples/gallery/inputs.rs#L331) | State Pill | 点击切换等待、完成和警告状态。 |
| [定位高亮](examples/gallery/inputs.rs#L349) | Setting Highlight | 定位时用强调色描边，在 1.8 秒内恢复原样。 |
| [通知中心](examples/gallery/integrations.rs#L91) | Notification | 推送一条应用内通知，点击关闭或等待自动隐藏。不会发送系统通知。 |
| [自定义提示](examples/gallery/integrations.rs#L605) | Tooltip | 悬停查看带图标的提示内容，点击切换提示文字。 |
| [环形进度](examples/gallery/families.rs#L294) | ProgressCircle | 每次推进 20%，到达 100% 后可重置。 |

## 图表与时间（18）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [折线图](examples/gallery/samples.rs#L1865) | TimePlot | 平滑曲线与虚线叠加。移动指针可对比两组数据的同一时刻。 |
| [进度磁贴](examples/gallery/samples.rs#L2168) | Gauge | 点击磁贴切换完成度，读数和比例条一起过渡。 |
| [矩形树图](examples/gallery/samples.rs#L2197) | Treemap | 面积代表各项权重，点击区块可切换选中状态。 |
| [曲线图例](examples/gallery/plots.rs#L48) | Legend | 点击图例切换第二条虚线的可见性。 |
| [悬停读数](examples/gallery/plots.rs#L83) | Readout | 移动指针，对比同一时刻的数值和垂直指示线。 |
| [缺测区间](examples/gallery/plots.rs#L93) | Hatch | 斜纹标记没有记录的时间。悬停在区间内可查看原因。 |
| [阶梯曲线](examples/gallery/plots.rs#L110) | Step Chart | 悬停在相邻样本之间，读数保持在左侧样本值。 |
| [时间范围刷选](examples/gallery/plots.rs#L162) | Range Brush | 拖动下方选区平移窗口，拖动两端调整跨度。上方曲线同步更新。 |
| [速率刻度](examples/gallery/plots.rs#L250) | Rate Scale | 切换单位，同一组字节速率会使用相应的刻度和上限。 |
| [指标概览](examples/gallery/plots.rs#L278) | Vital | 点击在不同样本量之间切换，左侧文字下方的曲线会逐渐淡出。 |
| [后台绘图准备](examples/gallery/plots.rs#L300) | Prepared Series | 点击在后台计算 4096 个样本的曲线，完成后显示结果。 |
| [比例分布条](examples/gallery/monitors.rs#L154) | Composition | 悬停查看各项比例，点击选取区段。 |
| [多图网格](examples/gallery/more.rs#L92) | Plot Grid | 点击切换图表数量。布局根据可用空间选择行列数，改变布局时卡片会滑动到新位置。 |
| [图框标题](examples/gallery/more.rs#L125) | Core Caption | 点击显示或隐藏图表标题，较窄的图框会自动省略频率。 |
| [活动热图](examples/gallery/more.rs#L175) | Activity Map | 选择一天，读取该日的样本数。无记录的位置显示为灰色。 |
| [历史时间桶](examples/gallery/more.rs#L298) | History Series | 点击切换有无缺测的历史序列。图表由分桶数据生成，悬停读取采样值。 |
| [时间预设](examples/gallery/more.rs#L577) | Range Presets | 切换时间预设，按可用宽度计算分桶宽度和刻度间隔。 |
| [绘图原语](examples/gallery/integrations.rs#L132) | Plot | 切换数据序列，对比使用刻度和绘图原语绘制的结果。 |

## 菜单与弹层（10）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [浮层](examples/gallery/essentials.rs#L390) | Popover | 点击按钮打开浮层，切换其中的开关。按 Esc 或点击外部关闭。 |
| [操作菜单](examples/gallery/layers.rs#L18) | Menu | 点击打开，使用方向键移动、Enter 选择，禁用项自动跳过。 |
| [级联菜单](examples/gallery/layers.rs#L46) | Submenu | 悬停 250 毫秒或点击展开下一层，子菜单会根据窗口边缘改变方向。 |
| [标签子菜单](examples/gallery/layers.rs#L78) | Tabbed Menu | 展开视图菜单后切换标签页，也可以用 Page Up 和 Page Down 切换。 |
| [右键菜单](examples/gallery/layers.rs#L116) | Context Menu | 在按钮上右击或按下按钮，切换菜单里的勾选项。 |
| [模态面板](examples/gallery/layers.rs#L159) | Modal | 观察 96% 起始宽度、250 毫秒入场以及 167 毫秒遮罩。按 Esc 关闭。 |
| [侧边抽屉](examples/gallery/layers.rs#L199) | Sheet | 从右侧滑入，点击遮罩或按 Esc 收起。 |
| [遮罩过渡](examples/gallery/layers.rs#L239) | Scrim | 打开后立即按 Esc，遮罩会从当前透明度开始退出。 |
| [多方向抽屉](examples/gallery/integrations.rs#L342) | Sheet | 选择弹出方向，打开后可调整尺寸，使用遮罩或 Esc 关闭。 |
| [常驻说明浮层](examples/gallery/families.rs#L393) | Popover · Dismissal | 点击查看导出说明。点击外部不会关闭，按 Esc 或再次点击按钮收起。 |

## 表格与列表（16）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [树形控件](examples/gallery/controls.rs#L438) | Tree | 点击文件夹或使用左右键展开和收起，用上下键选择节点。 |
| [可搜索列表](examples/gallery/controls.rs#L448) | List | 搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。 |
| [虚拟列表](examples/gallery/controls.rs#L476) | VirtualList | 滚动浏览一万行不同高度的记录。可直接跳到开头或末尾，点击行选中。 |
| [数据表格](examples/gallery/samples.rs#L2224) | Metric Table | 可滚动的虚拟行。点击表头切换排序，点击行切换选择。 |
| [列宽拖动](examples/gallery/tables.rs#L135) | Resize Column | 拖动表头右边缘调整宽度。双击边缘恢复默认值。 |
| [树形列表](examples/gallery/tables.rs#L139) | Tree Grid | 点击箭头展开子级，也可选择一行后用左右键折叠和展开。 |
| [分组行](examples/gallery/tables.rs#L143) | Group Row | 点击箭头切换组的展开状态。分组使用独立的图标色和背景色。 |
| [冻结首列](examples/gallery/tables.rs#L147) | Pinned Column | 拖动底部滚动条横向查看其他列，项目名保持固定。 |
| [列管理器](examples/gallery/tables.rs#L156) | Column Manager | 勾选可见列、调整顺序并检查表头变化。首列固定显示。 |
| [列筛选器](examples/gallery/tables.rs#L187) | Column Filter | 输入“海报”或“插”，查看匹配的项目。清空后恢复全部行。 |
| [多行选择](examples/gallery/tables.rs#L218) | Multi Select | Ctrl 加选，Shift 选择连续范围，Ctrl+A 全选，Ctrl+C 复制。 |
| [表格复制](examples/gallery/tables.rs#L240) | Copy TSV | 排序或调整列宽后，复制当前顺序的制表符分隔数据。 |
| [热力单元格](examples/gallery/tables.rs#L275) | Heat Cell | 按占比排序观察数值和底色变化，拖动底栏查看速率列。 |
| [列表稳序](examples/gallery/more.rs#L474) | Held Order | 切换保持位置，观察新项目加入后已有条目的顺序。 |
| [分组搜索列表](examples/gallery/integrations.rs#L249) | SearchableList | 在分组列表输入关键词，使用方向键选择条目并按回车确认。 |
| [通用数据表](examples/gallery/integrations.rs#L528) | DataTable | 点击列头排序，拖动列边缘调整宽度。选中单元格后用 Shift 和方向键扩选，再复制所选区域。 |

## 动效与手势（15）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [星标粒子](examples/gallery/inputs.rs#L371) | Star Burst | 切换星标时会旋转回弹，并依次放出五颗小星。 |
| [图标替换](examples/gallery/inputs.rs#L393) | Icon Motion | 悬停查看动作，点击替换图标并观察入场动画。 |
| [拖动排序](examples/gallery/inputs.rs#L408) | Reorder | 拖动左边的握柄，或使用上下按钮。其他项目会平滑让位。 |
| [换行重排](examples/gallery/inputs.rs#L415) | Flow Lines | 跨行拖动项目，或逐个移动。松手后保留新的顺序。 |
| [弹性滚动](examples/gallery/inputs.rs#L422) | Scroll Bounce | 滚动此列表，在边缘继续用触控板滑动，观察内容回弹。 |
| [滚动滑块](examples/gallery/inputs.rs#L445) | Scrollbar | 拖动滑块或按住轨道翻页，观察滑块从 4 像素扩展到 6 像素。 |
| [分栏调整](examples/gallery/inputs.rs#L465) | Divider | 拖动中间分隔条改变右栏宽度。 |
| [纵轴过渡](examples/gallery/plots.rs#L127) | Rescale | 点击切换量程，纵轴按几何比例在 420 毫秒内平滑过渡。 |
| [时间轴缩放](examples/gallery/plots.rs#L208) | Zoom | 点击切换时间范围，观察曲线相对于锚点的等比伸缩。 |
| [页面滑入](examples/gallery/patterns.rs#L214) | Page Slide | 在两个页面间切换，观察从页面方向滑入的 250 毫秒过渡。 |
| [分批展开](examples/gallery/patterns.rs#L332) | Stagger | 依次展开三项设置，收起时一起折叠。 |
| [图层淡入](examples/gallery/more.rs#L147) | Kernel Fade | 点击切换第二层曲线，透明度按图表数量分级变化。 |
| [连续采样](examples/gallery/more.rs#L219) | Live Clock | 点击播放六秒模拟数据。再次点击暂停，减少动效时只显示静态末帧。 |
| [追随新样本](examples/gallery/more.rs#L267) | Reveal | 点击追加数据，最新时间桶在 450 毫秒内逐步显现。 |
| [时间范围交叠](examples/gallery/more.rs#L614) | Crossfade | 点击切换两段数据，观察范围变更时的淡入淡出。 |

## 组合界面（20）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [欢迎引导](examples/gallery/patterns.rs#L63) | Onboarding | 依次浏览步骤，点击圆点直接跳转或返回上一步。 |
| [核心选择器](examples/gallery/patterns.rs#L112) | Core Picker | 按物理核心组选择或单独选择逻辑处理器。选择结果只在本地预览。 |
| [规则编辑器](examples/gallery/patterns.rs#L127) | Rule Editor | 修改指标和阈值，可以还原草稿或保存到本次会话。 |
| [详情信息行](examples/gallery/patterns.rs#L269) | Detail | 点击展开附加字段，第二次点击收起。 |
| [窗口材质](examples/gallery/patterns.rs#L373) | Window Material | 切换当前窗口的背景效果。在“设置 → 外观”中选择云母或亚克力。 |
| [关注列表](examples/gallery/more.rs#L411) | Featured | 输入多个名称，用逗号分隔。可添加、去重或单独移除。 |
| [观察状态](examples/gallery/more.rs#L506) | Watch Status | 依次切换等待、记录、暂停和结束状态，仅演示状态与操作反馈。 |
| [系统强调色](examples/gallery/more.rs#L529) | System Accent | 选择跟随 Windows 强调色或恢复组件库默认颜色，不修改系统设置。 |
| [属性检查器](examples/gallery/more.rs#L652) | Inspector | 在属性和来源标签之间切换。点击复制即可取得当前页的文本。 |
| [诊断摘要](examples/gallery/more.rs#L724) | Support Report | 切换隐藏和显示示例标识，检查导出前的隐私预览。 |
| [更新说明](examples/gallery/more.rs#L762) | Release Notes | 展开变更条目并收起，展示分节说明内容。 |
| [操作结果](examples/gallery/more.rs#L826) | Outcomes | 查看部分成功的示例结果，并重试未完成项。 |
| [任务表单](examples/gallery/dialogs.rs#L69) | Task Form | 填写名称、参数和起始位置，检查输入。示例不执行程序。 |
| [文件占用报告](examples/gallery/dialogs.rs#L81) | Lock Report | 查看示例文件和持有者，点击重新检查切换报告结果。 |
| [托盘可见性](examples/gallery/dialogs.rs#L126) | Tray Visibility | 预览隐藏托盘图标时的提示与确认操作。不会修改系统托盘。 |
| [关闭行为](examples/gallery/dialogs.rs#L170) | Close Prompt | 选择关闭后的示例行为并确认，画廊窗口会保持打开。 |
| [清理选项](examples/gallery/dialogs.rs#L219) | Cleanup | 预览保留设置和清理选项，不会删除任何文件。 |
| [支持报告](examples/gallery/dialogs.rs#L263) | Report Preview | 选择是否包含演示数据，检查报告预览并复制。不会读取系统信息。 |
| [属性页](examples/gallery/dialogs.rs#L312) | Property Sheet | 切换资源与常规属性，通过每一行右侧的复制按钮取值。 |
| [设置页](examples/gallery/integrations.rs#L278) | Settings | 打开设置页，搜索设置、切换字段并查看分组。仅保留当前示例的状态。 |

## 监控面板（12）

| 示例 | 英文标识 | 交互 |
| --- | --- | --- |
| [任务栏样式](examples/gallery/monitors.rs#L48) | Taskbar Strip | 点击依次切换标签、条形、曲线、胶囊和数字。示例不会改变系统任务栏。 |
| [读数矩阵](examples/gallery/monitors.rs#L67) | Matrix | 点击切换展开或精简布局。 |
| [设备列表](examples/gallery/monitors.rs#L84) | Device Rail | 点击不同预览切换详情目标。 |
| [阈值预警](examples/gallery/monitors.rs#L105) | Threshold | 点击切换正常、超出上限和严重超限三种读数。 |
| [预警设置](examples/gallery/monitors.rs#L133) | Threshold Editor | 选择高负载阈值，观察示例读数的警告状态。 |
| [桌面背景](examples/gallery/monitors.rs#L189) | Backdrop | 点击切换夜间、日间和纯白三种背景，检查监控文字的对比度。 |
| [监控布局编辑器](examples/gallery/monitors.rs#L216) | Monitor Editor | 在不同背景中预览条带样式，并拖动条带调整位置。 |
| [托盘弹层](examples/gallery/monitors.rs#L237) | Tray Panel | 打开窗口内的托盘读数面板，切换项目显示。 |
| [桌面悬浮窗](examples/gallery/monitors.rs#L351) | Floating Monitor | 打开一个独立的小窗口，使用真实 GPUI 窗口展示本地模拟读数。 |
| [字节单位](examples/gallery/more.rs#L336) | Byte Unit | 同一容量在 IEC、SI 和传统单位之间切换，不影响其他示例。 |
| [数值格式](examples/gallery/more.rs#L357) | Value Format | 比较标准显示、紧凑单位和一位小数三种写法。 |
| [滚动平均](examples/gallery/more.rs#L387) | Recent Average | 点击采样，显示最近三个样本的算术平均。 |
