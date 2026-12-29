use super::*;

pub(in super::super) fn star(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("star", cx, |_, _| (false, None));
    let (lit, changed) = *state.read(cx);
    kit::base::Button::new("toggle-star")
        .accessibility_label("切换星标")
        .selected(lit)
        .child(elegant_ui::star::star("spark", lit, changed, w, cx))
        .with_feedback()
        .on_click(move |_, w, cx| {
            state.update(cx, |s, _| *s = (!s.0, Some(std::time::Instant::now())));
            w.refresh();
        })
}

pub(in super::super) fn animated_icon(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("visible", cx, |_, _| false);
    let visible = *state.read(cx);
    Button::new("eye")
        .label(if visible { "隐藏" } else { "显示" })
        .icon(if visible { "EyeIcon" } else { "EyeOffIcon" })
        .on_click(move |_, w, cx| {
            state.update(cx, |s, _| *s = !*s);
            w.refresh();
        })
}

pub(in super::super) fn scroll_thumb(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let scroll = w.use_keyed_state("list-scroll", cx, |_, _| kit::ScrollHandle::new());
    let handle = scroll.read(cx);
    let h = design::control_height(ControlSize::Small);
    div()
        .id("items")
        .w(px(198.))
        .h(h * 4.)
        .track_scroll(handle)
        .overflow_y_scroll()
        .children((1..=30).map(|i| div().h(h).flex().items_center().child(format!("第 {i} 行"))))
        .child(elegant_ui::scrollbar::scrollbar(
            "thumb",
            handle,
            Palette::current(cx).dark,
        ))
}

pub(in super::super) fn elastic(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    use elegant_ui::{bounce, scrollbar};
    let state = w.use_keyed_state("scrolling", cx, |_, _| {
        (kit::ScrollHandle::new(), bounce::Stretch::inside())
    });
    let (handle, stretch) = state.read(cx);
    let h = design::layout::extent(26.);
    let items = div()
        .id("elastic")
        .w(px(200.))
        .h(h * 4.)
        .track_scroll(handle)
        .overflow_y_scroll()
        .children((1..=20).map(|i| div().h(h).flex().items_center().child(format!("选项 {i}"))))
        .child(
            scrollbar::scrollbar("bar", handle, Palette::current(cx).dark).stretch(stretch.clone()),
        );
    bounce::bouncing("bounce", handle, items, stretch)
}

pub(in super::super) fn details(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("details", cx, |_, _| false);
    let p = Palette::current(cx);
    let subtitle = if *state.read(cx) {
        "12 页 · 2.7 MB"
    } else {
        "点击查看属性"
    };
    kit::base::Button::new("detail")
        .accessibility_label("文档详情")
        .child(layout::detail(
            p,
            "DocumentIcon",
            p.memory,
            "文档",
            "使用指南",
            subtitle,
        ))
        .with_feedback()
        .on_click(move |_, w, cx| {
            state.update(cx, |s, _| *s = !*s);
            w.refresh();
        })
}

pub(in super::super) fn page_switch(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("page", cx, |_, _| 0usize);
    let i = *state.read(cx);
    let p = Palette::current(cx);
    let body = layout::detail(
        p,
        "DocumentIcon",
        p.accent,
        ["第一项", "第二项"][i],
        "文档预览",
        "点击切换",
    );
    kit::base::Button::new("next-page")
        .accessibility_label("切换页面")
        .w(design::layout::extent(150.))
        .h(design::layout::extent(86.))
        .overflow_hidden()
        .child(layout::page(
            ("doc", i),
            if i == 0 { -1. } else { 1. },
            layout::Placement::Top,
            body.h_full(),
            cx,
        ))
        .with_feedback()
        .on_click(move |_, w, cx| {
            state.update(cx, |page, _| *page = 1 - *page);
            w.refresh();
        })
}

pub(in super::super) fn stagger(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    use elegant_ui::settings::{SectionCard, section};
    let state = w.use_keyed_state("fields", cx, |_, _| false);
    let expanded = *state.read(cx);
    let fields = ["标题", "日期", "作者"].map(|title| {
        SectionCard::new(div().child(title).into_any_element(), [title.to_owned()])
            .folded(title, expanded)
    });
    layout::column()
        .items_center()
        .child(
            Button::new("toggle")
                .label(if expanded {
                    "收起字段"
                } else {
                    "展开字段"
                })
                .on_click(move |_, w, cx| {
                    state.update(cx, |s, _| *s = !*s);
                    w.refresh();
                }),
        )
        .child(section("字段", "", Vec::from(fields), w, cx))
}

