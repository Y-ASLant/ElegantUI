//! Public API smoke tests with an application-owned Render. No Surface or demo models.
#![cfg(feature = "ui-tests")]
use elegant_ui::{
    self as ui,
    component::{
        Button, Dialog, Disableable, InputState, Menu, MenuItem, Segment, Segments, Select,
        Sizable, Switch, TextField, Toast,
    },
    kit::{
        self, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
        Styled, TestAppContext, VisualTestContext, Window, div, point, px,
    },
};

struct Form {
    enabled: bool,
    selection: SharedString,
    count: usize,
    input: Entity<InputState>,
    text: SharedString,
}
impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(
                Button::new("disabled")
                    .label("off")
                    .disabled(true)
                    .on_click(cx.listener(|s, _, _, _| s.count += 1)),
            )
            .child(
                Switch::new("enable")
                    .label("enable")
                    .checked(self.enabled)
                    .on_change(cx.listener(|s, v: &bool, _, cx| {
                        s.enabled = *v;
                        s.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                Select::new("lang")
                    .label("language")
                    .item("a", "Alpha")
                    .item("b", "Bravo")
                    .item("c", "Charlie")
                    .selected(self.selection.clone())
                    .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                        s.selection = v.clone();
                        s.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                Segments::new("tabs")
                    .selected(self.selection.clone())
                    .item(Segment::new("a", "One"))
                    .item(Segment::new("d", "").disabled(true))
                    .item(Segment::new("b", "Two"))
                    .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                        s.selection = v.clone();
                        s.count += 1;
                        cx.notify();
                    })),
            )
            .child(
                div().w(px(220.)).child(
                    TextField::new(&self.input)
                        .small()
                        .placeholder("Message")
                        .on_change(cx.listener(|s, text: &SharedString, _, cx| {
                            s.text = text.clone();
                            s.count += 1;
                            cx.notify();
                        })),
                ),
            )
    }
}
fn setup(app: &mut TestAppContext) -> (Entity<Form>, &mut VisualTestContext) {
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut form = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let model = cx.new(|cx| Form {
            enabled: false,
            selection: "a".into(),
            count: 0,
            input: cx.new(|cx| InputState::new(w, cx)),
            text: "".into(),
        });
        form = Some(model.clone());
        kit::base::Root::new(model, w, cx)
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    (form.unwrap(), cx)
}
#[test]
fn disabled_and_controlled_callbacks_are_delivered_once() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    cx.simulate_click(point(px(12.), px(14.)), Default::default());
    cx.simulate_click(point(px(12.), px(42.)), Default::default());
    cx.update(|_, cx| {
        assert!(model.read(cx).enabled);
        assert_eq!(model.read(cx).count, 1);
    });
    cx.simulate_click(point(px(86.), px(99.)), Default::default());
    cx.update(|_, cx| {
        assert_eq!(model.read(cx).selection.as_ref(), "b");
        assert_eq!(model.read(cx).count, 2);
    });
}
#[test]
fn select_escape_cancels_and_enter_publishes_the_stable_key() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    let pos = point(px(12.), px(66.));
    cx.simulate_click(pos, Default::default());
    cx.simulate_keystrokes("down escape");
    cx.update(|_, cx| assert_eq!(model.read(cx).count, 0));
    cx.simulate_click(pos, Default::default());
    cx.simulate_keystrokes("end enter");
    cx.update(|_, cx| {
        assert_eq!(model.read(cx).selection.as_ref(), "c");
        assert_eq!(model.read(cx).count, 1);
    });
}
#[test]
fn select_separates_highlights_without_dead_space_between_options() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    let trigger = cx.debug_bounds("select-trigger").unwrap().center();
    cx.simulate_click(trigger, Default::default());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let menu = cx.debug_bounds("choice-body").unwrap();
    let first = cx.debug_bounds("choice-face-0").unwrap();
    let second = cx.debug_bounds("choice-face-1").unwrap();
    let last = cx.debug_bounds("choice-face-2").unwrap();
    assert_eq!(first.size.height, px(32.));
    assert_eq!(second.top() - first.bottom(), px(2.));
    assert_eq!(last.top() - second.bottom(), px(2.));
    assert_eq!(first.top() - menu.top(), px(5.));
    assert_eq!(menu.bottom() - last.bottom(), px(5.));
    // The transparent top inset of the second row still accepts a click.
    cx.simulate_click(
        point(second.center().x, second.top() - px(0.5)),
        Default::default(),
    );
    cx.update(|_, cx| assert_eq!(model.read(cx).selection.as_ref(), "b"));
}

