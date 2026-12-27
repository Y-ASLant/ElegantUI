//! Standalone controls. Persistent values belong to the Gallery model.
use super::View;
use elegant_ui::prelude::*;
use gpui_kit::{AnyElement, Axis, FontWeight};

pub(super) struct State {
    checks: [bool; 2],
    density: usize,
    volume: Entity<SliderState>,
    city: Entity<ComboboxState>,
    notes: Entity<TextareaState>,
    chars: usize,
    name: Entity<InputState>,
    error: bool,
    saved: bool,
    label_input: Entity<InputState>,
    unread: usize,
    alert_index: usize,
    hidden: bool,
    completion: u8,
    waiting: bool,
    pub(super) notifications: bool,
    tags: [bool; 3],
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            checks: [true, false],
            density: 0,
            volume: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(42.)
            }),
            city: cx.new(|cx| {
                Combobox::state(
                    [
                        ("beijing", "北京"),
                        ("shanghai", "上海"),
                        ("shenzhen", "深圳"),
                        ("hangzhou", "杭州"),
                        ("chengdu", "成都"),
                        ("guangzhou", "广州"),
                        ("nanjing", "南京"),
                        ("xian", "西安"),
                    ]
                    .map(|(id, name)| ComboItem::new(id, name)),
                    w,
                    cx,
                )
            }),
            notes: cx.new(|cx| TextareaState::new(w, cx).rows(3)),
            chars: 0,
            name: cx.new(|cx| InputState::new(w, cx)),
            error: false,
            saved: false,
            label_input: cx.new(|cx| InputState::new(w, cx)),
            unread: 98,
            alert_index: 0,
            hidden: false,
            completion: 40,
            waiting: false,
            notifications: true,
            tags: [true; 3],
        }
    }
}

pub(super) fn checkbox(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let [a, b] = ui.model().essentials.checks;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            Checkbox::new("all")
                .label("全选")
                .checked(a && b)
                .indeterminate(a != b)
                .on_change(cx.listener(|ui, v: &bool, _, cx| {
                    ui.model_mut().essentials.checks = [*v; 2];
                    cx.notify();
                })),
        )
        .children(["图片", "文档"].into_iter().enumerate().map(|(i, text)| {
            Checkbox::new(("file", i))
                .label(text)
                .checked([a, b][i])
                .on_change(cx.listener(move |ui, v: &bool, _, cx| {
                    ui.model_mut().essentials.checks[i] = *v;
                    cx.notify();
                }))
        }))
        .into_any_element()
}

pub(super) fn radio(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let active = ui.model().essentials.density;
    RadioGroup::new("density")
        .axis(Axis::Horizontal)
        .flex()
        .items_center()
        .gap_3()
        .children(
            ["舒适", "紧凑", "自动"]
                .into_iter()
                .enumerate()
                .map(|(i, text)| {
                    Radio::new(("density", i))
                        .label(text)
                        .checked(active == i)
                        .disabled(i == 2)
                        .on_change(cx.listener(move |ui, _, _, cx| {
                            ui.model_mut().essentials.density = i;
                            cx.notify();
                        }))
                }),
        )
        .into_any_element()
}

pub(super) fn slider(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let volume = &ui.model().essentials.volume;
    div()
        .w_full()
        .max_w(px(320.))
        .flex()
        .gap_2()
        .items_center()
        .child(
            div().flex_1().min_w_0().child(
                Slider::new(volume)
                    .label("音量")
                    .on_change(cx.listener(|_, _, _, cx| cx.notify())),
            ),
        )
        .child(
            div()
                .w(px(40.))
                .child(format!("{:.0}%", volume.read(cx).value().end())),
        )
        .into_any_element()
}

pub(super) fn combobox(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(268.))
        .child(
            Combobox::new(&ui.model().essentials.city)
                .placeholder("选择城市")
                .search_placeholder("搜索城市或拼音"),
        )
        .into_any_element()
}

pub(super) fn textarea(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().essentials;
    div()
        .w_full()
        .max_w(px(380.))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            Textarea::new(&s.notes)
                .label("备注")
                .placeholder("输入多行备注")
                .on_change(cx.listener(|ui, text: &SharedString, _, cx| {
                    ui.model_mut().essentials.chars = text.chars().count();
                    cx.notify();
                })),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .text_size(theme::font(12.))
                .text_color(ui.palette().muted)
                .child(format!("{} 个字符", s.chars)),
        )
        .into_any_element()
}

pub(super) fn form(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().essentials;
    let owner = cx.weak_entity();
    let field = FormField::new()
        .label("项目名称")
        .required(true)
        .when(s.error, |d| d.error("请输入项目名称"))
        .child(
            TextField::new(&s.name)
                .label("项目名称")
                .placeholder("输入名称")
                .on_change(cx.listener(|ui, _, _, cx| {
                    let s = &mut ui.model_mut().essentials;
                    s.error = false;
                    s.saved = false;
                    cx.notify();
                })),
        );
    div()
        .w_full()
        .max_w(px(380.))
        .child(Form::new("project").small().child(field).on_submit(
            if s.saved { "已保存" } else { "保存" },
            move |w, cx| {
                let _ = owner.update(cx, |ui, cx| {
                    let data = &mut ui.model_mut().essentials;
                    data.error = data.name.read(cx).value().trim().is_empty();
                    data.saved = !data.error;
                    if data.error {
                        data.name.update(cx, |input, cx| input.focus(w, cx));
                    }
                    cx.notify();
                });
            },
        ))
        .into_any_element()
}

