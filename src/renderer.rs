//! Composition and input integration for GPUI Kit.
mod graphics;
mod platform;
pub use graphics::{Adapter, Graphics, active_adapter, adapters};
#[cfg(windows)]
pub(crate) mod d3d11;
mod zoom;
use gpui_kit::{Div, IntoElement, Stateful, Styled};
pub use platform::application;
#[cfg(feature = "ui-tests")]
pub use zoom::projected_quads;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Capabilities {
    pub surface_zoom: bool,
    pub spring_scroll: bool,
    pub adapter_selection: bool,
    pub window_transitions: bool,
}

pub const fn capabilities() -> Capabilities {
    Capabilities {
        surface_zoom: true,
        spring_scroll: true,
        adapter_selection: cfg!(windows),
        window_transitions: cfg!(windows),
    }
}

pub(crate) fn transform(surface: Stateful<Div>, scale: f32, opacity: f32) -> impl IntoElement {
    zoom::Surface {
        face: surface.opacity(opacity),
        scale,
    }
}

/// Wrap the inner child of a tracked vertical overflow container. Inner
/// scrollables get first refusal. Precision trackpads keep native momentum.
pub fn scroll_body(
    id: &'static str,
    handle: &gpui_kit::ScrollHandle,
    body: Div,
) -> impl gpui_kit::IntoElement {
    ScrollBody {
        id,
        handle: handle.clone(),
        body,
    }
}

#[derive(gpui_kit::IntoElement)]
struct ScrollBody {
    id: &'static str,
    handle: gpui_kit::ScrollHandle,
    body: Div,
}

impl gpui_kit::RenderOnce for ScrollBody {
    fn render(self, w: &mut gpui_kit::Window, cx: &mut gpui_kit::App) -> impl IntoElement {
        use gpui_kit::{Axis, ElementId, InteractiveElement};
        let handle = self.handle;
        let spring = w
            .use_keyed_state((ElementId::from(self.id), "wheel"), cx, |_, _| {
                crate::wheel::Spring::default()
            })
            .read(cx)
            .clone();
        let owner = w.current_view();
        self.body.on_scroll(move |event, w, cx| {
            spring.wheel(&handle, Axis::Vertical, event, owner, w, cx)
        })
    }
}
