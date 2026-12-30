//! Native GPUI screenshot runner. The fixed logical preview fits even at 200%.
//! Captures only Gallery content; OS chrome, Mica, FPS and the cursor are excluded.
#[path = "expanded.rs"]
mod expanded;
#[path = "states.rs"]
mod states;
use super::{ENTRIES, Entry, View, preview, surface};
use anyhow::{Context as _, Result, ensure};
use gpui_kit::{
    App, Context, Div, Entity, Global, InteractiveElement, ParentElement, Stateful, Styled, Window,
    component::ThemeMode, div, point, px,
};
use image::{Rgb, RgbImage, RgbaImage};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const WIDTH: u32 = 560;
const HEIGHT: u32 = 280;
const TILE_W: u32 = 70;
const TILE_H: u32 = 35;
const COLS: u32 = 12;
const SCALES: [u32; 4] = [100, 125, 150, 200];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Record,
    Check,
    Inspect,
    Cards,
    Windows,
    States,
    Expanded,
}
impl Mode {
    pub(super) fn requested() -> Option<Self> {
        match std::env::args().nth(1).as_deref() {
            Some("--record-snapshots") => Some(Self::Record),
            Some("--check-snapshots") => Some(Self::Check),
            Some("--check-cards") => Some(Self::Cards),
            Some("--check-windows") => Some(Self::Windows),
            Some("--inspect-tour") => Some(Self::Inspect),
            Some("--check-expanded") => Some(Self::Expanded),
            Some("--check-states") => Some(Self::States),
            _ => None,
        }
    }
}
impl Global for Mode {}

pub(super) fn scene(
    ui: &View,
    entry: &'static Entry,
    w: &mut Window,
    cx: &mut Context<View>,
) -> Stateful<Div> {
    if matches!(cx.try_global::<Mode>(), Some(Mode::States | Mode::Expanded)) {
        return states::scene(ui, entry, w, cx);
    }
    let p = ui.palette();
    div()
        .id("snapshot")
        .relative()
        .size_full()
        .bg(p.background)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(WIDTH as f32))
                .h(px(HEIGHT as f32))
                .flex()
                .flex_col()
                .justify_center()
                .px(px(12.))
                .child(surface(p).child(preview(ui, entry, w, cx))),
        )
}

pub(super) fn start(view: &Entity<View>, w: &mut Window, cx: &mut App, mode: Mode) {
    if !matches!(mode, Mode::Inspect | Mode::Windows) {
        cx.set_global(mode);
    }
    elegant_ui::set_reduce_motion(true, cx);
    let view = view.clone();
    w.spawn(cx, async move |cx| {
        let result = match mode {
            Mode::Cards => Box::pin(capture_cards(view, cx)).await,
            Mode::Windows => Box::pin(capture_windows(view, cx)).await,
            Mode::Inspect => Box::pin(inspect(view, cx)).await,
            Mode::Expanded => Box::pin(expanded::run(view, cx)).await,
            Mode::States => Box::pin(states::run(view, cx)).await,
            Mode::Record | Mode::Check => Box::pin(run(view, cx, mode)).await,
        };
        if let Err(e) = result {
            eprintln!("Gallery screenshots failed: {e:#}");
            std::process::exit(1);
        }
        let _ = cx.update(|w, _| w.remove_window());
    })
    .detach();
}

// A native resize or display event can restore the platform scale between
// async updates. Apply the requested scale in the same update as each draw,
// including the layout pass that feeds deferred measurements to the readback.
fn draw_at_scale(w: &mut Window, cx: &mut App, scale: f32) -> Result<()> {
    w.set_scale_factor(scale);
    w.draw(cx).clear(cx);
    ensure!(
        w.scale_factor() == scale,
        "snapshot scale changed during draw: {scale} -> {}",
        w.scale_factor()
    );
    Ok(())
}

/// Render the active example against the opaque snapshot background. Native
/// window materials are composited outside GPUI and are absent from readbacks.
pub(super) fn capture_loading(w: &mut Window, cx: &mut App) -> Result<()> {
    cx.set_global(Mode::Check);
    draw_at_scale(w, cx, 1.)?;
    let frame = w.render_to_image()?;
    ensure!(
        frame.width() >= WIDTH && frame.height() >= HEIGHT,
        "loading preview outside target"
    );
    let out = repository().join("target/visual");
    std::fs::create_dir_all(&out)?;
    image::imageops::crop_imm(&frame, 0, 0, WIDTH, HEIGHT)
        .to_image()
        .save(out.join("loading-active.png"))?;
    Ok(())
}

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
fn snapshots() -> PathBuf {
    repository().join("tests/visual")
}
fn names() -> String {
    ENTRIES.iter().map(|e| format!("{}\n", e.id)).collect()
}

