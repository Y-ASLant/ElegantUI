use crate::{Surface, Tone};
use gpui_kit::{Context, Div, ParentElement, Styled, TestAppContext, Window, div, point, px};

type View = Surface<usize>;
fn controls(ui: &mut View, _: &mut Window, cx: &mut Context<View>) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_start()
        .child(
            ui.btn("add", "Add", None, Tone::Plain)
                .on_click(cx.listener(|ui, _, _, cx| {
                    *ui.model_mut() += 1;
                    cx.notify()
                })),
        )
        .child(ui.select(
            "pick",
            "Pick",
            vec!["One".into(), "Two".into(), "Three".into()],
            Some(*ui.model()),
            false,
            |ui, i, _, _| *ui.model_mut() = i,
            cx,
        ))
}

#[test]
fn button_click_updates_the_application_model() {
    let mut cx = TestAppContext::single();
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|_, cx| Surface::new(0, cx, controls));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    cx.simulate_click(point(px(14.), px(16.)), Default::default());
    cx.update(|_, cx| assert_eq!(*view.read(cx).model(), 1));
}
#[test]
fn escape_dismisses_without_committing_then_enter_selects() {
    let mut cx = TestAppContext::single();
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|_, cx| Surface::new(0, cx, controls));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    cx.simulate_click(point(px(12.), px(48.)), Default::default());
    cx.update(|w, cx| assert!(view.read(cx).select_in(w)));
    cx.simulate_keystrokes("down escape");
    cx.update(|w, cx| {
        assert!(!view.read(cx).select_in(w));
        assert_eq!(*view.read(cx).model(), 0);
    });
    cx.simulate_click(point(px(12.), px(48.)), Default::default());
    cx.simulate_keystrokes("end enter");
    cx.update(|_, cx| assert_eq!(*view.read(cx).model(), 2));
}

