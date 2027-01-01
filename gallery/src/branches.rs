//! Go beyond the preview entry point. All events go through GPUI's normal
//! dispatch path, with a fresh window, model and clock for each scenario.
use super::{ENTRIES, View, gallery, motion_audit::draw, open};
use gpui_kit::{
    AppContext, Entity, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, base, point,
    px, size,
};

type Ui = VisualTestContext;
fn demo(id: &str, run: impl FnOnce(&Entity<View>, &mut Ui)) {
    gallery_scenario(id, |view, cx| {
        run(view, cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).model().detail.map(|d| d.id), Some(id)));
        println!("BRANCH {id} completed");
    });
}
fn gallery_scenario(id: &str, run: impl FnOnce(&Entity<View>, &mut Ui)) {
    let entry = ENTRIES.iter().find(|e| e.id == id).expect(id);
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let root = cx.new(|cx| {
            let mut ui = gallery(w, cx);
            open(&mut ui, entry, w, cx);
            ui
        });
        view = Some(root.clone());
        base::Root::new(root, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(size(px(1200.), px(808.)));
    draw(cx, 0);
    draw(cx, 420);
    run(&view, cx);
}
fn center(cx: &mut Ui, selector: &'static str) -> Point<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center()
}
fn click(cx: &mut Ui, id: &'static str) {
    let at = center(cx, id);
    cx.simulate_click(at, Default::default());
    draw(cx, 0);
}
fn key(cx: &mut Ui, sequence: &str) {
    for stroke in sequence.split_whitespace() {
        cx.simulate_keystrokes(stroke);
        draw(cx, 0);
    }
}
fn hover(cx: &mut Ui, selector: &'static str) {
    let at = center(cx, selector);
    cx.simulate_mouse_move(at, None, Default::default());
    draw(cx, 0);
}
fn outside(cx: &mut Ui) {
    cx.simulate_click(point(px(249.), px(248.)), Default::default());
    draw(cx, 0);
}
const AREA: &str = "gallery-detail-preview";
const PANEL: &str = "elegant-panel";
const MENU: &str = "flyout-0";
const SUB: &str = "flyout-1";
const DEEP: &str = "flyout-2";

#[test]
fn flyout_keyboard_pointer_and_window_boundaries() {
    demo("flyout", |view, cx| {
        click(cx, AREA);
        click(cx, "menu-0-2");
        assert!(
            cx.debug_bounds(MENU).is_some(),
            "disabled row dismissed the menu"
        );
        key(cx, "home down down enter");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.layers.menu.as_deref(),
                Some("下载")
            )
        });
        assert!(cx.debug_bounds(MENU).is_none());
        click(cx, AREA);
        click(cx, "menu-0-1");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.layers.menu.as_deref(),
                Some("文件夹")
            )
        });
        click(cx, AREA);
        outside(cx);
        assert!(cx.debug_bounds(MENU).is_none());
        click(cx, AREA);
        cx.simulate_resize(size(px(880.), px(650.)));
        draw(cx, 10);
        assert!(cx.debug_bounds(MENU).is_none(), "resize");
        click(cx, AREA);
        assert!(cx.debug_bounds(MENU).is_some());
        cx.update(|w, _| w.activate_window());
        cx.run_until_parked();
        cx.deactivate_window();
        cx.run_until_parked();
        draw(cx, 10);
        assert!(cx.debug_bounds(MENU).is_none(), "deactivation");
    });
}

#[test]
fn submenu_delay_cancellation_crossing_and_deep_selection() {
    demo("submenu", |view, cx| {
        click(cx, AREA);
        hover(cx, "menu-0-0");
        draw(cx, 249);
        assert!(cx.debug_bounds(SUB).is_none());
        hover(cx, "menu-0-1");
        draw(cx, 300);
        assert!(cx.debug_bounds(SUB).is_none(), "stale hover");
        hover(cx, "menu-0-0");
        draw(cx, 251);
        assert!(cx.debug_bounds(SUB).is_some());
        hover(cx, "menu-0-1");
        draw(cx, 95);
        hover(cx, "menu-1-0");
        draw(cx, 260);
        let root = cx.debug_bounds(MENU).unwrap();
        let deep = cx.debug_bounds(DEEP).unwrap();
        assert!(!root.intersects(&deep), "third level occludes the root");
        click(cx, "menu-2-1");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.layers.submenu.as_deref(),
                Some("JPEG")
            )
        });
        click(cx, AREA);
        key(cx, "right");
        let forward = if center(cx, SUB).x < center(cx, MENU).x {
            "left"
        } else {
            "right"
        };
        key(cx, forward);
        assert!(cx.debug_bounds(DEEP).is_some());
        key(cx, "escape");
        assert!(cx.debug_bounds(DEEP).is_none() && cx.debug_bounds(SUB).is_some());
        key(cx, "escape");
        assert!(cx.debug_bounds(SUB).is_none() && cx.debug_bounds(MENU).is_some());
        key(cx, "escape");
        assert!(cx.debug_bounds(MENU).is_none());
    });
}

#[test]
fn menu_pages_and_context_check() {
    demo("tabbed_menu", |view, cx| {
        click(cx, AREA);
        key(cx, "right");
        let bounds = cx.debug_bounds(SUB).unwrap();
        let first = cx.debug_bounds("menu-tab-1-0").unwrap();
        let second = cx.debug_bounds("menu-tab-1-1").unwrap();
        assert_eq!(second.left() - first.right(), px(4.));
        assert_eq!(first.size.height, second.size.height);
        key(cx, "pagedown pageup right");
        assert_eq!(cx.debug_bounds(SUB), Some(bounds));
        key(cx, "down down enter");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.layers.tabbed.as_deref(),
                Some("按时间")
            )
        });
        click(cx, AREA);
        click(cx, "menu-0-0");
        click(cx, "menu-tab-1-1");
        click(cx, "menu-1-0");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.layers.tabbed.as_deref(),
                Some("按名称")
            )
        });
    });
    demo("context_menu", |view, cx| {
        let pos = center(cx, AREA);
        cx.simulate_mouse_down(pos, MouseButton::Right, Default::default());
        cx.simulate_mouse_up(pos, MouseButton::Right, Default::default());
        draw(cx, 10);
        click(cx, "menu-0-0");
        cx.update(|_, cx| assert!(view.read(cx).model().examples.layers.checked));
        click(cx, AREA);
        key(cx, "home space");
        cx.update(|_, cx| assert!(!view.read(cx).model().examples.layers.checked));
    });
    demo("menu", |_, cx| {
        click(cx, AREA);
        key(cx, "end enter");
        assert!(cx.debug_bounds(MENU).is_none());
        click(cx, AREA);
        key(cx, "escape");
        assert!(cx.debug_bounds(MENU).is_none());
    });
}

// The compositor leaves hit testing at the final rect. Inspect actual
// painted border geometry, including the live transform and DPI conversion.
fn painted_surface(cx: &mut Ui, selector: &'static str) -> (f32, f32) {
    let b = cx.debug_bounds(selector).expect(selector);
    cx.update(|w, _| {
        let scale = w.scale_factor();
        let width = f32::from(b.size.width);
        let height = f32::from(b.size.height);
        let matches = elegant_ui::renderer::projected_quads(w.painted_quads())
            .into_iter()
            .filter(|q| {
                let bounds = q.bounds;
                (bounds.center().x.as_f32() / scale - f32::from(b.center().x)).abs() < 1.1
                    && (bounds.center().y.as_f32() / scale - f32::from(b.center().y)).abs() < 1.1
                    && bounds.size.width.as_f32() / scale > width * 0.93
                    && bounds.size.width.as_f32() / scale <= width + 1.
                    && bounds.size.height.as_f32() / scale > height * 0.93
                    && bounds.size.height.as_f32() / scale <= height + 1.
            })
            .max_by_key(|q| q.border_widths.top.as_f32() as i32)
            .unwrap_or_else(|| panic!("no painted surface for {selector} {b:?}"));
        (
            matches.bounds.size.width.as_f32() / scale,
            matches.bounds.size.height.as_f32() / scale,
        )
    })
}

#[test]
fn flyout_scales_both_axes_without_moving_hit_targets() {
    demo("flyout", |_, cx| {
        click(cx, AREA);
        draw(cx, 12);
        let hit = cx.debug_bounds(MENU).unwrap();
        let start = painted_surface(cx, MENU);
        draw(cx, 200);
        let end = painted_surface(cx, MENU);
        assert_eq!(hit, cx.debug_bounds(MENU).unwrap());
        assert!(start.0 < end.0 && start.1 < end.1, "{start:?} -> {end:?}");
        key(cx, "escape");
    });
}

#[test]
fn modal_accept_close_and_exit_during_entry() {
    demo("modal", |view, cx| {
        click(cx, AREA);
        draw(cx, 42);
        let entering = cx.debug_bounds(PANEL).unwrap();
        let start = painted_surface(cx, PANEL);
        draw(cx, 270);
        let shown = cx.debug_bounds(PANEL).unwrap();
        let end = painted_surface(cx, PANEL);
        assert!(start.0 < end.0);
        {
            assert_eq!(entering, shown);
            assert!(start.1 < end.1, "{start:?} -> {end:?}");
        }
        assert!((f32::from(entering.center().x - shown.center().x)).abs() <= 1.);
        outside(cx);
        draw(cx, 200);
        assert!(cx.debug_bounds(PANEL).is_some(), "modal ignores backdrop");
        key(cx, "enter");
        draw(cx, 65);
        assert!(painted_surface(cx, PANEL).0 < end.0);
        draw(cx, 120);
        assert!(cx.debug_bounds(PANEL).is_none());
        click(cx, AREA);
        draw(cx, 300);
        click(cx, "switch-thumb");
        cx.update(|_, cx| assert!(view.read(cx).model().examples.layers.dialog));
        click(cx, "dismiss-panel");
        draw(cx, 180);
        click(cx, AREA);
        draw(cx, 32);
        let width = painted_surface(cx, PANEL).0;
        key(cx, "escape");
        assert_eq!(painted_surface(cx, PANEL).0, width);
        key(cx, "escape");
        draw(cx, 185);
        assert!(cx.debug_bounds(PANEL).is_none());
    });
}

#[test]
fn sheet_and_backdrop_reverse_and_restore() {
    for id in ["sheet", "window_sheet", "scrim", "window_dialog"] {
        demo(id, |_, cx| {
            click(cx, AREA);
            draw(cx, 45);
            let early = cx.debug_bounds(PANEL).expect(id);
            draw(cx, 260);
            let rest = cx.debug_bounds(PANEL).expect(id);
            if id.ends_with("sheet") {
                assert!(early.left() > rest.left(), "{id}");
            }
            outside(cx);
            draw(cx, 55);
            assert!(cx.debug_bounds(PANEL).is_some(), "{id} must play its exit");
            draw(cx, 125);
            assert!(cx.debug_bounds(PANEL).is_none(), "{id} did not dismiss");
            click(cx, AREA);
            draw(cx, 38);
            key(cx, "escape");
            draw(cx, 190);
            assert!(cx.debug_bounds(PANEL).is_none());
            cx.update(|_, cx| cx.set_reduce_motion(true));
            click(cx, AREA);
            assert_eq!(cx.debug_bounds(PANEL), Some(rest));
            click(cx, "dismiss-panel");
            assert!(cx.debug_bounds(PANEL).is_none());
        });
    }
}

#[test]
fn fold_reversal_stagger_and_accordion() {
    demo("fold", |view, cx| {
        click(cx, "toggle-fold");
        draw(cx, 60);
        let opening = cx.debug_bounds("fold-notes").unwrap().size.height;
        click(cx, "toggle-fold");
        // GPUI scales the reverse duration by the fraction already covered.
        // Sample early enough to see a partially closed panel before it settles.
        draw(cx, 14);
        let reversing = cx.debug_bounds("fold-notes").unwrap().size.height;
        assert!(
            reversing < opening && reversing > px(0.),
            "opening {opening:?} reversing {reversing:?}"
        );
        click(cx, "toggle-fold");
        draw(cx, 350);
        assert!(cx.debug_bounds("fold-notes").unwrap().size.height > opening);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        click(cx, "toggle-fold");
        assert!(cx.debug_bounds("fold-notes").is_none());
        cx.update(|_, cx| assert!(!view.read(cx).model().expanded));
    });
    demo("stagger", |_, cx| {
        click(cx, "toggle-stagger");
        draw(cx, 38);
        let h = |cx: &mut Ui, id| cx.debug_bounds(id).unwrap().size.height;
        assert!(h(cx, "fold-标题") > h(cx, "fold-作者"));
        draw(cx, 400);
        assert_eq!(h(cx, "fold-标题"), h(cx, "fold-作者"));
        click(cx, "toggle-stagger");
        draw(cx, 225);
        assert!(cx.debug_bounds("fold-标题").is_none() && cx.debug_bounds("fold-作者").is_none());
    });
    demo("accordion", |view, cx| {
        click(cx, "accordion-backup");
        draw(cx, 70);
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.controls.expanded[0].as_ref(),
                "backup"
            )
        });
        click(cx, "accordion-sync");
        draw(cx, 350);
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().examples.controls.expanded[0].as_ref(),
                "sync"
            )
        });
        click(cx, "accordion-sync");
        draw(cx, 240);
        cx.update(|_, cx| assert!(view.read(cx).model().examples.controls.expanded.is_empty()));
    });
}

