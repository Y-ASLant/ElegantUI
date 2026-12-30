//! One clock for the whole incoming view. Scroll, text edits and ordinary
//! rerenders don't remount the preview controls or restart the entrance.
use super::{Category, Section};
use elegant_ui::{motion, theme};
use gpui_kit::{App, Div, ParentElement, Styled, Window, div};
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

#[derive(Default)]
pub(super) struct Entrance {
    route: Option<Route>,
    start: Option<Instant>,
}

pub(super) struct Frame {
    opacity: f32,
}

impl Entrance {
    pub(super) fn frame(&mut self, route: Route, enabled: bool, w: &Window, cx: &App) -> Frame {
        let frame = self.sample(
            route,
            cx.background_executor().now(),
            !enabled || cx.reduce_motion(),
        );
        if self.start.is_some() {
            motion::request_frame(w, cx);
        }
        frame
    }

    fn sample(&mut self, route: Route, now: Instant, reduce: bool) -> Frame {
        if self.route != Some(route) {
            self.route = Some(route);
            self.start = Some(now);
        }
        if !reduce && let Some(start) = self.start {
            let elapsed = motion::elapsed(now.saturating_duration_since(start));
            let duration = elegant_ui::design::timing::CONTROL;
            if elapsed < duration {
                let progress = theme::ease_enter(elapsed.as_secs_f32() / duration.as_secs_f32());
                return Frame {
                    opacity: 0.6 + 0.4 * progress,
                };
            }
        }
        self.start = None;
        Frame { opacity: 1. }
    }
}

impl Frame {
    // The toolbar stays fully visible. The scroll clip, hit targets and rows
    // occupy their final bounds even on the first frame of a route change.
    pub(super) fn page(self, toolbar: Div, content: Div) -> Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(toolbar)
            .child(content.opacity(self.opacity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn navigation_fades_once_per_route_and_stops_when_motion_is_disabled() {
        let now = Instant::now();
        let mut anim = Entrance::default();
        let mut route = Route {
            section: Section::All,
            detail: None,
            list: false,
        };
        let mut opacity = |route, ms, reduce| {
            anim.sample(route, now + Duration::from_millis(ms), reduce)
                .opacity
        };
        let start = opacity(route, 0, false);
        let middle = opacity(route, 60, false);
        assert!(0. < start && start < middle && middle < 1.);
        assert_eq!(opacity(route, 167, false), 1.);
        route.section = Section::Group(Category::Form);
        assert_eq!(opacity(route, 200, false), start);
        route.list = true;
        assert_eq!(opacity(route, 230, false), start);
        route.detail = Some("input");
        assert_eq!(opacity(route, 260, false), start);
        route.detail = None;
        assert_eq!(opacity(route, 290, false), start);
        assert_eq!(opacity(route, 300, true), 1.);
        assert_eq!(opacity(route, 310, false), 1.);
        route.section = Section::All;
        assert_eq!(opacity(route, 350, true), 1.);
        assert_eq!(opacity(route, 360, false), 1.);
    }
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn navigation_keeps_the_toolbar_and_rows_in_place_while_the_marker_moves() {
    use super::motion_audit::draw;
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
    let positions = |cx: &mut gpui_kit::VisualTestContext, id, ms| {
        draw(cx, ms);
        (
            cx.debug_bounds("page-search").unwrap().top(),
            cx.debug_bounds("gallery-scroll-catalog").unwrap().top(),
            cx.debug_bounds(id).unwrap().origin,
        )
    };
    let startup = positions(cx, "button", 0);
    let settled = positions(cx, "button", 400);
    let first = cx.debug_bounds("nav-mark").unwrap().top();
    cx.update(|w, cx| {
        gallery.update(cx, |ui, cx| {
            super::switch_section(ui, Section::Group(Category::Form), w, cx)
        })
    });
    let start = positions(cx, "switch", 0);
    let middle = positions(cx, "switch", 60);
    let mark = cx.debug_bounds("nav-mark").unwrap().top();
    let end = positions(cx, "switch", 370);
    let last = cx.debug_bounds("nav-mark").unwrap().top();
    cx.update(|w, cx| {
        gallery.update(cx, |ui, cx| super::switch_section(ui, Section::All, w, cx));
    });
    let reverse = positions(cx, "button", 0);
    let returning = positions(cx, "button", 60);
    assert_eq!(
        [startup, start, middle, end, reverse, returning],
        [settled; 6],
        "search, scroll viewport and first card must stay anchored"
    );
    assert!(
        first < mark && mark < last,
        "marker {first:?} {mark:?} {last:?}"
    );
    for list in [true, false] {
        cx.update(|_, cx| gallery.update(cx, |ui, _| super::set_list(ui, list)));
        assert_eq!(positions(cx, "button", 0), settled);
        assert_eq!(positions(cx, "button", 60), settled);
    }
    cx.update(|_, cx| cx.set_reduce_motion(true));
    assert_eq!(positions(cx, "button", 0), settled);
    assert_eq!(cx.debug_bounds("nav-mark").unwrap().top(), first);
}