pub(in super::super) fn scaled(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("zoom", cx, |_, _| 0usize);
    let scale = elegant_ui::motion::transition(
        "type-scale",
        [1., 1.15, 1.3][*state.read(cx)],
        design::timing::NAVIGATION,
        w,
        cx,
    );
    kit::base::Button::new("text-zoom")
        .flex_col()
        .gap_2()
        .accessibility_label("调整文字缩放")
        .child(
            div()
                .font_family(theme::display_font())
                .text_size(theme::font(18. * scale))
                .child("ElegantUI"),
        )
        .child(
            div()
                .text_size(theme::font(13. * scale))
                .text_color(Palette::current(cx).muted)
                .child(format!("文字缩放 {:.0}%", scale * 100.)),
        )
        .with_feedback()
        .on_click(move |_, w, cx| {
            state.update(cx, |index, _| *index = (*index + 1) % 3);
            w.refresh();
        })
}

pub(in super::super) fn units(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    use elegant_ui::units::ByteUnit;
    let state = w.use_keyed_state("unit", cx, |_, _| SharedString::from("IEC"));
    let selection = state.read(cx).clone();
    let unit = match selection.as_ref() {
        "SI" => ByteUnit::Si,
        "传统" => ByteUnit::Traditional,
        _ => ByteUnit::Iec,
    };
    layout::column()
        .items_center()
        .child(unit.size_with(1_234_567_890., std::convert::identity))
        .child(
            Select::new("units")
                .label("单位制")
                .items(["IEC", "SI", "传统"])
                .selected(selection)
                .on_change(move |key, w, cx| {
                    state.update(cx, |s, _| *s = key.clone());
                    w.refresh();
                }),
        )
}

pub(in super::super) fn tiles(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    use elegant_ui::treemap::{Item, treemap};
    let items = [("设计", 45.), ("开发", 32.), ("测试", 23.)].map(|(k, v)| Item::new(k, v));
    let state = w.use_keyed_state("active", cx, |_, _| None::<String>);
    let current = state.read(cx).clone();
    div().w_full().max_w(px(420.)).h(px(92.)).child(treemap(
        &items,
        current.as_deref(),
        Palette::current(cx),
        |key| {
            let weight = items.iter().find(|i| i.key == key).unwrap().weight;
            format!("{key}\n{weight:.0}%")
        },
        move |key, w, cx| {
            state.update(cx, |s, _| {
                *s = (s.as_deref() != Some(key)).then(|| key.to_string())
            });
            w.refresh();
        },
    ))
}

pub(in super::super) fn history_map(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("active-day", cx, |_, _| None::<usize>);
    let active = *state.read(cx);
    let data = w.use_keyed_state("calendar-series", cx, |_, _| {
        (0..20)
            .map(|day| {
                (0..12)
                    .map(|slot| {
                        ((day + slot) % 9 != 0).then_some(((day * 5 + slot * 7) % 19) as f32 / 19.)
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    });
    let days = data.read(cx);
    let label = active
        .map(|i| {
            format!(
                "第 {} 天 · {} 个样本",
                i + 1,
                days[i].iter().flatten().count()
            )
        })
        .unwrap_or_else(|| "选择日期".into());
    layout::column()
        .items_center()
        .w_full()
        .max_w(px(480.))
        .child(elegant_ui::dashboard::activity_map(
            days,
            active,
            Palette::current(cx),
            move |day, w, cx| {
                state.update(cx, |s, _| *s = Some(day));
                w.refresh();
            },
        ))
        .child(label)
}

pub(in super::super) fn timeline(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("brush", cx, |_, _| Brush::new(0.25, 0.75, 0.1));
    let brush = *state.read(cx);
    let range = brush.range();
    let line = Series::new(
        Palette::current(cx).cpu,
        (0..=80)
            .map(|x| {
                let x = f64::from(x);
                (
                    x,
                    Some(32. + (0.21 * x).sin() * 18. + (0.63 * x).cos() * 10.),
                )
            })
            .collect::<Vec<_>>(),
    );
    layout::column()
        .w_full()
        .max_w(px(560.))
        .child(
            div().w_full().h(px(60.)).child(
                TimePlot::new(
                    "detail",
                    f64::from(range.start) * 80.0..f64::from(range.end) * 80.,
                    65.,
                )
                .line(line.clone()),
            ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(32.))
                .child(
                    TimePlot::new("all", 0.0..80., 65.)
                        .grid(false)
                        .cursor(false)
                        .line(line),
                )
                .child(brush.overlay("brush-range", w, cx, move |event, w, cx| {
                    state.update(cx, |selection, _| selection.drag(event));
                    w.refresh();
                })),
        )
}
