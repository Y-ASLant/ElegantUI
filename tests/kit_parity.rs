//! Public imports and input replay across the native and Fluent surfaces.
use elegant_ui::{component, prelude::*};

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
                        .item("png", "PNG")
                        .item_disabled("pdf", "PDF", true)
                        .item("svg", "SVG")
                        .item("webp", "WebP")
                        .title_prefix("Format ")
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
