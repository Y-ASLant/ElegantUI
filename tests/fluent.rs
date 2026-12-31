//! Keyboard, identity and accessibility contracts in an external GPUI window.
#![cfg(feature = "ui-tests")]
use elegant_ui::{
    kit::{Focusable, TestAppContext, VisualTestContext, base, point, size},
    prelude::*,
};

fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.draw(cx).clear(cx);
    });
}

#[test]
fn action_and_navigation_labels_share_a_centered_line_at_each_scale() {
    struct Labels;
    impl Render for Labels {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_center()
                .child(Button::new("plain").label("配置组件"))
                .child(
                    Button::new("back")
                        .icon("SettingsIcon")
                        .label("返回原示例")
                        .variant(Tone::Accent),
                )
                .child(
                    Segments::new("period")
                        .item(Segment::new("week", "本周").icon("SettingsIcon"))
                        .item(Segment::new("month", "本月")),
                )
                .child(
                    Breadcrumb::new("path")
                        .item(BreadcrumbItem::new("root", "工作区"))
                        .item(BreadcrumbItem::new("draft", "草稿"))
                        .on_change(|_, _, _| {}),
                )
                .child(Link::new("help").label("查看说明").on_click(|_, _, _| {}))
        }
    }

    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|_, _| Labels);
    cx.simulate_resize(size(px(900.), px(120.)));
    for scale in [1., 1.25, 1.5, 2.] {
        cx.simulate_scale_factor_change(scale);
        draw(cx);
        let reference = cx.debug_bounds("button-label-plain").unwrap();
        for (control, label) in [
            ("button-plain", "button-label-plain"),
            ("button-back", "button-label-back"),
            ("segment-week", "segment-label-week"),
            ("segment-month", "segment-label-month"),
            ("crumb-root", "crumb-label-root"),
            ("crumb-root", "crumb-label-draft"),
            ("button-plain", "inline-link"),
        ] {
            let face = cx.debug_bounds(control).unwrap();
            let line = cx.debug_bounds(label).unwrap();
            assert_eq!(
                line.size.height, reference.size.height,
                "{label} at {scale}"
            );
            let error = (line.center().y - face.center().y).abs() * scale;
            // An odd device-pixel line in an even face can only center to half a pixel.
            let tolerance = if scale == 1. { px(0.) } else { px(0.51) };
            assert!(
                error <= tolerance,
                "{label} at {scale}: {line:?} in {face:?}"
            );
        }
    }
}

struct Controls;
impl Render for Controls {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(Button::new("copy").icon("CopyIcon").tooltip("复制选中行"))
            .child(
                Breadcrumb::new("crumb")
                    .items([
                        BreadcrumbItem::new("folder", "项目目录"),
                        BreadcrumbItem::new("selected", "当前项目"),
                    ])
                    .on_change(|_, _, _| {}),
            )
            .child(
                Segments::new("tools").items([
                    Segment::new("settings", "")
                        .icon("SettingsIcon")
                        .accessibility_label("工作区设置"),
                    Segment::new("list", "")
                        .icon("ListIcon")
                        .accessibility_label("列表视图"),
                ]),
            )
            .child(Switch::new("sync").label("同步"))
    }
}

#[test]
fn keyboard_and_assistive_technology_receive_actions_instead_of_asset_names() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|_, _| Controls);
    cx.simulate_accessibility_activation();
    draw(cx);
    cx.update(|w, cx| {
        w.focus_next(cx);
        w.draw(cx).clear(cx);
        assert!(w.focused(cx).is_some());
        let raw = w.debug_a11y_tree_json().expect("active AccessKit tree");
        let tree: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        for (name, role) in [
            ("工作区设置", "Tab"),
            ("列表视图", "Tab"),
            ("复制选中行", "Button"),
            ("项目目录", "Button"),
            ("同步", "Switch"),
        ] {
            let actual = nodes
                .values()
                .find(|n| n["aria"]["label"] == name)
                .unwrap_or_else(|| panic!("missing {name}: {raw}"));
            assert_eq!(actual["aria"]["role"], role, "{name}");
        }
    });
}

#[test]
fn loading_button_names_the_action_and_describes_progress_only_while_busy() {
    struct Busy(bool);
    impl Render for Busy {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Button::new("send").label("Save draft").loading(self.0)
        }
    }
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| set_locale("en", cx));
    let (view, cx) = app.add_window_view(|_, _| Busy(false));
    cx.simulate_accessibility_activation();
    for busy in [false, true, false] {
        view.update(cx, |s, cx| {
            s.0 = busy;
            cx.notify();
        });
        draw(cx);
        cx.update(|w, _| {
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let button = tree["nodes"]
                .as_object()
                .unwrap()
                .values()
                .map(|n| &n["aria"])
                .find(|n| n["label"] == "Save draft")
                .unwrap();
            assert_eq!(button["role"], "Button");
            assert_eq!(
                button["description"].as_str(),
                busy.then_some("Loading"),
                "{button}"
            );
        });
    }
}

