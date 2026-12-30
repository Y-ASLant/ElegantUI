//! Replay the actual launcher, read back the open surface, then dismiss it.
//! The normal state matrix only captures the initial preview area.
use super::super::open;
use super::*;
use gpui_kit::{
    AsyncWindowContext, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput,
    component::WindowExt as _,
};

#[derive(Clone, Copy, PartialEq)]
enum Surface {
    Panel,
    Menu,
    Popup,
    Sheet,
    Window,
    Hint,
    Notice,
}

fn kind(entry: &Entry) -> Option<Surface> {
    let source = entry.source();
    if source.contains("show_panel(") {
        return Some(Surface::Panel);
    }
    if source.contains("show_menu(") {
        return Some(Surface::Menu);
    }
    match entry.id {
        "caption" | "floating" => Some(Surface::Window),
        "side_sheet" => Some(Surface::Sheet),
        "hover_card" | "tooltip" | "rich_tooltip" | "multi_hint" => Some(Surface::Hint),
        "toast" | "action_notice" | "action_toast" | "notification" => Some(Surface::Notice),
        "menu" | "dialog" | "window_dialog" | "window_sheet" | "large_grid" | "popover"
        | "review_popover" | "select" | "keyed" | "dropdown_button" | "compact"
        | "format_select" | "combobox" | "relisted" | "tree_select" | "cascader" | "units"
        | "format" | "change_range" | "threshold_editor" | "tour" | "auto_complete" | "date"
        | "date_range" | "color" | "date_time_picker" => Some(Surface::Popup),
        _ => None,
    }
}

fn click(w: &mut Window, cx: &mut App, x: f32, y: f32, button: MouseButton) {
    let position = point(px(x), px(y));
    w.simulate_mouse_move(position, cx);
    w.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    w.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            button,
            position,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
}

fn capture(w: &mut Window, cx: &mut App) -> Result<RgbaImage> {
    draw_at_scale(w, cx, 1.)?;
    draw_at_scale(w, cx, 1.)?;
    w.render_to_image()
}

fn changed(a: &RgbaImage, b: &RgbaImage) -> usize {
    a.pixels()
        .zip(b.pixels())
        .filter(|(x, y)| x.0.iter().zip(y.0).any(|(u, v)| u.abs_diff(v) > 12))
        .count()
}

