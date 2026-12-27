// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! How the page moves between states: a range switch's wait for its points
//! and cross-fade (`Crossfade`), the newest bucket drawn on while following
//! (`Reveal`), and an overlay coming in or going (`OverlayFade`).
use std::time::{Duration, Instant};

/// The longest a new range's window waits for its points before it eases
/// without them (days not read since the start, read from disk).
pub const HOLD: Duration = Duration::from_millis(500);
/// How long a lane's axis takes to ease to a new range, as the live charts'
/// tops do (`charts::RESCALE`).
pub const AXIS: Duration = Duration::from_millis(420);
/// How long a bucket that completes takes to draw on while following (`Reveal`).
pub const REVEAL: Duration = Duration::from_millis(450);
/// How long an overlay takes to come in or go (`OverlayFade`).
pub const OVERLAY: Duration = Duration::from_millis(300);

/// A range switch on screen: the window drawn before it, which the curves
/// fading out stay drawn for, the navigator's range then, and how far the
/// curves drawn for the window it goes to have faded in. Both move and scale
/// with the window shown.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct Crossfade {
    pub from: (f64, f64),
    pub extent_from: (f64, f64),
    pub alpha: f32,
}

/// How far the new curves have faded in at `t` of a range switch: from a
/// tenth of the way, smoothly, whole a little before the zoom ends.
pub fn fade_in(t: f32) -> f32 {
    let t = ((t - 0.1) / 0.75).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Where the curves end while following a range in buckets: easing from
/// where they ended to the newest complete bucket when one more completes.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct Reveal {
    pub from: f64,
    pub to: f64,
    pub started: Option<Instant>,
}

impl Reveal {
    /// A range reveal, already complete when no start time is supplied.
    pub fn new(from: f64, to: f64, started: Option<Instant>) -> Self {
        Self { from, to, started }
    }

    pub fn at(&self, now: Instant) -> f64 {
        let Some(started) = self.started else {
            return self.to;
        };
        let t = crate::motion::elapsed(now.saturating_duration_since(started)).as_secs_f64()
            / REVEAL.as_secs_f64();
        if t >= 1. {
            self.to
        } else {
            self.from + (self.to - self.from) * (1. - (1. - t).powi(3))
        }
    }
}

/// A lane's overlay coming in or going: which reading, the right axis it went
/// with (for one going), whether it comes, and since when.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct OverlayFade {
    pub id: String,
    pub right: Option<(f64, f64)>,
    pub coming: bool,
    pub started: Instant,
}

impl OverlayFade {
    /// An overlay transition without a separate right axis.
    pub fn new(id: impl Into<String>, coming: bool, started: Instant) -> Self {
        Self {
            id: id.into(),
            right: None,
            coming,
            started,
        }
    }

    /// How opaque it is at `now`; none once it has come or gone.
    pub fn alpha(&self, now: Instant) -> Option<f32> {
        let t = crate::motion::elapsed(now.saturating_duration_since(self.started)).as_secs_f32()
            / OVERLAY.as_secs_f32();
        if t >= 1. {
            return None;
        }
        let e = ease_in_out(t);
        Some(if self.coming { e } else { 1. - e })
    }
}

/// Eases in and out (cubic).
pub fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4. * t * t * t
    } else {
        1. - (-2. * t + 2.).powi(3) / 2.
    }
}
