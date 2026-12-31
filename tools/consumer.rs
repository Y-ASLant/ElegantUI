//! The modules are populated directly from the clipboard exporter.
use elegant_ui::prelude::*;

struct ExportForm {
    name: Entity<InputState>,
    format: Entity<Option<SharedString>>,
    draft: FormModel<(SharedString, Option<SharedString>)>,
    _enter: Subscription,
    saved: Vec<(SharedString, SharedString)>,
}

impl ExportForm {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(w, cx));
        let enter = cx.subscribe_in(&name, w, |form, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                form.save(w, cx);
            }
        });
        Self {
            name,
            format: cx.new(|_| None),
            draft: FormModel::new(("".into(), None)),
            _enter: enter,
            saved: vec![],
        }
    }
    fn save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.draft
            .edit("name", |data| data.0 = self.name.read(cx).value());
        self.draft
            .edit("format", |data| data.1 = self.format.read(cx).clone());
        match self.draft.submit(|(name, format)| {
            let mut errors = Vec::new();
            if name.trim().is_empty() {
                errors.push(FieldError::new("name", "请输入名称"));
            }
            if format.is_none() {
                errors.push(FieldError::new("format", "请选择格式"));
            }
            errors
        }) {
            Err(issue) if issue.field == "name" => {
                self.name.update(cx, |input, cx| input.focus(w, cx));
            }
            Ok(Some((name, Some(format)))) => {
                self.saved.push((name.clone(), format.clone()));
                self.draft.finish(Ok(()));
                Toast::new("已保存").variant(ToastKind::Success).show(w, cx);
            }
            Ok(Some((_, None))) => unreachable!("format was validated"),
            Err(_) | Ok(None) => {}
        }
        cx.notify();
    }
}
impl Render for ExportForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let issue = self
            .draft
            .error("name")
            .or_else(|| self.draft.error("format"));
        div()
            .size_full()
            .bg(p.background)
            .text_color(p.ink)
            .p_4()
            .child(
                elegant_ui::layout::column()
                    .w(px(280.))
                    .child(
                        div()
                            .debug_selector(|| "name".into())
                            .child(input::sample(&self.name)),
                    )
                    .child(select::field(self.format.clone(), cx))
                    .when_some(issue.map(str::to_owned), |d, error| {
                        d.child(div().text_color(p.danger).child(error))
                    })
                    .child(div().flex().items_start().child(
                        div().debug_selector(|| "save".into()).child(button::sample(
                            cx.listener(|view, _, w, cx| view.save(w, cx)),
                        )),
                    )),
            )
    }
}
fn main() {
    ElegantApp::new()
        .title("保存文档")
        .size(420., 300.)
        .locale("zh-CN")
        .run(ExportForm::new);
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn copied_nondefault_properties_affect_rendering_and_activation() {
    struct Preview {
        customized: bool,
        clicks: usize,
        changes: usize,
    }
    impl Render for Preview {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let click = cx.listener(|s, _: &ClickEvent, _, _| s.clicks += 1);
            let change = cx.listener(|s, _: &bool, _, _| s.changes += 1);
            let group = layout::column().items_start().p_4();
            if self.customized {
                group
                    .child(custom_button::sample(click))
                    .child(custom_switch::sample(false, change))
            } else {
                group
                    .child(button::sample(click))
                    .child(switch::sample(false, change))
            }
        }
    }
    for customized in [false, true] {
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let (model, cx) = app.add_window_view(|_, _| Preview {
            customized,
            clicks: 0,
            changes: 0,
        });
        cx.simulate_resize(kit::size(px(600.), px(320.)));
        cx.update(|w, cx| w.draw(cx).clear(cx));
        for id in ["button-action", "switch-thumb"] {
            let bounds = cx.debug_bounds(id).expect(id);
            assert!(bounds.size.width > px(0.) && bounds.size.height > px(0.));
            cx.simulate_click(bounds.center(), Default::default());
        }
        cx.update(|_, cx| {
            let s = model.read(cx);
            // The inspector's custom configuration disables both controls.
            let expected = usize::from(!customized);
            assert_eq!((s.clicks, s.changes), (expected, expected));
        });
    }
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn copied_controls_compose_in_a_clean_host() {
    let mut app = kit::TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| elegant_ui::set_reduce_motion(true, cx));
    let mut model = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| ExportForm::new(w, cx));
        model = Some(view.clone());
        kit::base::Root::new(view, w, cx)
    });
    let model = model.unwrap();
    cx.simulate_resize(kit::size(px(600.), px(480.)));
    let draw = |cx: &mut kit::VisualTestContext| {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
    };
    let click = |cx: &mut kit::VisualTestContext, id: &'static str| {
        let center = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(center, Default::default());
        draw(cx);
    };
    draw(cx);
    draw(cx);
    click(cx, "save");
    cx.update(|_, cx| assert_eq!(model.read(cx).draft.error("name"), Some("请输入名称")));
    click(cx, "name");
    cx.simulate_input("报告");
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let view = model.read(cx);
        assert_eq!(view.draft.error("format"), Some("请选择格式"));
        assert!(view.saved.is_empty());
    });
    draw(cx);
    click(cx, "select-trigger");
    draw(cx);
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|_, cx| assert!(model.read(cx).format.read(cx).is_none()));
    click(cx, "select-trigger");
    draw(cx);
    click(cx, "choice-face-2");
    draw(cx);
    click(cx, "save");
    draw(cx);
    cx.update(|_, cx| {
        let form = model.read(cx);
        assert!(form.draft.error("name").is_none() && form.draft.error("format").is_none());
        assert_eq!(form.saved.len(), 1);
        assert_eq!(form.saved[0].0.as_ref(), "报告");
        assert_eq!(form.saved[0].1.as_ref(), "svg");
    });
    click(cx, "name");
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let form = model.read(cx);
        assert_eq!(form.saved.len(), 2, "one click and one Enter");
        assert_eq!(form.saved[0], form.saved[1]);
    });
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn copied_forms_keep_distinct_state_even_from_the_same_call_site() {
    use std::{cell::RefCell, rc::Rc};
    struct Pair {
        explicit: bool,
        reversed: bool,
    }
    impl Render for Pair {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut column = div().flex().flex_col();
            for key in if self.reversed {
                ["two", "one"]
            } else {
                ["one", "two"]
            } {
                column = if self.explicit {
                    column.child(form::sample_with_id(key, cx))
                } else {
                    column.child(div().id(key).child(form::sample(w, cx)))
                };
            }
            column
        }
    }
    for explicit in [false, true] {
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let watch = seen.clone();
        let _subscription = app.update(|cx| {
            cx.observe_new::<InputState>(move |_, _, cx| watch.borrow_mut().push(cx.weak_entity()))
        });
        let (view, cx) = app.add_window_view(|_, _| Pair {
            explicit,
            reversed: false,
        });
        cx.simulate_resize(kit::size(px(640.), px(520.)));
        let render = |cx: &mut kit::VisualTestContext| {
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            })
        };
        render(cx);
        let fields = seen
            .borrow()
            .iter()
            .filter_map(|v| v.upgrade())
            .collect::<Vec<_>>();
        assert_eq!(fields.len(), 2);
        cx.update(|w, cx| fields[0].update(cx, |state, cx| state.set_value("Edited", w, cx)));
        view.update(cx, |s, cx| {
            s.reversed = true;
            cx.notify()
        });
        render(cx);
        assert_eq!(seen.borrow().len(), 2, "reordering must reuse both editors");
        cx.update(|_, cx| {
            assert_eq!(fields[0].read(cx).value().as_ref(), "Edited");
            assert!(fields[1].read(cx).value().is_empty());
        });
    }
}
