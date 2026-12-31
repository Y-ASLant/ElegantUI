//! Public imports and input replay across the native and Fluent surfaces.
use elegant_ui::{component, prelude::*};

#[test]
fn data_builders_keep_their_thread_and_unwind_guarantees() {
    fn check<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    check::<BreadcrumbItem>();
    check::<ListItem>();
    check::<component::ListModel>();
    check::<Spinner>();
}

#[test]
fn native_and_fluent_builders_can_be_mixed_without_converting_state() {
    let native: kit::component::button::Button = component::button::Button::new("native");
    let _: component::button::Button = GroupButton::new("child");
    let _: kit::component::form::Form = component::form::Form::new();
    let _: kit::component::popover::Popover = component::popover::Popover::new("note");
    let _: kit::component::theme::ThemeMode = component::theme::ThemeMode::Light;
    let _ = div().child(native).child(Button::new("fluent"));
    fn editor(state: &Entity<component::input::EditorState>) -> Editor {
        Editor::new(state)
            .tab_index(3)
            .accessibility_id("source")
            .on_paste(|_, _, _| false)
            .context_menu(|menu, _, _| menu)
    }
    let _: fn(&Entity<EditorState>) -> Editor = editor;
}

#[cfg(feature = "ui-tests")]
mod ui {
    use super::*;
    use kit::{TestAppContext, VisualTestContext, point, size};

    struct Demo {
        input: Entity<InputState>,
        combo: Entity<ComboboxState>,
        focus: kit::FocusHandle,
        selected: SharedString,
        transitions: Vec<bool>,
        picks: usize,
        changes: usize,
        enters: usize,
        clear_events: usize,
        hovers: Vec<bool>,
        disabled: bool,
        extensions: bool,
        multiline: bool,
    }

