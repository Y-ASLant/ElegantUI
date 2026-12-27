//! Window-local, demand-driven pacing. Vsync callbacks are cheap: only a due
//! deadline invalidates a view. No timers, sleeping threads or idle redraws.
use super::{Mode, Preferences};
use gpui_kit::{App, EntityId, Global, Window, WindowId};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

/// Animation rate ceiling. Input, layout, and platform events remain immediate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FrameRate {
    #[default]
    Auto,
    PowerSaver,
    Balanced,
    Smooth,
    Custom(u16),
}

impl FrameRate {
    pub const MIN_HZ: u16 = 10;
    pub const MAX_HZ: u16 = 1000;

    pub fn normalized(self) -> Self {
        match self {
            Self::Custom(hz) => Self::Custom(hz.clamp(Self::MIN_HZ, Self::MAX_HZ)),
            other => other,
        }
    }

    pub fn current(cx: &App) -> Self {
        cx.try_global::<Scheduler>().map_or(Self::Auto, |s| s.rate)
    }

    pub fn apply(self, cx: &mut App) {
        init(cx);
        let state = cx.global_mut::<Scheduler>();
        let rate = self.normalized();
        if state.rate != rate {
            state.rate = rate;
            cx.refresh_windows();
        }
    }

    /// Nominal interval. An unknown display in Auto still uses every native tick.
    pub fn interval(self, refresh: Option<Duration>) -> Duration {
        let hz = match self.normalized() {
            Self::Auto => return display_period(refresh),
            Self::PowerSaver => 30,
            Self::Balanced => super::config()["balancedTargetHz"]
                .as_u64()
                .expect("balanced rate") as u16,
            Self::Smooth => 120,
            Self::Custom(hz) => hz,
        };
        refresh
            .unwrap_or_default()
            .max(Duration::from_secs_f64(1. / f64::from(hz)))
    }
}

fn display_period(refresh: Option<Duration>) -> Duration {
    refresh.filter(|v| !v.is_zero()).unwrap_or_else(|| {
        Duration::from_secs_f64(1. / super::config()["fallbackRefreshHz"].as_f64().unwrap())
    })
}

/// Average target interval. It need not be an integer number of display ticks.
pub fn frame_period(mode: Mode, refresh: Option<Duration>) -> Duration {
    if mode == Mode::Balanced {
        FrameRate::Balanced.interval(refresh)
    } else {
        display_period(refresh)
    }
}

/// Cumulative per-window counters. Work spans root preparation through the
/// end of the GPUI update, including CPU submission, not GPU execution time.
#[derive(Default, Clone, Copy, Debug)]
#[non_exhaustive]
pub struct FrameTotals {
    pub draws: u64,
    pub work: Duration,
    pub scheduled: u64,
    pub missed: u64,
}

impl FrameTotals {
    /// Construct a cumulative frame sample for a measurement interval.
    pub fn new(draws: u64, work: Duration, scheduled: u64, missed: u64) -> Self {
        Self {
            draws,
            work,
            scheduled,
            missed,
        }
    }
}

#[derive(Default)]
struct Scheduler {
    rate: FrameRate,
    windows: RefCell<HashMap<WindowId, Queue>>,
}
impl Global for Scheduler {}

type Callback = Box<dyn FnOnce(&mut Window, &mut App)>;

#[derive(Default)]
struct Queue {
    ui: Demand,
    charts: Demand,
    callbacks: smallvec::SmallVec<[Callback; 2]>,
    queued: bool,
    totals: Option<FrameTotals>,
}

#[derive(Default)]
struct Demand {
    views: HashSet<EntityId>,
    clock: Clock,
}

#[derive(Default)]
struct Clock {
    period: Duration,
    due: Option<Instant>,
    last: Option<Instant>,
}

impl Clock {
    fn arm(&mut self, now: Instant, period: Duration) {
        // Keep phase across consecutive renders; a new burst starts fresh.
        if self.period != period
            || self
                .last
                .is_none_or(|last| now.saturating_duration_since(last) > period * 2)
        {
            self.period = period;
            self.due = Some(now + period);
        }
    }

    /// Deliver on the nearest refresh, retaining the fractional remainder.
    /// Skip expired slots after a stall rather than firing a burst of updates.
    fn tick(
        &mut self,
        now: Instant,
        period: Duration,
        refresh: Duration,
        uncapped: bool,
    ) -> Option<u64> {
        let due = self.due?;
        let changed = self.period != period;
        let nearest = now + refresh.min(period) / 2;
        if !changed && !uncapped && nearest < due {
            return None;
        }
        let restart = changed || now.saturating_duration_since(due) > Duration::from_secs(1);
        let lateness = nearest.saturating_duration_since(due);
        let missed = if restart || lateness < period {
            0
        } else {
            (lateness.as_nanos() / period.as_nanos()) as u64
        };
        self.period = period;
        self.last = Some(now);
        self.due = Some(if restart || (uncapped && nearest < due) {
            now + period
        } else {
            due + period * (missed as u32 + 1)
        });
        Some(missed)
    }
}

