//! A field value is stored as text, but only typed values reach a builder.
//! Method names come from the generated SDK catalog, never from text input.
use super::super::locale::tr;
use super::*;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(super) type Overrides = BTreeMap<&'static str, String>;

pub(super) trait ConfigureItem: Sized {
    fn nested(self, props: &Props, slot: usize) -> Self;
}

pub(super) fn strings(raw: &str) -> impl Iterator<Item = &str> {
    raw.split(';').map(str::trim).filter(|s| !s.is_empty())
}

pub(super) fn swatch(raw: &str) -> Option<u32> {
    let hex = raw.strip_prefix('#')?;
    (hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}

#[derive(Clone, Copy)]
pub(super) struct Method {
    pub name: &'static str,
    pub kind: &'static str,
    pub signature: &'static str,
    pub parameters: &'static str,
    pub extension: &'static str,
    pub template: &'static str,
}

pub(super) fn methods(name: &str) -> &'static [Method] {
    static DATA: OnceLock<BTreeMap<&'static str, Vec<Method>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut result = BTreeMap::<_, Vec<_>>::new();
        for line in include_str!("methods.tsv").lines() {
            let mut cols = line.splitn(7, '\t');
            let ty = cols.next().unwrap();
            result.entry(ty).or_default().push(Method {
                name: cols.next().unwrap(),
                kind: cols.next().unwrap(),
                signature: cols.next().unwrap(),
                parameters: cols.next().unwrap(),
                extension: cols.next().unwrap(),
                template: cols
                    .next()
                    .filter(|value| *value != "-")
                    .unwrap_or_default(),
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
            "template" | "event" | "constructor" | "runtime" | "quick" | "alias"
        )
    }

    pub fn choices(self) -> &'static [&'static str] {
        match self.kind {
            "bool" => &["false", "true"],
            "axes" => &["Both", "Horizontal", "Vertical", "None"],
            "button_role" => &["Button", "Tab", "Link"],
            "check_role" => &["CheckBox", "RadioButton", "Switch"],
            "flag" => &["true"],
            "icon" => &ICONS[1..],
            "placement" => &["Top", "Right", "Bottom", "Left"],
            "axis" => &["Horizontal", "Vertical"],
            "side" => &["Left", "Right"],
            "anchor" => &["TopLeft", "TopRight", "BottomLeft", "BottomRight"],
            "toastkind" => &["Info", "Success", "Error"],
            "tone" => &["Plain", "Accent", "Danger", "Ghost"],
            "status" => &["Neutral", "Success", "Warning", "Error", "Busy"],
            other => enum_options(other).map_or(&[], |(_, values)| values),
        }
    }

    pub fn validate(self, raw: &str) -> bool {
        let choices = self.choices();
        if !choices.is_empty() {
            return choices.contains(&raw);
        }
        match self.kind {
            "text" | "slot2" | "slot3" => true,
            "color" => swatch(raw).is_some(),
            "swatches" => strings(raw).count() <= 32 && strings(raw).all(|s| swatch(s).is_some()),
            "strings" => strings(raw).count() <= 128,
            "rems" => raw.parse::<f32>().is_ok_and(|n| (0.5..=3.).contains(&n)),
            "opacity" | "fraction" => {
                let max = if self.name == "progress" { 100. } else { 1. };
                raw.parse::<f32>().is_ok_and(|n| (0.0..=max).contains(&n))
            }
            "index" => raw
                .parse::<isize>()
                .is_ok_and(|i| (-1..=32767).contains(&i)),
            "count" | "delay" | "px" | "timeout" => raw
                .parse::<usize>()
                .is_ok_and(|n| self.range().contains(&n)),
            _ => false,
        }
    }

    pub fn range(self) -> std::ops::RangeInclusive<usize> {
        match self.name {
            "number_of_months" => 1..=3,
            "columns" | "col_span" => 1..=8,
            "col_start" | "col_end" => 1..=9,
            "step" => 1..=100,
            "timeout" => 0..=10000,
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
            "px" => format!("{} {:?} px", tr("预览范围"), self.range()),
            "count" => format!("{} {:?}", tr("预览范围"), self.range()),
            "delay" => "1–10000 ms".into(),
            "index" => "-1–32767".into(),
            "color" => "#RRGGBB".into(),
            "fraction" if self.name == "progress" => "0–100%".into(),
            "fraction" | "opacity" => "0–1".into(),
            "timeout" => tr("0 表示不指定时长，范围 0–10000 ms").into(),
            "strings" => tr("以分号分隔，最多 128 项").into(),
            "swatches" => tr("用分号分隔 #RRGGBB，最多 32 色").into(),
            "slot2" | "slot3" => tr("输入插槽文字。导出的闭包可替换为自定义视图。").into(),
            "rems" => "0.5–3 rem".into(),
            "text" => tr("输入文本，留空可传入空字符串").into(),
            "template" => tr("通过代码传入实体、插槽、集合或自定义构建参数").into(),
            "runtime" => tr("运行时操作或查询，由宿主调用").into(),
            "constructor" => tr("在视图初始化或构造组件时提供").into(),
            "quick" | "alias" => tr("在常用属性中配置").into(),
            _ => tr("选择一个参数值").into(),
        }
    }

    fn argument(self, value: &str) -> String {
        match self.kind {
            "text" | "icon" => format!("{value:?}"),
            "slot2" => format!("|_, _| div().child({value:?})"),
            "slot3" => format!("|_, _, _| div().child({value:?})"),
            "strings" => {
                let words: Vec<_> = strings(value).collect();
                if words.is_empty() {
                    "Vec::<SharedString>::new()".to_string()
                } else {
                    format!("{words:?}")
                }
            }
            "swatches" => format!(
                "vec![{}]",
                strings(value)
                    .filter_map(swatch)
                    .map(|c| format!("kit::Hsla::from(kit::rgb(0x{c:06x}))"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "opacity" => format!(
                "|style| style.opacity({:?})",
                value.parse::<f32>().unwrap_or(1.)
            ),
            "rems" => format!("rems({:?})", value.parse::<f32>().unwrap_or(1.)),
            "timeout" => match value.parse::<u64>().unwrap_or_default() {
                0 => "None".into(),
                n => format!("Some(std::time::Duration::from_millis({n}))"),
            },
            "button_role" | "check_role" => format!("kit::Role::{value}"),
            "axes" => format!(
                "{}, {}",
                matches!(value, "Both" | "Vertical"),
                matches!(value, "Both" | "Horizontal")
            ),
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
            other => {
                enum_options(other).map_or_else(String::new, |(path, _)| format!("{path}::{value}"))
            }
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
        Self::emit_overrides(self.primary(), &self.extra)
    }
    pub(super) fn child_edits(&self, slot: usize) -> String {
        match (types_for(self.id).get(1), self.items.get(slot)) {
            (Some(ty), Some(values)) => Self::emit_overrides(ty, values),
            _ => String::new(),
        }
    }
    fn emit_overrides(ty: &str, values: &Overrides) -> String {
        let mut code = String::new();
        for field in methods(ty) {
            if let Some(raw) = values.get(field.name)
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
        self.simulation = Simulation::Hover;
        self.border = true;
        self.tinted = true;
        self.width = 2;
        self.paint = Some(0x13865A);
        self.choice.search = true;
        self.choice.clearable = true;
        self.choice.variable = true;
        self.choice.width = 260;
        self.choice.height = 180;
        self.choice.selected = None;
        Self::exercise_overrides(self.primary(), &mut self.extra);
        if let Some(ty) = types_for(self.id).get(1) {
            for item in &mut self.items {
                Self::exercise_overrides(ty, item);
            }
        }
    }

    fn exercise_overrides(ty: &str, values: &mut Overrides) {
        for method in methods(ty).iter().filter(|m| m.editable()) {
            let raw = match method.kind {
                "color" => "#0067C0",
                "swatches" => "#0067C0; #FFAA33",
                "strings" => "first; second",
                "slot2" | "slot3" => "a\\\"b 中文",
                "timeout" => "1500",
                "opacity" | "rems" => "0.75",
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
            assert!(method.validate(raw), "{} {}", ty, method.name);
            values.insert(method.name, raw.to_string());
        }
    }
}

impl Method {
    pub fn caption(self) -> String {
        let title = property_title(self.name, super::super::locale::english());
        if title.eq_ignore_ascii_case(self.name) {
            title.into()
        } else {
            format!("{title} · {}", self.name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ENTRIES, Props, Simulation, methods, types_for};

    fn sample(id: &str) -> Props {
        Props::initial(ENTRIES.iter().find(|e| e.id == id).unwrap())
    }

    #[test]
    fn inspector_supported_simulations_are_excluded_from_copy() {
        for entry in ENTRIES {
            let mut settings = Props::initial(entry);
            if !settings.standalone() {
                continue;
            }
            let code = settings.component_source();
            let program = settings.export(entry.id);
            for mode in settings.simulations() {
                settings.simulation = mode;
                let effective = settings.simulated();
                if mode == Simulation::Disabled {
                    assert!(effective.disabled);
                }
                if mode == Simulation::Loading {
                    assert!(effective.busy);
                }
                assert_eq!(settings.component_source(), code, "{} {mode:?}", entry.id);
                assert_eq!(settings.export(entry.id), program, "{} {mode:?}", entry.id);
            }
        }
        let mut field = sample("input");
        field.simulation = Simulation::Error;
        assert!(field.simulated().invalid && !field.invalid);
        field.invalid = true;
        field.simulation = Simulation::Natural;
        assert!(field.component_source().contains(".invalid(true)"));
    }

    #[test]
    fn inspector_all_child_slots_are_distinct_and_literals_are_never_reparsed() {
        for entry in ENTRIES {
            let mut props = Props::initial(entry);
            let Some(ty) = types_for(entry.id).get(1) else {
                continue;
            };
            assert!(!props.items.is_empty());
            for slot in 0..props.items.len() {
                let method = methods(ty).iter().find(|m| m.editable()).unwrap();
                let raw = method
                    .choices()
                    .last()
                    .copied()
                    .unwrap_or("literal .configured(props) .nested(props, 0)");
                assert!(method.validate(raw));
                props.items[slot].insert(method.name, raw.into());
                let code = props.component_source();
                let chain = props.child_edits(slot);
                assert!(!chain.is_empty());
                assert_eq!(code.matches(&chain).count(), 1, "{} slot {slot}", entry.id);
                props.items[slot].clear();
                assert!(!props.component_source().contains(&chain));
            }
        }
    }

    #[test]
    fn inspector_limits_reject_nonfinite_out_of_range_and_invalid_hex_input() {
        for entry in ENTRIES {
            for ty in types_for(entry.id) {
                for &m in methods(ty) {
                    if matches!(m.kind, "count" | "px" | "delay" | "timeout") {
                        assert!(m.validate(&m.range().start().to_string()));
                        assert!(m.validate(&m.range().end().to_string()));
                        assert!(!m.validate(&(m.range().end() + 1).to_string()));
                        assert!(!m.validate("-1"));
                    } else if matches!(m.kind, "fraction" | "rems" | "opacity") {
                        for bad in ["NaN", "inf", "-1", "1e9999", "101"] {
                            assert!(!m.validate(bad), "{ty}.{} {bad}", m.name);
                        }
                    } else if m.kind == "color" {
                        assert!(m.validate("#Aa00F1"));
                        for bad in ["#00FF", "#ABCDEF00", "1234567", "猫0000"] {
                            assert!(!m.validate(bad));
                        }
                    }
                    if matches!(m.kind, "constructor" | "template" | "event") {
                        assert!(m.integration().is_some(), "{ty}.{}", m.name);
                    }
                }
            }
        }
    }
}
