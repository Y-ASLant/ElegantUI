use super::View;
use elegant_ui::{
    self as ui, ButtonExt, ToastKind, Tone, bounce, controls::*, gesture, scrollbar, widgets,
};
use gpui_kit::{component::input::InputState, *};
use std::{rc::Rc, time::Instant};
pub(super) struct State {
    pub(super) recorder: Entity<ShortcutRecorder>,
    step: Entity<Stepper>,
    pub(super) order: Entity<Sortable>,
    pub(super) wrap: Entity<Sortable>,
    secret: Entity<InputState>,
    masked: bool,
    count: i32,
    enabled: bool,
    toggle: bool,
    overridden: bool,
    preferred: usize,
    listing: bool,
    choice: usize,
    status: usize,
    lit: bool,
    changed: Option<Instant>,
    eye: bool,
    pub(super) scroll: ScrollHandle,
    bounce: ScrollHandle,
    stretch: bounce::Stretch,
    pub(super) divider: gesture::Divider,
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            recorder: cx.new(|cx| ShortcutRecorder::new("Ctrl+Shift+KeyP", cx)),
            step: cx.new(|cx| Stepper::new(100, 50..=200, cx).step(5).unit("%")),
            order: cx.new(|_| Sortable::new(["标题", "正文", "附注"])),
            wrap: cx.new(|_| Sortable::new(["一", "二", "三", "四"]).wrap()),
            secret: cx.new(|cx| InputState::new(w, cx).masked(true)),
            masked: true,
            count: 0,
            enabled: false,
            toggle: true,
            overridden: true,
            preferred: 0,
            listing: false,
            choice: 0,
            status: 0,
            lit: false,
            changed: None,
            eye: true,
            scroll: ScrollHandle::new(),
            bounce: ScrollHandle::new(),
            stretch: bounce::Stretch::inside(),
            divider: gesture::Divider::new(90., 52., 150.),
        }
    }
}

pub(super) fn tones(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_2()
        .children(
            [
                ("普通", Tone::Plain),
                ("强调", Tone::Accent),
                ("危险", Tone::Danger),
                ("幽灵", Tone::Ghost),
            ]
            .map(|(text, tone)| {
                ui.btn(text, text, None, tone)
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        ui.notify_toast(ToastKind::Info, format!("已点击{text}按钮"));
                        cx.notify();
                    }))
            }),
        )
        .into_any_element()
}