pub(crate) fn init(cx: &mut App) {
    if !cx.has_global::<Scheduler>() {
        cx.set_global(Scheduler::default());
        cx.on_window_closed(|cx, id| {
            cx.global::<Scheduler>().windows.borrow_mut().remove(&id);
        })
        .detach();
    }
}

/// Enable measurement without creating frame demand. Disabled by default.
pub fn measure_frames(enabled: bool, w: &Window, cx: &mut App) {
    init(cx);
    cx.global::<Scheduler>()
        .windows
        .borrow_mut()
        .entry(w.window_handle().window_id())
        .or_default()
        .totals = enabled.then(FrameTotals::default);
}

pub fn frame_totals(w: &Window, cx: &App) -> Option<FrameTotals> {
    cx.try_global::<Scheduler>()?
        .windows
        .borrow()
        .get(&w.window_handle().window_id())?
        .totals
}

pub(crate) fn begin_frame(w: &Window, cx: &mut App) {
    if frame_totals(w, cx).is_none() {
        return;
    }
    #[cfg(feature = "ui-tests")]
    crate::motion::trace::mark("root");
    let start = cx.background_executor().now();
    let id = w.window_handle().window_id();
    cx.defer(move |cx| {
        if let Some(stats) = cx
            .global::<Scheduler>()
            .windows
            .borrow_mut()
            .get_mut(&id)
            .and_then(|q| q.totals.as_mut())
        {
            #[cfg(feature = "ui-tests")]
            crate::motion::trace::mark("done");
            stats.draws += 1;
            stats.work += cx
                .background_executor()
                .now()
                .saturating_duration_since(start);
        }
    });
}

/// Request one redraw for the current view, merging sibling controls.
pub fn request_frame(w: &Window, cx: &App) {
    enqueue(w, cx, false, None);
}

/// Chart-only pacing never slows down input or a faster UI animation.
pub fn request_chart_frame(w: &Window, cx: &App) {
    if Preferences::charts_enabled(cx) {
        enqueue(
            w,
            cx,
            Preferences::current(cx).charts == Mode::Balanced,
            None,
        );
    }
}

pub(crate) fn next_frame(w: &Window, cx: &App, f: impl FnOnce(&mut Window, &mut App) + 'static) {
    enqueue(w, cx, false, Some(Box::new(f)));
}

fn enqueue(w: &Window, cx: &App, chart: bool, callback: Option<Callback>) {
    let Some(scheduler) = cx.try_global::<Scheduler>() else {
        if let Some(f) = callback {
            w.on_next_frame(f);
        } else {
            w.request_animation_frame();
        }
        return;
    };
    let mut windows = scheduler.windows.borrow_mut();
    let q = windows.entry(w.window_handle().window_id()).or_default();
    // Multiple controls can request the same view during a paint. Never arm
    // its deadline twice. A UI request also satisfies the slower chart lane.
    let first = if let Some(f) = callback {
        let first = q.ui.views.is_empty() && q.callbacks.is_empty();
        q.callbacks.push(f);
        first
    } else {
        let view = w.current_view();
        if chart {
            if q.ui.views.contains(&view) || !q.charts.views.insert(view) {
                return;
            }
            q.charts.views.len() == 1
        } else {
            if !q.ui.views.insert(view) {
                return;
            }
            if !q.charts.views.is_empty() {
                q.charts.views.remove(&view);
            }
            q.ui.views.len() == 1 && q.callbacks.is_empty()
        }
    };
    if first {
        let refresh = w.refresh_interval(cx);
        let mut period = scheduler.rate.interval(refresh);
        if chart {
            period = period.max(frame_period(Mode::Balanced, refresh));
        }
        let demand = if chart { &mut q.charts } else { &mut q.ui };
        demand.clock.arm(cx.background_executor().now(), period);
    }
    if !q.queued {
        q.queued = true;
        w.on_next_frame(tick);
    }
}

