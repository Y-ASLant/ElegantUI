use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use super::models::{featured, history, kernel_fade, value_format as fmt};
use elegant_ui::ButtonExt as _;
use elegant_ui::{
    self as ui, ToastKind, Tone,
    charts::{Series, TimePlot},
    dashboard::{self, PlotCard, PlotGrid},
    dialogs, layout,
    panel::Panel,
    theme, transition,
    units::ByteUnit,
};
use gpui_kit::{component::input::InputState, *};
use std::time::{Duration, Instant};

pub(super) struct State {
    point: Option<usize>,
    cores: usize,
    captions: bool,
    overlay: bool,
    span: usize,
    recorded: bool,
    clock: ui::motion::Clock,
    samples: std::rc::Rc<[(f64, Option<f64>)]>,
    play_until: Option<Instant>,
    bucket: transition::Reveal,
    visible: bool,
    scale: usize,
    format: usize,
    unit: usize,
    recent: fmt::Recent,
    seq: u64,
    featured: featured::Featured,
    keyword: Entity<InputState>,
    sticky: bool,
    status: usize,
    mask: bool,
    changes_open: bool,
    retried: bool,
    group: usize,
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            point: None,
            cores: 4,
            captions: true,
            overlay: true,
            span: 0,
            recorded: false,
            clock: ui::motion::Clock::new(ui::motion::Mode::Fluid),
            samples: (0..81)
                .map(|i| (i as f64, Some(38. + 24. * (i as f64 * 0.51).sin())))
                .collect(),
            play_until: None,
            bucket: transition::Reveal::new(0., 10., None),
            visible: true,
            scale: 0,
            format: 0,
            unit: 0,
            recent: Default::default(),
            seq: 0,
            featured: featured::Featured::new(vec![tr("文档").into(), tr("设计").into()]),
            keyword: cx.new(|cx| InputState::new(w, cx)),
            sticky: false,
            status: 0,
            mask: false,
            changes_open: false,
            retried: false,
            group: 0,
        }
    }
}

fn trace(color: Hsla, n: usize) -> Series {
    Series::new(
        color,
        (0..65)
            .map(|i| {
                let x = i as f64;
                (
                    x,
                    Some(30. + (x * 0.23 + n as f64).sin() * 15. + (x * 0.6).cos() * 10.),
                )
            })
            .collect::<Vec<_>>(),
    )
}

