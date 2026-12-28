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
