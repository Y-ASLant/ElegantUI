//! Visual contracts shared by application views and Gallery.
use elegant_ui::prelude::*;

#[test]
fn supporting_text_is_readable_on_composited_control_faces() {
    for dark in [false, true] {
        let window = theme::token("window-bg", dark);
        let card = window.blend(theme::token("layer", dark));
        let field = card.blend(theme::token("control", dark));
        let hover = card.blend(theme::token("control-hover", dark));
        for surface in [window, card, field, hover] {
            for key in ["ink", "ink-2", "ink-3", "danger", "success", "warning"] {
                let ratio = theme::contrast_ratio(theme::token(key, dark), surface);
                assert!(ratio >= 4.5, "{key} on {surface:?}, dark={dark}: {ratio}");
            }
        }
    }
}

#[test]
fn text_growth_keeps_explicit_sizes_and_enlarges_named_controls() {
    use design::{control_height, glyph, space};
    let normal = control_height(ControlSize::Medium);
    let glyph = glyph::button(normal);
    theme::set_font_size(16.);
    let large = control_height(ControlSize::Medium);
    assert!(large > normal);
    assert!(glyph::button(large) > glyph);
    assert!(space::scaled(space::CONTROL) > space::CONTROL);
    assert_eq!(control_height(ControlSize::Size(px(32.))), px(32.));
    theme::set_font_size(12.);
    assert_eq!(control_height(ControlSize::Medium), normal);
    theme::set_font_size(theme::base_font_size());
}

#[cfg(feature = "ui-tests")]
mod windows {
    use super::*;
    use kit::{Focusable, TestAppContext, size};

