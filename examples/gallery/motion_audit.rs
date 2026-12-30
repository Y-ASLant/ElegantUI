//! Exercise the real Gallery view with GPUI input events and a controllable clock.
use super::{ENTRIES, base, gallery, open, ui};
use gpui_kit::{
    AppContext, Bounds, Hsla, MouseButton, Pixels, Point, TestAppContext, VisualTestContext, point,
    px, size,
};
use std::time::Duration;

pub(super) fn draw(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|w, cx| {
        w.simulate_next_frame(cx);
        w.refresh();
        w.draw(cx).clear(cx);
    });
}

type QuadSample = (i32, i32, i32, i32, Hsla, Hsla);

fn frame(cx: &mut VisualTestContext, area: Bounds<Pixels>) -> Vec<QuadSample> {
    cx.update(|w, _| {
        let scale = w.scale_factor();
        w.painted_quads()
            .into_iter()
            .filter_map(|q| {
                let b = q.bounds;
                let c = point(
                    px(b.center().x.as_f32() / scale),
                    px(b.center().y.as_f32() / scale),
                );
                area.contains(&c).then(|| {
                    (
                        f32::from(c.x - area.center().x) as i32,
                        f32::from(c.y - area.center().y) as i32,
                        (b.size.width.as_f32() / scale) as i32,
                        (b.size.height.as_f32() / scale) as i32,
                        q.background.as_solid().unwrap_or_default(),
                        q.border_color,
                    )
                })
            })
            .collect()
    })
}

#[test]
fn motion_sweep() {
    let mut verified = Vec::with_capacity(ENTRIES.len());
    for entry in ENTRIES {
        let mut app = TestAppContext::single();
        app.update(ui::init);
        app.update(|cx| cx.set_reduce_motion(false));
        let mut root = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let view = cx.new(|cx| {
                let mut ui = gallery(w, cx);
                open(&mut ui, entry, w, cx);
                ui
            });
            root = Some(view.clone());
            base::Root::new(view, w, cx)
        });
        let root = root.unwrap();
        cx.simulate_accessibility_activation();
        cx.simulate_resize(size(px(1200.), px(808.)));
        draw(cx, 0);
        draw(cx, 450);
        let area = cx.debug_bounds("gallery-detail-preview").expect(entry.id);
        let before = frame(cx, area);
        let target = target(entry.id, area, cx);
        assert!(area.contains(&target), "target outside {}", entry.id);
        cx.simulate_mouse_move(target, None, Default::default());
        draw(cx, 0);
        draw(cx, 90);
        let hover = frame(cx, area);
        draw(cx, 170);
        if matches!(
            entry.id,
            "input"
                | "textarea"
                | "search_field"
                | "combobox"
                | "select"
                | "date"
                | "number_input"
                | "timeline"
                | "reorder"
                | "wrap_order"
        ) {
            let over = frame(cx, area);
            assert_ne!(before, hover, "{} missing hover feedback", entry.id);
            assert_ne!(hover, over, "{} skipped hover transition", entry.id);
        }
        let moving = cx.update(|w, cx| w.simulate_next_frame(cx));
        cx.simulate_mouse_down(target, MouseButton::Left, Default::default());
        draw(cx, 16);
        let down = frame(cx, area);
        let end = if matches!(
            entry.id,
            "slider"
                | "timeline"
                | "divider"
                | "resizable"
                | "resize"
                | "scroll_thumb"
                | "elastic"
                | "reorder"
                | "wrap_order"
        ) {
            let dest = target
                + if matches!(
                    entry.id,
                    "scroll_thumb" | "elastic" | "reorder" | "wrap_order"
                ) {
                    point(px(0.), px(44.))
                } else {
                    point(px(32.), px(0.))
                };
            cx.simulate_mouse_move(dest, MouseButton::Left, Default::default());
            draw(cx, 45);
            dest
        } else {
            target
        };
        cx.simulate_mouse_up(end, MouseButton::Left, Default::default());
        draw(cx, 0);
        if matches!(
            entry.id,
            "input" | "search_field" | "input_event" | "textarea" | "input_group"
        ) {
            cx.simulate_input("A");
        }
        if entry.id == "interval_input" {
            cx.simulate_input("0");
        }
        if entry.id == "otp_input" {
            cx.simulate_keystrokes("1");
        }
        draw(cx, 70);
        let mid = frame(cx, area);
        draw(cx, 700);
        let settled = frame(cx, area);
        // Content-only actions can affect just one of these stages. For
        // plots the cursor itself may be the only overlay that changes.
        // The quad API cannot see glyphs, underlines or text. Verify the
        // published value for these actions instead of inferring it from color.
        match entry.id {
            _ if entry.module == "families" => cx.update(|_, cx| {
                let state = &root.read(cx).model().families;
                match entry.id {
                    "interval_input" => assert_eq!(state.interval.read(cx).value().len(), 3),
                    "format_select" => assert!(state.select_open),
                    "review_popover" => assert!(state.help),
                    "sync_switch" => assert!(state.sync),
                    "button_group" => assert_eq!(state.alignment, 1),
                    "toggle_button" => assert!(state.pinned),
                    "toggle_group" => assert_eq!(state.styles, [true, true, false]),
                    "input_group" => assert!(state.domain.read(cx).value().contains('A')),
                    "otp_input" => assert_eq!(state.code.read(cx).value().as_ref(), "1"),
                    "vertical_slider" => assert!(state.usage.read(cx).value().end() > 60.),
                    "progress_circle" => assert_eq!(state.progress, 80),
                    _ => panic!("missing state assertion for {}", entry.id),
                }
            }),
            "pagination" => {
                assert_ne!(before, hover, "pagination missing hover feedback");
                cx.update(|_, cx| assert_eq!(root.read(cx).model().examples.controls.page, 2));
            }
            "link" => cx.update(|_, cx| assert_eq!(root.read(cx).model().general.link_visits, 1)),
            "rating" => {
                cx.update(|_, cx| assert!((1..=5).contains(&root.read(cx).model().general.stars)))
            }
            // Label activation moves focus. The tab bar commits on release.
            "label" | "tab_bar" => assert_ne!(down, mid, "{} missing release feedback", entry.id),
            _ => assert_ne!(before, hover, "{} missing hover feedback", entry.id),
        }
        verified.push(serde_json::json!({
            "id": entry.id,
            "hover_changed": before != hover,
            "press_changed": hover != down,
            "release_changed": down != mid,
            "transition_changed": mid != settled,
            "settled_changed": before != settled,
            "value_checked": entry.module == "families" || matches!(entry.id, "link" | "rating" | "pagination"),
        }));
        if matches!(
            entry.id,
            "switch" | "toggle" | "segments" | "gauge" | "checkbox" | "radio" | "side_nav" | "tabs"
        ) {
            assert_ne!(mid, settled, "{} skipped the transition", entry.id);
        }
        println!(
            "CASE {} {}{}{}{}{} {}",
            entry.id,
            u8::from(before != hover),
            u8::from(hover != down),
            u8::from(down != mid),
            u8::from(mid != settled),
            u8::from(before != settled),
            moving
        );
        cx.simulate_mouse_move(point(px(204.), px(185.)), None, Default::default());
        cx.update(|_, cx| cx.set_reduce_motion(true));
        draw(cx, 0);
    }
    assert!(
        verified
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .eq(include_str!("../../tests/visual/entries.txt").lines())
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual/states");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("interactions.json"),
        serde_json::to_vec_pretty(&verified).unwrap(),
    )
    .unwrap();
}

