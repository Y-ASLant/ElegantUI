use super::*;

pub(in super::super) fn notification(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Notification>();
    Button::new("notify")
        .label(sample_text!("推送通知", "Send notification"))
        .on_click(move |_, w, cx| {
            w.push_notification(
                configure(
                    Notification::success(sample_text!("同步完成", "Sync complete"))
                        .title(sample_text!("工作区", "Workspace")),
                ),
                cx,
            );
        })
}
pub(in super::super) fn live_region(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let count = w.use_keyed_state("notices", cx, |_, _| 0usize);
    let label = local_fmt!("共 {} 条提醒", "Reminders · {}", count.read(cx));
    div()
        .flex()
        .gap_2()
        .child(
            Button::new("add")
                .label(sample_text!("新增", "Add"))
                .on_click(move |_, w, cx| {
                    count.update(cx, |n, _| *n += 1);
                    w.refresh();
                }),
        )
        .child(LiveRegion::new("updates", label).configured(props))
}
pub(in super::super) fn rich_tooltip(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    kit::base::Button::new("hint")
        .child(sample_text!("查看详情", "View details"))
        .tooltip(|w, cx| {
            Tooltip::element(|_, _| {
                div().child(sample_text!(
                    "只读预览，修改不会保存。",
                    "Read-only preview. Changes will not be saved."
                ))
            })
            .build(w, cx)
        })
}
pub(in super::super) fn hover_card(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    HoverCard::new("member")
        .open_delay(std::time::Duration::from_millis(250))
        .configured(props)
        .trigger(Button::new("profile").label(sample_text!("林晓", "Xiao Lin")))
        .content(|_, _, _| {
            div()
                .p_3()
                .child(sample_text!("产品设计师", "Product designer"))
        })
}
pub(in super::super) fn side_sheet(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Sheet>();
    Button::new("sheet")
        .label(sample_text!("打开抽屉", "Open sheet"))
        .on_click(move |_, w, cx| {
            let configure = configure.clone();
            w.open_sheet_at(Placement::Right, cx, move |sheet: Sheet, _, _| {
                configure(sheet.title(sample_text!("详情", "Details")).size(px(300.)))
                    .child(sample_text!("草稿", "Draft"))
                    .footer(
                        Button::new("done")
                            .label(sample_text!("完成", "Done"))
                            .on_click(|_, w, cx| w.close_sheet(cx)),
                    )
            });
        })
}
pub(in super::super) fn menu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("view")
        .label(sample_text!("选择视图", "Choose a view"))
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("grid", sample_text!("网格", "Grid")),
                MenuItem::new("list", sample_text!("列表", "List")),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
pub(in super::super) fn dropdown_button(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let format = w.use_keyed_state("format", cx, |_, _| SharedString::from("PNG"));
    let selected = format.read(cx).clone();
    DropdownButton::new("export")
        .label(local_fmt!("导出为 {selected}", "Export as {selected}"))
        .items(["PNG", "SVG"].map(|kind| MenuItem::new(kind, kind)))
        .configured(props)
        .on_click(move |_, w, cx| {
            Toast::new(selected.to_string()).show(w, cx);
        })
        .on_change(move |v, w, cx| {
            format.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