async fn run(view: Entity<View>, cx: &mut gpui_kit::AsyncWindowContext, mode: Mode) -> Result<()> {
    let root = snapshots();
    let out = repository().join("target/visual");
    let registry = root.join("entries.txt");
    if mode == Mode::Record {
        std::fs::create_dir_all(&root)?;
    } else {
        ensure!(
            std::fs::read_to_string(&registry)?.replace("\r\n", "\n") == names(),
            "Gallery registry changed; review snapshots before updating"
        );
    }
    let mut failures = Vec::new();
    let mut count = 0;
    for (theme, label) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
        for percent in SCALES {
            let name = format!("{label}-{percent}");
            let dir = out.join(&name);
            std::fs::create_dir_all(&dir)?;
            let dpi = percent as f32 / 100.;
            let path = root.join(format!("{name}.png"));
            let mut atlas = empty_atlas();
            let baseline = if mode == Mode::Check {
                let old = image::open(&path)
                    .with_context(|| path.display().to_string())?
                    .into_rgb8();
                ensure!(
                    old.dimensions() == atlas.dimensions(),
                    "wrong atlas size: {name}"
                );
                Some(old)
            } else {
                None
            };
            cx.update(|w, cx| {
                elegant_ui::apply(theme, w, cx);
                w.set_scale_factor(dpi);
                w.simulate_mouse_move(point(px(723.), px(432.)), cx);
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
            for (index, entry) in ENTRIES.iter().enumerate() {
                cx.update(|w, cx| {
                    w.simulate_mouse_move(point(px(723.), px(432.)), cx);
                    view.update(cx, |ui, cx| super::open(ui, entry, w, cx));
                    draw_at_scale(w, cx, dpi)
                })??;
                // Flush deferred measurements (e.g. search hints) between
                // passes, before reading back the final scene.
                let capture = |w: &mut Window, cx: &mut App| -> Result<RgbaImage> {
                    draw_at_scale(w, cx, dpi)?;
                    let rgba = w.render_to_image()?;
                    let (width, height) = (WIDTH * percent / 100, HEIGHT * percent / 100);
                    ensure!(
                        rgba.width() >= width && rgba.height() >= height,
                        "render target {:?} too small for {} at {percent}%",
                        rgba.dimensions(),
                        entry.id
                    );
                    Ok(image::imageops::crop_imm(&rgba, 0, 0, width, height).to_image())
                };
                let image = cx.update(capture)??;
                if entry.id == "pill" {
                    cx.update(|w, cx| w.simulate_mouse_move(point(px(208.), px(140.)), cx))?;
                    let over = cx.update(capture)??;
                    over.save(dir.join("pill-hover.png"))?;
                    if let Err(error) = check_capsule(&image, &over) {
                        failures.push(format!("{name}/pill-hover: {error}"));
                    }
                }
                let mark = sample(&image);
                let (x, y) = tile(index);
                if let Some(old) = &baseline {
                    let reference = image::imageops::crop_imm(old, x, y, TILE_W, TILE_H).to_image();
                    if let Some(reason) = difference(&reference, &mark) {
                        failures.push(format!("{name}/{}: {reason}", entry.id));
                    }
                }
                image::imageops::replace(&mut atlas, &mark, x.into(), y.into());
                let filename = dir.join(format!("{}.png", entry.id));
                cx.background_executor()
                    .spawn(async move { image.save(filename) })
                    .await?;
                count += 1;
            }
            atlas.save(out.join(format!("{name}.png")))?;
            println!(
                "SNAPSHOT {name} {} examples, {} differences so far",
                ENTRIES.len(),
                failures.len()
            );
        }
    }
    std::fs::write(out.join("differences.txt"), failures.join("\n"))?;
    write_screenshot_index(&out, &failures, false)?;
    ensure!(
        failures.is_empty(),
        "{} visual regressions\n{}",
        failures.len(),
        failures.join("\n")
    );
    // Never bless a partial run or a failed capsule check.
    if mode == Mode::Record {
        for theme in ["light", "dark"] {
            for percent in SCALES {
                let file = format!("{theme}-{percent}.png");
                std::fs::copy(out.join(&file), root.join(&file))?;
            }
        }
        std::fs::write(registry, names())?;
    }
    println!("SNAPSHOTS {count} passed");
    Ok(())
}

fn write_screenshot_index(dir: &Path, failures: &[String], cards: bool) -> Result<()> {
    let mut entries: Vec<_> = ENTRIES
        .iter()
        .map(|e| [e.id, e.title, e.api, e.category.label()])
        .collect();
    if !cards {
        entries.push(["pill-hover", "状态标签 · 悬停", "State Pill", "状态与反馈"]);
    }
    let data = serde_json::json!({
        "entries": entries, "scales": SCALES, "failures": failures, "cards": cards
    });
    let file = if cards { "cards.json" } else { "index.json" };
    std::fs::write(dir.join(file), serde_json::to_vec_pretty(&data)?)?;
    Ok(())
}

// A rectangular hover layer changes the corner pixels even when the
// resting screenshot looks correct. Compare the full-resolution change mask.
fn check_capsule(idle: &RgbaImage, over: &RgbaImage) -> Result<()> {
    let changed = |x, y| {
        let a = idle.get_pixel(x, y);
        let b = over.get_pixel(x, y);
        (0..3).any(|i| a[i].abs_diff(b[i]) > 5)
    };
    let (mut left, mut top) = idle.dimensions();
    let (mut right, mut bottom) = (0, 0);
    for (x, y, _) in idle.enumerate_pixels() {
        if changed(x, y) {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    ensure!(bottom > top && right > left, "no feedback");
    let h = bottom - top + 1;
    let dpi = idle.width() as f32 / WIDTH as f32;
    ensure!(
        (h as f32 / dpi - 26.).abs() <= 2.,
        "unexpected feedback height {h}"
    );
    for dy in 0..h / 7 {
        for dx in 0..h / 7 {
            for x in [left + dx, right - dx] {
                for y in [top + dy, bottom - dy] {
                    ensure!(!changed(x, y), "feedback leaks into a corner at {x},{y}");
                }
            }
        }
    }
    Ok(())
}

fn tile(index: usize) -> (u32, u32) {
    let i = index as u32;
    ((i % COLS) * TILE_W, (i / COLS) * TILE_H)
}
fn empty_atlas() -> RgbImage {
    RgbImage::new(
        COLS * TILE_W,
        (ENTRIES.len() as u32).div_ceil(COLS) * TILE_H,
    )
}

// Each cell averages the same 8x8 logical pixels at all DPIs. This keeps
// the golden files small without treating glyph antialiasing as a layout change.
fn sample(image: &RgbaImage) -> RgbImage {
    let block = image.width() / TILE_W;
    RgbImage::from_fn(TILE_W, TILE_H, |x, y| {
        let mut sums = [0u32; 3];
        for dy in 0..block {
            for dx in 0..block {
                let rgb = image.get_pixel(x * block + dx, y * block + dy);
                for (n, sum) in sums.iter_mut().enumerate() {
                    *sum += u32::from(rgb[n]);
                }
            }
        }
        Rgb(sums.map(|v| (v / (block * block)) as u8))
    })
}

fn difference(expected: &RgbImage, actual: &RgbImage) -> Option<String> {
    let mut changed = 0usize;
    let mut sum = 0u32;
    for (a, b) in expected.pixels().zip(actual.pixels()) {
        let delta = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap();
        sum += u32::from(delta);
        if delta > 24 {
            changed += 1;
        }
    }
    let mean = sum as f32 / (TILE_W * TILE_H) as f32;
    (mean > 2.0 || changed > 32).then(|| format!("{changed} changed cells, mean {mean:.2}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_snapshot_pass_restores_its_requested_scale() {
        use gpui_kit::{IntoElement, Render, TestAppContext, black};

        struct Marker;
        impl Render for Marker {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().size(px(40.)).bg(black())
            }
        }

        let mut app = TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| Marker);
        for percent in SCALES {
            let scale = percent as f32 / 100.;
            for native in [1.25, 1.] {
                cx.simulate_scale_factor_change(native);
                cx.update(|w, cx| {
                    draw_at_scale(w, cx, scale).unwrap();
                    let side = 40. * scale;
                    assert!(
                        w.painted_quads().iter().any(|q| {
                            q.bounds.size.width.as_f32() == side
                                && q.bounds.size.height.as_f32() == side
                        }),
                        "expected {side}px marker after native scale {native}"
                    );
                });
            }
        }
    }

    #[test]
    fn saved_atlases_match_the_registered_gallery() {
        let directory = snapshots();
        assert_eq!(
            std::fs::read_to_string(directory.join("entries.txt"))
                .unwrap()
                .replace("\r\n", "\n"),
            names()
        );
        for label in ["light", "dark"] {
            for percent in SCALES {
                let image = image::open(directory.join(format!("{label}-{percent}.png")))
                    .unwrap()
                    .into_rgb8();
                assert_eq!(image.dimensions(), empty_atlas().dimensions());
                for (i, item) in ENTRIES.iter().enumerate() {
                    let (x, y) = tile(i);
                    let sub = image::imageops::crop_imm(&image, x, y, TILE_W, TILE_H).to_image();
                    let first = sub.get_pixel(2, 2);
                    assert!(
                        sub.pixels()
                            .any(|p| (0..3).any(|c| p[c].abs_diff(first[c]) > 8)),
                        "empty preview: {label}/{percent}/{}",
                        item.id
                    );
                }
            }
        }
    }

    #[test]
    fn image_comparison_rejects_missing_control_but_tolerates_rounding() {
        let reference = RgbImage::from_pixel(TILE_W, TILE_H, Rgb([243; 3]));
        let mut actual = RgbImage::from_pixel(TILE_W, TILE_H, Rgb([244; 3]));
        assert!(difference(&reference, &actual).is_none());
        for x in 27..43 {
            for y in 15..19 {
                actual.put_pixel(x, y, Rgb([0, 103, 192]));
            }
        }
        assert!(difference(&reference, &actual).is_some());
    }
}

fn window_image(
    view: &Entity<View>,
    chrome: elegant_ui::component::WindowChrome,
    cx: &mut gpui_kit::AsyncWindowContext,
) -> Result<RgbaImage> {
    cx.update(|w, cx| {
        view.update(cx, |ui, cx| {
            ui.model_mut().preferences.profile.options.chrome = chrome;
            cx.notify();
        });
        draw_at_scale(w, cx, 1.)
    })??;
    // Let deferred measurements (including SearchField's hint) commit
    // before reading the second frame.
    cx.update(|w, cx| {
        draw_at_scale(w, cx, 1.)?;
        w.render_to_image()
    })?
}

// Probe the straight edges away from text and the corner pixels outside
// rounded surfaces. Each override must affect a single line at 100% scale.
fn check_window_edges(
    tag: &str,
    chrome: elegant_ui::component::WindowChrome,
    normal: &RgbaImage,
    flipped: &RgbaImage,
) -> Result<()> {
    use super::{SIDE, metrics};
    let sidebar = f32::from(chrome.sidebar_extent(metrics::extent(SIDE))) as u32 - 1;
    let caption = f32::from(chrome.height()) as u32;
    let content = normal.width() - f32::from(chrome.margin()) as u32 - 1;
    let changed = |x, y| normal.get_pixel(x, y) != flipped.get_pixel(x, y);
    ensure!(
        changed(sidebar + 36, caption - 1),
        "{tag} title divider missing"
    );
    for (x, label) in [(sidebar, "sidebar"), (content, "content")] {
        ensure!(changed(x, caption + 24), "{tag} {label} border missing");
        ensure!(
            !changed(x - 1, caption + 24),
            "{tag} {label} border too wide"
        );
    }
    if chrome.radius() > px(0.) {
        ensure!(!changed(content, caption), "{tag} square content corner");
        if chrome.sidebar_style() == elegant_ui::component::WindowSidebar::Floating {
            ensure!(!changed(sidebar, caption), "{tag} square sidebar corner");
        }
    }
    Ok(())
}

fn scroll_navigation(delta: f32, w: &mut Window, cx: &mut App) {
    use gpui_kit::{PlatformInput, ScrollDelta, ScrollEvent, TouchPhase};
    let position = point(px(super::SIDE / 2.), w.viewport_size().height / 2.);
    w.simulate_mouse_move(position, cx);
    w.dispatch_event(
        PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        }),
        cx,
    );
}

