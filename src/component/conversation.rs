//! File and conversation controls. Network requests and file access belong
//! to the host. All state changes are requested through callbacks.
use super::*;
use crate::design;
use crate::theme;

/// A file card with optional preview, retry and remove actions.
///
/// Progress is expressed in percent. Only the uploading state shows a bar.
/// A failed transfer offers retry when the host supplies a callback.
#[derive(IntoElement)]
pub struct Attachment {
    inner: attachment::Attachment,
    content: Option<attachment::AttachmentContent>,
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    media: Option<attachment::AttachmentMedia>,
    status: AttachmentStatus,
    progress: Option<f32>,
    click: Option<Callback<ClickEvent>>,
    retry: Option<Callback<ClickEvent>>,
    remove: Option<Callback<ClickEvent>>,
    pub(super) size: ControlSize,
}
impl Attachment {
    kit_options!(inner;tooltip(text:impl Into<SharedString>),axis(axis:Axis),actions(actions:attachment::AttachmentActions));
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
    pub fn content(mut self, content: attachment::AttachmentContent) -> Self {
        self.content = Some(content);
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "".into(),
            inner: attachment::Attachment::new(),
            content: None,
            description: None,
            media: None,
            status: AttachmentStatus::Complete,
            progress: None,
            click: None,
            retry: None,
            remove: None,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = text.into();
        self
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    pub fn media(mut self, media: attachment::AttachmentMedia) -> Self {
        self.media = Some(media);
        self
    }
    pub fn status(mut self, status: AttachmentStatus) -> Self {
        self.status = status;
        self
    }
    pub fn progress(mut self, percent: f32) -> Self {
        self.progress = percent.is_finite().then(|| percent.clamp(0., 100.));
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(f));
        self
    }
    pub fn on_retry(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.retry = Some(Rc::new(f));
        self
    }
    pub fn on_remove(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.remove = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Attachment {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        use attachment::{
            AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle,
        };
        let p = Palette::for_inset(w, cx);
        let media = self
            .media
            .unwrap_or_else(|| AttachmentMedia::new().child(crate::icon("DocumentIcon", p.muted)));
        let mut content = AttachmentContent::new().title(AttachmentTitle::new(self.label));
        if let Some(text) = self.description {
            content = content.description(AttachmentDescription::new(text));
        }
        let mut file = self
            .inner
            .id(self.id)
            .with_size(self.size)
            .status(self.status)
            .when(crate::theme::has_material(w, cx), |file| file.bg(p.layer))
            .media(media)
            .content(self.content.unwrap_or(content));
        if let Some(percent) = self.progress {
            file = file.progress(percent);
        }
        if let Some(click) = self.click {
            file = file.on_click(move |e, w, cx| click(e, w, cx));
        }
        if let Some(retry) = self.retry {
            file = file.on_retry(move |e, w, cx| retry(e, w, cx));
        }
        if let Some(remove) = self.remove {
            file = file.on_remove(move |e, w, cx| remove(e, w, cx));
        }
        file
    }
}

/// A message row with optional sender, avatar and footer. Use
/// [`message::Message`] directly when an application needs custom slots.
#[derive(IntoElement)]
pub struct Message {
    inner: message::Message,
    id: ElementId,
    author: Option<SharedString>,
    avatar: Option<AnyElement>,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    alignment: MessageAlignment,
    variant: BubbleVariant,
}
impl Message {
    kit_options!(inner;role(role:impl Into<gpui_kit::component::RoleOverride>), with_stack_style(style:StyleRefinement));
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
    pub fn header(mut self, header: MessageHeader) -> Self {
        self.author = None;
        self.inner = self.inner.header(header);
        self
    }
    pub fn avatar_slot(mut self, avatar: MessageAvatar) -> Self {
        self.avatar = None;
        self.inner = self.inner.avatar_slot(avatar);
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            author: None,
            inner: message::Message::new(),
            avatar: None,
            body: None,
            footer: None,
            alignment: MessageAlignment::Start,
            variant: BubbleVariant::Secondary,
        }
    }
    pub fn author(mut self, name: impl Into<SharedString>) -> Self {
        self.author = Some(name.into());
        self
    }
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.avatar = Some(avatar.into_any_element());
        self
    }
    pub fn content(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }
    pub fn alignment(mut self, alignment: MessageAlignment) -> Self {
        self.alignment = alignment;
        self
    }
    pub fn variant(mut self, variant: BubbleVariant) -> Self {
        self.variant = variant;
        self
    }
}
impl RenderOnce for Message {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let mut row = self.inner.id(self.id).alignment(self.alignment);
        if let Some(author) = self.author {
            row = row.header(
                MessageHeader::new().child(
                    div()
                        .text_size(design::typography::caption())
                        .text_color(p.muted)
                        .child(author),
                ),
            );
        }
        if let Some(avatar) = self.avatar {
            // The avatar supplies its own round face. Center it on the
            // sender and bubble together, independent of an optional footer.
            row = row.avatar_slot(
                MessageAvatar::new()
                    .self_center()
                    .bg(transparent_black())
                    .child(avatar),
            );
        }
        if let Some(body) = self.body {
            row = row.content(
                MessageContent::new().bubble(
                    Bubble::new()
                        .with_variant(self.variant)
                        .content(BubbleContent::new().child(body)),
                ),
            );
        }
        if let Some(footer) = self.footer {
            row = row.footer(MessageFooter::new().child(footer));
        }
        row
    }
}

