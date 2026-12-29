//! Locale for the Gallery shell. Example data remains under each demo's control.
use std::cell::Cell;
thread_local! { static ENGLISH: Cell<bool> = const {Cell::new(false)}; }

pub(super) fn english() -> bool {
    ENGLISH.get()
}

pub(super) fn apply(enabled: bool, cx: &mut gpui_kit::App) {
    ENGLISH.set(enabled);
    super::ui::set_locale(if enabled { "en" } else { "zh-CN" }, cx);
}

pub(super) fn tr(zh: &'static str) -> &'static str {
    if !english() {
        return zh;
    }
    match zh {
        "通用控件" => "Common controls",
        "消息与协作" => "Messaging",
        "接口与性能" => "APIs & performance",
        "高级组件" => "Advanced",
        "基础元素" => "Basics",
        "表单输入" => "Forms",
        "导航与布局" => "Navigation & layout",
        "状态与反馈" => "Status & feedback",
        "图表与时间" => "Charts & time",
        "菜单与弹层" => "Menus & overlays",
        "表格与列表" => "Tables & lists",
        "动效与手势" => "Motion & gestures",
        "组合界面" => "Patterns",
        "监控面板" => "Monitoring",
        "设置" => "Settings",
        "组件画廊" => "Gallery",
        "我的收藏" => "Favorites",
        "图标库" => "Icons",
        "搜索设置" => "Search settings",
        "搜索组件或图标名称" => "Search components or icons",
        "展开侧栏" => "Expand sidebar",
        "收起侧栏" => "Collapse sidebar",
        "切换到浅色模式" => "Switch to light mode",
        "切换到深色模式" => "Switch to dark mode",
        "全部组件" => "All components",
        "组件分类" => "Categories",
        "取消收藏" => "Remove favorite",
        "收藏组件" => "Add favorite",
        "网格" => "Grid",
        "列表" => "List",
        "没有匹配的结果" => "No results",
        "还没有收藏组件" => "No favorites yet",
        "清空搜索" => "Clear search",
        "浏览全部组件" => "Browse components",
        "查看组件与源码" => "View component and source",
        "返回原示例" => "Original demo",
        "配置组件" => "Configure",
        "Rust 示例" => "Rust example",
        "复制依赖" => "Copy dependency",
        "复制代码" => "Copy code",
        "已复制" => "Copied",
        "卡片式" => "Card",
        "分隔式" => "Separated",
        "一体式" => "Integrated",
        "无法定位用户配置目录，设置仅在本次运行期间生效。" => {
            "Settings are available for this session only. The configuration folder could not be located."
        }
        "系统强调色不可用，已使用主题默认色。" => {
            "The system accent is unavailable. Using the theme default."
        }
        "无法读取系统强调色" => "Could not read the system accent",
        "选择界面字体" => "Choose interface font",
        "选择等宽字体" => "Choose monospace font",
        "使用默认字体" => "Use default font",
        "应用" => "Apply",
        "已恢复默认设置" => "Settings restored",
        "恢复默认设置" => "Restore defaults",
        "将恢复外观、字体、动画、渲染和开发者设置。收藏和示例中的内容会保留。" => {
            "Reset appearance, fonts, motion, rendering and developer tools. Keep favorites and sample data."
        }
        "恢复默认" => "Reset",
        "字体" => "Fonts",
        "界面字体" => "Interface font",
        "预览正文、标题和按钮文字。" => "Preview body text, headings and buttons.",
        "等宽字体" => "Monospace font",
        "用于源代码、路径和命令。" => "Used for code, paths and commands.",
        "13 px（默认）" => "13 px (default)",
        "文字大小" => "Text size",
        "调整界面与源代码的基础字号，保留系统显示缩放。" => {
            "Set the base size for the interface and code. System scaling still applies."
        }
        "字体预览　ElegantUI 组件画廊　Aa 0123456789" => {
            "Font preview · ElegantUI Gallery · Aa 0123456789"
        }
        "开发工具" => "Developer tools",
        "开发者模式" => "Developer mode",
        "在“配置组件”中记录最近 40 条事件。关闭后清空事件日志。" => {
            "Keep the last 40 inspector events in memory. Turning this off clears the log."
        }
        "外观" => "Appearance",
        "颜色模式" => "Color mode",
        "浅色" => "Light",
        "深色" => "Dark",
        "跟随系统" => "System",
        "选择浅色、深色或跟随系统外观。" => {
            "Choose a color mode or follow the system."
        }
        "窗口材质" => "Material",
        "当前环境不支持云母或亚克力，已使用实色背景。" => {
            "Mica and Acrylic are unavailable. Using a solid background."
        }
        "系统透明效果不可用或已启用高对比度。恢复后会自动应用原来的材质。" => {
            "Transparency is off or high contrast is on. Your choice will resume when available."
        }
        "高对比度或自定义背景色启用时，窗口使用实色背景。" => {
            "High contrast and custom backgrounds use solid fills."
        }
        "云母和云母 Alt 取色于壁纸，亚克力模糊窗口背后的内容。效果受系统透明设置影响。" => {
            "Mica and Mica Alt use wallpaper colors. Acrylic blurs content behind the window."
        }
        "实色" => "Solid",
        "云母" => "Mica",
        "云母 Alt" => "Mica Alt",
        "亚克力" => "Acrylic",
        "系统强调色" => "System accent",
        "让选中标记、开关和主按钮跟随 Windows 强调色。" => {
            "Use the Windows accent for selection marks, switches and primary buttons."
        }
        "显示帧率" => "Show frame rate",
        "在侧栏底部显示绘制帧率、帧耗时和估算掉帧率。" => {
            "Display FPS, frame work and estimated missed frames in the sidebar."
        }
        "详情分栏" => "Split details",
        "并排显示组件预览和 Rust 代码，可拖动分隔条。空间不足时自动上下排列。" => {
            "Place the preview and Rust code side by side. Drag to resize. Narrow windows stack the panes."
        }
        "窗口样式" => "Window style",
        "默认卡片式直接显示窗口背景。切换预设会保留手动设置。" => {
            "Card shows the window background between cards. Overrides survive preset changes."
        }
        "标题栏高度" => "Title bar height",
        "仅调整顶栏和窗口按钮。搜索框始终位于下方的页面工具栏。" => {
            "Resize the title bar and caption buttons. Search stays in the toolbar below."
        }
        "标题栏分隔线" => "Title bar divider",
        "已手动设置标题栏下方的横线。点击重置可重新跟随窗口样式。" => {
            "This divider is overridden. Reset to follow the window style."
        }
        "标题栏下方的横线跟随窗口样式，切换开关可单独设置。" => {
            "Change the divider below the title bar or follow the window style."
        }
        "侧栏边框" => "Sidebar border",
        "已单独设置侧栏边框。点击重置可重新跟随窗口样式。" => {
            "The sidebar border is overridden. Reset to follow the window style."
        }
        "显示侧栏右侧的竖线，悬浮侧栏使用四周边框。" => {
            "Outline a floating sidebar or draw a divider next to an inline sidebar."
        }
        "标题栏样式" => "Title bar style",
        "让标题栏融入窗口背景，或为标题栏使用独立底色。" => {
            "Blend the title bar with the window or give it its own fill."
        }
        "侧栏布局" => "Sidebar layout",
        "内嵌侧栏贴合窗口边缘，悬浮侧栏与内容区共用边距和圆角。" => {
            "Inline navigation touches the window edge. Floating navigation shares the content margins and corners."
        }
        "内嵌" => "Inline",
        "悬浮" => "Floating",
        "也可使用标题栏的侧栏按钮展开或收起导航。" => {
            "You can also use the sidebar button in the title bar."
        }
        "内容区样式" => "Content style",
        "直接显示窗口背景，或为内容添加独立底色或卡片。" => {
            "Show the window background or use a layer or card."
        }
        "透明" => "Transparent",
        "独立底色" => "Layer",
        "卡片" => "Card",
        "内容区外边距" => "Content margin",
        "调整内容区与标题栏、侧栏和窗口边缘的间距。" => {
            "Set the distance to the title bar, sidebar and window edges."
        }
        "内容区圆角" => "Content radius",
        "调整内容区底色和边框的圆角，选择 0 px 使用直角。" => {
            "Set the content corner radius. Choose 0 px for square corners."
        }
        "内容区边框" => "Content border",
        "沿内容区边缘绘制细线。重置后跟随内容区样式。" => {
            "Show a fine outline. Reset to follow the content style."
        }
        "跟随样式" => "Use preset",
        "主题与布局" => "Theme & layout",
        "强调色" => "Accent",
        "默认蓝" => "Blue",
        "松绿" => "Pine",
        "鸢尾紫" => "Iris",
        "赤陶橙" => "Terracotta",
        "正在使用自定义主题色。选择预设会替换当前颜色。" => {
            "A custom color is active. Choosing a preset replaces it."
        }
        "为深浅主题选择成对的颜色。选择后关闭系统强调色。" => {
            "Pick paired light and dark colors. This turns off the system accent."
        }
        "控件密度" => "Density",
        "调整标准控件的高度，自定义像素尺寸保持不变。" => {
            "Scale standard controls. Explicit pixel sizes stay fixed."
        }
        "紧凑" => "Compact",
        "标准" => "Standard",
        "宽松" => "Comfortable",
        "圆角半径" => "Corner radius",
        "统一控件、设置卡片和弹层的圆角。胶囊和圆形控件保留原有轮廓。" => {
            "Set the corners of controls, cards and overlays. Pills and circles retain their shape."
        }
        "高对比度" => "High contrast",
        "增强文字、焦点和边框对比度，临时停用半透明背景。" => {
            "Increase text, focus and border contrast. Temporarily disable translucent backgrounds."
        }
        "Fluent 设计系统" => "Fluent design",
        "自定义强调色" => "Custom accent",
        "使用色板或十六进制值调整当前模式的主题色。" => {
            "Use the palette or enter a hex value for the current mode."
        }
        "间距比例" => "Spacing",
        "调整控件内边距和相邻元素间隔。" => {
            "Scale padding and gaps between elements."
        }
        "描边宽度" => "Stroke width",
        "调整输入框、按钮和设置卡片的边框。" => {
            "Set the border width of inputs, buttons and settings cards."
        }
        "表面不透明度" => "Surface opacity",
        "调整控件与卡片的背景浓度。" => "Adjust control and card fills.",
        "阴影强度" => "Shadow strength",
        "改变悬浮卡片和弹窗阴影。" => "Adjust shadows on raised cards and popups.",
        "行高" => "Line height",
        "设置正文与多行说明的行距。" => {
            "Set line spacing for body text and descriptions."
        }
        "字重" => "Font weight",
        "设置基础正文字重，保留标题层次。" => {
            "Adjust body text weight while preserving heading hierarchy."
        }
        "动画" => "Motion",
        "窗口过渡动画" => "Window transitions",
        "允许 Windows 在主窗口最小化和还原时使用系统动画。" => {
            "Let Windows animate minimize and restore actions."
        }
        "界面动画" => "Interface motion",
        "控制页面、弹窗、选中标记和图标的动效。关闭后减少动态效果，保留以下偏好。" => {
            "Animate pages, popups, selection marks and icons. Turning this off preserves the settings below."
        }
        "页面切换动画" => "Page transitions",
        "切换分类、布局或示例时，工具栏保持原位，下方内容淡入。" => {
            "Keep the toolbar steady and fade in content when changing pages or layouts."
        }
        "图标动画" => "Icon motion",
        "悬停、按下或切换图标时播放反馈动画。" => {
            "Animate icons on hover, press and change."
        }
        "平滑滚动" => "Smooth scrolling",
        "鼠标滚轮逐渐减速停止，触控板保留系统惯性。" => {
            "Ease wheel scrolling to a stop. Trackpads retain system inertia."
        }
        "动画速度" => "Speed",
        "调整过渡、悬停和弹层的播放速度，保持按键重复及子菜单等待时间。" => {
            "Change the speed of transitions, hover effects and overlays. Key repeat and submenu delays are unchanged."
        }
        "慢速" => "Slow",
        "快速" => "Fast",
        "自动跟随系统刷新。限帧不影响输入响应和动画时长。" => {
            "Follow the display refresh rate. Frame caps preserve input response and animation duration."
        }
        "动画帧率" => "Animation frame rate",
        "自动（跟随屏幕）" => "Auto (display)",
        "节能（30 FPS）" => "Power saver (30 FPS)",
        "均衡（60 FPS）" => "Balanced (60 FPS)",
        "流畅（120 FPS）" => "Smooth (120 FPS)",
        "自定义" => "Custom",
        "自定义帧率" => "Custom limit",
        "可输入 10 至 1000 FPS，实际频率受屏幕刷新率和绘制负载限制。" => {
            "Choose 10–1000 FPS. Display refresh and workload limit the actual rate."
        }
        "曲线动画" => "Chart motion",
        "跟随全局" => "Global",
        "均衡（上限 60 FPS）" => "Balanced (up to 60 FPS)",
        "关闭" => "Off",
        "图表可单独限制为 60 FPS，同时遵守上方的全局帧率上限。" => {
            "Cap charts at 60 FPS within the global frame limit."
        }
        "渲染" => "Rendering",
        "硬件加速" => "Hardware acceleration",
        "关闭后使用 CPU 进行软件渲染，可能增加 CPU 占用。" => {
            "Turning this off uses software rendering and may increase CPU usage."
        }
        "自动" => "Auto",
        "渲染 GPU" => "Rendering GPU",
        "当前窗口使用系统渲染设备，无法切换显卡。" => {
            "The current system renderer does not support switching GPUs."
        }
        "指定设备不可用，已自动回退到可用设备。" => {
            "The requested adapter is unavailable. Using automatic selection."
        }
        "指定硬件加速使用的 GPU。所选显卡不可用时由系统自动选择。" => {
            "Choose an adapter or let the system select an available device."
        }
        "导入主题" => "Import theme",
        "导出主题" => "Export theme",
        "没有匹配的设置" => "No matching settings",
        "清除搜索" => "Clear search",
        "动效实验室" => "Motion lab",
        "曲线 弹簧 贝塞尔 动画 性能 内存 CPU FPS 慢放" => {
            "curve spring bezier motion performance memory CPU FPS slow"
        }
        "仅采样当前进程" => "Current process only",
        "曲线" => "Curve",
        "阻尼弹簧" => "Damped spring",
        "贝塞尔" => "Bezier",
        "预览速度" => "Preview speed",
        "暂停" => "Pause",
        "播放" => "Play",
        "复位" => "Reset",
        "采样中" => "Sampling",
        "采样 0.5 s" => "Sample 0.5 s",
        "待处理" => "Pending",
        "正常" => "Normal",
        "警告" => "Warning",
        "错误" => "Error",
        "忙碌" => "Busy",
        "新建项目" => "New project",
        "导出格式" => "Export format",
        "输入项目名称" => "Enter a project name",
        "搜索文件名称" => "Search files",
        "接收通知" => "Notifications",
        "暂无内容" => "No content",
        "on_change · 文字" => "on_change · Text",
        "属性变更" => "Property changed",
        "布局属性" => "Layout properties",
        "控件属性" => "Properties",
        "重置" => "Reset",
        "导出内容" => "Output",
        "完整程序" => "Program",
        "演示程序" => "Demo",
        "组件代码" => "Component",
        "原始源码" => "Source",
        "Cargo 依赖" => "Cargo",
        "全局主题" => "Theme",
        "切换浅色" => "Use light",
        "切换深色" => "Use dark",
        "文字" => "Text",
        "预览文字" => "Preview text",
        "尺寸" => "Size",
        "迷你" => "Mini",
        "小" => "Small",
        "大" => "Large",
        "样式" => "Style",
        "默认" => "Default",
        "强调" => "Accent",
        "危险" => "Danger",
        "图标" => "Icon",
        "无" => "None",
        "勾选" => "Check",
        "刷新" => "Refresh",
        "收藏" => "Favorite",
        "预览状态" => "Preview state",
        "自然" => "Natural",
        "悬停" => "Hover",
        "按下" => "Pressed",
        "焦点" => "Focus",
        "禁用" => "Disabled",
        "状态" => "Status",
        "中性" => "Neutral",
        "成功" => "Success",
        "评分" => "Rating",
        "行数" => "Lines",
        "数值" => "Value",
        "圆角" => "Radius",
        "配色" => "Color",
        "主题" => "Theme",
        "海蓝" => "Blue",
        "竹绿" => "Green",
        "紫罗兰" => "Violet",
        "赤陶" => "Clay",
        "琥珀" => "Amber",
        "校验失败" => "Invalid",
        "只读" => "Read only",
        "仅描边" => "Outline",
        "横幅" => "Banner",
        "遮盖文字" => "Masked",
        "显示状态" => "Show state",
        "选中" => "Checked",
        "加载中" => "Loading",
        "搜索" => "Search",
        "允许清除" => "Clearable",
        "动态行高" => "Variable height",
        "不选中" => "None",
        "选中项" => "Selection",
        "输入 0 到 1024 的整数，0 表示跟随默认值" => {
            "Enter an integer from 0 to 1024. Zero uses the default."
        }
        "参数值无效，已保留上一次有效的预览和代码" => {
            "Invalid value. The preview and source still use the last valid input."
        }
        "最大宽度" => "Max width",
        "自适应" => "Auto",
        "内边距" => "Padding",
        "对齐" => "Align",
        "左" => "Left",
        "居中" => "Center",
        "右" => "Right",
        "边框" => "Border",
        "强调底色" => "Tint",
        "重置布局" => "Reset layout",
        "常用" => "Common",
        "基础" => "Basics",
        "行为" => "Behavior",
        "事件" => "Events",
        "代码接口" => "Code",
        "外层布局" => "Layout",
        "选项" => "Options",
        "此组合示例使用演示数据，完整程序需要 showcase 功能。" => {
            "This demo uses sample data and requires the showcase feature."
        }
        "外层容器仅用于预览和完整程序，复制组件代码时忽略。" => {
            "The wrapper is included only in the preview and full program."
        }
        "配置类型" => "Type",
        "当前类型在此分组没有独立参数。" => {
            "This type has no properties in this group."
        }
        "API 参数" => "API method",
        "输入参数值" => "Enter a value",
        "参数值" => "Value",
        "重置此项" => "Reset field",
        "用分号分隔键=名称，键前加 ! 禁用。例：png=PNG 图像; !svg=SVG 矢量图" => {
            "Use key=label pairs separated by semicolons. Prefix disabled keys with !."
        }
        "0 跟随默认值，预览范围 1–1024 px" => {
            "0 uses the default. Preview range 1–1024 px."
        }
        "编辑时自动开启搜索。初始提示为「搜索格式」。" => {
            "Editing enables search. The initial hint is Search formats."
        }
        "PNG 图像" => "PNG image",
        "JPEG 图像" => "JPEG image",
        "SVG 矢量图" => "SVG vector",
        "PDF 文档" => "PDF document",
        "请选择格式" => "Choose a format",
        "搜索格式" => "Search formats",
        "选项键和名称不能为空" => "Keys and labels must have a value",
        "选项键不能重复" => "Each key must be unique",
        "稳定键用于保存选择。编辑名称、重排或禁用选项后，预览和代码同步更新。" => {
            "Stable keys preserve selection when you rename or reorder options."
        }
        "分号用于分隔选项，键不能包含等号或以 ! 开头" => {
            "Use semicolons to separate options. Keys cannot contain = or start with !."
        }
        "选项变更" => "Options changed",
        "选项键" => "Key",
        "显示名称" => "Display name",
        "已选中" => "Selected",
        "设为选中" => "Select",
        "启用" => "Enable",
        "上移" => "Up",
        "删除" => "Delete",
        "添加选项" => "Add option",
        "恢复选项" => "Reset options",
        "事件日志" => "Event log",
        "清空" => "Clear",
        "操作预览或修改属性以查看事件" => {
            "Interact with the preview or edit a property to see events."
        }
        "输入文本，留空可传入空字符串" => "Enter text. An empty string is valid.",
        "确认选项时触发，取消不执行" => {
            "Fires when confirmed. Cancelling will not run the action."
        }
        "值变更时回写宿主，命令面板仅报告高亮变化" => {
            "Write changes back to the model. Command reports highlight changes here."
        }
        "清除时由宿主取消选择，不发送空键" => {
            "Clear the host value without emitting an empty key."
        }
        "激活时触发，禁用时不执行" => "Fires on activation unless disabled.",
        "结束拖动时提交最终值" => "Commit the final value when dragging ends.",
        "用户打开或关闭弹层时触发" => "Reports user-driven opening and dismissal.",
        "回调由宿主注册，签名见上方" => {
            "Register a callback in the host using the signature above."
        }
        "通过代码传入实体、插槽、集合或自定义构建参数" => {
            "Supply state, slots, collections or a builder using Rust."
        }
        "运行时操作或查询，由宿主调用" => {
            "Call from your host for a runtime query or action."
        }
        "在视图初始化或构造组件时提供" => {
            "Provide this during initialization or construction."
        }
        "在常用属性中配置" => "Edit in Common.",
        "选择一个参数值" => "Select a value.",
        "构造" => "Constructor",
        "选项列表" => "Options",
        "禁用选项" => "Disabled option",
        "默认选中键" => "Initial key",
        "搜索提示" => "Search hint",
        "占位提示" => "Placeholder",
        "菜单宽度" => "Menu width",
        "菜单最大高度" => "Menu max height",
        "显示外观" => "Appearance",
        "高亮匹配项" => "Highlight matches",
        "滚动回弹" => "Scroll bounce",
        "紧凑模式" => "Compact",
        "标题前缀" => "Title prefix",
        "悬停提示" => "Tooltip",
        "提示延迟" => "Tooltip delay",
        "提示位置" => "Tooltip side",
        "读屏名称" => "Accessible name",
        "无障碍标识" => "Accessibility ID",
        "参与 Tab 导航" => "Tab stop",
        "焦点顺序" => "Tab index",
        "加载图标" => "Loading icon",
        "描边" => "Outline",
        "颜色" => "Color",
        "下拉箭头" => "Dropdown caret",
        "模拟状态" => "Simulated state",
        "校验错误" => "Validation error",
        "不确定状态" => "Indeterminate",
        "按下样式" => "Pressed style",
        "值变化" => "Change",
        "点击" => "Click",
        "清除" => "Clear",
        "确认" => "Confirm",
        "展开变化" => "Open change",
        "提交" => "Submit",
        "释放" => "Release",
        "外部焦点" => "Focus handle",
        "宽度" => "Width",
        "高度" => "Height",
        "间距" => "Gap",
        "上限" => "Maximum",
        "列数" => "Columns",
        "图标尺寸" => "Icon size",
        "文本" => "Text",
        "说明" => "Description",
        "标题" => "Title",
        "错误提示" => "Error message",
        "多选" => "Multiple",
        "单位" => "Unit",
        "值" => "Value",
        "选中索引" => "Selected index",
        "当前页" => "Page",
        "总页数" => "Total pages",
        "键盘交互" => "Keyboard",
        "关闭按钮" => "Close button",
        "点击遮罩关闭" => "Dismiss on outside click",
        "显示" => "Visible",
        "默认展开" => "Initially open",
        "位置" => "Placement",
        "取消" => "Cancel",
        "可搜索" => "Searchable",
        "标签方向" => "Label side",
        "允许选择" => "Selectable",
        "显示标签" => "Show label",
        "布局方向" => "Layout",
        "方向" => "Axis",
        _ => zh,
    }
}

pub(super) fn entry(id: &str) -> (&'static str, &'static str) {
    use std::collections::HashMap;
    static NAMES: std::sync::LazyLock<HashMap<&str, (&str, &str)>> =
        std::sync::LazyLock::new(|| {
            include_str!("entries.en.tsv")
                .lines()
                .map(|line| {
                    let mut cells = line.splitn(3, '\t');
                    let id = cells.next().unwrap();
                    let title = cells.next().expect("English title");
                    let hint = cells.next().expect("English hint");
                    (id, (title, hint))
                })
                .collect()
        });
    NAMES.get(id).copied().unwrap_or(("Example", ""))
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_languages_cover_the_same_examples() {
        let ids: Vec<_> = include_str!("entries.en.tsv")
            .lines()
            .map(|s| s.split('\t').next().unwrap())
            .collect();
        assert_eq!(
            ids,
            super::super::ENTRIES
                .iter()
                .map(|e| e.id)
                .collect::<Vec<_>>()
        );
        for id in ids {
            let (title, description) = super::entry(id);
            assert!(!title.is_empty() && !description.is_empty(), "{id}");
        }
    }
}