// Exercise the whole application frame with no access to the user's profile.
async fn capture_windows(view: Entity<View>, cx: &mut gpui_kit::AsyncWindowContext) -> Result<()> {
    use super::preferences;
    use elegant_ui::component::{
        TitleBarStyle, WindowChrome, WindowContent, WindowSidebar, WindowStyle,
    };

    let dir = repository().join("target/visual/windows");
    let combinations = dir.join("combinations");
    std::fs::create_dir_all(&combinations)?;
    for (mode, name) in [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")] {
        cx.update(|w, cx| {
            elegant_ui::apply(mode, w, cx);
            w.simulate_mouse_move(point(px(235.), px(1.)), cx);
        })?;
        for style in WindowStyle::ALL {
            let preset = WindowChrome::from(style);
            let tag = format!("{name}-{style:?}").to_ascii_lowercase();
            for sidebar in [WindowSidebar::Inline, WindowSidebar::Floating] {
                for content in [
                    WindowContent::Plain,
                    WindowContent::Layer,
                    WindowContent::Card,
                ] {
                    let key = format!("{tag}-{sidebar:?}-{content:?}").to_ascii_lowercase();
                    let chrome = WindowChrome {
                        sidebar: Some(sidebar),
                        content: Some(content),
                        ..preset
                    };
                    let normal = window_image(&view, chrome, cx)?;
                    normal.save(combinations.join(format!("{key}.png")))?;
                    let alternate = WindowChrome {
                        divider: Some(!chrome.has_divider()),
                        sidebar_border: Some(!chrome.has_sidebar_border()),
                        content_border: Some(!chrome.has_content_border()),
                        ..chrome
                    };
                    let flipped = window_image(&view, alternate, cx)?;
                    check_window_edges(&key, chrome, &normal, &flipped)?;
                    println!("WINDOW {key} passed");
                    cx.background_executor()
                        .timer(Duration::from_millis(12))
                        .await;
                }
            }
            window_image(&view, preset, cx)?.save(dir.join(format!("{tag}.png")))?;
            if style == WindowStyle::Card {
                // Hover the trailing layout option beside the selected grid option.
                cx.update(|w, cx| {
                    let x = w.viewport_size().width - px(super::GUTTER) - preset.control_height();
                    let y = preset.height()
                        + preset.content_border_width()
                        + super::page_header_height(preset, w) / 2.;
                    w.simulate_mouse_move(point(x, y), cx);
                })?;
                window_image(&view, preset, cx)?
                    .save(dir.join(format!("{name}-layout-hover.png")))?;
                cx.update(|w, cx| w.simulate_mouse_move(point(px(235.), px(1.)), cx))?;
            }
            cx.update(|w, cx| view.update(cx, |ui, cx| preferences::toggle_page(ui, w, cx)))?;
            window_image(&view, preset, cx)?.save(dir.join(format!("{tag}-settings.png")))?;
            cx.update(|w, cx| view.update(cx, |ui, cx| preferences::toggle_page(ui, w, cx)))?;
        }
        let floating = WindowChrome {
            sidebar: Some(WindowSidebar::Floating),
            sidebar_border: Some(false),
            ..Default::default()
        };
        cx.update(|w, cx| view.update(cx, |ui, cx| preferences::toggle_page(ui, w, cx)))?;
        window_image(&view, floating, cx)?.save(dir.join(format!("{name}-floating.png")))?;
        // Bring Favorites to the top to inspect the scrolled navigation.
        cx.update(|w, cx| scroll_navigation(-48., w, cx))?;
        let scrolled = window_image(&view, floating, cx)?;
        scrolled.save(dir.join(format!("{name}-scrolled.png")))?;
        cx.update(|w, cx| {
            scroll_navigation(48., w, cx);
            w.simulate_mouse_move(point(px(235.), px(1.)), cx);
        })?;
        cx.update(|w, cx| view.update(cx, |ui, cx| preferences::toggle_page(ui, w, cx)))?;
        // The last category must clear the fixed Settings footer at maximum scroll.
        for (layout, chrome) in [("inline", WindowChrome::default()), ("floating", floating)] {
            cx.update(|w, cx| {
                view.update(cx, |ui, cx| {
                    super::switch_section(
                        ui,
                        super::Section::Group(super::Category::Monitors),
                        w,
                        cx,
                    );
                    ui.model().navigation_scroll.scroll_to_bottom();
                })
            })?;
            let bottom = window_image(&view, chrome, cx)?;
            bottom.save(dir.join(format!("{name}-navigation-bottom-{layout}.png")))?;
        }
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                ui.model().navigation_scroll.set_offset(Default::default());
                super::switch_section(ui, super::Section::All, w, cx);
            })
        })?;
        let custom = WindowChrome {
            style: WindowStyle::Integrated,
            title_bar: Some(TitleBarStyle::Separated),
            title_bar_height: Some(32),
            sidebar: Some(WindowSidebar::Floating),
            sidebar_border: Some(true),
            content: Some(WindowContent::Card),
            content_margin: Some(12),
            content_radius: Some(16),
            ..Default::default()
        };
        let mixed = window_image(&view, custom, cx)?;
        mixed.save(dir.join(format!("{name}-combined.png")))?;
        let collapsed = window_image(
            &view,
            WindowChrome {
                sidebar_collapsed: true,
                ..custom
            },
            cx,
        )?;
        ensure!(
            mixed != collapsed,
            "collapsing navigation did not change the frame"
        );
        collapsed.save(dir.join(format!("{name}-collapsed.png")))?;
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                ui.model_mut().preferences.profile.options.split_details = true;
                super::open(ui, &ENTRIES[0], w, cx);
            })
        })?;
        let split = window_image(&view, WindowStyle::Separated.into(), cx)?;
        split.save(dir.join(format!("{name}-split.png")))?;
        // Capture all five sparks mid-flight, with the detail scroll area at its
        // top edge. The usual reduced-motion screenshots hide clipping here.
        let burst = cx.update(|w, cx| {
            let reduced = cx.reduce_motion();
            cx.set_reduce_motion(false);
            view.update(cx, |ui, cx| {
                let at = std::time::Instant::now() - Duration::from_millis(300);
                ui.model_mut().favorite_change = Some((ENTRIES[0].id, at));
                cx.notify();
            });
            let image = draw_at_scale(w, cx, 1.).and_then(|_| w.render_to_image());
            cx.set_reduce_motion(reduced);
            image
        })??;
        burst.save(dir.join(format!("{name}-favorite-burst.png")))?;
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                ui.model_mut().favorite_change = None;
                ui.model_mut().preferences.profile.options.split_details = false;
                super::back(ui, w, cx);
            })
        })?;
        let color = ENTRIES
            .iter()
            .find(|e| e.id == "color")
            .context("missing color example")?;
        cx.update(|w, cx| view.update(cx, |ui, cx| super::open(ui, color, w, cx)))?;
        let mut capture_mode = |index| -> Result<RgbaImage> {
            cx.update(|_, cx| {
                let picker = view.read(cx).model().examples.patterns.color.clone();
                picker.update(cx, |state, cx| {
                    state.set_open(true, cx);
                    state.set_active_tab(index, cx);
                });
            })?;
            // Measure the popup before capturing the moving selection face.
            cx.update(|w, cx| draw_at_scale(w, cx, 1.))??;
            window_image(&view, WindowStyle::Card.into(), cx)
        };
        let palette = capture_mode(0)?;
        let channels = capture_mode(1)?;
        ensure!(palette != channels, "{name} color mode did not switch");
        palette.save(dir.join(format!("{name}-color-palette.png")))?;
        channels.save(dir.join(format!("{name}-color-hsla.png")))?;
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                ui.model().examples.patterns.color.update(cx, |state, cx| {
                    state.set_open(false, cx);
                    state.set_active_tab(0, cx);
                });
                super::back(ui, w, cx);
            })
        })?;
        println!("WINDOW {name} combined, collapsed, split and color modes passed");
    }
    Ok(())
}

