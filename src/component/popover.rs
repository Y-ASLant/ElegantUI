use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
pub use base::PopoverState;

/// Anchored, non-modal content. GPUI Base manages focus, outside clicks,
/// viewport fitting, nested popups and Escape.
#[derive(IntoElement)]
pub struct Popover {
    custom: Option<Trigger>,
    style: Option<StyleRefinement>,
    arrow: bool,
    appearance: bool,
    id: ElementId,
    label: SharedString,
    glyph: Option<SharedString>,
    width: Pixels,
    anchor: Anchor,
    offset: Pixels,
    boundary: Option<Bounds<Pixels>>,
    button: MouseButton,
    focus: Option<FocusHandle>,
    default_open: bool,
    overlay_closable: bool,
    open: Option<bool>,
    change: Option<Callback<bool>>,
    content: Option<Content>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
type Trigger = Box<dyn FnOnce(Option<popover::Popover>) -> AnyElement>;
type Content =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

impl Popover {
    pub fn trigger<T: Selectable + Disableable + IntoElement + 'static>(
        mut self,
        trigger: T,
    ) -> Self {
        self.custom = Some(Box::new(move |popup| match popup {
            Some(popup) => popup.trigger(trigger).into_any_element(),
            None => trigger.disabled(true).into_any_element(),
        }));
        self
    }
    pub fn trigger_style(mut self, style: StyleRefinement) -> Self {
        self.style = Some(style);
        self
    }
    pub fn arrow(mut self, enabled: bool) -> Self {
        self.arrow = enabled;
        self
    }
    pub fn appearance(mut self, visible: bool) -> Self {
        self.appearance = visible;
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: labels().more.into(),
            glyph: None,
            width: px(256.),
            anchor: Anchor::TopLeft,
            offset: px(4.),
            boundary: None,
            button: MouseButton::Left,
            focus: None,
            default_open: false,
            overlay_closable: true,
            open: None,
            change: None,
            content: None,
            custom: None,
            style: None,
            arrow: false,
            appearance: true,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }
    /// Constrain placement to this rectangle in window coordinates.
    pub fn boundary(mut self, boundary: Bounds<Pixels>) -> Self {
        self.boundary = Some(boundary);
        self
    }
    pub fn mouse_button(mut self, button: MouseButton) -> Self {
        self.button = button;
        self
    }
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
    /// Initial visibility for an uncontrolled popover. An explicit open value wins.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    /// Compatibility spelling of [Self::on_change].
    pub fn on_open_change(self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }
    /// Reports a request to open or close this popover.
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    /// Lazily build the content only while visible. Use state.dismiss(w,cx) to close.
    pub fn content<E: IntoElement>(
        mut self,
        render: impl FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |s, w, cx| {
            render(s, w, cx).into_any_element()
        }));
        self
    }
    pub fn child(self, child: impl IntoElement + 'static) -> Self {
        self.content(move |_, _, _| child)
    }
}
impl RenderOnce for Popover {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let id = self.id;
        let trigger = Button::new((id.clone(), "trigger"))
            .label(self.label)
            .when_some(self.glyph, |b, g| b.icon(g))
            .with_size(self.size)
            .disabled(self.disabled)
            .trigger(w, cx);
        if self.disabled {
            return match self.custom {
                Some(draw) => draw(None),
                None => trigger.into_any_element(),
            };
        }
        if self.custom.is_some() || self.arrow || self.style.is_some() || !self.appearance {
            // Kit resolves arrow geometry against the final, clamped surface.
            // The content slot belongs to this RenderOnce pass only.
            let popup = popover::Popover::new(id)
                .anchor(self.anchor)
                .w(self
                    .width
                    .min(w.viewport_size().width - px(16.))
                    .max(px(1.)))
                .offset(self.offset)
                .mouse_button(self.button)
                .default_open(self.default_open)
                .overlay_closable(self.overlay_closable)
                .arrow(self.arrow)
                .appearance(self.appearance)
                .when_some(self.style, |d, style| d.trigger_style(style))
                .when_some(self.boundary, |d, b| d.boundary(b))
                .when_some(self.focus, |d, focus| d.track_focus(&focus))
                .when_some(self.open, |d, open| d.open(open))
                .when_some(self.change, |d, f| {
                    d.on_open_change(move |open, w, cx| f(open, w, cx))
                })
                .when_some(self.content, |d, render| {
                    let render = std::cell::RefCell::new(Some(render));
                    d.content(move |state, w, cx| {
                        div().children(render.borrow_mut().take().map(|f| f(state, w, cx)))
                    })
                });
            return match self.custom {
                Some(draw) => draw(Some(popup)),
                None => popup.trigger(trigger).into_any_element(),
            };
        }
        base::Popover::new(id.clone())
            .anchor(self.anchor)
            .offset(self.offset)
            .mouse_button(self.button)
            .default_open(self.default_open)
            .overlay_closable(self.overlay_closable)
            .when_some(self.boundary, |d, boundary| d.boundary(boundary))
            .when_some(self.focus, |d, focus| d.track_focus(&focus))
            .when_some(self.open, |d, open| d.open(open))
            .when_some(self.change, |d, f| {
                d.on_open_change(move |open, w, cx| f(open, w, cx))
            })
            .trigger_with(move |open, _, _| {
                trigger
                    .aria_expanded(open)
                    .when(open, |d| d.bg(p.control_hover))
                    .into_any_element()
            })
            .content(move |state, w, cx| {
                let frame = surface(self.width, p, w)
                    .children(self.content.map(|render| render(state, w, cx)));
                super::reveal(id, frame, w, cx)
            })
            .into_any_element()
    }
}

pub(super) fn surface(width: Pixels, p: Palette, w: &Window) -> Stateful<Div> {
    div()
        .id("popover-content")
        .debug_selector(|| "popover-content".into())
        .relative()
        .occlude()
        .w(width.min(w.viewport_size().width - px(16.)).max(px(1.)))
        .max_h((w.viewport_size().height - px(24.)).max(px(1.)))
        .overflow_y_scroll()
        .p(design::space::CONTROL)
        .bg(widgets::flyout_background(p.flyout))
        .border_1()
        .border_color(p.stroke_strong)
        .rounded(design::radius::surface())
        .shadow(widgets::flyout_shadow(p.dark))
        .text_size(design::typography::body())
        .text_color(p.ink)
        .line_height(theme::line_height())
}
