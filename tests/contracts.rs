//! Consumer-facing contracts. Keep this target independent of the Gallery.
use elegant_ui::{self as ui, prelude::*};

#[test]
fn change_handlers_and_option_builders_are_interchangeable() {
    fn accepts<T: OnChange<Value = bool>>(widget: T) -> T {
        widget.on_change(|_, _, _| {})
    }
    fn inert<T: Disableable>(item: T) -> T {
        item.disabled(true)
    }
    let _ = accepts(Switch::new("switch"));
    let _ = accepts(Checkbox::new("check"));
    let _ = accepts(Radio::new("radio"));
    let _ = accepts(Collapsible::new("section"));
    let _ = accepts(Popover::new("popover"));
    let _ = Segments::new("segments").items([inert(Segment::new("a", "A"))]);
    let _ = Accordion::new("accordion").items([inert(AccordionItem::new("a", "A", div()))]);
    let _ = Sidebar::new("nav").items([inert(SidebarItem::new("a", "A"))]);
    let _ = inert(ListItem::new("a", "A"));
    let _ = TabBar::new("tabs").on_change(|_: &usize, _, _| {});
    let _ = Resizable::new("panels").on_change(|_: &[kit::Pixels], _, _| {});
}
#[test]
fn geometry_and_motion_follow_the_fluent_scale() {
    use std::time::Duration;
    use ui::design::{control_height, radius, timing};
    for (size, want) in [
        (ControlSize::XSmall, 20.),
        (ControlSize::Small, 24.),
        (ControlSize::Medium, 32.),
        (ControlSize::Large, 40.),
        (ControlSize::Size(px(7.)), 18.),
        (ControlSize::Size(px(35.)), 35.),
    ] {
        assert_eq!(control_height(size), px(want));
    }
    assert!(radius::CONTROL < radius::SURFACE);
    assert_eq!(timing::CONTROL, Duration::from_millis(167));
    assert!(timing::FAST < timing::CONTROL && timing::CONTROL < timing::NAVIGATION);
    assert_eq!(ui::theme::motion_duration(), timing::CONTROL);
}

#[test]
fn heat_requires_an_explicit_rule_in_all_builds() {
    for key in ["cpu", "io", "mem", "power", "price"] {
        assert_eq!(Column::new(key, key, px(80.)).opacity(100.), 0.);
    }
    let col = Column::new("score", "Score", px(80.)).heat_by(|n| n as f32 / 100.);
    assert_eq!(col.opacity(50.), 0.5);
    assert_eq!(col.opacity(f64::NAN), 0.);
    #[cfg(feature = "models")]
    assert!(ui::models::heat::heat_alpha("cpu", 50.) > 0.);
}

#[cfg(feature = "ui-tests")]
mod view {
    use super::*;
    use kit::{TestAppContext, VisualTestContext};

    struct Pickers {
        color: Entity<ColorPickerState>,
        date: Entity<DatePickerState>,
        edits: [usize; 2],
        disabled: bool,
    }

    impl Render for Pickers {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    DatePicker::new(&self.date)
                        .disabled(self.disabled)
                        .on_change(cx.listener(|s, _, _, cx| {
                            s.edits[0] += 1;
                            cx.notify();
                        })),
                )
                .child(
                    ColorPicker::new(&self.color)
                        .disabled(self.disabled)
                        .on_change(cx.listener(|s, _, _, cx| {
                            s.edits[1] += 1;
                            cx.notify();
                        })),
                )
        }
    }
    fn draw(cx: &mut VisualTestContext) {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        });
    }
    #[test]
    fn repeated_renders_do_not_multiply_picker_callbacks() {
        let mut app = TestAppContext::single();
        app.update(ui::init);
        app.update(ui::init);
        let (view, cx) = app.add_window_view(|w, cx| Pickers {
            color: cx.new(|cx| ColorPickerState::new(w, cx)),
            date: cx.new(|cx| DatePickerState::new(w, cx)),
            edits: [0; 2],
            disabled: false,
        });
        for (disabled, expected) in [(false, 1), (true, 1), (false, 2)] {
            cx.update(|_, cx| {
                view.update(cx, |s, cx| {
                    s.disabled = disabled;
                    cx.notify();
                })
            });
            for _ in 0..4 {
                draw(cx);
            }
            cx.update(|_, cx| {
                let date = view.read(cx).date.clone();
                let color = view.read(cx).color.clone();
                date.update(cx, |state, cx| {
                    cx.emit(DatePickerEvent::Change(state.date_time()))
                });
                color.update(cx, |state, cx| {
                    cx.emit(ColorPickerEvent::Change(state.value()))
                });
            });
            draw(cx);
            cx.update(|_, cx| assert_eq!(view.read(cx).edits, [expected; 2]));
        }
    }
}

#[test]
fn form_accepts_native_fields_and_accessible_fields() {
    use elegant_ui::kit::component::form as native;
    let _ = Form::new("record")
        .child(native::Field::new().label("First"))
        .children([native::Field::new().label("Second")])
        .child(FormField::new().required(true).label("Third"))
        .children([FormField::new().label("Fourth")]);
    let _: native::Field = FormField::new()
        .label("Name")
        .child(Label::new("Project"))
        .into();
    let _ = native::Form::new().child(FormField::new().label("Native"));
}
