//! Compile and exercise the public, minimal application import surface.
use elegant_ui::prelude::basic::*;

struct Settings {
    on: bool,
    format: SharedString,
    disabled: bool,
    volume: Entity<kit::component::slider::SliderState>,
    last: kit::component::slider::SliderValue,
}

impl Settings {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            on: false,
            format: "png".into(),
            disabled: false,
            volume: cx.new(|_| kit::component::slider::SliderState::new()),
            last: 0.0.into(),
        }
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(
                Switch::new("enabled")
                    .disabled(self.disabled)
                    .bind(self, cx, |v| &mut v.on),
            )
            .child(Checkbox::new("check").bind(self, cx, |v| &mut v.on))
            .child(Radio::new("radio").bind(self, cx, |v| &mut v.on))
            .child(
                Select::new("format")
                    .items(["png", "svg"])
                    .bind(self, cx, |v| &mut v.format),
            )
            .child(elegant_ui::component::Slider::new(&self.volume).write_to(cx, |v| &mut v.last))
    }
}

#[test]
fn simple_app_and_explicit_host_both_type_check() {
    let _run = || {
        ElegantApp::new()
            .title("Preferences")
            .size(480., 320.)
            .locale("zh-CN")
            .theme(ThemeMode::Dark)
            .follow_system()
            .material(Material::Solid)
            .run(Settings::new)
    };
    let _open = |cx: &mut App| {
        ElegantApp::new()
            .theme(ThemeMode::Light)
            .open(cx, Settings::new)
    };
}

#[cfg(feature = "ui-tests")]
#[test]
fn field_bindings_update_once_and_respect_disabled_switches() {
    use kit::{TestAppContext, point};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (view, cx) = app.add_window_view(Settings::new);
    let draw = |cx: &mut kit::VisualTestContext| {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
    };
    for (disabled, expected) in [(false, true), (true, true), (false, false)] {
        cx.update(|_, cx| {
            view.update(cx, |s, cx| {
                s.disabled = disabled;
                cx.notify();
            })
        });
        for _ in 0..3 {
            draw(cx);
        }
        cx.simulate_click(point(px(12.), px(14.)), Default::default());
        draw(cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).on, expected));
    }
    cx.update(|_, cx| {
        let state = view.read(cx).volume.clone();
        state.update(cx, |_, cx| {
            cx.emit(kit::component::slider::SliderEvent::Change(42.0.into()))
        });
    });
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).last, 42.0.into()));
}

#[test]
fn validation_order_stale_errors_and_duplicate_submits_are_explicit() {
    use elegant_ui::flow::{FieldError, FormModel};
    let mut form = FormModel::new(String::from("initial"));
    assert!(form.edit("name", String::clear));
    let issue = form
        .submit(|_| {
            vec![
                FieldError::new("name", "Required"),
                FieldError::new("format", "Choose"),
            ]
        })
        .unwrap_err();
    assert_eq!(issue.field, "name");
    assert!(form.value().is_empty());
    form.edit("name", |s| s.push_str("report"));
    assert_eq!(form.error("name"), None);
    assert_eq!(form.error("format"), Some("Choose"));
    assert_eq!(form.submit(|_| vec![]).unwrap().unwrap(), "report");
    assert!(
        form.submit(|_| panic!("second validation"))
            .unwrap()
            .is_none()
    );
    assert!(form.reset().is_none());
    assert!(!form.edit("name", String::clear));
    form.finish(Ok(()));
    form.edit("name", String::clear);
    assert_eq!(form.reset().unwrap(), "report");
    form.submit(|_| vec![]).unwrap();
    form.finish(Err(FieldError::new("name", "Conflict")));
    assert_eq!(form.error("name"), Some("Conflict"));
    assert_eq!(form.value(), "report");
}

#[test]
fn asynchronous_results_cannot_cross_views_or_overwrite_a_retry() {
    use elegant_ui::flow::{LoadState, Resource};
    let mut list = Resource::<usize>::default();
    let old = list.begin();
    let current = list.begin();
    assert!(old.is_cancelled());
    assert!(!list.resolve(old, Ok(Some(1))));
    assert!(list.resolve(current, Err("unavailable".into())));
    assert!(matches!(list.state(), LoadState::Failed(_)));
    let retry = list.begin();
    assert!(list.resolve(retry, Ok(None)));
    assert_eq!(list.state(), &LoadState::Empty);
    let latest = list.begin();
    let mut other = Resource::<usize>::default();
    let wrong = other.begin();
    assert!(!list.resolve(wrong, Ok(Some(3))));
    assert!(list.resolve(latest, Ok(Some(2))));
    assert_eq!(list.state(), &LoadState::Ready(2));
    let pending = list.begin();
    list.cancel();
    assert!(pending.is_cancelled());
    let closing = list.begin();
    drop(list);
    assert!(closing.is_cancelled());
}

