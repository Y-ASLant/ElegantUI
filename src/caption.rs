// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! The title row's end: 46 px native hit targets spanning the full
//! title bar height, aligned with the adjacent search field and actions,
//! with the client area on the left reserved for application controls.
//!
//! Minimize, maximize and close are native caption areas
//! (`WindowControlArea`): Windows hit-tests them as its own buttons, so the
//! maximize button keeps its snap layouts flyout, and their clicks go
//! through the platform window rather than through GPUI. Keeping on top is
//! an ordinary control of the client area.
use super::*;
use crate::design::title_bar;
use gpui_kit::component::{ActiveTheme, GlobalState, Icon, IconName, Sizable};

/// A caption's fill under the pointer and pressed, and its glyph then.
type Colors = (Hsla, Hsla, Hsla);

fn plain(cx: &App) -> Colors {
    let theme = cx.theme();
    (
        theme.secondary_hover,
        theme.secondary_active,
        theme.secondary_foreground,
    )
}

fn caption_button(
    id: &'static str,
    area: WindowControlArea,
    glyph: IconName,
    (hover, press, hover_ink): Colors,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(move || format!("caption-{id}"))
        .relative()
        .flex_shrink_0()
        .w(title_bar::BUTTON_WIDTH)
        .h_full()
        .window_control_area(area)
        .flex()
        .items_center()
        .justify_center()
        .text_color(cx.theme().foreground)
        .hover(move |s| s.bg(hover).text_color(hover_ink))
        .active(move |s| s.bg(press).text_color(hover_ink))
        .child(Icon::new(glyph).small())
}

fn minimize(cx: &App) -> Stateful<Div> {
    caption_button(
        "minimize",
        WindowControlArea::Min,
        IconName::WindowMinimize,
        plain(cx),
        cx,
    )
}

fn close(cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    caption_button(
        "close",
        WindowControlArea::Close,
        IconName::WindowClose,
        (theme.danger, theme.danger_active, theme.danger_foreground),
        cx,
    )
}

/// Minimize, maximize (restore while maximized) and close, for every window
/// that draws its own title. Their colours are the component library's
/// caption roles: the secondary fill, and Windows red under a white glyph
/// for close.
pub fn window_buttons(window: &Window, cx: &App) -> [Stateful<Div>; 3] {
    let (size, glyph) = if window.is_maximized() {
        ("restore", IconName::WindowRestore)
    } else {
        ("maximize", IconName::WindowMaximize)
    };
    [
        minimize(cx),
        caption_button(size, WindowControlArea::Max, glyph, plain(cx), cx),
        close(cx),
    ]
}

/// A press on `row` moves the window; it never starts a text selection. A
/// press on the caption arrives through the hit test, and the move loop
/// swallows its release, so a selection started by it would follow the
/// pointer afterwards.
pub fn drags_window(row: Stateful<Div>) -> Stateful<Div> {
    row.on_mouse_down(MouseButton::Left, |_, _, cx| {
        GlobalState::suppress_text_selection(cx)
    })
}

fn row(content: impl IntoElement, height: Pixels) -> Stateful<Div> {
    drags_window(div().id("elegant-caption"))
        .h(height)
        .flex_shrink_0()
        .flex()
        .child(
            div()
                .h_full()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .window_control_area(WindowControlArea::Drag)
                .child(content),
        )
}

/// Use with GPUI Kit TitleBar::window_options on Windows.
pub fn title_row(content: impl IntoElement, window: &Window, cx: &App) -> Stateful<Div> {
    window_row(content, title_bar::HEIGHT, true, window, cx)
}

pub(crate) fn window_row(
    content: impl IntoElement,
    height: Pixels,
    show_maximize: bool,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    // Paint native hitboxes in the same pass as the title, below sheets.
    if show_maximize {
        row(content, height).when(cfg!(windows), |d| d.children(window_buttons(window, cx)))
    } else {
        compact_title_row(content, cx).h(height)
    }
}

/// A shorter title row for fixed-size utility windows with no maximize action.
/// Use with a non-resizable, minimizable window and the Kit title bar options.
pub fn compact_title_row(content: impl IntoElement, cx: &App) -> Stateful<Div> {
    row(content, title_bar::COMPACT_HEIGHT)
        .when(cfg!(windows), |d| d.child(minimize(cx)).child(close(cx)))
}
