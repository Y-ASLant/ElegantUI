//! Live properties and Rust export. Keep generated literals separate from
//! identifiers, which always come from the closed set of supported controls.
#[path = "inspector/controls.rs"]
mod controls;
#[path = "inspector/details.rs"]
mod details;
#[path = "inspector/editor.rs"]
mod editor;
#[path = "inspector/emit.rs"]
mod emit;
#[path = "inspector/events.rs"]
mod events;
#[path = "inspector/picker.rs"]
mod picker;
#[path = "inspector/preview.rs"]
mod preview;
#[path = "inspector/samples.rs"]
mod samples;
#[path = "inspector/schema.rs"]
mod schema;
#[cfg(feature = "ui-tests")]
#[path = "inspector/states.rs"]
pub(super) mod states;
use super::locale::tr;
use schema::{Configure, ConfigureItem};
include!("inspector/configure.rs");
include!("inspector/catalog.rs");

use super::{ENTRIES, Entry, View, ui};
use gpui_kit::{
    component::input::{InputEvent, InputState},
    prelude::FluentBuilder as _,
    *,
};
use ui::component::{self as c, ControlSize, Disableable, Sizable, Status, Tone};
use ui::kit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Button,
    Switch,
    Checkbox,
    Radio,
    Progress,
    Ring,
    Badge,
    Tag,
    Alert,
    Pill,
    Avatar,
    Label,
    Link,
    Rating,
    Spinner,
    Keycaps,
    EmptyState,
    Skeleton,
    Input,
    Search,
    Scenario,
}
use Kind::*;

impl Kind {
    fn for_id(id: &str) -> Self {
        match id {
            "button" | "loading_button" | "small" | "disabled" | "tones" | "icon_buttons"
            | "sizes" => Button,
            "switch" | "toggle" => Switch,
            "checkbox" => Checkbox,
            "radio" => Radio,
            "progress" => Progress,
            "progress_circle" => Ring,
            "pill" | "status" => Pill,
            "badge" => Badge,
            "tag" => Tag,
            "alert" => Alert,
            "avatar" => Avatar,
            "label" => Label,
            "link" => Link,
            "rating" => Rating,
            "loading" => Spinner,
            "keycaps" | "keys_inline" => Keycaps,
            "empty_state" => EmptyState,
            "skeleton" => Skeleton,
            "input" | "input_event" => Input,
            "search_field" => Search,
            _ => Scenario,
        }
    }
    fn toggle(self) -> bool {
        matches!(self, Switch | Checkbox | Radio)
    }
    fn status(self) -> bool {
        matches!(self, Progress | Badge | Tag | Alert | Pill)
    }
    fn disabled(self) -> bool {
        self.toggle()
            || matches!(
                self,
                Button | Avatar | Label | Link | Rating | Input | Search | Tag
            )
    }
    fn text(self) -> bool {
        !matches!(self, Rating | Spinner | Skeleton | Scenario | Ring)
    }
}

const SIZES: [ControlSize; 4] = [
    ControlSize::XSmall,
    ControlSize::Small,
    ControlSize::Medium,
    ControlSize::Large,
];
const TONES: [Tone; 4] = [Tone::Plain, Tone::Accent, Tone::Danger, Tone::Ghost];
const COLORS: [Status; 5] = [
    Status::Neutral,
    Status::Success,
    Status::Warning,
    Status::Error,
    Status::Busy,
];
static ICONS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
    let mut names = vec!["", "CheckIcon"];
    names.extend(
        ui::assets::NAMES
            .iter()
            .map(|(name, _)| *name)
            .filter(|s| *s != "CheckIcon"),
    );
    names
});
const PADDING: [usize; 4] = [0, 8, 16, 24];
use preview::Simulation;
const RADII: [usize; 5] = [0, 6, 10, 14, 20];
const PAINTS: [u32; 5] = [0x0067c0, 0x13865a, 0x7654c5, 0xc75029, 0xffbc32];
const WIDTH: [usize; 4] = [0, 240, 360, 480];