#[test]
fn responsive_layout_accepts_mixed_components() {
    use elegant_ui::layout::{column, row, spacer, stack};
    let _ = column()
        .child(
            row()
                .child(Label::new("文件"))
                .child(spacer())
                .child(Button::new("save").label("保存")),
        )
        .child(stack().child(div()).child(div().absolute().inset_0()));
}

#[cfg(feature = "ui-tests")]
#[test]
fn local_palette_preview_never_publishes_an_app_theme() {
    use elegant_ui::theme::{Density, ThemeColor};
    let mut app = kit::TestAppContext::single();
    app.update(elegant_ui::init);
    let mut other = app.clone();
    let (_, neighbor) = other.add_window_view(Settings::new);
    let original = neighbor.update(|_, cx| Palette::current(cx).accent);
    let (_, cx) = app.add_window_view(Settings::new);
    cx.update(|_, cx| {
        let base = Palette::current(cx);
        let profile = ThemeStyle::current();
        let new = ThemeColor::rgb(149, 47, 53);
        let scoped = profile
            .with_accent(new, new)
            .with_density(Density::Compact)
            .with_radius(80);
        let preview = scoped.preview_palette(cx);
        assert_eq!(preview.accent, new.color());
        assert_eq!(scoped.radius, 14);
        assert_eq!(ThemeStyle::current(), profile);
        assert_eq!(Palette::current(cx).accent, base.accent);
        let mut contrast = scoped;
        contrast.high_contrast = true;
        let colors = contrast.preview_palette(cx);
        assert_eq!(colors.layer.a, 1.0);
        assert!(elegant_ui::theme::contrast_ratio(colors.muted, colors.background) >= 7.0);
        assert_eq!(ThemeStyle::current(), profile);
    });
    neighbor.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        assert_eq!(Palette::current(cx).accent, original);
    });
}

#[cfg(feature = "ui-tests")]
#[test]
fn an_embedded_app_can_reopen_with_a_fixed_or_system_theme() {
    use kit::{TaskExt, TestAppContext, VisualTestContext};
    let app = TestAppContext::single();
    for mode in [Some(ThemeMode::Dark), Some(ThemeMode::Light), None] {
        app.update(|cx| {
            let host = ElegantApp::new().size(480., 320.).theme(ThemeMode::Dark);
            let host = match mode {
                Some(mode) => host.theme(mode),
                None => host.follow_system(),
            };
            host.open(cx, Settings::new).detach_and_log_err(cx);
        });
        app.run_until_parked();
        assert_eq!(app.windows().len(), 1);
        let mut view = VisualTestContext::from_window(app.windows()[0], &app);
        view.update(|w, cx| {
            let expected = mode.unwrap_or_else(|| w.appearance().into());
            assert_eq!(Palette::current(cx).dark, expected == ThemeMode::Dark);
            assert_eq!(w.viewport_size(), kit::size(px(480.), px(320.)));
            w.remove_window();
        });
        app.run_until_parked();
        assert!(app.windows().is_empty());
    }
}

#[cfg(feature = "ui-tests")]
#[test]
fn a_narrow_row_mirrors_without_squeezing_the_action() {
    use elegant_ui::layout::{row_for, spacer};
    use kit::{Styled, TestAppContext, size};
    struct Row;
    impl Render for Row {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            row_for(cx)
                .w_full()
                .child(
                    div()
                        .debug_selector(|| "label".into())
                        .min_w_0()
                        .truncate()
                        .child("Document settings for this particular workspace"),
                )
                .child(spacer())
                .child(
                    div()
                        .debug_selector(|| "action".into())
                        .flex_shrink_0()
                        .w(px(80.))
                        .child(Button::new("save").label("Save")),
                )
        }
    }
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (_, cx) = app.add_window_view(|_, _| Row);
    for (locale, rtl) in [("en-US", false), ("ar-EG", true), ("zh-CN", false)] {
        for width in [248., 640.] {
            cx.simulate_resize(size(px(width), px(200.)));
            cx.update(|w, cx| {
                elegant_ui::set_locale(locale, cx);
                w.refresh();
                w.draw(cx).clear(cx);
            });
            let text = cx.debug_bounds("label").unwrap();
            let action = cx.debug_bounds("action").unwrap();
            assert_eq!(action.size.width, px(80.));
            assert!(action.left() >= px(0.) && action.right() <= px(width));
            assert!(text.left() >= px(0.) && text.right() <= px(width));
            assert!(if rtl {
                action.right() < text.left()
            } else {
                text.right() < action.left()
            });
            assert!((action.center().y - text.center().y).abs() <= px(1.));
        }
    }
}