#[test]
fn locale_mirrors_segments_and_switch_without_changing_keys() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|_, _| Controls);
    for (locale, rtl) in [
        ("en-US", false),
        ("ar-EG", true),
        ("he", true),
        ("ja-JP", false),
        ("ko", false),
        ("zh-CN", false),
    ] {
        cx.update(|_, cx| {
            set_locale(locale, cx);
            assert_eq!(base::LayoutDirection::global(cx).is_rtl(), rtl);
        });
        draw(cx);
        let first = cx.debug_bounds("segment-settings").unwrap();
        let second = cx.debug_bounds("segment-list").unwrap();
        assert_eq!(first.left() > second.left(), rtl, "{locale}");
        let gap = if rtl {
            first.left() - second.right()
        } else {
            second.left() - first.right()
        };
        assert_eq!(gap, px(1.), "{locale}");
        assert_eq!(
            cx.debug_bounds("segment-selection"),
            Some(first),
            "{locale}"
        );
        assert_eq!(
            cx.debug_bounds("switch-thumb").unwrap().center().x > px(20.),
            rtl
        );
    }
}

struct Navigation {
    placement: elegant_ui::layout::Placement,
    selected: usize,
}

impl Render for Navigation {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let tabs = elegant_ui::layout::navigation(
            "test",
            &[
                ("first", "Home", "AppsIcon"),
                ("second", "Preferences", "SettingsIcon"),
                ("third", "Help", "InfoIcon"),
            ],
            self.selected,
            self.placement,
            w,
            cx,
            move |index, _, cx| {
                owner
                    .update(cx, |view, cx| {
                        view.selected = index;
                        cx.notify();
                    })
                    .unwrap();
            },
        );
        div().flex().flex_col().w_full().child(tabs).child(
            layout::toolbar_for(cx)
                .child(div().debug_selector(|| "sort".into()).w(px(72.)))
                .child(div().debug_selector(|| "filter".into()).w(px(48.))),
        )
    }
}

fn verify_navigation(placement: elegant_ui::layout::Placement) {
    use elegant_ui::layout::Placement;
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let (view, cx) = app.add_window_view(|_, _| Navigation {
        placement,
        selected: 0,
    });
    for (locale, rtl, scale, width) in [
        ("en-US", false, 1., 480.),
        ("ar-EG", true, 1.25, 960.),
        ("he", true, 1.5, 480.),
        ("zh-CN", false, 2., 960.),
    ] {
        let prior = cx.update(|w, cx| w.focused(cx));
        cx.simulate_resize(size(px(width), px(240.)));
        cx.simulate_scale_factor_change(scale);
        cx.update(|w, cx| {
            set_locale(locale, cx);
            w.refresh();
        });
        draw(cx);
        if let Some(focused) = prior {
            cx.update(|w, _| assert!(focused.is_focused(w), "{locale}"));
        }
        let sort = cx.debug_bounds("sort").unwrap();
        let filter = cx.debug_bounds("filter").unwrap();
        assert_eq!(sort.left() > filter.left(), rtl, "{locale}");
        assert_eq!(
            if rtl { sort.right() } else { sort.left() },
            if rtl { px(width) } else { px(0.) }
        );
        let first = cx.debug_bounds("navigation-test-first").unwrap();
        let second = cx.debug_bounds("navigation-test-second").unwrap();
        let track = cx.debug_bounds("navigation-test").unwrap();
        let selected = cx.update(|_, cx| view.read(cx).selected);
        let active = if selected == 0 { first } else { second };
        let current = cx.debug_bounds("navigation-test-marker").unwrap();
        let next = if placement == Placement::Top {
            assert_eq!(first.left() > second.left(), rtl, "{locale}");
            assert!(
                (current.center().x - active.center().x).abs() <= px(1.),
                "{locale}"
            );
            if rtl { "left" } else { "right" }
        } else {
            assert!(first.bottom() <= second.top());
            assert_eq!(
                if rtl { current.right() } else { current.left() },
                if rtl { track.right() } else { track.left() },
                "{locale}"
            );
            assert!((current.center().y - active.center().y).abs() <= px(1.));
            "down"
        };
        cx.simulate_click(first.center(), Default::default());
        draw(cx);
        cx.simulate_keystrokes(next);
        cx.update(|_, cx| assert_eq!(view.read(cx).selected, 0, "{locale}"));
        cx.simulate_keystrokes("enter");
        cx.simulate_event(kit::KeyUpEvent {
            keystroke: kit::Keystroke::parse("enter").unwrap(),
        });
        draw(cx);
        cx.update(|w, cx| {
            assert_eq!(view.read(cx).selected, 1, "{locale}");
            assert!(w.focused(cx).is_some());
        });
    }
}

