//! Small, independent examples for everyday controls.
use super::View;
use elegant_ui::{self as ui, prelude::*};
use gpui_kit::{AnyElement, FontWeight};
use std::time::Duration;

#[derive(Default)]
pub(super) struct State {
    pub(super) root: bool,
    pub(super) link_visits: u32,
    dashed: bool,
    sync: bool,
    vertical: bool,
    pub(super) copied: bool,
    pub(super) followed: bool,
    online: bool,
    pub(super) notices: usize,
    pub(super) stars: usize,
    loading: bool,
    shimmer: bool,
}

pub(super) fn breadcrumb(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let root = ui.model().general.root;
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            Breadcrumb::new("path")
                .item(BreadcrumbItem::new("home", "工作区"))
                .when(!root, |b| b.item(BreadcrumbItem::new("drafts", "草稿")))
                .on_change(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().general.root = true;
                    cx.notify();
                })),
        )
        .when(root, |d| {
            d.child(
                Button::new("restore-path")
                    .small()
                    .label("进入草稿")
                    .on_click(cx.listener(|ui, _, _, cx| {
                        ui.model_mut().general.root = false;
                        cx.notify();
                    })),
            )
        })
        .into_any_element()
}

pub(super) fn link(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let count = ui.model().general.link_visits;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            Link::new("open-local")
                .label("查看说明")
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().general.link_visits += 1;
                    ui.notify_toast(ToastKind::Info, "这是一个应用内链接");
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_color(ui.palette().muted)
                .child(format!("已访问 {count} 次")),
        )
        .into_any_element()
}

pub(super) fn separator(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let dashed = ui.model().general.dashed;
    let p = ui.palette();
    let rule = || {
        div().flex_1().child(
            Separator::horizontal()
                .w_full()
                .color(p.stroke_strong)
                .when(dashed, |s| s.dashed()),
        )
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .w_full()
        .max_w(px(205.))
        .child(
            div()
                .flex()
                .items_center()
                .w_full()
                .gap_2()
                .child(rule())
                .child(
                    div()
                        .text_size(ui::design::typography::caption())
                        .text_color(p.muted)
                        .child("今天"),
                )
                .child(rule()),
        )
        .child(
            Button::new("dash")
                .label(if dashed {
                    "使用实线"
                } else {
                    "使用虚线"
                })
                .small()
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().general.dashed = !dashed;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn group_box(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let sync = ui.model().general.sync;
    GroupBox::new()
        .id("group-sync")
        .outline()
        .title("同步方式")
        .w_full()
        .max_w(px(270.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child("自动同步")
                .child(
                    Switch::new("auto-sync")
                        .label("自动同步")
                        .small()
                        .checked(sync)
                        .on_change(cx.listener(|ui, value: &bool, _, cx| {
                            ui.model_mut().general.sync = *value;
                            cx.notify();
                        })),
                ),
        )
        .into_any_element()
}

pub(super) fn description_list(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let vertical = ui.model().general.vertical;
    div()
        .flex()
        .w_full()
        .max_w(px(320.))
        .flex_col()
        .items_end()
        .gap_2()
        .child(
            div().w_full().child(
                DescriptionList::new()
                    .small()
                    .layout(if vertical {
                        kit::Axis::Vertical
                    } else {
                        kit::Axis::Horizontal
                    })
                    .label_width(px(48.))
                    .bordered(true)
                    .item("名称", "简报", 1)
                    .item("版本", "v2", 1),
            ),
        )
        .child(
            Button::new("orientation")
                .small()
                .label(if vertical { "横排" } else { "竖排" })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().general.vertical = !vertical;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn clipboard(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Clipboard::new("copy-name")
        .value("elegant-ui")
        .label("复制 elegant-ui")
        .on_copied(cx.listener(|ui, value: &SharedString, _, cx| {
            ui.model_mut().general.copied = true;
            ui.notify_toast(ToastKind::Success, format!("已复制 {value}"));
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn hover_card(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let followed = ui.model().general.followed;
    let change = std::rc::Rc::new(cx.listener(move |ui, _: &ClickEvent, _, cx| {
        ui.model_mut().general.followed = !followed;
        cx.notify();
    }));
    HoverCard::new("member")
        .open_delay(Duration::from_millis(250))
        .close_delay(Duration::from_millis(180))
        .trigger(
            Button::new("profile")
                .variant(Tone::Ghost)
                .icon("UserIcon")
                .label("林晓"),
        )
        .content(move |_, _, _| {
            div()
                .w(px(182.))
                .flex()
                .flex_col()
                .gap_2()
                .child(div().font_weight(FontWeight::SEMIBOLD).child("林晓"))
                .child("设计团队")
                .child(
                    Button::new("follow")
                        .small()
                        .label(if followed { "取消关注" } else { "关注" })
                        .on_click({
                            let change = change.clone();
                            move |e, w, cx| change(e, w, cx)
                        }),
                )
        })
        .into_any_element()
}

pub(super) fn status_bar(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let online = ui.model().general.online;
    StatusBar::new()
        .when(ui::theme::has_material(w, cx), |bar| {
            bar.bg(ui.palette().layer)
        })
        .w_full()
        .max_w(px(390.))
        .left(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(ui::icon("DocumentIcon", ui.palette().muted))
                .child("草稿"),
        )
        .right(
            Button::new("online")
                .small()
                .variant(Tone::Ghost)
                .label(if online { "已连接" } else { "离线" })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().general.online = !online;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn live_region(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let count = ui.model().general.notices;
    let text = format!("共 {count} 条提醒");
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Button::new("announce")
                .small()
                .label("新增提醒")
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().general.notices += 1;
                    cx.notify();
                })),
        )
        .child(LiveRegion::new("updates", text))
        .into_any_element()
}

pub(super) fn rating(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let stars = ui.model().general.stars;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            Rating::new("rating")
                .value(stars)
                .max(5)
                .on_change(cx.listener(|ui, n: &usize, _, cx| {
                    ui.model_mut().general.stars = *n;
                    cx.notify();
                })),
        )
        .child(format!("{stars} / 5"))
        .into_any_element()
}

pub(super) fn marker(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let busy = ui.model().general.loading;
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(244.))
        .items_center()
        .gap_2()
        .child(
            Marker::new()
                .id("read-marker")
                .with_variant(MarkerVariant::Separator)
                .loading(busy)
                .content(MarkerContent::new().text(if busy {
                    "读取中"
                } else {
                    "已读到这里"
                })),
        )
        .child(
            Button::new("marker-toggle")
                .small()
                .label(if busy { "完成" } else { "开始读取" })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().general.loading = !busy;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn shimmer_text(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let busy = ui.model().general.shimmer;
    div()
        .flex()
        .items_center()
        .gap_3()
        .when_else(
            busy,
            |d| {
                d.child(
                    ShimmerText::new("正在整理文档")
                        .id("shimmer")
                        .duration(Duration::from_millis(1450)),
                )
            },
            |d| d.child("文档就绪"),
        )
        .child(
            Button::new("shimmer-toggle")
                .small()
                .label(if busy { "完成" } else { "开始" })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().general.shimmer = !busy;
                    cx.notify();
                })),
        )
        .into_any_element()
}
