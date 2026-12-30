//! Each function renders the same working example in the catalog and the detail pane.
//! Keep the demos self-contained. The source viewer reads these functions at compile time.
use super::locale::{english as gallery_english, tr};
use super::models::monitor::{self, Gauge};
use super::{Category, Entry, View};
use elegant_ui::ButtonExt as _;
use elegant_ui::component::{
    Button, Disableable, Keycaps, Segment, Segments, Select, SettingCard, Sizable, Spinner, Status,
    StatusPill, Switch, TextField, Toast,
};
use elegant_ui::{
    self as ui, ToastKind, Tone,
    charts::{Series, TimePlot},
    inline::{Align, inline_text, part},
    layout::{self, Placement},
    table::{CellValue, Column, MetricTable, Row},
    treemap::{self, Item},
    widgets,
};
use gpui_kit::*;

macro_rules! demo {
    ($func:ident, $category:ident, $title:literal, $api:literal, $description:literal) => {
        Entry {
            id: stringify!($func),
            category: Category::$category,
            title: $title,
            api: $api,
            description: $description,
            render: $func,
            module: "samples",
            file: include_str!("samples.rs"),
        }
    };
}

macro_rules! example {
    ($module:ident,$func:ident,$category:ident,$title:literal,$api:literal,$description:literal) => {
        Entry {
            id: stringify!($func),
            category: Category::$category,
            title: $title,
            api: $api,
            description: $description,
            render: super::$module::$func,
            module: stringify!($module),
            file: include_str!(concat!(stringify!($module), ".rs")),
        }
    };
}
pub(super) const ENTRIES: &[Entry] = &[
    demo!(
        button,
        Basic,
        "按钮",
        "Button",
        "主按钮强调关键操作，普通按钮用于次要操作。点击可查看反馈。"
    ),
    demo!(
        switch,
        Form,
        "开关",
        "Switch",
        "切换布尔状态。悬停时滑块会变大，最右侧展示禁用状态。"
    ),
    demo!(
        segments,
        Navigation,
        "分段控件",
        "Segments",
        "在互斥选项之间切换，选中标记会跟随目标位置和宽度移动。"
    ),
    demo!(
        input,
        Form,
        "输入框",
        "Input",
        "单行文本输入，支持清空、右键编辑和焦点强调线。"
    ),
    example!(
        api,
        search_field,
        Form,
        "搜索框",
        "SearchField",
        "输入名称筛选示例。点开详情后按 Ctrl+F 聚焦此框，输入后可点击清除按钮。"
    ),
    demo!(
        pill,
        Feedback,
        "状态标签",
        "State Pill",
        "用文字和不同颜色的指示点区分状态。"
    ),
    example!(
        advanced,
        dock,
        Advanced,
        "停靠面板",
        "Dock",
        "打开工作区，拖动页签到边缘拆分面板，或移入另一个标签组。点击还原可重置布局。"
    ),
    example!(
        advanced,
        editor,
        Advanced,
        "代码编辑器",
        "Editor",
        "编辑示例代码，试用缩进、撤销和查找。可切换只读模式或还原示例。"
    ),
    example!(
        advanced,
        diff,
        Advanced,
        "代码差异",
        "Diff",
        "对照修改前后的文本，切换统一视图与左右分栏，点击行号选择代码。"
    ),
    example!(
        advanced,
        command,
        Advanced,
        "命令面板",
        "Command",
        "按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。"
    ),
    example!(
        advanced,
        grid_layout,
        Advanced,
        "自由网格",
        "GridLayout",
        "拖动卡片重新排列，拖右下角调整尺寸，或使用键盘移动。点击还原重置布局。"
    ),
    example!(
        advanced,
        text_view,
        Advanced,
        "富文本",
        "TextView",
        "切换 Markdown 与 HTML 内容。在预览中选中并复制文字。"
    ),
    example!(
        advanced,
        chart,
        Advanced,
        "通用图表",
        "Chart",
        "点击箭头切换图表，悬停查看数据。支持柱状、折线、面积、环形、雷达、蜡烛、桑基、散点和径向条形图。"
    ),
    example!(
        advanced,
        carousel,
        Advanced,
        "轮播",
        "Carousel",
        "点击箭头或圆点切换，聚焦后可用左右键、Home 和 End 导航。"
    ),
    example!(
        controls,
        accordion,
        Navigation,
        "手风琴",
        "Accordion",
        "点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。"
    ),
    example!(
        controls,
        avatar,
        Basic,
        "头像",
        "Avatar",
        "点击头像切换用户，查看姓名缩写、默认头像和在线状态。"
    ),
    example!(
        controls,
        pagination,
        Navigation,
        "分页",
        "Pagination",
        "切换页码，点击省略号跳过一组页码。到达边界时禁用相应箭头。"
    ),
    example!(
        controls,
        dropdown_button,
        Basic,
        "下拉按钮",
        "DropdownButton",
        "使用右侧箭头选择导出格式，点击左侧主操作预览结果。不会写入文件。"
    ),
    example!(
        controls,
        time_field,
        Form,
        "时间输入",
        "TimeField",
        "点击时、分或秒后输入数字，左右键切换分段，上下键调整时间。可切换 12 和 24 小时制。"
    ),
    example!(
        controls,
        empty_state,
        Feedback,
        "空状态",
        "Empty",
        "点击新建显示第一条记录，移除后返回空状态。"
    ),
    example!(
        controls,
        skeleton,
        Feedback,
        "骨架屏",
        "Skeleton",
        "切换加载和就绪状态。减少动效时占位图保持静止。"
    ),
    example!(
        controls,
        side_menu,
        Navigation,
        "可折叠侧栏",
        "Sidebar",
        "点击菜单按钮在图标和文字模式间切换。展开项目查看子项，方向键可移动焦点。"
    ),
    example!(
        controls,
        resizable,
        Navigation,
        "可调面板",
        "Resizable",
        "拖动中间分隔线调整两侧宽度。点击还原重置左侧宽度。"
    ),
    example!(
        controls,
        tree_view,
        Tables,
        "树形控件",
        "Tree",
        "点击文件夹或使用左右键展开和收起，用上下键选择节点。"
    ),
    example!(
        controls,
        list_view,
        Tables,
        "可搜索列表",
        "List",
        "搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。"
    ),
    example!(
        controls,
        virtual_list,
        Tables,
        "虚拟列表",
        "VirtualList",
        "滚动浏览一万行不同高度的记录。可直接跳到开头或末尾，点击行选中。"
    ),
    example!(
        essentials,
        checkbox,
        Form,
        "复选框",
        "Checkbox",
        "切换图片和文档。全选项会显示部分选中状态，按空格也可以切换。"
    ),
    example!(
        essentials,
        radio,
        Form,
        "单选框",
        "Radio",
        "选择显示密度，使用方向键切换选项。禁用项会被跳过。"
    ),
    example!(
        essentials,
        slider,
        Form,
        "滑块",
        "Slider",
        "拖动滑块或按方向键调整音量，右侧同步显示百分比。"
    ),
    example!(
        essentials,
        combobox,
        Form,
        "可搜索选择框",
        "Combobox",
        "按名称或英文标识搜索城市。用方向键选择，回车确认，Esc 关闭。"
    ),
    example!(
        essentials,
        textarea,
        Form,
        "多行输入框",
        "Textarea",
        "输入多行备注，按 Enter 换行，查看实时字符数。"
    ),
    example!(
        essentials,
        form,
        Form,
        "表单",
        "Form",
        "留空提交可查看校验提示。填写名称后按 Enter 或点击保存。"
    ),
    example!(
        essentials,
        label,
        Basic,
        "字段标签",
        "Label",
        "点击必填标签，让关联的输入框获得焦点。"
    ),
    example!(
        essentials,
        badge,
        Feedback,
        "徽标",
        "Badge",
        "点击铃铛清空未读数量，点击加号增加数量，超过 99 显示 99+。"
    ),
    example!(
        essentials,
        alert,
        Feedback,
        "内联提示",
        "Alert",
        "关闭提示，再点击下一条切换提示类型。"
    ),
    example!(
        essentials,
        progress,
        Feedback,
        "进度条",
        "Progress",
        "逐步增加进度，或切换到不确定进度，观察扫动和减少动效时的表现。"
    ),
    example!(
        essentials,
        popover,
        Layers,
        "浮层",
        "Popover",
        "点击按钮打开浮层，切换其中的开关。按 Esc 或点击外部关闭。"
    ),
    example!(
        essentials,
        tag,
        Basic,
        "标签",
        "Tag",
        "点击标签上的关闭按钮移除标签。点击还原恢复所有标签。"
    ),
    demo!(
        plot,
        Data,
        "折线图",
        "TimePlot",
        "平滑曲线与虚线叠加。移动指针可对比两组数据的同一时刻。"
    ),
    demo!(
        select,
        Form,
        "下拉选择",
        "Select",
        "打开列表，用方向键移动、Enter 确认或 Esc 取消。"
    ),
    demo!(
        icon_buttons,
        Basic,
        "图标按钮",
        "Icon Button",
        "悬停查看图标动效和提示。点击图标可以切换选中状态。"
    ),
    demo!(
        keycaps,
        Basic,
        "快捷键",
        "Keycaps",
        "用独立键帽展示组合键。按下这组快捷键可以聚焦画廊搜索。"
    ),
    demo!(
        toast,
        Feedback,
        "通知",
        "Toast",
        "点击触发不同类型的通知。悬停可暂停自动关闭。"
    ),
    demo!(
        dialog,
        Feedback,
        "对话框",
        "Dialog",
        "在确认或取消之前保留当前选择。Esc 可关闭对话框。"
    ),
    demo!(
        tooltip,
        Feedback,
        "工具提示",
        "Tooltip",
        "将指针停留在帮助按钮上，查看补充说明。"
    ),
    demo!(
        tabs,
        Navigation,
        "标签导航",
        "Navigation",
        "切换标签，观察下划线指示器的移动。"
    ),
    demo!(
        keys_inline,
        Basic,
        "行内元素",
        "Inline Text",
        "把键帽嵌入一句话中，组件随文字换行。"
    ),
    demo!(
        loading,
        Feedback,
        "加载指示器",
        "Spinner",
        "点击预览三种尺寸的加载动画，3 秒后自动停止。减少动效时显示静态标签。"
    ),
    demo!(
        setting,
        Form,
        "设置卡片",
        "Setting Card",
        "将标题、说明和控件组合成一行，窄屏下自动换行。"
    ),
    demo!(
        compact,
        Form,
        "紧凑选择",
        "Compact Select",
        "紧凑型选择器适合工具栏，悬停和展开时才显示底色。"
    ),
    demo!(
        fold,
        Navigation,
        "折叠面板",
        "Folding",
        "按内容高度展开或收起，动态效果关闭时立即完成。"
    ),
    demo!(
        gauge,
        Data,
        "进度磁贴",
        "Gauge",
        "点击磁贴切换完成度，读数和比例条一起过渡。"
    ),
    demo!(
        tiles,
        Data,
        "矩形树图",
        "Treemap",
        "面积代表各项权重，点击区块可切换选中状态。"
    ),
    demo!(
        table,
        Tables,
        "数据表格",
        "Metric Table",
        "可滚动的虚拟行。点击表头切换排序，点击行切换选择。"
    ),
    example!(
        inputs,
        tones,
        Basic,
        "按钮色调",
        "Tone",
        "分别点击四种按钮，比较普通、强调、危险和幽灵状态。"
    ),
    example!(
        inputs,
        small,
        Basic,
        "小号按钮",
        "Small Button",
        "点击加减按钮，比较 24 像素按钮与自定义图标尺寸。"
    ),
    example!(
        inputs,
        disabled,
        Basic,
        "禁用状态",
        "Disabled",
        "切换按钮可用状态，禁用时点击不会触发回调。"
    ),
    example!(
        inputs,
        toggle,
        Form,
        "文字开关",
        "Switch · Label",
        "文字与滑块同步切换，悬停后可见滑块尺寸变化。"
    ),
    example!(
        inputs,
        stepper,
        Form,
        "数字步进",
        "Stepper",
        "长按箭头连续调整，或使用上下键和 Page Up、Page Down。"
    ),
    example!(
        inputs,
        recorder,
        Form,
        "快捷键录制",
        "Shortcut Recorder",
        "点击后按组合键，松开主键提交。Esc 取消，退格键清空。只在示例内生效。"
    ),
    example!(
        inputs,
        overridden,
        Form,
        "被覆盖的选择",
        "Superseded Select",
        "左侧开关控制是否被覆盖。被覆盖的选项仍可更改。"
    ),
    example!(
        inputs,
        relisted,
        Form,
        "动态选项",
        "Relisted Select",
        "重新打开可看到当前选项。试着切换可用集合。"
    ),
    example!(
        inputs,
        secret,
        Form,
        "隐私输入",
        "Masked Input",
        "输入演示文本，通过眼睛按钮显示或隐藏。请勿输入真实密码。"
    ),
    example!(
        inputs,
        multi_hint,
        Feedback,
        "换行提示",
        "Wrapping Tooltip",
        "悬停查看限制宽度的长提示，点击可以复制说明。"
    ),
    example!(
        inputs,
        action_toast,
        Feedback,
        "操作通知",
        "Action Toast",
        "点击后显示带标题、正文和撤销按钮的通知。"
    ),
    example!(
        inputs,
        status,
        Feedback,
        "状态切换",
        "State Pill",
        "点击切换等待、完成和警告状态。"
    ),
    example!(
        inputs,
        locate,
        Feedback,
        "定位高亮",
        "Setting Highlight",
        "定位时用强调色描边，在 1.8 秒内恢复原样。"
    ),
    example!(
        inputs,
        star,
        Motion,
        "星标粒子",
        "Star Burst",
        "切换星标时会旋转回弹，并依次放出五颗小星。"
    ),
    example!(
        inputs,
        animated_icon,
        Motion,
        "图标替换",
        "Icon Motion",
        "悬停查看动作，点击替换图标并观察入场动画。"
    ),
    example!(
        inputs,
        reorder,
        Motion,
        "拖动排序",
        "Reorder",
        "拖动左边的握柄，或使用上下按钮。其他项目会平滑让位。"
    ),
    example!(
        inputs,
        wrap_order,
        Motion,
        "换行重排",
        "Flow Lines",
        "跨行拖动项目，或逐个移动。松手后保留新的顺序。"
    ),
    example!(
        inputs,
        elastic,
        Motion,
        "弹性滚动",
        "Scroll Bounce",
        "滚动此列表，在边缘继续用触控板滑动，观察内容回弹。"
    ),
    example!(
        inputs,
        scroll_thumb,
        Motion,
        "滚动滑块",
        "Scrollbar",
        "拖动滑块或按住轨道翻页，观察滑块从 4 像素扩展到 6 像素。"
    ),
    example!(
        inputs,
        divider,
        Motion,
        "分栏调整",
        "Divider",
        "拖动中间分隔条改变右栏宽度。"
    ),
    example!(
        layers,
        flyout,
        Layers,
        "操作菜单",
        "Menu",
        "点击打开，使用方向键移动、Enter 选择，禁用项自动跳过。"
    ),
    example!(
        layers,
        submenu,
        Layers,
        "级联菜单",
        "Submenu",
        "悬停 250 毫秒或点击展开下一层，子菜单会根据窗口边缘改变方向。"
    ),
    example!(
        layers,
        tabbed_menu,
        Layers,
        "标签子菜单",
        "Tabbed Menu",
        "展开视图菜单后切换标签页，也可以用 Page Up 和 Page Down 切换。"
    ),
    example!(
        layers,
        context_menu,
        Layers,
        "右键菜单",
        "Context Menu",
        "在按钮上右击或按下按钮，切换菜单里的勾选项。"
    ),
    example!(
        layers,
        modal,
        Layers,
        "模态面板",
        "Modal",
        "观察 96% 起始宽度、250 毫秒入场以及 167 毫秒遮罩。按 Esc 关闭。"
    ),
    example!(
        layers,
        sheet,
        Layers,
        "侧边抽屉",
        "Sheet",
        "从右侧滑入，点击遮罩或按 Esc 收起。"
    ),
    example!(
        layers,
        scrim,
        Layers,
        "遮罩过渡",
        "Scrim",
        "打开后立即按 Esc，遮罩会从当前透明度开始退出。"
    ),
    example!(
        tables,
        resize,
        Tables,
        "列宽拖动",
        "Resize Column",
        "拖动表头右边缘调整宽度。双击边缘恢复默认值。"
    ),
    example!(
        tables,
        tree,
        Tables,
        "树形列表",
        "Tree Grid",
        "点击箭头展开子级，也可选择一行后用左右键折叠和展开。"
    ),
    example!(
        tables,
        groups,
        Tables,
        "分组行",
        "Group Row",
        "点击箭头切换组的展开状态。分组使用独立的图标色和背景色。"
    ),
    example!(
        tables,
        pinned,
        Tables,
        "冻结首列",
        "Pinned Column",
        "拖动底部滚动条横向查看其他列，项目名保持固定。"
    ),
    example!(
        tables,
        column_manager,
        Tables,
        "列管理器",
        "Column Manager",
        "勾选可见列、调整顺序并检查表头变化。首列固定显示。"
    ),
    example!(
        tables,
        filters,
        Tables,
        "列筛选器",
        "Column Filter",
        "输入“海报”或“插”，查看匹配的项目。清空后恢复全部行。"
    ),
    example!(
        tables,
        multiple,
        Tables,
        "多行选择",
        "Multi Select",
        "Ctrl 加选，Shift 选择连续范围，Ctrl+A 全选，Ctrl+C 复制。"
    ),
    example!(
        tables,
        export_rows,
        Tables,
        "表格复制",
        "Copy TSV",
        "排序或调整列宽后，复制当前顺序的制表符分隔数据。"
    ),
    example!(
        tables,
        heat_cells,
        Tables,
        "热力单元格",
        "Heat Cell",
        "按占比排序观察数值和底色变化，拖动底栏查看速率列。"
    ),
    example!(
        plots,
        legend,
        Data,
        "曲线图例",
        "Legend",
        "点击图例切换第二条虚线的可见性。"
    ),
    example!(
        plots,
        readout,
        Data,
        "悬停读数",
        "Readout",
        "移动指针，对比同一时刻的数值和垂直指示线。"
    ),
    example!(
        plots,
        hatching,
        Data,
        "缺测区间",
        "Hatch",
        "斜纹标记没有记录的时间。悬停在区间内可查看原因。"
    ),
    example!(
        plots,
        steps,
        Data,
        "阶梯曲线",
        "Step Chart",
        "悬停在相邻样本之间，读数保持在左侧样本值。"
    ),
    example!(
        plots,
        rescale,
        Motion,
        "纵轴过渡",
        "Rescale",
        "点击切换量程，纵轴按几何比例在 420 毫秒内平滑过渡。"
    ),
    example!(
        plots,
        timeline,
        Data,
        "时间范围刷选",
        "Range Brush",
        "拖动下方选区平移窗口，拖动两端调整跨度。上方曲线同步更新。"
    ),
    example!(
        plots,
        zoom,
        Motion,
        "时间轴缩放",
        "Zoom",
        "点击切换时间范围，观察曲线相对于锚点的等比伸缩。"
    ),
    example!(
        plots,
        rate,
        Data,
        "速率刻度",
        "Rate Scale",
        "切换单位，同一组字节速率会使用相应的刻度和上限。"
    ),
    example!(
        plots,
        vitals,
        Data,
        "指标概览",
        "Vital",
        "点击在不同样本量之间切换，左侧文字下方的曲线会逐渐淡出。"
    ),
    example!(
        plots,
        worker,
        Data,
        "后台绘图准备",
        "Prepared Series",
        "点击在后台计算 4096 个样本的曲线，完成后显示结果。"
    ),
    example!(
        patterns,
        welcome,
        Patterns,
        "欢迎引导",
        "Onboarding",
        "依次浏览步骤，点击圆点直接跳转或返回上一步。"
    ),
    example!(
        patterns,
        cores,
        Patterns,
        "核心选择器",
        "Core Picker",
        "按物理核心组选择或单独选择逻辑处理器。选择结果只在本地预览。"
    ),
    example!(
        patterns,
        rules,
        Patterns,
        "规则编辑器",
        "Rule Editor",
        "修改指标和阈值，可以还原草稿或保存到本次会话。"
    ),
    example!(
        patterns,
        rail,
        Navigation,
        "设置章节联动",
        "Section Rail",
        "从侧栏跳转到某个章节，也可以在右侧滚动查看联动标记。"
    ),
    example!(
        patterns,
        date,
        Form,
        "日期选择",
        "Date Picker",
        "打开日历，切换月份并选取日期。"
    ),
    example!(
        patterns,
        date_range,
        Form,
        "历史日期范围",
        "Date Range",
        "打开双月日历，依次选择开始和结束日期。"
    ),
    example!(
        patterns,
        color,
        Form,
        "颜色选择器",
        "Color Picker",
        "点击色块选择调色板颜色或输入十六进制颜色。"
    ),
    example!(
        patterns,
        page_switch,
        Motion,
        "页面滑入",
        "Page Slide",
        "在两个页面间切换，观察从页面方向滑入的 250 毫秒过渡。"
    ),
    example!(
        patterns,
        side_nav,
        Navigation,
        "侧边导航",
        "Side Navigation",
        "点击不同项目，竖向指示条会沿着侧栏移动。"
    ),
    example!(
        patterns,
        details,
        Patterns,
        "详情信息行",
        "Detail",
        "点击展开附加字段，第二次点击收起。"
    ),
    example!(
        patterns,
        toolbar,
        Navigation,
        "工具栏",
        "Toolbar",
        "切换列表排列方式或显示筛选状态。"
    ),
    example!(
        patterns,
        stagger,
        Motion,
        "分批展开",
        "Stagger",
        "依次展开三项设置，收起时一起折叠。"
    ),
    example!(
        patterns,
        mica,
        Patterns,
        "窗口材质",
        "Window Material",
        "切换当前窗口的背景效果。在“设置 → 外观”中选择云母或亚克力。"
    ),
    example!(
        patterns,
        caption,
        Navigation,
        "窗口标题栏",
        "Caption",
        "打开独立窗口预览三种 Fluent 样式，拖动标题栏或使用系统窗口按钮。"
    ),
    example!(
        monitors,
        strip,
        Monitors,
        "任务栏样式",
        "Taskbar Strip",
        "点击依次切换标签、条形、曲线、胶囊和数字。示例不会改变系统任务栏。"
    ),
    example!(
        monitors,
        matrix,
        Monitors,
        "读数矩阵",
        "Matrix",
        "点击切换展开或精简布局。"
    ),
    example!(
        monitors,
        device,
        Monitors,
        "设备列表",
        "Device Rail",
        "点击不同预览切换详情目标。"
    ),
    example!(
        monitors,
        threshold,
        Monitors,
        "阈值预警",
        "Threshold",
        "点击切换正常、超出上限和严重超限三种读数。"
    ),
    example!(
        monitors,
        threshold_editor,
        Monitors,
        "预警设置",
        "Threshold Editor",
        "选择高负载阈值，观察示例读数的警告状态。"
    ),
    example!(
        monitors,
        composition,
        Data,
        "比例分布条",
        "Composition",
        "悬停查看各项比例，点击选取区段。"
    ),
    example!(
        monitors,
        stage,
        Monitors,
        "桌面背景",
        "Backdrop",
        "点击切换夜间、日间和纯白三种背景，检查监控文字的对比度。"
    ),
    example!(
        monitors,
        editor_panel,
        Monitors,
        "监控布局编辑器",
        "Monitor Editor",
        "在不同背景中预览条带样式，并拖动条带调整位置。"
    ),
    example!(
        monitors,
        tray,
        Monitors,
        "托盘弹层",
        "Tray Panel",
        "打开窗口内的托盘读数面板，切换项目显示。"
    ),
    example!(
        monitors,
        floating,
        Monitors,
        "桌面悬浮窗",
        "Floating Monitor",
        "打开一个独立的小窗口，使用真实 GPUI 窗口展示本地模拟读数。"
    ),
    example!(
        more,
        core_grid,
        Data,
        "多图网格",
        "Plot Grid",
        "点击切换图表数量。布局根据可用空间选择行列数，改变布局时卡片会滑动到新位置。"
    ),
    example!(
        more,
        captions,
        Data,
        "图框标题",
        "Core Caption",
        "点击显示或隐藏图表标题，较窄的图框会自动省略频率。"
    ),
    example!(
        more,
        kernel,
        Motion,
        "图层淡入",
        "Kernel Fade",
        "点击切换第二层曲线，透明度按图表数量分级变化。"
    ),
    example!(
        more,
        history_map,
        Data,
        "活动热图",
        "Activity Map",
        "选择一天，读取该日的样本数。无记录的位置显示为灰色。"
    ),
    example!(
        more,
        clock,
        Motion,
        "连续采样",
        "Live Clock",
        "点击播放六秒模拟数据。再次点击暂停，减少动效时只显示静态末帧。"
    ),
    example!(
        more,
        reveal,
        Motion,
        "追随新样本",
        "Reveal",
        "点击追加数据，最新时间桶在 450 毫秒内逐步显现。"
    ),
    example!(
        more,
        recording,
        Data,
        "历史时间桶",
        "History Series",
        "点击切换有无缺测的历史序列。图表由分桶数据生成，悬停读取采样值。"
    ),
    example!(
        more,
        units,
        Monitors,
        "字节单位",
        "Byte Unit",
        "同一容量在 IEC、SI 和传统单位之间切换，不影响其他示例。"
    ),
    example!(
        more,
        format,
        Monitors,
        "数值格式",
        "Value Format",
        "比较标准显示、紧凑单位和一位小数三种写法。"
    ),
    example!(
        more,
        average,
        Monitors,
        "滚动平均",
        "Recent Average",
        "点击采样，显示最近三个样本的算术平均。"
    ),
    example!(
        more,
        featured,
        Patterns,
        "关注列表",
        "Featured",
        "输入多个名称，用逗号分隔。可添加、去重或单独移除。"
    ),
    example!(
        more,
        order_hold,
        Tables,
        "列表稳序",
        "Held Order",
        "切换保持位置，观察新项目加入后已有条目的顺序。"
    ),
    example!(
        more,
        watch,
        Patterns,
        "观察状态",
        "Watch Status",
        "依次切换等待、记录、暂停和结束状态，仅演示状态与操作反馈。"
    ),
    example!(
        more,
        theme_accent,
        Patterns,
        "系统强调色",
        "System Accent",
        "选择跟随 Windows 强调色或恢复组件库默认颜色，不修改系统设置。"
    ),
    example!(
        more,
        scaled,
        Basic,
        "文字比例",
        "Type Scale",
        "切换局部排版样本的字号，检查标题和正文之间的比例。"
    ),
    example!(
        more,
        change_range,
        Data,
        "时间预设",
        "Range Presets",
        "切换时间预设，按可用宽度计算分桶宽度和刻度间隔。"
    ),
    example!(
        more,
        crossfade,
        Motion,
        "时间范围交叠",
        "Crossfade",
        "点击切换两段数据，观察范围变更时的淡入淡出。"
    ),
    example!(
        more,
        facts,
        Patterns,
        "属性检查器",
        "Inspector",
        "在属性和来源标签之间切换。点击复制即可取得当前页的文本。"
    ),
    example!(
        more,
        report,
        Patterns,
        "诊断摘要",
        "Support Report",
        "切换隐藏和显示示例标识，检查导出前的隐私预览。"
    ),
    example!(
        more,
        release,
        Patterns,
        "更新说明",
        "Release Notes",
        "展开变更条目并收起，展示分节说明内容。"
    ),
    example!(
        more,
        outcomes,
        Patterns,
        "操作结果",
        "Outcomes",
        "查看部分成功的示例结果，并重试未完成项。"
    ),
    example!(
        dialogs,
        fonts,
        Form,
        "字体选择器",
        "Font Chooser",
        "打开本机已安装字体列表，用输入框筛选后点击预览。"
    ),
    example!(
        dialogs,
        task,
        Patterns,
        "任务表单",
        "Task Form",
        "填写名称、参数和起始位置，检查输入。示例不执行程序。"
    ),
    example!(
        dialogs,
        locks,
        Patterns,
        "文件占用报告",
        "Lock Report",
        "查看示例文件和持有者，点击重新检查切换报告结果。"
    ),
    example!(
        dialogs,
        hide_tray,
        Patterns,
        "托盘可见性",
        "Tray Visibility",
        "预览隐藏托盘图标时的提示与确认操作。不会修改系统托盘。"
    ),
    example!(
        dialogs,
        exit_prompt,
        Patterns,
        "关闭行为",
        "Close Prompt",
        "选择关闭后的示例行为并确认，画廊窗口会保持打开。"
    ),
    example!(
        dialogs,
        cleanup,
        Patterns,
        "清理选项",
        "Cleanup",
        "预览保留设置和清理选项，不会删除任何文件。"
    ),
    example!(
        dialogs,
        support,
        Patterns,
        "支持报告",
        "Report Preview",
        "选择是否包含演示数据，检查报告预览并复制。不会读取系统信息。"
    ),
    example!(
        dialogs,
        property_sheet,
        Patterns,
        "属性页",
        "Property Sheet",
        "切换资源与常规属性，通过每一行右侧的复制按钮取值。"
    ),
    example!(
        api,
        sizes,
        Api,
        "统一尺寸",
        "Control Size",
        "点击按钮切换小、中、大三档，开关和按钮使用同一套尺寸。"
    ),
    example!(
        api,
        keyed,
        Api,
        "稳定选项",
        "Keyed Select",
        "先选择一项，再反转显示顺序。选中值使用稳定键，顺序变化不会改变选中项。"
    ),
    example!(
        api,
        input_event,
        Api,
        "输入事件",
        "Input Change",
        "输入、粘贴或清空文本，查看字符数更新。"
    ),
    example!(
        api,
        loading_button,
        Api,
        "加载按钮",
        "Loading Button",
        "悬停时刷新箭头旋转一圈。点击“检查更新”后蓝色圆环持续旋转，2.4 秒后恢复，期间无法重复点击。仅做本地演示。"
    ),
    example!(
        api,
        menu,
        Api,
        "窗口菜单",
        "Menu",
        "打开菜单并选择视图。回调使用选项键显示通知。"
    ),
    example!(
        api,
        window_dialog,
        Api,
        "窗口对话框",
        "Dialog",
        "在普通 GPUI 视图的窗口层确认，关闭后显示通知。"
    ),
    example!(
        api,
        window_sheet,
        Api,
        "窗口抽屉",
        "Dialog Sheet",
        "打开侧边抽屉，按 Esc 或点击遮罩关闭。"
    ),
    example!(
        api,
        action_notice,
        Api,
        "窗口通知",
        "Toast Action",
        "点击通知里的撤销，触发下一条通知。"
    ),
    example!(
        api,
        dense,
        Api,
        "万点曲线",
        "Dense Plot",
        "在一万个样本中检查尖峰和缺口，悬停查看原值，切换量程观察过渡。"
    ),
    example!(
        api,
        large_grid,
        Api,
        "两万行表格",
        "Virtual Grid",
        "点击打开数据，拖动滚动条或点击表头排序。评分列使用自定义热力规则。"
    ),
    example!(
        general,
        breadcrumb,
        General,
        "面包屑",
        "Breadcrumb",
        "点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。"
    ),
    example!(
        general,
        link,
        General,
        "链接",
        "Link",
        "点击或聚焦后按 Enter 打开应用内说明。示例不访问外部网址。"
    ),
    example!(
        general,
        separator,
        General,
        "分隔线",
        "Separator",
        "切换带文字的实线与虚线。也支持垂直分隔线。"
    ),
    example!(
        general,
        group_box,
        General,
        "分组框",
        "GroupBox",
        "切换自动同步。外框为标题和一组相关控件提供边界。"
    ),
    example!(
        general,
        description_list,
        General,
        "属性列表",
        "DescriptionList",
        "点击切换横排和竖排，比较标签与值在窄区域内的布局。"
    ),
    example!(
        general,
        clipboard,
        General,
        "复制按钮",
        "Clipboard",
        "点击将 elegant-ui 写入剪贴板，复制成功后显示反馈。"
    ),
    example!(
        general,
        hover_card,
        General,
        "悬停卡片",
        "HoverCard",
        "悬停在成员名上 250 毫秒，移入卡片即可切换关注状态。移出后延迟关闭。"
    ),
    example!(
        general,
        status_bar,
        General,
        "状态栏",
        "StatusBar",
        "点击右侧的连接状态切换离线和已连接。仅在当前会话生效。"
    ),
    example!(
        general,
        live_region,
        General,
        "动态播报",
        "LiveRegion",
        "点击新增提醒。内容变化会通过无障碍树通知屏幕阅读器，不转移焦点。"
    ),
    example!(
        general,
        rating,
        General,
        "评分",
        "Rating",
        "移入星星预览分值，单击或使用键盘更改评分。"
    ),
    example!(
        general,
        marker,
        General,
        "内容标记",
        "Marker",
        "在阅读位置和加载状态之间切换。"
    ),
    example!(
        general,
        shimmer_text,
        General,
        "文字流光",
        "ShimmerText",
        "点击开始播放文字流光，完成后停止。开启减少动效可查看静态显示。"
    ),
    example!(
        communication,
        attachment,
        Communication,
        "附件",
        "Attachment",
        "预览失败、重试、进度和完成状态。点击移除后可还原，不访问磁盘。"
    ),
    example!(
        communication,
        bubble,
        Communication,
        "消息气泡",
        "Bubble",
        "切换收到和发出的气泡，观察对齐方向和背景。"
    ),
    example!(
        communication,
        message,
        Communication,
        "消息",
        "Message",
        "切换发送者，头像、作者、正文和发送方向随之更新。"
    ),
    example!(
        communication,
        message_scroller,
        Communication,
        "消息滚动",
        "MessageScroller",
        "向上滚动后追加消息，观察阅读位置。使用回到底部按钮继续跟随最新消息。"
    ),
    example!(
        communication,
        questionnaire,
        Communication,
        "问卷",
        "Questionnaire",
        "完成两个问题，测试必填校验、上一步和提交。答案仅在示例内保存。"
    ),
    example!(
        communication,
        speech_input,
        Communication,
        "语音输入",
        "SpeechButton",
        "点击语音按钮启动本地模拟，再次点击停止。使用固定句子，不读取麦克风。"
    ),
    example!(
        communication,
        native_menu,
        Communication,
        "原生菜单",
        "NativeMenu",
        "打开预览后点击系统菜单，用操作项切换排序方式。由当前平台绘制菜单。"
    ),
    example!(
        integrations,
        calendar,
        Form,
        "日历面板",
        "Calendar",
        "打开内嵌日历，切换月份并选取日期，完成后可重新打开。"
    ),
    example!(
        integrations,
        collapsible,
        Navigation,
        "独立折叠区",
        "Collapsible",
        "点击标题或按 Enter 展开与收起，快速反向操作时平滑过渡。"
    ),
    example!(
        integrations,
        notification,
        Feedback,
        "通知中心",
        "Notification",
        "推送一条应用内通知，点击关闭或等待自动隐藏。不会发送系统通知。"
    ),
    example!(
        integrations,
        plot_primitives,
        Data,
        "绘图原语",
        "Plot",
        "切换数据序列，对比使用刻度和绘图原语绘制的结果。"
    ),
    example!(
        integrations,
        searchable_list,
        Tables,
        "分组搜索列表",
        "SearchableList",
        "在分组列表输入关键词，使用方向键选择条目并按回车确认。"
    ),
    example!(
        integrations,
        settings,
        Patterns,
        "设置页",
        "Settings",
        "打开设置页，搜索设置、切换字段并查看分组。仅保留当前示例的状态。"
    ),
    example!(
        integrations,
        side_sheet,
        Layers,
        "多方向抽屉",
        "Sheet",
        "选择弹出方向，打开后可调整尺寸，使用遮罩或 Esc 关闭。"
    ),
    example!(
        integrations,
        tab_bar,
        Navigation,
        "标签栏",
        "TabBar",
        "切换或拖动标签调整顺序，当前选中项随同移动。"
    ),
    example!(
        integrations,
        data_table,
        Tables,
        "通用数据表",
        "DataTable",
        "点击列头排序，拖动列边缘调整宽度。选中单元格后用 Shift 和方向键扩选，再复制所选区域。"
    ),
    example!(
        integrations,
        toolbar_group,
        Basic,
        "分组工具栏",
        "Toolbar",
        "点击工具栏中的按钮切换编辑状态，工具组共享控件尺寸。"
    ),
    example!(
        integrations,
        rich_tooltip,
        Feedback,
        "自定义提示",
        "Tooltip",
        "悬停查看带图标的提示内容，点击切换提示文字。"
    ),
    example!(
        suite,
        tree_select,
        Advanced,
        "树形选择器",
        "TreeSelect",
        "展开工作区，搜索并勾选分支或叶子。父级显示部分选中。"
    ),
    example!(
        suite,
        cascader,
        Advanced,
        "级联选择器",
        "Cascader",
        "选择设计后异步加载下一级。切换父项会清除后续路径。"
    ),
    example!(
        suite,
        transfer_list,
        Advanced,
        "穿梭框",
        "TransferList",
        "勾选列，使用箭头批量移动。顶部复选框可全选当前列表。"
    ),
    example!(
        suite,
        property_grid,
        Advanced,
        "属性编辑器",
        "PropertyGrid",
        "展开和折叠属性组，编辑标题显示与对齐选项。"
    ),
    example!(
        suite,
        data_grid,
        Advanced,
        "可编辑表格",
        "DataGrid",
        "选中单元格后按 Enter 编辑，Esc 取消。按住 Shift 选择区域，支持复制和粘贴。"
    ),
    example!(
        suite,
        date_time_picker,
        Advanced,
        "日期时间选择器",
        "DateTimePicker",
        "选择截止日期后编辑时分，也可清空。"
    ),
    example!(
        suite,
        masked_input,
        Advanced,
        "掩码输入框",
        "MaskedInput",
        "输入两位字母与四位数字，分隔符自动补全。"
    ),
    example!(
        suite,
        file_drop_zone,
        Advanced,
        "文件拖放区",
        "FileDropZone",
        "拖入文件后仅显示名称。点击模拟传输进度，不读取或上传文件。"
    ),
    example!(
        suite,
        number_input,
        Advanced,
        "数字输入框",
        "NumberInput",
        "范围 0 到 120，步长 0.25，可编辑两位小数。"
    ),
    example!(
        suite,
        auto_complete,
        Advanced,
        "自动补全",
        "AutoComplete",
        "输入前缀等待异步匹配。使用上下方向键选择，回车确认。"
    ),
    example!(
        suite,
        tour,
        Advanced,
        "分步引导",
        "Tour",
        "点击开始引导，左右方向键切换步骤，Esc 退出。"
    ),
    example!(
        suite,
        event_timeline,
        Advanced,
        "事件时间线",
        "Timeline",
        "点击事件标题展开状态说明，可同时查看多个阶段。"
    ),
    example!(
        families,
        button_group,
        Basic,
        "按钮组",
        "ButtonGroup",
        "切换左对齐、居中和右对齐。组内只保留一个选中项。"
    ),
    example!(
        families,
        toggle_button,
        Basic,
        "切换按钮",
        "Toggle",
        "点击置顶，再次点击取消。也可用空格键切换。"
    ),
    example!(
        families,
        toggle_group,
        Basic,
        "切换按钮组",
        "ToggleGroup",
        "分别切换粗体、斜体和下划线，可以同时启用多项。"
    ),
    example!(
        families,
        input_group,
        Form,
        "组合输入框",
        "InputGroup",
        "编辑域名，协议前缀保持固定。点击清空可重新输入。"
    ),
    example!(
        families,
        otp_input,
        Form,
        "验证码输入",
        "OtpInput",
        "输入六位示例数字，填满后显示提示。退格可修改，示例不会发送数据。"
    ),
    example!(
        families,
        vertical_slider,
        Form,
        "纵向滑块",
        "Vertical Slider",
        "上下拖动调整用量。反向填充显示剩余比例，键盘方向保持不变。"
    ),
    example!(
        families,
        progress_circle,
        Feedback,
        "环形进度",
        "ProgressCircle",
        "每次推进 20%，到达 100% 后可重置。"
    ),
    example!(
        families,
        interval_input,
        Form,
        "带单位的输入框",
        "TextField · Prefix & Suffix",
        "输入 1 到 60 之间的刷新间隔。超出范围时显示错误边框，前后缀不写入数值。"
    ),
    example!(
        families,
        format_select,
        Form,
        "可用格式选择",
        "Select · Disabled Options",
        "输入 SVG 或位图筛选，回车提交。方向键跳过不可用的 PDF，Esc 取消。"
    ),
    example!(
        families,
        review_popover,
        Layers,
        "常驻说明浮层",
        "Popover · Dismissal",
        "点击查看导出说明。点击外部不会关闭，按 Esc 或再次点击按钮收起。"
    ),
    example!(
        families,
        sync_switch,
        Form,
        "状态文字与颜色",
        "Switch · Label Side",
        "点击开关模拟自动同步。状态文字跟随界面阅读方向，悬停查看说明。"
    ),
];

