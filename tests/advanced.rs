//! Behavior of the advanced controls without the Gallery or a demo model.
#![cfg(feature = "ui-tests")]
use elegant_ui::prelude::*;

#[path = "advanced/services.rs"]
mod services;
use gpui_kit::{AnyElement, TestAppContext, VisualTestContext, point, size};

enum Page {
    Editor,
    Diff,
    Command,
    Text,
    Carousel,
    Grid,
    Dock,
    Chart(usize),
}
struct Demo {
    page: Page,
    editor: Entity<EditorState>,
    diff: Entity<DiffState>,
    command: Entity<CommandState>,
    text: Entity<TextViewState>,
    carousel: Entity<CarouselState>,
    grid: Entity<GridLayoutState>,
    dock: Entity<DockState>,
    last: SharedString,
    changes: usize,
    highlights: Vec<SharedString>,
}
impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content: AnyElement = match self.page {
            Page::Editor => Editor::new(&self.editor)
                .on_change(cx.listener(|s, text: &SharedString, _, _| {
                    s.changes += 1;
                    s.last = text.clone();
                }))
                .into_any_element(),
            Page::Diff => Diff::new(&self.diff)
                .soft_wrap(true)
                .header_visible(true)
                .header_suffix(|_, _, _| {
                    div()
                        .debug_selector(|| "diff-suffix".into())
                        .child("Review")
                })
                .change_background(true)
                .sticky_header(true)
                .into_any_element(),
            Page::Command => Command::new(&self.command)
                .header(|_, _, _| {
                    div()
                        .debug_selector(|| "command-header".into())
                        .child("Actions")
                })
                .footer(|_, _, _| {
                    div()
                        .debug_selector(|| "command-footer".into())
                        .child("Enter")
                })
                .empty(|_, _, _| {
                    div()
                        .debug_selector(|| "command-empty".into())
                        .child("No results")
                })
                .item(CommandItem::new("ignore", "Alpha").disabled(true))
                .separator()
                .group(
                    "Tools",
                    [
                        CommandItem::new("one", "One"),
                        CommandItem::new("second", "Two").keywords(["needle"]),
                    ],
                )
                .on_change(
                    cx.listener(|s, key: &SharedString, _, _| s.highlights.push(key.clone())),
                )
                .on_confirm(cx.listener(|s, key: &SharedString, _, _| {
                    s.last = key.clone();
                    s.changes += 1;
                }))
                .into_any_element(),
            Page::Text => TextView::new(&self.text)
                .selectable(true)
                .stream_fade(true)
                .into_any_element(),
            Page::Carousel => Carousel::new("carousel", &self.carousel)
                .children(["First", "Second", "Third"].map(|t| div().size_full().child(t)))
                .on_change(cx.listener(|s, ix: &usize, _, _| {
                    s.changes += 1;
                    s.last = ix.to_string().into();
                }))
                .into_any_element(),
            Page::Grid => GridLayout::new("cards", &self.grid)
                .item(
                    GridItem::new("item").child(
                        div()
                            .debug_selector(|| "pane-content".into())
                            .size_full()
                            .child("Item"),
                    ),
                )
                .on_change(cx.listener(|s, event: &GridLayoutEvent, _, _| {
                    if matches!(event, GridLayoutEvent::Change(_)) {
                        s.changes += 1;
                    }
                }))
                .into_any_element(),
            Page::Dock => Dock::new(&self.dock).into_any_element(),
            Page::Chart(i) => {
                let data = [("a", 11.), ("b", 40.), ("c", 26.), ("d", 10.)];
                let graph = match i {
                    0..=4 => Chart::new("values")
                        .variant(
                            [
                                ChartKind::Bar,
                                ChartKind::Line,
                                ChartKind::Area,
                                ChartKind::Pie,
                                ChartKind::Radar,
                            ][i],
                        )
                        .data(data),
                    5 => Chart::candlesticks(
                        "candles",
                        [
                            Candle::new("d1", 3., 6., 2., 4.),
                            Candle::new("d2", 4., 5., 1., 2.),
                        ],
                    ),
                    6 => Chart::sankey(
                        "sankey",
                        ["A", "B", "C"],
                        [SankeyLink::new(0, 1, 2.), SankeyLink::new(0, 2, 1.)],
                    ),
                    7 => {
                        Chart::scatter("points", [(1., 3.), (5., 2.), (f64::NAN, 0.)]).legend(true)
                    }
                    8 => Chart::radial_bars("rings", data, 50.).legend(true),
                    9 => Chart::scatter("empty-points", [(f64::NAN, 0.)]),
                    10 => Chart::radial_bars("empty-rings", data, 0.),
                    _ => Chart::new("empty").data([("a", f64::NAN)]),
                };
                graph.label("Test chart").into_any_element()
            }
        };
        div().size_full().child(content)
    }
}
fn setup(app: &mut TestAppContext, page: Page) -> (Entity<Demo>, &mut VisualTestContext) {
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut demo = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|cx| {
            let panes = ["outline", "notes"].map(|title| {
                cx.new(|cx| {
                    DockPane::new(title, title, cx, move |_, _| div().size_full().child(title))
                })
            });
            let dock = Dock::state("test", Dock::tabs(panes, cx), w, cx);
            Demo {
                page,
                dock,
                editor: cx.new(|cx| EditorState::new(w, cx).line_number(true)),
                diff: cx.new(|cx| {
                    DiffState::new(
                        DiffFile::parse(
                            "--- a/story.txt\n+++ b/story.txt\n@@ -1 +1 @@\n-old\n+new\n",
                        )
                        .unwrap(),
                        cx,
                    )
                }),
                command: cx.new(|cx| CommandState::new(w, cx)),
                text: cx.new(|cx| TextViewState::markdown("**Title**", cx)),
                carousel: cx.new(|_| CarouselState::new(3).with_looping(true)),
                grid: cx.new(|cx| {
                    GridLayoutState::new(cx)
                        .cols(4)
                        .draggable(true)
                        .resizable(true)
                        .default_areas([GridArea::new("item").col_span(1).row_span(1)])
                }),
                last: "".into(),
                changes: 0,
                highlights: Vec::new(),
            }
        });
        demo = Some(view.clone());
        kit::base::Root::new(view, w, cx)
    });
    cx.simulate_resize(size(px(620.), px(380.)));
    draw(cx);
    (demo.unwrap(), cx)
}
fn draw(cx: &mut VisualTestContext) {
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
}
#[test]
fn editor_reports_changes_once_after_repeated_renders() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Editor);
    for _ in 0..3 {
        draw(cx);
    }
    cx.update(|w, cx| {
        view.read(cx)
            .editor
            .clone()
            .update(cx, |s, cx| s.focus(w, cx))
    });
    // simulate_input dispatches one keystroke per character.
    let source = "let n = 7;";
    cx.simulate_input(source);
    cx.update(|w, cx| {
        let d = view.read(cx);
        assert_eq!(d.last.as_ref(), source);
        assert_eq!(d.changes, source.chars().count());
        let editor = d.editor.clone();
        editor.update(cx, |s, cx| s.replace_all("fn main() {}", w, cx));
    });
    cx.update(|_, cx| {
        let d = view.read(cx);
        assert_eq!(d.last.as_ref(), "fn main() {}");
        assert_eq!(d.changes, source.chars().count() + 1);
    });
}
#[test]
fn command_highlight_never_executes_and_confirm_fires_once() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Command);
    cx.update(|w, cx| {
        view.read(cx)
            .command
            .clone()
            .update(cx, |s, cx| s.focus(w, cx));
    });
    for _ in 0..3 {
        draw(cx);
    }
    cx.simulate_keystrokes("down");
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert_eq!(s.changes, 0);
        assert_eq!(s.highlights.last().unwrap().as_ref(), "second");
    });
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| {
        let s = view.read(cx);
        assert_eq!(s.changes, 1);
        assert_eq!(s.last.as_ref(), "second");
    });
}

