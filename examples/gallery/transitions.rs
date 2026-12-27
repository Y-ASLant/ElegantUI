//! One clock for the whole incoming view. Scroll, text edits and ordinary
//! rerenders don't remount the preview controls or restart the entrance.
use super::{Category, Section};
use elegant_ui::{motion, theme};
use gpui_kit::{App, Div, Styled, Window, px};
#[cfg(test)]
use std::time::Duration;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Route {
    pub section: Section,
    pub detail: Option<&'static str>,
    pub list: bool,
}

impl Section {
    // Child positions in the scrollable navigation column, including its heading.
    pub(super) fn slot(self) -> usize {
        match self {
            Self::Settings => 4 + Category::ALL.len(),
            Self::All => 0,
            Self::Favorites => 1,
            Self::Icons => 2,
            Self::Group(category) => 4 + Category::ALL.iter().position(|&c| c == category).unwrap(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Travel {
    Startup,
    Section(f32),
    Detail(f32),
    Layout(bool),
}

impl Travel {
    fn between(from: Option<Route>, to: Route) -> Self {
        let Some(from) = from else {
            return Self::Startup;
        };
        if from.section != to.section {
            Self::Section(if to.section.slot() > from.section.slot() {
                1.
            } else {
                -1.
            })
        } else if from.detail != to.detail {
            Self::Detail(if to.detail.is_some() { 1. } else { -1. })
        } else {
            Self::Layout(to.list)
        }
    }
}

#[derive(Default)]
pub(super) struct Entrance {
    route: Option<Route>,
    start: Option<(Instant, Travel)>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Frame {
    travel: Option<Travel>,
    elapsed: f32,
}

const SLIDE_MS: f32 = elegant_ui::design::timing::NAVIGATION.as_millis() as f32;
const STEP_MS: f32 = 28.;
const LAST_ROW: usize = 3;
const FINISH_MS: f32 = SLIDE_MS + STEP_MS * LAST_ROW as f32;

impl Entrance {
    pub(super) fn frame(&mut self, route: Route, enabled: bool, w: &Window, cx: &App) -> Frame {
        let frame = self.sample(
            route,
            cx.background_executor().now(),
            !enabled || cx.reduce_motion(),
        );
        if frame.travel.is_some() {
            motion::request_frame(w, cx);
        }
        frame
    }
    fn sample(&mut self, route: Route, now: Instant, reduce: bool) -> Frame {
        if self.route != Some(route) {
            self.start = Some((now, Travel::between(self.route, route)));
            self.route = Some(route);
        }
        if reduce {
            self.start = None;
        }
        if let Some((start, travel)) = self.start {
            let elapsed =
                motion::elapsed(now.saturating_duration_since(start)).as_secs_f32() * 1000.;
            let deadline = if matches!(travel, Travel::Detail(_)) {
                SLIDE_MS
            } else {
                FINISH_MS
            };
            if elapsed < deadline {
                return Frame {
                    travel: Some(travel),
                    elapsed,
                };
            }
            self.start = None;
        }
        Frame::default()
    }
}
impl Frame {
    pub(super) fn page(self, view: Div) -> Div {
        let Some(travel) = self.travel else {
            return view;
        };
        let progress = theme::ease_enter((self.elapsed / SLIDE_MS).min(1.));
        let shift = 1. - progress;
        match travel {
            Travel::Detail(sign) => view
                .relative()
                .left(px((sign * 32. * shift).round()))
                .opacity(0.44 + 0.56 * progress),
            Travel::Section(sign) => view.relative().top(px((sign * 24. * shift).round())),
            Travel::Startup => view.relative().top(px((12. * shift).round())),
            Travel::Layout(_) => view,
        }
    }
    pub(super) fn row(self, index: usize, row: Div) -> Div {
        let Some(travel) = self.travel else {
            return row;
        };
        if matches!(travel, Travel::Detail(_)) {
            return row;
        }
        let delay = index.min(LAST_ROW) as f32 * STEP_MS;
        let t = ((self.elapsed - delay) / SLIDE_MS).clamp(0., 1.);
        if t >= 1. {
            return row;
        }
        let progress = theme::ease_enter(t);
        let row = row.relative().opacity(0.14 + 0.86 * progress);
        match travel {
            Travel::Layout(true) => row.left(px((28. * (1. - progress)).round())),
            Travel::Section(sign) => row.top(px((sign * 12. * (1. - progress)).round())),
            _ => row.top(px((20. * (1. - progress)).round())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_has_a_deadline_and_does_not_restart_on_redraw() {
        let now = Instant::now();
        let mut anim = Entrance::default();
        let mut route = Route {
            section: Section::All,
            detail: None,
            list: false,
        };
        let mut tick =
            |route, ms, reduce| anim.sample(route, now + Duration::from_millis(ms), reduce);
        assert_eq!(tick(route, 0, false).travel, Some(Travel::Startup));
        assert!(tick(route, 400, false).travel.is_none());
        route.section = Section::Group(Category::Form);
        assert_eq!(tick(route, 410, false).travel, Some(Travel::Section(1.)));
        assert!(tick(route, 510, false).elapsed > 99.);
        route.list = true;
        assert_eq!(tick(route, 540, false).travel, Some(Travel::Layout(true)));
        route.detail = Some("input");
        assert_eq!(tick(route, 560, false).travel, Some(Travel::Detail(1.)));
        route.detail = None;
        assert_eq!(tick(route, 570, false).travel, Some(Travel::Detail(-1.)));
        assert!(tick(route, 600, true).travel.is_none());
        assert!(tick(route, 610, false).travel.is_none());
        route.section = Section::All;
        assert_eq!(tick(route, 650, false).travel, Some(Travel::Section(-1.)));
        assert!(tick(route, 1000, false).travel.is_none());
    }
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn category_motion_moves_the_rows_and_sidebar_until_settled() {
    use gpui_kit::{AppContext, TestAppContext, px, size};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let mut gallery = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| super::gallery(w, cx));
        gallery = Some(view.clone());
        gpui_kit::base::Root::new(view, w, cx)
    });
    let gallery = gallery.unwrap();
    cx.simulate_resize(size(px(1200.), px(808.)));
    let draw = |cx: &mut gpui_kit::VisualTestContext, ms| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        });
    };
    draw(cx, 0);
    draw(cx, 400);
    let first = cx.debug_bounds("nav-mark").unwrap().top();
    cx.update(|w, cx| {
        gallery.update(cx, |ui, cx| {
            super::switch_section(ui, Section::Group(Category::Form), w, cx)
        })
    });
    draw(cx, 0);
    let start = cx.debug_bounds("input").unwrap().top();
    draw(cx, 60);
    let middle = cx.debug_bounds("input").unwrap().top();
    let mark = cx.debug_bounds("nav-mark").unwrap().top();
    draw(cx, 370);
    let end = cx.debug_bounds("input").unwrap().top();
    let last = cx.debug_bounds("nav-mark").unwrap().top();
    assert!(
        start > middle && middle > end,
        "page {start:?} {middle:?} {end:?}"
    );
    assert!(
        first < mark && mark < last,
        "marker {first:?} {mark:?} {last:?}"
    );
    cx.update(|w, cx| {
        cx.set_reduce_motion(true);
        gallery.update(cx, |ui, cx| super::switch_section(ui, Section::All, w, cx));
    });
    draw(cx, 0);
    assert_eq!(cx.debug_bounds("nav-mark").unwrap().top(), first);
    assert_eq!(cx.debug_bounds("button").unwrap().top(), end);
}
