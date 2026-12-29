//! A field value is stored as text, but only typed values reach a builder.
//! Method names come from the generated SDK catalog, never from text input.
use super::super::locale::tr;
use super::*;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub(super) struct Method {
    pub name: &'static str,
    pub kind: &'static str,
    pub signature: &'static str,
}

pub(super) fn methods(name: &str) -> &'static [Method] {
    static DATA: OnceLock<BTreeMap<&'static str, Vec<Method>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut result = BTreeMap::<_, Vec<_>>::new();
        for line in include_str!("methods.tsv").lines() {
            let mut cols = line.splitn(4, '\t');
            let ty = cols.next().unwrap();
            result.entry(ty).or_default().push(Method {
                name: cols.next().unwrap(),
                kind: cols.next().unwrap(),
                signature: cols.next().unwrap(),
            });
        }
        result
    })
    .get(name)
    .map_or(&[], Vec::as_slice)
}

impl Method {
    pub fn editable(self) -> bool {
        !matches!(
            self.kind,
            "template" | "event" | "constructor" | "runtime" | "quick"
        )
    }

    pub fn choices(self) -> &'static [&'static str] {
        match self.kind {
            "bool" => &["false", "true"],
            "flag" => &["true"],
            "icon" => &ICONS[1..],
            "placement" => &["Top", "Right", "Bottom", "Left"],
            "axis" => &["Horizontal", "Vertical"],
            "side" => &["Left", "Right"],
            "anchor" => &["TopLeft", "TopRight", "BottomLeft", "BottomRight"],
            "toastkind" => &["Info", "Success", "Error"],
            "tone" => &["Plain", "Accent", "Danger", "Ghost"],
            "status" => &["Neutral", "Success", "Warning", "Error", "Busy"],
            _ => &[],
        }
    }

    pub fn validate(self, raw: &str) -> bool {
        let choices = self.choices();
        if !choices.is_empty() {
            return choices.contains(&raw);
        }
        match self.kind {
            "text" => true,
            "color" => {
                raw.len() == 7
                    && raw.starts_with('#')
                    && raw.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
            }
            "fraction" => {
                let max = if self.name == "progress" { 100. } else { 1. };
                raw.parse::<f32>().is_ok_and(|n| (0.0..=max).contains(&n))
            }
            "index" => raw
                .parse::<isize>()
                .is_ok_and(|i| (-1..=32767).contains(&i)),
            "count" | "delay" | "px" => raw
                .parse::<usize>()
                .is_ok_and(|n| self.range().contains(&n)),
            _ => false,
        }
    }

    pub fn range(self) -> std::ops::RangeInclusive<usize> {
        match self.name {
            "number_of_months" => 1..=3,
            "columns" => 1..=8,
            _ if self.kind == "delay" => 1..=10000,
            "icon_size" => 8..=64,
            "header_row_height" | "row_height" => 16..=256,
            "gap" | "rounded" | "offset" => 0..=64,
            "max" | "visible_pages" => 1..=100,
            _ => 1..=1024,
        }
    }

    pub fn hint(self) -> String {
        match self.kind {
            "px" => format!("预览范围 {:?} px", self.range()),
            "count" => format!("预览范围 {:?}", self.range()),
            "delay" => "1–10000 ms".into(),
            "index" => "-1–32767".into(),
            "color" => "#RRGGBB".into(),
            "fraction" if self.name == "progress" => "0–100%".into(),
            "fraction" => "0–1".into(),
            "text" => tr("输入文本，留空可传入空字符串").into(),
            "event" => match self.name {
                "on_confirm" => tr("确认选项时触发，取消不执行"),
                "on_change" => tr("值变更时回写宿主，命令面板仅报告高亮变化"),
                "on_clear" => tr("清除时由宿主取消选择，不发送空键"),
                "on_click" => tr("激活时触发，禁用时不执行"),
                "on_release" => tr("结束拖动时提交最终值"),
                "on_open_change" => tr("用户打开或关闭弹层时触发"),
                _ => tr("回调由宿主注册，签名见上方"),
            }
            .into(),
            "template" => tr("通过代码传入实体、插槽、集合或自定义构建参数").into(),
            "runtime" => tr("运行时操作或查询，由宿主调用").into(),
            "constructor" => tr("在视图初始化或构造组件时提供").into(),
            "quick" => tr("在常用属性中配置").into(),
            _ => tr("选择一个参数值").into(),
        }
    }

    fn argument(self, value: &str) -> String {
        match self.kind {
            "text" | "icon" => format!("{value:?}"),
            "px" => format!("px({}.0)", value.parse::<usize>().unwrap()),
            "color" => format!("kit::Hsla::from(kit::rgb(0x{}))", &value[1..]),
            "fraction" => format!("{:?}", value.parse::<f32>().unwrap()),
            "delay" => format!(
                "std::time::Duration::from_millis({})",
                value.parse::<usize>().unwrap()
            ),
            "axis" => format!("kit::Axis::{value}"),
            "side" => format!("Side::{value}"),
            "placement" => format!("Placement::{value}"),
            "anchor" => format!("kit::Anchor::{value}"),
            "toastkind" => format!("ToastKind::{value}"),
            "tone" => format!("Tone::{value}"),
            "status" => format!("Status::{value}"),
            "flag" => String::new(),
            "count" | "index" => value.parse::<isize>().unwrap().to_string(),
            "bool" => value.to_string(),
            _ => unreachable!(),
        }
    }
}

