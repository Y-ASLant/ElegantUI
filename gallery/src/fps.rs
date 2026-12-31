//! Count draws requested by the UI. The counter never requests an animation frame.
use super::locale::english as gallery_english;
use super::locale::tr;
use elegant_ui::{
    Palette,
    motion::{FrameTotals, frame_totals},
    theme,
};
use gpui_kit::*;
use std::{
    collections::VecDeque,
    num::NonZeroU64,
    time::{Duration, Instant},
};

const SAMPLE: Duration = Duration::from_millis(600);
const IDLE: Duration = Duration::from_millis(900);

#[derive(Default)]
struct Samples {
    frames: VecDeque<(Instant, FrameTotals)>,
    draw_ms: Option<f64>,
    drop_percent: Option<f64>,
    shown: Option<(Instant, u32)>,
}
impl Samples {
    fn record(&mut self, now: Instant, totals: FrameTotals) -> Option<u32> {
        if self.frames.back().is_some_and(|last| {
            now.saturating_duration_since(last.0) >= IDLE || totals.draws < last.1.draws
        }) {
            *self = Self::default();
        }
        if self.frames.back().is_none_or(|last| last.0 < now) {
            self.frames.push_back((now, totals));
        }
        while self
            .frames
            .front()
            .is_some_and(|first| now.saturating_duration_since(first.0) > SAMPLE)
        {
            self.frames.pop_front();
        }
        let (start, first) = self.frames[0];
        let span = now.saturating_duration_since(start);
        if self.frames.len() >= 3
            && span >= Duration::from_millis(120)
            && self.shown.is_none_or(|(at, _)| {
                now.saturating_duration_since(at) >= Duration::from_millis(200)
            })
        {
            let count = totals.draws.saturating_sub(first.draws);
            let work = totals.work.saturating_sub(first.work);
            let missed = totals.missed.saturating_sub(first.missed);
            let slots = missed + totals.scheduled.saturating_sub(first.scheduled);
            self.draw_ms =
                NonZeroU64::new(count).map(|n| work.as_secs_f64() * 1000. / n.get() as f64);
            self.drop_percent =
                NonZeroU64::new(slots).map(|n| 100. * missed as f64 / n.get() as f64);
            let draws = if count > 0 {
                count
            } else {
                (self.frames.len() - 1) as u64
            };
            self.shown = Some((now, (draws as f64 / span.as_secs_f64()).round() as u32));
        }
        self.shown.map(|(_, fps)| fps)
    }
}

#[derive(Default)]
pub(super) struct FrameMeter {
    samples: Samples,
    wake: Option<Task<()>>,
}
impl Render for FrameMeter {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let fps = self
            .samples
            .record(now, frame_totals(w, cx).unwrap_or_default());
        // Only an active sample needs one final refresh when painting stops.
        if fps.is_some() && self.wake.is_none() {
            self.wake = Some(cx.spawn(async move |owner, cx| {
                let mut remaining = IDLE;
                loop {
                    cx.background_executor().timer(remaining).await;
                    let Ok(next) = owner.update(cx, |meter, cx| {
                        let now = cx.background_executor().now();
                        let elapsed = meter
                            .samples
                            .frames
                            .back()
                            .map_or(IDLE, |last| now.saturating_duration_since(last.0));
                        if elapsed >= IDLE {
                            meter.samples = Samples::default();
                            meter.wake = None;
                            cx.notify();
                        }
                        IDLE.saturating_sub(elapsed)
                    }) else {
                        break;
                    };
                    if next.is_zero() {
                        break;
                    }
                    remaining = next;
                }
            }));
        }
        let p = Palette::current(cx);
        let display = w.refresh_interval(cx).map_or_else(
            || "FPS".to_string(),
            |dt| format!("FPS  ·  {:.0} Hz", 1. / dt.as_secs_f64()),
        );
        let cost = self
            .samples
            .draw_ms
            .map_or_else(|| "—".to_owned(), |v| format!("{v:.2} ms"));
        let missed = self
            .samples
            .drop_percent
            .map_or_else(|| "—".to_owned(), |v| format!("{v:.1}%"));
        let row = || div().flex().items_center().justify_between().w_full();
        div()
            .id("gallery-fps")
            .debug_selector(|| "gallery-fps".into())
            .flex()
            .flex_col()
            .gap(px(2.))
            .w_full()
            .text_size(theme::font(12.))
            .font_features(theme::tabular())
            .text_color(p.muted)
            .child(
                row().child(display).child(
                    div()
                        .flex()
                        .gap(px(6.))
                        .items_center()
                        .child(div().size(px(6.)).rounded_full().bg(if fps.is_some() {
                            p.network
                        } else {
                            p.faint
                        }))
                        .child(fps.map_or_else(|| tr("0 · 空闲").to_owned(), |v| v.to_string())),
                ),
            )
            .child(
                row()
                    .text_size(theme::font(11.))
                    .child(local_fmt!("绘制 {cost}", "Draw {cost}"))
                    .child(local_fmt!("掉帧 {missed}", "Missed {missed}")),
            )
    }
}
#[cfg(test)]
mod tests {
    #[cfg(feature = "ui-tests")]
    use super::FrameMeter;
    use super::{Duration, Instant, Samples};
    #[cfg(feature = "ui-tests")]
    use gpui_kit::TestAppContext;
    #[test]
    fn fps_uses_intervals_and_discards_idle_time() {
        let mut samples = Samples::default();
        let start = Instant::now();
        for i in 0..=80 {
            samples.record(start + Duration::from_millis(i * 10), Default::default());
        }
        assert_eq!(
            samples.record(start + Duration::from_millis(800), Default::default()),
            Some(100)
        );
        assert_eq!(samples.draw_ms, None);
        assert_eq!(samples.drop_percent, None);
        assert_eq!(
            samples.record(start + Duration::from_secs(2), Default::default()),
            None
        );
        for i in 1..=30 {
            samples.record(
                start + Duration::from_millis(2000 + i * 20),
                Default::default(),
            );
        }
        assert_eq!(samples.shown.unwrap().1, 50);
    }

    #[test]
    fn draw_cost_and_misses_use_active_slots_not_display_ticks() {
        let start = Instant::now();
        let mut samples = Samples::default();
        for i in 0..=30 {
            let totals = super::FrameTotals::new(i, Duration::from_millis(i * 3), i * 9, i);
            samples.record(start + Duration::from_millis(i * 20), totals);
        }
        assert_eq!(samples.draw_ms, Some(3.));
        assert_eq!(samples.drop_percent, Some(10.));
        samples.record(start + Duration::from_secs(3), Default::default());
        assert_eq!(samples.drop_percent, None);
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn active_meter_stops_scheduling_after_idle() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (meter, cx) = app.add_window_view(|_, _| FrameMeter::default());
        for _ in 0..14 {
            cx.executor().advance_clock(Duration::from_millis(20));
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            });
        }
        cx.update(|_, cx| {
            let m = meter.read(cx);
            assert_eq!(m.samples.shown.unwrap().1, 50);
            assert!(m.wake.is_some());
        });
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        cx.update(|_, cx| {
            let m = meter.read(cx);
            assert!(m.samples.shown.is_none());
            assert!(m.wake.is_none());
        });
    }
}
