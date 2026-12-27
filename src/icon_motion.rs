// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Icons that move: a control's icon plays one short motion when the pointer
//! comes onto the control, and comes in anew when the control swaps it for
//! another (pause for play).
//!
//! An icon is one rasterized sprite, so a motion is a transform of the whole
//! icon: a turn, a swing, a nudge, a swell or a squash. Every motion ends on
//! the icon exactly as it rests, drawn untransformed on whole pixels, and
//! none repeats. Under reduced motion nothing starts.
use super::*;
use std::f32::consts::PI;

/// What an icon does when its control is pointed at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Turns from this many degrees back to its place. The icon looks the
    /// same at the start: a whole turn, or one of its own symmetries.
    Spin(f32),
    /// Swings this many degrees and back.
    Swing(f32),
    /// Moves this far (px) and back.
    Nudge(f32, f32),
    /// Swells a little and settles.
    Pop,
    /// Closes and opens, as an eye.
    Blink,
    /// Comes in for the icon it replaced.
    Enter,
}

/// How an icon is drawn at one moment of its motion.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Pose {
    pub scale: (f32, f32),
    /// Clockwise, in radians.
    pub turn: f32,
    pub shift: (f32, f32),
    pub alpha: f32,
}

impl Pose {
    const REST: Pose = Pose {
        scale: (1., 1.),
        turn: 0.,
        shift: (0., 0.),
        alpha: 1.,
    };
}

/// Out quickly and back at leisure: 0 at both ends, 1 a fifth of the way in.
fn there_and_back(t: f32) -> f32 {
    (PI * theme::ease_enter(t)).sin()
}

impl Motion {
    /// The motion of a product icon. Icons with a direction follow it, those
    /// that turn in real life turn, and the rest swell.
    pub fn of(name: &str) -> Self {
        match name {
            // The gear has six teeth: a sixth of a turn brings it onto itself.
            "SettingsIcon" => Self::Spin(-60.),
            // The crosshair has four arms: a quarter turn brings it onto itself.
            "CrosshairIcon" => Self::Spin(90.),
            "RefreshIcon" | "RestartIcon" => Self::Spin(-360.),
            "ResetIcon" => Self::Spin(360.),
            "HistoryIcon" | "DataIcon" => Self::Swing(-40.),
            "ThemeIcon" => Self::Swing(180.),
            "PinIcon" | "PinFilledIcon" | "UnpinIcon" => Self::Swing(-18.),
            "TimerIcon" | "SparkleIcon" | "MotionIcon" => Self::Swing(18.),
            "ServicesIcon" => Self::Swing(12.),
            "TrashIcon" => Self::Swing(-10.),
            "UpdateIcon" | "DownloadIcon" | "TrayIcon" | "SortDescendingIcon" | "ChevronDown" => {
                Self::Nudge(0., 2.)
            }
            "UploadIcon" | "SortAscendingIcon" | "ChevronUp" | "TransferIcon" => {
                Self::Nudge(0., -2.)
            }
            "ExternalIcon" | "ExternalLinkIcon" => Self::Nudge(1.5, -1.5),
            "GoToIcon" | "ArrowRightIcon" | "LatestIcon" | "ChevronRight" | "RunTaskIcon" => {
                Self::Nudge(2., 0.)
            }
            "KeyboardIcon" => Self::Nudge(0., 1.),
            "EyeIcon" | "EyeOffIcon" => Self::Blink,
            _ => Self::Pop,
        }
    }

