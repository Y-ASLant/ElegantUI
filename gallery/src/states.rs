//! Capture a matrix separately from the fixed-size snapshot baselines.
#[path = "state_checks.rs"]
mod state_checks;
use super::super::{inspector, open};
use super::*;
use elegant_ui::theme::ThemeStyle;
use gpui_kit::{
    IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, base::LayoutDirection,
};

const W: u32 = 680;
const H: u32 = 368;
const PROFILES: [&str; 6] = ["light", "dark", "hc-light", "hc-dark", "zoom", "rtl"];

fn plan() -> String {
    let mut rows = vec![format!("profiles {}", PROFILES.join(" "))];
    for entry in ENTRIES {
        let cases = inspector::states::cases(entry);
        if !cases.is_empty() {
            assert_eq!(cases.first(), Some(&"control"), "{}", entry.id);
            assert_eq!(
                cases.iter().collect::<std::collections::HashSet<_>>().len(),
                cases.len(),
                "duplicate state for {}",
                entry.id
            );
            rows.push(format!("{} {}", entry.id, cases.join(" ")));
        }
    }
    rows.join("\n") + "\n"
}

fn verify_plan() -> Result<()> {
    let dir = repository().join("target/visual");
    std::fs::create_dir_all(&dir)?;
    let actual = plan();
    ensure!(
        ENTRIES
            .iter()
            .map(|entry| entry.id)
            .eq(include_str!("../../tests/visual/entries.txt").lines()),
        "Gallery entries differ from tests/visual/entries.txt"
    );
    std::fs::write(dir.join("control-states.txt"), &actual)?;
    ensure!(
        actual == include_str!("../../tests/visual/control-states.txt").replace("\r\n", "\n"),
        "state coverage changed. Compare target/visual/control-states.txt with tests/visual/control-states.txt"
    );
    Ok(())
}

pub(super) fn scene(
    ui: &View,
    entry: &'static Entry,
    w: &mut Window,
    cx: &mut Context<View>,
) -> Stateful<Div> {
    let p = ui.palette();
    let example = match ui.model().inspector.as_deref() {
        Some(lab) => w.with_id(entry.id, |w| inspector::states::preview(lab, ui, w, cx)),
        None => preview(ui, entry, w, cx).into_any_element(),
    };
    let center = cx.try_global::<Mode>() == Some(&Mode::Expanded);
    let root = div().id("state-matrix").size_full().bg(p.background);
    let root = if center {
        root.flex().items_center().justify_center()
    } else {
        root
    };
    root.child(
        div()
            .w(px(W as f32).min(w.viewport_size().width))
            .h(px(H as f32))
            .flex()
            .flex_col()
            .justify_center()
            .px_4()
            .child(
                surface(p).child(
                    div()
                        .debug_selector(|| "state-content".into())
                        .child(example),
                ),
            ),
    )
}

