//! Optional controls that depend on process and device models.
use super::cores::{self, CoreLimits, Extent, Layout, Picker};
use elegant_ui::design::{opacity, radius};
use elegant_ui::patterns::action;
use elegant_ui::{ButtonExt, Palette, icon, layout};
use gpui_kit::base::Button;
use gpui_kit::{component::input::InputState, prelude::FluentBuilder as _, *};
/// Physical core blocks and individual logical processors. Emits only a local selection.
pub struct CorePicker {
    picker: Picker,
}
impl EventEmitter<Vec<usize>> for CorePicker {}
impl CorePicker {
    pub fn new(layout: Layout) -> Self {
        Self {
            picker: Picker::new(layout, Some(CoreLimits::default())),
        }
    }
    pub fn picker(&self) -> &Picker {
        &self.picker
    }
    fn changed(&self, cx: &mut Context<Self>) {
        cx.emit(self.picker.numbers());
        cx.notify();
    }
}
impl Render for CorePicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let grid = &self.picker;
        let cell = if grid.layout.dense() { 20. } else { 40. };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(format!(
                        "已选 {} / {}",
                        grid.numbers().len(),
                        grid.layout.len()
                    ))
                    .child(div().flex_1())
                    .child(action("reset", "全选", p, false).on_click(cx.listener(
                        |view, _, _, cx| {
                            view.picker.reset();
                            view.changed(cx);
                        },
                    )))
                    .child(action("invert", "反选", p, false).on_click(cx.listener(
                        |view, _, _, cx| {
                            view.picker.invert();
                            view.changed(cx);
                        },
                    ))),
            )
            .children(grid.layout.blocks.iter().enumerate().map(|(i, block)| {
                let tone = match block.part {
                    cores::Part::Efficient => p.cpu_e,
                    cores::Part::LowPower => p.cpu_lp,
                    _ => p.cpu,
                };
                let label = match block.part {
                    cores::Part::Efficient => "能效核",
                    cores::Part::LowPower => "低功耗核",
                    cores::Part::Performance => "性能核",
                    _ => "处理器组",
                };
                let extent = grid.block_extent(i);
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        Button::new(("block", i))
                            .h(px(26.))
                            .justify_start()
                            .gap_2()
                            .child(icon(
                                match extent {
                                    Extent::All => "CheckIcon",
                                    Extent::Some => "MinimizeIcon",
                                    Extent::None => "SquareDashedIcon",
                                },
                                tone,
                            ))
                            .child(label)
                            .on_click(cx.listener(move |view, _, _, cx| {
                                view.picker.toggle_block(i);
                                view.changed(cx);
                            })),
                    )
                    .child(
                        div().flex().flex_wrap().gap_1().children(
                            block
                                .cores
                                .iter()
                                .flat_map(|core| grid.layout.cores[*core].threads.iter().copied())
                                .map(|thread| {
                                    let on = grid.chosen(thread);
                                    let (background, hover, pressed) = if on {
                                        (
                                            tone.opacity(opacity::SELECTED),
                                            tone.opacity(opacity::SELECTED_HOVER),
                                            tone.opacity(opacity::SELECTED_PRESS),
                                        )
                                    } else {
                                        (p.layer, p.hover, p.press)
                                    };
                                    Button::new(("thread", thread))
                                        .size(px(cell))
                                        .rounded(radius::control())
                                        .border_1()
                                        .selected(on)
                                        .border_color(if on { tone } else { p.stroke })
                                        .bg(background)
                                        .hover(move |s| s.bg(hover))
                                        .active(move |s| s.bg(pressed))
                                        .child(thread.to_string())
                                        .on_click(cx.listener(move |view, _, _, cx| {
                                            view.picker.paint_thread(thread, !on);
                                            view.changed(cx);
                                        }))
                                }),
                        ),
                    )
            }))
            .child(
                div()
                    .text_color(p.muted)
                    .child(if grid.numbers().is_empty() {
                        "尚未选择".to_owned()
                    } else {
                        cores::ranges(&grid.numbers())
                    }),
            )
    }
}

