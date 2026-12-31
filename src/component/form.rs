//! Labels and form layout, with application-owned values and validation.
use super::*;
use crate::design;
use crate::theme;
use gpui_kit::component::{form as kit_form, label as kit_label};

/// A Kit field with an accessible group and live validation feedback.
/// Use a plain label or give custom label views their own accessible names.
#[derive(IntoElement)]
pub struct FormField {
    field: kit_form::Field,
    body: FieldControls,
}

impl Default for FormField {
    fn default() -> Self {
        Self::new()
    }
}

impl FormField {
    pub fn new() -> Self {
        Self {
            field: kit_form::Field::new(),
            body: FieldControls::default(),
        }
    }

    pub fn label(mut self, label: impl Into<kit_form::FieldBuilder>) -> Self {
        let label = label.into();
        self.body.name = match &label {
            kit_form::FieldBuilder::String(text) => Some(text.clone()),
            _ => None,
        };
        self.field = self.field.label(label);
        self
    }

    pub fn label_fn<F, E>(mut self, label: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.body.name = None;
        self.field = self.field.label_fn(label);
        self
    }

    pub fn description_fn<F, E>(mut self, description: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        self.field = self.field.description_fn(description);
        self
    }

    /// Sets the visual marker and its spoken equivalent. Validation belongs to the host.
    pub fn required(mut self, value: bool) -> Self {
        self.body.required = value;
        self.field = self.field.required(value);
        self
    }

    /// A nonempty error replaces the hint and is announced as a status.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        let error = error.into();
        self.body.error = (!error.trim().is_empty()).then_some(error);
        self
    }

    kit_options!(field; label_indent(indent: bool), description(description: impl Into<kit_form::FieldBuilder>),
        visible(visible: bool), col_span(col_span: u16), col_start(col_start: i16), col_end(col_end: i16));

    pub fn items_start(mut self) -> Self {
        self.field = self.field.items_start();
        self
    }
    pub fn items_center(mut self) -> Self {
        self.field = self.field.items_center();
        self
    }
    pub fn items_end(mut self) -> Self {
        self.field = self.field.items_end();
        self
    }
}

impl Styled for FormField {
    fn style(&mut self) -> &mut StyleRefinement {
        self.field.style()
    }
}

impl ParentElement for FormField {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.body.controls.extend(children);
    }
}

impl From<FormField> for kit_form::Field {
    fn from(field: FormField) -> Self {
        let mut inner = field.field;
        if let Some(error) = &field.body.error {
            inner = inner.error(error.clone());
        }
        inner.child(field.body)
    }
}

impl RenderOnce for FormField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        kit_form::Field::from(self)
    }
}

#[derive(Default, IntoElement)]
struct FieldControls {
    name: Option<SharedString>,
    required: bool,
    error: Option<SharedString>,
    controls: Vec<AnyElement>,
}

impl RenderOnce for FieldControls {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        let group = div()
            .id("field-controls")
            .w_full()
            .min_w_0()
            .children(self.controls);
        if !w.is_a11y_active() {
            return group.into_any_element();
        }
        let labels = crate::i18n::labels();
        group
            .relative()
            .role(Role::Group)
            .when_some(self.name, |d, name| d.aria_label(name))
            .when(self.required, |d| d.aria_description(labels.required))
            .when_some(self.error, |d, error| {
                d.child(
                    LiveRegion::new("field-error", error)
                        .absolute()
                        .size(px(1.))
                        .overflow_hidden()
                        .text_color(transparent_black()),
                )
            })
            .into_any_element()
    }
}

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
    pub fn children(
        mut self,
        fields: impl IntoIterator<Item = impl Into<kit_form::Field>>,
    ) -> Self {
        self.inner = self.inner.children(fields.into_iter().map(Into::into));
        self
    }
    pub fn columns(mut self, count: usize) -> Self {
        self.inner = self.inner.columns(count.clamp(1, u16::MAX as usize));
        self
    }
    pub fn child(mut self, field: impl Into<kit_form::Field>) -> Self {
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
