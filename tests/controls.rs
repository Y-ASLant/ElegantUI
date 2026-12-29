//! Public controls mounted in a plain GPUI view, without Surface or optional demo models.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;
use gpui_kit::{MouseButton, Pixels, Size, TestAppContext, VisualTestContext, point, size};
use std::rc::Rc;

struct Demo {
    expanded: Vec<SharedString>,
    page: usize,
    count: usize,
    command: SharedString,
    time: Entity<TimeFieldState>,
    edits: usize,
    tree: Entity<TreeState>,
    list: Entity<ListState>,
    selections: usize,
    selected: SharedString,
    side: SharedString,
    panels: Entity<ResizableState>,
    sizes: Rc<Vec<Size<Pixels>>>,
    scroll: VirtualListScrollHandle,
    built: usize,
    highest: usize,
}

fn sample(id: &'static str, element: impl IntoElement) -> Div {
    div()
        .flex()
        .w_full()
        .flex_shrink_0()
        .debug_selector(move || id.into())
        .child(element)
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = VirtualList::new(
            "variables",
            cx.entity(),
            self.sizes.clone(),
            |s, i, _, _| {
                s.built += 1;
                s.highest = s.highest.max(i);
                div().h(s.sizes[i].height).w_full().child(i.to_string())
            },
        )
        .track_scroll(&self.scroll);
        let select = || {
            cx.listener(|s, v: &SharedString, _, cx| {
                s.selections += 1;
                s.selected = v.clone();
                cx.notify();
            })
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .w(px(280.))
            .items_start()
            .child(sample(
                "folds",
                Accordion::new("fold")
                    .expanded(self.expanded.clone())
                    .item(AccordionItem::new(
                        "a",
                        "A",
                        div().h(px(22.)).child("content"),
                    ))
                    .item(AccordionItem::new(
                        "b",
                        "B",
                        div().h(px(22.)).child("content"),
                    ))
                    .item(AccordionItem::new("x", "Disabled", "X").disabled(true))
                    .on_change(cx.listener(|s, v: &[SharedString], _, cx| {
                        s.expanded = v.to_vec();
                        cx.notify();
                    })),
            ))
            .child(sample(
                "profile",
                Avatar::new("face")
                    .name("Lin Yu")
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.count += 1;
                        cx.notify();
                    })),
            ))
            .child(sample(
                "empty",
                Empty::new("empty").title("Empty").action(
                    Button::new("create")
                        .small()
                        .label("Create")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify();
                        })),
                ),
            ))
            .child(sample(
                "loader",
                Skeleton::new("load")
                    .lines(2)
                    .avatar(true)
                    .loading(self.count == 0)
                    .child(div().debug_selector(|| "loaded".into()).child("ready")),
            ))
            .child(sample(
                "pages",
                Pagination::new("pages", self.page, 7)
                    .small()
                    .on_change(cx.listener(|s, n: &usize, _, cx| {
                        s.page = *n;
                        cx.notify();
                    })),
            ))
            .child(
                div().debug_selector(|| "split-button".into()).flex().child(
                    DropdownButton::new("export")
                        .label("Save")
                        .item(MenuItem::new("png", "PNG"))
                        .item(MenuItem::new("svg", "SVG"))
                        .on_change(cx.listener(|s, key: &SharedString, _, cx| {
                            s.command = key.clone();
                            cx.notify();
                        }))
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify();
                        })),
                ),
            )
            .child(sample(
                "time",
                TimeField::new(&self.time).on_change(cx.listener(|s, _, _, cx| {
                    s.edits += 1;
                    cx.notify();
                })),
            ))
            .child(sample("tree", Tree::new(&self.tree).on_change(select())).h(px(94.)))
            .child(sample("list", List::new(&self.list).on_change(select())).h(px(104.)))
            .child(sample("rows", rows).h(px(100.)))
            .child(
                sample(
                    "sidebar",
                    Sidebar::new("nav")
                        .selected(self.side.clone())
                        .item(SidebarItem::new("work", "Work"))
                        .item(SidebarItem::new("team", "Team"))
                        .on_change(cx.listener(|s, key: &SharedString, _, cx| {
                            s.side = key.clone();
                            cx.notify();
                        })),
                )
                .h(px(116.)),
            )
            .child(
                sample(
                    "panels",
                    Resizable::new("areas")
                        .with_state(&self.panels)
                        .child(
                            resizable_panel()
                                .size(px(110.))
                                .size_range(px(64.)..px(200.))
                                .child(
                                    div()
                                        .size_full()
                                        .debug_selector(|| "left-panel".into())
                                        .child("Left"),
                                ),
                        )
                        .child(
                            resizable_panel()
                                .size_range(px(60.)..px(240.))
                                .child("Right"),
                        ),
                )
                .h(px(70.)),
            )
    }
}

