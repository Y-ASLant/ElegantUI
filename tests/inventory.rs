//! A controlled edit flow exercised through the public API.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;
use kit::{TestAppContext, VisualTestContext};

struct Inventory {
    quantity: Entity<InputState>,
    selected: SharedString,
    saved: Vec<(SharedString, u32)>,
}

impl Inventory {
    fn value(&self, cx: &App) -> Option<u32> {
        self.quantity.read(cx).value().parse().ok()
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if let Some(n) = self.value(cx)
            && self.saved.is_empty()
        {
            self.saved.push((self.selected.clone(), n));
            cx.notify();
        }
    }
}

impl Render for Inventory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let invalid = self.value(cx).is_none();
        div()
            .flex()
            .flex_col()
            .w(px(270.))
            .gap_2()
            .child(
                Select::new("item")
                    .selected(self.selected.clone())
                    .search_placeholder("Search")
                    .item("item-1", "Paper")
                    .item("item-2", "Folder")
                    .on_change(cx.listener(|s, id: &SharedString, w, cx| {
                        s.selected = id.clone();
                        s.quantity.update(cx, |field, cx| field.focus(w, cx));
                        cx.notify();
                    })),
            )
            .child(
                TextField::new(&self.quantity)
                    .label("Quantity")
                    .invalid(invalid)
                    .on_event(cx.listener(|s, e: &InputEvent, _, cx| match e {
                        InputEvent::PressEnter { .. } => s.submit(cx),
                        InputEvent::Change => cx.notify(),
                        _ => {}
                    })),
            )
            .when(invalid, |d| {
                d.child(
                    div()
                        .debug_selector(|| "error".into())
                        .child("Enter a whole number"),
                )
            })
            .child(
                Button::new("save")
                    .label("Save")
                    .disabled(invalid || !self.saved.is_empty())
                    .on_click(cx.listener(|s, _, _, cx| s.submit(cx))),
            )
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.draw(cx).clear(cx);
    });
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let target = cx.debug_bounds(id).expect(id).center();
    cx.simulate_click(target, Default::default());
    draw(cx);
}

#[test]
fn filtered_edit_keeps_the_record_and_submits_once_after_correction() {
    for keyboard in [true, false] {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut handle = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let model = cx.new(|cx| Inventory {
                quantity: cx.new(|cx| InputState::new(w, cx)),
                selected: "item-1".into(),
                saved: vec![],
            });
            handle = Some(model.clone());
            kit::base::Root::new(model, w, cx)
        });
        let model = handle.unwrap();
        draw(cx);
        click(cx, "select-trigger");
        cx.simulate_input("Folder");
        draw(cx);
        if keyboard {
            cx.simulate_keystrokes("enter");
        } else {
            click(cx, "choice-face-0");
        }
        draw(cx);
        cx.simulate_input("x");
        draw(cx);
        assert!(cx.debug_bounds("error").is_some());
        if keyboard {
            cx.simulate_keystrokes("enter");
        } else {
            click(cx, "button-save");
        }
        cx.update(|w, cx| {
            let s = model.read(cx);
            assert!(s.saved.is_empty());
            assert_eq!(s.selected.as_ref(), "item-2");
            assert_eq!(s.quantity.read(cx).value().as_ref(), "x");
            assert!(s.quantity.read(cx).focus_handle(cx).is_focused(w));
        });
        cx.simulate_keystrokes("backspace");
        cx.simulate_input("12");
        draw(cx);
        assert!(cx.debug_bounds("error").is_none());
        if keyboard {
            cx.simulate_keystrokes("enter enter");
        } else {
            click(cx, "button-save");
            click(cx, "button-save");
        }
        cx.update(|_, cx| assert_eq!(model.read(cx).saved, [("item-2".into(), 12)]));
    }
}