fn begin(cx: &mut Ui, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Default::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Default::default());
}
fn release(cx: &mut Ui, at: Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Default::default());
    draw(cx, 0);
}
#[test]
fn sortable_lift_cancel_drop_and_arrow_glide() {
    for (id, grip, step, delta) in [
        (
            "reorder",
            "grip-标题",
            "shift-标题-1",
            point(px(0.), px(42.)),
        ),
        (
            "wrap_order",
            "grip-一",
            "shift-一-1",
            point(px(105.), px(35.)),
        ),
    ] {
        demo(id, |view, cx| {
            let order = |cx: &mut Ui| {
                cx.update(|_, cx| {
                    let input = &view.read(cx).model().examples.inputs;
                    let list = if id == "reorder" {
                        &input.order
                    } else {
                        &input.wrap
                    };
                    list.read(cx).items().to_vec()
                })
            };
            let original = order(cx);
            let start = center(cx, grip);
            let dest = start + delta;
            begin(cx, start);
            cx.simulate_mouse_move(dest, MouseButton::Left, Default::default());
            draw(cx, 0);
            let drag = center(cx, grip);
            assert!(
                f32::from((drag.y - dest.y).abs()) <= 1.,
                "{id} jumped on crossing"
            );
            key(cx, "escape");
            release(cx, dest);
            draw(cx, 260);
            assert_eq!(order(cx), original);
            assert_eq!(center(cx, grip), start);
            begin(cx, start);
            release(cx, dest);
            let target = if id == "reorder" { 1 } else { 3 };
            assert_eq!(order(cx)[target], original[0], "{id}: final pointer");
            draw(cx, 250);
            let settled = center(cx, grip);
            assert_ne!(settled, start);
            begin(cx, settled);
            // The stack changes order once its middle crosses the neighbour.
            release(cx, start - point(px(0.), px(4.)));
            draw(cx, 240);
            assert_eq!(order(cx), original);
            click(cx, step);
            draw(cx, 60);
            let mid = center(cx, grip);
            draw(cx, 210);
            assert_ne!(start, mid);
            assert_ne!(mid, center(cx, grip));
            assert_eq!(order(cx)[1], original[0]);
        });
    }
}

#[test]
fn divider_clamps_and_cancels_on_lost_press() {
    demo("divider", |view, cx| {
        let width =
            |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().examples.inputs.divider.width());
        let start = center(cx, "divider-divider");
        begin(cx, start);
        let dest = start + point(px(170.), px(0.));
        cx.simulate_mouse_move(dest, MouseButton::Left, Default::default());
        assert_eq!(width(cx), px(52.));
        cx.simulate_mouse_move(dest, None, Default::default());
        assert_eq!(width(cx), px(90.));
        release(cx, dest);
        begin(cx, start);
        release(cx, start - point(px(170.), px(0.)));
        assert_eq!(width(cx), px(150.));
    });
}

#[test]
fn sidebar_indicator_tracks_selection_children_and_collapse() {
    use elegant_ui::design::navigation as nav;
    fn marker(cx: &mut Ui) -> Point<Pixels> {
        let preview = cx.debug_bounds(AREA).unwrap();
        cx.update(|w, cx| {
            let accent = elegant_ui::Palette::current(cx).accent;
            let dpi = w.scale_factor();
            let quads = w.painted_quads();
            let mut marks = quads.iter().filter_map(|quad| {
                let b = quad.bounds;
                let center = point(
                    px(b.center().x.as_f32() / dpi),
                    px(b.center().y.as_f32() / dpi),
                );
                if !preview.contains(&center)
                    || quad.background.as_solid() != Some(accent)
                    || (b.size.width.as_f32() - f32::from(nav::MARK_WIDTH) * dpi).abs() > 1.
                    || (b.size.height.as_f32() - f32::from(nav::MARK_HEIGHT) * dpi).abs() > 1.
                {
                    return None;
                }
                // GPUI also emits a rectangular interior for a rounded quad.
                (quad.corner_radii.top_left.as_f32() >= dpi).then_some(center)
            });
            let first = marks.next().expect("visible selection mark");
            assert!(marks.all(|p| p == first), "multiple active rows");
            first
        })
    }
    demo("side_menu", |_, cx| {
        let home = marker(cx);
        cx.simulate_click(
            home + point(px(35.), nav::ROW + nav::GAP),
            Default::default(),
        );
        draw(cx, 0);
        draw(cx, 75);
        let mid = marker(cx);
        draw(cx, 300);
        let project = marker(cx);
        assert!(home.y < mid.y && mid.y < project.y);
        assert_eq!(project.y - home.y, nav::ROW + nav::GAP);
        key(cx, "down enter");
        draw(cx, 75);
        let child_mid = marker(cx);
        draw(cx, 300);
        let nested = marker(cx);
        assert!(project.x < child_mid.x && child_mid.x < nested.x);
        assert!(nested.x > project.x && nested.y > project.y);
        click(cx, "button-collapse");
        draw(cx, 350);
        let compact = marker(cx);
        assert!(compact.y < nested.y);
        click(cx, "button-collapse");
        draw(cx, 350);
        assert_eq!(marker(cx), nested);
        for dpi in [1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(dpi);
            draw(cx, 300);
            marker(cx);
        }
    });
}

#[test]
fn source_is_copyable_before_entry_finishes_and_does_not_change_scroll_height() {
    demo("button", |view, cx| {
        let show = |name: &str, cx: &mut Ui| {
            let entry = ENTRIES.iter().find(|entry| entry.id == name).unwrap();
            cx.update(|w, cx| view.update(cx, |ui, cx| open(ui, entry, w, cx)));
            draw(cx, 0);
            entry
        };
        let extent =
            |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().detail_scroll.max_offset().y);
        let display = cx.update(|w, cx| w.display(cx).unwrap().id());
        cx.simulate_display_refresh_interval_change(
            display,
            Some(std::time::Duration::from_millis(5)),
        );
        let entry = show("loading", cx);
        assert!(cx.debug_bounds("gallery-source-ready").is_none());
        let initial = extent(cx);
        assert!(initial > px(0.));
        click(cx, "button-copy");
        cx.update(|_, cx| {
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().as_deref(),
                Some(entry.source())
            );
        });
        draw(cx, 50);
        assert!(cx.debug_bounds("gallery-source-ready").is_some());
        assert_eq!(extent(cx), initial);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        show("button", cx);
        assert!(cx.debug_bounds("gallery-source-ready").is_some());
        assert_ne!(extent(cx), initial);
    });
}

#[test]
fn copy_action_has_a_regular_height_and_keeps_its_bounds() {
    demo("button", |_, cx| {
        let initial = cx.debug_bounds("button-copy").unwrap();
        assert_eq!(initial.size.height, px(32.));
        hover(cx, "button-copy");
        draw(cx, 200);
        assert_eq!(cx.debug_bounds("button-copy"), Some(initial));
    });
}

#[test]
fn release_notes_expand_reverse_and_reopen_collapsed() {
    demo("release", |_, cx| {
        click(cx, AREA);
        draw(cx, 300);
        let closed = cx.debug_bounds(PANEL).unwrap();
        assert!(cx.debug_bounds("fold-changes").is_none());
        click(cx, "button-more");
        draw(cx, 80);
        let opening = cx.debug_bounds(PANEL).unwrap();
        assert!(opening.size.height > closed.size.height);
        click(cx, "button-more");
        draw(cx, 250);
        assert!(cx.debug_bounds("fold-changes").is_none());
        click(cx, "button-more");
        draw(cx, 350);
        let expanded = cx.debug_bounds(PANEL).unwrap();
        assert!(expanded.size.height > opening.size.height);
        assert_eq!(expanded.size.width, closed.size.width);
        assert!(
            cx.debug_bounds("fold-changes").unwrap().bottom()
                <= cx.debug_bounds("panel-footer").unwrap().top()
        );
        click(cx, "button-close-panel");
        draw(cx, 200);
        assert!(cx.debug_bounds(PANEL).is_none());

        cx.update(|_, cx| cx.set_reduce_motion(true));
        click(cx, AREA);
        assert!(cx.debug_bounds("fold-changes").is_none());
        click(cx, "button-more");
        assert!(cx.debug_bounds("fold-changes").is_some());
        key(cx, "escape");
        assert!(cx.debug_bounds(PANEL).is_none());
    });
}

#[test]
fn information_panel_actions_fit_the_footer_and_keep_the_panel_open() {
    for (demo_id, action) in [
        ("release", "button-more"),
        ("locks", "button-recheck"),
        ("outcomes", "button-again"),
    ] {
        demo(demo_id, |_, cx| {
            cx.simulate_resize(size(px(820.), px(560.)));
            draw(cx, 300);
            click(cx, AREA);
            draw(cx, 300);
            for _ in 0..2 {
                let footer = cx.debug_bounds("panel-footer").unwrap();
                let secondary = cx.debug_bounds(action).expect(demo_id);
                let close = cx.debug_bounds("button-close-panel").unwrap();
                assert!(secondary.left() >= footer.left() && secondary.right() < close.left());
                assert!(close.right() <= footer.right() && close.bottom() <= footer.bottom());
                assert_eq!(secondary.center().y, close.center().y);
                assert_eq!(secondary.size.height, close.size.height);
                click(cx, action);
                draw(cx, 330);
                assert!(cx.debug_bounds(PANEL).is_some());
            }
            click(cx, "button-close-panel");
            draw(cx, 200);
            assert!(cx.debug_bounds(PANEL).is_none());
            click(cx, AREA);
            draw(cx, 300);
            key(cx, "enter");
            draw(cx, 200);
            assert!(cx.debug_bounds(PANEL).is_none());
        });
    }
}

#[test]
fn each_gallery_panel_enters_and_dismisses_with_motion() {
    for entry in ENTRIES
        .iter()
        .filter(|e| e.source().contains("show_panel("))
    {
        demo(entry.id, |_, cx| {
            click(cx, AREA);
            draw(cx, 42);
            let partial = painted_surface(cx, PANEL);
            let content_width = cx.debug_bounds("panel-body").unwrap().size.width;
            draw(cx, 280);
            let full = cx.debug_bounds(PANEL).expect(entry.id);
            assert!(
                (f32::from(cx.debug_bounds("panel-body").unwrap().size.width - content_width))
                    .abs()
                    <= 1.,
                "{} body reflow",
                entry.id
            );
            assert!(
                partial.0 < painted_surface(cx, PANEL).0,
                "{} skipped entrance",
                entry.id
            );
            assert!(
                full.left() >= px(0.) && full.right() <= px(1200.) && full.bottom() <= px(808.),
                "{}",
                entry.id
            );
            click(cx, "dismiss-panel");
            draw(cx, 42);
            assert!(painted_surface(cx, PANEL).0 < f32::from(full.size.width));
            draw(cx, 135);
            assert!(
                cx.debug_bounds(PANEL).is_none(),
                "{} is still blocking input",
                entry.id
            );
        });
    }
}
#[test]
fn popover_change_and_cancel() {
    demo("popover", |view, cx| {
        let value = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().examples.essentials.notifications)
        };
        let initial = value(cx);
        click(cx, AREA);
        draw(cx, 220);
        assert!(cx.debug_bounds("popover-content").is_some());
        click(cx, "switch-thumb");
        draw(cx, 210);
        assert_ne!(initial, value(cx));
        key(cx, "escape");
        draw(cx, 200);
        assert!(cx.debug_bounds("popover-content").is_none());
        click(cx, AREA);
        draw(cx, 200);
        outside(cx);
        draw(cx, 200);
        assert!(cx.debug_bounds("popover-content").is_none());
    });
}

#[test]
fn wizard_advance_back_and_complete() {
    demo("welcome", |view, cx| {
        click(cx, AREA);
        draw(cx, 270);
        for (btn, expected) in [
            ("wizard-back", 0),
            ("wizard-next", 1),
            ("wizard-back", 0),
            ("wizard-next", 1),
            ("wizard-next", 2),
        ] {
            click(cx, btn);
            draw(cx, 300);
            cx.update(|_, cx| assert_eq!(view.read(cx).model().examples.patterns.step, expected));
        }
        click(cx, "wizard-next");
        draw(cx, 190);
        assert!(cx.debug_bounds(PANEL).is_none());
    });
}