fn button(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .gap_2()
        .child(
            Button::new("new")
                .label(tr("新建"))
                .icon("PlusIcon")
                .variant(Tone::Accent)
                .on_click(|_, w, cx| {
                    Toast::new(tr("已触发新建操作"))
                        .variant(ToastKind::Success)
                        .show(w, cx);
                }),
        )
        .child(
            Button::new("cancel")
                .label(tr("取消"))
                .on_click(|_, w, cx| {
                    Toast::new(tr("已取消")).show(w, cx);
                }),
        )
        .into_any_element()
}

fn switch(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .gap_4()
        .children(
            [
                ("notify", tr("消息提醒")),
                ("save", tr("自动保存")),
                ("locked", tr("已禁用")),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (key, label))| {
                Switch::new(key)
                    .label(label)
                    .checked(ui.model().switches[i])
                    .disabled(i == 2)
                    .on_change(cx.listener(move |ui, next: &bool, _, cx| {
                        ui.model_mut().switches[i] = *next;
                        cx.notify();
                    }))
            }),
        )
        .into_any_element()
}

fn segments(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Segments::new("period")
        .selected(ui.model().period.clone())
        .item(Segment::new("day", tr("日")))
        .item(Segment::new("week", tr("周")))
        .item(Segment::new("month", tr("月")))
        .item(Segment::new("year", tr("年")))
        .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
            ui.model_mut().period = key.clone();
            cx.notify();
        }))
        .into_any_element()
}