/// Exercise property editing on a real platform window without clicking
/// external actions. Verify changes to both the emitted code and the scene.
async fn inspect(view: Entity<View>, cx: &mut gpui_kit::AsyncWindowContext) -> Result<()> {
    let dir = repository().join(if super::locale::english() {
        "target/visual/inspector-en"
    } else {
        "target/visual/inspector"
    });
    std::fs::create_dir_all(&dir)?;
    let mut report = String::new();
    for entry in ENTRIES {
        let before = cx
            .update(|w, cx| {
                view.update(cx, |ui, cx| {
                    super::open(ui, entry, w, cx);
                    super::inspector::toggle(ui, entry, w, cx);
                });
                w.refresh();
                w.draw(cx).clear(cx);
                view.read(cx)
                    .model()
                    .inspector
                    .as_ref()
                    .map(|lab| lab.code())
            })?
            .context("inspector did not mount")?;
        let file = dir.join(format!("{}.rs", entry.id));
        cx.update(|w, cx| -> Result<()> {
            view.update(cx, super::inspector::toggle_border);
            w.refresh();
            w.draw(cx).clear(cx);
            let lab = view
                .read(cx)
                .model()
                .inspector
                .as_ref()
                .context("inspector closed")?;
            let code = lab.code();
            ensure!(
                before != code && code.contains(".border_1()"),
                "unchanged source for {}",
                entry.id
            );
            ensure!(
                !w.painted_quads().is_empty(),
                "empty frame for {}",
                entry.id
            );
            std::fs::write(&file, code.as_bytes())?;
            if matches!(
                entry.id,
                "button"
                    | "switch"
                    | "dock"
                    | "progress"
                    | "select"
                    | "form"
                    | "input_group"
                    | "command"
                    | "accordion"
                    | "shell"
                    | "status_bar"
            ) {
                w.render_to_image()?.save(file.with_extension("png"))?;
            }
            Ok(())
        })??;
        let api = match entry.id {
            "button" => Some(("Button", "on_click")),
            "select" => Some(("Select", "menu_width")),
            "form" => Some(("FormField", "required")),
            "command" => Some(("CommandItem", "keywords")),
            "list_view" => Some(("ListItem", "suffix")),
            "virtual_list" => Some(("VirtualList", "new")),
            "diff" => Some(("Diff", "on_text_click")),
            _ => None,
        };
        if let Some((ty, key)) = api {
            cx.update(|w, cx| -> Result<()> {
                let available = view.update(cx, |ui, cx| {
                    ui.model_mut()
                        .inspector
                        .as_mut()
                        .is_some_and(|lab| lab.show_method(ty, key, w, cx))
                });
                ensure!(available, "Cannot inspect {ty}.{key}");
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
                w.render_to_image()?
                    .save(dir.join(format!("{ty}-{key}.png")))?;
                Ok(())
            })??;
        }
        report.push_str(entry.id);
        report.push('\n');
        cx.background_executor()
            .timer(Duration::from_millis(12))
            .await;
    }
    std::fs::write(dir.join("verified.txt"), report)?;
    println!("INSPECTORS {} passed", ENTRIES.len());
    Ok(())
}

