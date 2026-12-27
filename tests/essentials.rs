//! Exercise the public controls from an ordinary Render, without Gallery state.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;
use gpui_kit::{Axis, TestAppContext, VisualTestContext, point, size};

struct Controls {
    mixed: bool,
    checked: bool,
    selected: usize,
    slider: Entity<SliderState>,
    releases: usize,
    combo: Entity<ComboboxState>,
    picked: Vec<SharedString>,
    combo_events: Vec<bool>,
    note: Entity<TextareaState>,
    name: Entity<InputState>,
    edits: usize,
    submissions: usize,
    open: bool,
    alerts: usize,
    tags: usize,
}
fn sample(name: &'static str, control: impl IntoElement) -> Div {
    div()
        .debug_selector(move || name.into())
        .w_full()
        .child(control)
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        div()
            .w(px(240.))
            .flex()
            .flex_col()
            .gap_2()
            .child(sample(
                "mixed",
                Checkbox::new("check")
                    .label("All")
                    .indeterminate(self.mixed)
                    .checked(self.checked)
                    .on_change(cx.listener(|s, v: &bool, _, cx| {
                        s.mixed = false;
                        s.checked = *v;
                        cx.notify();
                    })),
            ))
            .child(sample(
                "disabled",
                Checkbox::new("off")
                    .label("Disabled")
                    .disabled(true)
                    .on_change(|_, _, _| panic!("disabled checkbox activated")),
            ))
            .child(sample(
                "radios",
                RadioGroup::new("radios")
                    .axis(Axis::Horizontal)
                    .flex()
                    .children((0..3).map(|i| {
                        Radio::new(("radio", i))
                            .label(format!("Item {i}"))
                            .checked(self.selected == i)
                            .disabled(i == 1)
                            .on_change(cx.listener(move |s, _, _, cx| {
                                s.selected = i;
                                cx.notify();
                            }))
                    })),
            ))
            .child(sample(
                "level",
                Slider::new(&self.slider)
                    .label("Level")
                    .on_release(cx.listener(|s, _, _, cx| {
                        s.releases += 1;
                        cx.notify();
                    })),
            ))
            .child(sample(
                "combo",
                Combobox::new(&self.combo)
                    .placeholder("City")
                    .on_open_change(cx.listener(|s, open, w, cx| {
                        s.combo_events.push(*open);
                        if *open {
                            s.combo.update(cx, |state, cx| state.set_query("", w, cx));
                        }
                    }))
                    .on_change(cx.listener(|s, keys: &[SharedString], _, cx| {
                        s.picked = keys.to_vec();
                        cx.notify();
                    })),
            ))
            .child(sample(
                "notes",
                Textarea::new(&self.note)
                    .placeholder("Notes")
                    .on_change(cx.listener(|s, _, _, cx| {
                        s.edits += 1;
                        cx.notify();
                    })),
            ))
            .child(sample(
                "name-label",
                Label::new("Name")
                    .required(true)
                    .for_control(&self.name.focus_handle(cx)),
            ))
            .child(sample(
                "form",
                Form::new("save-form")
                    .field("Name", TextField::new(&self.name).label("Name"))
                    .on_submit("Save", move |_, cx| {
                        let _ = owner.update(cx, |s, cx| {
                            s.submissions += 1;
                            cx.notify();
                        });
                    }),
            ))
            .child(sample(
                "popup",
                Popover::new("popover")
                    .label("More")
                    .on_open_change(cx.listener(|s, v: &bool, _, cx| {
                        s.open = *v;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .debug_selector(|| "popover-body".into())
                            .child("Details"),
                    ),
            ))
            .child(sample(
                "tag",
                Tag::new("filter")
                    .label("Rust")
                    .on_remove(cx.listener(|s, _, _, _| s.tags += 1)),
            ))
            .child(sample(
                "alert",
                Alert::new("message", "Hello").on_close(cx.listener(|s, _, _, _| s.alerts += 1)),
            ))
            .child(sample("badge", Badge::new().count(120).max(99)))
            .child(sample("progress", Progress::new("transfer").value(150.)))
            .child(sample("busy", Progress::new("job").indeterminate(true)))
    }
}
fn setup(app: &mut TestAppContext) -> (Entity<Controls>, &mut VisualTestContext) {
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut form = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| Controls {
            mixed: true,
            checked: false,
            selected: 0,
            releases: 0,
            slider: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(5.)
                    .default_value(20.)
            }),
            combo: cx.new(|cx| {
                Combobox::state(
                    [
                        ComboItem::new("bj", "Beijing"),
                        ComboItem::new("sh", "Shanghai").trailing("East"),
                    ],
                    w,
                    cx,
                )
            }),
            picked: vec![],
            combo_events: vec![],
            note: cx.new(|cx| TextareaState::new(w, cx).rows(2)),
            name: cx.new(|cx| InputState::new(w, cx)),
            edits: 0,
            submissions: 0,
            open: false,
            alerts: 0,
            tags: 0,
        });
        form = Some(view.clone());
        kit::base::Root::new(view, w, cx)
    });
    cx.simulate_resize(size(px(680.), px(940.)));
    draw(cx);
    (form.unwrap(), cx)
}
fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
}
fn click(cx: &mut VisualTestContext, name: &'static str, x: f32) {
    let b = cx.debug_bounds(name).expect(name);
    cx.simulate_click(point(b.left() + px(x), b.center().y), Default::default());
    draw(cx);
}

