#![cfg(feature = "ui-tests")]
use elegant_ui::{
    design,
    grid::Grid,
    kit::{self, TestAppContext, px},
    motion::{self, Speed},
    table::{CellValue, Column, Row},
    theme::{self, Density, ThemeColor, ThemeStyle},
};
use std::time::Duration;

fn row(key: &str, n: f64) -> Row {
    Row::new(key.to_string(), key.to_string()).cell(CellValue::new(n.to_string(), n))
}

#[test]
fn sort_reversals_keep_ties_stable_and_discard_obsolete_jobs() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let cols = vec![
        Column::new("name", "Name", px(120.)),
        Column::new("n", "N", px(120.)),
    ];
    let rows = vec![
        row("a", 2.),
        row("b", 1.),
        row("c", 2.),
        row("d", 3.),
        row("e", 1.),
    ];
    let (grid, cx) = app.add_window_view(|_, cx| Grid::new(cols, rows, cx));
    let keys = |g: &Grid| g.visible_rows().map(Row::key).collect::<String>();
    cx.update(|_, cx| {
        grid.update(cx, |g, cx| {
            for expected in ["dacbe", "beacd", "dacbe", "beacd"] {
                g.sort_by(1, cx);
                assert_eq!(keys(g), expected);
            }
            g.sort_by_background(0, cx);
            g.sort_by_background(0, cx);
            assert!(g.is_sorting());
            g.set_filter(0, "b", cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        grid.update(cx, |g, cx| {
            assert!(!g.is_sorting());
            assert_eq!(keys(g), "b");
            g.set_filter(0, "", cx);
            assert_eq!(keys(g), "edcba");
            g.sort_by_background(1, cx);
            g.replace_rows(vec![row("x", 1.), row("y", 2.)], cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(keys(grid.read(cx)), "yx"));
}

#[test]
fn live_style_updates_geometry_color_and_speed_and_resets() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|_, cx| Grid::new(vec![], vec![], cx));
    cx.update(|w, cx| {
        use kit::component::{Size, ThemeMode};
        let mut style = ThemeStyle::default();
        style.radius = 9;
        style.density = Density::Compact;
        style.speed = Speed::Fast;
        style.light.accent = Some(ThemeColor::rgb(91, 38, 186));
        style.apply(ThemeMode::Light, w, cx);
        assert_eq!(
            theme::Palette::current(cx).accent,
            style.light.accent.unwrap().color()
        );
        assert_eq!(design::radius::control(), px(9.));
        assert_eq!(design::control_height(Size::Medium), px(28.));
        assert_eq!(design::control_height(Size::Size(px(42.))), px(42.));
        assert_eq!(
            motion::duration(Duration::from_millis(300)),
            Duration::from_millis(200)
        );
        style.high_contrast = true;
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            style.apply(mode, w, cx);
            let p = theme::Palette::current(cx);
            assert!(theme::contrast_ratio(p.ink, p.background) > 15.);
            assert!(theme::contrast_ratio(p.on_accent, p.accent) >= 4.5);
        }
        ThemeStyle::default().apply(ThemeMode::Light, w, cx);
        assert_eq!(design::radius::control(), px(4.));
    });
}

#[test]
fn grid_keyboard_traversal_has_a_focus_target_and_scrolls_by_viewport() {
    use kit::{Focusable, size};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let rows = (0..100).map(|i| row(&i.to_string(), i as f64)).collect();
    let (grid, cx) = app.add_window_view(|_, cx| Grid::new(vec![], rows, cx));
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(380.), px(260.)));
    cx.update(|w, cx| {
        grid.read(cx).focus_handle(cx).focus(w, cx);
        w.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("home pagedown");
    cx.update(|_, cx| {
        let item: usize = grid.read(cx).selected()[0].parse().unwrap();
        assert!(
            (4..=9).contains(&item),
            "expected a viewport-sized step, got {item}"
        );
    });
    cx.simulate_keystrokes("pageup");
    cx.update(|_, cx| assert_eq!(grid.read(cx).selected(), ["0"]));
    cx.simulate_keystrokes("end");
    cx.update(|_, cx| assert_eq!(grid.read(cx).selected(), ["99"]));
}

#[test]
fn background_tree_projection_and_incremental_patches_keep_the_latest_order() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (grid, cx) = app.add_window_view(|_, cx| {
        Grid::new(
            vec![
                Column::new("a", "A", px(90.)),
                Column::new("v", "V", px(80.)),
            ],
            vec![row("root", 1.), row("other", 2.)],
            cx,
        )
    });
    cx.update(|_, cx| {
        grid.update(cx, |g, cx| {
            g.set_children("root", vec![row("test-a", 9.), row("test-b", 45.)], cx);
            g.sort_by_background(1, cx);
            g.set_filter_background(0, "test", cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        grid.update(cx, |g, cx| {
            assert_eq!(
                g.visible_rows().map(Row::key).collect::<Vec<_>>(),
                ["root", "test-b", "test-a"]
            );
            g.patch_rows([row("new", 100.), row("other", 3.)], &["root".into()], cx);
            g.set_filter_background(0, "", cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(
            grid.read(cx)
                .visible_rows()
                .map(Row::key)
                .collect::<Vec<_>>(),
            ["new", "other"]
        );
        assert!(!grid.read(cx).is_updating());
    });
}