    #[test]
    fn metric_table_uses_a_second_header_line_only_when_a_summary_exists() {
        struct Table {
            summary: bool,
            scroll: kit::UniformListScrollHandle,
        }
        impl Render for Table {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let columns = vec![
                    Column::new("name", "名称", px(140.)),
                    Column::new("count", "数量", px(72.)).summary(if self.summary {
                        "6"
                    } else {
                        ""
                    }),
                ];
                let rows = ["甲", "乙", "丙"].map(|s| Row::new(s, s).cell(CellValue::new("2", 2.)));
                let table = MetricTable::new("metrics", columns, Vec::from(rows), &self.scroll);
                div().w(px(300.)).h(table.height_for_rows(3)).child(table)
            }
        }
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(|_, _| Table {
            summary: false,
            scroll: Default::default(),
        });
        for (summary, height) in [(false, 30.), (true, 52.), (false, 30.)] {
            cx.update(|w, cx| {
                view.update(cx, |v, cx| {
                    v.summary = summary;
                    cx.notify()
                });
                w.draw(cx).clear(cx);
            });
            let left = cx.debug_bounds("metric-header-0").unwrap();
            let right = cx.debug_bounds("metric-header-1").unwrap();
            assert_eq!(left.size.height, px(height));
            assert_eq!(left.bottom(), right.bottom());
            let last = cx.debug_bounds("metric-row-2").unwrap();
            assert_eq!(last.bottom() - left.bottom(), px(91.));
        }
    }

    #[test]
    fn pressing_a_selected_row_preserves_its_accent_and_geometry() {
        struct SelectedRow;
        impl Render for SelectedRow {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                elegant_ui::widgets::row_highlight(
                    div().id("selection").w(px(180.)).h(px(32.)),
                    Palette::current(cx),
                    true,
                    None,
                )
                .child("Selected")
                .on_click(|_, _, _| {})
            }
        }
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (_, cx) = app.add_window_view(|_, _| SelectedRow);
        let verify = |cx: &mut kit::VisualTestContext, opacity| {
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                let expected = Palette::current(cx).accent.opacity(opacity);
                let fill = w
                    .painted_quads()
                    .into_iter()
                    .find(|q| q.background.as_solid() == Some(expected))
                    .unwrap_or_else(|| panic!("missing selected fill {expected:?}"));
                let expected_height = 31. * w.scale_factor();
                assert!((fill.bounds.size.height.as_f32() - expected_height).abs() <= 0.5);
            });
        };
        for mode in [
            kit::component::ThemeMode::Light,
            kit::component::ThemeMode::Dark,
        ] {
            cx.update(|w, cx| elegant_ui::apply(mode, w, cx));
            cx.simulate_mouse_move(kit::point(px(220.), px(20.)), None, Default::default());
            verify(cx, design::opacity::SELECTED);
            let pos = kit::point(px(55.), px(12.));
            cx.simulate_mouse_move(pos, None, Default::default());
            verify(cx, design::opacity::SELECTED_HOVER);
            cx.simulate_mouse_down(pos, kit::MouseButton::Left, Default::default());
            verify(cx, design::opacity::SELECTED_PRESS);
            cx.simulate_mouse_up(pos, kit::MouseButton::Left, Default::default());
        }
    }

    #[test]
    fn row_highlights_leave_one_logical_pixel_without_shortening_the_hit_target() {
        struct Rows(usize);
        impl Render for Rows {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let p = Palette::current(cx);
                div().flex().flex_col().children((0usize..3).map(|i| {
                    elegant_ui::widgets::row_highlight(
                        div().id(("record", i)).w(px(240.)).h(px(24.)),
                        p,
                        self.0 == i,
                        None,
                    )
                    .debug_selector(move || format!("record-{i}"))
                    .child(format!("Row {i}"))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.0 = i;
                        cx.notify();
                    }))
                }))
            }
        }
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(|_, _| Rows(0));
        for mode in [
            kit::component::ThemeMode::Light,
            kit::component::ThemeMode::Dark,
        ] {
            for scale in [1., 1.25, 1.5, 2.] {
                cx.simulate_scale_factor_change(scale);
                cx.update(|w, cx| {
                    elegant_ui::apply(mode, w, cx);
                    w.draw(cx).clear(cx);
                    w.simulate_mouse_move(kit::point(px(30.), px(36.)), cx);
                    w.draw(cx).clear(cx);
                });
                let a = cx.debug_bounds("record-0").unwrap();
                let b = cx.debug_bounds("record-1").unwrap();
                assert_eq!(a.bottom(), b.top());
                assert_eq!(a.size.height, px(24.));
                cx.update(|w, _| {
                    let mut fills = w
                        .painted_quads()
                        .into_iter()
                        .filter(|q| {
                            (q.bounds.size.width.as_f32() - 240. * scale).abs() < 1.
                                && q.bounds.size.height.as_f32() < 24. * scale
                        })
                        .map(|q| q.bounds)
                        .collect::<Vec<_>>();
                    fills.sort_by(|a, b| a.top().as_f32().total_cmp(&b.top().as_f32()));
                    // A rounded face can emit several quads at the same bounds.
                    fills.dedup();
                    assert_eq!(fills.len(), 2, "{mode:?} {scale}: {fills:?}");
                    let gap = fills[1].top().as_f32() - fills[0].bottom().as_f32();
                    assert!(
                        (gap - scale).abs() <= 0.51 && gap >= 1.,
                        "{mode:?} {scale}: {gap}"
                    );
                });
            }
        }
        cx.simulate_click(kit::point(px(30.), px(47.5)), Default::default());
        cx.update(|_, cx| assert_eq!(view.read(cx).0, 1));
    }

    struct RowView;
    impl Render for RowView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .items_start()
                .child(Button::new("commit").label("保存"))
                .child(
                    Select::new("theme")
                        .items(["自动", "深色"])
                        .selected("自动"),
                )
                .child(
                    div()
                        .flex()
                        .debug_selector(|| "segments-frame".into())
                        .child(
                            Segments::new("period")
                                .items([Segment::new("d", "日"), Segment::new("w", "周")]),
                        ),
                )
        }
    }

    #[test]
    fn controls_share_a_row_across_font_spacing_and_border_changes() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (_, cx) = app.add_window_view(|_, _| RowView);
        cx.simulate_resize(size(px(720.), px(120.)));
        for (font, spacing, border, line_height) in
            [(13., 100, 1, 140), (16., 150, 3, 180), (12., 75, 0, 120)]
        {
            cx.update(|w, cx| {
                theme::set_font_size(font);
                let mut style = ThemeStyle::default();
                style.tokens.spacing = spacing;
                style.tokens.border = border;
                style.tokens.line_height = line_height;
                style.apply(kit::component::ThemeMode::Light, w, cx);
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            });
            let expected = design::control_height(ControlSize::Medium);
            let selected = cx.debug_bounds("segment-d").unwrap();
            let next = cx.debug_bounds("segment-w").unwrap();
            let gap = design::space::scaled(design::space::HAIRLINE);
            assert_eq!(next.left() - selected.right(), gap);
            assert_eq!(cx.debug_bounds("segment-selection"), Some(selected));
            for id in ["button-commit", "select-trigger", "segments-frame"] {
                let actual = cx.debug_bounds(id).unwrap();
                assert_eq!(
                    actual.size.height, expected,
                    "{id}: {font}, {spacing}, {border}"
                );
            }
        }
        cx.update(|w, cx| {
            theme::set_font_size(theme::base_font_size());
            ThemeStyle::default().apply(kit::component::ThemeMode::Light, w, cx);
        });
    }

    struct Composed {
        query: Entity<InputState>,
        record: Entity<DataGridState>,
        actions: usize,
    }

    impl Render for Composed {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(design::space::scaled(design::space::SECTION))
                .child(
                    Toolbar::new("files")
                        .child(Button::new("add").label("添加"))
                        .child(
                            Button::new("locked")
                                .label("禁用")
                                .disabled(true)
                                .on_click(cx.listener(|s, _, _, _| s.actions += 1)),
                        ),
                )
                .child(
                    Form::vertical("form")
                        .field(
                            "名称",
                            div()
                                .debug_selector(|| "readonly-field".into())
                                .w_full()
                                .child(TextField::new(&self.query).readonly(true)),
                        )
                        .field(
                            "空列表",
                            Select::new("blank")
                                .placeholder("无可用项")
                                .on_open_change(cx.listener(|s, _, _, _| s.actions += 1)),
                        )
                        .on_submit("保存", |_, _| {}),
                )
                .child(
                    div()
                        .h(px(130.))
                        .child(DataGrid::new(&self.record).numeric_columns([1])),
                )
        }
    }

    #[test]
    fn toolbar_form_and_grid_preserve_their_default_geometry_and_input_policy() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(|w, cx| Composed {
            query: cx.new(|cx| InputState::new(w, cx).default_value("immutable")),
            record: cx.new(|cx| DataGridState::new(["项目", "数量"], [["001", "18"]], w, cx)),
            actions: 0,
        });
        for (width, font, density) in [
            (640., 13., Density::Standard),
            (400., 16., Density::Compact),
            (520., 12., Density::Comfortable),
        ] {
            cx.simulate_resize(size(px(width), px(540.)));
            cx.update(|w, cx| {
                theme::set_font_size(font);
                let mut profile = ThemeStyle::default();
                profile.density = density;
                profile.apply(kit::component::ThemeMode::Light, w, cx);
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            });
            let a = cx.debug_bounds("button-add").unwrap();
            let b = cx.debug_bounds("button-locked").unwrap();
            assert_eq!(a.size.height, design::control_height(ControlSize::Small));
            assert_eq!(a.top(), b.top());
            assert!(b.left() > a.right());
            let name = cx.debug_bounds("readonly-field").unwrap();
            let select = cx.debug_bounds("select-trigger").unwrap();
            let save = cx.debug_bounds("button-submit").unwrap();
            let medium = design::control_height(ControlSize::Medium);
            for bounds in [name, select, save] {
                assert_eq!(bounds.size.height, medium, "{bounds:?}");
                assert!(bounds.left() >= px(0.) && bounds.right() <= px(width));
            }
            assert_eq!(name.left(), select.left());
            assert!(name.bottom() <= select.top() && select.bottom() <= save.top());
            let heading = cx.debug_bounds("edit-header-1").unwrap();
            assert_eq!(
                heading.right(),
                cx.debug_bounds("edit-value-0-1").unwrap().right()
            );
            assert!(save.bottom() < heading.top());
            for point in [b.center(), select.center(), name.center()] {
                cx.simulate_click(point, Default::default());
            }
            cx.simulate_input("!");
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                let state = view.read(cx);
                assert_eq!(state.actions, 0);
                assert_eq!(state.query.read(cx).value().as_ref(), "immutable");
            });
            assert!(cx.debug_bounds("choice-body").is_none());
        }
        cx.update(|w, cx| {
            theme::set_font_size(theme::base_font_size());
            ThemeStyle::default().apply(kit::component::ThemeMode::Light, w, cx);
        });
    }

    struct SheetView(Entity<DataGridState>);
    impl Render for SheetView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DataGrid::new(&self.0).numeric_columns([1])
        }
    }

    #[test]
    fn grid_aligns_headers_and_values_without_reformatting_or_moving_selection() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(|w, cx| {
            SheetView(cx.new(|cx| {
                DataGridState::new(["ID", "数量"], [["001", "7"], ["01", "12,345"]], w, cx)
            }))
        });
        cx.simulate_resize(size(px(373.), px(200.)));
        for (spacing, font_size) in [(100, 13.), (150, 16.), (75, 12.)] {
            cx.update(|w, cx| {
                theme::set_font_size(font_size);
                let mut style = ThemeStyle::default();
                style.tokens.spacing = spacing;
                style.apply(kit::component::ThemeMode::Light, w, cx);
                view.read(cx).0.read(cx).focus_handle(cx).focus(w, cx);
                w.draw(cx).clear(cx);
            });
            let mut bounds = |key| cx.debug_bounds(key).unwrap();
            let first = bounds("edit-value-0-1");
            let second = bounds("edit-value-1-1");
            assert!(first.left() > second.left());
            assert_eq!(first.right(), second.right());
            assert_eq!(first.right(), bounds("edit-header-1").right());
            assert_eq!(
                bounds("edit-header-0").left(),
                bounds("edit-value-0-0").left()
            );
            cx.simulate_keystrokes("home shift-right");
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                assert_eq!(view.read(cx).0.read(cx).selection_tsv(), "001\t7");
            });
            assert_eq!(first, cx.debug_bounds("edit-value-0-1").unwrap());
        }
        cx.update(|w, cx| {
            theme::set_font_size(theme::base_font_size());
            ThemeStyle::default().apply(kit::component::ThemeMode::Light, w, cx);
        });
    }

    #[test]
    fn custom_danger_fill_keeps_its_label_legible_in_both_modes() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (_, cx) = app.add_window_view(|w, cx| {
            SheetView(cx.new(|cx| DataGridState::new(["Title"], [["Item"]], w, cx)))
        });
        cx.update(|w, cx| {
            let mut style = ThemeStyle::default();
            style.light.danger = Some(ThemeColor::rgb(255, 222, 220));
            style.dark.danger = Some(ThemeColor::rgb(110, 0, 15));
            for mode in [
                kit::component::ThemeMode::Light,
                kit::component::ThemeMode::Dark,
            ] {
                style.apply(mode, w, cx);
                let p = Palette::current(cx);
                assert!(theme::contrast_ratio(p.on_danger, p.danger) >= 4.5);
            }
            ThemeStyle::default().apply(kit::component::ThemeMode::Light, w, cx);
        });
    }
}