#[test]
fn select_keeps_nine_rows_and_scrolls_the_last_face_into_view() {
    struct LongList;
    impl Render for LongList {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .items_end()
                .child(Select::new("formats").items((0..40).map(|i| format!("Format {i}"))))
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (_, cx) = app.add_window_view(|_, _| LongList);
    cx.simulate_resize(kit::size(px(360.), px(440.)));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let trigger = cx.debug_bounds("select-trigger").unwrap();
    cx.simulate_click(trigger.center(), Default::default());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let menu = cx.debug_bounds("choice-body").unwrap();
    assert!(menu.bottom() <= trigger.top());
    assert_eq!(menu.size.height, px(9. * 32. + 8. * 2. + 10.));
    cx.simulate_keystrokes("end");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let last = cx.debug_bounds("choice-face-39").unwrap();
    assert_eq!(last.bottom(), menu.bottom() - px(5.));
    cx.simulate_keystrokes("home");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(
        cx.debug_bounds("choice-face-0").unwrap().top(),
        menu.top() + px(5.)
    );
}

#[test]
fn select_inside_a_kit_dialog_receives_option_clicks_above_the_modal_layer() {
    use kit::{InteractiveElement, component::WindowExt};

    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    let owner = model.downgrade();
    cx.update(|w, cx| {
        w.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            dialog.title("Settings").content(move |body, _, _| {
                let owner = owner.clone();
                body.child(
                    div().debug_selector(|| "dialog-choice".into()).child(
                        Select::new("language")
                            .item("en", "English")
                            .item("zh", "Chinese")
                            .selected("en")
                            .on_change(move |key, _, cx| {
                                owner
                                    .update(cx, |form, _| form.selection = key.clone())
                                    .unwrap();
                            }),
                    ),
                )
            })
        });
        w.draw(cx).clear(cx);
    });
    let trigger = cx.debug_bounds("dialog-choice").unwrap();
    cx.simulate_click(
        point(trigger.left() + px(12.), trigger.center().y),
        Default::default(),
    );
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let choices = cx.debug_bounds("choice-body").unwrap();
    cx.simulate_click(
        point(choices.center().x, choices.bottom() - px(18.)),
        Default::default(),
    );
    cx.update(|w, cx| {
        assert!(w.has_active_dialog(cx));
        assert_eq!(model.read(cx).selection.as_ref(), "zh");
    });
}

#[test]
fn queued_field_edits_report_their_own_snapshot_once() {
    struct Changes {
        input: Entity<InputState>,
        values: Vec<SharedString>,
    }
    impl Render for Changes {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            TextField::new(&self.input).on_change(
                cx.listener(|s, value: &SharedString, _, _| s.values.push(value.clone())),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (view, cx) = app.add_window_view(|w, cx| Changes {
        input: cx.new(|cx| InputState::new(w, cx)),
        values: Vec::new(),
    });
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        view.read(cx).input.clone().update(cx, |input, cx| {
            input.replace_all("one", w, cx);
            input.replace_all("二🙂", w, cx);
            input.set_value("reset", w, cx);
            input.replace_all("one", w, cx);
        });
    });
    cx.update(|_, cx| {
        let values = &view.read(cx).values;
        assert_eq!(
            values.iter().map(|v| v.as_ref()).collect::<Vec<&str>>(),
            ["one", "二🙂", "one"]
        );
    });
}

