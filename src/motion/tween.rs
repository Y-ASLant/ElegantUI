//! Value interpolation on the same window clock as charts and icon motion.
use super::{duration, request_frame};
use crate::animation::Curve;
use gpui_kit::{
    App, ElementId, Window,
    base::motion::{Interpolate, TransitionId},
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
struct Segment<T> {
    from: T,
    target: T,
    origin: T,
    start: Instant,
    length: Duration,
    factor: f32,
}

impl<T: Copy + PartialEq + Interpolate> Segment<T> {
    fn resting(value: T, now: Instant) -> Self {
        Self {
            from: value,
            target: value,
            origin: value,
            start: now,
            length: Duration::ZERO,
            factor: 1.,
        }
    }

    fn sample(&self, now: Instant, curve: Curve) -> (T, f32) {
        if self.from == self.target || self.length.is_zero() {
            return (self.target, 1.);
        }
        let t = curve.at(now.saturating_duration_since(self.start), self.length);
        (self.from.interpolate(&self.target, t), t)
    }
}

/// A Fluent transition paced by the active [super::FrameRate]. The first
/// sample adopts the target. Subsequent changes take the given design time.
pub fn transition<T: Interpolate + Copy + PartialEq + 'static>(
    id: impl Into<TransitionId>,
    target: T,
    length: Duration,
    w: &mut Window,
    cx: &mut App,
) -> T {
    transition_with(id, target, length, Duration::ZERO, Curve::Fluent, w, cx)
}

pub(crate) fn transition_with<T: Interpolate + Copy + PartialEq + 'static>(
    id: impl Into<TransitionId>,
    target: T,
    length: Duration,
    delay: Duration,
    curve: Curve,
    w: &mut Window,
    cx: &mut App,
) -> T {
    let id: ElementId = id.into().into();
    let state = w.use_keyed_state(id, cx, |_, cx| {
        Cell::new(Segment::resting(target, cx.background_executor().now()))
    });
    let cell = state.read(cx);
    let prev = cell.get();
    // Static siblings are visited on every frame of an animated view.
    // No clock read or state write is needed once a transition has settled.
    if prev.from == target && prev.target == target {
        return target;
    }
    let now = cx.background_executor().now();
    if cx.reduce_motion() || length.is_zero() {
        cell.set(Segment::resting(target, now));
        return target;
    }
    let (value, t) = prev.sample(now, curve);
    if target != prev.target {
        // An interruption starts at the visible value. Reversals traverse only
        // the remaining fraction rather than restarting the whole duration.
        let factor = if target == prev.origin {
            (t * prev.factor + 1. - prev.factor).clamp(0., 1.)
        } else {
            1.
        };
        cell.set(Segment {
            from: value,
            target,
            origin: prev.target,
            start: now + delay,
            length: duration(length).mul_f32(factor),
            factor,
        });
        if value != target {
            request_frame(w, cx);
        }
        return value;
    }
    if t < 1. {
        request_frame(w, cx);
        value
    } else {
        if prev.from != target {
            cell.set(Segment::resting(target, now));
        }
        target
    }
}

/// Elapsed fraction for a mount animation. State is discarded on unmount.
pub(crate) fn entrance(id: ElementId, length: Duration, w: &mut Window, cx: &mut App) -> f32 {
    let now = cx.background_executor().now();
    let start = *w
        .use_keyed_state((id, "elegant-entrance"), cx, |_, _| now)
        .read(cx);
    if cx.reduce_motion() || length.is_zero() {
        return 1.;
    }
    let t = now.saturating_duration_since(start).as_secs_f32() / duration(length).as_secs_f32();
    if t < 1. {
        request_frame(w, cx);
    }
    t.min(1.)
}