fn input(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(240.))
        .child(
            TextField::new(&ui.model().text)
                .label(tr("项目名称"))
                .placeholder(tr("输入项目名称"))
                .clearable(true),
        )
        .into_any_element()
}

fn pill(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_2()
        .children(
            [
                ("normal", tr("正常"), Status::Success),
                ("warn", tr("警告"), Status::Warning),
                ("offline", tr("离线"), Status::Neutral),
            ]
            .map(|(key, label, status)| {
                StatusPill::new(label)
                    .variant(status)
                    .button(key)
                    .debug_selector(move || format!("pill-{key}"))
                    .on_click(move |_, w, cx| {
                        Toast::new(local_fmt!("当前状态 · {label}", "Current status · {label}"))
                            .show(w, cx);
                    })
            }),
        )
        .into_any_element()
}

fn plot(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let series = |color, values: [f64; 15]| {
        Series::new(
            color,
            values
                .into_iter()
                .enumerate()
                .map(|(i, value)| (i as f64, Some(value)))
                .collect::<Vec<_>>(),
        )
    };
    div()
        .w_full()
        .max_w(px(540.))
        .h(px(84.))
        .child(
            TimePlot::new("visits", 0.0..14.0, 100.)
                .line(series(
                    p.memory,
                    [
                        18., 32., 27., 46., 42., 72., 52., 56., 35., 60., 80., 63., 70., 92., 74.,
                    ],
                ))
                .line(
                    series(
                        p.cpu,
                        [
                            42., 50., 38., 26., 33., 27., 36., 22., 48., 37., 45., 30., 51., 43.,
                            56.,
                        ],
                    )
                    .dashed(),
                ),
        )
        .into_any_element()
}