#[test]
fn checkbox_radio_and_slider_work_with_pointer_and_keyboard() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "mixed", 9.);
    click(cx, "disabled", 9.);
    click(cx, "radios", 9.);
    cx.simulate_keystrokes("right");
    cx.update(|_, cx| {
        let state = view.read(cx);
        assert!(state.checked && !state.mixed);
        assert_eq!(state.selected, 2);
    });
    click(cx, "level", 118.);
    cx.update(|_, cx| {
        let state = view.read(cx);
        assert!((45.0..=55.0).contains(&state.slider.read(cx).value().end()));
        assert_eq!(state.releases, 1);
    });
}

#[test]
fn search_commits_a_key_and_not_the_display_title() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "combo", 40.);
    cx.simulate_input("shang");
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).picked, vec![SharedString::from("sh")]));
}

#[test]
fn combobox_open_events_support_refresh_and_repeat_selection() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "combo", 40.);
    cx.simulate_input("east");
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| assert!(view.read(cx).picked.is_empty()));
    cx.simulate_keystrokes("escape");
    draw(cx);
    click(cx, "combo", 40.);
    cx.simulate_input("SHANG");
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).picked, vec![SharedString::from("sh")]);
        assert_eq!(view.read(cx).combo_events, [true, false, true, false]);
    });
}

#[test]
fn textarea_preserves_newlines_and_label_moves_focus() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    for _ in 0..4 {
        draw(cx);
    }
    click(cx, "notes", 28.);
    cx.simulate_input("a");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("b");
    cx.update(|_, cx| {
        let state = view.read(cx);
        assert_eq!(state.note.read(cx).value().as_ref(), "a\nb");
        assert_eq!(state.edits, 3);
    });
    click(cx, "name-label", 12.);
    cx.update(|w, cx| assert!(view.read(cx).name.focus_handle(cx).is_focused(w)));
    cx.simulate_input("project");
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).name.read(cx).value().as_ref(), "project");
        assert_eq!(view.read(cx).submissions, 1);
    });
}

#[test]
fn anchored_popover_closes_on_escape_and_outside_press() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    for keyboard in [true, false] {
        click(cx, "popup", 16.);
        assert!(cx.debug_bounds("popover-body").is_some());
        cx.update(|_, cx| assert!(view.read(cx).open));
        if keyboard {
            cx.simulate_keystrokes("escape");
        } else {
            cx.simulate_click(point(px(550.), px(45.)), Default::default());
        }
        draw(cx);
        assert!(cx.debug_bounds("popover-body").is_none());
        cx.update(|_, cx| assert!(!view.read(cx).open));
    }
}

#[test]
fn feedback_uses_compact_dimensions_and_independent_actions() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    for name in ["progress", "busy"] {
        assert_eq!(cx.debug_bounds(name).unwrap().size.height, px(3.));
    }
    assert_eq!(cx.debug_bounds("badge").unwrap().size.height, px(18.));
    for name in ["tag-remove", "alert-close"] {
        let button = cx.debug_bounds(name).expect(name);
        cx.simulate_click(button.center(), Default::default());
        draw(cx);
    }
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).tags, 1);
        assert_eq!(view.read(cx).alerts, 1);
    });
}