    pub fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Spin(degrees) if degrees.abs() >= 180. => 620,
            Self::Spin(_) => 420,
            Self::Swing(_) => 460,
            Self::Nudge(..) => 420,
            Self::Pop => 320,
            Self::Blink => 240,
            Self::Enter => 260,
        })
    }

    /// How far (0 to 1) a play of this motion begun at `since` is at `now`;
    /// `None` without a play and once it is over. A play runs its course
    /// once: a control drawn anew afterwards (another page and back, a
    /// dialog opened again) shows its icon at rest.
    pub fn played(self, since: Option<Instant>, now: Instant) -> Option<f32> {
        let t = crate::motion::elapsed(now.saturating_duration_since(since?)).as_secs_f32()
            / self.duration().as_secs_f32();
        (t < 1.).then_some(t)
    }

    /// The icon `t` (0 to 1) into the motion; at rest once it is over.
    pub fn pose(self, t: f32) -> Pose {
        if t >= 1. {
            return Pose::REST;
        }
        let t = t.max(0.);
        match self {
            Self::Spin(degrees) => Pose {
                turn: degrees.to_radians() * (1. - theme::ease_move(t)),
                ..Pose::REST
            },
            Self::Swing(degrees) => Pose {
                turn: degrees.to_radians() * there_and_back(t),
                ..Pose::REST
            },
            Self::Nudge(x, y) => {
                let far = there_and_back(t);
                Pose {
                    shift: (x * far, y * far),
                    ..Pose::REST
                }
            }
            Self::Pop => {
                let scale = 1. + 0.14 * there_and_back(t);
                Pose {
                    scale: (scale, scale),
                    ..Pose::REST
                }
            }
            Self::Blink => Pose {
                scale: (1., 1. - 0.82 * (PI * t).sin()),
                ..Pose::REST
            },
            Self::Enter => {
                // Passes its size a little before it settles.
                let scale = 0.6 + 0.4 * theme::bezier(0.34, 1.56, 0.64, 1., t);
                Pose {
                    scale: (scale, scale),
                    alpha: theme::ease_out((t / 0.5).min(1.)),
                    ..Pose::REST
                }
            }
        }
    }
}

/// Each mounted control shares its playback with its full hit-area hover listener.
#[derive(Default)]
struct Play {
    name: Option<SharedString>,
    since: Option<Instant>,
    entered: bool,
    pressed: bool,
    released: Option<Instant>,
}

impl Play {
    fn hover(&mut self, now: Instant) {
        self.since = Some(now);
        self.entered = false;
    }

    fn sample(&mut self, name: &SharedString, now: Instant, still: bool) -> Option<Pose> {
        if self.name.as_ref() != Some(name) {
            self.entered = self.name.replace(name.clone()).is_some();
            self.since = self.entered.then_some(now);
        }
        if still {
            self.since = None;
            self.pressed = false;
            self.released = None;
        }
        let motion = if self.entered {
            Motion::Enter
        } else {
            Motion::of(name)
        };
        let progress = motion.played(self.since, now);
        if progress.is_none() {
            self.since = None;
        }
        let mut pose = progress.map(|t| motion.pose(t)).unwrap_or(Pose::REST);
        let press = if self.pressed {
            1.
        } else if let Some(at) = self.released {
            let t = crate::motion::elapsed(now.saturating_duration_since(at)).as_secs_f32()
                / crate::design::timing::CONTROL.as_secs_f32();
            if t >= 1. {
                self.released = None;
                0.
            } else {
                1. - theme::ease_enter(t)
            }
        } else {
            0.
        };
        pose.shift.1 += press;
        (progress.is_some() || press > 0.).then_some(pose)
    }
}

type Playback = Rc<RefCell<Play>>;
type Binding = Rc<std::cell::OnceCell<Playback>>;

fn playback(w: &mut Window, cx: &mut App) -> Playback {
    w.use_keyed_state("action-glyph", cx, |_, _| Playback::default())
        .read(cx)
        .clone()
}

// The artwork and forward travel mirror each other. GPUI Kit exposes
// the application's direction through LayoutDirection instead of a free function.
fn oriented(name: &str, rtl: bool) -> (&str, f32) {
    match name {
        "GoToIcon" | "ArrowRightIcon" if rtl => ("ArrowLeftIcon", -1.),
        "ChevronRight" if rtl => ("ChevronLeft", -1.),
        "ChevronLeft" if rtl => ("ChevronRight", 1.),
        "PanelIcon" if rtl => ("NavSideIcon", 1.),
        "PanelAutoIcon" if rtl => ("PanelAutoLeftIcon", 1.),
        _ => (name, 1.),
    }
}