fn select(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Select::new("format")
        .label(tr("导出格式"))
        .selected(ui.model().format.clone())
        .item("png", tr("PNG 图像"))
        .item("jpeg", tr("JPEG 图像"))
        .item("svg", tr("SVG 矢量图"))
        .item("pdf", tr("PDF 文档"))
        .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
            ui.model_mut().format = key.clone();
            cx.notify();
        }))
        .into_any_element()
}

fn icon_buttons(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let buttons = [
        ("StarIcon", tr("星标")),
        ("BellIcon", tr("提醒")),
        ("EyeIcon", tr("显示")),
        ("PinIcon", tr("置顶")),
    ];
    div()
        .flex()
        .gap_2()
        .children(buttons.into_iter().enumerate().map(|(i, (glyph, label))| {
            let selected = ui.model().icons[i];
            let shown = match (glyph, selected) {
                ("EyeIcon", true) => "EyeOffIcon",
                ("PinIcon", true) => "PinFilledIcon",
                _ => glyph,
            };
            ui.btn(
                glyph,
                "",
                Some(shown),
                if selected { Tone::Accent } else { Tone::Plain },
            )
            .accessibility_label(label)
            .tooltip(move |w, cx| widgets::tooltip(label, w, cx))
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().icons[i] = !selected;
                cx.notify();
            }))
        }))
        .into_any_element()
}