pub(super) fn core_grid(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let count = ui.model().examples.more.cores;
    let tones = [ui.palette().cpu, ui.palette().cpu_e, ui.palette().cpu_lp];
    let cards = (0..count)
        .map(|i| {
            PlotCard::new(
                format!("chart-{i}"),
                local_fmt!("核心 {i}", "Core {i}"),
                TimePlot::new(("cpu", i), 0.0..64., 65.)
                    .cursor(false)
                    .line(trace(tones[i % 3], i)),
            )
            .detail("3.8 GHz")
        })
        .collect();
    gpui_kit::base::Button::new("switch-layout")
        .size_full()
        .max_w(px(580.))
        .max_h(px(if ui.model().detail.is_some() {
            230.
        } else {
            108.
        }))
        .overflow_hidden()
        .child(PlotGrid::new("multi-plot", cards).captions(true))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.cores = if count == 4 { 6 } else { 4 };
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn captions(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = ui.model().examples.more.captions;
    let p = ui.palette();
    let card = PlotCard::new(
        "series",
        tr("通道 1"),
        TimePlot::new("panel-curve", 0.0..64., 60.).line(trace(p.cpu, 1)),
    )
    .detail("3.4 GHz");
    gpui_kit::base::Button::new("caption-toggle")
        .w_full()
        .max_w(px(420.))
        .h(px(100.))
        .child(PlotGrid::new("caption-preview", vec![card]).captions(show))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.captions = !show;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn kernel(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = ui.model().examples.more.overlay;
    let alpha = elegant_ui::motion::transition(
        "kernel",
        if show { 1f32 } else { 0. },
        elegant_ui::design::timing::NAVIGATION,
        w,
        cx,
    );
    let level = kernel_fade::stepped(alpha, 1);
    let p = ui.palette();
    gpui_kit::base::Button::new("kernel-button")
        .w_full()
        .max_w(px(440.))
        .h(px(88.))
        .child(
            TimePlot::new("layers", 0.0..64., 70.)
                .line(trace(p.cpu, 1))
                .line(trace(p.memory.opacity(level), 3).dashed()),
        )
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.overlay = !show;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn history_map(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let owner = cx.weak_entity();
    let days = (0..20)
        .map(|day| {
            (0..12)
                .map(|slot| {
                    ((day + slot) % 9 != 0).then_some(((day * 5 + slot * 7) % 19) as f32 / 19.)
                })
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    let active = ui.model().examples.more.point;
    let label = active
        .map(|i| {
            local_fmt!(
                "第 {} 天 · {} 个样本",
                "Day {} · {} samples",
                i + 1,
                days[i].iter().flatten().count()
            )
        })
        .unwrap_or_else(|| tr("选择日期").into());
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .w_full()
        .max_w(px(480.))
        .child(dashboard::activity_map(
            &days,
            active,
            ui.palette(),
            move |day, _, cx| {
                let _ = owner.update(cx, |ui, cx| {
                    ui.model_mut().examples.more.point = Some(day);
                    cx.notify();
                });
            },
        ))
        .child(label)
        .into_any_element()
}

pub(super) fn clock(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().examples.more;
    let now = Instant::now();
    // The demo and the frame sampler share a clock, but have different deadlines.
    let enabled = ui::motion::Preferences::charts_enabled(cx);
    let playing = enabled && s.play_until.is_some_and(|deadline| now < deadline);
    if playing {
        ui::motion::request_chart_frame(w, cx);
    }
    // A paused sample keeps its viewport. Reduced motion uses the static preview.
    let end = if s.play_until.is_none() || !enabled {
        60.
    } else {
        s.clock.end(now) / 1000.
    };
    let data = s.samples.clone();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .w_full()
        .max_w(px(400.))
        .child(div().h(px(68.)).w_full().child(
            TimePlot::new("live", end - 24.0..end, 80.).line(Series::new(ui.palette().cpu, data)),
        ))
        .child(
            ui.btn_small(
                "run",
                if playing { tr("暂停") } else { tr("播放") },
                Some(if playing { "PauseIcon" } else { "PlayIcon" }),
                Tone::Plain,
            )
            .disabled(!ui::motion::Preferences::charts_enabled(cx))
            .on_click(cx.listener(move |ui, _, _, cx| {
                let s = &mut ui.model_mut().examples.more;
                if playing {
                    s.clock.set_paused(true);
                    s.play_until = Some(Instant::now());
                } else {
                    s.play_clock();
                }
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn reveal(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let reveal = ui.model().examples.more.bucket;
    let end = if !ui::motion::Preferences::charts_enabled(cx) {
        reveal.to
    } else {
        reveal.at(Instant::now())
    };
    if end < reveal.to {
        ui::motion::request_chart_frame(w, cx);
    }
    gpui_kit::base::Button::new("append-point")
        .w_full()
        .max_w(px(460.))
        .h(px(94.))
        .child(TimePlot::new("bucket", 0.0..end, 65.).line(trace(ui.palette().network, 1)))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.bucket = transition::Reveal::new(
                end,
                if reveal.to >= 60. {
                    10.
                } else {
                    reveal.to + 10.
                },
                Some(Instant::now()),
            );
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn recording(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let gaps = ui.model().examples.more.recorded;
    let series = history::HistorySeries::regular(
        "sample",
        0,
        1000,
        vec![
            Some(18.),
            Some(36.),
            if gaps { None } else { Some(24.) },
            Some(56.),
            Some(45.),
            Some(26.),
        ],
    );
    let points = history::Points::from_series(series, 0, 6000, 1000, 0, vec!["sample".into()]);
    let data = points.line("sample", history::Part::Mean, 6000, |x| x);
    gpui_kit::base::Button::new("toggle-gap")
        .w_full()
        .max_w(px(500.))
        .h(px(90.))
        .child(
            TimePlot::new("buckets", 0.0..6000., 70.)
                .line(
                    Series::new(ui.palette().memory, data)
                        .stepped()
                        .named(tr("读数")),
                )
                .readout(true),
        )
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.recorded = !gaps;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn units(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.more.unit;
    let unit = ByteUnit::ALL[i];
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(unit.size_with(1_234_567_890., std::convert::identity))
        .child(ui.select(
            "unit",
            tr("单位制"),
            vec!["IEC".into(), "SI".into(), tr("传统").into()],
            Some(i),
            false,
            |ui, i, _, _| ui.model_mut().examples.more.unit = i,
            cx,
        ))
        .into_any_element()
}

pub(super) fn format(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.more.format;
    let format = match i {
        0 => fmt::ValueFormat::default(),
        1 => fmt::PRESETS[1].1,
        _ => fmt::ValueFormat::default().with_decimals(fmt::Decimals::One),
    };
    let text = fmt::write(
        fmt::Figure::new(1_536_000_000., fmt::Unit::Rate { bits: false }),
        &format,
        ByteUnit::Traditional,
    );
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(text)
        .child(ui.select(
            "numbers",
            tr("数值格式"),
            vec![tr("标准").into(), tr("紧凑").into(), tr("一位小数").into()],
            Some(i),
            false,
            |ui, i, _, _| ui.model_mut().examples.more.format = i,
            cx,
        ))
        .into_any_element()
}

pub(super) fn average(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let current = ui.model().examples.more.recent.average("load", 3);
    let text = current
        .map(|v| local_fmt!("平均值 {v:.1}%", "Average {v:.1}%"))
        .unwrap_or_else(|| tr("等待样本").into());
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(text)
        .child(
            ui.btn_small("sample", tr("采样"), Some("PulseIcon"), Tone::Plain)
                .on_click(cx.listener(|ui, _, _, cx| {
                    let s = &mut ui.model_mut().examples.more;
                    s.seq += 1;
                    s.recent
                        .keep(s.seq, [("load".into(), (s.seq * 37 % 101) as f64)]);
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn featured(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("featured", tr("管理关注"), Some("StarIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("关注列表"), |ui, _, cx| {
                    let s = &ui.model().examples.more;
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            ui::component::TextField::new(&s.keyword)
                                .label(tr("新增关注名称"))
                                .placeholder(tr("用逗号分隔多个名称"))
                                .clearable(true),
                        )
                        .child(
                            ui.btn("add", tr("添加"), Some("PlusIcon"), Tone::Accent)
                                .on_click(cx.listener(|ui, _, win, cx| {
                                    let s = &mut ui.model_mut().examples.more;
                                    let names = featured::entries(&s.keyword.read(cx).value());
                                    if !names.is_empty() && s.featured.fits(&names) {
                                        for name in names {
                                            s.featured.add(&name);
                                        }
                                        s.keyword
                                            .update(cx, |field, cx| field.set_value("", win, cx));
                                    } else {
                                        ui.notify_toast(ToastKind::Error, tr("请检查名称和数量"));
                                    }
                                    cx.notify();
                                })),
                        )
                        .children(s.featured.names().iter().map(|name| {
                            let key = name.clone();
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(key.clone())
                                .child(
                                    ui.btn_small(
                                        format!("remove-{key}"),
                                        tr("移除"),
                                        None,
                                        Tone::Plain,
                                    )
                                    .on_click(cx.listener(
                                        move |ui, _, _, cx| {
                                            ui.model_mut().examples.more.featured.remove(&key);
                                            cx.notify();
                                        },
                                    )),
                                )
                        }))
                }),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn order_hold(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let held = ui.model().examples.more.sticky;
    let mut rows = vec![tr("新文档"), tr("封面"), tr("插图"), tr("目录")];
    if held {
        ui::held_order::keep_places(&mut rows, &[tr("目录"), tr("封面"), tr("插图")], |s| *s);
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .w_full()
        .child(div().w_full().text_center().child(rows.join("  ·  ")))
        .child(
            ui.btn_small(
                "hold",
                if held {
                    tr("恢复排序")
                } else {
                    tr("保持位置")
                },
                Some("LockIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().examples.more.sticky = !held;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn watch(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.more.status;
    let (label, tone, action) = [
        (tr("等待"), "off", tr("开始")),
        (tr("记录中"), "ok", tr("暂停")),
        (tr("暂停"), "warn", tr("结束")),
        (tr("已结束"), "off", tr("重置")),
    ][i];
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(ui.state_pill(label.into(), tone))
        .child(
            ui.btn_small("watch", action, None, Tone::Plain)
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().examples.more.status = (i + 1) % 4;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn theme_accent(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.toggle(
        "os-color",
        tr("跟随强调色"),
        ui::accent::enabled(cx),
        !cfg!(windows),
        super::preferences::accent,
        w,
        cx,
    )
}

pub(super) fn scaled(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.more.scale;
    let scale = elegant_ui::motion::transition(
        "type-scale",
        [1., 1.15, 1.3][i],
        std::time::Duration::from_millis(167),
        w,
        cx,
    );
    gpui_kit::base::Button::new("text-zoom")
        .flex_col()
        .gap_2()
        .child(
            div()
                .font_family(theme::display_font())
                .text_size(theme::font(18. * scale))
                .child("ElegantUI"),
        )
        .child(
            div()
                .text_size(theme::font(13. * scale))
                .text_color(ui.palette().muted)
                .child(local_fmt!(
                    "文字缩放 {:.0}%",
                    "Text scale {:.0}%",
                    scale * 100.
                )),
        )
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.scale = (i + 1) % 3;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn change_range(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.more.span;
    let span = [
        5 * history::MINUTE,
        history::HOUR,
        history::DAY,
        7 * history::DAY,
    ][i];
    let bucket = history::bucket_for(span, 320.);
    let step = history::tick_step(span, 320.);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(ui.select_compact(
            "duration",
            tr("窗口"),
            vec![
                tr("5 分钟").into(),
                tr("1 小时").into(),
                tr("1 天").into(),
                tr("7 天").into(),
            ],
            Some(i),
            |ui, i, _, _| ui.model_mut().examples.more.span = i,
            cx,
        ))
        .child(local_fmt!(
            "分桶 {} 秒 · 刻度 {} 秒",
            "Bucket {} s · Tick {} s",
            bucket / 1000,
            step / 1000
        ))
        .into_any_element()
}

pub(super) fn crossfade(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = ui.model().examples.more.visible;
    let t = elegant_ui::motion::transition(
        "fade-time",
        if show { 1f32 } else { 0. },
        elegant_ui::design::timing::NAVIGATION,
        w,
        cx,
    );
    let alpha = transition::fade_in(t);
    let p = ui.palette();
    gpui_kit::base::Button::new("overlay")
        .relative()
        .w_full()
        .h(px(90.))
        .max_w(px(420.))
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(alpha)
                .child(TimePlot::new("in", 0.0..64., 60.).line(trace(p.cpu, 0))),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(1. - alpha)
                .child(TimePlot::new("out", 0.0..64., 60.).line(trace(p.memory, 3))),
        )
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.more.visible = !show;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn facts(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("facts", tr("查看属性"), Some("InfoIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("文档属性"), |ui, win, cx| {
                    let i = ui.model().examples.more.group;
                    let p = ui.palette();
                    let owner = cx.weak_entity();
                    let fields = if i == 0 {
                        [
                            (tr("名称"), tr("使用指南")),
                            (tr("类型"), tr("文档")),
                            (tr("页数"), "12"),
                        ]
                    } else {
                        [
                            (tr("作者"), tr("示例用户")),
                            (tr("来源"), tr("本地示例")),
                            (tr("版本"), "1.0"),
                        ]
                    };
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(layout::navigation(
                            "info-tabs",
                            &[
                                ("meta", tr("属性"), "InfoIcon"),
                                ("author", tr("来源"), "UserIcon"),
                            ],
                            i,
                            layout::Placement::Top,
                            win,
                            cx,
                            move |i, _, cx| {
                                let _ = owner.update(cx, |ui, cx| {
                                    ui.model_mut().examples.more.group = i;
                                    cx.notify();
                                });
                            },
                        ))
                        .children(fields.map(|(name, text)| {
                            div()
                                .flex()
                                .justify_between()
                                .pb_2()
                                .border_b_1()
                                .border_color(p.stroke)
                                .child(name)
                                .child(text)
                        }))
                        .child(
                            ui.btn("copy", tr("复制"), Some("CopyIcon"), Tone::Plain)
                                .on_click(cx.listener(move |ui, _, _, cx| {
                                    let text = fields
                                        .map(|(name, value)| format!("{name}  {value}"))
                                        .join("\n");
                                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                                    ui.notify_toast(ToastKind::Success, tr("已复制属性"));
                                    cx.notify();
                                })),
                        )
                })
                .sheet(),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn report(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let hide = ui.model().examples.more.mask;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(layout::detail(
            ui.palette(),
            "ShieldIcon",
            ui.palette().accent,
            tr("示例设备"),
            if hide {
                "••••••••"
            } else {
                "DEMO-123"
            },
            tr("报告预览"),
        ))
        .child(
            ui.btn_small(
                "mask",
                if hide {
                    tr("显示标识")
                } else {
                    tr("隐藏标识")
                },
                None,
                Tone::Plain,
            )
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().examples.more.mask = !hide;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn release(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("release", tr("阅读更新"), Some("ReleaseIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.model_mut().examples.more.changes_open = false;
            let panel = Panel::<super::Gallery>::new(tr("更新说明"), |ui, win, cx| {
                let p = ui.palette();
                let gap = ui::design::space::SECTION;
                let changes = div()
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .child(dialogs::note(
                        p,
                        "ColumnsIcon",
                        tr("数据表格"),
                        tr("可拖动调整列宽，也可以一次选择多行。"),
                    ))
                    .child(dialogs::note(
                        p,
                        "ChartLineIcon",
                        tr("图表"),
                        tr("可拖选时间范围，缺失数据的区间以断线显示。"),
                    ));
                div()
                    .flex()
                    .flex_col()
                    .gap(gap)
                    .child(dialogs::note(
                        p,
                        "ComponentsIcon",
                        tr("组件画廊"),
                        tr("可单独预览组件、查看 Rust 源码和收藏常用组件。"),
                    ))
                    .children(ui::settings::folding(
                        "changes".into(),
                        ui.model().examples.more.changes_open,
                        0,
                        f32::from(gap),
                        changes.into_any_element(),
                        win,
                        cx,
                    ))
            })
            .footer(|ui, _, cx| {
                let open = ui.model().examples.more.changes_open;
                let label = if open {
                    tr("收起更新")
                } else {
                    tr("更多更新")
                };
                let toggle = dialogs::details_toggle(ui, "more", label, open).on_click(
                    cx.listener(move |ui, _, _, cx| {
                        ui.model_mut().examples.more.changes_open = !open;
                        cx.notify();
                    }),
                );
                dialogs::info_actions(ui, toggle, cx)
            })
            .on_enter(|ui, w, cx| ui.dismiss_panel(w, cx));
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn outcomes(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("outcomes", tr("查看结果"), Some("ListIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("处理结果"), |ui, _, _| {
                    let done = ui.model().examples.more.retried;
                    div().flex().flex_col().gap_3().children(
                        [tr("文档"), tr("插图"), tr("封面")].map(|name| {
                            let ok = done || name != tr("封面");
                            div()
                                .flex()
                                .justify_between()
                                .items_center()
                                .child(name)
                                .child(ui.state_pill(
                                    if ok { tr("完成") } else { tr("等待重试") }.into(),
                                    if ok { "ok" } else { "warn" },
                                ))
                        }),
                    )
                })
                .footer(|ui, _, cx| {
                    let done = ui.model().examples.more.retried;
                    let label = if done {
                        tr("重置示例")
                    } else {
                        tr("重试未完成项")
                    };
                    let glyph = if done { "ResetIcon" } else { "RefreshIcon" };
                    let retry =
                        ui.btn("again", label, Some(glyph), Tone::Plain)
                            .on_click(cx.listener(move |ui, _, _, cx| {
                                ui.model_mut().examples.more.retried = !done;
                                cx.notify();
                            }));
                    dialogs::info_actions(ui, retry, cx)
                })
                .on_enter(|ui, w, cx| ui.dismiss_panel(w, cx)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

impl State {
    pub(super) fn play_clock(&mut self) {
        self.play_clock_for(Duration::from_secs(6));
    }

    pub(super) fn play_clock_for(&mut self, duration: Duration) {
        // The display trails its source by 2.25 s. Extend both the clock and
        // its samples for longer measurements, without changing the 6 s demo.
        let last = if duration <= Duration::from_secs(6) {
            64
        } else {
            60 + duration.as_secs()
        };
        if self.samples.len() <= last as usize {
            self.samples = (0..=last)
                .map(|i| (i as f64, Some(38. + 24. * (i as f64 * 0.51).sin())))
                .collect();
        }
        let start = Instant::now();
        self.play_until = Some(start + duration);
        self.clock.set_paused(false);
        self.clock.accept(last as f64 * 1000., 1000., start, 60000.);
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::{Duration, Instant, ui};
    use gpui_kit::TestAppContext;

    #[test]
    fn long_sample_keeps_data_moving_until_the_measurement_ends() {
        let mut app = TestAppContext::single();
        app.update(ui::init);
        let (view, cx) = app.add_window_view(crate::gallery);
        view.update(cx, |view, _| {
            let state = &mut view.model_mut().examples.more;
            let duration = Duration::from_secs(62);
            state.play_clock_for(duration);
            let deadline = state.play_until.unwrap();
            let near_end = deadline - Duration::from_secs(1);
            let t = state.clock.end(near_end);
            assert!(t > state.clock.end(near_end - Duration::from_secs(1)));
            assert!(state.samples.last().unwrap().0 * 1000. >= t);
            state.play_clock();
            assert!(state.play_until.unwrap() <= Instant::now() + Duration::from_secs(6));
        });
    }
}
