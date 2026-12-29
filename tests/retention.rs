//! Exercise actual window-owned watches, futures and virtualized content.
//! Keep the event source alive after the window closes to catch stale subscriptions.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;
use kit::{Task, TestAppContext, VisualTestContext, size};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Surface {
    popup_open: bool,
    time: Entity<TimeFieldState>,
    calls: Rc<Cell<usize>>,
    sizes: Rc<Vec<kit::Size<kit::Pixels>>>,
    scroll: VirtualListScrollHandle,
    _refresh: Task<()>,
}

impl Render for Surface {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let calls = self.calls.clone();
        let list = VirtualList::new(
            "records",
            cx.entity(),
            self.sizes.clone(),
            |_, index, _, _| div().h(px(24.)).child(index.to_string()),
        )
        .track_scroll(&self.scroll);
        div()
            .flex()
            .flex_col()
            .w(px(320.))
            .child(
                Select::new("formats")
                    .item("a", "First")
                    .item("b", "Second")
                    .on_open_change(cx.listener(|s, open: &bool, _, _| s.popup_open = *open)),
            )
            .child(TimeField::new(&self.time).on_change(move |_, _, _| calls.set(calls.get() + 1)))
            .child(div().h(px(144.)).child(list))
    }
}

fn cycle(app: &mut TestAppContext) {
    let calls = Rc::new(Cell::new(0usize));
    let completed = Rc::new(Cell::new(false));
    let job = Rc::new(());
    let pending = Rc::downgrade(&job);
    let mut saved = None;
    let handle = app.open_window(size(px(680.), px(420.)), |w, cx| {
        let view = cx.new(|cx| {
            let time = cx.new(|cx| TimeFieldState::new(w, cx));
            let sizes = Rc::new(vec![size(px(0.), px(24.)); 10_000]);
            saved = Some((cx.weak_entity(), time.clone(), Rc::downgrade(&sizes)));
            let timer = cx.background_executor().timer(Duration::from_secs(1));
            let fired = completed.clone();
            let refresh = cx.spawn(async move |_, _| {
                timer.await;
                fired.set(true);
                drop(job);
            });
            Surface {
                popup_open: false,
                time,
                calls: calls.clone(),
                sizes,
                scroll: VirtualListScrollHandle::new(),
                _refresh: refresh,
            }
        });
        kit::base::Root::new(view, w, cx)
    });
    // Do not use add_window_view here: it retains its test context until app quit.
    let mut cx = VisualTestContext::from_window(*handle, app);
    let (owner, source, rows) = saved.unwrap();
    let publish = |app: &mut TestAppContext| {
        app.update(|cx| {
            source.update(cx, |s, cx| cx.emit(TimeFieldEvent::Change(s.time())));
        })
    };
    cx.run_until_parked();
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        owner.upgrade().unwrap().read(cx).scroll.scroll_to_bottom();
        w.refresh();
        w.draw(cx).clear(cx);
    });
    publish(app);
    assert_eq!(calls.get(), 1);
    let pos = kit::point(px(16.), px(16.));
    cx.simulate_click(pos, Default::default());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    cx.update(|_, cx| assert!(owner.upgrade().unwrap().read(cx).popup_open));
    assert!(pending.upgrade().is_some());
    cx.update(|w, _| w.remove_window());
    app.run_until_parked();
    assert!(owner.upgrade().is_none());
    assert!(rows.upgrade().is_none());
    assert!(pending.upgrade().is_none(), "refresh survived its owner");
    publish(app);
    cx.executor().advance_clock(Duration::from_secs(2));
    app.run_until_parked();
    assert!(!completed.get(), "closed window fired its timer");
    assert_eq!(
        calls.get(),
        1,
        "an old callback received an event after close"
    );
    assert_eq!(
        Rc::strong_count(&calls),
        1,
        "stale subscription retained its listener"
    );
}

fn app() -> TestAppContext {
    let app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    app
}

#[test]
fn closing_a_window_cancels_its_work_and_listener() {
    let mut app = app();
    for _ in 0..5 {
        cycle(&mut app);
    }
}

#[test]
#[ignore = "long-running process memory measurement"]
fn window_lifetime_soak() {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let mut app = app();
    let pid = sysinfo::get_current_pid().unwrap();
    let mut sys = System::new();
    let started = Instant::now();
    let rounds = std::env::var("ELEGANT_SOAK_CYCLES").map_or(300_000, |s| {
        s.parse::<usize>().expect("positive cycle count")
    });
    assert!(rounds >= 100);
    for i in 1..=rounds {
        cycle(&mut app);
        if i % 100 == 0 || i == rounds {
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                ProcessRefreshKind::new().with_memory(),
            );
            let process = sys.process(pid).unwrap();
            println!(
                "SOAK cycles={i} elapsed_ms={} rss_bytes={} virtual_bytes={}",
                started.elapsed().as_millis(),
                process.memory(),
                process.virtual_memory()
            );
        }
    }
}