#[test]
fn observing_input_does_not_accumulate_subscriptions() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    cx.update(|w, cx| {
        for _ in 0..5 {
            w.refresh();
            w.draw(cx).clear(cx);
        }
        let field = model.read(cx).input.clone();
        field.update(cx, |field, cx| field.set_value("sync", w, cx));
    });
    cx.update(|w, cx| {
        assert_eq!(model.read(cx).count, 0);
        let field = model.read(cx).input.clone();
        field.update(cx, |field, cx| field.replace_all("hello", w, cx));
    });
    cx.update(|_, cx| {
        assert_eq!(model.read(cx).text.as_ref(), "hello");
        assert_eq!(model.read(cx).count, 1);
    });
}
#[test]
fn menu_navigation_and_cancel_do_not_commit_a_leaf() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    let open = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| {
            let owner = model.downgrade();
            assert!(
                Menu::new(vec![
                    MenuItem::new("parent", "More").submenu(vec![
                        MenuItem::new("disabled", "Disabled").disabled(true),
                        MenuItem::new("child", "Open"),
                    ]),
                    MenuItem::new("other", "Other"),
                ])
                .on_change(move |key, _, cx| {
                    owner
                        .update(cx, |s, _| {
                            s.count += 1;
                            s.selection = key.clone();
                        })
                        .unwrap();
                })
                .show_at(point(px(20.), px(20.)), w, cx)
            );
            w.draw(cx).clear(cx);
        });
    };
    open(cx);
    cx.simulate_keystrokes("down home right escape escape");
    cx.update(|_, cx| assert_eq!(model.read(cx).count, 0));
    open(cx);
    cx.simulate_keystrokes("home right");
    cx.update(|_, cx| assert_eq!(model.read(cx).count, 0));
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        assert_eq!(model.read(cx).count, 1);
        assert_eq!(model.read(cx).selection.as_ref(), "child");
    });
}

#[test]
fn window_services_deliver_commands_to_the_owner() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    cx.update(|w, cx| {
        assert!(Dialog::new("title", |_, _| div().child("body")).show(w, cx));
        w.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("escape");
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let owner = model.downgrade();
        assert!(
            Menu::new(vec![MenuItem::new("k", "choose")])
                .on_change(move |key, win, cx| {
                    let _ = owner.update(cx, |s, _| s.selection = key.clone());
                    let id = Toast::new("done").show(win, cx).unwrap();
                    ui::component::dismiss_toast(id, win, cx);
                })
                .show_at(point(px(20.), px(10.)), w, cx)
        );
        w.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(model.read(cx).selection.as_ref(), "k"));
}

