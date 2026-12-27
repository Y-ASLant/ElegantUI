//! Time-driven scalar animation with composable keyframes. Navigation, pointer
//! feedback and inspectors can sample the same curves without scheduling timers.
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Spring {
    pub frequency_hz: f32,
    pub damping_ratio: f32,
}

impl Spring {
    /// A spring specified by frequency in hertz and damping ratio.
    pub const fn new(frequency_hz: f32, damping_ratio: f32) -> Self {
        Self {
            frequency_hz,
            damping_ratio,
        }
    }
}
impl Default for Spring {
    fn default() -> Self {
        Self {
            frequency_hz: 2.25,
            damping_ratio: 0.65,
        }
    }
}

impl Spring {
    /// Analytic unit step response. The initial position and velocity are zero.
    pub fn sample(self, elapsed: Duration) -> f32 {
        let ratio = if self.damping_ratio.is_finite() {
            self.damping_ratio.clamp(0., 8.)
        } else {
            1.
        };
        let hz = if self.frequency_hz.is_finite() {
            self.frequency_hz.clamp(0.01, 120.)
        } else {
            2.25
        };
        let t = std::f32::consts::TAU * hz * elapsed.as_secs_f32();
        if (ratio - 1.).abs() < 0.0001 {
            1. - (1. + t) * (-t).exp()
        } else if ratio < 1. {
            let d = (1. - ratio * ratio).sqrt();
            1. - (-ratio * t).exp() * ((d * t).cos() + ratio / d * (d * t).sin())
        } else {
            let d = (ratio * ratio - 1.).sqrt();
            let slow = -1. / (ratio + d);
            let fast = -ratio - d;
            1. - (fast * (slow * t).exp() - slow * (fast * t).exp()) / (fast - slow)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Curve {
    Linear,
    #[default]
    Fluent,
    Cubic([f32; 4]),
    Spring(Spring),
}
impl Curve {
    pub fn at(self, elapsed: Duration, length: Duration) -> f32 {
        if elapsed >= length {
            return 1.;
        }
        if elapsed.is_zero() {
            return 0.;
        }
        let t = elapsed.as_secs_f32() / length.as_secs_f32();
        match self {
            Self::Linear => t,
            Self::Fluent => crate::theme::ease_move(t),
            Self::Cubic([x1, y1, x2, y2]) if [x1, y1, x2, y2].iter().all(|x| x.is_finite()) => {
                crate::theme::bezier(x1.clamp(0., 1.), y1, x2.clamp(0., 1.), y2, t)
            }
            Self::Cubic(_) => t,
            Self::Spring(s) => s.sample(elapsed),
        }
    }
}

#[derive(Clone, Debug)]
struct Keyframe {
    end: Duration,
    to: f32,
    curve: Curve,
}

#[derive(Clone, Debug)]
pub struct Track {
    start: f32,
    frames: Vec<Keyframe>,
}
impl Track {
    pub fn new(start: f32) -> Self {
        Self {
            start,
            frames: vec![],
        }
    }
    pub fn to(mut self, value: f32, time: Duration, curve: Curve) -> Self {
        self.frames.push(Keyframe {
            end: self.duration().saturating_add(time),
            to: value,
            curve,
        });
        self
    }
    pub fn hold(self, time: Duration) -> Self {
        let last = self.frames.last().map_or(self.start, |f| f.to);
        self.to(last, time, Curve::Linear)
    }
    pub fn duration(&self) -> Duration {
        self.frames.last().map_or(Duration::ZERO, |f| f.end)
    }
    pub fn at(&self, time: Duration) -> f32 {
        let i = self.frames.partition_point(|frame| frame.end <= time);
        let (start, from) = if i == 0 {
            (Duration::ZERO, self.start)
        } else {
            let prev = &self.frames[i - 1];
            (prev.end, prev.to)
        };
        let Some(next) = self.frames.get(i) else {
            return from;
        };
        from + (next.to - from) * next.curve.at(time - start, next.end - start)
    }
}

#[cfg(test)]
mod tests {
    use super::{Curve, Spring, Track};
    use std::time::Duration;
    #[test]
    fn all_damping_regimes_are_finite_and_settle() {
        for damping in [0.35, 1., 1.5, 5.] {
            let spring = Spring {
                damping_ratio: damping,
                ..Default::default()
            };
            assert!(spring.sample(Duration::ZERO).abs() < 1e-5);
            assert!((spring.sample(Duration::from_secs(8)) - 1.).abs() < 1e-3);
        }
        assert!(Spring::default().sample(Duration::from_millis(275)) > 1.);
    }
    #[test]
    fn keyframes_can_seek_in_either_direction_and_hold() {
        let ms = Duration::from_millis;
        let t = Track::new(0.)
            .to(2., ms(200), Curve::Linear)
            .hold(ms(100))
            .to(5., ms(0), Curve::Fluent);
        for (at, value) in [(0, 0.), (100, 1.), (250, 2.), (300, 5.), (50, 0.5)] {
            assert_eq!(t.at(ms(at)), value);
        }
    }
}
