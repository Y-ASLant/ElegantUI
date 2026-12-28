//! Labels and form layout, with application-owned values and validation.
use super::*;
use crate::design;
use crate::theme;
use gpui_kit::component::{form as kit_form, label as kit_label};
pub use kit_form::Field as FormField;
type Submit = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Label {
    id: Option<ElementId>,
    masked: bool,
    highlights: Option<kit_label::HighlightsMatch>,
    text: SharedString,
    secondary: Option<SharedString>,
    target: Option<FocusHandle>,
    required: bool,
    selectable: bool,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl Label {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            masked: false,
            highlights: None,
            text: text.into(),
            secondary: None,
            target: None,
            required: false,
            selectable: false,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn secondary(mut self, value: impl Into<SharedString>) -> Self {
        self.secondary = Some(value.into());
        self
    }
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }
    pub fn highlights(mut self, query: impl Into<kit_label::HighlightsMatch>) -> Self {
        self.highlights = Some(query.into());
        self
    }
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }
    /// Forward activation to the associated control without adding another tab stop.
    pub fn for_control(mut self, handle: &FocusHandle) -> Self {
        self.target = Some(handle.clone());
        self
    }
}
impl RenderOnce for Label {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        // Only labels that forward clicks are interactive. Selectable text
        // keeps its native selection cursor and the form's tab order.
        let clickable = self.target.is_some() && !self.disabled && !self.selectable;
        let id = self
            .id
            .unwrap_or_else(|| ElementId::from(self.text.clone()));
        let response = action::Response::sample(&id, !clickable, w, cx);
        let ink = theme::mix(p.ink, p.accent, (0.7 * response.hover).max(response.press));
        let font = design::typography::control_label(self.size);
        let label =
            if self.selectable && !self.disabled && !self.masked && self.highlights.is_none() {
                let text = match &self.secondary {
                    Some(secondary) => format!("{} {secondary}", self.text).into(),
                    None => self.text.clone(),
                };
                div()
                    .text_size(font)
                    .text_color(p.ink)
                    .line_height(theme::line_height())
                    .child(base::SelectableText::new("label-text", text))
                    .into_any_element()
            } else {
                kit_label::Label::new(self.text)
                    .masked(self.masked)
                    .selectable(self.selectable && !self.disabled && !self.masked)
                    .when_some(self.highlights.filter(|_| !self.masked), |l, matches| {
                        l.highlights(matches)
                    })
                    .text_size(font)
                    .text_color(ink)
                    .line_height(theme::line_height())
                    .when_some(self.secondary, |l, text| l.secondary(text))
                    .into_any_element()
            };
        response
            .bind(div().id(id))
            .when(clickable, |d| d.cursor_pointer())
            .flex()
            .items_center()
            .gap(design::space::scaled(design::space::COMPACT))
            .min_w_0()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .when_some(self.target.filter(|_| !self.disabled), |d, handle| {
                d.on_click(move |_, w, cx| handle.focus(w, cx))
            })
            .child(label)
            .when(self.required, |d| {
                d.child(div().text_size(font).text_color(p.danger).child("*"))
            })
    }
}

/// A grid of GPUI Kit fields. Set validation errors on each FormField in the owner.
#[derive(IntoElement)]
pub struct Form {
    label_size: Option<Rems>,
    id: ElementId,
    inner: kit_form::Form,
    submit: Option<(SharedString, Submit)>,
    footer: Option<AnyElement>,
    pub(super) size: ControlSize,
}
impl Form {
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id).label_layout(Axis::Vertical)
    }
    pub fn layout(self, layout: Axis) -> Self {
        self.label_layout(layout)
    }
    pub fn label_text_size(mut self, size: Rems) -> Self {
        self.label_size = Some(size);
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            inner: kit_form::Form::new(),
            label_size: None,
            submit: None,
            footer: None,
            size: ControlSize::Medium,
        }
    }
    pub fn horizontal(mut self, label_width: Pixels) -> Self {
        self.inner = self
            .inner
            .label_layout(Axis::Horizontal)
            .label_width(label_width);
        self
    }
    pub fn label_layout(mut self, axis: Axis) -> Self {
        self.inner = self.inner.label_layout(axis);
        self
    }
    pub fn label_width(mut self, width: Pixels) -> Self {
        self.inner = self.inner.label_width(width);
        self
    }
    pub fn children(mut self, fields: impl IntoIterator<Item = FormField>) -> Self {
        self.inner = self.inner.children(fields);
        self
    }
    pub fn columns(mut self, count: usize) -> Self {
        self.inner = self.inner.columns(count.clamp(1, u16::MAX as usize));
        self
    }
    pub fn child(mut self, field: FormField) -> Self {
        self.inner = self.inner.child(field);
        self
    }
    pub fn field(self, label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        self.child(FormField::new().label(label.into()).child(control))
    }
    pub fn footer(mut self, view: impl IntoElement) -> Self {
        self.footer = Some(view.into_any_element());
        self
    }
    /// Add a primary button. Enter submits unless claimed by a child control.
    pub fn on_submit(
        mut self,
        label: impl Into<SharedString>,
        submit: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.submit = Some((label.into(), Rc::new(submit)));
        self
    }
}
impl RenderOnce for Form {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let mut form = self
            .inner
            .with_size(self.size)
            .label_text_size(self.label_size.unwrap_or_else(|| {
                rems(f32::from(design::typography::body()) / f32::from(w.rem_size()))
            }))
            .text_color(p.ink)
            .text_size(design::typography::body())
            .line_height(theme::line_height());
        let mut root = div().id(self.id).role(Role::Form).w_full();
        if self.footer.is_some() || self.submit.is_some() {
            let mut actions = div()
                .w_full()
                .flex()
                .items_center()
                .justify_end()
                .gap(design::space::scaled(design::space::RELATED))
                .children(self.footer);
            if let Some((label, submit)) = self.submit {
                let press = submit.clone();
                actions = actions.child(
                    Button::new("submit")
                        .label(label)
                        .variant(Tone::Accent)
                        .with_size(self.size)
                        .on_click(move |_, w, cx| press(w, cx)),
                );
                root = root.on_key_down(move |event, w, cx| {
                    if event.keystroke.key == "enter"
                        && !event.keystroke.modifiers.modified()
                        && !event.is_held
                        && !w.default_prevented()
                    {
                        submit(w, cx);
                        cx.stop_propagation();
                    }
                });
            }
            form = form.footer(actions);
        }
        root.child(form)
    }
}