fn keycaps(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    gpui_kit::base::Button::new("find")
        .accessibility_label(tr("聚焦搜索框"))
        .child(Keycaps::new(["Ctrl", "K"]))
        .with_feedback()
        .on_click(cx.listener(|ui, _, w, cx| {
            ui.model().search.update(cx, |input, cx| {
                input.focus(w, cx);
                input.select_all(w, cx);
            });
        }))
        .into_any_element()
}

fn toast(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .gap_2()
        .children(
            [
                ("success", tr("成功"), ToastKind::Success, tr("保存成功")),
                ("notice", tr("提示"), ToastKind::Info, tr("有新的消息")),
                (
                    "error",
                    tr("错误"),
                    ToastKind::Error,
                    tr("无法保存示例文件"),
                ),
            ]
            .map(|(id, label, kind, message)| {
                Button::new(id).label(label).on_click(move |_, w, cx| {
                    Toast::new(message).variant(kind).show(w, cx);
                })
            }),
        )
        .into_any_element()
}

fn dialog(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("open", tr("打开对话框"), Some("LayersIcon"), Tone::Plain)
        .on_click(cx.listener(|_, _, w, cx| {
            let owner = cx.weak_entity();
            layout::confirm(
                tr("确认发布？").into(),
                tr("这次演示不会发送任何内容。").into(),
                tr("确认").into(),
                w,
                cx,
                move |_, cx| {
                    let _ = owner.update(cx, |ui, cx| {
                        ui.notify_toast(ToastKind::Success, tr("已确认"));
                        cx.notify();
                    });
                },
            );
        }))
        .into_any_element()
}