/// Editable rule with separate draft and saved state. No system actions are executed.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    name: SharedString,
    field: usize,
    threshold: u8,
    enabled: bool,
}
impl Rule {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            field: 0,
            threshold: 80,
            enabled: true,
        }
    }
    pub fn matches(&self, values: &[u8]) -> bool {
        self.enabled && values.get(self.field).is_some_and(|v| *v >= self.threshold)
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn threshold(&self) -> u8 {
        self.threshold
    }
    pub fn field(&self) -> usize {
        self.field
    }
    pub fn enabled(&self) -> bool {
        self.enabled
    }
}
pub struct RuleEditor {
    saved: Rule,
    draft: Rule,
    fields: Vec<SharedString>,
}
impl EventEmitter<Rule> for RuleEditor {}
impl RuleEditor {
    pub fn new(rule: Rule, fields: Vec<SharedString>) -> Self {
        Self {
            draft: rule.clone(),
            saved: rule,
            fields,
        }
    }
    pub fn saved(&self) -> &Rule {
        &self.saved
    }
    pub fn draft(&self) -> &Rule {
        &self.draft
    }
}
impl Render for RuleEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let dirty = self.draft != self.saved;
        let enabled = self.draft.enabled;
        let choices =
            div()
                .flex()
                .gap_1()
                .flex_wrap()
                .children(self.fields.iter().enumerate().map(|(i, text)| {
                    action(("field", i), text.clone(), p, i == self.draft.field).on_click(
                        cx.listener(move |r, _, _, cx| {
                            r.draft.field = i;
                            cx.notify();
                        }),
                    )
                }));
        let step = |by: i16, label| {
            action(("change", usize::from(by > 0)), label, p, false).on_click(cx.listener(
                move |r, _, _, cx| {
                    r.draft.threshold = (i16::from(r.draft.threshold) + by).clamp(1, 100) as u8;
                    cx.notify();
                },
            ))
        };
        let row = div()
            .flex()
            .gap_2()
            .items_center()
            .child(step(-5, "−"))
            .child(format!("{}%", self.draft.threshold))
            .child(step(5, "+"));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                layout::panel(p)
                    .child(layout::setting(
                        p,
                        "RulesIcon",
                        self.draft.name.clone(),
                        "达到阈值时触发提示",
                        action(
                            "toggle",
                            if enabled { "已启用" } else { "已停用" },
                            p,
                            enabled,
                        )
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.draft.enabled = !v.draft.enabled;
                            cx.notify();
                        })),
                    ))
                    .child(layout::setting(
                        p,
                        "GaugeIcon",
                        "监测指标",
                        "选择一项",
                        choices,
                    ))
                    .child(layout::setting(
                        p,
                        "BellIcon",
                        "触发阈值",
                        "范围 1% 至 100%",
                        row,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(if dirty {
                        "更改未保存"
                    } else {
                        "已保存"
                    })
                    .child(div().flex_1())
                    .child(
                        action("reset", "还原", p, false)
                            .inert_dimmed(!dirty)
                            .on_click(cx.listener(|r, _, _, cx| {
                                r.draft.clone_from(&r.saved);
                                cx.notify();
                            })),
                    )
                    .child(
                        action("save", "保存", p, true)
                            .inert_dimmed(!dirty || self.fields.is_empty())
                            .on_click(cx.listener(|r, _, _, cx| {
                                r.saved.clone_from(&r.draft);
                                cx.emit(r.saved.clone());
                                cx.notify();
                            })),
                    ),
            )
    }
}
use gpui_kit::component::input::InputEvent;
/// Fields emitted by the task form. The caller owns validation and execution policy.
#[derive(Clone)]
pub struct Request {
    target: SharedString,
    arguments: SharedString,
    folder: SharedString,
}
impl Request {
    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn arguments(&self) -> &str {
        &self.arguments
    }
    pub fn folder(&self) -> &str {
        &self.folder
    }
}
pub struct TaskForm {
    target: Entity<InputState>,
    arguments: Entity<InputState>,
    folder: Entity<InputState>,
    error: bool,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Request> for TaskForm {}
impl TaskForm {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let [target, arguments, folder] =
            std::array::from_fn(|_| cx.new(|cx| InputState::new(w, cx)));
        let subscriptions = [&target, &arguments, &folder].map(|field| {
            cx.subscribe(field, |s, _, e, cx| {
                if matches!(e, InputEvent::Change) {
                    s.error = false;
                    cx.notify();
                }
            })
        });
        Self {
            target,
            arguments,
            folder,
            error: false,
            _subscriptions: Vec::from(subscriptions),
        }
    }
    fn submit(&mut self, cx: &mut Context<Self>) {
        let target = self.target.read(cx).value();
        if target.trim().is_empty() {
            self.error = true;
            cx.notify();
            return;
        }
        cx.emit(Request {
            target,
            arguments: self.arguments.read(cx).value(),
            folder: self.folder.read(cx).value(),
        });
    }
}
impl Render for TaskForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .children(
                [
                    ("名称或路径", &self.target),
                    ("参数", &self.arguments),
                    ("起始位置", &self.folder),
                ]
                .map(|(label, state)| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(label)
                        .child(elegant_ui::component::TextField::new(state).label(label))
                }),
            )
            .when(self.error, |d| {
                d.child(div().text_color(p.danger).child("请输入名称或路径"))
            })
            .child(
                div().flex().justify_end().child(
                    action("review", "检查输入", p, true)
                        .on_click(cx.listener(|state, _, _, cx| state.submit(cx))),
                ),
            )
    }
}