#[test]
fn chart_hover_and_movement_do_not_schedule_frames_from_input_callbacks() {
    use ui::component::{Series, TimePlot};
    struct Graph;
    impl Render for Graph {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(200.)).h(px(100.)).child(
                TimePlot::new("hover", 0.0..2.0, 5.)
                    .readout(true)
                    .line(Series::new(
                        kit::black(),
                        vec![(0., Some(2.)), (1., Some(4.)), (2., Some(1.))],
                    )),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (_, cx) = app.add_window_view(|_, _| Graph);
    for x in [280., 30., 100., 180., 230.] {
        cx.simulate_mouse_move(point(px(x), px(30.)), None, Default::default());
        cx.update(|w, cx| w.draw(cx).clear(cx));
    }
}

#[test]
fn spinner_track_is_circular_and_pixel_aligned_at_fractional_scale() {
    use ui::component::Spinner;
    struct Rings;
    impl Render for Rings {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().gap_3().p_3().children(
                [14., 16., 24., 32.]
                    .into_iter()
                    .enumerate()
                    .map(|(i, side)| Spinner::new(("ring", i)).with_size(px(side)).running(false)),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (_, cx) = app.add_window_view(|_, _| Rings);
    for scale in [1., 1.25, 1.5, 2.] {
        cx.simulate_scale_factor_change(scale);
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            let tracks = w
                .painted_quads()
                .into_iter()
                .filter(|q| q.border_widths.top.as_f32() > 0.)
                .collect::<Vec<_>>();
            for side in [14., 16., 24., 32.] {
                let diameter = side * scale;
                // GPUI resolves half pixels toward zero, unlike f32::round.
                let stroke = (f32::from(w.pixel_snap(px(side / 8.))) * scale).round();
                assert!(
                    tracks.iter().any(|q| {
                        let w = q.bounds.size.width.as_f32();
                        let h = q.bounds.size.height.as_f32();
                        let radius = q.corner_radii.top_left.as_f32();
                        (w - diameter).abs() <= 1.
                            && w == h
                            && (w - radius * 2.).abs() < 0.001
                            && q.border_widths.top.as_f32() == stroke
                    }),
                    "missing circular {side} px track at {scale}"
                );
            }
        });
    }
}

#[test]
fn spinners_share_a_frame_and_stop_on_pause_clip_or_reduced_motion() {
    use ui::component::Spinner;
    struct Rings {
        running: bool,
        clipped: bool,
    }
    impl Render for Rings {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().h(px(60.)).w(px(500.)).overflow_hidden().child(
                div()
                    .relative()
                    .left(px(if self.clipped { 600. } else { 0. }))
                    .flex()
                    .children(
                        (0usize..12).map(|i| Spinner::new(("ring", i)).running(self.running)),
                    ),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let (view, cx) = app.add_window_view(|_, _| Rings {
        running: true,
        clipped: false,
    });
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(w.simulate_next_frame(cx), 1);
        for (running, clipped, reduced) in [
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            cx.set_reduce_motion(reduced);
            view.update(cx, |rings, cx| {
                rings.running = running;
                rings.clipped = clipped;
                cx.notify();
            });
            w.refresh();
            w.draw(cx).clear(cx);
            assert_eq!(
                w.simulate_next_frame(cx),
                0,
                "running={running} clipped={clipped} reduced={reduced}"
            );
        }
    });
}

#[test]
fn grid_reuses_order_across_filter_changes_and_rebuilds_after_replacement() {
    use ui::component::{CellValue, Column, Grid, Row};
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let row = |name: &'static str, n| Row::new(name, name).cell(CellValue::new("value", n));
    let (grid, cx) = app.add_window_view(|_, cx| {
        Grid::new(
            vec![
                Column::new("name", "Name", px(100.)),
                Column::new("score", "Score", px(100.)),
            ],
            vec![row("red", 3.), row("rose", 8.), row("blue", 4.)],
            cx,
        )
    });
    cx.update(|_, cx| {
        grid.update(cx, |grid, cx| {
            grid.sort_by(1, cx);
            grid.set_filter(0, "r", cx);
            assert_eq!(
                grid.visible_rows().map(Row::key).collect::<Vec<_>>(),
                ["rose", "red"]
            );
            grid.set_filter(0, "", cx);
            assert_eq!(
                grid.visible_rows().map(Row::key).collect::<Vec<_>>(),
                ["rose", "blue", "red"]
            );
            grid.replace_rows(vec![row("A", 2.), row("B", 9.)], cx);
            assert_eq!(
                grid.visible_rows().map(Row::key).collect::<Vec<_>>(),
                ["B", "A"]
            );
        })
    });
}

#[test]
fn heat_rules_ignore_the_domain_and_clamp_invalid_values() {
    let col = ui::component::Column::new("score", "Score", px(80.)).heat_by(|n| n as f32 / 100.);
    assert_eq!(col.opacity(75.), 0.75);
    assert_eq!(col.opacity(f64::NAN), 0.);
    assert_eq!(col.opacity(-5.), 0.);
    assert_eq!(col.opacity(700.), 1.);
}

#[test]
fn escape_closes_only_the_innermost_layer() {
    use gpui_kit::InteractiveElement as _;
    let mut app = TestAppContext::single();
    let (_form, cx) = setup(&mut app);
    cx.update(|w, cx| {
        Dialog::new("Preferences", |_, _| {
            div()
                .debug_selector(|| "picker".into())
                .child(Select::new("nested").items(["a", "b", "c"]).selected("b"))
        })
        .show(w, cx);
        w.draw(cx).clear(cx);
    });
    let trigger = cx.debug_bounds("picker").expect("dialog opened");
    cx.simulate_click(trigger.origin + point(px(10.), px(12.)), Default::default());
    cx.simulate_keystrokes("escape");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("picker").is_some(),
        "select must close before the dialog"
    );
    cx.simulate_keystrokes("escape");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("picker").is_none());
}

#[test]
fn search_uses_a_shortcut_at_rest_and_bottom_line_on_focus() {
    use ui::component::SearchField;
    struct Search {
        field: Entity<InputState>,
        width: f32,
    }
    impl Render for Search {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(self.width)).child(
                SearchField::new(&self.field)
                    .placeholder("Search documents")
                    .shortcut("Ctrl+F"),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (view, cx) = app.add_window_view(|w, cx| Search {
        field: cx.new(|cx| InputState::new(w, cx)),
        width: 384.,
    });
    let draw = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| w.draw(cx).clear(cx));
        cx.update(|w, cx| w.draw(cx).clear(cx));
    };
    draw(cx);
    let hint = cx.debug_bounds("search-shortcut").expect("empty and idle");
    assert!(cx.debug_bounds("search-edge").is_none());
    cx.simulate_click(hint.center(), Default::default());
    draw(cx);
    assert!(cx.debug_bounds("search-shortcut").is_none());
    let line = cx.debug_bounds("search-edge").expect("focused underline");
    assert_eq!(line.size.height, px(2.));
    assert_eq!(line.size.width, px(378.));
    cx.update(|w, cx| {
        view.read(cx)
            .field
            .clone()
            .update(cx, |s, cx| s.set_value("filter", w, cx));
        w.blur(cx);
    });
    draw(cx);
    assert!(cx.debug_bounds("search-shortcut").is_none());
    assert_eq!(cx.debug_bounds("search-edge").unwrap().size.height, px(1.));
    cx.update(|w, cx| {
        view.read(cx)
            .field
            .clone()
            .update(cx, |s, cx| s.set_value("", w, cx));
    });
    draw(cx);
    assert!(cx.debug_bounds("search-shortcut").is_some());
    assert!(cx.debug_bounds("search-edge").is_none());
    cx.update(|_, cx| {
        view.update(cx, |s, cx| {
            s.width = 65.;
            cx.notify();
        })
    });
    draw(cx);
    assert!(cx.debug_bounds("search-shortcut").is_none());
}

