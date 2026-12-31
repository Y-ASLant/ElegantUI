//! Changing data sources must not let an old response replace the live plot.
#![cfg(feature = "ui-tests")]

use elegant_ui::{
    charts::{Prepared, Series, TimePlot},
    flow::Resource,
    kit::{
        Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
        TestAppContext, VisualTestContext, Window, black, div, px,
    },
};

#[derive(Default)]
struct Monitor {
    series: Resource<Series>,
}

impl Render for Monitor {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.series.view(
            || div().debug_selector(|| "idle".into()).into_any_element(),
            || div().debug_selector(|| "loading".into()).into_any_element(),
            || div().debug_selector(|| "empty".into()).into_any_element(),
            |series| {
                div()
                    .debug_selector(|| "plot".into())
                    .w(px(320.))
                    .h(px(100.))
                    .child(TimePlot::new("live", 0.0..3., 100.).line(series.clone()))
                    .into_any_element()
            },
            |error| {
                div()
                    .debug_selector(|| "offline".into())
                    .child(error.clone())
                    .into_any_element()
            },
        )
    }
}

#[test]
fn worker_geometry_can_arrive_in_reverse_order_without_replacing_the_new_source() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|_, _| Monitor::default());
    view.update(cx, |monitor, cx| {
        let samples = |peak| {
            (0..3001)
                .map(|i| {
                    let v = match i {
                        800 => Some(peak),
                        1400..=1800 => None,
                        _ => Some(13.),
                    };
                    (i as f64 / 1000., v)
                })
                .collect::<Vec<_>>()
        };
        let old = monitor.series.begin();
        let slow = Prepared::background(samples(42.), cx);
        let next = monitor.series.begin();
        let fast = Prepared::background(samples(97.), cx);
        cx.spawn(async move |monitor, cx| {
            let latest = fast.await;
            let stale = slow.await;
            monitor
                .update(cx, |m, cx| {
                    assert!(
                        m.series
                            .resolve(next, Ok(Some(Series::prepared(black(), latest))))
                    );
                    assert!(
                        !m.series
                            .resolve(old, Ok(Some(Series::prepared(black(), stale))))
                    );
                    cx.notify();
                })
                .unwrap();
        })
        .detach();
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        let elegant_ui::flow::LoadState::Ready(line) = view.read(cx).series.state() else {
            panic!("worker did not complete");
        };
        assert_eq!(line.value(0.8), Some(97.));
        assert_eq!(line.value(1.6), None);
        assert_eq!(line.value(1.801), Some(13.));
    });
    assert!(cx.debug_bounds("plot").is_some());
}

#[test]
fn switching_sources_rejects_late_errors_and_retries_after_disconnect() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|_, _| Monitor::default());
    fn update<T>(
        view: &Entity<Monitor>,
        cx: &mut VisualTestContext,
        expected: &str,
        change: impl FnOnce(&mut Resource<Series>) -> T,
    ) -> T {
        let result = cx.update(|w, cx| {
            let result = view.update(cx, |monitor, cx| {
                let result = change(&mut monitor.series);
                cx.notify();
                result
            });
            w.refresh();
            w.draw(cx).clear(cx);
            result
        });
        for state in ["idle", "loading", "empty", "plot", "offline"] {
            assert_eq!(
                cx.debug_bounds(state).is_some(),
                state == expected,
                "{state}"
            );
        }
        result
    }
    let samples = || {
        Series::new(
            black(),
            vec![(0., Some(10.)), (1., Some(85.)), (2., Some(20.))],
        )
    };
    let previous = update(&view, cx, "loading", |s| s.begin());
    update(&view, cx, "plot", |s| {
        let current = s.begin();
        assert!(s.resolve(current, Ok(Some(samples()))));
        assert!(!s.resolve(previous, Err("late".into())));
    });
    update(&view, cx, "offline", |s| {
        let current = s.begin();
        assert!(s.resolve(current, Err("offline".into())));
    });
    update(&view, cx, "empty", |s| {
        let current = s.begin();
        assert!(s.resolve(current, Ok(None)));
    });
    update(&view, cx, "plot", |s| {
        let retry = s.begin();
        assert!(s.resolve(retry, Ok(Some(samples()))));
    });
    update(&view, cx, "idle", |s| {
        let in_flight = s.begin();
        s.cancel();
        assert!(in_flight.is_cancelled());
        assert!(!s.resolve(in_flight, Ok(Some(samples()))));
    });
    let closing = update(&view, cx, "loading", |s| s.begin());
    drop(view);
    assert!(!closing.is_cancelled(), "window still owns the monitor");
    cx.update(|w, _| w.remove_window());
    app.run_until_parked();
    assert!(app.windows().is_empty());
    assert!(closing.is_cancelled(), "closed view left a live request");
}
