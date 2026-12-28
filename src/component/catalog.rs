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
pub use gpui_kit::component::{
    Placement, WindowExt, attachment, bubble, calendar, clipboard, description_list, group_box,
    hover_card, live_region, marker, message, message_scroller, native_menu, notification, plot,
    questionnaire, searchable_list, separator, setting, sheet, shimmer, speech, status_bar, tab,
    table, toolbar, tooltip,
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