#[test]
fn segmented_keyboard_navigation_skips_disabled_items() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    cx.simulate_click(point(px(14.), px(99.)), Default::default());
    // Tab activation fires on key release. simulate_keystrokes sends key-down only.
    let enter_up = || kit::KeyUpEvent {
        keystroke: kit::Keystroke::parse("enter").unwrap(),
    };
    cx.simulate_keystrokes("right enter");
    cx.simulate_event(enter_up());
    cx.update(|_, cx| assert_eq!(model.read(cx).selection.as_ref(), "b"));
    cx.simulate_keystrokes("home enter");
    cx.simulate_event(enter_up());
    cx.update(|_, cx| assert_eq!(model.read(cx).selection.as_ref(), "a"));
}

#[test]
fn choice_width_is_stable_and_compact_height_is_eighteen() {
    let mut app = TestAppContext::single();
    let (_model, cx) = setup(&mut app);
    let before = cx.debug_bounds("select-trigger").unwrap();
    assert_eq!(before.size.height, px(32.));
    cx.simulate_click(before.center(), Default::default());
    cx.simulate_keystrokes("end enter");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(cx.debug_bounds("select-trigger").unwrap(), before);
    let (_, compact) = app.add_window_view(|_, _| {
        struct Compact;
        impl Render for Compact {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().child(
                    Select::new("compact")
                        .items(["a", "b"])
                        .selected("a")
                        .compact(true),
                )
            }
        }
        Compact
    });
    compact.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(
        compact.debug_bounds("select-trigger").unwrap().size.height,
        px(18.)
    );
}

#[test]
fn dialog_opens_inside_one_named_accessibility_node_and_restores_the_field() {
    let mut app = TestAppContext::single();
    let (model, cx) = setup(&mut app);
    cx.simulate_accessibility_activation();
    let focused = |w: &Window| {
        let tree: serde_json::Value =
            serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
        let key = tree["gpui_focus"].as_str().expect("accessible focus");
        tree["nodes"][key]["aria"].clone()
    };
    for sheet in [false, true] {
        cx.update(|w, cx| {
            model
                .read(cx)
                .input
                .clone()
                .update(cx, |input, cx| input.focus(w, cx));
            w.draw(cx).clear(cx);
            let dialog = Dialog::new("Discard changes?", |_, _| "A local draft")
                .footer(|_, _| Button::new("stay").label("Continue editing"));
            assert!(!Dialog::is_open(w, cx));
            assert!(if sheet { dialog.sheet() } else { dialog }.show(w, cx));
            assert!(Dialog::is_open(w, cx));
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let nodes = tree["nodes"].as_object().unwrap();
            let titles: Vec<_> = nodes
                .values()
                .filter(|n| n["aria"]["label"] == "Discard changes?")
                .collect();
            assert_eq!(titles.len(), 1);
            assert_eq!(titles[0]["aria"]["role"], "Dialog");
            assert!(
                titles[0]["children"]
                    .as_array()
                    .unwrap()
                    .contains(&tree["gpui_focus"])
            );
            assert_eq!(focused(w)["role"], "Group");
        });
        cx.simulate_keystrokes("tab tab");
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert_eq!(focused(w)["label"], "Continue editing");
        });
        cx.simulate_keystrokes("escape");
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
            assert_eq!(focused(w)["role"], "TextInput");
            assert!(!Dialog::is_open(w, cx));
        });
    }
}