// Positions relative to the preview centre, in logical pixels on GPUI's
// test platform. Aim at a non-selected option or a drag handle when needed.
fn target(id: &str, area: Bounds<Pixels>, cx: &mut VisualTestContext) -> Point<Pixels> {
    if id == "vertical_slider" {
        let track = cx.debug_bounds("vertical-usage").expect(id);
        return point(track.center().x, track.top() + track.size.height * 0.25);
    }
    let selector = match id {
        "pagination" => Some("pagination-next"),
        "progress_circle" => Some("button-advance-progress"),
        "tour" => Some("button-start-tour"),
        "file_drop_zone" => Some("button-browse-files"),
        "data_grid" => Some("edit-cell-0-1"),
        "breadcrumb" => Some("crumb-home"),
        "link" => Some("inline-link"),
        "separator" => Some("button-dash"),
        "group_box" => Some("switch-thumb"),
        "description_list" => Some("button-orientation"),
        "hover_card" => Some("button-profile"),
        "status_bar" => Some("button-online"),
        "live_region" => Some("button-announce"),
        "marker" => Some("button-marker-toggle"),
        "shimmer_text" => Some("button-shimmer-toggle"),
        "message" => Some("button-reply"),
        "message_scroller" => Some("button-append"),
        "plot_primitives" => Some("button-new-bars"),
        "side_sheet" => Some("button-show-sheet"),
        "toolbar_group" => Some("button-bold"),
        "speech_input" => Some("speech-control"),
        "alert" => Some("alert-close"),
        "tag" => Some("tag-remove"),
        "stepper" => Some("step-up"),
        "date" | "date_range" => Some("date-trigger"),
        "color" => Some("color-trigger"),
        "select" | "keyed" => Some("select-trigger"),
        _ => None,
    };
    if let Some(selector) = selector {
        return cx.debug_bounds(selector).expect(id).center();
    }
    super::motion_tour::target(id, area)
}

// Scrolling the icon catalog exercises its real virtualization, hit testing
// and hover listeners. Avoid clicking here since a click copies the name.
#[test]
fn motion_sweep_icons() {
    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let gallery = cx.new(|cx| {
            let mut ui = gallery(w, cx);
            super::switch_section(&mut ui, super::Section::Icons, w, cx);
            ui
        });
        view = Some(gallery.clone());
        base::Root::new(gallery, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(size(px(1200.), px(808.)));
    draw(cx, 0);
    draw(cx, 500);
    let viewport = cx.debug_bounds("gallery-scroll-catalog").unwrap();
    let gutter = super::page_gutter(ui::component::WindowChrome::default());
    let columns = super::columns(f32::from(viewport.size.width - gutter * 2.), 140.);
    let outside = point(px(204.), px(175.));
    for (index, &(name, _)) in ui::assets::NAMES.iter().enumerate() {
        cx.simulate_mouse_move(outside, None, Default::default());
        if index % columns == 0 {
            let row = index / columns;
            cx.update(|_, cx| {
                let scroll = &view.read(cx).model().catalog_scroll;
                let top = px(row as f32 * (95. + super::GAP)).min(scroll.max_offset().y);
                scroll.set_offset(point(px(0.), -top));
            });
        }
        draw(cx, 800);
        let tile = cx.debug_bounds(name).expect(name);
        assert!(
            tile.top() >= viewport.top() && tile.bottom() <= viewport.bottom(),
            "{name} {tile:?}"
        );
        cx.simulate_mouse_move(tile.center(), None, Default::default());
        draw(cx, 60);
        cx.update(|w, cx| {
            assert!(
                w.simulate_next_frame(cx) > 0,
                "{name}: missing hover frames"
            )
        });
        draw(cx, 700);
        cx.update(|w, cx| assert_eq!(w.simulate_next_frame(cx), 0, "{name}: hover did not settle"));
        println!("ICON {name} hover + idle");
    }
}
