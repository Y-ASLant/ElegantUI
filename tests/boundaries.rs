//! Input composition, changing data, and virtual-window lifetime regressions.
#![cfg(feature = "ui-tests")]

use elegant_ui::{
    Surface,
    grid::{Grid, GridEvent},
    prelude::*,
    table::{Column, MetricTable, Row},
};
use kit::{EntityInputHandler, TestAppContext, VisualTestContext as Ui, point, size};
use std::{cell::RefCell, rc::Rc};

fn app() -> TestAppContext {
    let app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    app
}

fn draw(cx: &mut Ui) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.draw(cx).clear(cx);
    });
}

fn click(cx: &mut Ui, id: &'static str) {
    let at = cx.debug_bounds(id).expect(id).center();
    cx.simulate_click(at, Default::default());
    draw(cx);
}

fn key(cx: &mut Ui, key: &str) {
    cx.simulate_keystrokes(key);
    draw(cx);
}

fn preedit(input: &Entity<InputState>, cx: &mut Ui, text: &str) {
    cx.update(|w, cx| {
        input.update(cx, |i, cx| {
            i.focus(w, cx);
            i.replace_and_mark_text_in_range(None, text, None, w, cx);
            assert!(i.is_composing());
        });
    });
    draw(cx);
}

struct Query {
    input: Entity<InputState>,
    auto: bool,
    submitted: usize,
    confirmed: Vec<SharedString>,
    invalid: bool,
    x: f32,
    y: f32,
}

impl Render for Query {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .absolute()
            .left(px(self.x))
            .top(px(self.y))
            .w(px(260.));
        if self.auto {
            root =
                root.child(
                    AutoComplete::new(&self.input)
                        .items([
                            "night", "nick", "nine", "ninja", "ninety", "niche", "nice", "nifty",
                        ])
                        .on_confirm(cx.listener(|s, value: &SharedString, _, _| {
                            s.confirmed.push(value.clone())
                        })),
                );
        } else {
            let owner = cx.weak_entity();
            root = root.child(
                Form::new("save-form")
                    .child(
                        FormField::new()
                            .label("Name")
                            .required(true)
                            .when(self.invalid, |f| f.error("Use two letters"))
                            .child(
                                TextField::new(&self.input)
                                    .label("Name")
                                    .invalid(self.invalid),
                            ),
                    )
                    .on_submit("Save", move |_, cx| {
                        owner.update(cx, |s, _| s.submitted += 1).unwrap();
                    }),
            );
        }
        root
    }
}

fn query(app: &mut TestAppContext, auto: bool) -> (Entity<Query>, &mut Ui) {
    let (view, cx) = app.add_window_view(|w, cx| Query {
        input: cx.new(|cx| InputState::new(w, cx)),
        auto,
        submitted: 0,
        confirmed: Vec::new(),
        invalid: false,
        x: 16.,
        y: 12.,
    });
    cx.simulate_resize(size(px(480.), px(360.)));
    cx.update(|w, cx| view.read(cx).input.read(cx).focus_handle(cx).focus(w, cx));
    draw(cx);
    (view, cx)
}

#[test]
fn composing_does_not_submit_a_form_or_confirm_a_suggestion() {
    for auto in [false, true] {
        let mut app = app();
        let (view, cx) = query(&mut app, auto);
        let input = cx.update(|_, cx| view.read(cx).input.clone());
        preedit(&input, cx, "ni");
        for k in ["down", "enter"] {
            key(cx, k);
            cx.update(|_, cx| {
                assert_eq!(view.read(cx).submitted, 0);
                assert!(view.read(cx).confirmed.is_empty());
                assert!(input.read(cx).is_composing());
            });
        }
        key(cx, "escape");
        cx.update(|_, cx| {
            assert!(!input.read(cx).is_composing());
            assert!(input.read(cx).value().is_empty());
        });
        preedit(&input, cx, "ni");
        cx.update(|w, cx| input.update(cx, |i, cx| i.unmark_text(w, cx)));
        draw(cx);
        key(cx, "enter");
        cx.update(|_, cx| {
            let s = view.read(cx);
            assert_eq!(s.submitted, usize::from(!auto));
            if auto {
                assert_eq!(s.confirmed, [SharedString::from("night")]);
            }
        });
    }
}