#[test]
fn brush_pan_trim_cancel_and_minimum_span() {
    demo("timeline", |view, cx| {
        let current =
            |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().plots.brush.unwrap().range());
        let b = cx.debug_bounds("brush-track").unwrap();
        let point_at = |t| point(b.left() + b.size.width * t, b.center().y);
        begin(cx, point_at(0.5));
        release(cx, point_at(0.6));
        let moved = current(cx);
        assert!((moved.start - 0.35).abs() < 0.01);
        begin(cx, point_at(moved.start));
        release(cx, point_at(0.12));
        let trimmed = current(cx);
        assert!((trimmed.start - 0.12).abs() < 0.01);
        begin(cx, point_at(trimmed.end));
        cx.simulate_mouse_move(point_at(0.1), MouseButton::Left, Default::default());
        let tiny = current(cx);
        assert!((tiny.end - tiny.start - 0.1).abs() < 0.01);
        key(cx, "escape");
        release(cx, point_at(0.1));
        assert_eq!(current(cx), trimmed);
        begin(cx, point_at(trimmed.end));
        release(cx, point_at(0.72));
        assert!((current(cx).end - 0.72).abs() < 0.01);
    });
}

#[test]
fn grid_move_resize_and_reset() {
    demo("grid_layout", |view, cx| {
        click(cx, AREA);
        draw(cx, 320);
        let area = |cx: &mut Ui| {
            cx.update(|_, cx| {
                let state = view.read(cx).model().examples.advanced.grid.read(cx);
                let r = state.area("docs").unwrap();
                (r.col, r.row, r.col_span, r.row_span)
            })
        };
        let start = area(cx);
        let from = center(cx, "tile-docs");
        let to = from + point(px(317.), px(0.));
        begin(cx, from);
        draw(cx, 0);
        cx.simulate_mouse_move(
            from + point(px(12.), px(0.)),
            MouseButton::Left,
            Default::default(),
        );
        draw(cx, 16);
        cx.simulate_mouse_move(to, MouseButton::Left, Default::default());
        draw(cx, 60);
        release(cx, to);
        draw(cx, 250);
        assert_ne!(area(cx), start, "drag did not commit");
        click(cx, "reset-layout");
        draw(cx, 300);
        assert_eq!(area(cx), start);
        let b = cx.debug_bounds("tile-docs").unwrap();
        let corner = point(b.right() - px(4.), b.bottom() - px(4.));
        let to = corner - point(px(100.), px(0.));
        begin(cx, corner);
        draw(cx, 0);
        cx.simulate_mouse_move(
            corner + point(px(-12.), px(0.)),
            MouseButton::Left,
            Default::default(),
        );
        draw(cx, 16);
        cx.simulate_mouse_move(to, MouseButton::Left, Default::default());
        draw(cx, 60);
        release(cx, to);
        draw(cx, 250);
        assert_ne!(area(cx).2, start.2, "resize did not commit");
        click(cx, "reset-layout");
        draw(cx, 250);
        assert_eq!(area(cx), start);
        key(cx, "escape");
        draw(cx, 200);
    });
}

#[test]
fn table_expand_collapse_nested_rows_and_column_resize() {
    for (id, button) in [("tree", "expand-封面"), ("groups", "expand-docs")] {
        demo(id, |view, cx| {
            let rows = |cx: &mut Ui| {
                cx.update(|_, cx| {
                    let tables = &view.read(cx).model().examples.tables;
                    let grid = if id == "tree" {
                        &tables.tree
                    } else {
                        &tables.group
                    };
                    grid.read(cx).visible_rows().count()
                })
            };
            let initial = rows(cx);
            click(cx, button);
            draw(cx, 200);
            assert_ne!(rows(cx), initial);
            click(cx, button);
            draw(cx, 200);
            assert_eq!(rows(cx), initial);
            if id == "tree" {
                if cx.debug_bounds("expand-front").is_none() {
                    click(cx, button);
                    draw(cx, 200);
                }
                let open = rows(cx);
                click(cx, "expand-front");
                draw(cx, 200);
                assert_ne!(rows(cx), open);
                click(cx, "expand-front");
                draw(cx, 200);
                assert_eq!(rows(cx), open);
            }
        });
    }
    demo("resize", |view, cx| {
        let width = |cx: &mut Ui| {
            cx.update(|_, cx| {
                view.read(cx)
                    .model()
                    .examples
                    .tables
                    .resize
                    .read(cx)
                    .column_width(0)
                    .unwrap()
            })
        };
        let original = width(cx);
        let handle = center(cx, "resize-col-0");
        let target = handle + point(px(72.), px(24.));
        begin(cx, handle);
        cx.simulate_mouse_move(target, MouseButton::Left, Default::default());
        assert_eq!(width(cx), original + px(72.));
        key(cx, "escape");
        release(cx, target);
        assert_eq!(width(cx), original);
        begin(cx, handle);
        release(cx, target);
        assert_eq!(width(cx), original + px(72.));
        let edge = center(cx, "resize-col-0");
        cx.simulate_mouse_move(edge, None, Default::default());
        cx.simulate_event(gpui_kit::MouseDownEvent {
            position: edge,
            button: MouseButton::Left,
            click_count: 2,
            modifiers: Default::default(),
            first_mouse: false,
        });
        release(cx, edge);
        assert_eq!(width(cx), original);
    });
}
#[test]
fn confirm_cancel_and_reopen() {
    for id in ["hide_tray", "exit_prompt", "cleanup"] {
        demo(id, |_, cx| {
            for action in ["cancel-panel", "confirm-panel"] {
                click(cx, AREA);
                draw(cx, 280);
                click(cx, "switch-thumb");
                draw(cx, 200);
                click(cx, action);
                draw(cx, 180);
                assert!(cx.debug_bounds(PANEL).is_none(), "{id} {action}");
            }
        });
    }
}
#[test]
fn select_unroll_reverse_and_commit() {
    for id in ["select", "keyed"] {
        demo(id, |_, cx| {
            let height = |cx: &mut Ui| cx.debug_bounds("choice-body").expect(id).size.height;
            click(cx, "select-trigger");
            draw(cx, 35);
            let opening = height(cx);
            key(cx, "escape");
            draw(cx, 35);
            assert!(height(cx) < opening);
            draw(cx, 80);
            assert!(cx.debug_bounds("choice-body").is_none());
            click(cx, "select-trigger");
            draw(cx, 180);
            assert!(height(cx) > opening);
            key(cx, "end enter");
            draw(cx, 95);
            assert!(cx.debug_bounds("choice-body").is_none());
            click(cx, "select-trigger");
            draw(cx, 180);
            outside(cx);
            draw(cx, 95);
            assert!(cx.debug_bounds("choice-body").is_none());
        });
    }
}
fn drag_to(cx: &mut Ui, start: Point<Pixels>, dest: Point<Pixels>) {
    begin(cx, start);
    draw(cx, 0);
    for offset in [0.15, 0.6, 1., 1.] {
        cx.simulate_mouse_move(
            start + (dest - start) * offset,
            MouseButton::Left,
            Default::default(),
        );
        draw(cx, 30);
    }
    release(cx, dest);
    draw(cx, 350);
}
#[test]
fn dock_tab_transfer_and_restore() {
    demo("dock", |view, cx| {
        click(cx, AREA);
        draw(cx, 400);
        let layout = |cx: &mut Ui| {
            cx.update(|_, cx| {
                view.read(cx)
                    .model()
                    .examples
                    .advanced
                    .dock
                    .as_ref()
                    .unwrap()
                    .dock
                    .read(cx)
                    .dump(cx)
                    .center
            })
        };
        let original = layout(cx);
        let tab = center(cx, "dock-tab-1");
        let panel = cx.debug_bounds(PANEL).unwrap();
        let target = point(panel.right() - px(120.), panel.center().y);
        drag_to(cx, tab, target);
        assert_ne!(layout(cx), original, "dock did not change");
        click(cx, "reset-dock");
        draw(cx, 320);
        assert_eq!(layout(cx), original);
        click(cx, "dismiss-panel");
        draw(cx, 200);
    });
}
#[test]
fn resizable_drag_and_restore() {
    demo("resizable", |_, cx| {
        let pane = |cx: &mut Ui| cx.debug_bounds("left-pane").unwrap();
        let start = pane(cx);
        let handle = point(start.right(), start.center().y);
        drag_to(cx, handle, handle + point(px(58.), px(0.)));
        let grown = pane(cx);
        assert!(grown.size.width > start.size.width);
        let center = center(cx, AREA);
        cx.simulate_click(
            point(center.x + grown.size.width * 0.5, center.y),
            Default::default(),
        );
        draw(cx, 300);
        assert_eq!(pane(cx).size.width, start.size.width);
    });
}

#[test]
fn narrow_window_submenu_continues_left() {
    demo("submenu", |_, cx| {
        cx.simulate_resize(size(px(840.), px(650.)));
        draw(cx, 0);
        click(cx, AREA);
        click(cx, "menu-0-0");
        click(cx, "menu-1-0");
        let root = cx.debug_bounds(MENU).unwrap();
        let middle = cx.debug_bounds(SUB).unwrap();
        let deep = cx.debug_bounds(DEEP).unwrap();
        assert!(
            deep.left() >= px(0.) && deep.left() < middle.left() && middle.left() < root.left()
        );
        assert!(!deep.intersects(&root));
        key(cx, "escape escape escape");
    });
}

#[test]
fn new_navigation_and_feedback_controls() {
    demo("breadcrumb", |view, cx| {
        click(cx, "crumb-home");
        cx.update(|_, cx| assert!(view.read(cx).model().general.root));
        click(cx, "button-restore-path");
        cx.update(|_, cx| assert!(!view.read(cx).model().general.root));
    });
    demo("clipboard", |view, cx| {
        click(cx, AREA);
        cx.update(|_, cx| {
            assert!(view.read(cx).model().general.copied);
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().as_deref(),
                Some("elegant-ui")
            );
        });
    });
    demo("live_region", |view, cx| {
        cx.simulate_accessibility_activation();
        draw(cx, 0);
        click(cx, "button-announce");
        click(cx, "button-announce");
        cx.update(|_, cx| assert_eq!(view.read(cx).model().general.notices, 2));
    });
    demo("hover_card", |view, cx| {
        hover(cx, "button-profile");
        draw(cx, 160);
        assert!(cx.debug_bounds("button-follow").is_none());
        draw(cx, 220);
        click(cx, "button-follow");
        cx.update(|_, cx| assert!(view.read(cx).model().general.followed));
        cx.simulate_mouse_move(point(px(10.), px(150.)), None, Default::default());
        draw(cx, 450);
        assert!(cx.debug_bounds("button-follow").is_none());
    });
}

#[test]
fn sample_speech_uses_only_in_memory_sources() {
    demo("speech_input", |view, cx| {
        let state = cx.update(|_, cx| view.read(cx).model().communication.speech.clone());
        let check_layout = |cx: &mut Ui, has_result: bool| {
            let label = cx.debug_bounds("speech-label").unwrap();
            let result = cx.debug_bounds("speech-result");
            assert_eq!(result.is_some(), has_result);
            let bottom = result.map_or(label.bottom(), |line| {
                assert!(line.top() >= label.bottom());
                line.bottom()
            });
            let text_center = (label.top() + bottom) / 2.;
            let button_center = center(cx, "speech-control").y;
            assert!((text_center - button_center).abs() <= px(1.));
        };
        check_layout(cx, false);
        click(cx, "speech-control");
        cx.run_until_parked();
        draw(cx, 100);
        cx.update(|_, cx| {
            assert!(state.read(cx).status().is_capturing());
            assert_eq!(state.read(cx).transcript().as_ref(), "整理本周…");
        });
        check_layout(cx, true);
        click(cx, "speech-control");
        cx.run_until_parked();
        draw(cx, 100);
        cx.update(|_, cx| {
            assert!(!state.read(cx).status().is_active());
            assert_eq!(state.read(cx).transcript().as_ref(), "整理本周简报");
        });
        check_layout(cx, true);
    });
}

#[test]
fn file_transfer_and_following_messages() {
    use super::communication::Transfer;
    demo("attachment", |view, cx| {
        let stage = |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().communication.transfer);
        assert_eq!(stage(cx), Transfer::Failed);
        click(cx, AREA);
        assert_eq!(stage(cx), Transfer::Uploading);
        click(cx, AREA);
        assert_eq!(stage(cx), Transfer::Complete);
    });
    demo("message_scroller", |view, cx| {
        let state = cx.update(|_, cx| view.read(cx).model().communication.history.clone());
        let count = cx.update(|_, cx| state.read(cx).item_count());
        click(cx, "button-append");
        draw(cx, 300);
        cx.update(|_, cx| {
            assert_eq!(state.read(cx).item_count(), count + 1);
            state.update(cx, |s, cx| s.scroll_to_item(0, cx));
        });
        draw(cx, 300);
        click(cx, "button-append");
        draw(cx, 250);
        cx.update(|_, cx| {
            assert_eq!(state.read(cx).item_count(), count + 2);
            assert!(state.read(cx).is_scrolled_up());
            state.update(cx, |s, cx| s.scroll_to_end(cx));
        });
        draw(cx, 320);
        cx.update(|_, cx| assert!(state.read(cx).is_following_tail()));
    });
}

