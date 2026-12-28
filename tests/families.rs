//! Consumer-side event contracts for grouped controls.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;
use kit::{TestAppContext, VisualTestContext, point, size};

struct Demo {
    disabled: bool,
    code: Entity<OtpState>,
    edits: Vec<SharedString>,
    completed: Vec<SharedString>,
    input: Entity<InputState>,
    clears: usize,
    pinned: bool,
    checked: [bool; 2],
    indices: Vec<usize>,
    level: Entity<SliderState>,
    releases: usize,
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let disabled = self.disabled;
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .child(
                OtpInput::new(&self.code)
                    .groups(3)
                    .disabled(disabled)
                    .on_change(
                        cx.listener(|s, code: &SharedString, _, _| s.edits.push(code.clone())),
                    )
                    .on_complete(
                        cx.listener(|s, code: &SharedString, _, _| s.completed.push(code.clone())),
                    ),
            )
            .child(
                div().debug_selector(|| "group".into()).w(px(300.)).child(
                    InputGroup::new("domain")
                        .disabled(disabled)
                        .aria_label("Domain")
                        .input(InputGroupInput::new(&self.input))
                        .addon(
                            InputGroupAddon::new("clear-slot")
                                .align(InputGroupAddonAlignment::InlineEnd)
                                .child(InputGroupButton::new("clear").label("Clear").on_click(
                                    cx.listener(|s, _, w, cx| {
                                        s.clears += 1;
                                        s.input.update(cx, |state, cx| state.set_value("", w, cx));
                                    }),
                                )),
                        ),
                ),
            )
            .child(
                div().debug_selector(|| "pin".into()).child(
                    Toggle::new("pin-toggle")
                        .label("Pin")
                        .checked(self.pinned)
                        .disabled(disabled)
                        .on_change(cx.listener(|s, next: &bool, _, cx| {
                            s.pinned = *next;
                            cx.notify();
                        })),
                ),
            )
            .child(
                div().debug_selector(|| "modes".into()).child(
                    ToggleGroup::new("mode")
                        .accessibility_label("Style")
                        .single()
                        .segmented()
                        .disabled(disabled)
                        .child(Toggle::new("a").label("A").checked(self.checked[0]))
                        .child(Toggle::new("b").label("B").checked(self.checked[1]))
                        .on_change(cx.listener(|s, next: &[bool], _, cx| {
                            s.checked.copy_from_slice(next);
                            cx.notify();
                        })),
                ),
            )
            .child(
                div().debug_selector(|| "actions".into()).child(
                    ButtonGroup::new("actions")
                        .multiple(true)
                        .disabled(disabled)
                        .child(
                            GroupButton::new("a")
                                .label("A")
                                .selected(self.indices.contains(&0)),
                        )
                        .child(
                            GroupButton::new("b")
                                .label("B")
                                .selected(self.indices.contains(&1)),
                        )
                        .on_change(cx.listener(|s, next: &[usize], _, cx| {
                            s.indices = next.to_vec();
                            cx.notify();
                        })),
                ),
            )
            .child(
                div().h(px(140.)).debug_selector(|| "level".into()).child(
                    Slider::new(&self.level)
                        .vertical()
                        .reverse()
                        .disabled(disabled)
                        .on_release(cx.listener(|s, _, _, _| s.releases += 1)),
                ),
            )
    }
}

fn setup(app: &mut TestAppContext) -> (Entity<Demo>, &mut VisualTestContext) {
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut demo = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| Demo {
            disabled: false,
            code: cx.new(|cx| OtpState::new(4, w, cx).masked(true)),
            edits: Vec::new(),
            completed: Vec::new(),
            input: cx.new(|cx| InputState::new(w, cx).default_value("example.org")),
            clears: 0,
            pinned: false,
            checked: [true, false],
            indices: vec![0],
            level: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(50.)
            }),
            releases: 0,
        });
        demo = Some(view.clone());
        kit::base::Root::new(view, w, cx)
    });
    cx.simulate_resize(size(px(480.), px(520.)));
    draw(cx);
    (demo.unwrap(), cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
}

fn click(cx: &mut VisualTestContext, id: &'static str, x: f32, y: f32) {
    let b = cx.debug_bounds(id).expect(id);
    cx.simulate_click(
        point(b.left() + b.size.width * x, b.top() + b.size.height * y),
        Default::default(),
    );
    draw(cx);
}