pub(super) fn small(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            ui.btn_small("less", "减一", None, Tone::Plain)
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().inputs.count -= 1;
                    cx.notify();
                })),
        )
        .child(ui.model().inputs.count.to_string())
        .child(
            ui.btn_small_glyph("increment-count", "加一", "PlusIcon", 13., Tone::Accent)
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().inputs.count += 1;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn disabled(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let enabled = ui.model().inputs.enabled;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(ui.switch(
            "enable",
            "允许点击",
            enabled,
            false,
            |ui, v, _, _| ui.model_mut().inputs.enabled = v,
            w,
            cx,
        ))
        .child(
            ui.btn("send", "测试按钮", None, Tone::Accent)
                .inert_dimmed(!enabled)
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.notify_toast(ToastKind::Success, "已启用");
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn toggle(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.toggle(
        "tip",
        "显示说明",
        ui.model().inputs.toggle,
        false,
        |ui, v, _, _| ui.model_mut().inputs.toggle = v,
        w,
        cx,
    )
}

pub(super) fn stepper(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    ui.model().inputs.step.clone().into_any_element()
}

pub(super) fn recorder(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    ui.model().inputs.recorder.clone().into_any_element()
}

pub(super) fn overridden(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().inputs;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(ui.switch(
            "override",
            "跟随系统",
            s.overridden,
            false,
            |ui, v, _, _| ui.model_mut().inputs.overridden = v,
            w,
            cx,
        ))
        .child(ui.select_superseded(
            "preference",
            "对比度",
            vec!["标准对比度".into(), "高对比度".into()],
            Some(s.preferred),
            s.overridden,
            |ui, i, _, _| ui.model_mut().inputs.preferred = i,
            cx,
        ))
        .into_any_element()
}

pub(super) fn relisted(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let options = |more| {
        if more {
            vec!["本地".into(), "云端".into(), "归档".into()]
        } else {
            vec!["本地".into(), "云端".into()]
        }
    };
    let state = &ui.model().inputs;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(ui.switch(
            "more",
            "显示归档",
            state.listing,
            false,
            |ui, v, _, _| {
                let s = &mut ui.model_mut().inputs;
                s.listing = v;
                if !v {
                    s.choice = s.choice.min(1);
                }
            },
            w,
            cx,
        ))
        .child(ui.select_relisted(
            "sources",
            "来源",
            options(state.listing),
            Some(state.choice),
            false,
            move |ui, _, _| {
                let s = &ui.model().inputs;
                let (rows, i) = (options(s.listing), s.choice);
                if let Some(menu) = ui.open_list_mut() {
                    menu.relist(
                        rows,
                        Some(i),
                        Rc::new(|ui, i, _, _| ui.model_mut().inputs.choice = i),
                        false,
                    );
                }
            },
            |ui, i, _, _| ui.model_mut().inputs.choice = i,
            cx,
        ))
        .into_any_element()
}

pub(super) fn secret(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().inputs;
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div().w(px(170.)).child(
                elegant_ui::component::TextField::new(&s.secret)
                    .label("演示文本")
                    .placeholder("示例文本"),
            ),
        )
        .child(
            ui.btn(
                "show",
                "",
                Some(if s.masked { "EyeIcon" } else { "EyeOffIcon" }),
                Tone::Ghost,
            )
            .accessibility_label("显示或隐藏文本")
            .on_click(cx.listener(|ui, _, window, cx| {
                let s = &mut ui.model_mut().inputs;
                s.masked = !s.masked;
                s.secret
                    .update(cx, |state, cx| state.set_masked(s.masked, window, cx));
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn multi_hint(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let text = "将鼠标停在控件上可查看补充说明。过长的说明会自动换行，保持在窗口范围内。";
    ui.btn("tooltip-copy", "复制说明", Some("CopyIcon"), Tone::Plain)
        .tooltip(move |win, cx| widgets::wrapping_tooltip(text.into(), px(216.), win, cx))
        .on_click(cx.listener(move |ui, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            ui.notify_toast(ToastKind::Success, "说明已复制");
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn action_toast(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("notify", "演示撤销", Some("BellIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, _, cx| {
            ui.toast_titled(
                ToastKind::Info,
                Some("示例已归档".into()),
                "当前画廊内容不会受影响。",
                6000,
                vec![(
                    "撤销".into(),
                    Rc::new(|ui, _, cx| {
                        ui.notify_toast(ToastKind::Success, "已撤销归档");
                        cx.notify();
                    }),
                )],
            );
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn status(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().inputs.status;
    use ui::component::{Status, StatusPill};
    let (label, tone) = [
        ("等待", Status::Neutral),
        ("完成", Status::Success),
        ("警告", Status::Warning),
    ][i];
    StatusPill::new(label)
        .variant(tone)
        .button("state")
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().inputs.status = (i + 1) % 3;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn locate(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(360.))
        .child(ui.setting_card(
            "example-location",
            ui.glyph("CrosshairIcon"),
            "界面语言",
            None,
            None,
            vec![
                    ui.btn_small("locate", "定位", None, Tone::Plain)
                        .on_click(
                            cx.listener(|ui, _, _, cx| ui.locate_setting("example-location", cx)),
                        )
                        .into_any_element(),
                ],
            None,
        ))
        .into_any_element()
}

pub(super) fn star(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let state = &ui.model().inputs;
    gpui_kit::base::Button::new("spark")
        .accessibility_label("切换星标")
        .selected(state.lit)
        .child(ui::star::star(
            "spark-motion",
            state.lit,
            state.changed,
            w,
            cx,
        ))
        .with_feedback()
        .on_click(cx.listener(|ui, _, _, cx| {
            let s = &mut ui.model_mut().inputs;
            s.lit = !s.lit;
            s.changed = Some(Instant::now());
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn animated_icon(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let shown = ui.model().inputs.eye;
    ui.btn(
        "eye",
        if shown { "隐藏" } else { "显示" },
        Some(if shown { "EyeIcon" } else { "EyeOffIcon" }),
        Tone::Plain,
    )
    .on_click(cx.listener(move |ui, _, _, cx| {
        ui.model_mut().inputs.eye = !shown;
        cx.notify();
    }))
    .into_any_element()
}

pub(super) fn reorder(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w(px(204.))
        .child(ui.model().inputs.order.clone())
        .into_any_element()
}

pub(super) fn wrap_order(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w(px(204.))
        .child(ui.model().inputs.wrap.clone())
        .into_any_element()
}

pub(super) fn elastic(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let state = &ui.model().inputs;
    let row = ui::design::layout::extent(26.);
    let items = div()
        .id("elastic")
        .w(px(200.))
        .h(row * 4.)
        .track_scroll(&state.bounce)
        .overflow_y_scroll()
        .children((1..21).map(|i| {
            div()
                .h(row)
                .flex()
                .items_center()
                .child(format!("选项 {i}"))
        }))
        .child(
            scrollbar::scrollbar("bar", &state.bounce, ui.palette().dark)
                .stretch(state.stretch.clone()),
        );
    bounce::bouncing("bounce", &state.bounce, items, &state.stretch).into_any_element()
}

pub(super) fn scroll_thumb(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let handle = &ui.model().inputs.scroll;
    let row = ui::design::control_height(ui::component::ControlSize::Small);
    div()
        .id("scroll-list")
        .w(px(198.))
        .h(row * 4.)
        .track_scroll(handle)
        .overflow_y_scroll()
        .children((1..31).map(|i| {
            div()
                .h(row)
                .flex()
                .items_center()
                .child(format!("第 {i} 行"))
        }))
        .child(scrollbar::scrollbar("scrollbar", handle, ui.palette().dark))
        .into_any_element()
}

pub(super) fn divider(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let owner = cx.weak_entity();
    let p = ui.palette();
    div()
        .w_full()
        .max_w(px(360.))
        .flex()
        .h(px(80.))
        .child(
            div()
                .flex_1()
                .rounded(elegant_ui::design::radius::selection())
                .bg(p.accent.opacity(0.1))
                .p_2()
                .child("正文"),
        )
        .child(gesture::split("divider", p, w, cx, move |event, _, cx| {
            let _ = owner.update(cx, |ui, cx| {
                ui.model_mut().inputs.divider.drag(event);
                cx.notify();
            });
        }))
        .child(
            div()
                .w(ui.model().inputs.divider.width())
                .rounded(elegant_ui::design::radius::selection())
                .bg(p.layer_strong)
                .p_2()
                .child("详情"),
        )
        .into_any_element()
}
