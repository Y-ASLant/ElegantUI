//! Controls for any GPUI view. Stable IDs identify interactive elements. Values are
//! owned by the caller and callbacks only request changes made by the user.
//! Use `cx.listener` in an ordinary Render implementation.
use crate::{Palette, theme, widgets};
use gpui_kit::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

pub(crate) mod action;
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
mod chart;
mod choice;
mod collection;
mod command;
mod commands;
mod conversation;
mod disclosure;
mod display;
mod documents;
mod entry;
mod feedback;
pub(crate) mod field;
mod form;
mod layers;
mod navigation;
mod notice;
mod options;
mod picker;
mod popover;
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
pub use gpui_kit::component::input::{InputEvent, InputState};
pub use gpui_kit::component::{Disableable, Sizable, Size as ControlSize};

pub use catalog::*;
pub use change::OnChange;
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
pub use chart::{Candle, Chart, ChartKind, SankeyLink};
pub use choice::Select;
pub use collection::{
    List, ListEvent, ListItem, ListModel, ListState, Tree, TreeEntry, TreeEvent, TreeItem,
    TreeState, VirtualList, VirtualListScrollHandle,
};
pub use command::{Command, CommandItem, CommandState};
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
pub use form::{Form, FormField, Label};
pub(crate) use layers::install;
pub use layers::{Dialog, Menu, Toast, dismiss_dialog, dismiss_menu, dismiss_toast};
pub use notice::{Alert, Badge, Progress, Tag};
pub use options::{Checkbox, Radio, RadioGroup, Slider, SliderEvent, SliderState, SliderValue};
pub use picker::{
    ColorPicker, ColorPickerEvent, ColorPickerState, DatePicker, DatePickerEvent, DatePickerState,
};
pub use popover::{Popover, PopoverState};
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
    view.opacity(theme::ease_out(t)).into_any_element()
}