#[test]
fn long_dialog_keeps_actions_visible_and_enter_submits_once() {
    use std::{cell::Cell, rc::Rc};
    let mut app = TestAppContext::single();
    let (_model, cx) = setup(&mut app);
    cx.simulate_resize(kit::size(px(460.), px(340.)));
    let accepted = Rc::new(Cell::new(0));
    let count = accepted.clone();
    cx.update(|w, cx| {
        assert!(
            Dialog::new("Long content", |_, _| div().h(px(900.)).child("Top"))
                .footer(|_, _| Button::new("ok").label("Save"))
                .on_enter(move |w, cx| {
                    count.set(count.get() + 1);
                    ui::component::dismiss_dialog(w, cx);
                })
                .show(w, cx)
        );
        w.draw(cx).clear(cx);
    });
    let footer = cx.debug_bounds("panel-footer").expect("visible footer");
    assert!(
        footer.bottom() <= px(324.) && footer.size.height >= px(64.),
        "{footer:?}"
    );
    cx.simulate_keystrokes("enter");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert_eq!(accepted.get(), 1);
    assert!(cx.debug_bounds("panel-footer").is_none());
}

#[test]
fn stepper_keeps_pointer_and_keyboard_changes_within_range() {
    use ui::component::Stepper;
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (step, cx) = app.add_window_view(|_, cx| Stepper::new(1, 0..=2, cx));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let up = cx.debug_bounds("step-up").unwrap();
    cx.simulate_click(up.center(), Default::default());
    cx.update(|_, cx| assert_eq!(step.read(cx).value(), 2));
    cx.simulate_keystrokes("up pagedown");
    cx.update(|_, cx| {
        assert_eq!(step.read(cx).value(), 0);
        step.update(cx, |s, cx| s.set_disabled(true, cx));
    });
    cx.simulate_keystrokes("up");
    cx.update(|_, cx| assert_eq!(step.read(cx).value(), 0));
}

#[test]
fn switch_and_focus_underline_render_intermediate_frames() {
    struct Feedback {
        on: bool,
        input: Entity<InputState>,
    }
    impl Render for Feedback {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .w(px(200.))
                .gap_3()
                .child(
                    Switch::new("test-switch")
                        .checked(self.on)
                        .label("Animate")
                        .on_change(cx.listener(|view, value: &bool, _, cx| {
                            view.on = *value;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .w_full()
                        .child(TextField::new(&self.input).label("Title")),
                )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let (view, cx) = app.add_window_view(|w, cx| Feedback {
        on: false,
        input: cx.new(|cx| InputState::new(w, cx)),
    });
    let draw = |cx: &mut VisualTestContext, ms| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        });
    };
    draw(cx, 0);
    let left = cx.debug_bounds("switch-thumb").unwrap().center().x;
    assert!(cx.debug_bounds("focus-line-fill").is_none());
    cx.simulate_click(point(px(12.), px(10.)), Default::default());
    cx.update(|w, cx| {
        let input = view.read(cx).input.clone();
        input.update(cx, |s, cx| s.focus(w, cx));
    });
    draw(cx, 0);
    draw(cx, 50);
    let mid = cx.debug_bounds("switch-thumb").unwrap().center().x;
    let line = cx
        .debug_bounds("focus-line-fill")
        .expect("animated underline");
    draw(cx, 200);
    let right = cx.debug_bounds("switch-thumb").unwrap().center().x;
    assert!(
        left < mid && mid < right,
        "switch {left:?} {mid:?} {right:?}"
    );
    let full = cx.debug_bounds("focus-line-fill").unwrap();
    assert!(line.size.width > px(0.) && line.size.width < full.size.width);
    assert!((f32::from(full.center().x - line.center().x)).abs() <= 0.5);
    assert_eq!(full.size.height, px(2.));
}

#[test]
fn update_button_keeps_its_slot_and_animates_while_busy() {
    use kit::InteractiveElement as _;
    struct Update {
        busy: bool,
        requests: usize,
    }
    impl Render for Update {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().items_start().child(
                div().debug_selector(|| "update-bounds".into()).child(
                    Button::new("check")
                        .icon("RefreshIcon")
                        .label("检查更新")
                        .loading(self.busy)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.requests += 1;
                            s.busy = true;
                            cx.notify();
                        })),
                ),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(false));
    let (view, cx) = app.add_window_view(|_, _| Update {
        busy: false,
        requests: 0,
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let original = cx.debug_bounds("update-bounds").unwrap();
    assert!(cx.debug_bounds("loading-slot").is_none());
    // Hover the label, then leave the mouse still. Only the icon should
    // still be moving after the normal 167 ms hover transition has ended.
    cx.simulate_mouse_move(point(px(250.), px(100.)), None, Default::default());
    cx.simulate_mouse_move(original.center(), None, Default::default());
    let hover_frames = |cx: &mut VisualTestContext, elapsed| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(elapsed));
        cx.update(|w, cx| {
            w.simulate_next_frame(cx);
            w.draw(cx).clear(cx);
            w.simulate_next_frame(cx)
        })
    };
    hover_frames(cx, 0);
    assert!(
        hover_frames(cx, 300) > 0,
        "refresh glyph must animate on hover"
    );
    assert_eq!(hover_frames(cx, 350), 0, "hover should play only once");
    cx.simulate_click(original.center(), Default::default());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let slot = cx.debug_bounds("loading-slot").unwrap();
    assert_eq!(slot.size, kit::size(px(16.), px(16.)));
    assert_eq!(slot.center().y, original.center().y);
    assert_eq!(cx.debug_bounds("update-bounds").unwrap(), original);
    cx.simulate_click(original.center(), Default::default());
    cx.update(|_, cx| assert_eq!(view.read(cx).requests, 1));
    for _ in 0..6 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(200));
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert!(
                w.simulate_next_frame(cx) > 0,
                "busy button must keep requesting frames"
            );
        });
    }
    cx.update(|w, cx| {
        cx.set_reduce_motion(true);
        // Deliver callbacks from the last animated frame before observing
        // which callbacks the first static frame requests.
        w.simulate_next_frame(cx);
        w.refresh();
        w.draw(cx).clear(cx);
        assert_eq!(w.simulate_next_frame(cx), 0);
        view.update(cx, |v, cx| {
            v.busy = false;
            cx.notify();
        });
        w.draw(cx).clear(cx);
    });
    assert!(cx.debug_bounds("loading-slot").is_none());
    assert_eq!(cx.debug_bounds("update-bounds").unwrap(), original);
}