#[derive(IntoElement)]
struct Glyph {
    name: SharedString,
    color: Option<Hsla>,
    side: Option<Pixels>,
    shared: Binding,
    still: bool,
}

impl RenderOnce for Glyph {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let (name, direction) = oriented(&self.name, base::LayoutDirection::global(cx).is_rtl());
        let mut glyph = match self.color {
            Some(ink) => icon(name, ink),
            None => theme::glyph(name),
        };
        if let Some(side) = self.side {
            glyph = glyph.size(side);
        }
        if self.still && self.shared.get().is_none() {
            return glyph;
        }
        let state = self.shared.get_or_init(|| playback(w, cx));
        let mut play = state.borrow_mut();
        let pose = play.sample(
            &self.name,
            cx.background_executor().now(),
            self.still || !crate::motion::Preferences::icons_enabled(cx),
        );
        let Some(pose) = pose else { return glyph };
        if !play.pressed || play.since.is_some() {
            crate::motion::request_frame(w, cx);
        }
        if pose != Pose::REST {
            glyph = glyph.transform(
                Transformation::scale(size(pose.scale.0, pose.scale.1))
                    .with_rotation(radians(pose.turn))
                    .with_translation(point(px(pose.shift.0 * direction), px(pose.shift.1))),
            );
            if let Some(color) = self.color.filter(|_| pose.alpha < 1.) {
                glyph = glyph.text_color(color.opacity(pose.alpha));
            }
        }
        glyph
    }
}

fn probe(play: Binding) -> Stateful<Div> {
    let down = play.clone();
    let up = play.clone();
    div()
        .id("icon-probe")
        .absolute()
        .inset_0()
        .hover(|s| s)
        .debug_selector(|| "action-icon".into())
        .on_hover(move |hovered, window, cx| {
            let Some(play) = play.get() else { return };
            if *hovered && crate::motion::Preferences::icons_enabled(cx) {
                play.borrow_mut().hover(cx.background_executor().now());
                window.refresh();
            } else if !*hovered && play.borrow().pressed {
                play.borrow_mut().pressed = false;
                window.refresh();
            }
        })
        .capture_any_mouse_down(move |event, w, cx| {
            if event.button == MouseButton::Left && crate::motion::Preferences::icons_enabled(cx) {
                let Some(down) = down.get() else { return };
                let mut play = down.borrow_mut();
                play.pressed = true;
                play.released = None;
                w.refresh();
            }
        })
        .capture_any_mouse_up(move |event, w, cx| {
            let Some(up) = up.get() else { return };
            if event.button == MouseButton::Left && up.borrow().pressed {
                let mut play = up.borrow_mut();
                play.pressed = false;
                play.released = (crate::motion::Preferences::icons_enabled(cx))
                    .then(|| cx.background_executor().now());
                w.refresh();
            }
        })
}

/// Add a glyph and its hover listener to a positioned, keyed host. Keeping
/// them as siblings lets the label and padding trigger the same play.
pub(crate) fn action_icon<P: ParentElement>(
    parent: P,
    name: impl Into<SharedString>,
    color: Hsla,
    side: Pixels,
    enabled: bool,
) -> P {
    let shared = Binding::default();
    let parent = parent.child(Glyph {
        name: name.into(),
        color: Some(color),
        side: Some(side),
        shared: shared.clone(),
        still: !enabled,
    });
    if enabled {
        parent.child(probe(shared))
    } else {
        parent
    }
}

/// Explicitly paired Surface icons may have their probe on another element.
#[derive(Default)]
pub struct IconMotions {
    plays: RefCell<HashMap<SharedString, Binding>>,
    still: Cell<bool>,
}