pub(super) fn label(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let input = &ui.model().essentials.label_input;
    div()
        .flex()
        .w_full()
        .max_w(px(260.))
        .gap_3()
        .items_center()
        .child(
            Label::new("昵称")
                .required(true)
                .for_control(&input.focus_handle(cx)),
        )
        .child(
            div().flex_1().min_w_0().child(
                TextField::new(input)
                    .label("昵称")
                    .placeholder("点击左侧标签"),
            ),
        )
        .into_any_element()
}

pub(super) fn badge(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let count = ui.model().essentials.unread;
    div()
        .flex()
        .items_center()
        .gap_6()
        .child(
            Badge::new().count(count).child(
                Button::new("read")
                    .icon("BellIcon")
                    .accessibility_label(format!("清空 {count} 条未读消息"))
                    .on_click(cx.listener(|ui, _, _, cx| {
                        ui.model_mut().essentials.unread = 0;
                        cx.notify();
                    })),
            ),
        )
        .child(
            Button::new("add")
                .icon("PlusIcon")
                .label("添加")
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().essentials.unread += 1;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn alert(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().essentials;
    if s.hidden {
        return Button::new("next")
            .label("下一条提示")
            .on_click(cx.listener(|ui, _, _, cx| {
                let s = &mut ui.model_mut().essentials;
                s.hidden = false;
                s.alert_index = (s.alert_index + 1) % 3;
                cx.notify();
            }))
            .into_any_element();
    }
    let (kind, message) = [
        (Status::Success, "更改已保存"),
        (Status::Warning, "请检查输入内容"),
        (Status::Error, "无法同步更改"),
    ][s.alert_index];
    div()
        .w_full()
        .max_w(px(380.))
        .child(
            Alert::new("notice", message)
                .variant(kind)
                .on_close(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().essentials.hidden = true;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn progress(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().essentials;
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .max_w(px(360.))
        .child(
            Progress::new("progress")
                .label("传输进度")
                .value(s.completion as f32)
                .indeterminate(s.waiting),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().child(if s.waiting {
                    "等待中".to_owned()
                } else {
                    format!("{}%", s.completion)
                }))
                .child(
                    Button::new("advance")
                        .small()
                        .disabled(s.waiting)
                        .label(if s.completion == 100 {
                            "重置"
                        } else {
                            "+20%"
                        })
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().essentials;
                            s.completion = if s.completion == 100 {
                                0
                            } else {
                                s.completion + 20
                            };
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("wait")
                        .small()
                        .label(if s.waiting { "继续" } else { "等待" })
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().essentials;
                            s.waiting = !s.waiting;
                            cx.notify();
                        })),
                ),
        )
        .into_any_element()
}

pub(super) fn popover(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let enabled = ui.model().essentials.notifications;
    let toggle = Switch::new("receive")
        .label("接收通知")
        .checked(enabled)
        .on_change(cx.listener(|ui, v: &bool, _, cx| {
            ui.model_mut().essentials.notifications = *v;
            cx.notify();
        }));
    Popover::new("preferences")
        .label("通知偏好")
        .icon("BellIcon")
        .width(px(222.))
        .content(move |_, _, cx| {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::MEDIUM).child("接收通知"))
                        .child(toggle),
                )
                .child(
                    div().flex().justify_end().child(
                        Button::new("close")
                            .small()
                            .label("完成")
                            .on_click(cx.listener(|state, _, w, cx| state.dismiss(w, cx))),
                    ),
                )
        })
        .into_any_element()
}

pub(super) fn tag(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let visible = ui.model().essentials.tags;
    div()
        .flex()
        .items_center()
        .gap_1()
        .children(
            ["设计", "开发", "测试"]
                .into_iter()
                .enumerate()
                .filter(|(i, _)| visible[*i])
                .map(|(i, name)| {
                    Tag::new(("tag", i))
                        .label(name)
                        .variant([Status::Busy, Status::Success, Status::Neutral][i])
                        .on_remove(cx.listener(move |ui, _, _, cx| {
                            ui.model_mut().essentials.tags[i] = false;
                            cx.notify();
                        }))
                }),
        )
        .child(
            Button::new("restore")
                .small()
                .variant(Tone::Ghost)
                .icon("ResetIcon")
                .accessibility_label("还原标签")
                .tooltip("还原标签")
                .disabled(visible.iter().all(|v| *v))
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().essentials.tags = [true; 3];
                    cx.notify();
                })),
        )
        .into_any_element()
}
