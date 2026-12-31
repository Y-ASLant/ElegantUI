//! Controls for any GPUI view. Stable IDs identify interactive elements. Values are
//! owned by the caller and callbacks only request changes made by the user.
//! The flat names use ElegantUI conventions. Submodules expose the original
//! Kit types, e.g. [Button] and [button::Button] are two distinct builders.
//! Use `cx.listener` in an ordinary Render implementation.
use crate::{Palette, widgets};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// High contrast owns semantic control fills. Keep the user's color in the
/// builder so it applies again when high contrast is disabled.
fn control_color(color: Option<Hsla>) -> Option<Hsla> {
    color.filter(|_| !crate::theme::ThemeStyle::current().high_contrast)
}

// Only use this for one-to-one options on a retained Kit builder. Methods
// that translate state, callbacks or defaults belong in the control itself.
macro_rules! kit_options {
    ($field:ident; $($method:ident($arg:ident: $ty:ty)),+ $(,)?) => {
        $(
            pub fn $method(mut self, $arg: $ty) -> Self {
                self.$field = self.$field.$method($arg);
                self
            }
        )+
    };
}

#[derive(Default)]
struct Interaction {
    focus: Option<FocusHandle>,
    tab_stop: Option<bool>,
    tab_index: Option<isize>,
    accessible: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    tooltip: Option<SharedString>,
    delay: Option<std::time::Duration>,
}