impl IconMotions {
    pub fn set_still(&self, still: bool) {
        self.still.set(still);
    }

    fn play(&self, control: &SharedString) -> Binding {
        let mut all = self.plays.borrow_mut();
        if all.len() > 512 && !all.contains_key(control) {
            all.clear();
        }
        all.entry(control.clone()).or_default().clone()
    }

    pub fn moving_icon(
        &self,
        control: &SharedString,
        name: &str,
        color: Option<Hsla>,
        side: Option<Pixels>,
    ) -> AnyElement {
        Glyph {
            name: name.to_owned().into(),
            color,
            side,
            shared: self.play(control),
            still: self.still.get(),
        }
        .into_any_element()
    }

    pub fn icon_probe(&self, control: &SharedString) -> Stateful<Div> {
        probe(self.play(control))
    }
}

impl<T: 'static> Surface<T> {
    pub fn moving_icon(
        &self,
        control: &SharedString,
        name: &str,
        color: Option<Hsla>,
        side: Option<Pixels>,
    ) -> AnyElement {
        self.nav
            .icon_motions
            .moving_icon(control, name, color, side)
    }
    pub fn icon_probe(&self, control: &SharedString) -> Stateful<Div> {
        self.nav.icon_motions.icon_probe(control)
    }
}

#[cfg(test)]
mod tests {
    use super::{Motion, Play, Pose, there_and_back};
    use std::time::{Duration, Instant};

    #[test]
    fn forward_motion_follows_the_layout_direction() {
        for name in ["GoToIcon", "ArrowRightIcon", "ChevronRight"] {
            let x = Motion::of(name).pose(0.2).shift.0;
            assert!(x > 0.);
            assert_eq!(super::oriented(name, false), (name, 1.));
            assert!(x * super::oriented(name, true).1 < 0.);
        }
        assert_eq!(super::oriented("ChevronRight", true).0, "ChevronLeft");
        assert_eq!(super::oriented("RefreshIcon", true), ("RefreshIcon", 1.));
    }

    #[test]
    fn press_and_swap_preserve_hover_and_cancel_cleanly() {
        let mut state = Play::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let eye = "EyeIcon".into();
        let off = "EyeOffIcon".into();
        assert_eq!(state.sample(&eye, start, false), None);
        state.hover(start);
        let blink = state.sample(&eye, at(60), false).unwrap();
        assert!(blink.scale.1 < 1.);
        state.pressed = true;
        assert_eq!(state.sample(&eye, at(60), false).unwrap().shift.1, 1.);
        state.pressed = false;
        state.released = Some(at(70));
        let entered = state.sample(&off, at(80), false).unwrap();
        assert!(entered.alpha < 0.01 && entered.shift.1 > 0.);
        assert!(state.sample(&off, at(170), false).unwrap().alpha > entered.alpha);
        assert_eq!(state.sample(&off, at(350), false), None);
        state.hover(at(400));
        assert_eq!(state.sample(&eye, at(420), true), None);
        assert_eq!(state.sample(&eye, at(425), false), None);
    }

    #[test]
    fn a_play_runs_once_whenever_its_icon_is_drawn_again() {
        let since = Instant::now();
        let at = |ms: u64| since + Duration::from_millis(ms);
        let motion = Motion::Spin(-60.);
        // Never set moving: at rest.
        assert_eq!(motion.played(None, at(0)), None);
        // Partway through, by the play's own clock.
        let t = motion.played(Some(since), at(210)).unwrap();
        assert!((t - 0.5).abs() < 1e-3, "{t}");
        // Drawn again after the play is over (another page and back, a
        // dialog opened again): at rest rather than playing anew.
        assert_eq!(motion.played(Some(since), since + motion.duration()), None);
        assert_eq!(motion.played(Some(since), at(60_000)), None);
        // Drawn a moment before the play's stamp: at its start.
        assert_eq!(motion.played(Some(at(5)), since), Some(0.));
    }