#[test]
fn disabled_switch_ignores_input_and_enabled_switch_commits_once() {
    let mut cx = TestAppContext::single();
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|_, cx| {
        Surface::new(0, cx, |ui: &mut View, w, cx| {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_start()
                .children([true, false].map(|disabled| {
                    ui.switch(
                        if disabled { "off" } else { "on" },
                        "Switch",
                        false,
                        disabled,
                        |ui, _, _, _| *ui.model_mut() += 1,
                        w,
                        cx,
                    )
                }))
        })
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    cx.simulate_click(point(px(12.), px(10.)), Default::default());
    cx.update(|_, cx| assert_eq!(*view.read(cx).model(), 0));
    cx.simulate_click(point(px(12.), px(30.)), Default::default());
    cx.update(|_, cx| assert_eq!(*view.read(cx).model(), 1));
}

fn grid(cx: &mut Context<crate::grid::Grid>) -> crate::grid::Grid {
    use crate::table::{CellValue, Column, Row};
    let columns = vec![
        Column::new("name", "Name", px(120.)),
        Column::new("size", "Size", px(90.)),
    ];
    let rows = ["A", "B", "C", "D"].map(|name| Row::new(name, name).cell(CellValue::new("1", 1.)));
    crate::grid::Grid::new(columns, rows.to_vec(), cx)
}
#[test]
fn dragging_a_column_edge_reaches_beyond_the_initial_header() {
    use gpui_kit::MouseButton;
    let mut app = TestAppContext::single();
    app.update(crate::init);
    let (grid, cx) = app.add_window_view(|_, cx| grid(cx));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let at = |x| point(px(x), px(16.));
    cx.simulate_mouse_move(at(115.), None, Default::default());
    cx.simulate_mouse_down(at(115.), MouseButton::Left, Default::default());
    cx.simulate_mouse_move(at(155.), MouseButton::Left, Default::default());
    cx.simulate_mouse_up(at(155.), MouseButton::Left, Default::default());
    cx.update(|w, cx| {
        assert_eq!(grid.read(cx).column_width(0), Some(px(160.)));
        w.draw(cx).clear(cx);
    });
    cx.simulate_event(gpui_kit::MouseDownEvent {
        button: MouseButton::Left,
        position: at(155.),
        modifiers: Default::default(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_mouse_up(at(155.), MouseButton::Left, Default::default());
    cx.update(|_, cx| assert_eq!(grid.read(cx).column_width(0), Some(px(120.))));
}
#[test]
fn grid_range_selection_and_filtering_use_visible_order() {
    use gpui_kit::Modifiers;
    let mut app = TestAppContext::single();
    app.update(crate::init);
    let (grid, cx) = app.add_window_view(|_, cx| grid(cx));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    cx.simulate_click(point(px(28.), px(49.)), Default::default());
    cx.simulate_click(
        point(px(28.), px(109.)),
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    cx.update(|_, cx| {
        assert_eq!(grid.read(cx).selected(), ["A", "B", "C"]);
        grid.update(cx, |g, cx| g.set_filter(0, "B", cx));
        assert_eq!(grid.read(cx).visible_rows().count(), 1);
        assert_eq!(grid.read(cx).export_tsv(false), "Name\tSize\r\nB\t1");
    });
}
#[test]
fn menu_opens_a_submenu_and_commits_with_keys() {
    use crate::menu::MenuItem;
    let mut app = TestAppContext::single();
    app.update(crate::init);
    let (view, cx) = app.add_window_view(|_, cx| Surface::new(0, cx, controls));
    cx.update(|w, cx| {
        view.update(cx, |s, cx| {
            s.show_menu(
                point(px(10.), px(10.)),
                vec![
                    MenuItem::new("root", "Open")
                        .submenu(vec![MenuItem::new("a", "A"), MenuItem::new("b", "B")]),
                ],
                w,
                cx,
                |s, key, _, _| *s.model_mut() = usize::from(key == "b"),
            )
        });
        w.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("right down enter");
    cx.update(|_, cx| {
        assert!(!view.read(cx).menu_open());
        assert_eq!(*view.read(cx).model(), 1);
    });
}

#[test]
fn submenu_tabs_follow_the_keyboard_and_skip_unavailable_items() {
    use crate::menu::{MenuItem, MenuPage};
    let mut app = TestAppContext::single();
    app.update(crate::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|_, cx| Surface::new(0, cx, controls));
    cx.update(|w, cx| {
        view.update(cx, |ui, cx| {
            ui.show_menu(
                point(px(10.), px(10.)),
                vec![
                    MenuItem::new("view", "View")
                        .page(MenuPage::new("Layout", vec![MenuItem::new("list", "List")]))
                        .page(MenuPage::new(
                            "Sort",
                            vec![
                                MenuItem::new("size", "Size").disabled(true),
                                MenuItem::new("name", "Name"),
                                MenuItem::new("time", "Time"),
                            ],
                        )),
                ],
                w,
                cx,
                |ui, key, _, _| *ui.model_mut() = usize::from(key == "name"),
            )
        });
        w.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("right right down up down enter");
    cx.update(|_, cx| {
        assert_eq!(*view.read(cx).model(), 1);
        assert!(!view.read(cx).menu_open());
    });
}

#[test]
fn reduced_motion_does_not_keep_a_dismissed_toast_hitbox() {
    let mut app = TestAppContext::single();
    app.update(crate::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|_, cx| Surface::new(0, cx, controls));
    cx.update(|w, cx| {
        view.update(cx, |ui, cx| {
            let id = ui.toast_titled(crate::ToastKind::Info, None, "Hello", 5000, vec![]);
            ui.dismiss_toast(id);
            cx.notify();
        });
        w.draw(cx).clear(cx);
        assert!(view.read(cx).overlay.toasts.is_empty());
        assert!(view.read(cx).overlay.wake.is_none());
    });
}

#[test]
fn caption_and_short_notifications_share_their_content_centerline() {
    use gpui_kit::InteractiveElement as _;
    let mut app = TestAppContext::single();
    app.update(crate::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|_, cx| {
        Surface::new(0usize, cx, |_, w, cx| {
            div().size_full().child(
                crate::caption::title_row(
                    div().size_full().flex().items_center().child(
                        div()
                            .debug_selector(|| "caption-content".into())
                            .size(px(32.)),
                    ),
                    w,
                    cx,
                )
                .debug_selector(|| "caption-row".into()),
            )
        })
    });
    let id = cx.update(|w, cx| {
        let id = view.update(cx, |ui, cx| {
            let id = ui.toast_titled(crate::ToastKind::Success, None, "引导完成", 5000, vec![]);
            cx.notify();
            id
        });
        w.draw(cx).clear(cx);
        id
    });
    let button_y = cx.debug_bounds("caption-content").unwrap().center().y;
    assert_eq!(button_y, cx.debug_bounds("caption-row").unwrap().center().y);
    for name in ["caption-minimize", "caption-maximize", "caption-close"] {
        // Only Windows delegates native caption hit areas to this row.
        let button = cx.debug_bounds(name);
        if cfg!(windows) {
            let button = button.expect(name);
            assert_eq!(button.size.width, px(46.));
            assert_eq!(button.center().y, button_y, "{name}");
        } else {
            assert!(button.is_none(), "unexpected Windows caption area {name}");
        }
    }
    assert_eq!(id, 1);
    let center = cx.debug_bounds("toast-1").unwrap().center().y;
    for part in ["toast-glyph-1", "toast-body-1", "toast-close-1"] {
        let b = cx.debug_bounds(part).expect(part);
        assert!(
            (f32::from(b.center().y - center)).abs() <= 0.5,
            "toast {part}: {b:?}"
        );
    }
}
