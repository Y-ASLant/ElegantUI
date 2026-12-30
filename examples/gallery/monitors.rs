use super::View;
use super::locale::tr;
use super::models::{
    heat::{Bounds as Limits, Level},
    monitor::{self, Gauge, StripStyle},
    stage,
};
use elegant_ui::ButtonExt as _;
use elegant_ui::{
    self as ui, ToastKind, Tone,
    charts::{Series, TimePlot},
    layout,
    panel::Panel,
};
use gpui_kit::*;
#[derive(Default)]
pub(super) struct State {
    style: usize,
    stage: usize,
    device: usize,
    threshold: usize,
    reading: usize,
    compact: bool,
    selection: Option<usize>,
    editor: stage::Editor,
    tray: bool,
}
fn readings(p: ui::Palette) -> Vec<Gauge> {
    [
        (tr("完成度"), 72., p.network),
        (tr("占用"), 38., p.memory),
        (tr("配额"), 86., p.io),
    ]
    .into_iter()
    .map(|(title, n, tone)| {
        let plot = TimePlot::new(title, 0.0..23., 100.).line(Series::new(
            tone,
            (0..24)
                .map(|i| (i as f64, Some(n + (i as f64 * 0.45 + n).sin() * 12.)))
                .collect::<Vec<_>>(),
        ));
        Gauge::new(title, format!("{n}%"), tone)
            .fraction(n / 100.)
            .curve(plot)
    })
    .collect()
}
pub(super) fn strip(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().monitors.style;
    gpui_kit::base::Button::new("strip-demo")
        .flex_col()
        .gap_2()
        .child(monitor::strip(
            ui.palette(),
            StripStyle::ALL[i],
            readings(ui.palette()),
        ))
        .child(StripStyle::ALL[i].label())
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().monitors.style = (i + 1) % 5;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn matrix(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let compact = ui.model().monitors.compact;
    let mut values = readings(ui.palette());
    if compact {
        values.truncate(2);
    }
    gpui_kit::base::Button::new("matrix")
        .w(px(210.))
        .child(monitor::matrix(ui.palette(), values))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().monitors.compact = !compact;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn device(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w(px(224.))
        .children(
            readings(ui.palette())
                .into_iter()
                .take(2)
                .enumerate()
                .map(|(i, g)| {
                    g.device(("device", i), ui.model().monitors.device == i, ui.palette())
                        .on_click(cx.listener(move |ui, _, _, cx| {
                            ui.model_mut().monitors.device = i;
                            cx.notify();
                        }))
                }),
        )
        .into_any_element()
}

pub(super) fn threshold(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let at = ui.model().monitors.reading;
    let n = [32., 82., 97.][at];
    let limits = Limits::rising(80., 95.);
    let level = limits.level(n);
    let text = match level {
        Level::Normal => tr("正常"),
        Level::High => tr("偏高"),
        Level::Critical => tr("严重"),
    };
    gpui_kit::base::Button::new("simulate")
        .child(monitor::tiles(
            ui.palette(),
            210.,
            vec![
                Gauge::new(text, format!("{n}%"), ui.palette().network)
                    .fraction(n / 100.)
                    .level(level),
            ],
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().monitors.reading = (at + 1) % 3;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn threshold_editor(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().monitors.threshold;
    let limits = Limits::rising([60., 80., 90.][i], 95.);
    let warning = limits.level(72.) == Level::High;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(ui.state_pill("72%".into(), if warning { "warn" } else { "ok" }))
        .child(ui.select(
            "high",
            tr("阈值"),
            vec!["60%".into(), "80%".into(), "90%".into()],
            Some(i),
            false,
            |ui, i, _, _| ui.model_mut().monitors.threshold = i,
            cx,
        ))
        .into_any_element()
}

pub(super) fn composition(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let owner = cx.weak_entity();
    let parts = [
        (tr("使用中").into(), p.memory, 18.),
        (tr("缓存").into(), p.cpu, 8.),
        (tr("可用").into(), p.network, 6.),
    ];
    let label = ui
        .model()
        .monitors
        .selection
        .map_or(tr("选择区段").to_owned(), |i| {
            format!("{}  {} GB", parts[i].0, parts[i].2)
        });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .max_w(px(456.))
        .child(label)
        .child(monitor::composition(
            &parts,
            ui.model().monitors.selection,
            move |i, _, cx| {
                let _ = owner.update(cx, |ui, cx| {
                    ui.model_mut().monitors.selection = Some(i);
                    cx.notify();
                });
            },
        ))
        .into_any_element()
}

pub(super) fn stage(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().monitors.stage;
    gpui_kit::base::Button::new("backdrop")
        .w_full()
        .max_w(px(412.))
        .h(px(92.))
        .relative()
        .overflow_hidden()
        .rounded(elegant_ui::design::radius::surface())
        .child(stage::wallpaper(stage::Backdrop::ALL[i], px(8.), px(8.)))
        .child(
            div()
                .relative()
                .px_3()
                .py_1()
                .rounded(elegant_ui::design::radius::group())
                .bg(ui.palette().background.opacity(0.85))
                .child([tr("夜间"), tr("日间"), tr("白色")][i]),
        )
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().monitors.stage = (i + 1) % 3;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn editor_panel(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("editor", tr("编辑布局"), Some("AdvancedIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("监控布局"), |ui, win, cx| {
                    ui.model().monitors.editor.view(
                        ui,
                        readings(ui.palette()),
                        |state| &mut state.monitors.editor,
                        win,
                        cx,
                    )
                })
                .width(px(570.)),
                win,
                cx,
            )
        }))
        .into_any_element()
}

pub(super) fn tray(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("tray", tr("打开托盘面板"), Some("TrayIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("快速查看"), |ui, win, cx| {
                    let p = ui.palette();
                    let show = ui.model().monitors.tray;
                    let mut data = readings(p);
                    if !show {
                        data.truncate(2);
                    }
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(layout::panel(p).child(monitor::matrix(p, data)))
                        .child(layout::setting(
                            p,
                            "EyeIcon",
                            tr("显示配额"),
                            tr("只更改本次示例"),
                            ui.switch(
                                "quota",
                                tr("显示配额"),
                                show,
                                false,
                                |ui, v, _, _| ui.model_mut().monitors.tray = v,
                                win,
                                cx,
                            ),
                        ))
                })
                .close_on_outside(true)
                .width(px(340.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

const PREVIEW_TITLE: &str = "监控预览";
const PREVIEW_TITLE_HEIGHT: u8 = 32;

fn preview_size() -> Size<Pixels> {
    // On other platforms the native title bar is outside the content area.
    let mut height = px(104.);
    if cfg!(windows) {
        height += px(f32::from(PREVIEW_TITLE_HEIGHT));
    }
    size(px(292.), height)
}

fn preview_window(
    w: &mut Window,
    cx: &mut Context<ui::Surface<FocusHandle>>,
) -> ui::Surface<FocusHandle> {
    let focus = cx.focus_handle();
    focus.focus(w, cx);
    ui::Surface::new(focus, cx, |view, _window, _| {
        let p = view.palette();
        // Keep the Windows preview on the same transparent card layout as Gallery.
        #[cfg(windows)]
        let chrome = ui::component::WindowChrome {
            title_bar_height: Some(PREVIEW_TITLE_HEIGHT),
            ..Default::default()
        };
        #[cfg(windows)]
        let (panel, inset) = {
            use ui::design::space;
            // Reserve only the stroke actually drawn by the window preset.
            let border = _window.pixel_snap(chrome.content_border_width());
            (div(), space::CONTROL - chrome.margin() - border)
        };
        #[cfg(not(windows))]
        let (panel, inset) = (layout::panel(p), ui::design::space::CONTROL);
        let content = div().flex_1().min_h_0().p(inset).child(
            panel
                .debug_selector(|| "monitor-readings".into())
                .size_full()
                .flex()
                .flex_col()
                .justify_center()
                .child(monitor::matrix(p, readings(p))),
        );
        #[cfg(windows)]
        let content = ui::component::WindowFrame::new("monitor-frame")
            .chrome(chrome)
            .show_maximize(false)
            .title_bar(
                div()
                    .pl_3()
                    .font_weight(ui::theme::LABEL_WEIGHT)
                    .text_size(ui::design::typography::label())
                    .debug_selector(|| "monitor-title".into())
                    .child(tr(PREVIEW_TITLE)),
            )
            .content(content);
        div()
            .id("floating-monitor")
            .size_full()
            .flex()
            .flex_col()
            .track_focus(view.model())
            .on_key_down(|event, w, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    w.remove_window();
                }
            })
            .child(content)
    })
}

pub(super) fn floating(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("float", tr("打开监控窗"), Some("ExternalIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, parent, cx| {
            let material = ui::theme::has_material(parent, cx);
            let opts = WindowOptions {
                window_background: if material {
                    ui::theme::preferred_background()
                } else {
                    gpui_kit::WindowBackgroundAppearance::Opaque
                },
                kind: WindowKind::Floating,
                window_bounds: Some(WindowBounds::centered(None, preview_size(), cx)),
                is_resizable: false,
                ..if cfg!(windows) {
                    gpui_kit::component::TitleBar::window_options()
                } else {
                    WindowOptions::default()
                }
            };
            gpui_kit::open_window(opts, cx, move |w, cx| {
                ui::theme::mica(material, w, cx);
                w.set_window_title(tr(PREVIEW_TITLE));
                cx.new(|cx| preview_window(w, cx))
            })
            .detach_and_log_err(cx);
            ui.notify_toast(ToastKind::Info, tr("正在打开监控预览"));
            cx.notify();
        }))
        .into_any_element()
}

#[cfg(all(windows, test, feature = "ui-tests"))]
mod tests {
    use super::{preview_size, preview_window, ui};
    use gpui_kit::{AppContext, TestAppContext, component, px};

    #[test]
    fn fixed_preview_has_a_compact_caption_and_inset_readings() {
        let mut app = TestAppContext::single();
        app.update(ui::init);
        let (_, cx) = app.add_window_view(|w, cx| {
            let preview = cx.new(|cx| preview_window(w, cx));
            gpui_kit::base::Root::new(preview, w, cx)
        });
        let size = preview_size();
        cx.simulate_resize(size);
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            for mode in [component::ThemeMode::Light, component::ThemeMode::Dark] {
                cx.update(|w, cx| {
                    ui::apply(mode, w, cx);
                    w.refresh();
                    w.draw(cx).clear(cx);
                });
                let title = cx.debug_bounds("monitor-title").unwrap();
                let readings = cx.debug_bounds("monitor-readings").unwrap();
                let minimize = cx.debug_bounds("caption-minimize").unwrap();
                let close = cx.debug_bounds("caption-close").unwrap();
                assert!(cx.debug_bounds("caption-maximize").is_none());
                assert!(cx.debug_bounds("caption-restore").is_none());
                assert_eq!(close.size.height, px(32.));
                for button in [minimize, close] {
                    // At 125%, two 46 px targets must share 115 device pixels.
                    let width = (f32::from(button.size.width) * scale).round();
                    assert!((width - 46. * scale).abs() <= 0.5);
                }
                assert_eq!(minimize.right(), close.left());
                assert_eq!(close.right(), size.width);
                assert!((title.center().y - close.center().y).abs() <= px(1.));
                assert!(title.right() < minimize.left());
                assert!(readings.top() > close.bottom());
                assert_eq!(readings.left(), px(12.));
                assert_eq!(size.width - readings.right(), readings.left());
                assert_eq!(size.height - readings.bottom(), px(12.));
            }
        }
    }
}