#[test]
fn command_slots_render_and_empty_results_have_no_action() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Command);
    cx.update(|w, cx| {
        view.read(cx).command.clone().update(cx, |s, cx| {
            s.set_query("absent", w, cx);
            s.focus(w, cx);
        })
    });
    draw(cx);
    for slot in ["command-header", "command-footer", "command-empty"] {
        assert!(cx.debug_bounds(slot).is_some(), "{slot}");
    }
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).changes, 0));
}

#[test]
fn command_confirmation_preserves_group_key_after_filtering() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Command);
    cx.update(|w, cx| {
        view.read(cx).command.clone().update(cx, |s, cx| {
            s.set_query("needle", w, cx);
            s.focus(w, cx);
        })
    });
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).changes, 0));
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(view.read(cx).last.as_ref(), "second"));
}
#[test]
fn diff_switches_sides_and_returns_modified_selection() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Diff);
    assert!(cx.debug_bounds("diff-suffix").is_some());
    cx.update(|_, cx| {
        view.read(cx).diff.clone().update(cx, |s, cx| {
            s.set_mode(DiffMode::Split, cx);
            s.set_selected_lines(
                Some(DiffLineRange::new("story.txt", DiffSide::Modified, 1, 1)),
                cx,
            );
        })
    });
    draw(cx);
    cx.update(|_, cx| {
        let diff = view.read(cx).diff.read(cx);
        assert_eq!(diff.mode(), DiffMode::Split);
        assert_eq!(diff.selected_text(cx).trim(), "new");
    });
}
#[test]
fn carousel_moves_with_keyboard_and_wraps() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Carousel);
    cx.update(|w, cx| view.read(cx).carousel.focus_handle(cx).focus(w, cx));
    cx.simulate_keystrokes("left");
    cx.update(|_, cx| assert_eq!(view.read(cx).carousel.read(cx).selected_index(), Some(2)));
    cx.simulate_keystrokes("right");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).last.as_ref(), "0");
        assert_eq!(view.read(cx).changes, 2);
    });
}
#[test]
fn grid_selection_keeps_tile_geometry_and_paints_an_opaque_rounded_face() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Grid);
    let grid = cx.update(|_, cx| view.read(cx).grid.clone());
    for mode in [
        kit::component::ThemeMode::Light,
        kit::component::ThemeMode::Dark,
    ] {
        for scale in [1., 1.25, 1.5, 2.] {
            cx.simulate_scale_factor_change(scale);
            cx.update(|w, cx| {
                elegant_ui::apply(mode, w, cx);
                grid.update(cx, |state, cx| state.set_selected_item(None, cx));
            });
            draw(cx);
            let before = cx.debug_bounds("pane-content").unwrap();
            cx.simulate_click(before.center(), Default::default());
            draw(cx);
            assert_eq!(cx.debug_bounds("pane-content"), Some(before));
            cx.update(|w, cx| {
                let p = Palette::current(cx);
                let fill = p.raised.blend(p.accent.opacity(design::opacity::SELECTED));
                let quads = w.painted_quads();
                // GPUI paints the flat interior first. Only the edge strips
                // carry the original outline of the tile.
                let pane = quads
                    .iter()
                    .find(|q| {
                        q.background.as_solid() == Some(fill)
                            && q.corner_radii.top_left.as_f32() > 0.
                    })
                    .expect("selected tile must have its own rounded fill");
                let corners = pane.corner_radii;
                for r in [
                    corners.top_left,
                    corners.top_right,
                    corners.bottom_left,
                    corners.bottom_right,
                ] {
                    assert!((r.as_f32() - f32::from(design::radius::group()) * scale).abs() <= 0.5);
                }
            });
        }
    }
}

