// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Source timestamps determine the scroll clock; native frames only choose when to paint it.
use std::time::{Duration, Instant};
/// Presentation speed. Gesture thresholds, timers and submenu delays use real time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Speed {
    Slow,
    #[default]
    Normal,
    Fast,
}
impl Speed {
    fn factor(self) -> f64 {
        match self {
            Self::Slow => 0.65,
            Self::Normal => 1.,
            Self::Fast => 1.5,
        }
    }
}
/// Convert a design duration into wall time at the active speed.
pub fn duration(base: Duration) -> Duration {
    base.div_f64(crate::theme::ThemeStyle::current().speed.factor())
}
/// Convert elapsed wall time into the common animation timeline.
pub fn elapsed(real: Duration) -> Duration {
    real.mul_f64(crate::theme::ThemeStyle::current().speed.factor())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Fluid,
    Balanced,
    Pixel,
    Off,
}
impl Mode {
    pub fn parse(value: &str) -> Self {
        match value {
            "balanced" => Self::Balanced,
            "pixel" => Self::Pixel,
            "off" => Self::Off,
            _ => Self::Fluid,
        }
    }
}
/// Independent animation preferences. The system-wide reduced-motion
/// preference takes priority without discarding the user's individual choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct Preferences {
    pub icons: bool,
    pub smooth_scroll: bool,
    pub charts: Mode,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            icons: true,
            smooth_scroll: true,
            charts: Mode::Fluid,
        }
    }
}
impl gpui_kit::Global for Preferences {}
impl Preferences {
    pub fn current(cx: &gpui_kit::App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
    pub fn apply(self, cx: &mut gpui_kit::App) {
        cx.set_global(self);
        cx.refresh_windows();
    }
    pub fn icons_enabled(cx: &gpui_kit::App) -> bool {
        !cx.reduce_motion() && Self::current(cx).icons
    }
    pub fn charts_enabled(cx: &gpui_kit::App) -> bool {
        !cx.reduce_motion() && Self::current(cx).charts != Mode::Off
    }
}

#[non_exhaustive]
pub struct Clock {
    source: f64,
    anchor: Instant,
    latest: f64,
    interval: f64,
    pause: Option<f64>,
    pub mode: Mode,
}
impl Clock {
    pub fn new(mode: Mode) -> Self {
        Self {
            source: 0.,
            anchor: Instant::now(),
            latest: 0.,
            interval: 1000.,
            pause: None,
            mode,
        }
    }
    pub fn accept(&mut self, source: f64, interval: f64, now: Instant, wall_now: f64) {
        self.source = wall_now;
        self.anchor = now;
        self.latest = source;
        self.interval = interval;
    }
    pub fn end(&self, now: Instant) -> f64 {
        if let Some(at) = self.pause {
            return at;
        }
        if self.mode == Mode::Off {
            return self.latest;
        }
        let lag = self.interval * config()["chartLagIntervals"].as_f64().expect("chart lag")
            + config()["chartLagSlackMs"]
                .as_f64()
                .expect("chart lag slack");
        (self.source + now.saturating_duration_since(self.anchor).as_secs_f64() * 1000.)
            .min(self.latest + lag)
            - lag
    }
    pub fn set_paused(&mut self, paused: bool) {
        if paused && self.pause.is_none() {
            self.pause = Some(self.end(Instant::now()));
        } else if !paused {
            self.pause = None;
        }
    }
    pub fn pause_at(&mut self, time: f64) {
        self.pause = Some(time);
    }
    pub fn moving(&self) -> bool {
        self.mode != Mode::Off
            && self.pause.is_none()
            && self.latest > 0.
            && self.end(Instant::now()) < self.latest
    }
}
fn config() -> &'static serde_json::Value {
    static CONFIG: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    CONFIG.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/motion.json"))
            .expect("motion configuration")
    })
}
mod scheduler;
#[cfg(feature = "ui-tests")]
#[doc(hidden)]
pub mod trace;
mod tween;
pub use scheduler::{
    FrameRate, FrameTotals, frame_period, frame_totals, measure_frames, request_chart_frame,
    request_frame,
};
pub(crate) use scheduler::{begin_frame, init, next_frame};
pub use tween::transition;
pub(crate) use tween::{entrance, transition_with};

#[cfg(test)]
mod tests {
    use super::{Clock, Mode};
    use std::time::{Duration, Instant};
    #[test]
    fn receipt_bursts_do_not_compress_capture_time() {
        let now = Instant::now();
        let mut clock = Clock::new(Mode::Fluid);
        clock.accept(10000., 1000., now, 10000.);
        clock.accept(11000., 1000., now + Duration::from_millis(2200), 12200.);
        let before = clock.end(now + Duration::from_millis(2200));
        clock.accept(12000., 1000., now + Duration::from_millis(2201), 12201.);
        assert!((clock.end(now + Duration::from_millis(2201)) - before - 1.).abs() < 0.01);
    }
    #[test]
    fn stale_sources_stop_and_clock_changes_rebase() {
        let now = Instant::now();
        let mut clock = Clock::new(Mode::Fluid);
        clock.accept(10000., 1000., now, 10000.);
        assert_eq!(clock.end(now + Duration::from_secs(30)), 10000.);
        clock.accept(500., 1000., now + Duration::from_secs(31), 500.);
        assert_eq!(
            clock.end(now + Duration::from_secs(31)),
            500. - super::config()["chartLagIntervals"].as_f64().unwrap() * 1000.
                - super::config()["chartLagSlackMs"].as_f64().unwrap()
        );
    }
}

/// Mount-local time for repeating controls. Only sample after checking the
/// paint clip so hidden animations cannot keep an idle window awake.
#[derive(Clone, Copy)]
pub(crate) struct LoopClock(Option<Instant>);

impl LoopClock {
    pub(crate) fn new(
        id: &gpui_kit::ElementId,
        active: bool,
        w: &mut gpui_kit::Window,
        cx: &mut gpui_kit::App,
    ) -> Self {
        Self((active && !cx.reduce_motion()).then(|| {
            *w.use_keyed_state((id.clone(), "loop-start"), cx, |_, cx| {
                cx.background_executor().now()
            })
            .read(cx)
        }))
    }
    pub(crate) fn elapsed(self, w: &gpui_kit::Window, cx: &gpui_kit::App) -> Option<Duration> {
        let start = self.0?;
        request_frame(w, cx);
        Some(elapsed(
            cx.background_executor()
                .now()
                .saturating_duration_since(start),
        ))
    }
}