#[test]
fn grouped_toolbar_and_collapsible_publish_changes() {
    demo("toolbar_group", |view, cx| {
        click(cx, "button-bold");
        click(cx, "button-italic");
        cx.update(|_, cx| {
            let state = &view.read(cx).model().examples.integrations;
            assert!(state.bold && state.italic);
        });
        click(cx, "button-clear");
        cx.update(|_, cx| {
            let state = &view.read(cx).model().examples.integrations;
            assert!(!state.bold && !state.italic);
        });
    });
    demo("collapsible", |view, cx| {
        click(cx, "accordion-body");
        draw(cx, 90);
        cx.update(|_, cx| assert!(view.read(cx).model().examples.integrations.expanded));
        click(cx, "accordion-body");
        draw(cx, 250);
        cx.update(|_, cx| assert!(!view.read(cx).model().examples.integrations.expanded));
    });
}

#[test]
fn sheet_dismissal_keeps_current_demo() {
    use elegant_ui::component::WindowExt as _;
    demo("side_sheet", |_, cx| {
        for _ in 0..4 {
            click(cx, "button-show-sheet");
            draw(cx, 420);
            cx.update(|w, cx| assert!(w.has_active_sheet(cx)));
            click(cx, "button-close-sheet");
            draw(cx, 420);
            cx.update(|w, cx| assert!(!w.has_active_sheet(cx)));
            click(cx, "button-placement");
        }
    });
}

// Inspect the geometry GPUI actually sends to the renderer at fractional
// scales. A pixel snapshot can miss transient hover and pressed frames.
#[test]
fn capsule_feedback_stays_on_its_round_face_at_every_dpi() {
    use gpui_kit::component::ThemeMode;
    demo("pill", |_, cx| {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            cx.update(|w, cx| elegant_ui::apply(mode, w, cx));
            for scale in [1., 1.25, 1.5, 2.] {
                cx.simulate_scale_factor_change(scale);
                draw(cx, 0);
                let bounds = cx.debug_bounds("pill-normal").unwrap();
                let center = bounds.center();
                cx.simulate_mouse_move(center, None, Default::default());
                draw(cx, 0);
                draw(cx, 200);
                for pressed in [false, true] {
                    if pressed {
                        begin(cx, center);
                        draw(cx, 20);
                    }
                    let painted = cx.update(|w, _| {
                        let scale = w.scale_factor();
                        w.painted_quads()
                            .into_iter()
                            .filter(|q| {
                                let c = q.bounds.center();
                                (c.x.as_f32() / scale - f32::from(center.x)).abs() < 1.
                                    && (c.y.as_f32() / scale - f32::from(center.y)).abs() < 1.
                                    && (q.bounds.size.height.as_f32() / scale
                                        - f32::from(bounds.size.height))
                                    .abs()
                                        < 1.1
                            })
                            .map(|q| {
                                // GPUI splits rounded fills into clipped strips.
                                // A rectangular centre strip never draws a corner.
                                let mask = q.content_mask.bounds;
                                let b = q.bounds;
                                let r = q.corner_radii;
                                let mut corners = 0;
                                for (x, y, radius) in [
                                    (b.left(), b.top(), r.top_left),
                                    (b.right(), b.top(), r.top_right),
                                    (b.left(), b.bottom(), r.bottom_left),
                                    (b.right(), b.bottom(), r.bottom_right),
                                ] {
                                    if x >= mask.left()
                                        && x <= mask.right()
                                        && y >= mask.top()
                                        && y <= mask.bottom()
                                    {
                                        assert!(
                                            radius.as_f32() * 2. + 1.1 >= b.size.height.as_f32(),
                                            "{scale}x rectangular corner: {q:?}"
                                        );
                                        corners += 1;
                                    }
                                }
                                corners
                            })
                            .sum::<usize>()
                    });
                    assert!(painted >= 2, "pill or feedback missing at {scale}x");
                }
                let away = point(px(250.), px(170.));
                cx.simulate_mouse_move(away, MouseButton::Left, Default::default());
                release(cx, away);
                draw(cx, 250);
            }
        }
    });
}

#[test]
fn custom_tabs_drag_without_losing_selected_key() {
    demo("tab_bar", |view, cx| {
        let from = center(cx, "workspace-tab-0");
        let to = center(cx, "workspace-tab-2");
        let name = cx.update(|_, cx| view.read(cx).model().examples.integrations.selected);
        drag_to(cx, from, to);
        cx.update(|_, cx| {
            let s = &view.read(cx).model().examples.integrations;
            assert_eq!(s.tabs[2], name);
            assert_eq!(s.selected, name);
        });
    });
}

// The 1 px gap can round either way when adjacent edges snap at fractional DPI.
fn segment_gap_in_device_pixels(gap: Pixels, scale: f32) -> i32 {
    let actual = (f32::from(gap) * scale).round() as i32;
    assert!(
        (scale.floor() as i32..=scale.ceil() as i32).contains(&actual),
        "{scale}x: {actual} device pixels between segments"
    );
    actual
}

#[test]
fn accent_picker_aligns_both_modes_and_fits_all_featured_colors() {
    demo("button", |_, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        key(cx, "ctrl-f");
        cx.simulate_input("自定义强调色");
        draw(cx, 120);
        click(cx, "color-trigger");
        draw(cx, 300);
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            draw(cx, 0);
            draw(cx, 300);
            let palette = cx.debug_bounds("segment-palette").unwrap();
            let hsla = cx.debug_bounds("segment-hsla").unwrap();
            let first = cx.debug_bounds("color-featured-0-0").unwrap();
            let last = cx.debug_bounds("color-featured-0-11").unwrap();
            let shade = cx.debug_bounds("color-shade-0-10").unwrap();
            // Two independently snapped edges can differ by a device pixel.
            let device = |length: Pixels| (f32::from(length) * scale).round() as i32;
            let left = device(palette.left() - first.left());
            let right = device(last.right() - hsla.right());
            segment_gap_in_device_pixels(hsla.left() - palette.right(), scale);
            assert_eq!(first.top(), last.top());
            assert!(device(last.right() - shade.right()).abs() <= 1);
            assert!(device(palette.size.width - hsla.size.width).abs() <= 1);
            assert!(left.abs_diff(right) <= 1, "{scale}x: {left} vs {right}");
            for inset in [left, right] {
                assert!(inset.abs_diff(device(px(2.))) <= 1, "{scale}x: {inset}");
            }
            hover(cx, "segment-hsla");
            assert_eq!(cx.debug_bounds("segment-selection"), Some(palette));
            click(cx, "segment-hsla");
            draw(cx, 400);
            assert_eq!(
                cx.debug_bounds("segment-selection"),
                cx.debug_bounds("segment-hsla")
            );
            assert!(cx.debug_bounds("color-channels").is_some());
            assert!(cx.debug_bounds("color-featured-0-0").is_none());
            click(cx, "segment-palette");
            draw(cx, 400);
        }
        click(cx, "color-featured-0-11");
        draw(cx, 300);
        assert!(cx.debug_bounds("color-panel").is_none());
        click(cx, "color-trigger");
        draw(cx, 250);
        click(cx, "segment-hsla");
        draw(cx, 300);
        let hue = cx.debug_bounds("color-hue").unwrap();
        let end = point(hue.left() + px(20.), hue.center().y);
        begin(cx, hue.center());
        cx.simulate_mouse_move(end, Some(MouseButton::Left), Default::default());
        release(cx, end);
        draw(cx, 300);
        assert!(cx.debug_bounds("color-channels").is_some());
        key(cx, "escape");
        assert!(cx.debug_bounds("color-panel").is_none());
    });
}

#[test]
fn gallery_layout_segments_keep_the_gap_on_hover_and_selection() {
    gallery_scenario("button", |view, cx| {
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                super::switch_section(ui, super::Section::Icons, w, cx)
            });
        });
        draw(cx, 400);
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            draw(cx, 0);
            draw(cx, 300);
            let mut first_gap = None;
            for (active, other, next_list) in [
                ("segment-0", "segment-1", true),
                ("segment-1", "segment-0", false),
            ] {
                hover(cx, other);
                draw(cx, 200);
                let selected = cx.debug_bounds("segment-selection").unwrap();
                let item = cx.debug_bounds(active).unwrap();
                let hovered = cx.debug_bounds(other).unwrap();
                let gap = if next_list {
                    hovered.left() - selected.right()
                } else {
                    selected.left() - hovered.right()
                };
                assert_eq!(selected, item, "{scale} {active}");
                assert_eq!(selected.top(), hovered.top());
                assert_eq!(selected.bottom(), hovered.bottom());
                let actual = segment_gap_in_device_pixels(gap, scale);
                assert_eq!(*first_gap.get_or_insert(actual), actual, "{scale} {active}");
                click(cx, other);
                draw(cx, 400);
                cx.update(|_, cx| assert_eq!(view.read(cx).model().list, next_list));
            }
        }
    });
}

#[test]
fn gallery_search_alignment_keeps_room_for_labels_and_controls() {
    let _locale = super::locale::test_locale_guard();
    gallery_scenario("button", |view, cx| {
        cx.update(|_, cx| cx.set_reduce_motion(true));
        for english in [false, true] {
            cx.update(|w, cx| {
                super::locale::apply(english, cx);
                view.update(cx, |ui, cx| {
                    super::switch_section(ui, super::Section::Group(super::Category::Api), w, cx)
                });
            });
            for width in [820., 1200.] {
                cx.simulate_resize(size(px(width), px(808.)));
                draw(cx, 0);
                let count = cx.debug_bounds("gallery-api-count").unwrap();
                let nav = cx.debug_bounds("gallery-nav-all").unwrap();
                assert!(count.right() <= nav.right() - px(5.));
                let search = cx.debug_bounds("page-search").unwrap();
                let content = cx.debug_bounds("window-content").unwrap();
                let grid = cx.debug_bounds("segment-0").unwrap();
                let list = cx.debug_bounds("segment-1").unwrap();
                assert!(search.size.width >= px(100.) && search.right() < grid.left());
                assert!(list.right() < content.right());
                if width == 1200. {
                    assert!((search.center().x - content.center().x).abs() <= px(1.));
                }
            }
        }
    });
}

#[test]
fn gallery_toolbar_stays_aligned_when_switching_monitors() {
    use gpui_kit::component::ThemeMode;
    demo("search_field", |_, cx| {
        for scale in [1., 1.25, 1.5, 2., 1.] {
            cx.simulate_scale_factor_change(scale);
            for theme in [ThemeMode::Light, ThemeMode::Dark] {
                cx.update(|w, cx| elegant_ui::apply(theme, w, cx));
                for (width, height) in [(820., 560.), (1200., 808.)] {
                    cx.simulate_resize(size(px(width), px(height)));
                    draw(cx, 0);
                    draw(cx, 280);
                    let title = cx.debug_bounds("window-caption").unwrap();
                    let search = cx.debug_bounds("page-search").unwrap();
                    let theme = cx.debug_bounds("button-theme").unwrap();
                    let version = cx.debug_bounds("title-version").unwrap();
                    let card = cx.debug_bounds("window-content").unwrap();
                    assert_eq!(card.top(), px(36.));
                    assert_eq!(title.bottom(), card.top());
                    assert_eq!(search.size.height, px(32.));
                    assert_eq!(theme.size.height, px(28.));
                    assert!(search.top() >= title.bottom());
                    let navigation = cx.debug_bounds("button-toggle-sidebar").unwrap();
                    let name = cx.debug_bounds("gallery-window-title").unwrap();
                    assert!(navigation.right() < name.left() && name.right() < version.left());
                    assert_eq!(theme.size.width, theme.size.height);
                    for control in [navigation, name, version, theme] {
                        let above = control.top() - title.top();
                        let below = card.top() - control.bottom();
                        assert!(
                            (above - below).abs() <= px(1.),
                            "uneven title spacing: {above:?} vs {below:?}"
                        );
                    }
                    assert!(search.left() > version.right());
                    assert!(search.right() < cx.debug_bounds("button-inspect").unwrap().left());
                    #[cfg(windows)]
                    for selector in ["caption-minimize", "caption-maximize", "caption-close"] {
                        let caption = cx.debug_bounds(selector).unwrap();
                        assert!(
                            f32::from((caption.center().y - title.center().y).abs()) * scale <= 2.
                        );
                        assert!(caption.left() > theme.right() && caption.right() <= title.right());
                        // Each edge snaps to the device pixel grid.
                        let width = (f32::from(caption.size.width) * scale).round();
                        assert!((width - 46. * scale).abs() <= 0.5);
                        assert!(caption.top() >= title.top() && caption.bottom() <= title.bottom());
                    }
                    let preview = cx.debug_bounds(AREA).unwrap();
                    assert!(preview.right() <= px(width) && preview.left() >= px(super::SIDE));
                }
            }
        }
    });
}