/// Exercise the actual catalog layout at its narrowest. Batch idle images
/// and use separate pointer events to exercise the two controls on each card.
#[derive(Clone, Copy)]
pub(super) struct CardBatch {
    start: usize,
    list: bool,
}
impl Global for CardBatch {}

impl CardBatch {
    fn items(self) -> impl Iterator<Item = (&'static Entry, u32, u32, u32, u32)> {
        // Fit the batch inside the smallest supported viewport.
        let (cols, rows, width) = if self.list {
            let chrome = elegant_ui::component::WindowChrome::default();
            let area = chrome.content_size(
                gpui_kit::size(px(super::MIN_WINDOW_WIDTH), px(560.)),
                px(super::SIDE),
            );
            (
                1,
                3,
                f32::from(area.width - super::page_gutter(chrome) * 2.) as u32,
            )
        } else {
            (3, 2, super::MIN_CARD as u32)
        };
        let stride = if self.list {
            super::PREVIEW_HEIGHT
        } else {
            super::PREVIEW_HEIGHT + super::FOOTER_HEIGHT
        };
        let stride = (stride + 2. * super::BORDER) as u32 + 8;
        ENTRIES
            .iter()
            .skip(self.start)
            .take(cols * rows)
            .enumerate()
            .map(move |(i, e)| {
                let h = if self.list {
                    super::list_height(e.category)
                } else {
                    super::PREVIEW_HEIGHT + super::FOOTER_HEIGHT
                };
                (
                    e,
                    4 + (i % cols) as u32 * (width + 8),
                    4 + (i / cols) as u32 * stride,
                    width,
                    (h + 2. * super::BORDER) as u32,
                )
            })
    }