#[derive(Clone)]
struct Props {
    id: &'static str,
    extra: schema::Overrides,
    items: Vec<schema::Overrides>,
    choice: picker::Choice,
    kind: Kind,
    size: usize,
    text: String,
    tone: usize,
    color: usize,
    custom_label: bool,
    checked: bool,
    disabled: bool,
    readonly: bool,
    invalid: bool,
    outline: bool,
    banner: bool,
    masked: bool,
    show_label: bool,
    busy: bool,
    icon: usize,
    value: usize,
    width: usize,
    padding: usize,
    border: bool,
    align: usize,
    tinted: bool,
    simulation: Simulation,
    radius: usize,
    paint: Option<u32>,
}

impl Props {
    fn set_status(&mut self, index: usize) {
        self.color = index;
        if self.kind == Pill && !self.custom_label {
            self.text =
                [tr("待处理"), tr("正常"), tr("警告"), tr("错误"), tr("忙碌")][index].into();
        }
    }
    fn initial(entry: &Entry) -> Self {
        let id = entry.id;
        let mut extra = std::collections::BTreeMap::new();
        if id == "compact" {
            extra.insert("compact", "true".to_string());
        }
        Self {
            id,
            extra,
            items: vec![Default::default(); child_slots(id).len()],
            choice: picker::Choice::new(id),
            kind: Kind::for_id(id),
            text: match id {
                "button" => tr("新建项目"),
                "select" | "format_select" | "keyed" => tr("导出格式"),
                "input" => tr("输入项目名称"),
                "search_field" => tr("搜索文件名称"),
                "pill" | "status" => tr("正常"),
                "keycaps" | "keys_inline" => "Ctrl+Shift+P",
                "avatar" => "Elegant UI",
                "switch" | "toggle" => tr("接收通知"),
                "empty_state" => tr("暂无内容"),
                _ => entry.display_title(),
            }
            .to_owned(),
            size: if matches!(
                id,
                "small" | "transfer_list" | "data_grid" | "property_grid" | "event_timeline"
            ) {
                1
            } else {
                2
            },
            tone: 1,
            color: 1,
            custom_label: false,
            checked: true,
            disabled: id == "disabled",
            readonly: false,
            invalid: false,
            outline: false,
            banner: false,
            masked: false,
            show_label: false,
            busy: matches!(id, "loading_button" | "loading" | "skeleton"),
            icon: 1,
            value: 3,
            width: 0,
            padding: 1,
            border: false,
            align: 1,
            tinted: false,
            simulation: Simulation::Natural,
            radius: 1,
            paint: None,
        }
    }

    fn frame(&self, child: AnyElement, p: ui::Palette) -> AnyElement {
        div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .when(self.width != 0, |d| d.max_w(px(WIDTH[self.width] as f32)))
            .map(|d| match self.align {
                0 => d.justify_start(),
                2 => d.justify_end(),
                _ => d.justify_center(),
            })
            .p(px(PADDING[self.padding] as f32))
            .when(self.border, |d| d.border_1().border_color(p.stroke_strong))
            .rounded(ui::design::radius::surface())
            .when(self.tinted, |d| d.bg(p.accent.opacity(0.08)))
            .child(child)
            .into_any_element()
    }
}

pub(super) struct Inspector {
    entry: &'static Entry,
    #[cfg(feature = "ui-tests")]
    case: &'static str,
    props: Props,
    code: std::cell::OnceCell<SharedString>,
    output: usize,
    group: usize,
    component_index: usize,
    item_index: usize,
    revision: usize,
    method: Option<&'static str>,
    field: Entity<InputState>,
    issue: Option<&'static str>,
    _edit_watch: Subscription,
    label: Entity<InputState>,
    input: Entity<InputState>,
    events: Option<events::EventLog>,
    _watch: Subscription,
}