#[test]
fn grid_editor_waits_for_composition_to_finish() {
    struct Sheet(Entity<DataGridState>);
    impl Render for Sheet {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DataGrid::new(&self.0)
        }
    }
    let mut app = app();
    let fields = Rc::new(RefCell::new(Vec::new()));
    let seen = fields.clone();
    let _subscription = app.update(|cx| {
        cx.observe_new::<InputState>(move |_, _, cx| seen.borrow_mut().push(cx.weak_entity()))
    });
    let (view, cx) = app.add_window_view(|w, cx| {
        Sheet(cx.new(|cx| DataGridState::new(["Name", "Size"], [["start", "5"]], w, cx)))
    });
    cx.update(|w, cx| view.read(cx).0.read(cx).focus_handle(cx).focus(w, cx));
    draw(cx);
    key(cx, "f2");
    let input = cx.update(|w, cx| {
        fields
            .borrow()
            .iter()
            .filter_map(|e| e.upgrade())
            .find(|e| e.read(cx).focus_handle(cx).is_focused(w))
            .expect("focused cell editor")
    });
    preedit(&input, cx, "ni");
    for stroke in ["enter", "tab"] {
        key(cx, stroke);
        cx.update(|w, cx| {
            let s = view.read(cx).0.read(cx);
            assert_eq!(s.cell(0, 0), Some("start"));
            assert_eq!(s.cursor(), (0, 0));
            assert!(input.read(cx).focus_handle(cx).is_focused(w));
        });
    }
    cx.update(|w, cx| input.update(cx, |i, cx| i.replace_text_in_range(None, "你", w, cx)));
    draw(cx);
    key(cx, "enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).0.read(cx).cell(0, 0), Some("你")));
}

#[test]
fn suggestions_flip_clamp_and_scroll_the_highlight_into_view() {
    let mut app = app();
    let (view, cx) = query(&mut app, true);
    for (x, y) in [(0., 12.), (276., 312.), (12., 165.)] {
        view.update(cx, |s, cx| {
            s.x = x;
            s.y = y;
            cx.notify();
        });
        draw(cx);
        let bounds = cx.debug_bounds("suggestions-list").unwrap();
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(480.),
            "{bounds:?}"
        );
        assert!(
            bounds.top() >= px(0.) && bounds.bottom() <= px(360.),
            "{bounds:?}"
        );
        assert!(
            bounds.bottom() <= px(y) || bounds.top() >= px(y + 32.),
            "{bounds:?}"
        );
    }
    for _ in 0..7 {
        key(cx, "down");
    }
    let last = cx.debug_bounds("suggestion-face-7").unwrap();
    let list = cx.debug_bounds("suggestions-list").unwrap();
    assert!(
        last.top() >= list.top() && last.bottom() <= list.bottom(),
        "{last:?} outside {list:?}"
    );
    key(cx, "enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).confirmed, [SharedString::from("nifty")]));
}

#[test]
fn field_group_exposes_required_and_clears_stale_errors() {
    let mut app = app();
    let (view, cx) = query(&mut app, false);
    cx.simulate_accessibility_activation();
    for invalid in [false, true, true, false] {
        view.update(cx, |s, cx| {
            s.invalid = invalid;
            cx.notify();
        });
        draw(cx);
        cx.update(|w, _| {
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let nodes = tree["nodes"].as_object().unwrap();
            assert!(nodes.values().any(|n| {
                n["aria"]["role"] == "Group"
                    && n["aria"]["label"] == "Name"
                    && n["aria"]["description"]
                        .as_str()
                        .is_some_and(|s| !s.is_empty())
            }));
            let errors = nodes
                .values()
                .filter(|n| {
                    n["aria"]["role"] == "Status" && n["aria"]["label"] == "Use two letters"
                })
                .count();
            assert_eq!(errors, usize::from(invalid));
        });
    }
}

#[derive(Default)]
struct Settings {
    hidden: bool,
    disabled: bool,
    replaced: bool,
    id: usize,
    revision: usize,
    calls: Vec<(usize, String)>,
}