#[test]
fn top_navigation_tracks_the_logical_start_and_keyboard_order() {
    verify_navigation(elegant_ui::layout::Placement::Top);
}

#[test]
fn side_navigation_moves_the_indicator_without_reversing_rows() {
    verify_navigation(elegant_ui::layout::Placement::Side);
}

struct Groups {
    reverse: bool,
}
impl Render for Groups {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut grid = PropertyGrid::new("inspector");
        let items = if self.reverse {
            [("b", "ビュー"), ("a", "レイアウト")]
        } else {
            [("a", "布局"), ("b", "视图")]
        };
        for (id, title) in items {
            grid = grid.group_with_id(
                id,
                title,
                [Property::new("common", "可见", PropertyValue::Toggle(true))],
            );
        }
        grid
    }
}

#[test]
fn reordered_translated_groups_keep_their_own_expansion() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|_, _| Groups { reverse: false });
    cx.update(|_, cx| set_reduce_motion(true, cx));
    cx.simulate_resize(size(px(390.), px(240.)));
    draw(cx);
    assert!(cx.debug_bounds("properties-a").is_some());
    cx.simulate_click(point(px(38.), px(16.)), Default::default());
    draw(cx);
    assert!(cx.debug_bounds("properties-a").is_none());
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.reverse = true;
            cx.notify();
        })
    });
    draw(cx);
    assert!(cx.debug_bounds("properties-a").is_none());
    assert!(cx.debug_bounds("properties-b").is_some());
}

struct Edit(Entity<DataGridState>);
impl Render for Edit {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        DataGrid::new(&self.0)
    }
}

#[test]
fn grid_tab_commits_and_shift_tab_returns_to_the_previous_cell() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|w, cx| {
        Edit(cx.new(|cx| DataGridState::new(["项目", "数量"], [["A", "1"], ["B", "2"]], w, cx)))
    });
    draw(cx);
    cx.update(|w, cx| view.read(cx).0.read(cx).focus_handle(cx).focus(w, cx));
    for (steps, cell) in [
        ("right enter tab", (1, 0)),
        ("enter shift-tab", (0, 1)),
        ("enter escape", (0, 1)),
    ] {
        cx.simulate_keystrokes(steps);
        draw(cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).0.read(cx).cursor(), cell, "{steps}"));
    }
}

struct Suggestions {
    input: Entity<InputState>,
    reordered: bool,
    selected: Option<SharedString>,
}

impl Render for Suggestions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items = if self.reordered {
            ["Beta", "Alpha", "Beta"]
        } else {
            ["Alpha", "Beta", "Alpha"]
        };
        AutoComplete::new(&self.input).items(items).on_confirm(
            cx.listener(|this, value: &SharedString, _, _| this.selected = Some(value.clone())),
        )
    }
}

#[test]
fn async_completion_keeps_the_active_suggestion_when_results_move() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(|w, cx| Suggestions {
        input: cx.new(|cx| InputState::new(w, cx)),
        reordered: false,
        selected: None,
    });
    cx.update(|w, cx| view.read(cx).input.read(cx).focus_handle(cx).focus(w, cx));
    draw(cx);
    assert!(cx.debug_bounds("suggestion-1").is_some());
    assert!(cx.debug_bounds("suggestion-2").is_none());
    let list = cx.debug_bounds("suggestions-list").unwrap();
    let first = cx.debug_bounds("suggestion-face-0").unwrap();
    let second = cx.debug_bounds("suggestion-face-1").unwrap();
    assert_eq!(first.top() - list.top(), px(5.));
    assert_eq!(second.top() - first.bottom(), px(2.));
    assert_eq!(list.bottom() - second.bottom(), px(5.));
    assert_eq!(first.left() - list.left(), list.right() - first.right());
    assert_eq!(first.size, second.size);
    cx.simulate_keystrokes("down");
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.reordered = true;
            cx.notify();
        })
    });
    draw(cx);
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).selected.as_deref(), Some("Beta")));
}