#[test]
fn rounded_control_edges_stay_between_bottom_tangents() {
    use kit::{InteractiveElement as _, component::ThemeMode};
    use ui::{
        component::{
            DatePicker, DatePickerState, NumberInput, SearchField, TimeField, TimeFieldState,
        },
        theme::ThemeStyle,
    };

    struct Controls {
        search: Entity<InputState>,
        number: Entity<InputState>,
        time: Entity<TimeFieldState>,
        date: Entity<DatePickerState>,
    }
    impl Render for Controls {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_3()
                .p_3()
                .child(
                    Button::new("round")
                        .label("Custom radius")
                        .corner_radius(px(14.)),
                )
                .child(
                    Select::new("radius")
                        .items(["14 px", "0 px"])
                        .selected("14 px"),
                )
                .child(
                    div()
                        .w(px(220.))
                        .debug_selector(|| "search-box".into())
                        .child(SearchField::new(&self.search)),
                )
                .child(
                    div()
                        .w(px(220.))
                        .debug_selector(|| "number-box".into())
                        .child(NumberInput::new(&self.number)),
                )
                .child(
                    div()
                        .flex()
                        .debug_selector(|| "time-box".into())
                        .child(TimeField::new(&self.time)),
                )
                .child(div().w(px(220.)).child(DatePicker::new(&self.date)))
                .child(ui::component::Checkbox::new("check").label("Check"))
        }
    }

    let mut app = TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|w, cx| Controls {
        search: cx.new(|cx| InputState::new(w, cx)),
        number: cx.new(|cx| NumberInput::state(0.0..=100.0, 1., 0, w, cx)),
        date: cx.new(|cx| DatePickerState::new(w, cx)),
        time: cx.new(|cx| TimeFieldState::new(w, cx)),
    });
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            for (radius, border, high_contrast) in [
                (4, 1, false),
                (14, 1, false),
                (14, 2, false),
                (14, 3, false),
                (14, 0, false),
                (14, 1, true),
            ] {
                let mut style = ThemeStyle::default();
                style.radius = radius;
                style.high_contrast = high_contrast;
                style.tokens.border = border;
                cx.update(|w, cx| {
                    w.blur(cx);
                    style.apply(mode, w, cx);
                    w.draw(cx).clear(cx);
                });
                let quads = cx.update(|w, _| w.painted_quads());
                let indicator = quads
                    .iter()
                    .find(|q| {
                        (q.bounds.size.width.as_f32() - 17. * scale).abs() <= 1.
                            && (q.bounds.size.height.as_f32() - 17. * scale).abs() <= 1.
                            && q.border_widths.top.as_f32() > 0.
                    })
                    .expect("checkbox outline");
                assert!(indicator.corner_radii.top_left.as_f32() <= 4. * scale + 0.5);
                for (id, r) in [
                    ("button-round", 14.),
                    ("select-trigger", radius as f32),
                    ("search-box", radius as f32),
                    ("number-box", radius as f32),
                    ("date-trigger", radius as f32),
                    ("time-box", radius as f32),
                ] {
                    let b = cx.debug_bounds(id).expect(id);
                    let bottom = f32::from(b.bottom()) * scale;
                    let left = f32::from(b.left()) * scale;
                    let right = f32::from(b.right()) * scale;
                    let strips = quads
                        .iter()
                        .filter(|q| {
                            let rect = q.bounds;
                            rect.size.height.as_f32() <= scale.ceil() + 0.1
                                && rect.size.width.as_f32() > 10. * scale
                                && (rect.bottom().as_f32() - bottom).abs() < 1.
                                && rect.left().as_f32() >= left - 1.
                                && rect.right().as_f32() <= right + 1.
                        })
                        .collect::<Vec<_>>();
                    if high_contrast || border == 0 {
                        assert!(strips.is_empty(), "extra edge on {id} at {scale}");
                    } else {
                        assert!(
                            !strips.is_empty(),
                            "missing bottom stroke on {id} at {scale}"
                        );
                        for q in strips {
                            assert!(
                                q.bounds.left().as_f32() >= left + r * scale - 1.
                                    && q.bounds.right().as_f32() <= right - r * scale + 1.,
                                "{id} stroke {:?} exceeds {b:?} radius {r} at {scale}",
                                q.bounds
                            );
                        }
                    }
                }
                cx.update(|w, cx| {
                    view.read(cx)
                        .search
                        .clone()
                        .update(cx, |s, cx| s.focus(w, cx));
                    w.draw(cx).clear(cx);
                });
                let b = cx.debug_bounds("search-box").unwrap();
                let accent = cx.debug_bounds("focus-line-fill").unwrap();
                // GPUI snaps each edge to the nearest physical pixel.
                let margin = px(f32::from(radius) - 1.);
                let physical = |x| f32::from(x) * scale;
                assert!(
                    physical(accent.left()).round() >= physical(b.left() + margin).floor()
                        && physical(accent.right()).round() <= physical(b.right() - margin).ceil(),
                    "scale={scale} radius={radius} b={b:?} line={accent:?}"
                );
            }
        }
    }
    cx.update(|w, cx| ThemeStyle::default().apply(ThemeMode::Light, w, cx));
}

