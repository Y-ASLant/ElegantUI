//! GPUI Kit controls that already consume the application theme.
//!
//! These are the original types. Consumers can share entities, delegates and
//! events with GPUI Kit without converting between two state representations.
//! The component-specific modules expose advanced configuration and slot types.
pub use attachment::AttachmentStatus;
pub use bubble::{Bubble, BubbleContent, BubbleGroup, BubbleReactions, BubbleVariant};
pub use calendar::{Calendar, CalendarEvent, CalendarState, Date};
pub use description_list::{DescriptionItem, DescriptionList, DescriptionText};
pub use gpui_kit::component::Selectable;
// A connected group needs Kit's button for its shared edges and selection state.
pub use gpui_kit::component::button::{
    Button as GroupButton, ButtonGroup, ToggleVariant, ToggleVariants,
};
pub use gpui_kit::component::input::{
    InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupButton, InputGroupControl,
    InputGroupInput, InputGroupText, InputGroupTextarea, OtpEvent, OtpState,
};
pub use gpui_kit::component::progress::ProgressCircle;
pub use gpui_kit::component::{Placement, WindowExt};

// These are distinct controls, not alternative names for the numeric
// Stepper, the metric table's Column or the ListState of a searchable list.
pub use kbd::Kbd;
pub use radio::{Radio as GroupRadio, RadioGroup as RadioButtonGroup};
pub use searchable_list::SearchableListState as SearchableSelectionState;
pub use stepper::{Stepper as StepIndicator, StepperItem};
pub use table::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

// Keep the complete module paths available alongside the Fluent builders.
// Re-export the modules themselves so delegate bounds, event types and
// platform-specific implementations remain identical to the locked Kit.
#[doc(no_inline)]
pub use gpui_kit::component::{
    accordion, alert, animation, attachment, avatar, badge, breadcrumb, bubble, button, calendar,
    carousel, chart, checkbox, clipboard, collapsible, color_picker, combobox, command,
    date_picker, description_list, dialog, diff, dock, empty, form, global_state, grid_layout,
    group_box, highlighter, history, hover_card, input, kbd, label, link, list, live_region,
    marker, menu, message, message_scroller, native_menu, notification, pagination, plot, popover,
    progress, questionnaire, radio, rating, resizable, scroll, searchable_list, select, separator,
    setting, sheet, shimmer, sidebar, skeleton, slider, speech, spinner, status_bar, stepper,
    switch, tab, table, tag, text, theme, time_field, toolbar, tooltip, tree,
};
pub use group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants};
pub use hover_card::{HoverCard, HoverCardState};
pub use live_region::LiveRegion;
pub use marker::{
    Marker, MarkerAlignment, MarkerContent, MarkerIcon, MarkerLoadingStyle, MarkerVariant,
};
pub use message::{
    MessageAlignment, MessageAvatar, MessageContent, MessageFooter, MessageGroup, MessageHeader,
};
pub use message_scroller::{MessageScroller, MessageScrollerState};
pub use native_menu::NativeMenu;
pub use notification::{Notification, NotificationDelivery, NotificationList, NotificationType};
pub use questionnaire::{
    QuestionnaireActions, QuestionnaireAnswer, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireError, QuestionnaireEvent, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit,
};
pub use separator::Separator;
pub use setting::{
    SettingGroup, SettingItem, SettingPage, SettingSection, Settings, SettingsState,
};
pub use sheet::Sheet;
pub use shimmer::{ShimmerSpread, ShimmerStyle, ShimmerText};
pub use speech::{
    AudioFormat, AudioInput, AudioSink, RecognitionSession, SpeechButton, SpeechError, SpeechEvent,
    SpeechIndicator, SpeechRecognizer, SpeechSink, SpeechState, SpeechStatus, SpeechWaveform,
};
pub use status_bar::StatusBar;
pub use tab::{Tab, TabBar, TabVariant};
pub use table::{Column as TableColumn, DataTable, TableDelegate, TableEvent, TableState};
pub use toolbar::{Toolbar, ToolbarGroup};
pub use tooltip::Tooltip;

// A searchable list is a GPUI Kit List backed by a search-capable ListState.
// The delegate can group, virtualize and load rows on demand.
pub use gpui_kit::component::IndexPath;
pub use gpui_kit::component::list::{
    List as SearchableList, ListDelegate, ListState as SearchableListState,
};
pub use searchable_list::{SearchableGroup, SearchableListDelegate, SearchableListItem};

pub use plot::{Plot, PlotElement, PlotMotion};
pub use setting::SettingField;