#[test]
fn wheel_retargets_then_yields_to_precise_scrolling() {
    use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase};
    demo("scroll_thumb", |view, cx| {
        let handle = cx.update(|_, cx| view.read(cx).model().examples.inputs.scroll.clone());
        let position = handle.bounds().center();
        cx.simulate_mouse_move(position, None, Default::default());
        let wheel = |cx: &mut Ui, delta| {
            cx.simulate_event(ScrollEvent {
                position,
                delta,
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            })
        };
        let notch = ScrollDelta::Lines(point(0., -2.));
        wheel(cx, notch);
        draw(cx, 24);
        let first = handle.offset().y;
        assert!(first < px(0.));
        wheel(cx, notch);
        draw(cx, 24);
        assert!(handle.offset().y < first);
        wheel(cx, ScrollDelta::Pixels(point(px(0.), px(-8.))));
        draw(cx, 16);
        let precise = handle.offset();
        draw(cx, 300);
        assert_eq!(handle.offset(), precise);
        cx.update(|_, cx| elegant_ui::set_reduce_motion(true, cx));
        wheel(cx, notch);
        draw(cx, 16);
        let stopped = handle.offset();
        draw(cx, 300);
        assert_eq!(handle.offset(), stopped);
        assert!(handle.offset().y < px(0.));
    });
}

#[cfg(windows)]
#[test]
fn material_selection_keeps_settings_layout_and_closes_the_menu() {
    use elegant_ui::theme::{Material, ThemeStyle, supports_mica};
    if !supports_mica() {
        return;
    }
    demo("pill", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        let bounds = |cx: &mut Ui| {
            [
                "setting-control-theme",
                "setting-control-material",
                "setting-control-fps",
            ]
            .map(|id| cx.debug_bounds(id).expect(id))
        };
        let initial = bounds(cx);
        for (keys, expected) in [
            ("home enter", Material::Solid),
            ("end enter", Material::Acrylic),
            ("end up enter", Material::MicaAlt),
            ("home down enter", Material::Mica),
        ] {
            click(cx, "setting-control-material");
            draw(cx, 180);
            key(cx, keys);
            draw(cx, 250);
            assert_eq!(ThemeStyle::current().tokens.material, expected);
            assert_eq!(bounds(cx), initial);
            cx.update(|w, cx| assert!(!view.read(cx).select_in(w)));
        }
    });
}

#[test]
fn gallery_selects_share_the_option_gutter_and_keep_selection_on_hover() {
    demo("button", |_, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        click(cx, "setting-control-window-style");
        draw(cx, 320);
        let popup = cx.debug_bounds("surface-select-list").unwrap();
        let first = cx.debug_bounds("surface-select-face-0").unwrap();
        let next = cx.debug_bounds("surface-select-face-1").unwrap();
        let last = cx.debug_bounds("surface-select-face-2").unwrap();
        assert_eq!(first.top() - popup.top(), px(5.));
        assert_eq!(popup.bottom() - last.bottom(), px(5.));
        assert_eq!(next.top() - first.bottom(), px(2.));
        assert_eq!(last.top() - next.bottom(), px(2.));
        hover(cx, "surface-select-face-1");
        draw(cx, 100);
        assert_eq!(cx.debug_bounds("surface-select-face-0"), Some(first));
        cx.update(|w, cx| {
            let selected = elegant_ui::Palette::current(cx)
                .accent
                .opacity(elegant_ui::design::opacity::SELECTED);
            assert!(
                w.painted_quads().into_iter().any(|q| {
                    q.background.as_solid() == Some(selected)
                        && (q.bounds.top().as_f32() - f32::from(first.top()) * w.scale_factor())
                            .abs()
                            <= 1.
                }),
                "hovering another option erased the selection"
            );
        });
        key(cx, "escape");
    });
}

#[test]
fn window_styles_switch_in_place_and_allow_independent_overrides() {
    use elegant_ui::component::{WindowChrome, WindowStyle};
    demo("pill", |view, cx| {
        let preferences = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().preferences.profile.options.chrome)
        };
        let choose = |cx: &mut Ui, id, keys| {
            click(cx, id);
            draw(cx, 180);
            key(cx, keys);
            draw(cx, 250);
            cx.update(|w, cx| assert!(!view.read(cx).select_in(w)));
        };
        assert_eq!(preferences(cx), WindowChrome::default());
        assert_eq!(preferences(cx).style, WindowStyle::Card);
        assert_eq!(
            preferences(cx).content_style(),
            elegant_ui::component::WindowContent::Plain
        );
        assert!(!preferences(cx).has_content_border());
        assert_eq!(preferences(cx).margin(), px(8.));
        assert!(cx.debug_bounds("window-divider").is_none());
        assert!(cx.debug_bounds("window-sidebar-border").is_none());
        click(cx, "gallery-preferences");
        draw(cx, 350);
        let keys = ["home enter", "home down enter", "end enter"];
        assert_eq!(WindowStyle::ALL.len(), keys.len());
        for (style, keys) in WindowStyle::ALL.into_iter().zip(keys) {
            choose(cx, "setting-control-window-style", keys);
            let chrome = preferences(cx);
            assert_eq!(chrome.style, style);
            let title = cx.debug_bounds("window-caption").unwrap();
            assert_eq!(title.size.height, px(36.), "{style:?}");
            assert_eq!(
                title.bottom(),
                cx.debug_bounds("window-content").unwrap().top()
            );
            assert_eq!(
                cx.debug_bounds("window-divider").is_some(),
                style == WindowStyle::Separated
            );
            assert_eq!(
                cx.debug_bounds("window-sidebar-border").is_some(),
                chrome.has_sidebar_border()
            );
            let settings = cx.debug_bounds("gallery-settings").unwrap();
            let sidebar = cx.debug_bounds("window-sidebar").unwrap();
            assert_eq!(
                settings.size,
                chrome.content_size(size(px(1200.), px(808.)), sidebar.size.width)
            );
            assert_eq!(
                settings.left() > sidebar.right(),
                style == WindowStyle::Card
            );
            let search = cx.debug_bounds("page-search").unwrap();
            assert!(settings.contains(&search.center()) && search.top() > title.bottom());
            assert_eq!(sidebar.top(), title.bottom());
        }
        choose(cx, "setting-control-title-bar-height", "end enter");
        assert_eq!(preferences(cx).title_bar_height, Some(56));
        let before = cx.debug_bounds("gallery-settings").unwrap();
        for id in [
            "setting-control-title-divider",
            "setting-control-sidebar-border",
        ] {
            click(cx, id);
            draw(cx, 200);
        }
        assert_eq!(preferences(cx).divider, Some(true));
        assert_eq!(preferences(cx).sidebar_border, Some(true));
        assert!(cx.debug_bounds("window-divider").is_some());
        assert!(cx.debug_bounds("window-sidebar-border").is_some());
        assert_eq!(cx.debug_bounds("gallery-settings"), Some(before));
        choose(cx, "setting-control-window-style", "home enter");
        assert_eq!(
            cx.debug_bounds("window-caption").unwrap().size.height,
            px(56.)
        );
        assert!(cx.debug_bounds("window-divider").is_some());
        for id in ["button-reset-title-divider", "button-reset-sidebar-border"] {
            click(cx, id);
            draw(cx, 180);
        }
        choose(cx, "setting-control-title-bar-height", "home enter");
        assert_eq!(preferences(cx), WindowChrome::default());
        assert_eq!(cx.debug_bounds("window-content").unwrap().top(), px(36.));
        assert!(cx.debug_bounds("window-divider").is_none());
        key(cx, "escape");
        draw(cx, 400);
        assert!(cx.debug_bounds(AREA).is_some());
    });
}

#[test]
fn detail_favorite_keeps_its_burst_inside_the_scroll_clip() {
    demo("button", |view, cx| {
        for split in [false, true] {
            cx.update(|_, cx| {
                view.update(cx, |ui, cx| {
                    ui.model_mut().preferences.profile.options.split_details = split;
                    cx.notify();
                })
            });
            for scale in [1., 1.25, 1.5, 2.] {
                cx.simulate_scale_factor_change(scale);
                draw(cx, 0);
                draw(cx, 350);
                let clip = cx.debug_bounds("gallery-scroll-details").unwrap();
                let button = cx.debug_bounds("detail-favorite").unwrap();
                // A compact spark travels 22 px and its rotated corner adds 5 px.
                let center = button.center();
                assert!(
                    center.y - clip.top() >= px(27.),
                    "{split} {scale}: {button:?} {clip:?}"
                );
                assert!(clip.right() - center.x >= px(27.));
            }
            let saved =
                |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().favorites.contains("button"));
            let before = saved(cx);
            click(cx, "detail-favorite");
            assert_ne!(saved(cx), before);
        }
    });
}

#[test]
fn window_detail_split_resizes_and_falls_back_in_small_windows() {
    demo("button", |_, cx| {
        key(cx, "ctrl-,");
        draw(cx, 350);
        key(cx, "ctrl-f");
        cx.simulate_input("详情分栏");
        draw(cx, 100);
        click(cx, "setting-control-split-details");
        key(cx, "ctrl-,");
        draw(cx, 400);
        let (preview, code) = (
            cx.debug_bounds(AREA).unwrap(),
            cx.debug_bounds("gallery-code-panel").unwrap(),
        );
        assert!(preview.right() < code.left(), "{preview:?}, {code:?}");
        let divider = point((preview.right() + code.left()) / 2., preview.center().y);
        drag_to(cx, divider, divider + point(px(30.), px(0.)));
        assert!(cx.debug_bounds(AREA).unwrap().size.width > preview.size.width);
        cx.simulate_resize(size(px(820.), px(560.)));
        draw(cx, 350);
        assert!(
            cx.debug_bounds(AREA).unwrap().bottom()
                < cx.debug_bounds("gallery-code-panel").unwrap().top()
        );
        cx.simulate_resize(size(px(1200.), px(808.)));
        draw(cx, 350);
        assert!(
            cx.debug_bounds(AREA).unwrap().right()
                < cx.debug_bounds("gallery-code-panel").unwrap().left()
        );
    });
}

#[test]
fn window_sidebar_toggle_preserves_the_page_and_search_shortcuts() {
    gallery_scenario("button", |view, cx| {
        let initial = cx.debug_bounds("window-content").unwrap();
        click(cx, "button-toggle-sidebar");
        assert!(cx.debug_bounds("window-sidebar").is_none());
        assert!(cx.debug_bounds("window-content").unwrap().size.width > initial.size.width);
        let search_top = cx.debug_bounds("page-search").unwrap().top();
        let preview = cx.debug_bounds(AREA).unwrap();
        key(cx, "ctrl-,");
        for ms in [0, 60, 290] {
            draw(cx, ms);
            assert!(cx.debug_bounds("gallery-settings").is_some());
            assert_eq!(cx.debug_bounds("page-search").unwrap().top(), search_top);
        }
        key(cx, "escape");
        for ms in [0, 60, 290] {
            draw(cx, ms);
            assert_eq!(cx.debug_bounds("page-search").unwrap().top(), search_top);
            assert_eq!(cx.debug_bounds(AREA), Some(preview));
        }
        click(cx, "button-toggle-sidebar");
        draw(cx, 350);
        assert_eq!(cx.debug_bounds("window-content"), Some(initial));
        assert!(cx.debug_bounds("window-sidebar").is_some());
        key(cx, "ctrl-f");
        cx.simulate_input("Button");
        draw(cx, 30);
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx).model().search.read(cx).value().as_ref(),
                "Button"
            )
        });
    });
}

