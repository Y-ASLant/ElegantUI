//! Property editors with stable keys and host-owned values.
use super::*;
use crate::design;

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Toggle(bool),
    Text(SharedString),
    Choice {
        value: SharedString,
        choices: Vec<SharedString>,
    },
    ReadOnly(SharedString),
}
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Property {
    pub key: SharedString,
    pub label: SharedString,
    pub value: PropertyValue,
}
impl Property {
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: PropertyValue,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            value,
        }
    }
}

#[derive(IntoElement)]
pub struct PropertyGrid {
    id: ElementId,
    groups: Vec<(SharedString, SharedString, Vec<Property>)>,
    change: Option<Callback<Property>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl PropertyGrid {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            groups: vec![],
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    /// Group a fixed set of fields. The smallest field key anchors the group
    /// across label changes and reordering. Use `group_with_id` for dynamic sets.
    pub fn group(
        self,
        label: impl Into<SharedString>,
        rows: impl IntoIterator<Item = Property>,
    ) -> Self {
        let rows: Vec<_> = rows.into_iter().collect();
        let Some(key) = rows.iter().map(|row| &row.key).min().cloned() else {
            return self;
        };
        self.group_with_id(key, label, rows)
    }

    /// Keep expansion and editor state tied to a stable, grid-local group key.
    pub fn group_with_id(
        mut self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        rows: impl IntoIterator<Item = Property>,
    ) -> Self {
        self.groups
            .push((key.into(), label.into(), rows.into_iter().collect()));
        self
    }
    pub fn on_change(mut self, f: impl Fn(&Property, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    fn row(
        &self,
        group: &ElementId,
        item: &Property,
        w: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let p = Palette::current(cx);
        let key = item.key.clone();
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let field = item.clone();
        let callback = self.change.clone();
        let emit = move |v: PropertyValue, w: &mut Window, cx: &mut App| {
            if let Some(f) = &callback {
                f(
                    &Property {
                        value: v,
                        ..field.clone()
                    },
                    w,
                    cx,
                );
            }
        };
        let editor = match &item.value {
            PropertyValue::Toggle(value) => Switch::new("property-toggle")
                .label(item.label.clone())
                .checked(*value)
                .with_size(self.size)
                .disabled(self.disabled)
                .on_change(move |v, w, cx| emit(PropertyValue::Toggle(*v), w, cx))
                .into_any_element(),
            PropertyValue::Text(value) => {
                let input = w.use_keyed_state((group.clone(), key.clone()), cx, |w, cx| {
                    InputState::new(w, cx).default_value(value.clone())
                });
                if input.read(cx).value() != *value
                    && !input.read(cx).focus_handle(cx).is_focused(w)
                {
                    input.update(cx, |s, cx| s.set_value(value.clone(), w, cx));
                }
                TextField::new(&input)
                    .label(item.label.clone())
                    .disabled(self.disabled)
                    .with_size(self.size)
                    .on_change(move |v, w, cx| emit(PropertyValue::Text(v.clone()), w, cx))
                    .into_any_element()
            }
            PropertyValue::Choice { value, choices } => {
                let options = choices.clone();
                Select::new("property-choice")
                    .label(item.label.clone())
                    .items(choices.iter().cloned())
                    .selected(value.clone())
                    .with_size(self.size)
                    .disabled(self.disabled)
                    .on_change(move |v, w, cx| {
                        emit(
                            PropertyValue::Choice {
                                value: v.clone(),
                                choices: options.clone(),
                            },
                            w,
                            cx,
                        )
                    })
                    .into_any_element()
            }
            PropertyValue::ReadOnly(text) => div()
                .truncate()
                .text_color(p.muted)
                .child(text.clone())
                .into_any_element(),
        };
        div()
            .id(key.clone())
            .debug_selector(move || format!("property-{key}"))
            .flex()
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .w_full()
            .min_h(height(self.size) + design::space::scaled(design::space::ICON_TEXT))
            .gap(design::space::scaled(design::space::RELATED))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(item.label.clone()),
            )
            .child(
                div()
                    .max_w(relative(0.62))
                    .w(design::enlarged(design::layout::PROPERTY_EDITOR))
                    .flex()
                    .when(!rtl, |d| d.justify_end())
                    .child(editor),
            )
    }
}
impl RenderOnce for PropertyGrid {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .gap(design::space::scaled(design::space::COMPACT))
            .text_size(design::typography::body());
        for (key, label, fields) in &self.groups {
            let id = ElementId::from((self.id.clone(), key.clone()));
            let opened = w.use_keyed_state((id.clone(), "expanded"), cx, |_, _| true);
            let body = div()
                .debug_selector({
                    let key = key.clone();
                    move || format!("properties-{key}")
                })
                .flex()
                .flex_col()
                .gap(design::space::scaled(design::space::COMPACT))
                .children(fields.iter().map(|item| self.row(&id, item, w, cx)));
            root = root.child(
                Collapsible::new(id)
                    .label(label.clone())
                    .with_size(self.size)
                    .open(*opened.read(cx))
                    .content(body)
                    .disabled(self.disabled)
                    .on_change(move |value, w, cx| {
                        opened.update(cx, |v, _| *v = *value);
                        w.refresh();
                    }),
            );
        }
        root
    }
}