fn surface(app: &mut TestAppContext) -> (Entity<Surface<Settings>>, &mut Ui) {
    let (view, cx) = app.add_window_view(|_, cx| {
        Surface::new(
            Settings::default(),
            cx,
            |s: &mut Surface<Settings>, _, cx| {
                let data = s.model();
                div().flex().flex_col().when(!data.hidden, |d| {
                    let revision = data.revision;
                    let options = if data.replaced {
                        ["North", "South"]
                    } else {
                        ["East", "West"]
                    };
                    d.child(s.select(
                        format!("region-{}", data.id),
                        "Region",
                        options.map(String::from).to_vec(),
                        Some(0),
                        data.disabled,
                        move |s, i, _, cx| {
                            s.model_mut().calls.push((revision, options[i].into()));
                            cx.notify();
                        },
                        cx,
                    ))
                })
            },
        )
    });
    cx.simulate_resize(size(px(480.), px(360.)));
    draw(cx);
    (view, cx)
}

#[test]
fn menus_drop_stale_targets_and_refresh_the_active_handler() {
    for case in 0..4 {
        let mut app = app();
        let (view, cx) = surface(&mut app);
        click(cx, "surface-select-region-0");
        assert!(cx.debug_bounds("surface-select-face-1").is_some());
        view.update(cx, |s, cx| {
            let data = s.model_mut();
            data.revision = 1;
            match case {
                0 => data.hidden = true,
                1 => data.disabled = true,
                2 => data.replaced = true,
                _ => {}
            }
            cx.notify();
        });
        draw(cx);
        if case == 3 {
            click(cx, "surface-select-face-1");
            cx.update(|_, cx| assert_eq!(view.read(cx).model().calls, [(1, "West".to_string())]));
        } else {
            assert!(cx.debug_bounds("surface-select-list").is_none());
            view.update_in(cx, |s, w, cx| {
                assert!(!s.select_in(w));
                s.pick_select(Some(1), w, cx);
                assert!(s.model().calls.is_empty());
            });
        }
    }
}

#[test]
fn surface_focus_cache_tracks_only_mounted_controls() {
    let mut app = app();
    let (view, cx) = surface(&mut app);
    let mut handles = Vec::new();
    for i in 0..200 {
        view.update(cx, |s, cx| {
            s.model_mut().id = i;
            cx.notify()
        });
        draw(cx);
        handles.push(cx.update(|_, cx| {
            view.read(cx)
                .focus_for(&format!("region-{i}"), cx)
                .downgrade()
        }));
    }
    draw(cx);
    draw(cx);
    assert!(handles.last().unwrap().upgrade().is_some());
    assert_eq!(handles.iter().filter(|h| h.upgrade().is_some()).count(), 1);
}

fn grid(app: &mut TestAppContext) -> (Entity<Grid>, &mut Ui) {
    let (view, cx) = app.add_window_view(|_, cx| {
        Grid::new(
            vec![Column::new("name", "Name", px(120.))],
            ["A", "B", "C"].map(|n| Row::new(n, n)).to_vec(),
            cx,
        )
    });
    cx.simulate_resize(size(px(640.), px(480.)));
    draw(cx);
    (view, cx)
}

