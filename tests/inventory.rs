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

fn inventory_window(app: &mut TestAppContext) -> (Entity<Grid>, &mut VisualTestContext) {
    let mut handle = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let grid = cx.new(|cx| {
            Grid::new(
                vec![Column::new("name", "Item", px(200.))],
                vec![Row::new("A", "Paper"), Row::new("B", "Folder")],
                cx,
            )
        });
        handle = Some(grid.clone());
        kit::base::Root::new(grid, w, cx)
    });
    draw(cx);
    cx.simulate_click(kit::point(px(25.), px(48.)), Default::default());
    draw(cx);
    (handle.unwrap(), cx)
}

#[test]
fn a_validation_target_scrolls_into_view_without_replacing_live_input() {
    struct Editor(Entity<DataGridState>);
    impl Render for Editor {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DataGrid::new(&self.0)
        }
    }
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|w, cx| {
        Editor(cx.new(|cx| {
            DataGridState::new(
                ["SKU", "Units"],
                (0..500).map(|i| [i.to_string(), "1".to_string()]),
                w,
                cx,
            )
        }))
    });
    cx.simulate_resize(kit::size(px(360.), px(210.)));
    draw(cx);
    let state = cx.update(|_, cx| view.read(cx).0.clone());
    cx.update(|w, cx| {
        state.update(cx, |grid, cx| {
            assert!(grid.focus_cell(499, 1, w, cx));
            assert!(!grid.focus_cell(500, 1, w, cx));
            assert!(!grid.focus_cell(499, 2, w, cx));
            assert_eq!(grid.cursor(), (499, 1));
            assert_eq!(grid.selection_tsv(), "1");
        })
    });
    draw(cx);
    assert!(cx.debug_bounds("edit-cell-499-1").is_some());
    cx.simulate_keystrokes("f2");
    draw(cx);
    cx.simulate_input("22");
    cx.update(|w, cx| {
        state.update(cx, |grid, cx| {
            assert!(grid.is_editing());
            assert!(!grid.focus_cell(0, 0, w, cx));
            assert_eq!(grid.cursor(), (499, 1));
        })
    });
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(state.read(cx).cell(499, 1), Some("22")));
}

#[test]
fn cancelling_a_grid_menu_restores_only_its_own_window() {
    use kit::Focusable;
    use std::{cell::Cell, rc::Rc};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut other_window = app.clone();
    let (first, a) = inventory_window(&mut app);
    let (second, b) = inventory_window(&mut other_window);
    assert_eq!(a.windows().len(), 2);
    let open = |ui: &mut VisualTestContext| {
        let count = Rc::new(Cell::new(0));
        let calls = count.clone();
        ui.update(|w, cx| {
            assert!(
                Menu::new(vec![MenuItem::new("edit", "Edit")])
                    .on_change(move |_, _, _| calls.set(calls.get() + 1))
                    .show_at(kit::point(px(25.), px(48.)), w, cx)
            );
        });
        draw(ui);
        count
    };
    let cancelled = open(a);
    let accepted = open(b);
    a.simulate_keystrokes("escape");
    draw(a);
    a.update(|w, cx| assert!(first.read(cx).focus_handle(cx).is_focused(w)));
    b.update(|w, cx| assert!(!second.read(cx).focus_handle(cx).is_focused(w)));
    b.simulate_keystrokes("down enter");
    draw(b);
    assert_eq!((cancelled.get(), accepted.get()), (0, 1));
    b.update(|w, cx| assert!(second.read(cx).focus_handle(cx).is_focused(w)));
    a.simulate_keystrokes("down");
    a.update(|_, cx| assert_eq!(first.read(cx).selected(), ["B"]));
    b.update(|_, cx| assert_eq!(second.read(cx).selected(), ["A"]));
}

#[test]
fn refresh_and_retry_keep_the_edit_bound_to_its_record() {
    use elegant_ui::flow::{FieldError, FormModel, LoadState, Resource};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (grid, cx) = inventory_window(&mut app);
    let key = cx.update(|_, cx| grid.read(cx).selected()[0].clone());
    assert_eq!(key, "A");
    let mut edit = FormModel::new((key, 10_u32));
    edit.edit("quantity", |row| row.1 = 12);
    let mut queries = Resource::<Vec<Row>>::default();
    let old = queries.begin();
    let current = queries.begin();
    assert!(queries.resolve(
        current,
        Ok(Some(vec![Row::new("B", "Folder"), Row::new("A", "Paper")]))
    ));
    assert!(!queries.resolve(old, Ok(Some(vec![Row::new("B", "Folder")]))));
    let LoadState::Ready(rows) = queries.state() else {
        panic!("missing refreshed inventory")
    };
    grid.update(cx, |g, cx| {
        g.replace_rows(rows.clone(), cx);
        assert_eq!(g.selected(), ["A"]);
        assert_eq!(g.visible_rows().next().unwrap().key(), "B");
    });

    let mut writes = Resource::<()>::default();
    let pending = writes.begin();
    let first = edit.submit(|_| vec![]).unwrap().unwrap().clone();
    assert!(edit.submit(|_| vec![]).unwrap().is_none());
    grid.update(cx, |g, cx| g.patch_rows([], &["B".into()], cx));
    cx.run_until_parked();
    assert!(writes.resolve(pending, Err("timeout".into())));
    edit.finish(Err(FieldError::new("quantity", "timeout")));
    assert_eq!(edit.error("quantity"), Some("timeout"));
    assert_eq!(edit.value(), &first);

    let retry = writes.begin();
    let next = edit.submit(|_| vec![]).unwrap().unwrap();
    assert_eq!((next.0.as_str(), next.1), ("A", 12));
    assert!(writes.resolve(retry, Ok(Some(()))));
    edit.finish(Ok(()));
    edit.edit("quantity", |row| row.1 = 13);
    assert_eq!(edit.reset(), Some(&first));
    cx.update(|_, cx| assert_eq!(grid.read(cx).selected(), ["A"]));
}