fn tooltip(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let hint = tr("点击组件名称可查看示例源码");
    ui.btn("help", tr("使用帮助"), Some("InfoIcon"), Tone::Ghost)
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.notify_toast(ToastKind::Info, hint);
            cx.notify();
        }))
        .tooltip(move |w, cx| widgets::tooltip(hint, w, cx))
        .into_any_element()
}

fn tabs(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let owner = cx.weak_entity();
    layout::navigation(
        "documents",
        &[
            ("latest", tr("最近"), "HistoryIcon"),
            ("shared", tr("共享"), "UsersIcon"),
            ("files", tr("文件"), "FolderIcon"),
        ],
        ui.model().tab,
        Placement::Top,
        w,
        cx,
        move |i, _, cx| {
            let _ = owner.update(cx, |ui, cx| {
                ui.model_mut().tab = i;
                cx.notify();
            });
        },
    )
    .into_any_element()
}

fn keys_inline(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let key = gpui_kit::base::Button::new("inline-enter")
        .child(ui.keycaps(&["Enter".into()], false, 0.))
        .with_feedback()
        .on_click(cx.listener(|ui, _, _, cx| {
            ui.notify_toast(ToastKind::Info, tr("已确认选择"));
            cx.notify();
        }));
    inline_text(
        tr("按下 # 确认选择"),
        vec![part('#', key, px(3.), Align::Middle)],
    )
    .into_any_element()
}

