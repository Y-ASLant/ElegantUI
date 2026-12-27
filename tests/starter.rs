#![cfg(feature = "ui-tests")]
#[path = "../examples/workbench.rs"]
pub mod workbench;
use elegant_ui::kit::{AppContext, TestAppContext, base, point, px, size};

#[test]
fn workbench_opens_library_and_edits_properties() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|w, cx| {
        let demo = cx.new(|cx| workbench::Workspace::new(w, cx));
        base::Root::new(demo, w, cx)
    });
    cx.simulate_resize(size(px(880.), px(560.)));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("elegant-grid").is_some());
    cx.simulate_click(point(px(65.), px(64.)), Default::default());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let cell = cx.debug_bounds("edit-cell-0-1").expect("properties");
    cx.simulate_click(cell.center(), Default::default());
    cx.simulate_keystrokes("enter");
    cx.simulate_input("Local");
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("edit-cell-0-1").is_some());
}
