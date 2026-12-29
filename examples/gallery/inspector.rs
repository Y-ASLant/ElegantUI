//! Live properties and Rust export. Keep generated literals separate from
//! identifiers, which always come from the closed set of supported controls.
#[path = "inspector/controls.rs"]
mod controls;
#[path = "inspector/emit.rs"]
mod emit;
#[path = "inspector/events.rs"]
mod events;
#[path = "inspector/preview.rs"]
mod preview;
#[path = "inspector/recipes.rs"]
mod recipes;
#[cfg(feature = "ui-tests")]
#[path = "inspector/states.rs"]
pub(super) mod states;
use super::{ENTRIES, Entry, View, ui};
use gpui_kit::{
    component::input::{InputEvent, InputState},
    prelude::FluentBuilder as _,
    *,
};
use ui::component::{self as c, ControlSize, Disableable, Sizable, Status, Tone};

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
const ICONS: [&str; 5] = ["", "CheckIcon", "SettingsIcon", "RefreshIcon", "StarIcon"];
const PADDING: [usize; 4] = [0, 8, 16, 24];
const STATES: [c::PreviewState; 5] = [
    c::PreviewState::Natural,
    c::PreviewState::Hover,
    c::PreviewState::Pressed,
    c::PreviewState::Focus,
    c::PreviewState::Disabled,
];
const RADII: [usize; 5] = [0, 6, 10, 14, 20];
const PAINTS: [u32; 6] = [0, 0x0067c0, 0x13865a, 0x7654c5, 0xc75029, 0xffbc32];
const WIDTH: [usize; 4] = [0, 240, 360, 480];

struct Props {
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
    button_state: usize,
    radius: usize,
    paint: usize,
}

impl Props {
    fn set_status(&mut self, index: usize) {
        self.color = index;
        if self.kind == Pill && !self.custom_label {
            self.text = ["待处理", "正常", "警告", "错误", "忙碌"][index].into();
        }
    }
    fn initial(entry: &Entry) -> Self {
        let id = entry.id;
        Self {
            kind: Kind::for_id(id),
            text: match id {
                "button" => "新建项目",
                "input" => "输入项目名称",
                "search_field" => "搜索文件名称",
                "pill" | "status" => "正常",
                "keycaps" | "keys_inline" => "Ctrl+Shift+P",
                "avatar" => "Elegant UI",
                "switch" | "toggle" => "接收通知",
                "empty_state" => "暂无内容",
                _ => entry.title,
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
            button_state: 0,
            radius: 1,
            paint: 0,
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
            .rounded(px(RADII[self.radius] as f32))
            .when(self.tinted, |d| d.bg(p.accent.opacity(0.08)))
            .when(self.paint > 0, |d| {
                d.bg(Hsla::from(rgb(PAINTS[self.paint])).opacity(0.18))
            })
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
                lab.record("on_change · 文字");
                lab.code.take();
                let text = field.read(cx).value();
                if text.as_ref() != lab.props.text {
                    lab.props.custom_label = true;
                    lab.props.text = text.to_string();
                }
                cx.notify();
            }
        });
        state.inspector = Some(Box::new(Inspector {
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
        edit(&mut lab.props);
        lab.record("属性变更");
        cx.notify();
    }
}

impl Inspector {
    fn has_recipe(&self) -> bool {
        self.props.kind == Scenario && matches!(self.entry.module, "suite" | "families")
    }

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
                        if self.props.kind == Scenario && !self.has_recipe() {
                            "布局属性"
                        } else {
                            "控件属性"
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
                                    "重置",
                                    Some("ResetIcon"),
                                    Tone::Ghost,
                                )
                                .on_click(reset),
                            ),
                    ),
            )
            .child(self.controls(ui, w, cx))
            .when_some(self.events.as_ref().filter(|log| log.open), |d, log| {
                d.child(log.panel(ui, cx))
            })
    }

    pub(super) fn code(&self) -> SharedString {
        self.code
            .get_or_init(|| self.props.export(self.entry.id).into())
            .clone()
    }
    pub(super) fn heading(&self) -> &'static str {
        if self.props.kind == Scenario && !self.has_recipe() {
            "Rust · Gallery 运行示例"
        } else {
            "Rust · 独立程序"
        }
    }
}

/// Compile this output in CI to catch builder/API drift, including escaped literals.
pub(super) fn emit_fixture() {
    println!("#![allow(dead_code)]");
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
    w: &mut Window,
    cx: &mut Context<View>,
) -> AnyElement {
    let model = w.use_keyed_state((ElementId::from(id), "generated-rust"), cx, |w, cx| {
        c::EditorState::new(w, cx)
            .language("rust")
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
        .child(c::Editor::new(&model).readonly(true).label("Rust"))
        .into_any_element()
}

pub(super) fn suite_options(ui: &View, normal: ControlSize) -> (ControlSize, bool) {
    ui.model()
        .inspector
        .as_ref()
        .filter(|lab| lab.has_recipe())
        .map_or((normal, false), |lab| {
            (SIZES[lab.props.size], lab.props.disabled)
        })
}
