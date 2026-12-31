//! Bounded, deterministic telemetry using the public SDK only.
mod support;
use elegant_ui::prelude::*;
#[path = "monitor/alerts.rs"]
mod alerts;
use std::{collections::VecDeque, time::Duration};

const LIMIT: usize = 600;
const INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Reading {
    tick: u64,
    load: Option<f64>,
    temperature: Option<f64>,
}

#[derive(Default)]
struct Stream {
    source: u64,
    next: u64,
    samples: VecDeque<Reading>,
    paused: bool,
    disconnected: bool,
}

impl Stream {
    fn switch(&mut self) {
        self.source += 1;
        self.next = 0;
        self.samples.clear();
    }

    fn receive(&mut self, source: u64, count: u64) {
        if self.paused || source != self.source {
            return;
        }
        let end = self.next + count;
        // Skip backlog that cannot fit in the retained horizon.
        for tick in self.next.max(end.saturating_sub(LIMIT as u64))..end {
            if self.samples.len() == LIMIT {
                self.samples.pop_front();
            }
            let t = tick as f64 / 12. + (self.source % 2) as f64;
            self.samples.push_back(Reading {
                tick,
                load: (!self.disconnected).then(|| {
                    if tick.is_multiple_of(79) {
                        98.
                    } else {
                        47. + 15. * t.sin()
                    }
                }),
                temperature: (!self.disconnected).then(|| 64. + 4. * (0.6 * t).cos()),
            });
        }
        self.next = end;
    }
}

struct Monitor {
    alerts: Entity<alerts::Alerts>,
    stream: Stream,
    timer: Option<kit::Task<()>>,
    scroll: kit::UniformListScrollHandle,
}

impl Monitor {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        // Hidden windows may receive no further draw calls.
        cx.observe_window_visibility(w, |monitor, visibility, _, cx| {
            if visibility.is_visible() {
                cx.notify();
            } else {
                monitor.timer = None;
            }
        })
        .detach();
        let mut stream = Stream::default();
        stream.receive(0, LIMIT as u64);
        Self {
            alerts: cx.new(|cx| alerts::Alerts::new(w, cx)),
            stream,
            timer: None,
            scroll: kit::UniformListScrollHandle::new(),
        }
    }

    fn schedule(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.stream.paused || !w.is_visible() {
            self.timer = None;
        } else if self.timer.is_none() {
            let owner = cx.weak_entity();
            self.timer = Some(w.spawn(cx, async move |cx| {
                loop {
                    cx.background_executor().timer(INTERVAL).await;
                    if !matches!(
                        cx.update(|w, cx| {
                            owner.update(cx, |s, cx| {
                                if w.is_visible() && !s.stream.paused {
                                    s.stream.receive(s.stream.source, 1);
                                    cx.notify();
                                }
                            })
                        }),
                        Ok(Ok(()))
                    ) {
                        break;
                    }
                }
            }));
        }
    }
}

impl Render for Monitor {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.schedule(w, cx);
        let p = Palette::current(cx);
        let s = &self.stream;
        let last = s.samples.back();
        let label = |v: Option<f64>| v.map_or_else(|| "—".to_string(), |n| format!("{n:.1}"));
        let load = last.and_then(|r| r.load);
        let temp = last.and_then(|r| r.temperature);
        let status = if s.disconnected {
            "已断线"
        } else if s.paused {
            "已暂停"
        } else if load.is_some_and(|n| n > 90.) {
            "负载过高"
        } else {
            "采集中"
        };
        let rows = vec![
            Row::new("load", "负载 (%)")
                .cell(CellValue::new(label(load), load.unwrap_or_default())),
            Row::new("temp", "温度 (°C)")
                .cell(CellValue::new(label(temp), temp.unwrap_or_default())),
        ];
        let end = s.next.max(LIMIT as u64) as f64;
        let series = |color, select: fn(&Reading) -> Option<f64>| {
            Series::new(
                color,
                s.samples
                    .iter()
                    .map(|r| (r.tick as f64, select(r)))
                    .collect::<Vec<_>>(),
            )
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .bg(p.background)
            .text_color(p.ink)
            .text_size(elegant_ui::design::typography::body())
            .child(layout::heading(
                p,
                format!("织机 {} · {status}", s.source % 2 + 1),
            ))
            .child(
                layout::row_for(cx)
                    .flex_wrap()
                    .child(
                        Button::new("pause")
                            .label(if s.paused { "恢复" } else { "暂停" })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.stream.paused = !s.stream.paused;
                                cx.notify()
                            })),
                    )
                    .child(
                        Button::new("switch")
                            .label("切换数据源")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.stream.switch();
                                s.alerts
                                    .update(cx, |alerts, cx| alerts.switch_to(s.stream.source, cx));
                                cx.notify()
                            })),
                    )
                    .child(
                        Button::new("connection")
                            .label(if s.disconnected {
                                "重连"
                            } else {
                                "模拟断线"
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.stream.disconnected = !s.stream.disconnected;
                                cx.notify()
                            })),
                    ),
            )
            .child(
                div().min_h_0().flex_1().child(
                    TimePlot::new(("sensor", s.source), end - LIMIT as f64..end, 100.)
                        .line(series(p.accent, |r| r.load))
                        .line(series(p.danger, |r| r.temperature)),
                ),
            )
            .child(div().h(px(120.)).child(MetricTable::new(
                "metrics",
                vec![
                    Column::new("metric", "指标", px(0.)),
                    Column::new("last", "当前值", px(110.)),
                ],
                rows,
                &self.scroll,
            )))
            .child(div().h(px(246.)).flex_shrink_0().child(self.alerts.clone()))
    }
}

fn main() {
    support::run(
        ElegantApp::new()
            .title("生产监控")
            .size(820., 740.)
            .locale("zh-CN"),
        Monitor::new,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_owns_only_one_timer_and_pauses_when_hidden() {
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Monitor::new);
        let mut draw = |visibility, paused| {
            cx.simulate_visibility_change(visibility);
            if visibility == kit::WindowVisibility::Hidden {
                cx.update(|_, cx| assert!(view.read(cx).timer.is_none()));
            }
            cx.update(|w, cx| {
                view.update(cx, |monitor, cx| {
                    monitor.stream.paused = paused;
                    cx.notify();
                });
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
                view.read(cx).timer.is_some()
            })
        };
        use kit::WindowVisibility::{Hidden, Visible};
        assert!(draw(Visible, false));
        assert!(!draw(Hidden, false));
        assert!(draw(Visible, false));
        assert!(!draw(Visible, true));
        assert!(draw(Visible, false));
        let weak = view.downgrade();
        drop(view);
        cx.update(|w, _| w.remove_window());
        app.run_until_parked();
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn a_backlog_keeps_only_the_latest_window_and_reconnect_preserves_gaps() {
        let mut s = Stream::default();
        s.receive(0, 1_000_000);
        assert_eq!(s.samples.len(), LIMIT);
        assert_eq!(s.samples.front().unwrap().tick, 1_000_000 - LIMIT as u64);
        s.paused = true;
        s.switch();
        s.receive(0, 10);
        s.receive(1, 10);
        assert!(s.samples.is_empty());
        s.paused = false;
        s.receive(0, 10);
        s.receive(1, 1);
        assert_eq!(s.samples.len(), 1);
        assert_eq!(s.samples[0].load, Some(98.));
        s.disconnected = true;
        s.receive(1, 2);
        s.disconnected = false;
        s.receive(1, 1);
        assert!(s.samples[1].load.is_none() && s.samples[2].temperature.is_none());
        assert!(s.samples[3].load.is_some());
    }
}