    pub(super) fn render(self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> Stateful<Div> {
        let cards = div()
            .id("card-audit")
            .size_full()
            .children(self.items().map(|(entry, x, y, width, _)| {
                div()
                    .absolute()
                    .left(px(x as f32))
                    .top(px(y as f32))
                    .w(px(width as f32))
                    .flex()
                    .child(super::card(ui, entry, w, cx))
            }));
        if cx.has_global::<Mode>() {
            cards.bg(ui.palette().background)
        } else {
            // The material audit needs the same frame and stacked fills as the
            // real gallery. The screenshot baseline above stays opaque.
            div().id("material-audit").size_full().child(
                elegant_ui::component::WindowFrame::new("material-frame").content(cards.relative()),
            )
        }
    }
}

// The expected alpha is independent of the production palette. A card uses
// one CardBackgroundFillColorDefault brush directly above the root surface.
#[cfg(windows)]
pub(super) fn expected_card_alpha(material: elegant_ui::theme::Material, dark: bool) -> (u8, u8) {
    use elegant_ui::theme::Material;
    let base: u16 = match material {
        Material::Solid => 255,
        Material::Mica | Material::MicaAlt | Material::Acrylic => 0,
    };
    let fill = match (material, dark) {
        (Material::Acrylic, true) => 0xa6,
        (_, true) => 0x0d,
        (_, false) => 0xb3,
    };
    (base as u8, (base + ((255 - base) * fill + 127) / 255) as u8)
}

#[cfg(windows)]
pub(super) async fn measure_material_cards(
    view: &Entity<View>,
    cx: &mut gpui_kit::AsyncWindowContext,
    material: elegant_ui::theme::Material,
    report: &mut String,
) -> Result<()> {
    use elegant_ui::{component::WindowChrome, theme::Material};
    use std::fmt::Write as _;

    let chrome = WindowChrome::default();
    let left = f32::from(chrome.content_inset()) as u32;
    let top =
        f32::from(chrome.height() + chrome.top_margin() + chrome.content_border_width()) as u32;
    let dark = cx.update(|_, cx| view.read(cx).palette().dark)?;
    for list in [false, true] {
        let layout = if list { "list" } else { "grid" };
        let mut batch = CardBatch { start: 0, list };
        while batch.start < ENTRIES.len() {
            cx.update(|w, cx| {
                w.set_scale_factor(1.);
                w.simulate_mouse_move(point(px(810.), px(510.)), cx);
                if batch.start == 0 {
                    view.update(cx, |ui, _| super::set_list(ui, list));
                }
                cx.set_global(batch);
                draw_at_scale(w, cx, 1.)
            })??;
            let frame = cx.update(|w, cx| {
                draw_at_scale(w, cx, 1.)?;
                w.render_to_image()
            })??;
            let mut count = 0;
            for (entry, x, y, width, height) in batch.items() {
                let (x, y) = (x + left, y + top);
                ensure!(
                    x + width <= frame.width() && y + height <= frame.height(),
                    "{} outside material audit target",
                    entry.id
                );
                let (label, caption_top, caption_end) = caption_edges(width, height, list);
                let (start, bottom) = if list {
                    (label, height)
                } else {
                    (1, caption_top - 1)
                };
                // Exclude the caption, outline and rounded corners. Keep text,
                // graphics and opaque controls in the reported coverage.
                let mut pixels = 0u32;
                let mut alpha_sum = 0u32;
                let mut min = u8::MAX;
                let mut max = 0;
                for row in y + 8..y + bottom - 8 {
                    for col in x + start + 8..x + width - 8 {
                        let alpha = frame.get_pixel(col, row)[3];
                        min = min.min(alpha);
                        max = max.max(alpha);
                        alpha_sum += u32::from(alpha);
                        pixels += 1;
                    }
                }
                let mean = f64::from(alpha_sum) / f64::from(pixels);
                let scheme = if dark { "dark" } else { "light" };
                writeln!(
                    report,
                    "{scheme},{material:?},{layout},{},{min},{mean:.2},{max}",
                    entry.id
                )?;
                let (base, expected) = expected_card_alpha(material, dark);
                let gap = frame.get_pixel(x - 2, y + 12)[3];
                ensure!(
                    gap.abs_diff(base) <= 1 && min.abs_diff(expected) <= 1,
                    "{scheme} {material:?} {layout} {}: gap {gap} expected {base}, card {min} expected {expected}",
                    entry.id
                );
                if material != Material::Solid {
                    // A repeated card fill behind the caption should not silently
                    // hide the backdrop. Sample the empty leading gutter.
                    let gutter = frame.get_pixel(x + 6, y + (caption_top + caption_end) / 2)[3];
                    ensure!(
                        gutter.abs_diff(min) <= 3,
                        "{scheme} {material:?} {layout} {}: caption {gutter}, card {min}",
                        entry.id
                    );
                    if matches!(
                        entry.id,
                        "reorder"
                            | "wrap_order"
                            | "attachment"
                            | "data_grid"
                            | "accordion"
                            | "side_menu"
                            | "file_drop_zone"
                    ) {
                        // Compare with this card's own base, independently
                        // of the desktop material chosen for this window.
                        let retained = (255. - mean) / f64::from(255 - min);
                        ensure!(
                            retained >= if dark { 0.70 } else { 0.50 },
                            "{scheme} {material:?} {layout} {}: retained fraction {retained:.3}",
                            entry.id
                        );
                    }
                }
                count += 1;
            }
            batch.start += count;
            cx.background_executor()
                .timer(Duration::from_millis(1))
                .await;
        }
        println!("{material:?} {layout}: {} previews", batch.start);
    }
    cx.update(|w, cx| {
        cx.remove_global::<CardBatch>();
        view.update(cx, |ui, _| super::set_list(ui, false));
        w.refresh();
    })?;
    Ok(())
}

// Default geometry at 100% scale. Keep the expected gutter independent of
// the renderer so a change to only one edge cannot silently pass.
fn caption_edges(width: u32, height: u32, list: bool) -> (u32, u32, u32) {
    if list {
        let top = (height - super::FOOTER_HEIGHT as u32) / 2;
        (
            1 + super::LIST_LABEL as u32,
            top,
            top + super::FOOTER_HEIGHT as u32,
        )
    } else {
        // Skip the card border and the divider under the preview.
        (width - 1, super::PREVIEW_HEIGHT as u32 + 2, height - 1)
    }
}

// Compare interior pixels only. A visible title and frame must not hide
// a blank preview, and the two icons need a clear gutter between them.
fn check_card(image: &RgbaImage, list: bool) -> Result<()> {
    let (width, height) = image.dimensions();
    let (label, top, end) = caption_edges(width, height, list);
    let (left, bottom) = if list { (label, height) } else { (1, top - 1) };
    let center = (top + end) / 2;
    let contrast = |x, y, background: &image::Rgba<u8>| {
        let pixel = image.get_pixel(x, y);
        (0..3).any(|i| pixel[i].abs_diff(background[i]) > 20)
    };
    let bg = image.get_pixel(left + 6, 8);
    ensure!(
        (8..bottom - 8).any(|y| (left + 10..width - 10).any(|x| contrast(x, y, bg))),
        "empty preview"
    );
    let bg = image.get_pixel(6, center);
    // The outer edge, gap and trailing edge all use the same gutter.
    let favorite = label - 24;
    let source = favorite - 44;
    let ink = |x| (center - 8..center + 8).any(|y| contrast(x, y, bg));
    ensure!((favorite - 8..favorite + 8).any(ink), "missing favorite");
    ensure!((source - 8..source + 8).any(ink), "missing source glyph");
    ensure!(
        !(source + 10..favorite - 10).any(ink),
        "overlapping actions"
    );
    Ok(())
}

fn check_caption_hover(idle: &RgbaImage, over: &RgbaImage, list: bool, star: bool) -> Result<()> {
    let (right, top, bottom) = caption_edges(idle.width(), idle.height(), list);
    let (x0, x1) = if star {
        (right - 44, right - 4)
    } else {
        (5, right - 48)
    };
    let (y0, y1) = (top + 4, bottom - 4);
    let changed = |x, y| {
        let a = idle.get_pixel(x, y);
        let b = over.get_pixel(x, y);
        (0..3).any(|i| a[i].abs_diff(b[i]) > 5)
    };
    // Sample just inside and outside each straight edge, clear of glyphs.
    let x = x0 + 8;
    let y = (y0 + y1) / 2;
    ensure!(changed(x0, y) && !changed(x0 - 1, y), "left inset");
    ensure!(changed(x1 - 1, y) && !changed(x1, y), "right inset");
    ensure!(changed(x, y0) && !changed(x, y0 - 1), "top inset");
    ensure!(changed(x, y1 - 1) && !changed(x, y1), "bottom inset");
    Ok(())
}

async fn capture_cards(view: Entity<View>, cx: &mut gpui_kit::AsyncWindowContext) -> Result<()> {
    let out = repository().join("target/visual");
    let actions = out.join("card-actions");
    std::fs::create_dir_all(&actions)?;
    let mut count = 0;
    let mut failures = Vec::new();
    for list in [false, true] {
        let name = if list { "list" } else { "grid" };
        let dir = out.join(name);
        std::fs::create_dir_all(&dir)?;
        cx.update(|w, cx| {
            elegant_ui::apply(
                if list {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                },
                w,
                cx,
            );
            w.set_scale_factor(1.);
            w.simulate_mouse_move(point(px(810.), px(510.)), cx);
            view.update(cx, |ui, _| super::set_list(ui, list));
        })?;
        let mut batch = CardBatch { start: 0, list };
        while batch.start < ENTRIES.len() {
            cx.update(|w, cx| {
                w.simulate_mouse_move(point(px(810.), px(510.)), cx);
                cx.set_global(batch);
                draw_at_scale(w, cx, 1.)
            })??;
            let frame = cx.update(|w, cx| {
                draw_at_scale(w, cx, 1.)?;
                w.render_to_image()
            })??;
            let mut n = 0;
            for (entry, x, y, width, height) in batch.items() {
                ensure!(
                    frame.width() >= x + width && frame.height() >= y + height,
                    "{} outside target",
                    entry.id
                );
                let image = image::imageops::crop_imm(&frame, x, y, width, height).to_image();
                if let Err(error) = check_card(&image, list) {
                    failures.push(format!("{name}/{}: {error}", entry.id));
                }
                image.save(dir.join(format!("{}.png", entry.id)))?;
                let (right, top, bottom) = caption_edges(width, height, list);
                for (action, star, at) in
                    [("source", false, right / 2), ("favorite", true, right - 24)]
                {
                    let pos = point(px((x + at) as f32), px((y + (top + bottom) / 2) as f32));
                    cx.update(|w, cx| w.simulate_mouse_move(pos, cx))?;
                    let over = cx.update(|w, cx| -> Result<_> {
                        draw_at_scale(w, cx, 1.)?;
                        let frame = w.render_to_image()?;
                        Ok(image::imageops::crop_imm(&frame, x, y, width, height).to_image())
                    })??;
                    let error = check_caption_hover(&image, &over, list, star).err();
                    if error.is_some() || matches!(entry.id, "breadcrumb" | "group_box") {
                        over.save(actions.join(format!("{name}-{}-{action}.png", entry.id)))?;
                    }
                    if let Some(error) = error {
                        failures.push(format!("{name}/{} {action}: {error}", entry.id));
                    }
                }
                n += 1;
            }
            batch.start += n;
            count += n;
        }
        println!("{name} {} cards", batch.start);
    }
    write_screenshot_index(&out, &failures, true)?;
    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    println!("CARDS {count} passed");
    println!("CAPTION HOVERS {} passed", count * 2);
    Ok(())
}