#[test]
fn window_combinations_preserve_gutters_and_toolbar_alignment() {
    use elegant_ui::component::{WindowChrome, WindowContent, WindowSidebar, WindowStyle};

    fn check(
        view: &Entity<View>,
        cx: &mut Ui,
        chrome: WindowChrome,
        viewport: gpui_kit::Size<Pixels>,
    ) {
        cx.update(|_, cx| {
            view.update(cx, |ui, cx| {
                ui.model_mut().preferences.profile.options.chrome = chrome;
                cx.notify();
            })
        });
        draw(cx, 0);
        let sidebar = cx.debug_bounds("window-sidebar").unwrap();
        let content = cx.debug_bounds("window-content").unwrap();
        let page = cx.debug_bounds("gallery-settings").unwrap();
        let nav = cx.debug_bounds("gallery-nav-all").unwrap();
        let search = cx.debug_bounds("page-search").unwrap();
        let toggle = cx.debug_bounds("button-toggle-sidebar").unwrap();
        let name = cx.debug_bounds("gallery-window-title").unwrap();
        let settings = cx.debug_bounds("gallery-preferences").unwrap();
        let floating = chrome.sidebar_style() == WindowSidebar::Floating;
        let edge = nav.left() - sidebar.left();
        assert_eq!(edge, px(8.));
        assert_eq!(sidebar.right() - nav.right(), edge);
        assert_eq!(nav.top() - content.top(), px(12.));
        let scroll = cx.debug_bounds("gallery-scroll-settings-scroll").unwrap();
        let above = search.top() - page.top();
        let below = scroll.top() - search.bottom();
        assert!(
            above >= px(12.) && below >= px(12.),
            "{chrome:?}: {above:?} {below:?}"
        );
        assert!((above - below).abs() <= px(1.));
        assert_eq!(settings.left(), nav.left());
        assert_eq!(settings.right(), nav.right());
        assert!((toggle.center().x - sidebar.left() - px(28.)).abs() <= px(0.5));
        assert_eq!(toggle.size.width, px(28.));
        assert!((name.left() - sidebar.left() - px(46.)).abs() <= px(1.));
        let gutter = chrome.content_margin.map_or_else(
            || {
                if floating
                    || chrome.content_style() == WindowContent::Card
                    || (chrome.style == WindowStyle::Card && chrome.content.is_none())
                {
                    px(8.)
                } else {
                    px(0.)
                }
            },
            |n| px(n as f32),
        );
        if floating {
            assert_eq!(sidebar.top(), content.top(), "{chrome:?}");
            assert_eq!(sidebar.bottom(), content.bottom(), "{chrome:?}");
            assert_eq!(sidebar.left(), gutter);
        } else {
            assert_eq!(sidebar.left(), px(0.));
            assert_eq!(sidebar.top(), chrome.height());
        }
        assert_eq!(content.left() - sidebar.right(), gutter, "{chrome:?}");
        assert_eq!(viewport.width - content.right(), gutter);
        assert_eq!(viewport.height - content.bottom(), gutter);
        assert_eq!(sidebar.right(), chrome.sidebar_extent(sidebar.size.width));
        let default_border = if floating {
            chrome.has_content_border()
        } else {
            chrome.style == WindowStyle::Separated
        };
        assert_eq!(
            cx.debug_bounds("window-sidebar-border").is_some(),
            chrome.sidebar_border.unwrap_or(default_border)
        );
        let expected = chrome.content_size(viewport, sidebar.size.width);
        assert!(
            (expected.width - page.size.width).abs() <= px(1.),
            "{chrome:?}: {expected:?} vs {page:?}"
        );
        assert!(
            (expected.height - page.size.height).abs() <= px(1.),
            "{chrome:?}: {expected:?} vs {page:?}"
        );
        assert!(
            (nav.center().y - search.center().y).abs() <= px(1.),
            "{chrome:?}: {nav:?} vs {search:?}"
        );
    }

    demo("button", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            for viewport in [size(px(1200.), px(808.)), size(px(820.), px(560.))] {
                cx.simulate_resize(viewport);
                for style in WindowStyle::ALL {
                    for sidebar in [WindowSidebar::Inline, WindowSidebar::Floating] {
                        for content in [
                            WindowContent::Plain,
                            WindowContent::Layer,
                            WindowContent::Card,
                        ] {
                            let base = WindowChrome {
                                style,
                                sidebar: Some(sidebar),
                                content: Some(content),
                                ..Default::default()
                            };
                            check(view, cx, base, viewport);
                            for (margin, radius, edge) in
                                [(0, 0, true), (12, 16, false), (24, 24, true)]
                            {
                                check(
                                    view,
                                    cx,
                                    WindowChrome {
                                        divider: Some(edge),
                                        sidebar_border: Some(!edge),
                                        content_border: Some(edge),
                                        content_margin: Some(margin),
                                        content_radius: Some(radius),
                                        ..base
                                    },
                                    viewport,
                                );
                            }
                        }
                    }
                }
            }
        }
    });
}

#[test]
fn navigation_can_scroll_the_last_category_fully_into_view() {
    use elegant_ui::component::{WindowChrome, WindowSidebar, WindowStyle};
    use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase};
    gallery_scenario("button", |view, cx| {
        let scroll = |cx: &mut Ui, delta: f32| {
            let position = center(cx, "gallery-navigation");
            cx.simulate_mouse_move(position, None, Default::default());
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            draw(cx, 100);
        };
        let last = "gallery-nav-monitors";
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            for style in WindowStyle::ALL {
                for sidebar in [WindowSidebar::Inline, WindowSidebar::Floating] {
                    cx.update(|_, cx| {
                        view.update(cx, |ui, cx| {
                            ui.model_mut().preferences.profile.options.chrome = WindowChrome {
                                sidebar: Some(sidebar),
                                ..style.into()
                            };
                            cx.notify();
                        })
                    });
                    draw(cx, 100);
                    scroll(cx, -2000.);
                    let viewport = cx.debug_bounds("gallery-navigation").unwrap();
                    let row = cx.debug_bounds(last).unwrap();
                    assert!(
                        (row.bottom() - viewport.bottom()).abs() <= px(1.),
                        "{style:?} {sidebar:?} at {scale}: {row:?} outside {viewport:?}"
                    );

                    // Activate a row whose bottom edge has been scrolled out of view.
                    scroll(cx, 10.);
                    let partial = cx.debug_bounds(last).unwrap();
                    assert!(
                        partial.bottom() > viewport.bottom()
                            && partial.center().y < viewport.bottom()
                    );
                    click(cx, last);
                    draw(cx, 400);
                    let selected = cx.debug_bounds(last).unwrap();
                    let highlight = cx.debug_bounds("gallery-nav-selection").unwrap();
                    let mark = cx.debug_bounds("nav-mark").unwrap();
                    assert!(
                        selected.bottom() <= viewport.bottom() + px(0.01),
                        "{selected:?} {viewport:?}"
                    );
                    assert!((highlight.bottom() - selected.bottom()).abs() <= px(1.));
                    assert!((mark.center().y - selected.center().y).abs() <= px(1.));
                    assert!(
                        viewport.bottom() < cx.debug_bounds("gallery-preferences").unwrap().top()
                    );
                }
            }
        }
    });
}

#[test]
fn window_navigation_leading_space_scrolls_with_the_first_row() {
    use elegant_ui::component::WindowSidebar;
    use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase};
    demo("button", |view, cx| {
        cx.update(|_, cx| {
            view.update(cx, |ui, cx| {
                ui.model_mut().preferences.profile.options.chrome.sidebar =
                    Some(WindowSidebar::Floating);
                cx.notify();
            })
        });
        draw(cx, 100);
        let nav = cx.debug_bounds("gallery-navigation").unwrap();
        let start = cx.debug_bounds("gallery-nav-all").unwrap();
        assert_eq!(nav.top(), cx.debug_bounds("window-sidebar").unwrap().top());
        assert_eq!(start.top() - nav.top(), px(12.));
        let position = nav.center();
        cx.simulate_mouse_move(position, None, Default::default());
        for delta in [-16., 16.] {
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            });
            draw(cx, 100);
            let row = cx.debug_bounds("gallery-nav-all").unwrap();
            if delta < 0. {
                assert!(row.top() < nav.top());
            } else {
                assert_eq!(row.top(), start.top());
            }
        }
    });
}

#[test]
fn window_settings_combine_across_presets_and_reset() {
    use elegant_ui::component::{
        TitleBarStyle, WindowChrome, WindowContent, WindowSidebar, WindowStyle,
    };
    demo("button", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        let filter = |cx: &mut Ui, text: &str| {
            key(cx, "ctrl-f");
            cx.simulate_input(text);
            draw(cx, 80);
        };
        for (label, control, keys) in [
            ("标题栏样式", "setting-control-title-bar-style", "end enter"),
            ("侧栏布局", "setting-control-sidebar-style", "end enter"),
            (
                "内容区样式",
                "setting-control-content-style",
                "home down down enter",
            ),
            (
                "内容区外边距",
                "setting-control-content-margin",
                "end enter",
            ),
            (
                "内容区圆角",
                "setting-control-content-radius",
                "end up enter",
            ),
            ("窗口样式", "setting-control-window-style", "end enter"),
        ] {
            filter(cx, label);
            click(cx, control);
            draw(cx, 180);
            key(cx, keys);
            draw(cx, 250);
        }
        filter(cx, "内容区边框");
        click(cx, "setting-control-content-border");
        draw(cx, 150);
        let saved = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().preferences.profile.options.chrome)
        };
        let chrome = saved(cx);
        assert_eq!(chrome.style, WindowStyle::Integrated);
        assert_eq!(chrome.title_bar, Some(TitleBarStyle::Separated));
        assert!(cx.debug_bounds("window-divider").is_some());
        assert_eq!(chrome.sidebar, Some(WindowSidebar::Floating));
        assert_eq!(chrome.content, Some(WindowContent::Layer));
        assert_eq!(chrome.content_margin, Some(24));
        assert_eq!(chrome.content_radius, Some(20));
        assert_eq!(chrome.content_border, Some(true));
        let sidebar = cx.debug_bounds("window-sidebar").unwrap();
        let settings = cx.debug_bounds("gallery-settings").unwrap();
        assert_eq!(
            cx.debug_bounds("window-content").unwrap().top(),
            chrome.height() + px(24.)
        );
        assert_eq!(
            settings.size,
            chrome.content_size(size(px(1200.), px(808.)), sidebar.size.width)
        );
        assert!(sidebar.left() > px(0.) && sidebar.top() > chrome.height());
        click(cx, "button-restore-preferences");
        draw(cx, 260);
        click(cx, "confirm-panel");
        draw(cx, 350);
        assert_eq!(saved(cx), WindowChrome::default());
        assert!(cx.debug_bounds("window-divider").is_none());
    });
}

#[test]
fn window_layout_keeps_the_caption_clear_at_large_text_and_fractional_dpi() {
    use elegant_ui::{
        component::{WindowChrome, WindowStyle},
        theme,
    };
    demo("button", |view, cx| {
        cx.simulate_resize(size(px(820.), px(560.)));
        cx.update(|_, cx| cx.set_reduce_motion(true));
        theme::set_font_size(16.);
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            for style in WindowStyle::ALL {
                let chrome = WindowChrome::from(style);
                cx.update(|_, cx| {
                    view.update(cx, |ui, cx| {
                        ui.model_mut().preferences.profile.options.chrome = chrome;
                        cx.notify();
                    })
                });
                draw(cx, 0);
                let title = cx.debug_bounds("window-caption").unwrap();
                let search = cx.debug_bounds("page-search").unwrap();
                let version = cx.debug_bounds("title-version").unwrap();
                let toggle = cx.debug_bounds("button-theme").unwrap();
                let sidebar = cx.debug_bounds("window-sidebar").unwrap();
                let navigation = cx.debug_bounds("button-toggle-sidebar").unwrap();
                let name = cx.debug_bounds("gallery-window-title").unwrap();
                assert!(
                    navigation.center().x < sidebar.right() && navigation.right() < name.left()
                );
                assert!(name.size.width > px(0.) && name.right() < version.left());
                assert_eq!(sidebar.top(), title.bottom());
                assert!(
                    version.right() < toggle.left()
                        && search.right() < cx.debug_bounds("button-inspect").unwrap().left(),
                    "{style:?} scale={scale}"
                );
                assert_eq!(title.size.height, chrome.height());
                assert!(title.bottom() <= cx.debug_bounds("window-content").unwrap().top());
                assert!(search.top() > title.bottom() && search.size.width >= px(100.));
                #[cfg(windows)]
                {
                    let minimize = cx.debug_bounds("caption-minimize").unwrap();
                    assert!(toggle.right() < minimize.left());
                    let spacing = minimize.center().x - toggle.center().x;
                    assert!((spacing - minimize.size.width).abs() <= px(1.));
                    assert_eq!(minimize.size.height, title.size.height);
                }
            }
        }
        theme::set_font_size(theme::base_font_size());
    });
}

#[test]
fn preferences_filter_toggle_and_return_to_detail() {
    demo("pill", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        assert!(cx.debug_bounds("gallery-settings").is_some());
        click(cx, "setting-control-fps");
        assert!(cx.debug_bounds("gallery-fps").is_none());
        key(cx, "ctrl-f");
        cx.simulate_input("界面动画");
        draw(cx, 0);
        draw(cx, 20);
        assert!(cx.debug_bounds("setting-control-theme").is_none());
        let toggle = cx
            .debug_bounds("setting-control-motion")
            .expect("filtered toggle");
        cx.simulate_click(
            point(toggle.right() - px(18.), toggle.center().y),
            Default::default(),
        );
        draw(cx, 0);
        cx.update(|_, cx| assert!(cx.reduce_motion()));
        click(cx, "button-restore-preferences");
        draw(cx, 260);
        click(cx, "confirm-panel");
        draw(cx, 350);
        assert!(cx.debug_bounds("gallery-fps").is_some());
        cx.update(|_, cx| {
            assert!(!cx.reduce_motion());
            assert_eq!(
                view.read(cx).model().preferences.profile.options,
                super::preferences::Options::default()
            );
        });
        key(cx, "escape");
        key(cx, "escape");
        draw(cx, 500);
        assert!(cx.debug_bounds("gallery-settings").is_none());
        assert!(cx.debug_bounds(AREA).is_some());
    });
}