    fn at_rest(pose: Pose) -> bool {
        (pose.scale.0 - 1.).abs() < 1e-4
            && (pose.scale.1 - 1.).abs() < 1e-4
            && pose.turn.abs() < 1e-4
            && pose.shift.0.abs() < 1e-4
            && pose.shift.1.abs() < 1e-4
            && pose.alpha > 0.9999
    }

    const ALL: [Motion; 8] = [
        Motion::Spin(-60.),
        Motion::Spin(360.),
        Motion::Swing(-18.),
        Motion::Nudge(2., 0.),
        Motion::Nudge(1.5, -1.5),
        Motion::Pop,
        Motion::Blink,
        Motion::Enter,
    ];

    #[test]
    fn every_motion_ends_on_the_icon_at_rest() {
        for motion in ALL {
            assert_eq!(motion.pose(1.), Pose::REST, "{motion:?}");
            assert_eq!(motion.pose(1.5), Pose::REST, "{motion:?}");
            assert!(motion.duration().as_millis() <= 700, "{motion:?}");
            // Close to rest just before the end: nothing jumps on the last frame.
            let last = motion.pose(0.995);
            assert!((last.scale.0 - 1.).abs() < 0.02, "{motion:?}");
            assert!((last.scale.1 - 1.).abs() < 0.02, "{motion:?}");
            assert!(last.turn.abs() < 0.03, "{motion:?}");
            assert!(
                last.shift.0.abs() < 0.1 && last.shift.1.abs() < 0.1,
                "{motion:?}"
            );
            assert!(last.alpha > 0.99, "{motion:?}");
        }
    }

    #[test]
    fn motions_that_go_and_return_start_at_rest_too() {
        assert!(there_and_back(0.).abs() < 1e-5);
        assert!(there_and_back(0.2) > 0.9);
        for motion in [
            Motion::Swing(-18.),
            Motion::Nudge(2., 0.),
            Motion::Pop,
            Motion::Blink,
        ] {
            assert!(at_rest(motion.pose(0.)), "{motion:?}");
        }
        // A nudge goes where it points and no further.
        let far = (0..=100)
            .map(|step| Motion::Nudge(2., -1.).pose(step as f32 / 100.).shift)
            .fold((0f32, 0f32), |far, at| (far.0.max(at.0), far.1.min(at.1)));
        assert!(far.0 > 1.9 && far.0 <= 2.);
        assert!(far.1 < -0.95 && far.1 >= -1.);
    }

    #[test]
    fn a_spin_starts_on_a_symmetry_of_the_icon_and_turns_one_way() {
        // The gear turns clockwise through a sixth of a turn.
        let start = Motion::Spin(-60.).pose(0.).turn;
        assert!((start + std::f32::consts::FRAC_PI_3).abs() < 1e-4);
        let mut last = start;
        for step in 1..=100 {
            let turn = Motion::Spin(-60.).pose(step as f32 / 100.).turn;
            assert!(turn >= last - 1e-4);
            last = turn;
        }
        assert!(Motion::Spin(360.).pose(0.).turn > 6.2);
    }

    #[test]
    fn icons_get_the_motion_their_shape_asks_for() {
        assert_eq!(Motion::of("SettingsIcon"), Motion::Spin(-60.));
        assert_eq!(Motion::of("CrosshairIcon"), Motion::Spin(90.));
        assert_eq!(Motion::of("RestartIcon"), Motion::of("RefreshIcon"));
        assert_eq!(Motion::of("EyeOffIcon"), Motion::Blink);
        assert_eq!(Motion::of("UpdateIcon"), Motion::Nudge(0., 2.));
        assert_eq!(Motion::of("ProcessesIcon"), Motion::Pop);
        assert_eq!(Motion::of("NoSuchIcon"), Motion::Pop);
        // An icon coming in grows from small and faint.
        let coming = Motion::Enter.pose(0.);
        assert!(coming.scale.0 < 0.7 && coming.alpha < 0.1);
    }
}