fn setup(app: &mut TestAppContext) -> (Entity<Demo>, &mut VisualTestContext) {
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let demo = cx.new(|cx| Demo {
            expanded: vec![],
            page: 1,
            count: 0,
            edits: 0,
            command: "".into(),
            selections: 0,
            selected: "".into(),
            side: "work".into(),
            time: cx.new(|cx| TimeFieldState::new(w, cx)),
            tree: cx.new(|cx| {
                TreeState::new(cx).items(vec![
                    TreeItem::new("root", "Root").child(TreeItem::new("leaf", "Leaf")),
                ])
            }),
            list: cx.new(|cx| {
                List::state(
                    [
                        ListItem::new("one", "One"),
                        ListItem::new("two", "Two").disabled(true),
                        ListItem::new("three", "Three"),
                    ],
                    w,
                    cx,
                )
            }),
            panels: cx.new(|_| ResizableState::default()),
            sizes: Rc::new(
                (0..10_000)
                    .map(|i| size(px(0.), px(if i % 2 == 0 { 20. } else { 32. })))
                    .collect(),
            ),
            scroll: VirtualListScrollHandle::new(),
            built: 0,
            highest: 0,
        });
        view = Some(demo.clone());
        kit::base::Root::new(demo, w, cx)
    });
    cx.simulate_resize(size(px(620.), px(1200.)));
    draw(cx);
    (view.unwrap(), cx)
}
fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
}
fn click(cx: &mut VisualTestContext, id: &'static str, x: f32, y: f32) {
    let b = cx.debug_bounds(id).expect(id);
    cx.simulate_click(b.origin + point(px(x), px(y)), Default::default());
    draw(cx);
}
#[test]
fn accordion_uses_keys_and_leaves_disabled_sections_alone() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "folds", 22., 16.);
    cx.update(|_, cx| assert_eq!(view.read(cx).expanded, vec![SharedString::from("a")]));
    click(cx, "folds", 22., 77.);
    cx.update(|_, cx| assert_eq!(view.read(cx).expanded, vec![SharedString::from("b")]));
    click(cx, "folds", 22., 108.);
    cx.update(|_, cx| assert_eq!(view.read(cx).expanded, vec![SharedString::from("b")]));
}
#[test]
fn identity_and_empty_actions_switch_out_the_skeleton() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    assert!(cx.debug_bounds("loaded").is_none());
    click(cx, "profile", 14., 14.);
    assert!(cx.debug_bounds("loaded").is_some());
    let area = cx.debug_bounds("empty").unwrap();
    cx.simulate_click(
        point(area.center().x, area.bottom() - px(12.)),
        Default::default(),
    );
    cx.update(|_, cx| assert_eq!(view.read(cx).count, 2));
}
#[test]
fn page_changes_and_split_menu_commands_are_distinct() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "pages", 12., 12.);
    cx.update(|_, cx| assert_eq!(view.read(cx).page, 1));
    click(cx, "pages", 64., 12.);
    cx.update(|_, cx| assert_eq!(view.read(cx).page, 2));
    click(cx, "split-button", 22., 16.);
    let area = cx.debug_bounds("split-button").unwrap();
    cx.simulate_click(
        point(area.right() - px(14.), area.center().y),
        Default::default(),
    );
    draw(cx);
    cx.simulate_keystrokes("down enter");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).command.as_ref(), "svg");
        assert_eq!(view.read(cx).count, 1);
    });
}
#[test]
fn segmented_time_edits_do_not_accumulate_listeners() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    for _ in 0..3 {
        draw(cx);
    }
    click(cx, "time", 12., 16.);
    cx.simulate_keystrokes("up right up");
    cx.update(|_, cx| {
        let d = view.read(cx);
        assert_eq!(d.edits, 2);
        assert_eq!(d.time.read(cx).selected_segment(), TimeSegment::Minute);
        assert_eq!(d.time.read(cx).time().minute(), 1);
    });
}
#[test]
fn tree_and_list_publish_stable_keys() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "tree", 32., 16.);
    click(cx, "tree", 45., 47.);
    cx.update(|_, cx| assert_eq!(view.read(cx).selected.as_ref(), "leaf"));
    cx.simulate_keystrokes("up");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).selected.as_ref(), "root");
        assert_eq!(view.read(cx).selections, 3);
    });
    click(cx, "list", 30., 15.);
    cx.update(|_, cx| assert_eq!(view.read(cx).selected.as_ref(), "one"));
    click(cx, "list", 30., 48.);
    cx.update(|_, cx| assert_eq!(view.read(cx).selected.as_ref(), "one"));
    for (key, expected) in [("down", "three"), ("up", "one"), ("up", "three")] {
        cx.simulate_keystrokes(key);
        draw(cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).selected.as_ref(), expected));
    }
}
#[test]
fn virtual_list_draws_a_bounded_range_and_can_jump_to_the_end() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    cx.update(|_, cx| {
        let d = view.read(cx);
        assert!(d.built > 0 && d.built < 100, "{}", d.built);
        assert!(d.highest < 30);
        d.scroll.scroll_to_bottom();
    });
    draw(cx);
    draw(cx);
    cx.update(|_, cx| {
        let d = view.read(cx);
        assert_eq!(d.highest, 9999);
        assert!(d.built < 200, "{}", d.built);
    });
}
#[test]
fn sidebar_dispatches_and_resize_handle_redistributes_space() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app);
    click(cx, "sidebar", 42., 64.);
    cx.update(|_, cx| assert_eq!(view.read(cx).side.as_ref(), "team"));
    let b = cx.debug_bounds("left-panel").unwrap();
    let start = point(b.right(), b.center().y);
    let dest = start + point(px(36.), px(0.));
    cx.simulate_mouse_move(start, None, Default::default());
    cx.simulate_mouse_down(start, MouseButton::Left, Default::default());
    cx.simulate_mouse_move(dest, MouseButton::Left, Default::default());
    cx.simulate_mouse_up(dest, MouseButton::Left, Default::default());
    draw(cx);
    let after = cx.debug_bounds("left-panel").unwrap();
    assert!(
        after.size.width > b.size.width + px(20.),
        "{b:?} => {after:?}"
    );
}

#[test]
fn closing_a_window_with_a_popup_releases_the_list_and_its_owner() {
    let mut app = TestAppContext::single();
    for _ in 0..4 {
        let (view, cx) = setup(&mut app);
        let owner = view.downgrade();
        let (list, sizes) = cx.update(|_, cx| {
            let state = view.read(cx);
            (state.list.downgrade(), Rc::downgrade(&state.sizes))
        });
        let area = cx.debug_bounds("split-button").unwrap();
        cx.simulate_click(
            point(area.right() - px(14.), area.center().y),
            Default::default(),
        );
        draw(cx);
        drop(view);
        cx.update(|window, _| window.remove_window());
        app.run_until_parked();
        assert!(owner.upgrade().is_none());
        assert!(list.upgrade().is_none());
        assert!(sizes.upgrade().is_none());
    }
}