// Tab policy belongs to the actual control. A wrapper div would introduce a
// second tab stop and break the radio group's arrow-key traversal.
macro_rules! interaction_api {
    ($control:ident, $base:ty) => {
        impl $control {
            pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
                self.interaction.focus = Some(handle.clone());
                self
            }
            pub fn tab_index(mut self, index: isize) -> Self {
                self.interaction.tab_index = Some(index);
                self
            }
            pub fn tab_stop(mut self, enabled: bool) -> Self {
                self.interaction.tab_stop = Some(enabled);
                self
            }
            pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
                self.interaction.accessible = Some(label.into());
                self
            }
            pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
                self.interaction.accessibility_id = Some(id.into());
                self
            }
            pub fn tooltip(mut self, tip: impl Into<SharedString>) -> Self {
                self.interaction.tooltip = Some(tip.into());
                self
            }
            pub fn tooltip_show_delay(mut self, delay: std::time::Duration) -> Self {
                self.interaction.delay = Some(delay);
                self
            }
            fn apply_interaction(
                control: $base,
                opts: Interaction,
                fallback: SharedString,
            ) -> $base {
                let name = opts
                    .accessible
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| {
                        if fallback.is_empty() {
                            opts.tooltip.clone().unwrap_or_default()
                        } else {
                            fallback
                        }
                    });
                control
                    .accessibility_label(name)
                    .when_some(opts.accessibility_id, |c, id| c.accessibility_id(id))
                    .when_some(opts.focus, |c, handle| c.track_focus(&handle))
                    .when_some(opts.tab_stop, |c, stop| c.tab_stop(stop))
                    .when_some(opts.tab_index, |c, index| c.tab_index(index))
                    .when_some(opts.tooltip, |c, tip| {
                        c.tooltip(move |w, cx| widgets::tooltip(tip.clone(), w, cx))
                    })
                    .when_some(opts.delay, |c, delay| c.tooltip_show_delay(delay))
            }
        }
    };
}
pub(crate) mod action;
// The editing surface owns selection, IME, clipboard and tab traversal.
// Forward configuration to that same surface, never to its decorative frame.
macro_rules! editing_options {
    ($control:ident, $native:ty) => {
        impl $control {
            /// Configure the underlying Kit editor without replacing its retained state.
            pub fn configure_input(mut self, configure: impl FnOnce($native) -> $native) -> Self {
                self.input = configure(self.input);
                self
            }
            pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self {
                self.configure_input(|input| input.accessibility_id(id))
            }
            pub fn aria_label(self, label: impl Into<SharedString>) -> Self {
                self.label(label)
            }
            pub fn role(self, role: impl Into<gpui_kit::component::RoleOverride>) -> Self {
                self.configure_input(|input| input.role(role))
            }
            pub fn tab_index(self, index: isize) -> Self {
                self.configure_input(|input| input.tab_index(index))
            }
            /// Return true to consume the payload before Kit inserts clipboard text.
            pub fn on_paste(
                self,
                handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static,
            ) -> Self {
                self.configure_input(|input| input.on_paste(handler))
            }
            pub fn context_menu(
                self,
                build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static,
            ) -> Self {
                self.configure_input(|input| input.context_menu(build))
            }
            /// Observe Change, PressEnter, Focus and Blur without owning a subscription.
            pub fn on_event(
                mut self,
                f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.event = Some(Rc::new(f));
                self
            }
        }
    };
}
macro_rules! token_options {
    ($control:ident) => {
        impl $control {
            pub fn token<E: IntoElement>(
                self,
                draw: impl Fn(&input::InlineTokenContext, &mut Window, &mut App) -> E + 'static,
            ) -> Self {
                self.configure_input(|input| input.token(draw))
            }
            pub fn on_token_click(
                self,
                f: impl Fn(&input::InlineTokenClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.configure_input(|input| input.on_token_click(f))
            }
            pub fn on_token_hover(
                self,
                f: impl Fn(&input::InlineTokenHoverEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.configure_input(|input| input.on_token_hover(f))
            }
        }
    };
}
mod advanced_fields;
mod editable;
mod hierarchy;
mod inspector;
mod journey;
pub use advanced_fields::{AutoComplete, DateTimePicker, MaskedInput, NumberInput, OtpInput};
pub use editable::{CellEdit, DataGrid, DataGridState};
pub use hierarchy::{Cascader, ChoiceNode, TransferList, TreeSelect};
pub use inspector::{Property, PropertyGrid, PropertyValue};
pub use journey::{FileDropZone, Timeline, TimelineItem, Tour, TourStep};
mod card;
mod catalog;
mod change;
mod choice;
mod collection;
mod commands;
mod conversation;
mod disclosure;
mod display;
mod documents;
mod entry;
mod feedback;
pub(crate) mod field;
#[path = "chart.rs"]
mod fluent_chart;
#[path = "command.rs"]
mod fluent_command;
#[path = "form.rs"]
mod fluent_form;
#[path = "popover.rs"]
mod fluent_popover;
mod layers;
mod navigation;
mod notice;
mod options;
mod picker;
mod search;
mod segments;
mod studio;
mod toggle;
mod window_frame;
mod workspace;

pub use crate::widgets::{ToastKind, Tone};
pub use crate::{
    charts::{Brush, Prepared, Series, TimePlot},
    controls::{ShortcutRecorder, Sortable, Stepper},
    dashboard::{PlotCard, PlotGrid},
    dialogs::FontChooser,
    grid::{Grid, GridEvent},
    menu::{MenuItem, MenuPage},
    patterns::SectionRail,
    table::{CellValue, Column, MetricTable, Row, Sort},
};
pub use gpui_kit::component::input::{InputContentType, InputEvent, InputState};
pub use gpui_kit::component::{Disableable, Side, Sizable, Size as ControlSize};

pub use catalog::*;
pub use change::{BindValue, OnChange, WriteValue};
pub use conversation::{Attachment, Message, Questionnaire};
pub(crate) use disclosure::RowChevron;
pub use navigation::{Breadcrumb, BreadcrumbItem, Clipboard, Collapsible, Link, Rating};
pub use studio::{
    Carousel, CarouselEvent, CarouselState, Dock, DockAreaState, DockEvent, DockLayout, DockPane,
    DockPlacement, DockState, GridArea, GridItem, GridLayout, GridLayoutEvent, GridLayoutState,
    PanelEvent, grid_drag_handle,
};

pub use action::{Button, PreviewState, Switch};
pub use card::SettingCard;
pub use choice::Select;
pub use collection::{
    List, ListEvent, ListItem, ListModel, ListState, Tree, TreeEntry, TreeEvent, TreeItem,
    TreeState, VirtualList, VirtualListScrollHandle,
};
pub use commands::{
    DropdownButton, HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision,
    TimeSegment,
};
pub use disclosure::{Accordion, AccordionItem, Pagination};
pub use display::{Avatar, Empty, Skeleton};
pub use documents::{
    Diff, DiffEvent, DiffFile, DiffLinePosition, DiffLineRange, DiffMode, DiffParseError, DiffSide,
    DiffState, Editor, EditorState, TaskToggleEvent, TextView, TextViewState,
};
pub use entry::{
    ComboItem, Combobox, ComboboxEvent, ComboboxState, SearchableVec, Textarea, TextareaState,
};
pub use feedback::{Keycaps, Spinner, Status, StatusPill};
pub use field::TextField;
pub use fluent_chart::{Candle, Chart, ChartKind, SankeyLink};
pub use fluent_command::{Command, CommandItem, CommandState};
pub use fluent_form::{Form, FormField, Label};
pub use fluent_popover::{Popover, PopoverState};
pub(crate) use layers::install;
pub use layers::{Dialog, Menu, Toast, dismiss_dialog, dismiss_menu, dismiss_toast};
pub use notice::{Alert, Badge, Progress, Tag};
pub use options::{Checkbox, Radio, RadioGroup, Slider, SliderEvent, SliderState, SliderValue};
pub use picker::{
    ColorPicker, ColorPickerEvent, ColorPickerState, DatePicker, DatePickerEvent, DatePickerState,
    DateRangePreset, DateRangePresetValue,
};
pub use search::SearchField;
pub use segments::{Segment, Segments};
pub use toggle::{Toggle, ToggleGroup};
pub use window_frame::{
    TitleBarStyle, WindowChrome, WindowContent, WindowFrame, WindowSidebar, WindowStyle,
};
pub use workspace::{
    Resizable, ResizablePanel, ResizableState, Sidebar, SidebarItem, resizable_panel,
};

type Callback<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
use crate::design::control_height as height;

macro_rules! sizeable {
    ($($name:ident),+ $(,)?) => {
        $(
            impl Sizable for $name {
                fn with_size(mut self, size: impl Into<ControlSize>) -> Self {
                    self.size = size.into();
                    self
                }
            }
        )+
    };
}
sizeable!(
    Toggle,
    ToggleGroup,
    OtpInput,
    DataGrid,
    FileDropZone,
    PropertyGrid,
    Timeline,
    Tour,
    AutoComplete,
    DateTimePicker,
    MaskedInput,
    NumberInput,
    Cascader,
    TransferList,
    TreeSelect,
    Link,
    Attachment,
    Questionnaire,
    Breadcrumb,
    Collapsible,
    Rating,
    Command,
    Editor,
    Sidebar,
    List,
    Tree,
    Alert,
    Avatar,
    Empty,
    Skeleton,
    Badge,
    Tag,
    Progress,
    Label,
    Form,
    Popover,
    Button,
    Accordion,
    Pagination,
    DropdownButton,
    TimeField,
    Checkbox,
    Radio,
    Slider,
    Textarea,
    Combobox,
    Switch,
    TextField,
    SearchField,
    DatePicker,
    ColorPicker,
    Select,
    Segments,
    StatusPill,
    Keycaps,
    Spinner
);

macro_rules! disableable {
    ($($name:ident),+ $(,)?) => {
        $(
            impl Disableable for $name {
                fn disabled(mut self, disabled: bool) -> Self {
                    self.disabled = disabled;
                    self
                }
            }
        )+
    };
}
disableable!(
    Toggle,
    ToggleGroup,
    OtpInput,
    DataGrid,
    FileDropZone,
    PropertyGrid,
    Timeline,
    Tour,
    ChoiceNode,
    AutoComplete,
    DateTimePicker,
    MaskedInput,
    NumberInput,
    Cascader,
    TransferList,
    TreeSelect,
    AccordionItem,
    ListItem,
    Segment,
    SidebarItem,
    Breadcrumb,
    Collapsible,
    Link,
    Rating,
    Editor,
    Avatar,
    Tag,
    Label,
    Popover,
    Button,
    Accordion,
    Pagination,
    DropdownButton,
    TimeField,
    Checkbox,
    Radio,
    Slider,
    Textarea,
    Combobox,
    Switch,
    TextField,
    SearchField,
    Select,
    Segments,
    DatePicker,
    ColorPicker
);

// One subscription per mounted state. Renders only replace the callback, so
// application closures always see current props and are released on unmount.
struct EventWatch<E> {
    callback: std::cell::RefCell<Callback<E>>,
    _subscription: Subscription,
}
fn watch_event<T: EventEmitter<E> + 'static, E: 'static>(
    source: &Entity<T>,
    key: &'static str,
    callback: impl Fn(&E, &mut Window, &mut App) + 'static,
    w: &mut Window,
    cx: &mut App,
) {
    let callback: Callback<E> = Rc::new(callback);
    let watch = w.use_keyed_state(
        (ElementId::View(source.entity_id()), key),
        cx,
        |w, cx: &mut Context<EventWatch<E>>| {
            let subscription = cx.subscribe_in(source, w, |watch, _, event, w, cx| {
                let f = watch.callback.borrow().clone();
                f(event, w, cx);
            });
            EventWatch {
                callback: std::cell::RefCell::new(callback.clone()),
                _subscription: subscription,
            }
        },
    );
    *watch.read(cx).callback.borrow_mut() = callback;
}

fn reveal(id: ElementId, view: Stateful<Div>, w: &mut Window, cx: &mut App) -> AnyElement {
    let t = crate::motion::entrance(id, crate::design::timing::CONTROL, w, cx);
    view.opacity(crate::theme::ease_out(t)).into_any_element()
}