pub(super) fn toggle(ui: &mut View, entry: &'static Entry, w: &mut Window, cx: &mut Context<View>) {
    ui.close_select();
    let state = ui.model_mut();
    state.detail_scroll.set_offset(Point::default());
    if state.inspector.take().is_none() {
        let props = Props::initial(entry);
        let label = cx.new(|cx| InputState::new(w, cx));
        label.update(cx, |input, cx| input.set_value(props.text.clone(), w, cx));
        let watch = cx.subscribe(&label, |ui, field, e, cx| {
            if matches!(e, InputEvent::Change)
                && let Some(lab) = ui.model_mut().inspector.as_mut()
            {
                lab.record(tr("on_change · 文字"));
                lab.code.take();
                let text = field.read(cx).value();
                if text.as_ref() != lab.props.text {
                    lab.props.custom_label = true;
                    lab.props.text = text.to_string();
                }
                cx.notify();
            }
        });
        let field = cx.new(|cx| InputState::new(w, cx));
        let edit_watch = cx.subscribe(&field, |ui, field, event, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(lab) = ui.model_mut().inspector.as_mut()
                && let Some(method) = lab.method
            {
                let value = field.read(cx).value().to_string();
                if value != lab.entry_text(method) || lab.issue.is_some() {
                    lab.apply_entry(method, &value);
                }
                cx.notify();
            }
        });
        state.inspector = Some(Box::new(Inspector {
            output: 0,
            group: 0,
            revision: 0,
            component_index: 0,
            item_index: 0,
            method: None,
            field,
            issue: None,
            _edit_watch: edit_watch,
            entry,
            #[cfg(feature = "ui-tests")]
            case: "control",
            props,
            code: Default::default(),
            label,
            input: cx.new(|cx| InputState::new(w, cx)),
            events: state
                .preferences
                .profile
                .options
                .developer_mode
                .then(events::EventLog::default),
            _watch: watch,
        }));
    }
    state.focus.focus(w, cx);
    cx.notify();
}

fn update(ui: &mut View, cx: &mut Context<View>, edit: impl FnOnce(&mut Props)) {
    if let Some(lab) = ui.model_mut().inspector.as_mut() {
        lab.code.take();
        let old = (lab.props.size, lab.props.disabled, lab.props.simulation);
        edit(&mut lab.props);
        if old != (lab.props.size, lab.props.disabled, lab.props.simulation)
            && matches!(lab.props.primary(), "Stepper" | "ShortcutRecorder")
        {
            lab.revision = lab.revision.wrapping_add(1);
        }
        lab.record(tr("属性变更"));
        cx.notify();
    }
}

