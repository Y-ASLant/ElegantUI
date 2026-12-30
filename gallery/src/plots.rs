use super::View;
use super::locale::tr;
use super::models::{
    history,
    rate_scale::{self, RateScale},
};
use elegant_ui::ButtonExt as _;
use elegant_ui::{
    self as ui, Tone,
    charts::{Brush, Prepared, Series, TimePlot},
};
use gpui_kit::*;
#[derive(Default)]
pub(super) struct State {
    pub(super) brush: Option<Brush>,
    high: bool,
    dashed: bool,
    bits: bool,
    span: usize,
    zoom: bool,
    prepared: Option<Series>,
    worker: Option<Task<()>>,
    revision: usize,
}
fn wave(color: Hsla, phase: f64) -> Series {
    Series::new(
        color,
        (0..81)
            .map(|i| {
                let x = i as f64;
                (
                    x,
                    Some(32. + (x * 0.21 + phase).sin() * 18. + (x * 0.63).cos() * 10.),
                )
            })
            .collect::<Vec<_>>(),
    )
}
fn frame(element: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .max_w(px(500.))
        .h(px(90.))
        .child(element)
        .into_any_element()
}

pub(super) fn legend(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let hidden = ui.model().plots.dashed;
    let plot = TimePlot::new("series", 0.0..80., 80.).line(wave(p.memory, 0.));
    let plot = if hidden {
        plot
    } else {
        plot.line(wave(p.cpu, 1.4).dashed())
    };
    div()
        .w_full()
        .max_w(px(500.))
        .flex()
        .flex_col()
        .items_center()
        .child(div().w_full().h(px(68.)).child(plot))
        .child(
            gpui_kit::base::Button::new("legend-toggle")
                .child(ui.legend(vec![
                    (tr("原始").into(), p.memory, false),
                    (
                        tr("对照").into(),
                        if hidden { p.faint } else { p.cpu },
                        true,
                    ),
                ]))
                .with_feedback()
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().plots.dashed = !hidden;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn readout(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    frame(
        TimePlot::new("readings", 0.0..80., 65.)
            .line(wave(p.cpu, 0.).named(tr("读取")))
            .line(wave(p.memory, 1.).named(tr("写入")))
            .readout(true),
    )
}

pub(super) fn hatching(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let data = (0..50)
        .map(|i| {
            (
                i as f64,
                (!(16..26).contains(&i)).then_some(20. + (i as f64 * 0.4).sin() * 12.),
            )
        })
        .collect::<Vec<_>>();
    frame(
        TimePlot::new("gaps", 0.0..49., 40.)
            .line(Series::new(ui.palette().cpu, data).named(tr("读数")))
            .gap(15.0..26.0, tr("暂停记录"))
            .readout(true),
    )
}

pub(super) fn steps(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let data = [2., 4., 3., 7., 5., 8., 3., 3., 6.]
        .into_iter()
        .enumerate()
        .map(|(i, v)| (i as f64, Some(v)))
        .collect::<Vec<_>>();
    frame(
        TimePlot::new("steps", 0.0..8., 10.)
            .line(
                Series::new(ui.palette().network, data)
                    .stepped()
                    .named(tr("数量")),
            )
            .readout(true),
    )
}

pub(super) fn rescale(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let high = ui.model().plots.high;
    div()
        .w_full()
        .max_w(px(464.))
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .child(
            div().h(px(66.)).w_full().child(
                TimePlot::new("axis", 0.0..80., if high { 160. } else { 60. })
                    .animate_scale(true)
                    .line(wave(ui.palette().memory, 0.)),
            ),
        )
        .child(
            ui.btn_small(
                "range",
                if high {
                    tr("量程 160")
                } else {
                    tr("量程 60")
                },
                None,
                Tone::Plain,
            )
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().plots.high = !high;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn timeline(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let brush = ui
        .model()
        .plots
        .brush
        .unwrap_or_else(|| Brush::new(0.25, 0.75, 0.1));
    let range = brush.range();
    let line = wave(ui.palette().cpu, 0.);
    let owner = cx.weak_entity();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .max_w(px(560.))
        .child(
            div().w_full().h(px(60.)).child(
                TimePlot::new(
                    "brush-detail",
                    f64::from(range.start) * 80.0..f64::from(range.end) * 80.,
                    65.,
                )
                .line(line.clone()),
            ),
        )
        .child(
            div()
                .relative()
                .h(px(32.))
                .w_full()
                .child(
                    TimePlot::new("all", 0.0..80., 65.)
                        .grid(false)
                        .cursor(false)
                        .line(line),
                )
                .child(brush.overlay("brush", w, cx, move |e, _, cx| {
                    let _ = owner.update(cx, |ui, cx| {
                        ui.model_mut().plots.brush.get_or_insert(brush).drag(e);
                        cx.notify();
                    });
                })),
        )
        .into_any_element()
}

pub(super) fn zoom(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let zoom = ui.model().plots.zoom;
    let t = elegant_ui::motion::transition(
        "time-zoom",
        if zoom { 1f32 } else { 0. },
        elegant_ui::design::timing::NAVIGATION,
        w,
        cx,
    );
    let (a, b) = history::zoom_between((0., 80.), (30., 50.), f64::from(t));
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .w_full()
        .max_w(px(500.))
        .child(
            div()
                .h(px(66.))
                .w_full()
                .child(TimePlot::new("history-zoom", a..b, 65.).line(wave(ui.palette().gpu, 0.))),
        )
        .child(
            ui.btn_small(
                "change",
                if zoom {
                    tr("查看全部")
                } else {
                    tr("放大中心")
                },
                None,
                Tone::Plain,
            )
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().plots.zoom = !zoom;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn rate(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let bits = ui.model().plots.bits;
    let max = rate_scale::ceiling(15_000_000., RateScale::Network(bits));
    let label = rate_scale::label(max, bits);
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(label)
        .child(
            ui.btn_small(
                "units",
                if bits {
                    tr("按字节")
                } else {
                    tr("按比特")
                },
                None,
                Tone::Plain,
            )
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().plots.bits = !bits;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn vitals(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().plots.span;
    let plot = TimePlot::new("spark", 0.0..80., 100.).line(wave(ui.palette().network, i as f64));
    gpui_kit::base::Button::new("next")
        .w_full()
        .max_w(px(390.))
        .child(ui::charts::vital(
            ui.palette(),
            tr("完成率"),
            format!("{}", 52 + 5 * i),
            "%",
            tr("点击切换批次"),
            plot,
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().plots.span = (i + 1) % 6;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn worker(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().plots;
    let mut view = div()
        .flex()
        .flex_col()
        .gap_1()
        .items_center()
        .w_full()
        .max_w(px(560.));
    if let Some(series) = &s.prepared {
        view = view.child(
            div()
                .h(px(68.))
                .w_full()
                .child(TimePlot::new("worker", 0.0..4095., 100.).line(series.clone())),
        );
    }
    view.child(
        ui.btn_small(
            "generate",
            if s.worker.is_some() {
                tr("计算中")
            } else {
                tr("生成曲线")
            },
            Some("RefreshIcon"),
            Tone::Plain,
        )
        .disabled(s.worker.is_some())
        .on_click(cx.listener(|ui, _, _, cx| {
            let state = &mut ui.model_mut().plots;
            state.revision += 1;
            let phase = state.revision as f64;
            let data = (0..4096)
                .map(|i| {
                    (
                        i as f64,
                        Some(
                            50. + 30. * (i as f64 / 205. + phase).sin()
                                + 10. * (i as f64 / 65.).sin(),
                        ),
                    )
                })
                .collect();
            let task = Prepared::background(data, cx);
            state.worker = Some(cx.spawn(async move |view, cx| {
                let ready = task.await;
                let _ = view.update(cx, |ui, cx| {
                    ui.model_mut().plots.prepared =
                        Some(Series::prepared(ui.palette().memory, ready));
                    ui.model_mut().plots.worker = None;
                    cx.notify();
                });
            }));
            cx.notify();
        })),
    )
    .into_any_element()
}