/// A schema-driven questionnaire. GPUI Kit owns navigation, validation,
/// shortcuts and answers. The host owns the entity and handles submission.
#[derive(IntoElement)]
pub struct Questionnaire {
    state: Entity<QuestionnaireState>,
    submit: Option<Callback<questionnaire::QuestionnaireSubmission>>,
    pub(super) size: ControlSize,
}
impl Questionnaire {
    pub fn new(state: &Entity<QuestionnaireState>) -> Self {
        Self {
            state: state.clone(),
            submit: None,
            size: ControlSize::Medium,
        }
    }
    pub fn on_submit(
        mut self,
        f: impl Fn(&questionnaire::QuestionnaireSubmission, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.submit = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Questionnaire {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = &self.state;
        if let Some(f) = self.submit {
            watch_event(
                state,
                "questionnaire-submit",
                move |event: &QuestionnaireEvent, w, cx| {
                    if let QuestionnaireEvent::Submit(submission) = event {
                        f(submission, w, cx);
                    }
                },
                w,
                cx,
            );
        }
        let model = state.read(cx);
        let Some(key) = model.current_item().cloned() else {
            return div().into_any_element();
        };
        let Some(item) = model.item_definition(&key) else {
            return div().into_any_element();
        };
        let p = Palette::current(cx);
        let title = div()
            .flex()
            .w_full()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .min_w_0()
                    .text_color(p.ink)
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(item.accessibility_label().clone()),
            )
            .child(QuestionnaireProgress::new(state));
        let page = QuestionnaireItem::new(state, key.clone())
            .child(title)
            .when_some(item.description().cloned(), |d, desc| {
                d.child(div().text_color(p.muted).child(desc))
            })
            .when(!item.choices().is_empty(), |d| {
                d.child(QuestionnaireChoices::new(state, key.clone()).children(
                    item.choices().iter().map(|option| {
                        QuestionnaireChoice::new(state, key.clone(), option.value().clone())
                    }),
                ))
            })
            .when(item.input().is_some(), |d| {
                d.child(QuestionnaireInput::new(state, key.clone()))
            })
            .child(QuestionnaireError::new(state, key));
        questionnaire::Questionnaire::new(state)
            .with_size(self.size)
            .w_full()
            .child(page)
            .child(
                QuestionnaireActions::new(state)
                    .child(QuestionnairePrevious::new(state))
                    .child(QuestionnaireSkip::new(state))
                    .child(
                        QuestionnaireNext::new(state)
                            .bg(p.accent)
                            .text_color(p.on_accent)
                            .rounded(design::radius::control()),
                    )
                    .child(
                        QuestionnaireSubmit::new(state)
                            .bg(p.accent)
                            .text_color(p.on_accent)
                            .rounded(design::radius::control()),
                    ),
            )
            .into_any_element()
    }
}