impl Inspector {
    pub(super) fn render(
        &self,
        ui: &View,
        w: &mut Window,
        cx: &mut Context<View>,
    ) -> Stateful<Div> {
        let p = ui.palette();
        let reset = cx.listener(|ui: &mut View, _, w, cx| {
            if let Some(lab) = ui.model_mut().inspector.as_mut() {
                lab.code.take();
                lab.props = Props::initial(lab.entry);
                lab.method = None;
                lab.issue = None;
                lab.group = 0;
                lab.revision += 1;
                lab.component_index = 0;
                lab.item_index = 0;
                lab.label.update(cx, |input, cx| {
                    input.set_value(lab.props.text.clone(), w, cx)
                });
                lab.input.update(cx, |input, cx| input.set_value("", w, cx));
                ui.close_select();
                cx.notify();
            }
        });
        super::surface(p)
            .id("inspector-panel")
            .debug_selector(|| "inspector-panel".into())
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(self.preview(ui, w, cx))
            .child(
                div()
                    .border_t_1()
                    .border_color(p.stroke)
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .pt_2()
                    .child(super::layout_title(
                        p,
                        if !self.props.standalone() {
                            tr("布局属性")
                        } else {
                            tr("控件属性")
                        },
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when_some(self.events.as_ref(), |d, events| {
                                d.child(events.toggle(ui, cx))
                            })
                            .child(
                                ui.btn_small(
                                    "inspector-reset",
                                    tr("重置"),
                                    Some("ResetIcon"),
                                    Tone::Ghost,
                                )
                                .on_click(reset),
                            ),
                    ),
            )
            .child(self.panel_body(ui, w, cx))
            .when_some(self.events.as_ref().filter(|log| log.open), |d, log| {
                d.child(log.panel(ui, cx))
            })
    }

    pub(super) fn switch_language(&mut self, previous: bool, w: &mut Window, cx: &mut App) {
        let old = super::locale::scoped(previous, || Props::initial(self.entry));
        let new = Props::initial(self.entry);
        if !self.props.custom_label {
            if self.props.kind == Pill {
                self.props.set_status(self.props.color);
            } else {
                self.props.text = new.text;
            }
            self.label.update(cx, |input, cx| {
                input.set_value(self.props.text.clone(), w, cx)
            });
        }
        let selection = &mut self.props.choice;
        if selection.placeholder == old.choice.placeholder {
            selection.placeholder = new.choice.placeholder;
        }
        if selection.search_hint == old.choice.search_hint {
            selection.search_hint = new.choice.search_hint;
        }
        for option in &mut selection.options {
            if let Some((_, translated)) = old
                .choice
                .options
                .iter()
                .zip(&new.choice.options)
                .find(|(before, _)| before.key == option.key && before.label == option.label)
            {
                option.label.clone_from(&translated.label);
            }
        }
        self.revision = self.revision.wrapping_add(1);
        self.issue = None;
        self.code.take();
        if let Some(key) = self.method {
            let value = self.entry_text(key);
            self.field
                .update(cx, |input, cx| input.set_value(value, w, cx));
        }
    }

    pub(super) fn code(&self) -> SharedString {
        self.code
            .get_or_init(|| match self.output {
                1 if self.props.standalone() => self.props.component_source().into(),
                1 => self.entry.source().into(),
                2 => self.props.dependency().into(),
                _ => self.props.export(self.entry.id).into(),
            })
            .clone()
    }
    pub(super) fn output_picker(&self, ui: &View, cx: &mut Context<View>) -> AnyElement {
        let independent = self.props.standalone();
        ui.select(
            "export-kind",
            tr("导出内容"),
            vec![
                if independent {
                    tr("完整程序")
                } else {
                    tr("演示程序")
                }
                .into(),
                if independent {
                    tr("组件代码")
                } else {
                    tr("原始源码")
                }
                .into(),
                tr("Cargo 依赖").into(),
            ],
            Some(self.output),
            false,
            |ui, index, _, cx| {
                if let Some(lab) = ui.model_mut().inspector.as_mut() {
                    lab.output = index;
                    lab.code.take();
                    cx.notify();
                }
            },
            cx,
        )
    }
    pub(super) fn language(&self) -> &'static str {
        if self.output == 2 { "toml" } else { "rust" }
    }
}

/// Public SDK examples for the documentation generator and consumer tests.
pub(super) fn emit_catalog() {
    let rows: Vec<_> = ENTRIES
        .iter()
        .map(|entry| {
            let s = Props::initial(entry);
            let mut changed = Props::initial(entry);
            changed.exercise_parameters();
            let mut interfaces = std::collections::BTreeMap::new();
            for &ty in types_for(entry.id) {
                for field in schema::methods(ty) {
                    if let Some(source) = field.integration() {
                        interfaces.insert(format!("{ty}.{}",field.name),source);
                    }
                }
            }
            let (english_program, english_component) = super::locale::scoped(true, || {
                let english=Props::initial(entry);
                (english.export(entry.id), english.component_source())
            });
            serde_json::json!({
                "english_program":english_program, "english_component":english_component,
                "id":entry.id, "type":s.primary(), "independent":s.standalone(), "interfaces":interfaces,
                "custom":changed.export(entry.id), "custom_component":changed.component_source(),
                "program":s.export(entry.id), "component":s.component_source(),
                "dependency":s.dependency(),
            })
        })
        .collect();
    println!("{}", serde_json::to_string(&rows).unwrap());
}

/// Compile this output in CI to catch builder/API drift, including escaped literals.
pub(super) fn emit_fixture() {
    println!("#![allow(dead_code)]\n#![deny(unused_variables)]");
    for (i, e) in ENTRIES.iter().enumerate() {
        let mut props = Props::initial(e);
        props.text = String::from("引号 \" ). 换行\n\\ 路径 🦀");
        props.tinted = true;
        props.border = true;
        props.width = 2;
        println!("mod example_{i} {{\n{}\n}}", props.export(e.id));
    }
    println!("fn main() {{}}");
}