fn loading(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    // Run briefly on demand. A perpetual animation also redraws the offscreen card.
    if ui.model().loading_preview.is_none() {
        return ui
            .btn(
                "play-spinner",
                tr("预览加载效果"),
                Some("PlayIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|ui, _, _, cx| {
                ui.model_mut().loading_preview = Some(cx.spawn(async move |view, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(3))
                        .await;
                    let _ = view.update(cx, |ui, cx| {
                        ui.model_mut().loading_preview = None;
                        cx.notify();
                    });
                }));
                cx.notify();
            }))
            .into_any_element();
    }
    let p = ui.palette();
    if cx.reduce_motion() {
        return StatusPill::new(tr("加载中"))
            .variant(Status::Busy)
            .into_any_element();
    }
    div()
        .flex()
        .items_center()
        .gap_5()
        .child(Spinner::new("ring-16").with_size(px(16.)).color(p.accent))
        .child(Spinner::new("ring-24").with_size(px(24.)).color(p.memory))
        .child(Spinner::new("ring-32").with_size(px(32.)).color(p.network))
        .into_any_element()
}

fn setting(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let toggle = Switch::new("sync")
        .label(tr("自动同步"))
        .checked(ui.model().sync)
        .on_change(cx.listener(|ui, value: &bool, _, cx| {
            ui.model_mut().sync = *value;
            cx.notify();
        }));
    div()
        .w_full()
        .max_w(px(420.))
        .child(
            SettingCard::new("sync-settings", tr("自动同步"))
                .icon("RefreshIcon")
                .description(tr("同步文档更改"))
                .control(toggle),
        )
        .into_any_element()
}