#[test]
fn message_avatar_centers_on_sender_and_bubble_in_both_directions() {
    use kit::InteractiveElement as _;
    use ui::component::{Avatar, Message, MessageAlignment};

    struct Chat(bool);
    impl Render for Chat {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let name = if self.0 { "我" } else { "林晓" };
            div().flex().flex_col().items_start().child(
                div().w(px(260.)).debug_selector(|| "row".into()).child(
                    Message::new("message")
                        .author(name)
                        .alignment(if self.0 {
                            MessageAlignment::End
                        } else {
                            MessageAlignment::Start
                        })
                        .avatar(
                            div()
                                .debug_selector(|| "sender".into())
                                .child(Avatar::new("face").name(name)),
                        )
                        .content("文档已更新"),
                ),
            )
        }
    }
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (view, cx) = app.add_window_view(|_, _| Chat(false));
    for outgoing in [false, true] {
        view.update(cx, |chat, cx| {
            chat.0 = outgoing;
            cx.notify();
        });
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let row = cx.debug_bounds("row").unwrap();
        let sender = cx.debug_bounds("sender").unwrap();
        assert_eq!(sender.size, kit::size(px(32.), px(32.)));
        assert!(
            (sender.center().y - row.center().y).abs() <= px(1.),
            "{row:?}, {sender:?}"
        );
        assert_eq!(sender.center().x > row.center().x, outgoing);
    }
}