async fn pause(cx: &mut AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

pub(super) async fn run(view: Entity<View>, cx: &mut AsyncWindowContext) -> Result<()> {
    let dir = repository().join("target/visual/states/expanded");
    std::fs::create_dir_all(&dir)?;
    let mut index = String::from(
        "# Gallery 展开与关闭回放\n\n| 示例 | 展开 | 关闭方式 | 返回 |\n| --- | --- | --- | --- |\n",
    );
    let expected = include_str!("../../tests/visual/expanded.txt");
    ensure!(
        ENTRIES
            .iter()
            .filter(|e| kind(e).is_some())
            .map(|e| e.id)
            .eq(expected.lines()),
        "expanded entry coverage changed; review tests/visual/expanded.txt"
    );
    let mut rows = Vec::new();
    let mut failures = Vec::new();
    for (entry, kind) in ENTRIES.iter().filter_map(|e| kind(e).map(|k| (e, k))) {
        let id = entry.id;
        let (dx, dy) = match id {
            "side_sheet" => (30., 0.),
            "dropdown_button" => (42., 0.),
            "keyed" => (-25., 0.),
            "relisted" => (24., 0.),
            "threshold_editor" => (36., 0.),
            "units" | "format" => (0., 13.),
            "change_range" => (0., -14.),
            _ => (0., 0.),
        };
        let before = cx.update(|w, cx| -> Result<_> {
            w.simulate_mouse_move(point(px(10.), px(10.)), cx);
            view.update(cx, |ui, cx| open(ui, entry, w, cx));
            capture(w, cx)
        })??;
        let windows = cx.update(|w, cx| {
            let windows = cx.windows();
            let x = f32::from(w.viewport_size().width) / 2. + dx;
            let y = f32::from(w.viewport_size().height) / 2. + dy;
            if kind == Surface::Hint {
                w.simulate_mouse_move(point(px(x), px(y)), cx);
            } else {
                click(
                    w,
                    cx,
                    x,
                    y,
                    if id == "context_menu" {
                        MouseButton::Right
                    } else {
                        MouseButton::Left
                    },
                );
            }
            windows
        })?;
        pause(
            cx,
            match kind {
                Surface::Hint => 850,
                Surface::Window => 280,
                _ => 35,
            },
        )
        .await;
        let mut close = "Esc";
        let (expanded, visible) = if kind == Surface::Window {
            close = "关闭示例子窗口";
            let child = cx
                .update(|_, cx| cx.windows().into_iter().find(|win| !windows.contains(win)))?
                .with_context(|| format!("{id} did not open a new window"))?;
            let image = cx.update(|_, cx| {
                child.update(cx, |_, w, cx| {
                    let image = capture(w, cx);
                    w.remove_window();
                    image
                })
            })???;
            let drawn = image.pixels().any(|pixel| pixel != image.get_pixel(0, 0));
            (image, drawn)
        } else {
            let image = cx.update(capture)??;
            let visible = cx.update(|w, cx| match kind {
                Surface::Panel => view.read(cx).panel_open(),
                Surface::Menu => view.read(cx).menu_open(),
                Surface::Sheet => w.has_active_sheet(cx),
                _ => changed(&before, &image) > 250,
            })?;
            cx.update(|w, cx| {
                w.simulate_mouse_move(point(px(10.), px(10.)), cx);
                match kind {
                    Surface::Hint => close = "移出指针",
                    Surface::Notice => close = "自动消失",
                    _ => {
                        w.dispatch_keystroke(
                            Keystroke::parse_with_os("escape", cx.platform_info().os).unwrap(),
                            cx,
                        );
                    }
                }
            })?;
            (image, visible)
        };
        pause(
            cx,
            match kind {
                Surface::Notice => 3000,
                Surface::Hint => 460,
                Surface::Sheet => 420,
                _ => 60,
            },
        )
        .await;
        let mut after = cx.update(capture)??;
        let delta = changed(&before, &expanded);
        if kind == Surface::Notice {
            // The examples have different dwell times (up to six seconds).
            for _ in 0..16 {
                if changed(&before, &after) < delta / 2 {
                    break;
                }
                pause(cx, 250).await;
                after = cx.update(capture)??;
            }
        }
        if kind == Surface::Popup && changed(&before, &after) >= delta / 2 {
            close = "点击外部";
            cx.update(|w, cx| click(w, cx, 10., 10., MouseButton::Left))?;
            pause(cx, 100).await;
            after = cx.update(capture)??;
        }
        let returned = cx.update(|w, cx| {
            let ui = view.read(cx);
            let same = ui.model().detail.is_some_and(|e| e.id == id);
            same && !ui.panel_open()
                && !ui.menu_open()
                && !w.has_active_dialog(cx)
                && !w.has_active_sheet(cx)
                && cx.windows().len() == windows.len()
        })?;
        let residual = changed(&before, &after);
        let ok = visible && returned && (kind == Surface::Window || residual < delta / 2);
        if !ok {
            failures.push(format!(
                "{id} visible={visible} returned={returned} delta={delta} residual={residual}"
            ));
        }
        expanded.save(dir.join(format!("{id}-open.png")))?;
        after.save(dir.join(format!("{id}-closed.png")))?;
        rows.push(serde_json::json!({"id":id,"opened":visible,"returned":returned,"close":close,"passed":ok}));
        index.push_str(&format!(
            "| {} | [展开]({id}-open.png) | {close} | [关闭后]({id}-closed.png) |\n",
            entry.title
        ));
        println!("EXPANDED {id} ok={ok} delta={delta} residual={residual}");
    }
    std::fs::write(dir.join("README.md"), index)?;
    std::fs::write(dir.join("report.json"), serde_json::to_vec_pretty(&rows)?)?;
    ensure!(failures.is_empty(), "{}", failures.join("\n"));
    println!("EXPANDED {} passed", rows.len());
    Ok(())
}
