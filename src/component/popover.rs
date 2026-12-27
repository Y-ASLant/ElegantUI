use super::*;
use crate::design;
use crate::i18n::labels;
pub use base::PopoverState;

/// Anchored, non-modal content. GPUI Base manages focus, outside clicks,
/// viewport fitting, nested popups and Escape.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    label: SharedString,
    glyph: Option<SharedString>,
    width: Pixels,
    anchor: Anchor,
    open: Option<bool>,
    change: Option<Callback<bool>>,
    content: Option<Content>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
type Content =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: labels().more.into(),
            glyph: None,
            width: px(256.),
            anchor: Anchor::TopLeft,
            open: None,
            change: None,
            content: None,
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
            return trigger.into_any_element();
        }
        base::Popover::new(id.clone())
            .anchor(self.anchor)
            .offset(px(4.))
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
        .bg(widgets::solid(p.flyout))
        .border_1()
        .border_color(p.stroke_strong)
        .rounded(design::radius::surface())
        .shadow(widgets::flyout_shadow(p.dark))
        .text_size(design::typography::body())
        .text_color(p.ink)
        .line_height(theme::line_height())
}