    impl Render for Demo {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .w(px(330.))
                .child(
                    Select::new("export")
                        .selected(self.selected.clone())
                        .item_disabled("locked", "Locked", true)
                        .variable_item_height(self.multiline)
                        .item(
                            "png",
                            if self.multiline {
                                "PNG\nLossless\nAlpha channel"
                            } else {
                                "PNG"
                            },
                        )
                        .item_disabled("pdf", "PDF", true)
                        .item("svg", "SVG")
                        .item("webp", "WebP")
                        .title_prefix("Format ")
                        .when(self.extensions, |s| {
                            s.search_placeholder("Search")
                                .highlight_matches(true)
                                .empty(|_, _| {
                                    div()
                                        .debug_selector(|| "no-choice".into())
                                        .child("No matches")
                                })
                        })
                        .on_clear(cx.listener(|s, _, _, cx| {
                            s.selected = "".into();
                            cx.notify();
                        }))
                        .menu_width(px(210.))
                        .menu_max_h(px(190.))
                        .on_open_change(
                            cx.listener(|s, open: &bool, _, _| s.transitions.push(*open)),
                        )
                        .on_change(cx.listener(|s, key: &SharedString, _, cx| {
                            s.selected = key.clone();
                            s.picks += 1;
                            cx.notify();
                        })),
                )
                .child(
                    TextField::new(&self.input)
                        .prefix(div().debug_selector(|| "start".into()).child("Every"))
                        .suffix(div().debug_selector(|| "end".into()).child("min"))
                        .placeholder("Duration")
                        .accessibility_id("duration")
                        .on_event(cx.listener(|s, event: &InputEvent, _, _| {
                            if matches!(event, InputEvent::PressEnter { .. }) {
                                s.enters += 1;
                            }
                        }))
                        .on_change(cx.listener(|s, _, _, _| s.changes += 1)),
                )
                .child(
                    Combobox::new(&self.combo)
                        .variable_item_height(self.multiline)
                        .clearable(true)
                        .disabled(self.disabled)
                        .highlight_matches(false)
                        .menu_width(px(260.))
                        .footer(|_, _| div().child("Cities"))
                        .on_change(cx.listener(|s, keys: &[SharedString], _, _| {
                            assert!(keys.is_empty());
                            s.clear_events += 1;
                        })),
                )
                .child(
                    div().debug_selector(|| "tip".into()).child(
                        Popover::new("tip")
                            .when(self.extensions, |p| {
                                p.arrow(true)
                                    .trigger(GroupButton::new("anchor").label("Help"))
                            })
                            .label("Help")
                            .offset(px(10.))
                            .overlay_closable(false)
                            .child(div().debug_selector(|| "content".into()).child("Info")),
                    ),
                )
                .child(
                    Button::new("save")
                        .label("Save")
                        .track_focus(&self.focus)
                        .tab_index(1)
                        .accessibility_label("Save changes")
                        .tooltip("Save")
                        .compact()
                        .on_hover(cx.listener(|s, over: &bool, _, _| s.hovers.push(*over))),
                )
                .child(
                    Checkbox::new("check")
                        .label("Sync")
                        .tab_stop(false)
                        .accessibility_label("Sync files"),
                )
                .child(
                    Label::new("private text")
                        .id("masked")
                        .masked(true)
                        .selectable(true),
                )
        }
    }

    fn setup(app: &mut TestAppContext) -> (Entity<Demo>, &mut VisualTestContext) {
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut handle = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let view = cx.new(|cx| Demo {
                input: cx.new(|cx| InputState::new(w, cx)),
                combo: cx.new(|cx| Combobox::state([ComboItem::new("sh", "Shanghai")], w, cx)),
                focus: cx.focus_handle(),
                selected: "png".into(),
                transitions: vec![],
                picks: 0,
                changes: 0,
                enters: 0,
                clear_events: 0,
                hovers: vec![],
                disabled: false,
                extensions: false,
                multiline: false,
            });
            handle = Some(view.clone());
            kit::base::Root::new(view, w, cx)
        });
        cx.simulate_resize(size(px(640.), px(520.)));
        draw(cx);
        (handle.unwrap(), cx)
    }
    fn draw(cx: &mut VisualTestContext) {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
        });
    }
    fn click(cx: &mut VisualTestContext, id: &'static str) {
        let pos = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(pos, Default::default());
        draw(cx);
    }

    #[test]
    fn variable_options_wrap_and_keep_keyboard_and_pointer_selection_in_sync() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        model.update(cx, |s, cx| {
            s.multiline = true;
            cx.notify();
        });
        draw(cx);
        click(cx, "select-trigger");
        let long = cx.debug_bounds("choice-face-1").expect("wrapped PNG");
        let short = cx.debug_bounds("choice-face-2").expect("disabled PDF");
        assert!(long.size.height > short.size.height, "{long:?} / {short:?}");
        assert!(long.bottom() < short.top());
        click(cx, "choice-face-2");
        assert!(cx.debug_bounds("choice-body").is_some());
        cx.simulate_keystrokes("end");
        draw(cx);
        click(cx, "choice-face-4");
        cx.update(|_, cx| assert_eq!(model.read(cx).selected.as_ref(), "webp"));
        click(cx, "select-trigger");
        cx.simulate_keystrokes("home enter");
        cx.update(|_, cx| assert_eq!(model.read(cx).selected.as_ref(), "png"));
    }

    #[test]
    fn styled_text_measurement_wraps_with_the_available_width() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        struct Measured;
        impl Render for Measured {
            fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let view = TextView::markdown(
                    "measure-sample",
                    "Measure this long line with **bold text** and several words in the same paragraph.",
                );
                let wide = view.measure(px(420.), w, cx).unwrap();
                let narrow = view.measure(px(112.), w, cx).unwrap();
                assert!(narrow.height > wide.height, "{wide:?} / {narrow:?}");
                div().w(px(112.)).child(view)
            }
        }
        let (_, cx) = app.add_window_view(|_, _| Measured);
        draw(cx);
    }

    #[test]
    fn searchable_select_announces_keyboard_movement_without_stealing_input_focus() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.simulate_accessibility_activation();
        cx.update(|_, cx| {
            model.update(cx, |demo, cx| {
                demo.extensions = true;
                cx.notify();
            })
        });
        draw(cx);
        click(cx, "select-trigger");
        cx.simulate_keystrokes("down");
        draw(cx);
        cx.update(|w, cx| {
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let nodes = tree["nodes"].as_object().unwrap();
            assert!(
                nodes
                    .values()
                    .any(|n| n["aria"]["role"] == "Status" && n["aria"]["label"] == "SVG")
            );
            assert_eq!(model.read(cx).picks, 0);
        });
        cx.simulate_input("Web");
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|_, cx| {
            assert_eq!(model.read(cx).selected.as_ref(), "webp");
            assert_eq!(model.read(cx).picks, 1);
        });
    }

    #[test]
    fn escape_cancels_preedit_then_the_search_then_the_dialog() {
        use kit::EntityInputHandler;
        use std::{cell::RefCell, rc::Rc};

        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        let inputs = Rc::new(RefCell::new(Vec::new()));
        let observed = inputs.clone();
        let _subscription = cx.update(|w, cx| {
            model.read(cx).focus.clone().focus(w, cx);
            let subscription = cx.observe_new::<InputState>(move |_, _, cx| {
                observed.borrow_mut().push(cx.weak_entity());
            });
            let owner = model.downgrade();
            assert!(
                Dialog::new("Documents", move |_, _| {
                    let owner = owner.clone();
                    div().debug_selector(|| "document-format".into()).child(
                        Select::new("document")
                            .search_placeholder("Search")
                            .item("doc", "中🙂文档")
                            .item("folder", "中🙂文件夹")
                            .on_change(move |_, _, cx| {
                                owner.update(cx, |demo, _| demo.picks += 1).unwrap();
                            }),
                    )
                })
                .show(w, cx)
            );
            subscription
        });
        draw(cx);
        let trigger = cx.debug_bounds("document-format").unwrap();
        cx.simulate_click(trigger.origin + point(px(10.), px(12.)), Default::default());
        draw(cx);
        cx.simulate_input("中🙂");
        let search = cx.update(|w, cx| {
            let field = inputs
                .borrow()
                .iter()
                .filter_map(|h| h.upgrade())
                .find(|f| f.read(cx).focus_handle(cx).is_focused(w))
                .expect("search input has focus");
            field.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "wen", Some(3..3), w, cx);
            });
            field
        });
        cx.simulate_scale_factor_change(1.5);
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|_, cx| assert!(search.read(cx).is_composing()));
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("choice-search").is_some());
        cx.update(|w, cx| {
            assert_eq!(search.read(cx).value().as_ref(), "中🙂");
            assert!(!search.read(cx).is_composing());
            assert!(search.read(cx).focus_handle(cx).is_focused(w));
        });
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("choice-search").is_none());
        assert!(cx.debug_bounds("document-format").is_some());
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("document-format").is_none());
        cx.update(|w, cx| {
            assert_eq!(model.read(cx).picks, 0);
            assert!(model.read(cx).focus.is_focused(w));
        });
    }

    #[test]
    fn confirming_ime_preedit_does_not_also_confirm_a_filtered_option() {
        use kit::EntityInputHandler;
        use std::{cell::RefCell, rc::Rc};

        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        let inputs = Rc::new(RefCell::new(Vec::new()));
        let observed = inputs.clone();
        let _subscription = cx.update(|_, cx| {
            cx.observe_new::<InputState>(move |_, _, cx| {
                observed.borrow_mut().push(cx.weak_entity());
            })
        });
        model.update(cx, |demo, cx| {
            demo.extensions = true;
            cx.notify();
        });
        draw(cx);
        click(cx, "select-trigger");
        cx.simulate_input("W");
        draw(cx);
        let input = cx.update(|w, cx| {
            let input = inputs
                .borrow()
                .iter()
                .filter_map(|item| item.upgrade())
                .find(|item| item.read(cx).focus_handle(cx).is_focused(w))
                .expect("the search field owns keyboard focus");
            input.update(cx, |state, cx| {
                state.replace_and_mark_text_in_range(None, "中文", Some(2..2), w, cx);
            });
            input
        });
        draw(cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("choice-search").is_some());
        cx.update(|w, cx| {
            assert_eq!(input.read(cx).value().as_ref(), "W");
            assert!(!input.read(cx).is_composing());
            input.update(cx, |state, cx| {
                state.replace_and_mark_text_in_range(None, "eb", Some(2..2), w, cx);
            });
        });
        draw(cx);
        for key in ["down", "enter"] {
            cx.update(|_, cx| assert!(input.read(cx).is_composing(), "preedit ended before {key}"));
            cx.simulate_keystrokes(key);
            draw(cx);
            assert!(cx.debug_bounds("choice-search").is_some(), "{key}");
        }
        cx.update(|w, cx| {
            assert_eq!(model.read(cx).picks, 0);
            assert!(input.read(cx).focus_handle(cx).is_focused(w));
            input.update(cx, |state, cx| state.unmark_text(w, cx));
        });
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|_, cx| {
            assert_eq!(model.read(cx).selected.as_ref(), "webp");
            assert_eq!(model.read(cx).picks, 1);
        });
    }

    #[test]
    fn filtered_select_handles_empty_disabled_and_reopen_without_committing_twice() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.update(|_, cx| {
            model.update(cx, |s, cx| {
                s.extensions = true;
                cx.notify();
            })
        });
        draw(cx);
        click(cx, "select-trigger");
        assert!(cx.debug_bounds("choice-search").is_some());
        cx.simulate_input("missing");
        draw(cx);
        assert!(cx.debug_bounds("no-choice").is_some());
        cx.simulate_keystrokes("down enter escape");
        draw(cx);
        assert!(cx.debug_bounds("choice-body").is_none());

        click(cx, "select-trigger");
        assert!(cx.debug_bounds("no-choice").is_none());
        cx.simulate_input("PDF");
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        assert!(cx.debug_bounds("choice-body").is_some());
        cx.simulate_keystrokes("escape");
        draw(cx);

        click(cx, "select-trigger");
        cx.simulate_input("WeB");
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert_eq!(s.selected.as_ref(), "webp");
            assert_eq!(s.picks, 1);
            assert_eq!(s.transitions, [true, false, true, false, true, false]);
        });
    }

    #[test]
    fn custom_popover_trigger_keeps_content_across_frames_and_escape() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.update(|_, cx| {
            model.update(cx, |s, cx| {
                s.extensions = true;
                cx.notify();
            })
        });
        draw(cx);
        for _ in 0..2 {
            click(cx, "tip");
            for _ in 0..3 {
                draw(cx);
                assert!(cx.debug_bounds("content").is_some());
            }
            cx.simulate_keystrokes("escape");
            draw(cx);
            assert!(cx.debug_bounds("content").is_none());
        }
    }

    #[test]
    fn focused_close_button_does_not_submit_the_form() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.update(|w, cx| {
            let view = model.clone();
            assert!(
                Dialog::new("Review", |_, _| div().child("Draft"))
                    .close_button(true)
                    .on_cancel(move |_, _, cx| {
                        view.update(cx, |s, _| s.changes += 1);
                        false
                    })
                    .on_ok(|_, _, _| panic!("close button must not confirm"))
                    .show(w, cx)
            );
        });
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|w, cx| {
            assert!(w.has_active_dialog(cx));
            component::dismiss_dialog(w, cx);
        });
        draw(cx);
        cx.update(|w, cx| assert!(!w.has_active_dialog(cx)));
    }

    #[test]
    fn dismiss_targets_the_remaining_modal_after_a_nested_dialog_closes() {
        let mut app = TestAppContext::single();
        let (_, cx) = setup(&mut app);
        for title in ["Settings", "Preview"] {
            cx.update(|w, cx| {
                assert!(
                    Dialog::new(title, |_, _| div().child("Body"))
                        .centered()
                        .show(w, cx)
                );
            });
            draw(cx);
        }
        cx.simulate_keystrokes("escape");
        draw(cx);
        cx.update(|w, cx| {
            assert!(w.has_active_dialog(cx));
            assert!(Dialog::is_open(w, cx));
            component::dismiss_dialog(w, cx);
        });
        draw(cx);
        cx.update(|w, cx| {
            assert!(!w.has_active_dialog(cx));
            assert!(!Dialog::is_open(w, cx));
        });
    }

    #[test]
    fn modal_veto_keeps_focus_until_accepted_and_closes_once() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.update(|w, cx| {
            let view = model.clone();
            let close = model.clone();
            assert!(
                Dialog::new("Review", |_, _| div().child("Draft"))
                    .max_w(px(420.))
                    .centered()
                    .close_button(false)
                    .keyboard(true)
                    .overlay_closable(false)
                    .on_cancel(move |_, _, cx| {
                        view.update(cx, |s, _| s.changes += 1);
                        false
                    })
                    .on_ok(|_, _, _| true)
                    .on_close(move |_, _, cx| close.update(cx, |s, _| s.enters += 1))
                    .show(w, cx)
            );
        });
        draw(cx);
        cx.simulate_keystrokes("escape");
        draw(cx);
        cx.update(|w, cx| {
            let s = model.read(cx);
            assert_eq!((s.changes, s.enters), (1, 0));
            assert!(w.has_active_dialog(cx));
        });
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|w, cx| {
            assert_eq!(model.read(cx).enters, 1);
            assert!(!w.has_active_dialog(cx));
        });
    }

    #[derive(Default)]
    struct Navigation {
        keys: Vec<SharedString>,
        indices: Vec<usize>,
        crumbs: usize,
        rows: usize,
    }

    impl Render for Navigation {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(310.))
                .gap_2()
                .child(
                    Breadcrumb::new("crumbs")
                        .child(
                            BreadcrumbItem::new("home", "Home")
                                .on_click(cx.listener(|s, _, _, _| s.crumbs += 1)),
                        )
                        .child(BreadcrumbItem::new("report", "Report"))
                        .on_change(|_, _, _| panic!("row handler takes precedence")),
                )
                .child(
                    Accordion::new("details")
                        .item(
                            AccordionItem::new("one", "One", "First")
                                .accessibility_id("sections.first")
                                .accessibility_label("First section")
                                .open(true),
                        )
                        .item(AccordionItem::new("two", "Two", "Second").disabled(true))
                        .item(AccordionItem::new("three", "Three", "Third").title("Details"))
                        .multiple(true)
                        .on_toggle_click(
                            cx.listener(|s, ix: &[usize], _, _| s.indices.extend_from_slice(ix)),
                        )
                        .on_change(cx.listener(|s, keys: &[SharedString], _, _| {
                            s.keys.extend_from_slice(keys)
                        })),
                )
                .child(
                    div().debug_selector(|| "row".into()).child(
                        ListItem::new("log", "Log")
                            .confirmed(true)
                            .suffix(|_, _| div().debug_selector(|| "extension".into()).child("CSV"))
                            .on_click(cx.listener(|s, _, _, _| s.rows += 1)),
                    ),
                )
        }
    }

    #[test]
    fn per_item_actions_and_group_coordinates_use_the_same_order() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut handle = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let view = cx.new(|_| Navigation::default());
            handle = Some(view.clone());
            kit::base::Root::new(view, w, cx)
        });
        cx.simulate_resize(size(px(640.), px(520.)));
        draw(cx);
        assert!(cx.debug_bounds("extension").is_some());
        let assert_named_header = |cx: &mut VisualTestContext| {
            cx.update(|w, _| {
                let nodes = kit::base::test_support::snapshots(w);
                let first = nodes
                    .iter()
                    .find(|node| node.author_id() == Some("sections.first"))
                    .expect("accordion trigger retains its automation identifier");
                assert_eq!(first.label(), Some("First section"));
            });
        };
        assert_named_header(cx);
        click(cx, "crumb-home");
        click(cx, "accordion-two");
        click(cx, "accordion-three");
        assert_named_header(cx);
        click(cx, "row");
        cx.update(|_, cx| {
            let s = handle.as_ref().unwrap().read(cx);
            assert_eq!(s.indices, [0, 2]);
            assert_eq!(s.keys, ["one", "three"].map(SharedString::from));
            assert_eq!((s.crumbs, s.rows), (1, 1));
        });
    }

    #[test]
    fn clear_action_does_not_open_the_select_or_emit_a_fake_key() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        click(cx, "button-clear-choice");
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert!(s.selected.is_empty());
            assert!(s.transitions.is_empty());
            assert_eq!(s.picks, 0);
        });
        assert!(cx.debug_bounds("button-clear-choice").is_none());
    }

    #[test]
    fn select_skips_unavailable_options_and_separates_open_from_commit() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        click(cx, "select-trigger");
        let bounds = cx.debug_bounds("choice-body").unwrap();
        assert_eq!(bounds.size.width, px(210.));
        assert!(bounds.size.height <= px(190.));
        click(cx, "choice-face-2");
        assert!(cx.debug_bounds("choice-body").is_some());
        cx.simulate_keystrokes("home down enter");
        draw(cx);
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert_eq!(s.selected.as_ref(), "svg");
            assert_eq!(s.transitions, [true, false]);
            assert_eq!(s.picks, 1);
        });
        click(cx, "select-trigger");
        cx.simulate_keystrokes("w escape");
        draw(cx);
        click(cx, "select-trigger");
        cx.simulate_keystrokes("w enter");
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert_eq!(s.selected.as_ref(), "webp");
            assert_eq!(s.picks, 2);
            assert_eq!(s.transitions, [true, false, true, false, true, false]);
        });
    }

    #[test]
    fn affixes_do_not_enter_value_and_rerender_does_not_multiply_events() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        for _ in 0..4 {
            draw(cx);
        }
        let start = cx.debug_bounds("start").unwrap();
        let end = cx.debug_bounds("end").unwrap();
        assert!(end.left() > start.right());
        cx.simulate_click(
            point((start.right() + end.left()) * 0.5, start.center().y),
            Default::default(),
        );
        draw(cx);
        cx.simulate_input("35");
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert_eq!(s.input.read(cx).value().as_ref(), "35");
            assert_eq!((s.changes, s.enters), (2, 0));
        });
        cx.simulate_keystrokes("enter");
        cx.update(|_, cx| {
            let s = model.read(cx);
            assert_eq!(s.input.read(cx).value().as_ref(), "35");
            assert_eq!(s.enters, 1);
        });
    }

    #[test]
    fn combobox_clear_notifies_once_and_is_inert_while_disabled() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        for disabled in [true, false] {
            cx.update(|w, cx| {
                model.update(cx, |s, cx| {
                    s.disabled = disabled;
                    s.combo.update(cx, |combo, cx| {
                        combo.set_selected_values(&["sh".into()], w, cx)
                    });
                    cx.notify();
                })
            });
            draw(cx);
            click(cx, "button-clear-combobox");
            cx.update(|_, cx| {
                let s = model.read(cx);
                assert_eq!(s.clear_events, usize::from(!disabled));
                assert_eq!(
                    s.combo.read(cx).selected_values().len(),
                    usize::from(disabled)
                );
            });
        }
    }

    #[test]
    fn persistent_popover_ignores_outside_click_but_honors_escape() {
        let mut app = TestAppContext::single();
        let (_, cx) = setup(&mut app);
        click(cx, "tip");
        assert!(cx.debug_bounds("content").is_some());
        cx.simulate_click(point(px(590.), px(360.)), Default::default());
        draw(cx);
        assert!(cx.debug_bounds("content").is_some());
        cx.simulate_keystrokes("escape");
        draw(cx);
        assert!(cx.debug_bounds("content").is_none());
    }

    #[test]
    fn hover_and_external_focus_coexist_with_accessibility_and_masking() {
        let mut app = TestAppContext::single();
        let (model, cx) = setup(&mut app);
        cx.simulate_accessibility_activation();
        draw(cx);
        let save = cx.debug_bounds("button-save").unwrap();
        cx.simulate_mouse_move(save.center(), None, Default::default());
        draw(cx);
        click(cx, "button-save");
        cx.simulate_mouse_move(point(px(580.), px(450.)), None, Default::default());
        draw(cx);
        cx.update(|w, cx| {
            let s = model.read(cx);
            assert!(s.focus.is_focused(w));
            assert_eq!(s.hovers, [true, false]);
            let tree = w.debug_a11y_tree_json().unwrap();
            assert!(tree.contains("Save changes") && tree.contains("Sync files"));
            assert!(!tree.contains("private text"));
        });
    }
}