fn tick(w: &mut Window, cx: &mut App) {
    #[cfg(feature = "ui-tests")]
    crate::motion::trace::mark("tick");
    let now = cx.background_executor().now();
    let refresh = w.refresh_interval(cx);
    let display = display_period(refresh);
    let scheduler = cx.global::<Scheduler>();
    let rate = scheduler.rate;
    let period = rate.interval(refresh);
    let mut windows = scheduler.windows.borrow_mut();
    let Some(q) = windows.get_mut(&w.window_handle().window_id()) else {
        return;
    };
    let mut ready = smallvec::SmallVec::<[EntityId; 8]>::new();
    let mut callbacks = smallvec::SmallVec::new();
    let mut sample = None;
    let ui_pending = !q.ui.views.is_empty() || !q.callbacks.is_empty();
    if ui_pending
        && let Some(missed) = q.ui.clock.tick(
            now,
            period,
            display,
            // Auto follows the platform callback itself. Its timestamp may
            // arrive before the estimated interval (VRR or an early present).
            rate == FrameRate::Auto || cx.reduce_motion(),
        )
    {
        ready.extend(q.ui.views.drain());
        callbacks = std::mem::take(&mut q.callbacks);
        sample = Some(missed);
    }
    if !q.charts.views.is_empty() && !Preferences::charts_enabled(cx) {
        q.charts.views.clear();
    }
    if !q.charts.views.is_empty() {
        let chart_period = period.max(frame_period(Mode::Balanced, refresh));
        if let Some(missed) = q.charts.clock.tick(now, chart_period, display, false) {
            ready.extend(q.charts.views.drain());
            if !ui_pending {
                sample = Some(missed);
            }
        }
    }
    if let (Some(totals), Some(missed)) = (&mut q.totals, sample)
        && w.is_window_active()
    {
        totals.scheduled += 1;
        totals.missed += missed;
    }
    q.queued = !q.ui.views.is_empty() || !q.charts.views.is_empty() || !q.callbacks.is_empty();
    if q.queued {
        w.on_next_frame(tick);
    }
    drop(windows);
    for view in ready {
        cx.notify(view);
    }
    for callback in callbacks {
        callback(w, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{Clock, Duration, FrameRate, Instant, Mode, frame_period};

    fn simulate(display: u32, rate: FrameRate) -> u32 {
        let start = Instant::now();
        let refresh = Duration::from_secs_f64(1. / f64::from(display));
        let period = rate.interval(Some(refresh));
        let mut clock = Clock::default();
        let mut draws = 0;
        clock.arm(start, period);
        for index in 1..=display * 10 {
            let now = start + refresh * index;
            if let Some(missed) = clock.tick(now, period, refresh, false) {
                assert_eq!(missed, 0);
                draws += 1;
                clock.arm(now, period);
            }
        }
        draws
    }

    #[test]
    fn fractional_rates_keep_phase_and_never_exceed_the_display() {
        for hz in [60, 90, 120, 144, 165, 200, 240, 360] {
            for (rate, target) in [
                (FrameRate::Auto, hz),
                (FrameRate::PowerSaver, 30),
                (FrameRate::Balanced, 60),
                (FrameRate::Smooth, 120),
                (FrameRate::Custom(73), 73),
            ] {
                assert_eq!(simulate(hz, rate), target.min(hz) * 10, "{rate:?} at {hz}");
            }
            let period = Duration::from_secs_f64(1. / f64::from(hz));
            assert_eq!(
                frame_period(Mode::Balanced, Some(period)),
                Duration::from_secs_f64(1. / 60.)
            );
        }
    }

    #[test]
    fn auto_distinguishes_callback_jitter_from_missed_slots_at_200hz() {
        let start = Instant::now();
        let period = Duration::from_millis(5);
        let mut clock = Clock::default();
        clock.arm(start, period);
        for (elapsed, missed) in [(4, 0), (11, 0), (14, 0), (20, 0), (35, 2), (40, 0)] {
            let now = start + Duration::from_millis(elapsed);
            assert_eq!(clock.tick(now, period, period, true), Some(missed));
            clock.arm(now, period);
        }
    }

    #[test]
    fn switching_outputs_and_resuming_after_idle_rebase_the_deadline() {
        let start = Instant::now();
        let fast = Duration::from_millis(5);
        let slow = Duration::from_millis(20);
        let mut clock = Clock::default();
        clock.arm(start, slow);
        // A compositor on the faster display may still wake the slower one.
        assert_eq!(clock.tick(start + fast, slow, slow, false), None);
        assert_eq!(clock.tick(start + fast * 2, fast, fast, false), Some(0));
        let resume = start + Duration::from_secs(45);
        clock.arm(resume, fast);
        assert_eq!(clock.tick(resume + fast, fast, fast, false), Some(0));
        assert_eq!(clock.tick(resume + fast * 2, slow, slow, false), Some(0));
        assert_eq!(clock.tick(resume + fast * 3, slow, slow, false), None);
    }

    #[test]
    fn late_callbacks_skip_missed_slots_and_resume_without_a_burst() {
        let start = Instant::now();
        let tick = Duration::from_millis(5);
        let period = tick * 4;
        let mut clock = Clock::default();
        clock.arm(start, period);
        assert_eq!(clock.tick(start + tick * 12, period, tick, false), Some(2));
        assert_eq!(clock.tick(start + tick * 13, period, tick, false), None);
        assert_eq!(clock.tick(start + tick * 16, period, tick, false), Some(0));
        // A display or policy change takes effect without an old deadline.
        assert_eq!(clock.tick(start + tick * 17, tick, tick, true), Some(0));
        assert_eq!(
            FrameRate::Custom(0).normalized(),
            FrameRate::Custom(FrameRate::MIN_HZ)
        );
        assert_eq!(
            FrameRate::Custom(u16::MAX).normalized(),
            FrameRate::Custom(FrameRate::MAX_HZ)
        );
    }
}
