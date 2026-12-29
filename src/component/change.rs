//! One callback signature for controlled values and entity-backed events.
use super::*;

/// A component that reports changes as a borrowed value or event.
///
/// Registering a new handler replaces the previous one. The callback runs on
/// the UI thread. Controlled widgets leave the value with the host, which
/// should update its model and call `cx.notify()`. Activation, confirmation
/// and submission remain distinct from a value change.
///
/// ```
/// use elegant_ui::prelude::*;
///
/// fn observe_toggle<T: OnChange<Value = bool>>(toggle: T) -> T {
///     toggle.on_change(|value, _, _| println!("changed to {value}"))
/// }
/// let _switch = observe_toggle(Switch::new("sync"));
/// let _check = observe_toggle(Checkbox::new("available"));
/// ```
pub trait OnChange: Sized {
    type Value: ?Sized;
    fn on_change(self, handler: impl Fn(&Self::Value, &mut Window, &mut App) + 'static) -> Self;
}

/// Write an event value to an owned field only when it changes. For example
/// `Slider::new(&self.volume).write_to(cx, |view| &mut view.last_volume)`
/// leaves range, focus and dragging under the ownership of `SliderState`.
/// Use `on_change` directly when the host must reject or transform a change.
pub trait WriteValue: OnChange
where
    Self::Value: Clone + PartialEq,
{
    fn write_to<V: 'static>(
        self,
        cx: &Context<V>,
        field: impl Fn(&mut V) -> &mut Self::Value + 'static,
    ) -> Self
    where
        Self::Value: 'static,
    {
        self.on_change(cx.listener(move |view, value: &Self::Value, _, cx| {
            let current = field(view);
            if current != value {
                current.clone_from(value);
                cx.notify();
            }
        }))
    }
}

impl<C: OnChange> WriteValue for C where C::Value: Clone + PartialEq {}

/// Read an owned field for the current render, then install a weak listener
/// for subsequent changes. No borrow of the view escapes the render call.
///
/// ```
/// use elegant_ui::prelude::*;
/// struct Settings { enabled: bool }
/// impl Render for Settings {
///     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
///         Switch::new("sync").label("Sync").bind(self, cx, |s| &mut s.enabled)
///     }
/// }
/// ```
pub trait BindValue: WriteValue
where
    Self::Value: Clone + PartialEq + 'static,
{
    #[doc(hidden)]
    fn bound_value(self, value: Self::Value) -> Self;

    fn bind<V: 'static>(
        self,
        view: &mut V,
        cx: &Context<V>,
        field: impl Fn(&mut V) -> &mut Self::Value + 'static,
    ) -> Self {
        self.bound_value(field(view).clone()).write_to(cx, field)
    }
}

macro_rules! bind_value {
    ($($widget:ident => $method:ident),+ $(,)?) => {$(
        impl BindValue for $widget {
            fn bound_value(self, value: Self::Value) -> Self { self.$method(value) }
        }
    )+};
}

bind_value!(Switch => checked, Checkbox => checked, Radio => checked, Toggle => checked,
    Select => selected, Segments => selected, Collapsible => open, Rating => value);

macro_rules! change_handlers {
    ($value:ty => $($control:ident),+ $(,)?) => {
        $(
            impl OnChange for $control {
                type Value = $value;
                fn on_change(
                    self,
                    handler: impl Fn(&Self::Value, &mut Window, &mut App) + 'static,
                ) -> Self {
                    $control::on_change(self,handler)
                }
            }
        )+
    }
}
change_handlers!(Property => PropertyGrid);
change_handlers!(Option<usize> => Tour);
change_handlers!([std::path::PathBuf] => FileDropZone);
change_handlers!([CellEdit] => DataGrid);
change_handlers!([SharedString] => Timeline);
change_handlers!(SharedString => AutoComplete, MaskedInput, OtpInput);
change_handlers!(Option<f64> => NumberInput);
change_handlers!([SharedString] => TreeSelect, TransferList, Cascader);
change_handlers!(DatePickerEvent => DateTimePicker);
change_handlers!(bool => Switch, Checkbox, Radio, Collapsible, Popover, Toggle);
change_handlers!([bool] => ToggleGroup);
change_handlers!(usize => Rating, Pagination, Carousel);
change_handlers!(SharedString => Breadcrumb, Command, DropdownButton, Editor, List, Menu, SearchField, Segments, Select, Sidebar, TextField, Textarea, Tree);
change_handlers!([SharedString] => Accordion, Combobox);
change_handlers!([Pixels] => Resizable);
change_handlers!(TimeFieldEvent => TimeField);
change_handlers!(DatePickerEvent => DatePicker);
change_handlers!(ColorPickerEvent => ColorPicker);
change_handlers!(SliderValue => Slider);
change_handlers!(DiffEvent => Diff);
change_handlers!(DockEvent => Dock);
change_handlers!(GridLayoutEvent => GridLayout);

/// Keep the original Kit type and its drag/reorder behavior.
impl OnChange for TabBar {
    type Value = usize;
    fn on_change(self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click(handler)
    }
}

impl OnChange for ButtonGroup {
    type Value = [usize];
    fn on_change(self, handler: impl Fn(&[usize], &mut Window, &mut App) + 'static) -> Self {
        self.on_click(move |indices, w, cx| handler(indices, w, cx))
    }
}