#[test]
fn grid_emits_layout_changes_and_honors_bounds() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Grid);
    cx.simulate_click(point(px(40.), px(20.)), Default::default());
    cx.simulate_keystrokes("right shift-right");
    draw(cx);
    cx.update(|_, cx| {
        let d = view.read(cx);
        let area = d.grid.read(cx).area("item").unwrap();
        assert_eq!((area.col, area.col_span), (1, 2));
        assert_eq!(d.changes, 2);
    });
}
#[test]
fn dock_keeps_real_panels_and_supports_layout_changes() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Dock);
    cx.update(|w, cx| {
        let dock = view.read(cx).dock.clone();
        let first = dock.read(cx).dump(cx);
        let ids = dock
            .read(cx)
            .layout(DockPlacement::Center)
            .unwrap()
            .panels()
            .collect::<Vec<_>>();
        assert_eq!(ids.len(), 2);
        dock.update(cx, |d, cx| d.select_panel(ids[1], w, cx));
        assert_ne!(dock.read(cx).dump(cx).center, first.center);
    });
    draw(cx);
}
#[test]
fn rich_text_and_all_chart_families_render_in_both_themes() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Text);
    cx.update(|_, cx| {
        view.read(cx)
            .text
            .clone()
            .update(cx, |s, cx| s.set_text("### Example\n\n*italic*", cx))
    });
    draw(cx);
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        cx.update(|w, cx| elegant_ui::apply(mode, w, cx));
        for i in 0..12 {
            cx.update(|_, cx| {
                view.update(cx, |d, cx| {
                    d.page = Page::Chart(i);
                    cx.notify();
                })
            });
            draw(cx);
            cx.simulate_mouse_move(point(px(220.), px(110.)), None, Default::default());
        }
    }
}

#[test]
fn editor_search_and_undo_share_the_retained_document() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Editor);
    let editor = cx.update(|w, cx| {
        let state = view.read(cx).editor.clone();
        state.update(cx, |s, cx| {
            s.set_value("item-12 and item-34", w, cx);
            s.focus(w, cx);
        });
        state
    });
    draw(cx);
    cx.dispatch_action(kit::component::input::SelectAll);
    cx.simulate_input("x");
    cx.update(|_, cx| assert_eq!(editor.read(cx).value().as_ref(), "x"));
    cx.dispatch_action(kit::component::input::Undo);
    cx.update(|_, cx| {
        editor.update(cx, |s, cx| {
            assert_eq!(s.value().as_ref(), "item-12 and item-34");
            s.set_search_regex(true, cx);
            s.set_search_query(r"item-[0-9]+", false, cx);
            assert!(s.search_session().is_regex());
            let first = s.next_search_match(cx).unwrap();
            let second = s.next_search_match(cx).unwrap();
            assert_ne!(first, second);
            assert_eq!(s.next_search_match(cx), Some(first));
            s.close_search(cx);
        })
    });
}
