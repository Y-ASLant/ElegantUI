//! Controls, state types, traits and GPUI primitives for ordinary views.
//!
//! Use [`basic`] for small forms and ordinary application windows.
//! Advanced slots and modules stay under [`crate::component`]. Import
//! framework-specific types through [`kit`] to avoid wildcard collisions.
pub use crate::component::{
    Accordion, AccordionItem, Alert, Attachment, AttachmentStatus, AudioFormat, AudioInput,
    AudioSink, AutoComplete, Avatar, Badge, BindValue, Breadcrumb, BreadcrumbItem, Brush, Bubble,
    BubbleContent, BubbleVariant, Button, ButtonGroup, Calendar, CalendarEvent, CalendarState,
    Candle, Carousel, CarouselEvent, CarouselState, Cascader, CellEdit, CellValue, Chart,
    ChartKind, Checkbox, ChoiceNode, Clipboard, Collapsible, ColorPicker, ColorPickerEvent,
    ColorPickerState, Column, ComboItem, Combobox, ComboboxEvent, ComboboxState, Command,
    CommandItem, CommandState, ControlSize, DataGrid, DataGridState, DataTable, Date, DatePicker,
    DatePickerEvent, DatePickerState, DateRangePreset, DateRangePresetValue, DateTimePicker,
    DescriptionItem, DescriptionList, Dialog, Diff, DiffEvent, DiffFile, DiffLinePosition,
    DiffLineRange, DiffMode, DiffParseError, DiffSide, DiffState, Disableable, Dock, DockAreaState,
    DockEvent, DockLayout, DockPane, DockPlacement, DockState, DropdownButton, Editor, EditorState,
    Empty, FileDropZone, FontChooser, Form, FormField, Grid, GridArea, GridEvent, GridItem,
    GridLayout, GridLayoutEvent, GridLayoutState, GroupBox, GroupBoxVariant, GroupBoxVariants,
    GroupButton, GroupRadio, HourCycle, HoverCard, HoverCardState, IndexPath, InputContentType,
    InputEvent, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton,
    InputGroupInput, InputGroupText, InputGroupTextarea, InputState, Kbd, Keycaps, Label, Link,
    List, ListDelegate, ListEvent, ListItem, ListModel, ListState, LiveRegion, Marker,
    MarkerContent, MarkerVariant, MaskedInput, Menu, MenuItem, MenuPage, Message, MessageAlignment,
    MessageGroup, MessageScroller, MessageScrollerState, MetricTable, NativeMenu, Notification,
    NumberInput, OnChange, OtpEvent, OtpInput, OtpState, Pagination, PanelEvent, Placement, Plot,
    PlotCard, PlotElement, PlotGrid, Popover, PopoverState, Prepared, PreviewState, Progress,
    ProgressCircle, Property, PropertyGrid, PropertyValue, Questionnaire, QuestionnaireAnswer,
    QuestionnaireChoiceDefinition, QuestionnaireEvent, QuestionnaireItemDefinition,
    QuestionnaireState, Radio, RadioButtonGroup, RadioGroup, Rating, RecognitionSession, Resizable,
    ResizablePanel, ResizableState, Row, SankeyLink, SearchField, SearchableGroup, SearchableList,
    SearchableListDelegate, SearchableListItem, SearchableListState, SearchableSelectionState,
    SearchableVec, SectionRail, Segment, Segments, Select, Selectable, Separator, Series,
    SettingCard, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection, Settings,
    SettingsState, Sheet, ShimmerSpread, ShimmerStyle, ShimmerText, ShortcutRecorder, Side,
    Sidebar, SidebarItem, Sizable, Skeleton, Slider, SliderEvent, SliderState, SliderValue, Sort,
    Sortable, SpeechButton, SpeechError, SpeechEvent, SpeechIndicator, SpeechRecognizer,
    SpeechSink, SpeechState, SpeechStatus, SpeechWaveform, Spinner, Status, StatusBar, StatusPill,
    StepIndicator, Stepper, StepperItem, Switch, Tab, TabBar, TabVariant, Table, TableBody,
    TableCaption, TableCell, TableColumn, TableDelegate, TableEvent, TableFooter, TableHead,
    TableHeader, TableRow, TableState, Tag, TaskToggleEvent, TextField, TextView, TextViewState,
    Textarea, TextareaState, TimeField, TimeFieldEvent, TimeFieldState, TimePlot, TimePrecision,
    TimeSegment, Timeline, TimelineItem, TitleBarStyle, Toast, ToastKind, Toggle, ToggleGroup,
    ToggleVariant, ToggleVariants, Tone, Toolbar, ToolbarGroup, Tooltip, Tour, TourStep,
    TransferList, Tree, TreeEntry, TreeEvent, TreeItem, TreeSelect, TreeState, VirtualList,
    VirtualListScrollHandle, WindowChrome, WindowContent, WindowExt, WindowFrame, WindowSidebar,
    WindowStyle, WriteValue, dismiss_dialog, dismiss_menu, dismiss_toast, grid_drag_handle,
    resizable_panel,
};
pub use crate::flow::{FieldError, FormModel, LoadState, Resource};
pub use crate::kit::{
    App, AppContext, ClickEvent, Context, Div, ElementId, Entity, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Subscription, TaskExt, Window, component::ThemeMode, div, prelude::FluentBuilder, px,
    relative, rems,
};
pub use crate::theme::{ColorOverrides, Density, FluentTokens, Material, ThemeColor, ThemeStyle};
pub use crate::{
    Assets, ButtonExt, ElegantApp, Palette, design,
    fonts::FontRole,
    icon, kit, layout,
    motion::{FrameRate, Preferences as MotionPreferences},
    set_locale, set_reduce_motion, theme,
};

/// Small, opt-in import set for forms and basic desktop applications.
/// Advanced controls and lower-level types remain available through
/// `elegant_ui::component` and `kit`.
pub mod basic {
    pub use super::{
        App, AppContext, BindValue, Button, Checkbox, ClickEvent, Context, ControlSize,
        Disableable, Div, ElegantApp, Entity, Form, FormField, InputState, InteractiveElement,
        IntoElement, Label, Material, OnChange, Palette, ParentElement, Radio, Render, Select,
        SharedString, Sizable, Styled, Switch, TextField, ThemeMode, ThemeStyle, Toast, ToastKind,
        Tone, Window, WriteValue, div, kit, px,
    };
}