fn disable(view: &Entity<Demo>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        view.update(cx, |s, cx| {
            s.disabled = true;
            cx.notify();
        })
    });
    draw(cx);
}

#[test]
fn otp_keyboard_completion_is_once_per_fill_and_programmatic_edits_are_silent() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    let code = cx.update(|_, cx| view.read(cx).code.clone());
    cx.update(|w, cx| {
        code.update(cx, |s, cx| {
            s.set_value("1", w, cx);
            s.focus(w, cx);
        })
    });
    for _ in 0..4 {
        draw(cx);
    }
    cx.simulate_keystrokes("2 x 3 4 5 backspace 6");
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert_eq!(
            s.edits.iter().map(|v| v.as_ref()).collect::<Vec<_>>(),
            ["12", "123", "1234", "123", "1236"]
        );
        assert_eq!(
            s.completed.iter().map(|v| v.as_ref()).collect::<Vec<_>>(),
            ["1234", "1236"]
        );
    });
    disable(&view, cx);
    cx.simulate_keystrokes("backspace");
    cx.update(|_, cx| assert_eq!(code.read(cx).value().as_ref(), "1236"));
}

#[test]
fn toggle_keyboard_activation_and_masked_code_have_accessible_names() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    cx.simulate_accessibility_activation();
    cx.update(|w, cx| {
        let code = view.read(cx).code.clone();
        code.update(cx, |s, cx| s.set_value("8263", w, cx));
    });
    draw(cx);
    click(cx, "pin", 0.5, 0.5);
    cx.update(|_, cx| assert!(view.read(cx).pinned));
    // A native space click is committed on release.
    let keystroke =
        cx.update(|_, cx| kit::Keystroke::parse_with_os("space", cx.platform_info().os).unwrap());
    cx.simulate_event(kit::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(kit::KeyUpEvent { keystroke });
    draw(cx);
    cx.update(|w, cx| {
        assert!(!view.read(cx).pinned);
        let tree = w.debug_a11y_tree_json().expect("AccessKit tree");
        let nodes: serde_json::Value = serde_json::from_str(&tree).unwrap();
        let nodes = nodes["nodes"].as_object().unwrap();
        for label in ["Pin", "Style"] {
            assert!(
                nodes.values().any(|n| n["aria"]["label"] == label),
                "{label}"
            );
        }
        assert!(nodes.values().any(|n| matches!(
            n["aria"]["label"].as_str(),
            Some("验证码" | "Verification code")
        )));
        assert!(
            !nodes
                .values()
                .any(|n| n["aria"]["value"] == "8263" || n["aria"]["label"] == "8263")
        );
    });
}

#[test]
fn groups_request_single_and_multiple_changes_and_respect_disabled() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "pin", 0.5, 0.5);
    click(cx, "modes", 0.75, 0.5);
    click(cx, "actions", 0.75, 0.5);
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert!(s.pinned);
        assert_eq!(s.checked, [false, true]);
        assert_eq!(s.indices, [0, 1]);
    });
    click(cx, "modes", 0.75, 0.5);
    click(cx, "actions", 0.25, 0.5);
    disable(&view, cx);
    for id in ["pin", "modes", "actions"] {
        click(cx, id, 0.25, 0.5);
    }
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert!(s.pinned);
        assert_eq!(s.checked, [false, false]);
        assert_eq!(s.indices, [1]);
    });
}

#[test]
fn disabled_input_group_blocks_its_own_action() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "group", 0.9, 0.5);
    cx.update(|_, cx| assert!(view.read(cx).input.read(cx).value().is_empty()));
    disable(&view, cx);
    click(cx, "group", 0.9, 0.5);
    cx.update(|_, cx| assert_eq!(view.read(cx).clears, 1));
}

#[test]
fn vertical_reverse_only_changes_fill_not_value_direction() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "level", 0.5, 0.25);
    let high = cx.update(|_, cx| view.read(cx).level.read(cx).value().end());
    assert!(high > 70.);
    click(cx, "level", 0.5, 0.75);
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert!(s.level.read(cx).value().end() < 30.);
        assert_eq!(s.releases, 2);
    });
}
