// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Favourite pulse and five staggered sparks.
use crate::{Palette, icon, theme};
use gpui_kit::*;
use std::f32::consts::{PI, TAU};
use std::time::Instant;
const FLIGHT: f32 = 0.55;
/// The small stars: the direction each flies from the badge's centre
/// (radians, clockwise from the right) and how much later it starts.
/// None flies straight at the title beside the badge.
const SPARKS: [(f32, f32); 5] = [
    (-2.55, 0.),
    (-1.5, 0.06),
    (-0.75, 0.02),
    (0.85, 0.09),
    (2.35, 0.04),
];
/// How far a one-shot is `seconds` in: 0 until `delay`, 1 once `span` more
/// has passed.
fn phase(seconds: f32, delay: f32, span: f32) -> f32 {
    ((seconds - delay) / span).clamp(0., 1.)
}

/// An entrance that passes its place a little before it settles there.
fn spring(t: f32) -> f32 {
    theme::bezier(0.34, 1.56, 0.64, 1., t)
}

/// The star's size (1 at rest) and turn (radians): it spins in from small on
/// `pop`, swells for a moment as it fills or empties (`lit`) and once more
/// when pressed (`burst`). All three run 0 to 1.
fn star_pose(pop: f32, lit: f32, burst: f32) -> (f32, f32) {
    let entered = if pop >= 1. {
        1.
    } else {
        0.3 + 0.7 * spring(pop)
    };
    let scale = entered * (1. + 0.14 * (PI * lit).sin()) * (1. + 0.3 * (PI * burst).sin());
    let turn = if pop >= 1. {
        0.
    } else {
        // A fifth of a turn: the star arrives as it left.
        (theme::ease_out(pop) - 1.) * TAU / 5.
    };
    (scale, turn)
}

/// A small star `flight` (0 to 1) into its way out of the badge: how far it
/// is from the centre (px) and how visible. It fades in and out on the way.
fn spark(flight: f32) -> Option<(f32, f32)> {
    (flight > 0. && flight < 1.).then(|| (13. + 15. * theme::ease_out(flight), (PI * flight).sin()))
}

/// Start a burst by passing the instant of the most recent change.
pub fn star(
    id: impl Into<ElementId>,
    lit: bool,
    changed: Option<Instant>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    draw(id.into(), lit, changed, false, window, cx)
}

/// Compact, transparent favourite for toolbars. The hit area is supplied by the button.
/// Leave 12 logical pixels around the 32 px frame when placing it next to a
/// clipping edge so the five rotating sparks can finish their flight.
pub fn favorite_icon(
    id: impl Into<ElementId>,
    lit: bool,
    changed: Option<Instant>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    draw(id.into(), lit, changed, true, window, cx)
}
fn draw(
    id: ElementId,
    lit: bool,
    changed: Option<Instant>,
    compact: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let p = Palette::current(cx);
    let diameter = if compact { 16. } else { 22. };
    let frame = if compact { 32. } else { 40. };
    let reduce = cx.reduce_motion();
    let lit = crate::motion::transition_with(
        id,
        if lit { 1f32 } else { 0. },
        std::time::Duration::from_millis(220),
        std::time::Duration::ZERO,
        crate::animation::Curve::Cubic([0.1, 0.9, 0.2, 1.]),
        window,
        cx,
    );
    let elapsed = changed.map(|t| t.elapsed().as_secs_f32()).unwrap_or(1.);
    let elapsed = if reduce { 1. } else { elapsed };
    if elapsed < FLIGHT + 0.09 {
        crate::motion::request_frame(window, cx);
    }
    let burst = phase(elapsed, 0., 0.5);
    let surface = crate::widgets::solid(p.flyout);
    let part = |delay, span| phase(elapsed, delay, span);
    let (scale, turn) = star_pose(part(0.12, 0.5), lit, burst);
    let star = |name: &str, alpha: f32| {
        (alpha > 0.).then(|| {
            let tint = if compact && name == "StarIcon" {
                theme::mix(p.muted, p.io, lit)
            } else {
                p.io
            };
            let star = icon(name, tint.opacity(alpha))
                .size(px(diameter))
                .absolute()
                .top(px((frame - diameter) * 0.5))
                .left(px((frame - diameter) * 0.5));
            // At rest it is drawn as it is, on whole pixels.
            if (scale - 1.).abs() < 0.001 && turn.abs() < 0.001 {
                star
            } else {
                star.transform(
                    Transformation::scale(size(scale, scale)).with_rotation(radians(turn)),
                )
            }
        })
    };

    let sparks = SPARKS.iter().filter_map(|(direction, late)| {
        let flight = phase(elapsed, *late, FLIGHT);
        let (distance, alpha) = spark(flight)?;
        let distance = if compact { distance * 0.78 } else { distance };
        const SIZE: f32 = 7.;
        Some(
            icon("StarFilledIcon", p.io.opacity(alpha))
                .size(px(SIZE))
                .absolute()
                .left(px(frame * 0.5 + distance * direction.cos() - SIZE / 2.))
                .top(px(frame * 0.5 + distance * direction.sin() - SIZE / 2.))
                .transform(Transformation::rotate(radians(flight * 1.4))),
        )
    });
    div()
        .relative()
        .size(px(frame))
        .flex_shrink_0()
        .rounded(crate::design::radius::LARGE)
        .bg(if compact {
            transparent_black()
        } else {
            theme::mix(surface, p.io, 0.14 + 0.12 * lit)
        })
        .children(star("StarIcon", 1. - lit))
        .children(star("StarFilledIcon", lit))
        .children(sparks)
}
#[cfg(test)]
mod tests {
    use super::{phase, spark, star_pose};
    #[test]
    fn a_one_shot_waits_for_its_delay_and_ends_after_its_span() {
        assert_eq!(phase(0., 0.1, 0.3), 0.);
        assert_eq!(phase(0.1, 0.1, 0.3), 0.);
        assert!((phase(0.25, 0.1, 0.3) - 0.5).abs() < 1e-6);
        assert_eq!(phase(0.4, 0.1, 0.3), 1.);
        assert_eq!(phase(9., 0.1, 0.3), 1.);
    }

    #[test]
    fn the_star_rests_untransformed_whether_lit_or_not() {
        // Drawn on whole pixels at rest: exactly its size and upright.
        for lit in [0., 1.] {
            for burst in [0., 1.] {
                let (scale, turn) = star_pose(1., lit, burst);
                assert!((scale - 1.).abs() < 1e-6);
                assert_eq!(turn, 0.);
            }
        }
        // It comes in small and turned, passes its size and swells when pressed.
        let (scale, turn) = star_pose(0., 0., 0.);
        assert!(scale < 0.5 && turn < -1.);
        assert!((0..100).any(|step| star_pose(step as f32 / 100., 0., 0.).0 > 1.02));
        assert!(star_pose(1., 1., 0.5).0 > 1.2);
        assert!(star_pose(1., 0.5, 0.).0 > 1.1);
    }

    #[test]
    fn a_small_star_is_drawn_only_while_it_flies() {
        assert!(spark(0.).is_none());
        assert!(spark(1.).is_none());
        let (near, _) = spark(0.05).unwrap();
        let (far, _) = spark(0.95).unwrap();
        assert!(near < far && far <= 28.);
        let (_, visible) = spark(0.5).unwrap();
        assert!(visible > 0.99);
    }
}