impl Props {
    /// A deferred callback must own its settings after the preview render returns.
    pub(super) fn configurator<C: Configure>(&self) -> impl Fn(C) -> C + Clone + use<C> {
        let settings = self.clone();
        move |builder: C| builder.configured(&settings)
    }

    pub(super) fn edits(&self) -> String {
        let mut code = String::new();
        for field in methods(self.primary()) {
            if let Some(raw) = self.extra.get(field.name)
                && field.validate(raw)
            {
                code.push_str(&format!(
                    "\n        .{}({})",
                    field.name,
                    field.argument(raw)
                ));
            }
        }
        code
    }
    pub(super) fn primary(&self) -> &'static str {
        super::types_for(self.id).first().copied().unwrap_or("")
    }
    pub(super) fn enabled_method(&self, name: &str) -> bool {
        methods(self.primary())
            .iter()
            .any(|m| m.name == name && m.kind == "quick")
    }
}

pub(super) trait Configure: Sized {
    fn configured(self, props: &Props) -> Self;
}

impl Props {
    /// Also compile a non-default example for every generated setter. Test
    /// literals intentionally contain characters that require Rust escaping.
    pub(super) fn exercise_parameters(&mut self) {
        self.text = "引号 \"、路径 \\、换行\n🦀".into();
        self.size = 1;
        self.disabled = true;
        self.button_state = 1;
        self.border = true;
        self.tinted = true;
        self.width = 2;
        self.paint = 2;
        self.choice.search = true;
        self.choice.clearable = true;
        self.choice.variable = true;
        self.choice.width = 260;
        self.choice.height = 180;
        self.choice.selected = None;
        for method in methods(self.primary()).iter().filter(|m| m.editable()) {
            let raw = match method.kind {
                "color" => "#0067C0",
                "text" => "a\") . \\ b\n中",
                "fraction" if method.name == "progress" => "50",
                "fraction" => "0.5",
                "index" => "1",
                "px" => "32",
                "count" => "2",
                "delay" => "100",
                _ => method
                    .choices()
                    .last()
                    .copied()
                    .expect("enumerated property"),
            };
            assert!(method.validate(raw), "{} {}", self.primary(), method.name);
            self.extra.insert(method.name, raw.to_string());
        }
    }
}

