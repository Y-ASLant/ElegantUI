//! The Gallery uses the same locale for navigation, demo data and copied programs.
use std::cell::Cell;
thread_local! { static ENGLISH: Cell<bool> = const {Cell::new(false)}; }

pub(super) fn english() -> bool {
    ENGLISH.get()
}

pub(super) fn name() -> &'static str {
    if english() { "en" } else { "zh-CN" }
}

/// Only used to render a catalog or documentation without a live App.
pub(super) fn scoped<R>(enabled: bool, render: impl FnOnce() -> R) -> R {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ENGLISH.set(self.0);
        }
    }
    let _restore = Restore(ENGLISH.replace(enabled));
    render()
}

pub(super) fn apply(enabled: bool, cx: &mut gpui_kit::App) {
    ENGLISH.set(enabled);
    super::ui::set_locale(name(), cx);
}

pub(super) fn tr(zh: &'static str) -> &'static str {
    if !english() {
        return zh;
    }
    match zh {
        "\n界面布局    网格\n示例数据    12 项\n状态    正常" => {
            "\nLayout    Grid\nSample data    12 items\nStatus    OK"
        }
        "**交互规范**\n\n按 `Esc` 返回目录。" => {
            "**Interaction guidelines**\n\nPress `Esc` to return to the catalog."
        }
        "0 · 空闲" => "0 · Idle",
        "0 表示不指定时长，范围 0–10000 ms" => {
            "Zero uses the default duration. Range 0–10000 ms."
        }
        "0 跟随默认值，预览范围 1–1024 px" => {
            "0 uses the default. Preview range 1–1024 px."
        }
        "1 天" => "1 day",
        "1 小时" => "1 hour",
        "10,000 项" => "10,000 items",
        "12 小时" => "12-hour",
        "12 页 · 2.7 MB" => "12 pages · 2.7 MB",
        "13 px（默认）" => "13 px (default)",
        "24 小时" => "24-hour",
        "5 分钟" => "5 minutes",
        "60% · 点击完成" => "60% · Click to finish",
        "7 天" => "7 days",
        "<p><strong>界面规范</strong></p><p>使用 <em>强调色</em> 标记主操作。</p>" => {
            "<p><strong>Interface guidelines</strong></p><p>Use the <em>accent color</em> for primary actions.</p>"
        }
        "API 参数" => "API method",
        "Cargo 依赖" => "Cargo",
        "ElegantUI · 演示报告" => "ElegantUI · Demo report",
        "Fluent 设计系统" => "Fluent design",
        "JPEG 图像" => "JPEG image",
        "PDF 文档" => "PDF document",
        "PDF（不可用）" => "PDF (unavailable)",
        "PNG 位图" => "PNG image",
        "PNG 图像" => "PNG image",
        "Rust 示例" => "Rust example",
        "SVG 矢量图" => "SVG vector",
        "WebP 位图" => "WebP image",
        "fn greeting(name: &str) -> String {\n    format!(\"你好，{name}\")\n}\n\nfn main() {\n    println!(\"{}\", greeting(\"ElegantUI\"));\n}\n" => {
            "fn greeting(name: &str) -> String {\n    format!(\"Hello, {name}\")\n}\n\nfn main() {\n    println!(\"{}\", greeting(\"ElegantUI\"));\n}\n"
        }
        "on_change · 文字" => "on_change · Text",
        "↑ ↓ 选择    Enter 执行    Esc 取消" => "↑ ↓ Select    Enter Run    Esc Cancel",
        "一" => "One",
        "一位小数" => "One decimal place",
        "一体式" => "Integrated",
        "三" => "Three",
        "上一种图表" => "Previous chart",
        "上方" => "Top",
        "上海" => "Shanghai",
        "上移" => "Up",
        "上限" => "Maximum",
        "下一处改动" => "Next change",
        "下一条提示" => "Next tip",
        "下一种图表" => "Next chart",
        "下划线" => "Underline",
        "下午三点见？" => "Meet at 3 pm?",
        "下拉箭头" => "Dropdown caret",
        "下方" => "Bottom",
        "下载" => "Downloads",
        "不支持的主题文件版本" => "Unsupported theme version",
        "不确定状态" => "Indeterminate",
        "不覆盖，沿用示例构造值" => "No override. Keep the example default.",
        "不选中" => "None",
        "业务回调由宿主注册" => "The host registers business callbacks.",
        "严重" => "Critical",
        "中号" => "Medium",
        "中性" => "Neutral",
        "为屏幕阅读器提供名称，纯图标控件请填写可理解的动作。" => {
            "Give screen readers a name. Use a meaningful action for icon-only controls."
        }
        "为深浅主题选择成对的颜色。选择后关闭系统强调色。" => {
            "Pick paired light and dark colors. This turns off the system accent."
        }
        "主页" => "Home",
        "主题" => "Theme",
        "主题与布局" => "Theme & layout",
        "主题度量超出范围" => "Theme metrics are out of range",
        "也可使用标题栏的侧栏按钮展开或收起导航。" => {
            "You can also use the sidebar button in the title bar."
        }
        "了解，谢谢" => "Got it, thanks",
        "事件" => "Events",
        "事件日志" => "Event log",
        "二" => "Two",
        "云母" => "Mica",
        "云母 Alt" => "Mica Alt",
        "云母和云母 Alt 取色于壁纸，亚克力模糊窗口背后的内容。效果受系统透明设置影响。" => {
            "Mica and Mica Alt use wallpaper colors. Acrylic blurs content behind the window."
        }
        "云端" => "Cloud",
        "五" => "Five",
        "亚克力" => "Acrylic",
        "交互" => "Interaction",
        "交互检查通过" => "Interaction checks passed",
        "交互规范" => "Interaction guidelines",
        "交互设计" => "Interaction design",
        "仅在此窗口预览，不更改画廊设置。" => {
            "Preview in this window only. Gallery settings stay unchanged."
        }
        "仅描边" => "Outline",
        "仅调整顶栏和窗口按钮。搜索框始终位于下方的页面工具栏。" => {
            "Resize the title bar and caption buttons. Search stays in the toolbar below."
        }
        "仅追加固定的演示文字" => "Add only the fixed demo text",
        "仅采样当前进程" => "Current process only",
        "今天" => "Today",
        "从宿主传入类型匹配的集合，重排时保留稳定的键。" => {
            "Pass a collection of the expected type and keep keys stable when reordering."
        }
        "代码差异" => "Code diff",
        "代码接口" => "Code",
        "代码编辑器" => "Code editor",
        "以分号分隔，最多 128 项" => "Separate up to 128 items with semicolons.",
        "件" => "items",
        "任务表单" => "Task form",
        "份" => "copies",
        "会议纪要" => "Meeting minutes",
        "会议记录" => "Meeting notes",
        "传入构建闭包，复用原来的输入实体，避免在 render 中重复订阅。" => {
            "Use a builder closure and reuse the input entity. Subscribe once outside render."
        }
        "传统" => "Traditional",
        "传输中断" => "Transfer interrupted",
        "传输进度" => "Transfer progress",
        "位置" => "Placement",
        "作者" => "Author",
        "使用中" => "In use",
        "使用加号在工作区新建项目。" => "Use the plus button to create a project.",
        "使用实线" => "Use a solid line",
        "使用指南" => "User guide",
        "使用色板或十六进制值调整当前模式的主题色。" => {
            "Use the palette or enter a hex value for the current mode."
        }
        "使用虚线" => "Use a dashed line",
        "使用默认字体" => "Use default font",
        "侧栏布局" => "Sidebar layout",
        "侧栏边框" => "Sidebar border",
        "保存" => "Save",
        "保存到云端" => "Save to cloud",
        "保存文档" => "Save document",
        "保存更改" => "Save changes",
        "保持位置" => "Keep position",
        "保留偏好设置" => "Keep preferences",
        "保留界面语言、配色与布局" => "Keep language, colors and layout",
        "值" => "Value",
        "值变化" => "Change",
        "值变更时通知宿主。受控值由宿主回写，实体保留自身交互状态。" => {
            "The host writes back controlled values. Entities retain their own interaction state."
        }
        "偏好的主题" => "Preferred theme",
        "偏好的布局" => "Preferred layout",
        "偏好设置" => "Preferences",
        "偏高" => "Elevated",
        "停靠面板" => "Dock panels",
        "允许 Windows 在主窗口最小化和还原时使用系统动画。" => {
            "Let Windows animate minimize and restore actions."
        }
        "允许清除" => "Clearable",
        "允许点击" => "Enable clicks",
        "允许选择" => "Selectable",
        "入门指南" => "Getting started",
        "全局主题" => "Theme",
        "全选" => "Select all",
        "全部组件" => "All components",
        "公告" => "Notice",
        "共享了设计规范" => "Shared the design guide",
        "关注" => "Follow",
        "关注列表" => "Watchlist",
        "关闭" => "Off",
        "关闭后使用 CPU 进行软件渲染，可能增加 CPU 占用。" => {
            "Turning this off uses software rendering and may increase CPU usage."
        }
        "关闭按钮" => "Close button",
        "关闭时退出" => "Quit on close",
        "关闭时通知宿主清理状态并恢复焦点。" => {
            "Clean up state and restore focus on close."
        }
        "关闭此开关则默认隐藏到托盘" => "Turn off to minimize to the tray by default",
        "关闭行为" => "Close behavior",
        "关闭面板后保留本次选择" => "Keep this selection when the panel closes",
        "内存" => "Memory",
        "内容区圆角" => "Content radius",
        "内容区外边距" => "Content margin",
        "内容区样式" => "Content style",
        "内容区边框" => "Content border",
        "内容显示时回传可见区域。" => "Reports visible bounds when content appears.",
        "内嵌" => "Inline",
        "内嵌侧栏贴合窗口边缘，悬浮侧栏与内容区共用边距和圆角。" => {
            "Inline navigation touches the window edge. Floating navigation shares the content margins and corners."
        }
        "内边距" => "Padding",
        "再次搜索命令" => "Search again",
        "写入" => "Write",
        "减一" => "Decrease by one",
        "分号用于分隔选项，键不能包含等号或以 ! 开头" => {
            "Use semicolons to separate options. Keys cannot contain = or start with !."
        }
        "分组搜索" => "Grouped search",
        "分钟" => "minutes",
        "分隔式" => "Separated",
        "切换 HTML" => "Show HTML",
        "切换 Markdown" => "Show Markdown",
        "切换减少动效" => "Toggle reduced motion",
        "切换分类、布局或示例时，工具栏保持原位，下方内容淡入。" => {
            "Keep the toolbar steady and fade in content when changing pages or layouts."
        }
        "切换到浅色模式" => "Switch to light mode",
        "切换到深色模式" => "Switch to dark mode",
        "切换数据" => "Switch data",
        "切换时将目标及状态交给宿主处理。" => {
            "Handles the target and state after a toggle."
        }
        "切换明暗主题" => "Switch theme",
        "切换星标" => "Toggle favorite",
        "切换气泡方向" => "Switch bubble direction",
        "切换浅色" => "Use light",
        "切换深色" => "Use dark",
        "切换画廊界面和示例的显示语言。" => {
            "Change the language of Gallery controls and examples."
        }
        "切换网格与列表" => "Switch grid and list",
        "切换量程" => "Change scale",
        "列数" => "Columns",
        "列表" => "List",
        "删除" => "Delete",
        "刷新" => "Refresh",
        "刷新间隔" => "Refresh interval",
        "剪辑" => "Clip",
        "加一" => "Increase by one",
        "加粗" => "Bold",
        "加载中" => "Loading",
        "加载中时显示。请使用图标库中登记的名称。" => {
            "Choose a registered icon to display while loading."
        }
        "加载图标" => "Loading icon",
        "动态" => "Activity",
        "动态行高" => "Variable height",
        "动效与手势" => "Motion & gestures",
        "动效实验室" => "Motion lab",
        "动画" => "Motion",
        "动画帧率" => "Animation frame rate",
        "动画速度" => "Speed",
        "勾选" => "Check",
        "包含示例数据" => "Include sample data",
        "北京" => "Beijing",
        "单位" => "Unit",
        "单位制" => "Units",
        "单击遮罩可关闭此窗口。" => "Click the overlay to close this window.",
        "南京" => "Nanjing",
        "占位提示" => "Placeholder",
        "占比" => "Share",
        "占用" => "Usage",
        "卡片" => "Card",
        "卡片属性" => "Card properties",
        "卡片式" => "Card",
        "危险" => "Danger",
        "原始" => "Original",
        "原始文件" => "Original file",
        "原始源码" => "Source",
        "原生菜单" => "Native menu",
        "原生菜单预览" => "Native menu preview",
        "参与 Tab 导航" => "Tab stop",
        "参数值" => "Value",
        "参数值无效，已保留上一次有效的预览和代码" => {
            "Invalid value. The preview and source still use the last valid input."
        }
        "反转" => "Reverse",
        "发布" => "Release",
        "取消" => "Cancel",
        "取消关注" => "Unfollow",
        "取消操作时通知宿主，不提交当前高亮项。" => {
            "Cancel without committing the highlighted item."
        }
        "取消收藏" => "Remove favorite",
        "句柄" => "Handles",
        "只影响预览，复制时不会写入任何模拟状态。" => {
            "Affects only the preview. Simulated states are excluded from exports."
        }
        "只更改本次示例" => "Applies to this demo only",
        "只读" => "Read only",
        "只读归档" => "Read-only archive",
        "只读预览" => "Read-only preview",
        "只读预览，修改不会保存。" => "Read-only preview. Changes will not be saved.",
        "可以使用鼠标或键盘选择一项" => "Select an item with your mouse or keyboard",
        "可单独预览组件、查看 Rust 源码和收藏常用组件。" => {
            "Preview components, inspect the Rust source and save favorites."
        }
        "可拖动调整列宽，也可以一次选择多行。" => {
            "Drag to resize columns or select multiple rows at once."
        }
        "可拖选时间范围，缺失数据的区间以断线显示。" => {
            "Drag to select a time range. Gaps show missing data."
        }
        "可搜索" => "Searchable",
        "可用" => "Available",
        "可用 Esc 关闭侧栏。" => "Press Esc to close the sidebar.",
        "可输入 10 至 1000 FPS，实际频率受屏幕刷新率和绘制负载限制。" => {
            "Choose 10–1000 FPS. Display refresh and workload limit the actual rate."
        }
        "右" => "Right",
        "右侧" => "Right",
        "右对齐" => "Right",
        "右键试试" => "Right-click here",
        "同一界面内保持唯一且稳定，便于辅助工具定位。" => {
            "Use a stable, unique ID for assistive technology."
        }
        "同步方式" => "Sync method",
        "同步设置" => "Sync settings",
        "同级实例使用不同的稳定 ID。切换文字、状态和语言时保留 ID。" => {
            "Give siblings distinct IDs. Keep them when text, state or language changes."
        }
        "名称" => "Name",
        "启用" => "Enable",
        "周一" => "Mon",
        "周三" => "Wed",
        "周二" => "Tue",
        "周五" => "Fri",
        "周四" => "Thu",
        "命令面板" => "Command palette",
        "四" => "Four",
        "回到底部" => "Jump to bottom",
        "回到开头" => "Jump to start",
        "回复" => "Reply",
        "回调由宿主注册，签名见上方" => {
            "Register a callback in the host using the signature above."
        }
        "图像" => "Images",
        "图标" => "Icon",
        "图标动画" => "Icon motion",
        "图标尺寸" => "Icon size",
        "图标库" => "Icons",
        "图标清单" => "Icon list",
        "图标资源" => "Icon assets",
        "图片" => "Pictures",
        "图表" => "Charts",
        "图表与时间" => "Charts & time",
        "图表可单独限制为 60 FPS，同时遵守上方的全局帧率上限。" => {
            "Cap charts at 60 FPS within the global frame limit."
        }
        "圆角" => "Radius",
        "圆角半径" => "Corner radius",
        "在“配置组件”中记录最近 40 条事件。关闭后清空事件日志。" => {
            "Keep the last 40 inspector events in memory. Turning this off clears the log."
        }
        "在侧栏底部显示绘制帧率、帧耗时和估算掉帧率。" => {
            "Display FPS, frame work and estimated missed frames in the sidebar."
        }
        "在侧栏选择分类，直接试用控件。" => {
            "Select a category in the sidebar to try its controls."
        }
        "在宿主初始化时创建实体或委托，保留到视图关闭，重绘时复用。" => {
            "Create the entity or delegate at initialization. Reuse it until the view closes."
        }
        "在常用属性中为多行选项启用动态测量。" => {
            "Enable dynamic measurement for multiline options under Common."
        }
        "在常用属性中切换。加载中阻止重复激活，导出保留真实值。" => {
            "Toggle under Common. Loading blocks duplicate activation and is exported."
        }
        "在常用属性中启用。清除时调用 on_clear，不生成空键。" => {
            "Enable under Common. Clearing calls on_clear without sending an empty key."
        }
        "在常用属性中配置" => "Edit in Common.",
        "在线" => "Online",
        "在视图初始化或构造组件时提供" => {
            "Provide this during initialization or construction."
        }
        "在闭包中构造自定义内容或连接宿主行为，勿捕获短期借用。" => {
            "Build a custom view or connect a host action in the closure. Avoid short-lived borrows."
        }
        "均衡（60 FPS）" => "Balanced (60 FPS)",
        "均衡（上限 60 FPS）" => "Balanced (up to 60 FPS)",
        "域名" => "Domain",
        "基础" => "Basics",
        "基础元素" => "Basics",
        "填写问卷" => "Take survey",
        "增强文字、焦点和边框对比度，临时停用半透明背景。" => {
            "Increase text, focus and border contrast. Temporarily disable translucent backgrounds."
        }
        "处理结果" => "Results",
        "备注" => "Notes",
        "复位" => "Reset",
        "复制" => "Copy",
        "复制 elegant-ui" => "Copy elegant-ui",
        "复制代码" => "Copy code",
        "复制依赖" => "Copy dependency",
        "复制全部行" => "Copy all rows",
        "复制完成后通知宿主显示反馈。" => "Let the host show feedback after copying.",
        "复制报告" => "Copy report",
        "复制接入示例" => "Copy integration example",
        "复制表格" => "Copy table",
        "复制说明" => "Copy details",
        "外层容器仅用于预览和完整程序，复制组件代码时忽略。" => {
            "The wrapper is included only in the preview and full program."
        }
        "外层布局" => "Layout",
        "外观" => "Appearance",
        "外部焦点" => "Focus handle",
        "多选" => "Multiple",
        "夜间" => "Night",
        "大" => "Large",
        "大号" => "Large",
        "大小 (KB)" => "Size (KB)",
        "大纲" => "Outline",
        "好的，稍后见" => "OK, see you then",
        "子项" => "Child",
        "字体" => "Fonts",
        "字体名称无效" => "Invalid font name",
        "字体预览" => "Font preview",
        "字体预览　ElegantUI 组件画廊　Aa 0123456789" => {
            "Font preview · ElegantUI Gallery · Aa 0123456789"
        }
        "字号须在 12 到 16 之间" => "Font size must be between 12 and 16",
        "字段" => "Fields",
        "字重" => "Font weight",
        "字间距" => "Letter spacing",
        "季度报告" => "Quarterly report",
        "完成" => "Done",
        "完成加载" => "Finish loading",
        "完成审核" => "Finish review",
        "完成度" => "Completion",
        "完成率" => "Completion",
        "完整程序" => "Program",
        "定位" => "Locate",
        "实体继续持有交互状态，回调仅在值变化时更新宿主字段。" => {
            "The entity owns interaction state. The host field updates only when the value changes."
        }
        "实色" => "Solid",
        "容量提醒" => "Capacity alert",
        "宽度" => "Width",
        "宽松" => "Comfortable",
        "对比度" => "Contrast",
        "对照" => "Comparison",
        "对齐" => "Align",
        "对齐方式" => "Alignment",
        "导入主题" => "Import theme",
        "导入主题 JSON" => "Import theme JSON",
        "导出" => "Export",
        "导出主题" => "Export theme",
        "导出会保留原图。按 Esc 关闭说明。" => {
            "Export keeps the original. Press Esc to close."
        }
        "导出内容" => "Output",
        "导出格式" => "Export format",
        "导出进度" => "Export progress",
        "导航与布局" => "Navigation & layout",
        "封面" => "Cover",
        "将恢复外观、字体、动画、渲染和开发者设置。收藏和示例中的内容会保留。" => {
            "Reset appearance, fonts, motion, rendering and developer tools. Keep favorites and sample data."
        }
        "将鼠标停在控件上可查看补充说明。过长的说明会自动换行，保持在窗口范围内。" => {
            "Hover over a control for more information. Long tips wrap to stay within the window."
        }
        "小" => "Small",
        "小号" => "Small",
        "尺寸" => "Size",
        "居中" => "Center",
        "展开侧栏" => "Expand sidebar",
        "展开变化" => "Open change",
        "展开字段" => "Expand fields",
        "展开或折叠侧栏" => "Toggle sidebar",
        "属性" => "Properties",
        "属性变更" => "Property changed",
        "属性页" => "Properties",
        "工作中" => "Working",
        "工作区" => "Workspace",
        "工作日与处理量" => "Items by weekday",
        "工作步骤" => "Workflow steps",
        "左" => "Left",
        "左侧" => "Left",
        "左右分栏" => "Split view",
        "左对齐" => "Left",
        "已保存" => "Saved",
        "已切换主题" => "Theme changed",
        "已切换动效偏好" => "Motion preference changed",
        "已切换布局" => "Layout changed",
        "已单独设置侧栏边框。点击重置可重新跟随窗口样式。" => {
            "The sidebar border is overridden. Reset to follow the window style."
        }
        "已发布" => "Published",
        "已启用" => "Enabled",
        "已填满六位数字" => "All six digits entered",
        "已复制" => "Copied",
        "已复制属性" => "Properties copied",
        "已复制接入示例" => "Integration example copied",
        "已复制表格" => "Table copied",
        "已完成 · 24 KB" => "Complete · 24 KB",
        "已导入主题" => "Theme imported",
        "已导出主题" => "Theme exported",
        "已恢复默认设置" => "Settings restored",
        "已手动设置标题栏下方的横线。点击重置可重新跟随窗口样式。" => {
            "This divider is overridden. Reset to follow the window style."
        }
        "已提交示例答案" => "Sample responses submitted",
        "已撤销" => "Undone",
        "已撤销归档" => "Archive undone",
        "已显示详情" => "Details shown",
        "已清空" => "Cleared",
        "已确认" => "Confirmed",
        "已确认示例选项，未更改系统" => "Sample confirmed. System settings unchanged.",
        "已结束" => "Finished",
        "已触发点击" => "Clicked",
        "已触发链接" => "Link activated",
        "已读到这里" => "Last read",
        "已连接" => "Connected",
        "已选中" => "Selected",
        "布局" => "Layout",
        "布局属性" => "Layout properties",
        "布局方向" => "Layout",
        "布局示例" => "Layout examples",
        "布局规范" => "Layout guide",
        "常用" => "Common",
        "常规" => "General",
        "平滑滚动" => "Smooth scrolling",
        "平铺" => "Tiles",
        "并排显示组件预览和 Rust 代码，可拖动分隔条。空间不足时自动上下排列。" => {
            "Place the preview and Rust code side by side. Drag to resize. Narrow windows stack the panes."
        }
        "幽灵" => "Ghost",
        "广州" => "Guangzhou",
        "应用" => "Apply",
        "开发" => "Development",
        "开发工具" => "Developer tools",
        "开发者模式" => "Developer mode",
        "开始" => "Start",
        "开始引导" => "Start tour",
        "开始读取" => "Start reading",
        "引导完成" => "Tour complete",
        "张" => "sheets",
        "强调" => "Accent",
        "强调底色" => "Tint",
        "强调色" => "Accent",
        "归档" => "Archive",
        "当前文档" => "Current document",
        "当前环境不支持云母或亚克力，已使用实色背景。" => {
            "Mica and Acrylic are unavailable. Using a solid background."
        }
        "当前画廊内容不会受影响。" => "Gallery content is unchanged.",
        "当前窗口使用系统渲染设备，无法切换显卡。" => {
            "The current system renderer does not support switching GPUs."
        }
        "当前类型在此分组没有独立参数。" => {
            "This type has no properties in this group."
        }
        "当前页" => "Page",
        "径向条形图" => "Radial bar chart",
        "待处理" => "Pending",
        "待审核" => "In review",
        "待改" => "To revise",
        "忙碌" => "Busy",
        "快捷键" => "Shortcuts",
        "快速" => "Fast",
        "快速查看" => "Quick view",
        "总页数" => "Total pages",
        "恢复排序" => "Reset sort",
        "恢复选项" => "Reset options",
        "恢复默认" => "Reset",
        "恢复默认设置" => "Restore defaults",
        "悬停" => "Hover",
        "悬停、按下或切换图标时播放反馈动画。" => {
            "Animate icons on hover, press and change."
        }
        "悬停提示" => "Tooltip",
        "悬停目标变化时触发，不提交选择。" => {
            "Reports hover changes without committing a selection."
        }
        "悬浮" => "Floating",
        "慢速" => "Slow",
        "成功" => "Success",
        "成都" => "Chengdu",
        "我" => "Me",
        "我的收藏" => "Favorites",
        "所有输入格填满时通知宿主，校验由宿主完成。" => {
            "The host validates the value after all cells are filled."
        }
        "打开侧栏" => "Open sidebar",
        "打开工作区" => "Open workspace",
        "打开弹窗" => "Open dialog",
        "打开托盘面板" => "Open tray panel",
        "打开抽屉" => "Open sheet",
        "打开数据表" => "Open data table",
        "打开监控窗" => "Open monitor",
        "打开设置" => "Open settings",
        "托盘可见性" => "Tray visibility",
        "折线图" => "Line chart",
        "报告已复制" => "Report copied",
        "报告预览" => "Report preview",
        "拖入文件或模拟传输" => "Drop files or simulate a transfer",
        "拖动边缘调整尺寸。" => "Drag an edge to resize.",
        "持有者" => "Owner",
        "指定硬件加速使用的 GPU。所选显卡不可用时由系统自动选择。" => {
            "Choose an adapter or let the system select an available device."
        }
        "指定设备不可用，已自动回退到可用设备。" => {
            "The requested adapter is unavailable. Using automatic selection."
        }
        "指定鼠标按键按下时触发。" => {
            "Fires when the specified mouse button is pressed."
        }
        "指针进入子项时调用。" => "Fires when the pointer enters an item.",
        "按下" => "Pressed",
        "按下 Enter 时触发，由宿主决定是否继续提交。" => {
            "Fires on Enter. The host decides whether to submit."
        }
        "按下样式" => "Pressed style",
        "按名称" => "By name",
        "按名称排序" => "Sort by name",
        "按大小排序" => "Sort by size",
        "按字节" => "Bytes",
        "按时间" => "By time",
        "按比特" => "Bits",
        "按签名传入" => "Supply the arguments shown",
        "排序" => "Sort",
        "排版" => "Typography",
        "接口与性能" => "APIs & performance",
        "接收通知" => "Notifications",
        "控件密度" => "Density",
        "控件属性" => "Properties",
        "控制必填标识，提交校验由表单处理。" => {
            "Marks the field as required. The form handles validation on submit."
        }
        "控制页面、弹窗、选中标记和图标的动效。关闭后减少动态效果，保留以下偏好。" => {
            "Animate pages, popups, selection marks and icons. Turning this off preserves the settings below."
        }
        "推进" => "Advance",
        "推送通知" => "Send notification",
        "描边" => "Outline",
        "描边宽度" => "Stroke width",
        "提交" => "Submit",
        "提交表单时调用。校验成功后再保存，避免重复提交。" => {
            "Validate before saving and prevent duplicate submissions."
        }
        "提示位置" => "Tooltip side",
        "提示延迟" => "Tooltip delay",
        "提醒" => "Reminders",
        "提醒偏好" => "Reminders",
        "插图" => "Illustration",
        "插画" => "Illustration",
        "插画清单" => "Illustrations",
        "搜索" => "Search",
        "搜索启用后，高亮当前查询的匹配部分。" => {
            "Highlights matches for the current search query."
        }
        "搜索命令" => "Find a command",
        "搜索城市或拼音" => "Search by city or pinyin",
        "搜索提示" => "Search hint",
        "搜索文件名称" => "Search files",
        "搜索格式" => "Search formats",
        "搜索图标名称" => "Search icon names",
        "选择图标" => "Choose an icon",
        "搜索组件或图标名称" => "Search components or icons",
        "搜索设置" => "Search settings",
        "搜索词变化时调用，异步结果应核对请求标识。" => {
            "Check request identity before applying async search results."
        }
        "搜索项目" => "Search projects",
        "搜索项目或文件" => "Search projects or files",
        "搜索项目或类型" => "Search by name or type",
        "撤销" => "Undo",
        "播放" => "Play",
        "操作完成" => "Done",
        "操作预览或修改属性以查看事件" => {
            "Interact with the preview or edit a property to see events."
        }
        "支持报告" => "Support report",
        "收藏" => "Favorite",
        "收藏常用组件" => "Save favorites",
        "收藏组件" => "Add favorite",
        "收起侧栏" => "Collapse sidebar",
        "收起字段" => "Collapse fields",
        "收起更新" => "Show less",
        "改变悬浮卡片和弹窗阴影。" => "Adjust shadows on raised cards and popups.",
        "放大中心" => "Zoom to center",
        "散点图" => "Scatter plot",
        "数值" => "Value",
        "数值格式" => "Number format",
        "数据" => "Data",
        "数据表格" => "Data table",
        "数量" => "Quantity",
        "数量必须是非负整数" => "Quantity must be a nonnegative integer",
        "整理文档" => "Organize files",
        "整理本周…" => "Prepare this week’s…",
        "整理本周简报" => "Prepare this week’s brief",
        "文件" => "File",
        "文件列表" => "Files",
        "文件占用报告" => "File usage",
        "文件名" => "File name",
        "文件夹" => "Folder",
        "文件超过 64 KiB" => "File exceeds 64 KiB",
        "文字" => "Text",
        "文字大小" => "Text size",
        "文字样式" => "Text style",
        "文本" => "Text",
        "文档" => "Documents",
        "文档分类" => "Document categories",
        "文档就绪" => "Document ready",
        "文档属性" => "Document properties",
        "文档已归档" => "Document archived",
        "文档已更新" => "Document updated",
        "文档校对" => "Documentation review",
        "文档预览" => "Document preview",
        "斜体" => "Italic",
        "新增关注名称" => "Add to watchlist",
        "新增提醒" => "Add",
        "新建文件" => "New file",
        "新建文档" => "Create document",
        "新建示例窗口" => "New window",
        "新建项目" => "New project",
        "新文档" => "New document",
        "方向" => "Axis",
        "无" => "None",
        "无匹配格式" => "No matching formats",
        "无构造参数" => "No arguments",
        "无法同步更改" => "Could not sync changes",
        "无法定位用户配置目录，设置仅在本次运行期间生效。" => {
            "Settings are available for this session only. The configuration folder could not be located."
        }
        "无法读取系统强调色" => "Could not read the system accent",
        "无记录" => "No records",
        "无障碍标识" => "Accessibility ID",
        "无需额外功能" => "No additional features",
        "日历" => "Calendar",
        "日期" => "Date",
        "日程" => "Schedule",
        "日间" => "Day",
        "昵称" => "Nickname",
        "显示" => "Visible",
        "显示侧栏右侧的竖线，悬浮侧栏使用四周边框。" => {
            "Outline a floating sidebar or draw a divider next to an inline sidebar."
        }
        "显示名称" => "Display name",
        "显示外观" => "Appearance",
        "显示帧率" => "Show frame rate",
        "显示归档" => "Show archive",
        "显示或隐藏文本" => "Show or hide text",
        "显示提醒" => "Show reminders",
        "显示标签" => "Show label",
        "显示标识" => "Show ID",
        "显示标题" => "Show title",
        "显示状态" => "Show state",
        "显示菜单" => "Show menu",
        "显示详情" => "Show details",
        "显示说明" => "Show details",
        "显示选项" => "Display options",
        "显示遮罩" => "Show overlay",
        "显示配额" => "Show quota",
        "显示预览" => "Show preview",
        "普通" => "Plain",
        "暂停" => "Pause",
        "暂停记录" => "Pause recording",
        "暂无内容" => "No content",
        "暂无文档" => "No documents",
        "曲线" => "Curve",
        "曲线 弹簧 贝塞尔 动画 性能 内存 CPU FPS 慢放" => {
            "curve spring bezier motion performance memory CPU FPS slow"
        }
        "曲线动画" => "Chart motion",
        "更多信息" => "More information",
        "更多更新" => "More updates",
        "更改已保存" => "Changes saved",
        "更新说明" => "Release notes",
        "最大宽度" => "Max width",
        "最近" => "Recent",
        "未启用搜索" => "Search off",
        "未选中" => "No selection",
        "本地" => "Local",
        "本地备份" => "Local backup",
        "本地示例" => "Local example",
        "条目" => "Item",
        "来源" => "Source",
        "杭州" => "Hangzhou",
        "松绿" => "Pine",
        "构建" => "Build",
        "构造" => "Constructor",
        "构造参数" => "Constructor arguments",
        "林晓" => "Xiao Lin",
        "枚" => "icons",
        "查看全部" => "View all",
        "查看导出说明" => "Export details",
        "查看属性" => "View properties",
        "查看收藏" => "View favorites",
        "查看改动" => "View changes",
        "查看示例" => "View example",
        "查看组件与源码" => "View component and source",
        "查看结果" => "View results",
        "查看说明" => "Learn more",
        "柱状图" => "Bar chart",
        "标准" => "Standard",
        "标准对比度" => "Standard",
        "标志.svg" => "Logo.svg",
        "标签方向" => "Label side",
        "标识" => "Logo",
        "标题" => "Title",
        "标题前缀" => "Title prefix",
        "标题栏下方的横线跟随窗口样式，切换开关可单独设置。" => {
            "Change the divider below the title bar or follow the window style."
        }
        "标题栏分隔线" => "Title bar divider",
        "标题栏样式" => "Title bar style",
        "标题栏示例" => "Title bar example",
        "标题栏高度" => "Title bar height",
        "校验失败" => "Invalid",
        "校验错误" => "Validation error",
        "样式" => "Style",
        "样本" => "Sample",
        "桑基图" => "Sankey diagram",
        "检查更新" => "Check for updates",
        "概述" => "Overview",
        "模拟检查完成" => "Simulated check complete",
        "模拟状态" => "Simulated state",
        "模拟结果" => "Simulated result",
        "模拟识别中" => "Listening…",
        "横幅" => "Banner",
        "横排" => "Horizontal",
        "欢迎使用 ElegantUI" => "Welcome to ElegantUI",
        "正在使用自定义主题色。选择预设会替换当前颜色。" => {
            "A custom color is active. Choosing a preset replaces it."
        }
        "正在打开监控预览" => "Opening monitor preview",
        "正在整理文档" => "Organizing documents",
        "正常" => "Normal",
        "正文" => "Body",
        "正文与背景对比度不足 4.5:1" => "Text contrast is below 4.5 to 1",
        "正面" => "Front",
        "此区域可以放置任意 GPUI 元素。" => "This area accepts any GPUI element.",
        "此组合示例使用演示数据，完整程序需要 showcase 功能。" => {
            "This demo uses sample data and requires the showcase feature."
        }
        "每" => "Every",
        "每周处理量" => "Weekly total",
        "每天保留一份副本" => "Keep a daily copy",
        "没有匹配的结果" => "No results",
        "没有匹配的设置" => "No matching settings",
        "没有匹配项" => "No matches",
        "沿内容区边缘绘制细线。重置后跟随内容区样式。" => {
            "Show a fine outline. Reset to follow the content style."
        }
        "沿用示例" => "Use example",
        "沿用示例构造值" => "Use the example default",
        "流畅（120 FPS）" => "Smooth (120 FPS)",
        "浅色" => "Light",
        "测试" => "Testing",
        "测试按钮" => "Test button",
        "浏览" => "Browse",
        "浏览两万行" => "Browse 20,000 rows",
        "浏览全部组件" => "Browse components",
        "浏览次数" => "Views",
        "浏览章节" => "Browse sections",
        "浏览组件" => "Browse components",
        "海报" => "Poster",
        "海报草稿" => "Poster draft",
        "海蓝" => "Blue",
        "消息与协作" => "Messaging",
        "深圳" => "Shenzhen",
        "深色" => "Dark",
        "添加" => "Add",
        "添加选项" => "Add option",
        "添加项目" => "Add project",
        "清理选项" => "Cleanup",
        "清空" => "Clear",
        "清空搜索" => "Clear search",
        "清除" => "Clear",
        "清除搜索" => "Clear search",
        "清除时由宿主取消选择，不发送空键" => {
            "Clear the host value without emitting an empty key."
        }
        "清除样式" => "Clear styles",
        "渲染" => "Rendering",
        "渲染 GPU" => "Rendering GPU",
        "渲染时读字段，用户变更后写回。需要校验或延迟提交时用 on_change。" => {
            "Reads the field when rendering and writes back changes. Use on_change to validate or defer updates."
        }
        "滑块移动时报告新值，持久化可放到 on_release。" => {
            "Reports changes while dragging. Persist the final value in on_release."
        }
        "滚动右侧内容或点击章节名称" => "Scroll on the right or click a section name",
        "滚动回弹" => "Scroll bounce",
        "演示撤销" => "Try undo",
        "演示文本" => "Demo text",
        "演示程序" => "Demo",
        "激活子项时优先调用，避免与父级的导航回调重复执行。" => {
            "Takes precedence over the parent navigation callback."
        }
        "激活时触发，禁用时不执行" => "Fires on activation unless disabled.",
        "灵感" => "Ideas",
        "点亮星标后可在收藏页找到项目。" => {
            "Star an item to find it under Favorites."
        }
        "点击" => "Click",
        "点击切换" => "Click to switch",
        "点击切换批次" => "Click to switch batch",
        "点击对应内容时将目标交给宿主处理。" => {
            "Passes the clicked target to the host."
        }
        "点击左侧标签" => "Click the label on the left",
        "点击差异文本时回调，返回值表示是否已处理。" => {
            "Reports the diff click. Return whether the host handled it."
        }
        "点击星标，在当前会话中快速找到组件。" => {
            "Star a component to find it quickly during this session."
        }
        "点击查看属性" => "Click for details",
        "点击模拟语音" => "Try speech input",
        "点击组件名称，查看对应的 Rust 渲染函数。" => {
            "Click a component name to see its Rust render function."
        }
        "点击遮罩关闭" => "Dismiss on outside click",
        "焦点" => "Focus",
        "焦点顺序" => "Tab index",
        "父级展开键" => "Parent expansion keys",
        "父级显式设置展开键时，优先使用父级状态。" => {
            "Explicit expansion keys on the parent take precedence."
        }
        "版本" => "Version",
        "版本   3" => "Version   3",
        "状态" => "Status",
        "状态   草稿" => "Status   Draft",
        "状态与反馈" => "Status & feedback",
        "独立底色" => "Layer",
        "环形图" => "Donut chart",
        "琥珀" => "Amber",
        "生成曲线" => "Generate curve",
        "用于源代码、路径和命令。" => "Used for code, paths and commands.",
        "用分号分隔 #RRGGBB，最多 32 色" => {
            "Separate up to 32 #RRGGBB colors with semicolons."
        }
        "用分号分隔键=名称，键前加 ! 禁用。例：png=PNG 图像; !svg=SVG 矢量图" => {
            "Use key=label pairs separated by semicolons. Prefix disabled keys with !."
        }
        "用户打开或关闭弹层时触发" => "Reports user-driven opening and dismissal.",
        "用逗号分隔多个名称" => "Separate names with commas",
        "用量" => "Usage",
        "由宿主或示例提供" => "Supplied by the host or example",
        "由宿主持有状态实体，传入引用或克隆句柄。" => {
            "Keep the entity in the host. Pass a reference or clone the handle."
        }
        "由宿主持有稳定的 FocusHandle，重绘时复用。" => {
            "Keep a stable FocusHandle in the host and reuse it across renders."
        }
        "画板" => "Artboard",
        "界面动画" => "Interface motion",
        "界面字体" => "Interface font",
        "界面语言" => "Language",
        "白色" => "White",
        "监控布局" => "Monitor layout",
        "监控面板" => "Monitoring",
        "监控预览" => "Monitor preview",
        "目录" => "Contents",
        "直接显示窗口背景，或为内容添加独立底色或卡片。" => {
            "Show the window background or use a layer or card."
        }
        "短文档" => "Short file",
        "硬件加速" => "Hardware acceleration",
        "确认" => "Confirm",
        "确认后执行所选命令，Esc 不会执行。" => {
            "Run the selected command on confirmation. Esc cancels."
        }
        "确认选择时回传稳定键，由宿主写回。高亮移动与取消不提交。" => {
            "Confirm a stable key and write it back. Highlighting or cancelling makes no change."
        }
        "确认选项" => "Confirm options",
        "确认选项时触发，取消不执行" => {
            "Fires when confirmed. Cancelling will not run the action."
        }
        "示例初值" => "Example default",
        "示例只演示窗口内的确认操作。" => {
            "This example only confirms the action in this window."
        }
        "示例已归档" => "Sample archived",
        "示例文本" => "Sample text",
        "示例用户" => "Demo user",
        "示例设备" => "Sample device",
        "示例选项" => "Example option",
        "示例错误" => "Sample error",
        "禁用" => "Disabled",
        "禁用选项" => "Disabled option",
        "离线" => "Offline",
        "移除" => "Remove",
        "稳定键用于保存选择。编辑名称、重排或禁用选项后，预览和代码同步更新。" => {
            "Stable keys preserve selection when you rename or reorder options."
        }
        "空间" => "Space",
        "窗口" => "Window",
        "窗口材质" => "Material",
        "窗口样式" => "Window style",
        "窗口过渡动画" => "Window transitions",
        "竖排" => "Vertical",
        "章节" => "Sections",
        "竹绿" => "Green",
        "第一项" => "First item",
        "第二项" => "Second item",
        "等宽字体" => "Monospace font",
        "等待" => "Wait",
        "等待中" => "Waiting",
        "等待样本" => "Waiting for data",
        "等待确认" => "Awaiting confirmation",
        "等待重试" => "Waiting to retry",
        "筛选" => "Filter",
        "筛选项目" => "Filter items",
        "筛选项目名称" => "Filter project names",
        "简体中文" => "Simplified Chinese",
        "简报" => "Brief",
        "简短提示" => "Short tip",
        "管理关注" => "Manage watchlist",
        "管理列" => "Manage columns",
        "类型" => "Type",
        "类型   设计稿" => "Type   Design",
        "粗体" => "Bold",
        "粘贴前交给宿主处理，返回值指示是否已处理。" => {
            "Return whether the host has handled the paste."
        }
        "系统强调色" => "System accent",
        "系统强调色不可用，已使用主题默认色。" => {
            "The system accent is unavailable. Using the theme default."
        }
        "系统透明效果不可用或已启用高对比度。恢复后会自动应用原来的材质。" => {
            "Transparency is off or high contrast is on. Your choice will resume when available."
        }
        "素材" => "Assets",
        "索引" => "Index",
        "紧凑" => "Compact",
        "紧凑模式" => "Compact",
        "紫罗兰" => "Violet",
        "线程" => "Threads",
        "组件代码" => "Component",
        "组件分类" => "Categories",
        "组件开发" => "Component development",
        "组件画廊" => "Gallery",
        "组件编译完成" => "Components compiled",
        "组合界面" => "Patterns",
        "结束" => "Finish",
        "结束拖动时提交最终值" => "Commit the final value when dragging ends.",
        "统一控件、设置卡片和弹层的圆角。胶囊和圆形控件保留原有轮廓。" => {
            "Set the corners of controls, cards and overlays. Pills and circles retain their shape."
        }
        "统一视图" => "Unified",
        "继续" => "Resume",
        "缓存" => "Cache",
        "编号　AA-9999" => "ID   AA-9999",
        "编辑" => "Edit",
        "编辑 Rust 示例" => "Edit Rust example",
        "编辑布局" => "Edit layout",
        "编辑常用属性" => "Edit in Common",
        "编辑时自动开启搜索。" => "Editing this enables search.",
        "编辑时自动开启搜索。初始提示为「搜索格式」。" => {
            "Editing enables search. The initial hint is Search formats."
        }
        "编辑网格" => "Edit grid",
        "编辑规则" => "Edit rule",
        "编辑选项" => "Edit options",
        "网格" => "Grid",
        "置顶" => "Pin",
        "背面" => "Back",
        "自动" => "Auto",
        "自动保存" => "Auto save",
        "自动同步" => "Auto sync",
        "自动跟随系统刷新。限帧不影响输入响应和动画时长。" => {
            "Follow the display refresh rate. Frame caps preserve input response and animation duration."
        }
        "自动（跟随屏幕）" => "Auto (display)",
        "自定义" => "Custom",
        "自定义帧率" => "Custom limit",
        "自定义强调色" => "Custom accent",
        "自然" => "Natural",
        "自由网格" => "Freeform grid",
        "自适应" => "Auto",
        "舒适" => "Comfortable",
        "节能（30 FPS）" => "Power saver (30 FPS)",
        "草稿" => "Draft",
        "菜单与弹层" => "Menus & overlays",
        "菜单宽度" => "Menu width",
        "菜单最大高度" => "Menu max height",
        "虚拟表格 · 20,000 行" => "Virtual table · 20,000 rows",
        "蜡烛图" => "Candlestick chart",
        "行为" => "Behavior",
        "行数" => "Lines",
        "行高" => "Line height",
        "表单输入" => "Forms",
        "表格与列表" => "Tables & lists",
        "表面不透明度" => "Surface opacity",
        "被占用" => "In use",
        "西安" => "Xi’an",
        "视图" => "View",
        "警告" => "Warning",
        "计算中" => "Calculating",
        "让标题栏融入窗口背景，或为标题栏使用独立底色。" => {
            "Blend the title bar with the window or give it its own fill."
        }
        "让选中标记、开关和主按钮跟随 Windows 强调色。" => {
            "Use the Windows accent for selection marks, switches and primary buttons."
        }
        "记录中" => "Recording",
        "设为选中" => "Select",
        "设置" => "Settings",
        "设置基础正文字重，保留标题层次。" => {
            "Adjust body text weight while preserving heading hierarchy."
        }
        "设置正文与多行说明的行距。" => {
            "Set line spacing for body text and descriptions."
        }
        "设计" => "Design",
        "设计原则" => "Design principles",
        "设计团队" => "Design team",
        "设计工具" => "Design tool",
        "设计稿" => "Design file",
        "设计稿.svg" => "Design.svg",
        "设计规范" => "Design guide",
        "设计资源" => "Design assets",
        "访客" => "Guest",
        "评分" => "Rating",
        "评审" => "Review",
        "详情" => "Details",
        "详情分栏" => "Split details",
        "详细提示" => "Detailed tip",
        "语法着色可选 syntax-highlighting" => {
            "Optional syntax highlighting with syntax-highlighting"
        }
        "语言" => "Language",
        "说明" => "Description",
        "说明已复制" => "Details copied",
        "请检查名称和数量" => "Check names and item count",
        "请检查输入内容" => "Check your input",
        "展开尚未加载的节点时回传路径，由宿主加载子项。" => {
            "Reports the path of an unloaded node so the host can load its children."
        }
        "请求添加批注时回传差异位置。" => {
            "Reports the diff position when a new annotation is requested."
        }
        "请求确认或取消时触发。返回 false 阻止关闭。" => {
            "Fires on confirm or cancel. Return false to keep the dialog open."
        }
        "请求移除条目时由宿主更新集合。" => {
            "Update the collection when removal is requested."
        }
        "请求重试时重新启动宿主任务。" => {
            "Restart the host task when retry is requested."
        }
        "请输入 1–60 的整数" => "Enter an integer from 1 to 60",
        "请输入项目名称" => "Enter a project name",
        "请选择格式" => "Choose a format",
        "读取" => "Read",
        "读取中" => "Reading",
        "读屏名称" => "Accessible name",
        "读数" => "Reading",
        "调整内容区与标题栏、侧栏和窗口边缘的间距。" => {
            "Set the distance to the title bar, sidebar and window edges."
        }
        "调整内容区底色和边框的圆角，选择 0 px 使用直角。" => {
            "Set the content corner radius. Choose 0 px for square corners."
        }
        "调整控件与卡片的背景浓度。" => "Adjust control and card fills.",
        "调整控件内边距和相邻元素间隔。" => {
            "Scale padding and gaps between elements."
        }
        "调整标准控件的高度，自定义像素尺寸保持不变。" => {
            "Scale standard controls. Explicit pixel sizes stay fixed."
        }
        "调整界面与源代码的基础字号，保留系统显示缩放。" => {
            "Set the base size for the interface and code. System scaling still applies."
        }
        "调整输入框、按钮和设置卡片的边框。" => {
            "Set the border width of inputs, buttons and settings cards."
        }
        "调整过渡、悬停和弹层的播放速度，保持按键重复及子菜单等待时间。" => {
            "Change the speed of transitions, hover effects and overlays. Key repeat and submenu delays are unchanged."
        }
        "调整面板尺寸时报告最新尺寸。" => "Reports the updated panel dimensions.",
        "贝塞尔" => "Bezier",
        "贴纸" => "Sticker",
        "资源" => "Resources",
        "赤陶" => "Clay",
        "赤陶橙" => "Terracotta",
        "跟随全局" => "Global",
        "跟随强调色" => "Use accent color",
        "跟随样式" => "Use preset",
        "跟随系统" => "System",
        "跟随键盘导航策略" => "Use the keyboard navigation policy",
        "跳到末尾" => "Jump to end",
        "输入" => "Text input",
        "输入 0 到 1024 的整数，0 表示跟随默认值" => {
            "Enter an integer from 0 to 1024. Zero uses the default."
        }
        "输入 Fluent 或 Elegant" => "Type Fluent or Elegant",
        "输入参数值" => "Enter a value",
        "输入名称" => "Enter a name",
        "输入命令或英文关键词" => "Type a command or keyword",
        "输入多行备注" => "Enter notes on multiple lines",
        "输入实体发出原始事件时调用，区分编辑和按键确认。" => {
            "Handle raw input events to distinguish editing from confirmation."
        }
        "输入插槽文字。导出的闭包可替换为自定义视图。" => {
            "Enter slot text. Replace the exported closure with a custom view as needed."
        }
        "输入文本，留空可传入空字符串" => "Enter text. An empty string is valid.",
        "输入标题" => "Enter a title",
        "输入项目名称" => "Enter a project name",
        "边框" => "Border",
        "运行中" => "Running",
        "运行时值" => "Runtime value",
        "运行时操作或查询，由宿主调用" => {
            "Call from your host for a runtime query or action."
        }
        "返回" => "Back",
        "返回原示例" => "Original demo",
        "还原" => "Restore",
        "还原布局" => "Reset layout",
        "还原标签" => "Reset tags",
        "还原示例" => "Reset example",
        "还原附件" => "Reset attachment",
        "还没有收藏组件" => "No favorites yet",
        "这是一个应用内链接" => "This link stays in the app",
        "进入草稿" => "Open drafts",
        "进行中" => "In progress",
        "连接网络时同步更改" => "Sync when online",
        "迷你" => "Mini",
        "追加" => "Append",
        "选中" => "Checked",
        "选中候选项时通知宿主，保留稳定键。" => {
            "Notifies the host when a candidate is selected. Preserve the key."
        }
        "选中索引" => "Selected index",
        "选中项" => "Selection",
        "选择一个参数值" => "Select a value.",
        "选择区段" => "Select segment",
        "选择城市" => "Choose a city",
        "选择多行" => "Select rows",
        "选择字体" => "Choose font",
        "选择截止日期和时间" => "Choose deadline",
        "选择文件夹" => "Choose folder",
        "选择日期" => "Choose date",
        "选择时间范围" => "Choose time range",
        "选择核心" => "Choose cores",
        "选择格式" => "Choose format",
        "选择浅色、深色或跟随系统外观。" => {
            "Choose a color mode or follow the system."
        }
        "选择界面字体" => "Choose interface font",
        "选择等宽字体" => "Choose monospace font",
        "选择视图" => "Choose a view",
        "选择颜色" => "Choose color",
        "选项" => "Options",
        "选项列表" => "Options",
        "选项变更" => "Options changed",
        "选项键" => "Key",
        "选项键不能重复" => "Each key must be unique",
        "选项键和名称不能为空" => "Keys and labels must have a value",
        "透明" => "Transparent",
        "通用控件" => "Common controls",
        "通知与撤销" => "Undo notice",
        "通知偏好" => "Notifications",
        "通过 OnChange 特征报告变化，由宿主更新状态。" => {
            "The OnChange trait reports the change for the host to apply."
        }
        "通过代码传入实体、插槽、集合或自定义构建参数" => {
            "Supply state, slots, collections or a builder using Rust."
        }
        "通道 1" => "Channel 1",
        "速率" => "Rate",
        "遮盖文字" => "Masked",
        "配合 Tab 导航使用。-1 跳过，0–32767 指定顺序。" => {
            "Use with Tab navigation. Set -1 to skip or 0–32767 to order."
        }
        "配置类型" => "Type",
        "配置组件" => "Configure",
        "配色" => "Color",
        "配色方案" => "Color scheme",
        "配额" => "Quota",
        "采样" => "Sample",
        "采样 0.5 s" => "Sample 0.5 s",
        "采样中" => "Sampling",
        "释放" => "Release",
        "重新加载" => "Reload",
        "重新填写" => "Start over",
        "重新排序时报告原位置与目标位置。" => {
            "Reports the old and new positions after reordering."
        }
        "重新检查" => "Check again",
        "重置" => "Reset",
        "重置布局" => "Reset layout",
        "重置此项" => "Reset field",
        "重置示例" => "Reset demo",
        "重试未完成项" => "Retry unfinished items",
        "量程 160" => "Scale 160",
        "量程 60" => "Scale 60",
        "错误" => "Error",
        "错误提示" => "Error message",
        "键盘交互" => "Keyboard",
        "长文档" => "Long file",
        "间距" => "Gap",
        "间距比例" => "Spacing",
        "阅读偏好" => "Reading preferences",
        "阅读列表" => "Reading list",
        "阅读指南" => "Read the guide",
        "阅读更新" => "Read updates",
        "阈值" => "Threshold",
        "阴影强度" => "Shadow strength",
        "阻尼弹簧" => "Damped spring",
        "附注" => "Notes",
        "陈雨" => "Yu Chen",
        "隐藏" => "Hide",
        "隐藏后可通过快捷键再次打开窗口" => "Use the shortcut to reopen the window",
        "隐藏托盘图标" => "Hide tray icon",
        "隐藏标识" => "Hide ID",
        "雷达图" => "Radar chart",
        "需先填写悬停提示，范围 1–10000 ms。" => {
            "Set a tooltip first. Range 1–10000 ms."
        }
        "需先选择图标，预览范围 8–64 px。" => "Choose an icon first. Range 8–64 px.",
        "靠右" => "Right",
        "靠左" => "Left",
        "面积图" => "Area chart",
        "音量" => "Volume",
        "页数" => "Pages",
        "页面切换动画" => "Page transitions",
        "项目" => "Project",
        "项目名称" => "Project name",
        "项目文件" => "Project files",
        "项目简报" => "Project brief",
        "项目简报.pdf" => "Project brief.pdf",
        "项目计划" => "Project plan",
        "预览文字" => "Preview text",
        "预览正文、标题和按钮文字。" => "Preview body text, headings and buttons.",
        "预览状态" => "Preview state",
        "预览范围" => "Preview range",
        "预览速度" => "Preview speed",
        "预览遮罩" => "Preview overlay",
        "颜色" => "Color",
        "颜色模式" => "Color mode",
        "首页" => "Home",
        "高亮匹配项" => "Highlight matches",
        "高亮移动时回调，执行命令请用 on_confirm。" => {
            "Only updates the highlight. Use on_confirm to execute."
        }
        "高对比度" => "High contrast",
        "高对比度或自定义背景色启用时，窗口使用实色背景。" => {
            "High contrast and custom backgrounds use solid fills."
        }
        "高度" => "Height",
        "高级" => "Advanced",
        "高级组件" => "Advanced",
        "鸢尾紫" => "Iris",
        "默认" => "Default",
        "默认卡片式直接显示窗口背景。切换预设会保留手动设置。" => {
            "Card shows the window background between cards. Overrides survive preset changes."
        }
        "默认展开" => "Initially open",
        "默认蓝" => "Blue",
        "默认选中键" => "Initial key",
        "鼠标滚轮逐渐减速停止，触控板保留系统惯性。" => {
            "Ease wheel scrolling to a stop. Trackpads retain system inertia."
        }
        "使用帮助" => "Help",
        "保存成功" => "Saved successfully",
        "共享" => "Shared",
        "切换完成度" => "Change completion",
        "同步文档更改" => "Sync document changes",
        "周" => "Week",
        "展开说明" => "Show details",
        "已取消" => "Cancelled",
        "已确认选择" => "Selection confirmed",
        "已禁用" => "Disabled",
        "已触发新建操作" => "Create action triggered",
        "年" => "Year",
        "打开对话框" => "Open dialog",
        "按下 # 确认选择" => "Press # to confirm",
        "提示" => "Tip",
        "收起说明" => "Hide details",
        "新建" => "New",
        "无法保存示例文件" => "Could not save the sample file",
        "日" => "Day",
        "星标" => "Favorite",
        "月" => "Month",
        "有新的消息" => "New message",
        "消息提醒" => "Message alerts",
        "点击组件名称可查看示例源码" => "Click a component name to view its code",
        "确认发布？" => "Publish now?",
        "缩放比例" => "Zoom",
        "聚焦搜索框" => "Focus search box",
        "这次演示不会发送任何内容。" => "This demo sends nothing.",
        "这里是折叠内容" => "This content can be collapsed.",
        "预览加载效果" => "Preview loading",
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

// Kit keeps the locale in a process-wide slot. Only tests changing this
// shared value need to exclude one another. Restore it on failure too.
#[cfg(all(test, feature = "ui-tests"))]
pub(super) fn test_locale_guard() -> impl Drop {
    use std::sync::{Mutex, MutexGuard};
    static LOCALE: Mutex<()> = Mutex::new(());
    struct Restore {
        _guard: MutexGuard<'static, ()>,
        kit: String,
        gallery: bool,
    }
    impl Drop for Restore {
        fn drop(&mut self) {
            gpui_kit::component::set_locale(&self.kit);
            ENGLISH.set(self.gallery);
        }
    }
    let guard = LOCALE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Restore {
        _guard: guard,
        kit: gpui_kit::component::locale().to_string(),
        gallery: english(),
    }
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