fn compact(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.select_compact(
        "zoom",
        tr("缩放比例"),
        vec!["75%".into(), "100%".into(), "125%".into(), "150%".into()],
        Some(ui.model().zoom),
        |ui, i, _, _| ui.model_mut().zoom = i,
        cx,
    )
}

fn fold(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let open = ui.model().expanded;
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            ui.btn(
                "expand",
                if open {
                    tr("收起说明")
                } else {
                    tr("展开说明")
                },
                Some(if open { "ChevronUp" } else { "ChevronDown" }),
                Tone::Plain,
            )
            .debug_selector(|| "toggle-fold".into())
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().expanded = !open;
                cx.notify();
            })),
        )
        .children(ui::settings::folding(
            "notes".into(),
            open,
            0,
            8.,
            div()
                .text_color(ui.palette().muted)
                .child(tr("这里是折叠内容"))
                .into_any_element(),
            w,
            cx,
        ))
        .into_any_element()
}

fn gauge(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let levels = [72., 100., 24., 48.];
    let index = ui.model().gauge;
    let value = elegant_ui::motion::transition(
        "gauge-value",
        levels[index],
        std::time::Duration::from_millis(250),
        w,
        cx,
    );
    gpui_kit::base::Button::new("change-gauge")
        .accessibility_label(tr("切换完成度"))
        .child(monitor::tiles(
            p,
            208.,
            vec![
                Gauge::new(tr("完成度"), format!("{value:.0} %"), p.network)
                    .fraction(f64::from(value) / 100.),
            ],
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().gauge = (index + 1) % levels.len();
            cx.notify();
        }))
        .into_any_element()
}

fn tiles(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let items = [(tr("设计"), 45.), (tr("开发"), 32.), (tr("测试"), 23.)]
        .map(|(key, weight)| Item::new(key, weight));
    let owner = cx.weak_entity();
    div()
        .w_full()
        .max_w(px(420.))
        .h(px(92.))
        .child(treemap::treemap(
            &items,
            ui.model().tile.as_deref(),
            ui.palette(),
            |key| {
                let weight = items.iter().find(|item| item.key == key).unwrap().weight;
                format!("{key}\n{weight:.0}%")
            },
            move |key, _, cx| {
                let _ = owner.update(cx, |ui, cx| {
                    ui.model_mut().tile =
                        (ui.model().tile.as_deref() != Some(key)).then(|| key.to_string());
                    cx.notify();
                });
            },
        ))
        .into_any_element()
}

fn table(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let mut rows = [
        (tr("插图"), 12),
        (tr("封面"), 3),
        (tr("海报"), 8),
        (tr("图标"), 45),
    ]
    .map(|(name, n)| {
        Row::new(name, name)
            .icon("FolderIcon")
            .cell(CellValue::new(n.to_string(), n as f64))
    });
    let state = ui.model();
    state.sort.sort(&mut rows);
    let sort = cx.weak_entity();
    let select = cx.weak_entity();
    let columns = vec![
        Column::new("name", tr("文件夹"), px(0.)),
        Column::new("count", tr("数量"), px(74.)),
    ];
    let table = MetricTable::new("folders", columns, Vec::from(rows), &state.rows)
        .sorting(state.sort, move |column, _, cx| {
            let _ = sort.update(cx, |ui, cx| {
                ui.model_mut().sort.toggle(column);
                cx.notify();
            });
        })
        .selection(state.row.clone(), move |key, _, cx| {
            let _ = select.update(cx, |ui, cx| {
                ui.model_mut().row = (ui.model().row.as_ref() != Some(&key)).then_some(key);
                cx.notify();
            });
        });
    div()
        .w_full()
        .max_w(px(420.))
        .h(table.height_for_rows(if state.detail.is_some() { 4 } else { 3 }))
        .child(table)
        .into_any_element()
}