#[test]
fn restoring_a_visible_key_is_silent_and_resets_the_range_anchor() {
    let mut app = app();
    let (view, cx) = grid(&mut app);
    let events = Rc::new(RefCell::new(Vec::new()));
    let log = events.clone();
    let _sub = cx.update(|_, cx| {
        cx.subscribe(&view, move |_, event: &GridEvent, _| {
            if let GridEvent::Selection(keys) = event {
                log.borrow_mut().push(keys.clone());
            }
        })
    });
    view.update(cx, |g, cx| {
        assert!(g.set_selected_key(Some("B"), cx));
        g.set_filter(0, "B", cx);
        assert!(!g.set_selected_key(Some("A"), cx));
        assert!(!g.set_selected_key(Some("missing"), cx));
        assert_eq!(g.selected(), ["B"]);
        g.set_filter(0, "", cx);
    });
    draw(cx);
    assert!(events.borrow().is_empty());
    cx.simulate_click(
        point(px(28.), px(109.)),
        kit::Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    view.update(cx, |g, cx| {
        assert_eq!(g.selected(), ["B", "C"]);
        assert!(g.set_selected_key(None, cx));
        assert!(g.selected().is_empty());
        assert_eq!(g.export_tsv(true), "Name");
    });
    cx.run_until_parked();
    assert_eq!(events.borrow().len(), 1);
}

#[test]
fn deletion_clears_selection_once_but_filtering_keeps_it() {
    for patch in [false, true] {
        let mut app = app();
        let (view, cx) = grid(&mut app);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let events = changes.clone();
        let _sub = cx.update(|_, cx| {
            cx.subscribe(&view, move |_, event: &GridEvent, _| {
                if let GridEvent::Selection(keys) = event {
                    events.borrow_mut().push(keys.clone());
                }
            })
        });
        cx.simulate_click(point(px(28.), px(49.)), Default::default());
        view.update(cx, |g, cx| {
            assert_eq!(g.selected(), ["A"]);
            g.set_filter(0, "B", cx);
            assert_eq!(g.selected(), ["A"]);
            if patch {
                g.patch_rows([], &["A".into()], cx);
            } else {
                g.replace_rows(vec![Row::new("B", "B")], cx);
            }
            assert!(g.selected().is_empty());
        });
        cx.run_until_parked();
        draw(cx);
        view.update(cx, |g, cx| {
            g.set_filter(0, "", cx);
            g.replace_rows(vec![Row::new("A", "New record")], cx);
            assert!(g.selected().is_empty());
            assert_eq!(g.export_tsv(true), "Name");
        });
        assert_eq!(&*changes.borrow(), &[vec!["A".to_string()], vec![]]);
    }
}

#[test]
fn deleting_a_collapsed_subtree_drops_hidden_keys_and_descendants() {
    let mut app = app();
    let (view, cx) = grid(&mut app);
    view.update(cx, |g, cx| {
        g.set_children("A", vec![Row::new("node", "child")], cx);
        g.set_children("node", vec![Row::new("leaf", "nested")], cx);
    });
    draw(cx);
    cx.simulate_click(point(px(86.), px(109.)), Default::default());
    view.update(cx, |g, cx| {
        assert_eq!(g.selected(), ["leaf"]);
        g.expand("A".into(), cx);
        assert_eq!(g.selected(), ["leaf"]);
        g.set_children("A", Vec::new(), cx);
        assert!(g.selected().is_empty());
        g.set_children("A", vec![Row::new("node", "new child")], cx);
        assert_eq!(
            g.visible_rows().map(Row::key).collect::<Vec<_>>(),
            ["A", "node", "B", "C"]
        );
    });
}

#[test]
fn removing_the_lead_pick_preserves_other_rows() {
    let mut app = app();
    let (view, cx) = grid(&mut app);
    cx.simulate_click(point(px(28.), px(49.)), Default::default());
    cx.simulate_click(
        point(px(28.), px(109.)),
        kit::Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    view.update(cx, |g, cx| {
        assert_eq!(g.selected(), ["A", "B", "C"]);
        g.set_filter(0, "B", cx);
        assert_eq!(g.selected(), ["A", "B", "C"]);
        assert_eq!(g.export_tsv(true), "Name\r\nB");
        g.set_filter(0, "", cx);
        g.replace_rows(vec![Row::new("B", "B"), Row::new("A", "A")], cx);
        assert_eq!(g.selected(), ["A", "B"]);
        g.replace_rows(vec![Row::new("B", "B")], cx);
        assert_eq!(g.selected(), ["B"]);
    });
}

#[test]
fn zoom_scales_grid_pitch_like_metric_table() {
    let mut app = app();
    let (_, cx) = grid(&mut app);
    let metric = MetricTable::new(
        "summary",
        vec![Column::new("name", "Name", px(120.))],
        vec![Row::new("A", "A")],
        &Default::default(),
    );
    cx.simulate_click(point(px(28.), px(49.)), Default::default());
    cx.simulate_mouse_move(point(px(580.), px(400.)), None, Default::default());
    for size in [12., 13., 16.] {
        theme::set_font_size(size);
        draw(cx);
        let expected = metric.height_for_rows(1) - metric.height_for_rows(0);
        let pitch = cx.update(|w, cx| {
            let tint = Palette::current(cx)
                .accent
                .opacity(design::opacity::SELECTED);
            let bg = w
                .painted_quads()
                .into_iter()
                .find(|q| q.background.as_solid() == Some(tint))
                .unwrap();
            px(bg.bounds.size.height.as_f32() / w.scale_factor()) + design::space::ROW_GAP
        });
        assert_eq!(pitch, expected);
    }
    theme::set_font_size(theme::base_font_size());
}

#[test]
fn high_contrast_preserves_the_system_accent_for_custom_switches() {
    struct Scene;
    impl Render for Scene {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(38.))
                .bg(Palette::current(cx).background)
                .child(
                    Switch::new("brand")
                        .label("Notifications")
                        .checked(true)
                        .color(kit::rgb(0xf7ce41)),
                )
        }
    }
    let mut app = app();
    let (_, cx) = app.add_window_view(|_, _| Scene);
    cx.simulate_mouse_move(point(px(340.), px(370.)), None, Default::default());
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for contrast in [true, false] {
            cx.update(|w, cx| {
                let mut style = ThemeStyle::default();
                style.high_contrast = contrast;
                style.apply(mode, w, cx);
            });
            draw(cx);
            cx.update(|w, cx| {
                let p = Palette::current(cx);
                let scale = w.scale_factor();
                let track = w
                    .painted_quads()
                    .into_iter()
                    .find(|q| {
                        let width = q.bounds.size.width.as_f32() / scale;
                        let height = q.bounds.size.height.as_f32() / scale;
                        (width - 40.).abs() < 1.1 && (height - 20.).abs() < 1.1
                    })
                    .expect("switch track");
                let fill = track.background.as_solid().unwrap();
                if contrast {
                    assert_eq!(fill, p.accent);
                    assert!(theme::contrast_ratio(fill, p.background) >= 3.);
                } else {
                    assert_eq!(fill, kit::Hsla::from(kit::rgb(0xf7ce41)));
                }
            });
        }
    }
}

