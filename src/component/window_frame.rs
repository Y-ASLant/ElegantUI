//! Fluent window layouts. The host owns the preferences and the native window.
use super::*;
use crate::theme;
use crate::{caption, design::title_bar};
use serde::{Deserialize, Serialize};

/// A visual preset, independent of the platform backdrop and resize policy.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowStyle {
    /// Individual cards sit directly on the window, inside the preset gutters.
    #[default]
    #[serde(alias = "compact", alias = "fullHeightSidebar", alias = "tabbed")]
    Card,
    /// A distinct caption surface above the workspace.
    Separated,
    /// A continuous surface with no default dividers or content inset.
    #[serde(alias = "immersive")]
    Integrated,
}

impl WindowStyle {
    pub const ALL: [Self; 3] = [Self::Card, Self::Separated, Self::Integrated];
}

/// Presentation of the draggable row, independent of its height and divider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TitleBarStyle {
    #[serde(alias = "tabbed")]
    Integrated,
    Separated,
}

/// Placement of the optional navigation slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowSidebar {
    #[serde(alias = "fullHeight")]
    Inline,
    Floating,
}

/// Surface behind the workspace. Card supplies default insets and a border.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WindowContent {
    Plain,
    Layer,
    Card,
}

/// Per-window preferences. An absent override follows the selected preset.
/// Heights are logical pixels. Platform scaling is applied by GPUI.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WindowChrome {
    pub style: WindowStyle,
    pub title_bar_height: Option<u8>,
    pub divider: Option<bool>,
    pub sidebar_border: Option<bool>,
    pub title_bar: Option<TitleBarStyle>,
    pub sidebar: Option<WindowSidebar>,
    pub sidebar_collapsed: bool,
    pub content: Option<WindowContent>,
    pub content_margin: Option<u8>,
    pub content_radius: Option<u8>,
    pub content_border: Option<bool>,
}

impl From<WindowStyle> for WindowChrome {
    fn from(style: WindowStyle) -> Self {
        Self {
            style,
            ..Self::default()
        }
    }
}

impl WindowChrome {
    pub fn title_bar_style(self) -> TitleBarStyle {
        self.title_bar.unwrap_or(match self.style {
            WindowStyle::Separated => TitleBarStyle::Separated,
            WindowStyle::Card | WindowStyle::Integrated => TitleBarStyle::Integrated,
        })
    }

    pub fn sidebar_style(self) -> WindowSidebar {
        self.sidebar.unwrap_or(WindowSidebar::Inline)
    }

    pub fn content_style(self) -> WindowContent {
        self.content.unwrap_or(match self.style {
            WindowStyle::Card | WindowStyle::Integrated => WindowContent::Plain,
            WindowStyle::Separated => WindowContent::Layer,
        })
    }

    pub fn height(self) -> Pixels {
        match self.title_bar_height {
            Some(value) => {
                px(f32::from(value)).clamp(title_bar::COMPACT_HEIGHT, title_bar::MAX_HEIGHT)
            }
            None => title_bar::HEIGHT,
        }
    }

    /// Space available for a search field or an action in the caption.
    pub fn control_height(self) -> Pixels {
        (self.height() - px(8.)).min(title_bar::CONTROL_HEIGHT)
    }

    pub fn has_divider(self) -> bool {
        self.divider
            .unwrap_or(self.title_bar_style() == TitleBarStyle::Separated)
    }

    pub fn has_sidebar_border(self) -> bool {
        self.sidebar_border
            .unwrap_or_else(|| match self.sidebar_style() {
                WindowSidebar::Inline => self.style == WindowStyle::Separated,
                WindowSidebar::Floating => self.has_content_border(),
            })
    }

    pub fn has_content_border(self) -> bool {
        self.content_border
            .unwrap_or(self.content_style() == WindowContent::Card)
    }

    fn inset_workspace(self) -> bool {
        (self.content.is_none() && self.style == WindowStyle::Card)
            || self.content_style() == WindowContent::Card
            || self.sidebar_style() == WindowSidebar::Floating
    }

    /// Cards and floating navigation share one gutter on the sides and bottom.
    /// An explicit margin applies to all four edges, including below the caption.
    pub fn margin(self) -> Pixels {
        if self.content_margin.is_none() && self.inset_workspace() {
            title_bar::CARD_INSET
        } else {
            self.top_margin()
        }
    }

    /// Distance from the caption to the workspace and any floating navigation.
    pub fn top_margin(self) -> Pixels {
        px(f32::from(self.content_margin.unwrap_or_default().min(24)))
    }

    pub fn radius(self) -> Pixels {
        match self.content_radius {
            Some(value) => px(value.min(24) as f32),
            None if self.inset_workspace() => crate::design::radius::surface(),
            None => px(0.),
        }
    }

    /// Layout space reserved for the content border, including shared edges.
    pub fn content_border_width(self) -> Pixels {
        if self.has_content_border() {
            crate::design::space::HAIRLINE
        } else {
            px(0.)
        }
    }

    /// Horizontal inset on each side of the content slot including the border.
    pub fn content_inset(self) -> Pixels {
        self.margin() + self.content_border_width()
    }

    /// Width occupied by a navigation slot, including any floating margins.
    pub fn sidebar_extent(self, width: Pixels) -> Pixels {
        if self.sidebar_collapsed || width <= px(0.) {
            return px(0.);
        }
        match self.sidebar_style() {
            WindowSidebar::Inline => width,
            // The content's leading margin supplies the inter-panel gap.
            WindowSidebar::Floating => width + self.margin(),
        }
    }