#[test]
fn settings_empty_state_clears_the_filter_and_restores_focus() {
    demo("input", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        key(cx, "ctrl-f");
        cx.simulate_input("no-match-91234");
        draw(cx, 20);
        assert!(cx.debug_bounds("setting-control-theme").is_none());
        click(cx, "button-clear-settings-search");
        draw(cx, 20);
        assert!(cx.debug_bounds("setting-control-theme").is_some());
        cx.simulate_input("界面动画");
        draw(cx, 20);
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx)
                    .model()
                    .preferences
                    .query
                    .read(cx)
                    .value()
                    .as_ref(),
                "界面动画"
            )
        });
    });
}

#[test]
fn preferences_support_small_windows_and_font_preview() {
    demo("input", |_, cx| {
        cx.simulate_resize(size(px(820.), px(560.)));
        draw(cx, 0);
        key(cx, "ctrl-,");
        draw(cx, 350);
        for dpi in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(dpi);
            draw(cx, 0);
            let settings = cx.debug_bounds("gallery-settings").unwrap();
            let header = cx.debug_bounds("button-restore-preferences").unwrap();
            assert!(settings.contains(&header.center()));
            assert!(
                cx.debug_bounds("title-version").unwrap().right()
                    < cx.debug_bounds("page-search").unwrap().left()
            );
        }
        key(cx, "ctrl-f");
        cx.simulate_input("等宽字体");
        draw(cx, 0);
        draw(cx, 20);
        click(cx, "setting-control-mono");
        draw(cx, 320);
        assert!(cx.debug_bounds(PANEL).is_some());
        click(cx, "cancel-panel");
        draw(cx, 320);
        assert!(cx.debug_bounds(PANEL).is_none());
        assert!(cx.debug_bounds("font-preview").is_some());
    });
}

#[test]
fn frame_rate_picker_and_custom_input_update_the_active_policy() {
    use elegant_ui::motion::FrameRate;
    demo("clock", |_, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        key(cx, "ctrl-f");
        cx.simulate_input("帧率");
        draw(cx, 40);
        let picker = "setting-control-frame-rate";
        for (keys, expected) in [
            ("home down enter", FrameRate::PowerSaver),
            ("home down down enter", FrameRate::Balanced),
            ("end up enter", FrameRate::Smooth),
            ("end enter", FrameRate::Custom(120)),
        ] {
            click(cx, picker);
            draw(cx, 180);
            key(cx, keys);
            draw(cx, 250);
            cx.update(|_, cx| assert_eq!(FrameRate::current(cx), expected));
        }
        click(cx, "setting-control-custom-fps");
        key(cx, "ctrl-a");
        cx.simulate_input("75");
        key(cx, "enter");
        draw(cx, 150);
        cx.update(|_, cx| assert_eq!(FrameRate::current(cx), FrameRate::Custom(75)));
        click(cx, picker);
        draw(cx, 180);
        key(cx, "home enter");
        draw(cx, 250);
        cx.update(|_, cx| assert_eq!(FrameRate::current(cx), FrameRate::Auto));
        assert!(cx.debug_bounds("setting-control-custom-fps").is_none());
    });
}

#[test]
fn preferences_keep_individual_motion_choices_when_globally_disabled() {
    demo("clock", |view, cx| {
        use elegant_ui::motion::Preferences;
        click(cx, "gallery-preferences");
        draw(cx, 350);
        key(cx, "ctrl-f");
        cx.simulate_input("动画");
        draw(cx, 0);
        draw(cx, 40);
        let toggle = |cx: &mut Ui, id| {
            let b = cx.debug_bounds(id).unwrap();
            cx.simulate_click(point(b.right() - px(18.), b.center().y), Default::default());
            draw(cx, 200);
        };
        toggle(cx, "setting-control-icons");
        cx.update(|_, cx| assert!(!Preferences::icons_enabled(cx)));
        toggle(cx, "setting-control-motion");
        toggle(cx, "setting-control-icons");
        cx.update(|_, cx| {
            assert!(!Preferences::charts_enabled(cx));
            assert!(!Preferences::current(cx).icons);
        });
        toggle(cx, "setting-control-motion");
        cx.update(|_, cx| {
            assert!(Preferences::charts_enabled(cx));
            assert!(!Preferences::icons_enabled(cx));
            assert!(
                view.read(cx)
                    .model()
                    .preferences
                    .profile
                    .options
                    .page_transitions
            );
        });
    });
}

#[test]
fn inspector_changes_rust_in_place_and_resets_without_leaking_between_entries() {
    demo("button", |view, cx| {
        click(cx, "button-inspect");
        draw(cx, 350);
        let code = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        assert!(code(cx).contains("Button::new"));
        assert!(cx.debug_bounds("inspector-state").is_some());
        click(cx, "inspector-disabled");
        assert!(code(cx).contains(".disabled(true)"));
        click(cx, "inspector-busy");
        assert!(code(cx).contains(".loading(true)"));
        click(cx, "inspector-text");
        cx.simulate_input("a\"b");
        draw(cx, 10);
        assert!(code(cx).contains("a\\\"b"));
        click(cx, "button-inspector-reset");
        assert!(code(cx).contains(".disabled(false)"));
        click(cx, "button-inspect");
        assert!(cx.debug_bounds(AREA).is_some());
    });
}

#[test]
fn inspector_events_follow_developer_mode_while_configuring_a_control() {
    demo("switch", |_, cx| {
        let toggle_mode = |cx: &mut Ui| {
            click(cx, "gallery-preferences");
            draw(cx, 350);
            key(cx, "ctrl-f");
            cx.simulate_input("开发者模式");
            draw(cx, 0);
            draw(cx, 20);
            click(cx, "setting-control-developer-mode");
            key(cx, "escape escape");
            draw(cx, 500);
        };
        click(cx, "button-inspect");
        draw(cx, 350);
        assert!(cx.debug_bounds("inspector-state").is_none());
        assert!(cx.debug_bounds("button-events").is_none());
        click(cx, "inspector-disabled");
        toggle_mode(cx);
        click(cx, "button-events");
        assert!(cx.debug_bounds("inspector-events-empty").is_some());
        click(cx, "inspector-disabled");
        assert!(cx.debug_bounds("inspector-events-empty").is_none());
        click(cx, "button-clear-log");
        assert!(cx.debug_bounds("inspector-events-empty").is_some());
        click(cx, "inspector-disabled");
        toggle_mode(cx);
        assert!(cx.debug_bounds("button-events").is_none());
        assert!(cx.debug_bounds("inspector-events").is_none());
        toggle_mode(cx);
        click(cx, "button-events");
        assert!(cx.debug_bounds("inspector-events-empty").is_some());
    });
}

#[test]
fn every_inspector_renders_and_exports_at_minimum_window_size() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| elegant_ui::set_reduce_motion(true, cx));
    let mut root = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| gallery(w, cx));
        root = Some(view.clone());
        base::Root::new(view, w, cx)
    });
    let view = root.unwrap();
    cx.simulate_resize(size(px(820.), px(560.)));
    cx.simulate_accessibility_activation();
    for entry in ENTRIES {
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                open(ui, entry, w, cx);
                super::inspector::toggle(ui, entry, w, cx);
            })
        });
        draw(cx, 0);
        draw(cx, 40);
        let bounds = cx.debug_bounds("live-preview").expect(entry.id);
        assert!(
            bounds.left() >= px(super::SIDE) && bounds.right() <= px(820.),
            "{} {bounds:?}",
            entry.id
        );
        let before = cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code());
        assert!(before.contains("pub fn sample"));
        cx.update(|_, cx| view.update(cx, super::inspector::toggle_border));
        draw(cx, 0);
        let after = cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code());
        assert_ne!(before, after, "{}", entry.id);
        assert!(after.contains(".border_1()"));
        println!("INSPECT {}", entry.id);
    }
}

#[test]
fn gallery_scroll_glides_then_yields_to_pixel_input() {
    use gpui_kit::{ScrollDelta, ScrollEvent, TouchPhase};
    demo("pill", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 350);
        let position = center(cx, "setting-control-fps");
        cx.simulate_mouse_move(position, None, Default::default());
        let wheel = |cx: &mut Ui, delta| {
            cx.simulate_event(ScrollEvent {
                position,
                delta,
                touch_phase: TouchPhase::Moved,
                ..Default::default()
            })
        };
        let y = |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().preferences.offset());
        wheel(cx, ScrollDelta::Lines(point(0., -4.)));
        draw(cx, 0);
        let start = y(cx);
        draw(cx, 60);
        let middle = y(cx);
        draw(cx, 230);
        let end = y(cx);
        assert!(
            start > middle && middle > end,
            "{start:?} {middle:?} {end:?}"
        );
        wheel(cx, ScrollDelta::Lines(point(0., -4.)));
        draw(cx, 25);
        wheel(cx, ScrollDelta::Pixels(point(px(0.), px(6.))));
        draw(cx, 15);
        let precise = y(cx);
        draw(cx, 400);
        assert_eq!(y(cx), precise);
    });
}

#[test]
fn suite_grid_paste_validates_the_whole_rectangle_before_writing() {
    demo("data_grid", |view, cx| {
        let grid = cx.update(|_, cx| view.read(cx).model().examples.suite.grid.clone());
        cx.update(|_, cx| {
            grid.update(cx, |model, cx| {
                assert!(model.paste_tsv("changed\t20\nnext\tinvalid", cx).is_err());
                assert_eq!(model.cell(0, 0), Some("画板"));
                assert!(model.error().unwrap().contains("R2 C2"));
                model.paste_tsv("A\t22\r\nB\t35", cx).unwrap();
                assert_eq!(model.cell(1, 1), Some("35"));
                assert!(model.paste_tsv("a\tb\tc\td", cx).is_err());
                assert_eq!(model.cell(0, 0), Some("A"));
            })
        });
        click(cx, "edit-cell-0-1");
        key(cx, "enter");
        cx.simulate_input("72");
        key(cx, "enter");
        cx.update(|_, cx| assert_eq!(grid.read(cx).cell(0, 1), Some("72")));
    });
}
#[test]
fn suite_tour_steps_and_timeline_expansion() {
    demo("tour", |view, cx| {
        click(cx, "button-start-tour");
        draw(cx, 200);
        click(cx, "button-tour-next");
        cx.update(|_, cx| assert_eq!(view.read(cx).model().examples.suite.step, Some(1)));
        click(cx, "button-tour-back");
        click(cx, "button-tour-close");
        cx.update(|_, cx| assert!(view.read(cx).model().examples.suite.step.is_none()));
    });
    demo("event_timeline", |view, cx| {
        let at = center(cx, AREA) - point(px(0.), px(26.));
        cx.simulate_click(at, Default::default());
        draw(cx, 300);
        cx.update(|_, cx| assert!(!view.read(cx).model().examples.suite.expanded.is_empty()));
    });
}
#[test]
fn suite_completion_mask_and_drop_zone() {
    demo("auto_complete", |view, cx| {
        click(cx, AREA);
        cx.simulate_input("Ele");
        draw(cx, 20);
        draw(cx, 180);
        click(cx, "suggestion-0");
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx)
                    .model()
                    .examples
                    .suite
                    .completion
                    .read(cx)
                    .value()
                    .as_ref(),
                "ElegantUI"
            )
        });
    });
    demo("masked_input", |view, cx| {
        click(cx, AREA);
        cx.simulate_input("AB1234");
        draw(cx, 40);
        cx.update(|_, cx| {
            assert_eq!(
                view.read(cx)
                    .model()
                    .examples
                    .suite
                    .mask
                    .read(cx)
                    .value()
                    .as_ref(),
                "AB-1234"
            )
        });
    });
    demo("file_drop_zone", |view, cx| {
        click(cx, "button-browse-files");
        cx.update(|_, cx| assert_eq!(view.read(cx).model().examples.suite.percent, 25.));
    });
}

#[test]
fn animation_lab_can_pause_step_and_reset() {
    demo("button", |_, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 360);
        key(cx, "ctrl-f");
        cx.simulate_input("动效实验室");
        draw(cx, 0);
        draw(cx, 180);
        click(cx, "button-lab-play");
        draw(cx, 160);
        let first = center(cx, "lab-marker");
        draw(cx, 190);
        assert_ne!(first, center(cx, "lab-marker"));
        click(cx, "button-lab-play");
        let paused = center(cx, "lab-marker");
        draw(cx, 140);
        assert_eq!(paused, center(cx, "lab-marker"));
        click(cx, "button-lab-step");
        assert_ne!(paused, center(cx, "lab-marker"));
        click(cx, "button-lab-reset");
        assert!(center(cx, "lab-marker").x < first.x);
    });
}