#[cfg(feature = "ui-tests")]
pub(super) fn toggle_border(ui: &mut View, cx: &mut Context<View>) {
    update(ui, cx, |s| s.border = !s.border);
}

pub(super) fn source_view(
    id: &'static str,
    code: SharedString,
    language: &'static str,
    w: &mut Window,
    cx: &mut Context<View>,
) -> AnyElement {
    let model = w.use_keyed_state((ElementId::from(id), language), cx, |w, cx| {
        c::EditorState::new(w, cx)
            .language(language)
            .line_number(true)
            .searchable(true)
            .soft_wrap(false)
            .default_value(code.clone())
    });
    if model.read(cx).value() != code {
        model.update(cx, |input, cx| input.set_value(code, w, cx));
    }
    div()
        .h(px(352.))
        .min_w_0()
        .child(c::Editor::new(&model).readonly(true).label(language))
        .into_any_element()
}

pub(super) fn suite_options(ui: &View, normal: ControlSize) -> (ControlSize, bool) {
    ui.model()
        .inspector
        .as_ref()
        .filter(|lab| lab.props.kind == Scenario && lab.props.standalone())
        .map_or((normal, false), |lab| {
            (SIZES[lab.props.size], lab.props.disabled)
        })
}

#[cfg(test)]
mod tests {
    use super::{ENTRIES, Props, Simulation, schema};
    fn initial(id: &str) -> Props {
        Props::initial(ENTRIES.iter().find(|e| e.id == id).unwrap())
    }

    #[test]
    fn export_keeps_real_flags_but_omits_preview_only_state_and_layout() {
        let mut s = initial("button");
        s.simulation = Simulation::Pressed;
        s.busy = true;
        s.disabled = true;
        s.padding = 3;
        s.border = true;
        s.extra.insert("tooltip", "a\"b\\c".into());
        let snippet = s.component_source();
        assert!(snippet.contains(".loading(true)") && snippet.contains(".disabled(true)"));
        assert!(snippet.contains(r#".tooltip("a\"b\\c")"#));
        assert!(
            !snippet.contains(".preview_state")
                && !snippet.contains(".border_1")
                && !snippet.contains("fn main")
        );
        assert!(s.export("button").contains(".border_1()"));
        assert!(!s.dependency().contains("elegant-ui-gallery"));
    }

    #[test]
    fn select_has_stable_keys_and_rejects_ambiguous_data() {
        let mut s = initial("select");
        let mut options = s.choice.options.clone();
        options.reverse();
        s.choice.replace(options.clone()).unwrap();
        assert_eq!(s.choice.selected.as_deref(), Some("jpeg"));
        options.push(options[0].clone());
        assert!(s.choice.replace(options).is_err());
        assert_eq!(s.choice.options.len(), 4);
        s.choice.clearable = true;
        s.choice.search = true;
        s.choice.width = 312;
        s.choice.height = 144;
        s.choice.variable = true;
        s.choice.replace(Vec::new()).unwrap();
        assert!(s.choice.selected.is_none());
        let code = s.component_source();
        for method in [
            "menu_width(px(312.0))",
            "menu_max_h(px(144.0))",
            "variable_item_height(true)",
            "on_clear(",
            "search_placeholder(",
            "on_change(",
        ] {
            assert!(code.contains(method), "{method}");
        }
    }

    #[test]
    fn every_editable_parameter_is_exported_and_only_accepts_typed_input() {
        for entry in ENTRIES {
            let mut s = Props::initial(entry);
            s.exercise_parameters();
            if !s.standalone() {
                continue;
            }
            let code = s.component_source();
            assert!(!code.contains(".configured(props)") && !code.contains("elegant_ui_gallery::"));
            for name in s.extra.keys() {
                assert!(code.contains(&format!(".{name}(")), "{} {name}", entry.id);
            }
            for m in schema::methods(s.primary()) {
                if m.editable() && !matches!(m.kind, "text" | "slot2" | "slot3" | "strings") {
                    assert!(!m.validate("0); panic!() //"), "{} {}", entry.id, m.name);
                }
            }
        }
    }
}
