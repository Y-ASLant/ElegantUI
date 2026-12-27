//! Public API smoke tests in a normal view, without Surface or a Gallery model.
#![cfg(feature = "ui-tests")]
use elegant_ui::{self as ui, component::questionnaire, prelude::*};
use kit::{TestAppContext, VisualTestContext};

struct Controls {
    disabled: bool,
    opened: bool,
    destination: SharedString,
    visits: usize,
    copies: usize,
    value: SharedString,
}
impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.value.clone();
        div()
            .w(px(340.))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                Breadcrumb::new("files")
                    .items([
                        BreadcrumbItem::new("home", "Workspace"),
                        BreadcrumbItem::new("locked", "Archive").disabled(true),
                        BreadcrumbItem::new("current", "Today"),
                    ])
                    .disabled(self.disabled)
                    .on_change(cx.listener(|s, key: &SharedString, _, cx| {
                        s.destination = key.clone();
                        cx.notify();
                    })),
            )
            .child(
                Link::new("info")
                    .label("Show info")
                    .disabled(self.disabled)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.visits += 1;
                        cx.notify();
                    })),
            )
            .child(
                Collapsible::new("advanced")
                    .open(self.opened)
                    .label("Advanced")
                    .disabled(self.disabled)
                    .content(
                        div()
                            .debug_selector(|| "nested-control".into())
                            .child("Options"),
                    )
                    .on_change(cx.listener(|s, open: &bool, _, cx| {
                        s.opened = *open;
                        cx.notify();
                    })),
            )
            .child(
                div().debug_selector(|| "copy-target".into()).flex().child(
                    Clipboard::new("copy")
                        .label("Copy value")
                        .value_fn(move |_, _| value.clone())
                        .on_copied(cx.listener(|s, value: &SharedString, _, cx| {
                            assert_eq!(value, &s.value);
                            s.copies += 1;
                            cx.notify();
                        })),
                ),
            )
    }
}
fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
}
fn click(cx: &mut VisualTestContext, target: &'static str) {
    let bounds = cx.debug_bounds(target).expect(target);
    cx.simulate_click(bounds.center(), Default::default());
    draw(cx);
}
fn setup(app: &mut TestAppContext) -> (Entity<Controls>, &mut VisualTestContext) {
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|_, _| Controls {
        disabled: false,
        opened: false,
        destination: "current".into(),
        visits: 0,
        copies: 0,
        value: "first".into(),
    });
    cx.simulate_accessibility_activation();
    draw(cx);
    (view, cx)
}

#[test]
fn path_uses_stable_keys_and_disabled_controls_are_inert() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "crumb-locked");
    cx.update(|_, cx| assert_eq!(view.read(cx).destination.as_ref(), "current"));
    click(cx, "crumb-home");
    click(cx, "inline-link");
    click(cx, "accordion-body");
    assert!(cx.debug_bounds("nested-control").is_some());
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).destination.as_ref(), "home");
        assert_eq!(view.read(cx).visits, 1);
        view.update(cx, |s, cx| {
            s.disabled = true;
            s.destination = "locked".into();
            cx.notify();
        });
    });
    draw(cx);
    click(cx, "crumb-home");
    click(cx, "inline-link");
    click(cx, "accordion-body");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).destination.as_ref(), "locked");
        assert_eq!(view.read(cx).visits, 1);
        assert!(view.read(cx).opened);
    });
}

#[test]
fn clipboard_reads_the_latest_value_and_reports_once() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    cx.update(|_, cx| {
        view.update(cx, |s, cx| {
            s.value = "updated".into();
            cx.notify();
        })
    });
    draw(cx);
    let b = cx.debug_bounds("copy-target").unwrap();
    cx.simulate_click(
        kit::point(b.left() + px(14.), b.center().y),
        Default::default(),
    );
    draw(cx);
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).copies, 1);
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("updated")
        );
    });
}

struct FormView {
    state: Entity<QuestionnaireState>,
    submitted: usize,
}
impl Render for FormView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(360.))
            .child(Questionnaire::new(&self.state).on_submit(cx.listener(
                |s, result: &questionnaire::QuestionnaireSubmission, _, cx| {
                    assert_eq!(
                        result.answer("format").unwrap().choices()[0].as_ref(),
                        "html"
                    );
                    s.submitted += 1;
                    cx.notify();
                },
            )))
    }
}
#[test]
fn required_questions_validate_and_repainting_does_not_duplicate_subscriptions() {
    let mut app = TestAppContext::single();
    app.update(ui::init);
    let (view, cx) = app.add_window_view(|_, cx| {
        let state = cx.new(|cx| {
            QuestionnaireState::new(
                vec![
                    QuestionnaireItemDefinition::new("format", "Format")
                        .with_required(true)
                        .with_choice(QuestionnaireChoiceDefinition::new("html", "HTML"))
                        .with_choice(QuestionnaireChoiceDefinition::new("txt", "Text")),
                ],
                cx,
            )
            .unwrap()
        });
        FormView {
            state,
            submitted: 0,
        }
    });
    cx.simulate_accessibility_activation();
    for _ in 0..4 {
        draw(cx);
    }
    cx.update(|w, cx| {
        let state = view.read(cx).state.clone();
        state.update(cx, |s, cx| {
            assert!(!s.submit(w, cx));
            assert!(s.error("format").is_some());
            s.set_answer(
                "format",
                QuestionnaireAnswer::new().with_choices(["html"]),
                w,
                cx,
            )
            .unwrap();
        });
    });
    draw(cx);
    cx.update(|w, cx| {
        let state = view.read(cx).state.clone();
        assert!(state.update(cx, |s, cx| s.submit(w, cx)));
    });
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).submitted, 1));
}
