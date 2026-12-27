//! Shared, critically damped wheel motion. A precise input or an external
//! offset change owns the scroll position immediately.
use gpui_kit::*;
use std::{cell::RefCell, rc::Rc, time::Instant};

pub fn set_reduce_motion(reduced: bool, cx: &mut App) {
    cx.set_reduce_motion(reduced);
}

fn enabled(cx: &App) -> bool {
    !cx.reduce_motion() && crate::motion::Preferences::current(cx).smooth_scroll
}

#[derive(Clone, Copy)]
struct Travel {
    target: Pixels,
    position: Pixels,
    velocity: f32,
    at: Instant,
}

impl Travel {
    fn advance(&mut self, now: Instant) -> bool {
        let elapsed = crate::motion::elapsed(now.saturating_duration_since(self.at)).as_secs_f32();
        self.at = now;
        // Closed-form critical damping is independent of the display rate.
        let omega = 31.;
        let displacement = f32::from(self.position - self.target);
        let c = self.velocity + omega * displacement;
        let decay = (-omega * elapsed).exp();
        self.position = self.target + px((displacement + c * elapsed) * decay);
        self.velocity = (self.velocity - omega * c * elapsed) * decay;
        (self.position - self.target).abs() > px(0.15) || self.velocity.abs() > 2.
    }
}

#[derive(Default)]
struct Motion {
    travel: Option<Travel>,
    queued: bool,
}

#[derive(Default, Clone)]
pub(crate) struct Spring(Rc<RefCell<Motion>>);

fn along(p: Point<Pixels>, axis: Axis) -> Pixels {
    if axis == Axis::Vertical { p.y } else { p.x }
}

fn write(handle: &ScrollHandle, axis: Axis, position: Pixels) {
    let mut offset = handle.offset();
    match axis {
        Axis::Vertical => offset.y = position,
        Axis::Horizontal => offset.x = position,
    }
    handle.set_offset(offset);
}

impl Spring {
    pub fn cancel(&self) {
        self.0.borrow_mut().travel = None;
    }

    pub fn target(&self, handle: &ScrollHandle, axis: Axis) -> Pixels {
        let current = along(handle.offset(), axis);
        self.0
            .borrow()
            .travel
            .filter(|t| t.position == current)
            .map_or(current, |t| t.target)
    }

    pub fn glide(
        &self,
        handle: &ScrollHandle,
        axis: Axis,
        target: Pixels,
        w: &Window,
        cx: &App,
        owner: EntityId,
    ) -> bool {
        let position = along(handle.offset(), axis);
        let target = target.clamp(-along(handle.max_offset(), axis), px(0.));
        if target == position {
            self.cancel();
            return false;
        }
        if !enabled(cx) {
            self.cancel();
            write(handle, axis, target);
            return true;
        }
        let mut motion = self.0.borrow_mut();
        let velocity = motion
            .travel
            .filter(|t| t.position == position && (t.target > position) == (target > position))
            .map_or(0., |t| t.velocity);
        motion.travel = Some(Travel {
            target,
            position,
            velocity,
            at: cx.background_executor().now(),
        });
        if !motion.queued {
            motion.queued = true;
            Self::schedule(Rc::downgrade(&self.0), handle.clone(), axis, owner, w, cx);
        }
        true
    }

    fn schedule(
        state: std::rc::Weak<RefCell<Motion>>,
        handle: ScrollHandle,
        axis: Axis,
        owner: EntityId,
        w: &Window,
        cx: &App,
    ) {
        crate::motion::next_frame(w, cx, move |w, cx| {
            let Some(shared) = state.upgrade() else {
                return;
            };
            let mut motion = shared.borrow_mut();
            motion.queued = false;
            let Some(mut travel) = motion.travel.take() else {
                return;
            };
            if along(handle.offset(), axis) != travel.position {
                return;
            }
            let limit = along(handle.max_offset(), axis);
            travel.target = travel.target.clamp(-limit, px(0.));
            if enabled(cx) && travel.advance(cx.background_executor().now()) {
                travel.position = travel.position.clamp(-limit, px(0.));
                motion.travel = Some(travel);
                motion.queued = true;
            } else {
                travel.position = travel.target;
            }
            write(&handle, axis, travel.position);
            cx.notify(owner);
            if motion.queued {
                Self::schedule(state, handle, axis, owner, w, cx);
            }
        });
    }

    pub fn wheel(
        &self,
        handle: &ScrollHandle,
        axis: Axis,
        event: &ScrollEvent,
        owner: EntityId,
        w: &Window,
        cx: &mut App,
    ) {
        let ScrollDelta::Lines(lines) = event.delta else {
            self.cancel();
            return;
        };
        let Some((direction, amount)) = dominant(lines, event.modifiers.shift) else {
            return;
        };
        if direction != axis {
            return;
        }
        let delta = if axis == Axis::Vertical {
            amount.y
        } else {
            amount.x
        };
        // Windows encodes WHEEL_PAGESCROLL as UINT_MAX, including fractional
        // notches. GPUI Kit exposes it in the same line event.
        let distance = if cfg!(windows) && delta.abs() >= 1_000_000. {
            (if axis == Axis::Vertical {
                handle.bounds().size.height
            } else {
                handle.bounds().size.width
            }) * (delta / u32::MAX as f32)
        } else {
            w.line_height() * delta
        };
        let target = self.target(handle, axis);
        if self.glide(handle, axis, target + distance, w, cx, owner)
            || target != along(handle.offset(), axis)
        {
            cx.notify(owner);
            cx.stop_propagation();
        }
    }
}

fn dominant(delta: Point<f32>, shift: bool) -> Option<(Axis, Point<f32>)> {
    if !delta.x.is_finite() || !delta.y.is_finite() || delta == Point::default() {
        return None;
    }
    if shift && delta.x == 0. {
        Some((Axis::Horizontal, point(delta.y, 0.)))
    } else if delta.x.abs() > delta.y.abs() {
        Some((Axis::Horizontal, point(delta.x, 0.)))
    } else {
        Some((Axis::Vertical, point(0., delta.y)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Axis, Point, dominant, point};
    #[test]
    fn shift_remaps_vertical_wheels_once_and_ignores_invalid_input() {
        assert_eq!(
            dominant(point(0., -3.), true),
            Some((Axis::Horizontal, point(-3., 0.)))
        );
        assert_eq!(
            dominant(point(-2., 0.), true),
            Some((Axis::Horizontal, point(-2., 0.)))
        );
        assert_eq!(
            dominant(point(1., 3.), false),
            Some((Axis::Vertical, point(0., 3.)))
        );
        assert!(dominant(point(f32::NAN, 1.), false).is_none());
        assert!(dominant(Point::default(), false).is_none());
    }
}