fn apply_profile(case: &str, w: &mut Window, cx: &mut App) {
    let mut style = ThemeStyle::default();
    style.tokens.material = elegant_ui::theme::Material::Solid;
    style.high_contrast = case.starts_with("hc-");
    let mode = if case.ends_with("dark") {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    if case == "compact" {
        style.density = elegant_ui::theme::Density::Compact;
    }
    let rtl = case == "rtl" || case == "hc-rtl-dark";
    let locale = if rtl { "ar" } else { "zh-CN" };
    elegant_ui::set_locale(locale, cx);
    elegant_ui::theme::set_font_size(if case == "zoom" { 16. } else { 13. });
    style.apply(mode, w, cx);
    debug_assert_eq!(LayoutDirection::global(cx).is_rtl(), rtl);
}

fn mount(
    ui: &mut View,
    entry: &'static Entry,
    case: &'static str,
    w: &mut Window,
    cx: &mut Context<View>,
) {
    open(ui, entry, w, cx);
    if !PROFILES.contains(&case) {
        inspector::toggle(ui, entry, w, cx);
        if entry.id == "tour" {
            ui.model_mut().examples.suite.step = Some(0);
        }
        if entry.module == "families" {
            ui.model_mut().families.apply(entry.id, case, w, cx);
        }
        let lab = ui.model_mut().inspector.as_mut().expect("inspector");
        inspector::states::apply(lab, case, w, cx);
    }
}

pub(super) async fn run(view: Entity<View>, cx: &mut gpui_kit::AsyncWindowContext) -> Result<()> {
    verify_plan()?;
    let dir = repository().join("target/visual/states");
    std::fs::create_dir_all(&dir)?;
    let mut observed = vec![Vec::new(); ENTRIES.len()];
    let mut count = 0;
    let mut failures = Vec::new();
    // A theme is process-wide. Change it once per pass, outside the
    // component loop, so deferred window work sees a consistent palette.
    for case in PROFILES.into_iter().chain(["builders"]) {
        cx.update(|w, cx| apply_profile(case, w, cx))?;
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
        let use_builder = case == "builders";
        for (index, entry) in ENTRIES.iter().enumerate() {
            let cases = if use_builder {
                inspector::states::cases(entry)
            } else {
                vec![case]
            };
            let mut control = None;
            let mut checked = None;
            for case in cases {
                cx.update(|w, cx| -> Result<()> {
                    w.simulate_mouse_move(point(px(800.), px(420.)), cx);
                    view.update(cx, |ui, cx| mount(ui, entry, case, w, cx));
                    ensure!(cx.reduce_motion(), "unexpected animation in snapshot mode");
                    draw_at_scale(w, cx, 1.)?;
                    if matches!(case, "hover" | "pressed")
                        && let Some(dx) = inspector::states::pointer_target(entry.id)
                    {
                        let position = point(px(W as f32 / 2. + dx), px(H as f32 / 2.));
                        w.simulate_mouse_move(position, cx);
                        draw_at_scale(w, cx, 1.)?;
                        if case == "pressed" {
                            w.dispatch_event(
                                PlatformInput::MouseDown(MouseDownEvent {
                                    position,
                                    button: MouseButton::Left,
                                    click_count: 1,
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    }
                    if case == "focus" && matches!(entry.id, "editor" | "textarea") {
                        w.dispatch_keystroke(
                            gpui_kit::Keystroke::parse_with_os("tab", cx.platform_info().os)
                                .unwrap(),
                            cx,
                        );
                    }
                    Ok(())
                })??;
                let image = cx.update(|w, cx| -> Result<_> {
                    draw_at_scale(w, cx, 1.)?;
                    let frame = w.render_to_image()?;
                    if case == "pressed" && inspector::states::pointer_target(entry.id).is_some() {
                        // Release off the control; do not commit a choice during capture.
                        let position = point(px(5.), px(5.));
                        w.simulate_mouse_move(position, cx);
                        w.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent {
                                position,
                                button: MouseButton::Left,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                    }
                    ensure!(
                        frame.width() >= W && frame.height() >= H,
                        "window too small"
                    );
                    Ok(image::imageops::crop_imm(&frame, 0, 0, W, H).to_image())
                })??;
                let file = format!("{}-{case}.png", entry.id);
                if let Err(reason) = state_checks::check(entry.id, case, &image) {
                    failures.push(format!("{file}: {reason}"));
                }
                if image.pixels().all(|pixel| pixel == image.get_pixel(0, 0)) {
                    failures.push(format!("{file}: blank"));
                }
                if case == "control" {
                    control = Some(image.clone());
                } else if case == "checked" {
                    checked = Some(image.clone());
                } else if case == "unchecked" && checked.as_ref() == Some(&image) {
                    failures.push(format!("{file}: identical to checked"));
                } else if use_builder && control.as_ref() == Some(&image) {
                    failures.push(format!("{file}: identical to control"));
                }
                image.save(dir.join(&file))?;
                observed[index].push(case);
                count += 1;
            }
        }
        println!("STATES {case} complete");
    }
    let mut rows = Vec::new();
    for (entry, captured) in ENTRIES.iter().zip(observed) {
        ensure!(
            captured
                .iter()
                .copied()
                .eq(PROFILES.into_iter().chain(inspector::states::cases(entry))),
            "incomplete capture for {}",
            entry.id
        );
        rows.push(serde_json::json!({"id":entry.id,"api":entry.api,"title":entry.title,"category":entry.category.label(),"cases":captured}));
    }
    cx.update(|w, cx| {
        view.update(cx, |ui, cx| {
            ui.model_mut().inspector = None;
            ui.model_mut().detail = None;
            cx.notify();
        });
        w.draw(cx).clear(cx);
    })?;
    cx.background_executor()
        .timer(Duration::from_millis(30))
        .await;
    let data = serde_json::json!({"rows":rows,"failures":failures,"count":count});
    std::fs::write(dir.join("matrix.json"), serde_json::to_vec_pretty(&data)?)?;
    println!(
        "STATES {count} renders, {} examples, {} flags",
        ENTRIES.len(),
        failures.len()
    );
    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

// CI also runs on machines without a desktop. Mount the same fixtures in GPUI
// and fail if a state is missing, collapsed or never reaches the layout pass.
#[test]
fn state_matrix_mounts_all_registered_cases() {
    let _locale = super::super::locale::test_locale_guard();
    use gpui_kit::{AppContext, TestAppContext, base, size};
    verify_plan().unwrap();
    let mut app = TestAppContext::single();
    app.update(|cx| {
        elegant_ui::init(cx);
        elegant_ui::set_reduce_motion(true, cx);
        cx.set_global(Mode::States);
    });
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let root = cx.new(|cx| super::super::gallery(w, cx));
        view = Some(root.clone());
        base::Root::new(root, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(size(px(800.), px(440.)));
    let mut count = 0;
    for profile in PROFILES.into_iter().chain(["builders"]) {
        cx.update(|w, cx| apply_profile(profile, w, cx));
        for entry in ENTRIES {
            let cases = if profile == "builders" {
                inspector::states::cases(entry)
            } else {
                vec![profile]
            };
            for case in cases {
                cx.update(|w, cx| {
                    view.update(cx, |ui, cx| mount(ui, entry, case, w, cx));
                    w.draw(cx).clear(cx);
                    w.draw(cx).clear(cx);
                });
                let bounds = cx
                    .debug_bounds("state-content")
                    .unwrap_or_else(|| panic!("{} {case} missing", entry.id));
                assert!(
                    bounds.size.width > px(0.) && bounds.size.height > px(0.),
                    "{} {case}: {bounds:?}",
                    entry.id
                );
                count += 1;
            }
        }
    }
    // Pair risky options explicitly. Each case uses the same rendered controls as the gallery.
    for (id, profile, case, width) in [
        ("input", "zoom", "long", 258.),
        ("search_field", "zoom", "long", 258.),
        ("switch", "hc-dark", "disabled", 320.),
        ("button_group", "hc-light", "disabled", 320.),
        ("badge", "rtl", "long", 520.),
        ("input", "compact", "focus", 320.),
        ("list_view", "hc-rtl-dark", "rtl", 320.),
    ] {
        let entry = ENTRIES.iter().find(|entry| entry.id == id).unwrap();
        cx.simulate_resize(size(px(width), px(440.)));
        cx.update(|w, cx| {
            apply_profile(profile, w, cx);
            view.update(cx, |ui, cx| mount(ui, entry, case, w, cx));
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
        });
        let bounds = cx.debug_bounds("state-content").expect(id);
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(width) && bounds.size.height > px(0.),
            "{id} {profile} {case} {bounds:?}"
        );
    }
    cx.update(|w, cx| apply_profile("light", w, cx));
    println!("STATES {count} virtual renders, {} examples", ENTRIES.len());
}