#[test]
fn menu_exit_is_passive_and_rapid_reopen_cancels_it() {
    demo("flyout", |_, cx| {
        click(cx, AREA);
        draw(cx, 200);
        key(cx, "escape");
        assert!(cx.debug_bounds(MENU).is_none());
        assert!(cx.debug_bounds("exiting-menu").is_some());
        click(cx, AREA);
        draw(cx, 200);
        assert!(cx.debug_bounds(MENU).is_some());
        assert!(cx.debug_bounds("exiting-menu").is_none());
        key(cx, "escape");
        draw(cx, 180);
        assert!(cx.debug_bounds("exiting-menu").is_none());
    });
}

#[test]
fn inspector_select_preview_commits_stable_keys_and_keeps_escape_passive() {
    demo("select", |view, cx| {
        click(cx, "button-inspect");
        draw(cx, 400);
        let read = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        assert!(read(cx).contains("Select::new"));
        assert!(!read(cx).contains("elegant_ui_gallery::"));
        click(cx, "inspector-clear");
        click(cx, "inspector-variable");
        click(cx, "inspector-search");
        draw(cx, 250);
        let before = read(cx);
        assert!(
            before.contains(".on_clear(")
                && before.contains(".search_placeholder(")
                && before.contains(".variable_item_height(true)")
        );
        click(cx, "select-trigger");
        draw(cx, 220);
        key(cx, "escape");
        draw(cx, 240);
        assert_eq!(read(cx), before);
        click(cx, "select-trigger");
        draw(cx, 250);
        click(cx, "choice-face-2");
        draw(cx, 250);
        assert!(read(cx).contains("Some(SharedString::from(\"svg\"))"));
        let clear = cx.debug_bounds("select-trigger").unwrap();
        cx.simulate_click(
            point(clear.right() - px(17.), clear.center().y),
            Default::default(),
        );
        draw(cx, 250);
        assert!(read(cx).contains("|_, _| None"));
        click(cx, "inspector-disabled");
        click(cx, "select-trigger");
        draw(cx, 200);
        assert!(cx.debug_bounds("choice-body").is_none());
        click(cx, "button-inspector-reset");
        draw(cx, 100);
        assert!(read(cx).contains("Some(SharedString::from(\"jpeg\"))"));
    });
}

#[test]
fn inspector_api_categories_render_and_are_reachable_from_the_keyboard() {
    demo("button", |_, cx| {
        click(cx, "button-inspect");
        draw(cx, 300);
        for tab in [
            "button-config-tab-1",
            "button-config-tab-2",
            "button-config-tab-3",
            "button-config-tab-4",
            "button-config-tab-5",
            "button-config-tab-6",
            "button-config-tab-0",
        ] {
            click(cx, tab);
            draw(cx, 90);
            let panel = cx.debug_bounds("inspector-panel").unwrap();
            assert!(panel.size.width > px(240.));
        }
        key(cx, "tab shift-tab");
        assert!(cx.debug_bounds("inspector-disabled").is_some());
    });
}

#[test]
fn inspector_option_rows_edit_reorder_disable_and_reset() {
    demo("select", |view, cx| {
        click(cx, "button-inspect");
        draw(cx, 320);
        let read = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        let original = read(cx);
        click(cx, "button-config-tab-7");
        draw(cx, 240);
        click(cx, "button-choice-up-1");
        draw(cx, 100);
        let next = read(cx);
        assert!(next.find(".item(\"jpeg\"").unwrap() < next.find(".item(\"png\"").unwrap());
        assert!(next.contains("Some(SharedString::from(\"jpeg\"))"));
        click(cx, "button-choice-disable-0");
        draw(cx, 150);
        assert!(read(cx).contains(".item_disabled(\"jpeg\""));
        assert!(read(cx).contains("|_, _| None"));
        click(cx, "button-choice-del-0");
        draw(cx, 150);
        assert!(!read(cx).contains(".item_disabled(\"jpeg\""));
        click(cx, "button-choice-new");
        draw(cx, 100);
        assert!(read(cx).contains("item4"));
        click(cx, "button-choice-reset");
        draw(cx, 110);
        assert_eq!(read(cx), original);
    });
}

#[test]
fn gallery_language_survives_navigation_and_both_names_remain_searchable() {
    let _locale = super::locale::test_locale_guard();
    demo("select", |view, cx| {
        click(cx, "gallery-preferences");
        draw(cx, 300);
        click(cx, "setting-control-language");
        draw(cx, 150);
        key(cx, "end enter");
        draw(cx, 300);
        assert!(super::locale::english());
        assert_eq!(super::Section::Settings.title(), "Settings");
        let entry = ENTRIES.iter().find(|e| e.id == "select").unwrap();
        assert_eq!(entry.display_title(), "Select");
        assert_eq!(
            cx.update(|_, cx| view.read(cx).model().examples.integrations.tabs[0]),
            "Home"
        );
        assert!(entry.matches(&["下拉选择".to_string()]));
        assert!(entry.matches(&["format".to_string()]));
        key(cx, "escape");
        draw(cx, 280);
        click(cx, "button-inspect");
        draw(cx, 240);
        assert!(cx.debug_bounds("inspector-search").is_some());
        assert!(cx.update(|_, cx| view.read(cx).model().preferences.profile.options.english));
        let code = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        assert!(code(cx).contains("JPEG image"));
        click(cx, "inspector-text");
        key(cx, "ctrl-a");
        cx.simulate_input("Custom field");
        draw(cx, 70);
        assert!(code(cx).contains("Custom field"));
        click(cx, "gallery-preferences");
        draw(cx, 300);
        click(cx, "setting-control-language");
        draw(cx, 150);
        key(cx, "home enter");
        draw(cx, 260);
        assert!(!super::locale::english());
        key(cx, "escape");
        draw(cx, 220);
        assert_eq!(
            cx.update(|_, cx| view.read(cx).model().examples.integrations.tabs[0]),
            "首页"
        );
        assert!(code(cx).contains("Custom field"));
        assert!(code(cx).contains("JPEG 图像"));
    });
}

fn touch(cx: &mut Ui, id: u64, phase: gpui_kit::TouchPhase, position: Point<Pixels>) {
    cx.simulate_event(gpui_kit::TouchEvent {
        id: gpui_kit::TouchId(id),
        phase,
        position,
        ..Default::default()
    });
    draw(cx, 16);
}

#[test]
fn touch_drag_keeps_the_grab_outside_the_divider_and_rolls_back_on_cancel() {
    use gpui_kit::TouchPhase::*;
    demo("divider", |view, cx| {
        let width =
            |cx: &mut Ui| cx.update(|_, cx| view.read(cx).model().examples.inputs.divider.width());
        for (id, scale) in [(1, 1.), (3, 1.5), (5, 2.)] {
            cx.simulate_scale_factor_change(scale);
            draw(cx, 120);
            let initial = width(cx);
            let start = center(cx, "divider-divider");
            let moved = start + point(px(24.), px(0.));
            touch(cx, id, Started, start);
            touch(cx, id, Moved, moved);
            assert_eq!(width(cx), initial - px(24.));
            touch(cx, id, Cancelled, moved);
            assert_eq!(width(cx), initial);
            let start = center(cx, "divider-divider");
            touch(cx, id + 1, Started, start);
            let end = start - point(px(12.), px(0.));
            touch(cx, id + 1, Moved, end);
            touch(cx, id + 1, Ended, end);
            assert_eq!(width(cx), initial + px(12.));
        }
    });
}

#[test]
fn touch_on_body_scrolls_without_claiming_a_drag() {
    use gpui_kit::TouchPhase::*;
    demo("scroll_thumb", |view, cx| {
        let offset = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().examples.inputs.scroll.offset().y)
        };
        let start = center(cx, AREA) + point(px(0.), px(28.));
        assert_eq!(offset(cx), px(0.));
        touch(cx, 10, Started, start);
        touch(cx, 10, Moved, start - point(px(0.), px(16.)));
        let end = start - point(px(0.), px(64.));
        touch(cx, 10, Moved, end);
        touch(cx, 10, Ended, end);
        assert!(offset(cx) < px(0.));
    });
}

#[test]
fn touch_resize_emits_one_commit_for_a_completed_change_and_none_for_cancel() {
    use gpui_kit::TouchPhase::*;
    use std::{cell::Cell, rc::Rc};
    demo("resize", |view, cx| {
        let commits = Rc::new(Cell::new(0usize));
        let events = commits.clone();
        let grid = cx.update(|_, cx| view.read(cx).model().examples.tables.resize.clone());
        let _sub = cx.update(|_, cx| {
            view.update(cx, |_, cx| {
                cx.subscribe(&grid, move |_, _, event, _| {
                    if matches!(event, elegant_ui::grid::GridEvent::ColumnsChanged) {
                        events.set(events.get() + 1);
                    }
                })
            })
        });
        let width = |cx: &mut Ui| cx.update(|_, cx| grid.read(cx).column_width(0).unwrap());
        let initial = width(cx);
        for (id, phase) in [(41, Cancelled), (42, Ended)] {
            let start = center(cx, "resize-col-0");
            let end = start + point(px(34.), px(4.));
            touch(cx, id, Started, start);
            touch(cx, id, Moved, end);
            assert_eq!(width(cx), initial + px(34.));
            touch(cx, id, phase, end);
            if phase == Cancelled {
                assert_eq!(width(cx), initial);
                assert_eq!(commits.get(), 0);
            } else {
                assert_eq!(width(cx), initial + px(34.));
                assert_eq!(commits.get(), 1);
            }
        }
    });
}

#[test]
fn inspector_searches_the_whole_icon_registry_and_resets_custom_color() {
    demo("button", |view, cx| {
        let code = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        click(cx, "button-inspect");
        draw(cx, 320);
        let initial = code(cx);
        click(cx, "inspector-icon");
        draw(cx, 200);
        assert!(cx.debug_bounds("choice-search").is_some());
        cx.simulate_input("PulseIcon");
        draw(cx, 180);
        key(cx, "enter");
        draw(cx, 260);
        assert!(code(cx).contains("PulseIcon"));
        click(cx, "inspector-color");
        draw(cx, 300);
        click(cx, "color-featured-0-1");
        draw(cx, 260);
        let changed = code(cx);
        assert!(changed.contains("0x13865a"), "{changed}");
        click(cx, "button-reset-accent");
        draw(cx, 120);
        assert!(!code(cx).contains(".accent("));
        assert!(code(cx).contains("PulseIcon"));
        click(cx, "button-inspector-reset");
        draw(cx, 120);
        assert_eq!(code(cx), initial);
    });
}

#[test]
fn inspector_announces_the_effective_choice_and_distinguishes_false_from_reset() {
    demo("form", |view, cx| {
        cx.simulate_accessibility_activation();
        click(cx, "button-inspect");
        draw(cx, 320);
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                let editor = ui.model_mut().inspector.as_mut().unwrap();
                assert!(editor.show_method("FormField", "required", w, cx));
                cx.notify();
            })
        });
        draw(cx, 120);
        let code = |cx: &mut Ui| {
            cx.update(|_, cx| view.read(cx).model().inspector.as_ref().unwrap().code())
        };
        let check = |cx: &mut Ui, value: &str, open: bool| {
            cx.update(|w, _| {
                let tree: serde_json::Value =
                    serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
                let nodes = tree["nodes"].as_object().unwrap();
                let label = super::locale::tr("参数值");
                let trigger = nodes
                    .values()
                    .map(|n| &n["aria"])
                    .find(|a| a["role"] == "ComboBox" && a["label"] == label)
                    .expect("inspector choice trigger");
                assert_eq!(trigger["value"], value, "{trigger}");
                assert_eq!(trigger["expanded"], open, "{trigger}");
                if open {
                    assert!(nodes.values().any(|n| {
                        let a = &n["aria"];
                        a["role"] == "ListBox" && a["label"] == label
                    }));
                    assert!(
                        nodes.values().any(|n| {
                            n["aria"]["role"] == "Status" && n["aria"]["label"] == "false"
                        }),
                        "the highlighted option is announced independently"
                    );
                    for (index, title) in [super::locale::tr("沿用示例"), "false", "true"]
                        .iter()
                        .enumerate()
                    {
                        let item = nodes
                            .values()
                            .map(|n| &n["aria"])
                            .find(|a| a["role"] == "ListBoxOption" && a["label"] == *title)
                            .expect("named option");
                        assert_eq!(item["position_in_set"], index);
                        assert_eq!(item["selected"], *title == value);
                    }
                }
            })
        };
        let initial = code(cx);
        let default = super::locale::tr("沿用示例");
        check(cx, default, false);
        click(cx, "surface-select-config-choice");
        draw(cx, 260);
        key(cx, "down");
        draw(cx, 120);
        check(cx, default, true);
        assert_eq!(code(cx), initial);
        key(cx, "enter");
        draw(cx, 260);
        check(cx, "false", false);
        assert!(code(cx).contains(".required(false)"));
        click(cx, "surface-select-config-choice");
        draw(cx, 260);
        click(cx, "surface-select-face-0");
        draw(cx, 260);
        check(cx, default, false);
        assert_eq!(code(cx), initial);
    });
}