impl Method {
    pub fn label(self) -> &'static str {
        match self.name {
            "new" => tr("构造"),
            "with_size" => tr("尺寸"),
            "label" => tr("文字"),
            "checked" => tr("选中"),
            "items" => tr("选项列表"),
            "item" => tr("添加选项"),
            "item_disabled" => tr("禁用选项"),
            "selected" => tr("默认选中键"),
            "search_placeholder" => tr("搜索提示"),
            "placeholder" => tr("占位提示"),
            "menu_width" => tr("菜单宽度"),
            "menu_max_h" => tr("菜单最大高度"),
            "disabled" => tr("禁用"),
            "cleanable" | "clearable" => tr("允许清除"),
            "variable_item_height" => tr("动态行高"),
            "appearance" => tr("显示外观"),
            "highlight_matches" => tr("高亮匹配项"),
            "scroll_bounce" => tr("滚动回弹"),
            "compact" => tr("紧凑模式"),
            "title_prefix" => tr("标题前缀"),
            "icon" => tr("图标"),
            "tooltip" => tr("悬停提示"),
            "tooltip_show_delay" => tr("提示延迟"),
            "tooltip_placement" => tr("提示位置"),
            "accessibility_label" | "aria_label" => tr("读屏名称"),
            "accessibility_id" => tr("无障碍标识"),
            "tab_stop" => tr("参与 Tab 导航"),
            "tab_index" => tr("焦点顺序"),
            "loading" => tr("加载中"),
            "loading_icon" => tr("加载图标"),
            "outline" => tr("描边"),
            "corner_radius" | "rounded" => tr("圆角"),
            "accent" | "color" => tr("颜色"),
            "variant" => tr("样式"),
            "dropdown_caret" => tr("下拉箭头"),
            "preview_state" => tr("模拟状态"),
            "readonly" => tr("只读"),
            "invalid" => tr("校验错误"),
            "indeterminate" => tr("不确定状态"),
            "active" => tr("按下样式"),
            "on_change" => tr("值变化"),
            "on_click" => tr("点击"),
            "on_clear" => tr("清除"),
            "on_confirm" => tr("确认"),
            "on_hover" => tr("悬停"),
            "on_open_change" => tr("展开变化"),
            "on_submit" => tr("提交"),
            "on_release" => tr("释放"),
            "track_focus" => tr("外部焦点"),
            "width" => tr("宽度"),
            "height" => tr("高度"),
            "gap" => tr("间距"),
            "bordered" => tr("边框"),
            "max" => tr("上限"),
            "columns" => tr("列数"),
            "icon_size" => tr("图标尺寸"),
            "text" => tr("文本"),
            "description" => tr("说明"),
            "title" => tr("标题"),
            "error" => tr("错误提示"),
            "multiple" => tr("多选"),
            "unit" => tr("单位"),
            "value" => tr("值"),
            "row_height" => tr("行高"),
            "selected_index" => tr("选中索引"),
            "current_page" => tr("当前页"),
            "total_pages" => tr("总页数"),
            "keyboard" => tr("键盘交互"),
            "close_button" => tr("关闭按钮"),
            "overlay_closable" => tr("点击遮罩关闭"),
            "visible" => tr("显示"),
            "default_open" => tr("默认展开"),
            "placement" => tr("位置"),
            "on_cancel" => tr("取消"),
            "animate" => tr("动画"),
            "searchable" => tr("可搜索"),
            "label_side" => tr("标签方向"),
            "selectable" => tr("允许选择"),
            "show_label" => tr("显示标签"),
            "layout" => tr("布局方向"),
            "axis" => tr("方向"),
            _ => self.name,
        }
    }
    pub fn caption(self) -> String {
        if self.label() == self.name || super::super::locale::english() {
            self.name.into()
        } else {
            format!("{} · {}", self.label(), self.name)
        }
    }
    pub fn example(self, component: &str) -> String {
        match (component, self.name) {
            ("Select", "empty") => ".empty(|_, _| div().child(\"没有匹配项\"))",
            ("Select", "on_change") => ".on_change(|key, _, _| println!(\"选中 {key}\"))",
            ("Select", "on_clear") => ".on_clear(|_, _, _| println!(\"已清除\"))",
            ("Select", "on_open_change") => {
                ".on_open_change(|open, _, _| println!(\"展开 {open}\"))"
            }
            ("Button", "active") => ".active(|style| style.opacity(0.8))",
            ("Button", "on_click") => {
                ".on_click(|_, w, cx| { Toast::new(\"已保存\").show(w, cx); })"
            }
            ("Button", "on_hover") => ".on_hover(|over, _, _| println!(\"悬停 {over}\"))",
            ("Button", "role") => ".role(kit::Role::Button)",
            ("Button", "rounded") => ".rounded(px(6.))",
            ("Command", "on_confirm") => ".on_confirm(|key, _, _| println!(\"执行 {key}\"))",
            ("Form", "on_submit") => {
                ".on_submit(\"保存\", |w, cx| { Toast::new(\"已保存\").show(w, cx); })"
            }
            (_, "track_focus") => ".track_focus(&focus)",
            _ => return String::new(),
        }
        .to_owned()
    }
}