    /// The space available inside the content slot, for virtualized layouts.
    pub fn content_size(self, window: Size<Pixels>, sidebar_width: Pixels) -> Size<Pixels> {
        let horizontal = self.content_inset() * 2.;
        let vertical = self.top_margin() + self.margin() + self.content_border_width() * 2.;
        size(
            (window.width - self.sidebar_extent(sidebar_width) - horizontal).max(px(0.)),
            (window.height - self.height() - vertical).max(px(0.)),
        )
    }
}

/// A full-window layout with a draggable caption, optional sidebar and content.
/// Use a transparent native title bar on Windows. The app provides the controls.
///
/// ```
/// use elegant_ui::prelude::*;
///
/// let chrome = WindowChrome {
///     style: WindowStyle::Card,
///     title_bar_height: Some(44),
///     divider: Some(false),
///     ..WindowChrome::default()
/// };
/// let frame = WindowFrame::new("workspace")
///     .chrome(chrome)
///     .title_bar(div().px_4().child("Workspace"))
///     .sidebar(div().w(px(200.)).child("Projects"))
///     .content(div().p_4().child("Recent documents"));
/// ```
#[derive(IntoElement)]
pub struct WindowFrame {
    id: ElementId,
    chrome: WindowChrome,
    title: Option<AnyElement>,
    actions: Option<AnyElement>,
    sidebar: Option<AnyElement>,
    content: Option<AnyElement>,
    show_maximize: bool,
}

impl WindowFrame {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            chrome: WindowChrome::default(),
            title: None,
            actions: None,
            sidebar: None,
            content: None,
            show_maximize: true,
        }
    }

    pub fn chrome(mut self, chrome: impl Into<WindowChrome>) -> Self {
        self.chrome = chrome.into();
        self
    }

    pub fn title_bar(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Persistent commands immediately before the native window buttons.
    pub fn title_bar_actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Hide the maximize button for fixed-size Windows utility windows.
    /// The host still sets the actual native resize policy in WindowOptions.
    pub fn show_maximize(mut self, show: bool) -> Self {
        self.show_maximize = show;
        self
    }
}

impl RenderOnce for WindowFrame {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::for_surface(w, cx, theme::MaterialLayer::Frame);
        let chrome = self.chrome;
        let style = theme::ThemeStyle::current();
        let contrast = style.high_contrast;
        let acrylic = theme::uses_acrylic(w, cx);
        let command_fill = if theme::has_material(w, cx)
            && style.effective_material() == theme::Material::MicaAlt
        {
            p.layer_strong
        } else {
            p.layer
        };
        let stroke = if contrast { p.stroke_strong } else { p.stroke };
        let row = div()
            .size_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .children(self.title)
            .child(div().flex_1())
            .when_some(self.actions, |d, actions| {
                d.child(div().flex_shrink_0().occlude().child(actions))
            });
        let title = caption::window_row(row, chrome.height(), self.show_maximize, w, cx)
            .debug_selector(|| "window-caption".into())
            .relative()
            .when(
                acrylic || chrome.title_bar_style() == TitleBarStyle::Separated,
                |d| d.bg(command_fill),
            )
            // Lines overlay the surface, so toggling them never shifts hit targets.
            .when(chrome.has_divider(), |d| {
                d.child(
                    div()
                        .debug_selector(|| "window-divider".into())
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(1.))
                        .bg(stroke),
                )
            });

        let floating = chrome.sidebar_style() == WindowSidebar::Floating;
        let sidebar = self.sidebar.filter(|_| !chrome.sidebar_collapsed);
        let shared_top = chrome.has_divider() && chrome.top_margin() == px(0.);
        let shared_left =
            sidebar.is_some() && chrome.has_sidebar_border() && chrome.margin() == px(0.);
        let main = div()
            .debug_selector(|| "window-content".into())
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .mx(chrome.margin())
            .mb(chrome.margin())
            .mt(chrome.top_margin())
            .rounded(chrome.radius())
            .when(chrome.content_style() == WindowContent::Layer, |d| {
                d.bg(p.layer)
            })
            .when(chrome.content_style() == WindowContent::Card, |d| {
                d.bg(Palette::for_surface(w, cx, theme::MaterialLayer::Card).layer)
            })
            .when(chrome.has_content_border(), |d| {
                // Keep geometry stable when the neighbouring region owns a shared line.
                let edge = chrome.content_border_width();
                d.border(edge)
                    .border_color(stroke)
                    .when(shared_top, |d| d.border_t(px(0.)).pt(edge))
                    .when(shared_left, |d| d.border_l(px(0.)).pl(edge))
            })
            .children(self.content);

        let sidebar = sidebar.map(|slot| {
            div()
                .debug_selector(|| "window-sidebar".into())
                .relative()
                .flex()
                .flex_shrink_0()
                .min_h_0()
                .when(acrylic && !floating, |d| d.bg(command_fill))
                .when(floating, |d| {
                    d.mt(chrome.top_margin())
                        .mb(chrome.margin())
                        .ml(chrome.margin())
                        .rounded(chrome.radius())
                        .bg(command_fill)
                })
                .child(slot)
                .when(chrome.has_sidebar_border(), |d| {
                    let border = div()
                        .debug_selector(|| "window-sidebar-border".into())
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0();
                    d.child(if floating {
                        border
                            .left_0()
                            .rounded(chrome.radius())
                            .border_1()
                            .when(shared_top, |d| d.border_t(px(0.)))
                            .border_color(stroke)
                    } else {
                        border.w(px(1.)).bg(stroke)
                    })
                })
        });
        div()
            .id(self.id)
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::window_fill(w, cx))
            .child(title)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .children(sidebar)
                    .child(main),
            )
    }
}
