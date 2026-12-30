use super::*;

pub(in super::super) fn dense(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let values = (0..10_000)
        .map(|i| (i as f64, Some((i as f64 * 0.012).sin() + 1.)))
        .collect::<Vec<_>>();
    div().w_full().h(px(112.)).child(
        TimePlot::new("samples", 0.0..9999., 2.)
            .line(Series::new(Palette::current(cx).accent, values))
            .configured(props),
    )
}
pub(in super::super) fn legend(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("trend", cx, |_, _| true);
    let visible = *state.read(cx);
    let p = Palette::current(cx);
    let plot = TimePlot::new("trend", 0.0..2., 10.)
        .line(Series::new(
            p.accent,
            vec![(0., Some(4.)), (1., Some(9.)), (2., Some(6.))],
        ))
        .when(visible, |plot| {
            plot.line(
                Series::new(
                    p.success,
                    vec![(0., Some(7.)), (1., Some(3.)), (2., Some(8.))],
                )
                .dashed(),
            )
        })
        .configured(props);
    div()
        .w_full()
        .flex()
        .flex_col()
        .child(div().h(px(88.)).child(plot))
        .child(
            Checkbox::new("legend")
                .checked(visible)
                .label(sample_text!("显示对照", "Show comparison"))
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
}
pub(in super::super) fn rescale(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("scale", cx, |_, _| false);
    let top = if *state.read(cx) { 20. } else { 10. };
    let plot = TimePlot::new("line", 0.0..2., top)
        .line(Series::new(
            Palette::current(cx).accent,
            vec![(0., Some(4.)), (1., Some(9.)), (2., Some(6.))],
        ))
        .animate_scale(true)
        .configured(props);
    div()
        .w_full()
        .flex()
        .flex_col()
        .child(div().h(px(88.)).child(plot))
        .child(
            Button::new("rescale")
                .label(sample_text!("切换上限", "Change limit"))
                .on_click(move |_, w, cx| {
                    state.update(cx, |s, _| *s = !*s);
                    w.refresh();
                }),
        )
}
pub(in super::super) fn vitals(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let p = Palette::current(cx);
    let line = Series::new(
        p.accent,
        vec![(0., Some(60.)), (1., Some(82.)), (2., Some(72.))],
    );
    elegant_ui::charts::vital(
        p,
        sample_text!("完成率", "Completion"),
        "72",
        "%",
        sample_text!("本批次", "This batch"),
        TimePlot::new("vital", 0.0..2., 100.)
            .line(line)
            .configured(props),
    )
}

pub(in super::super) fn steps(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let line = Series::new(
        Palette::current(cx).accent,
        vec![(0., Some(3.)), (1., Some(9.)), (2., Some(5.))],
    )
    .stepped();
    div().w_full().h(px(116.)).child(
        TimePlot::new("steps", 0.0..2., 10.)
            .line(line)
            .configured(props),
    )
}

pub(in super::super) fn readout(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let line = Series::new(
        Palette::current(cx).accent,
        vec![(0., Some(3.)), (1., Some(9.)), (2., Some(5.))],
    );
    div().w_full().h(px(116.)).child(
        TimePlot::new("readout", 0.0..2., 10.)
            .line(line)
            .readout(true)
            .cursor(true)
            .configured(props),
    )
}

pub(in super::super) fn hatching(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let line = Series::new(
        Palette::current(cx).accent,
        vec![(0., Some(3.)), (1., Some(9.)), (2., Some(5.))],
    );
    div().w_full().h(px(116.)).child(
        TimePlot::new("hatching", 0.0..2., 10.)
            .line(line)
            .gap(0.4..0.9, sample_text!("暂无记录", "No records yet"))
            .configured(props),
    )
}