#[test]
fn relisted_menu_uses_its_new_handler_until_the_trigger_is_removed() {
    let mut app = app();
    let (view, cx) = surface(&mut app);
    click(cx, "surface-select-region-0");
    view.update(cx, |s, cx| {
        s.open_list_mut().unwrap().relist(
            vec!["New A".into(), "New B".into()],
            Some(0),
            Rc::new(|s, i, _, _| s.model_mut().calls.push((i, "new".into()))),
            false,
        );
        cx.notify();
    });
    draw(cx);
    key(cx, "down");
    key(cx, "enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).model().calls, [(1, "new".to_string())]));
    click(cx, "surface-select-region-0");
    view.update(cx, |s, cx| {
        s.open_list_mut().unwrap().relist(
            vec!["loading".into()],
            None,
            Rc::new(|_, _, _, _| panic!("obsolete callback")),
            true,
        );
        s.model_mut().hidden = true;
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("surface-select-list").is_none());
}

#[test]
fn a_reused_key_in_a_patch_is_not_the_old_selection() {
    let mut app = app();
    let (view, cx) = grid(&mut app);
    cx.simulate_click(point(px(28.), px(49.)), Default::default());
    view.update(cx, |g, cx| {
        assert_eq!(g.selected(), ["A"]);
        g.patch_rows([Row::new("A", "new A")], &["A".into()], cx);
        assert!(g.selected().is_empty());
        assert!(g.visible_rows().all(|row| row.key() != "A"));
    });
    cx.run_until_parked();
    draw(cx);
    cx.update(|_, cx| {
        let g = view.read(cx);
        assert!(
            g.visible_rows()
                .any(|row| row.key() == "A" && row.title() == "new A")
        );
        assert!(g.selected().is_empty());
    });
}

#[test]
fn clipped_completion_retains_input_focus_and_announces_keyboard_cursor() {
    let mut app = app();
    let (view, cx) = query(&mut app, true);
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(215.), px(152.)));
    draw(cx);
    key(cx, "down");
    cx.update(|w, cx| {
        assert!(view.read(cx).input.read(cx).focus_handle(cx).is_focused(w));
        let tree: serde_json::Value =
            serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
        assert!(
            tree["nodes"].as_object().unwrap().values().any(|node| {
                node["aria"]["role"] == "Status" && node["aria"]["label"] == "nick"
            })
        );
        assert!(view.read(cx).confirmed.is_empty());
    });
    key(cx, "escape");
    assert!(cx.debug_bounds("suggestions-list").is_none());
}
