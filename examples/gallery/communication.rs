//! Offline conversation, file and operating-system integration demos.
use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use elegant_ui::{self as ui, prelude::*};
use gpui_kit::{AnyElement, Subscription};
use ui::panel::Panel;

#[cfg(feature = "showcase")]
use elegant_ui::gallery_actions::{ByName, BySize};
#[cfg(not(feature = "showcase"))]
gpui_kit::actions!(gallery_sort, [ByName, BySize]);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Transfer {
    #[default]
    Failed,
    Uploading,
    Complete,
    Removed,
}
pub(super) struct State {
    pub(super) transfer: Transfer,
    outgoing: bool,
    reply: bool,
    pub(super) history: Entity<MessageScrollerState>,
    pub(super) speech: Entity<SpeechState>,
    sort_by_size: bool,
    submitted: bool,
}
impl State {
    pub(super) fn new(_: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            transfer: Transfer::default(),
            outgoing: false,
            reply: false,
            history: cx
                .new(|cx| MessageScrollerState::new(15, cx).with_uniform_item_height(px(32.))),
            speech: cx.new(|cx| {
                SpeechState::new(cx)
                    .system_fallback(false)
                    .input(SampleInput)
                    .recognizer(SampleRecognizer)
            }),
            sort_by_size: false,
            submitted: false,
        }
    }
}

pub(super) fn attachment(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let step = ui.model().communication.transfer;
    let (status, note) = match step {
        Transfer::Failed => (AttachmentStatus::Failed, tr("传输中断")),
        Transfer::Uploading => (AttachmentStatus::Uploading, tr("60% · 点击完成")),
        Transfer::Complete => (AttachmentStatus::Complete, tr("已完成 · 24 KB")),
        Transfer::Removed => {
            return Button::new("restore-attachment")
                .label(tr("还原附件"))
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().communication.transfer = Transfer::Failed;
                    cx.notify();
                }))
                .into_any_element();
        }
    };
    let retry = cx.listener(|ui, _: &ClickEvent, _, cx| {
        ui.model_mut().communication.transfer = Transfer::Uploading;
        cx.notify();
    });
    div()
        .w_full()
        .max_w(px(260.))
        .child(
            Attachment::new("brief")
                .label(tr("项目简报.pdf"))
                .description(note)
                .status(status)
                .progress(60.)
                .on_retry(retry)
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().communication.transfer = if step == Transfer::Uploading {
                        Transfer::Complete
                    } else {
                        Transfer::Uploading
                    };
                    cx.notify();
                }))
                .on_remove(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().communication.transfer = Transfer::Removed;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn bubble(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let mine = ui.model().communication.outgoing;
    ui.btn("bubble-toggle", "", None, Tone::Ghost)
        .accessibility_label(tr("切换气泡方向"))
        .h(px(52.))
        .w_full()
        .max_w(px(230.))
        .px_0()
        .when_else(mine, |b| b.justify_end(), |b| b.justify_start())
        .child(
            Bubble::new()
                .alignment(if mine {
                    MessageAlignment::End
                } else {
                    MessageAlignment::Start
                })
                .with_variant(if mine {
                    BubbleVariant::Filled
                } else {
                    BubbleVariant::Tinted
                })
                .content(BubbleContent::new().child(if mine {
                    tr("好的，稍后见")
                } else {
                    tr("下午三点见？")
                })),
        )
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().communication.outgoing = !mine;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn message(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let reply = ui.model().communication.reply;
    let name = if reply { tr("我") } else { tr("林晓") };
    div()
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .max_w(px(300.))
        .child(
            div().min_w_0().flex_1().child(
                Message::new("update")
                    .avatar(Avatar::new("sender").name(name))
                    .author(name)
                    .alignment(if reply {
                        MessageAlignment::End
                    } else {
                        MessageAlignment::Start
                    })
                    .variant(if reply {
                        BubbleVariant::Tinted
                    } else {
                        BubbleVariant::Secondary
                    })
                    .content(if reply {
                        tr("了解，谢谢")
                    } else {
                        if gallery_english() {
                            "Updated"
                        } else {
                            tr("文档已更新")
                        }
                    }),
            ),
        )
        .child(
            Button::new("reply")
                .small()
                .label(if reply { tr("返回") } else { tr("回复") })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().communication.reply = !reply;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn message_scroller(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let history = ui.model().communication.history.clone();
    let expanded = ui.model().detail.is_some();
    let p = ui.palette();
    div()
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .max_w(px(360.))
        .h(px(if expanded { 192. } else { 96. }))
        .child(
            div().h_full().flex_1().min_w_0().child(
                MessageScroller::new("conversation", history.clone(), move |i, _, _| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(32.))
                        .text_color(p.muted)
                        .child(local_fmt!("第 {} 条消息", "Message {}", i + 1))
                })
                // The rendered row and the scroll extent estimate are both 32 px.
                .with_list_style(gpui_kit::StyleRefinement::default().py_0())
                .with_row_style(gpui_kit::StyleRefinement::default().pb_0())
                .with_jump_button_label(tr("回到底部"))
                .size_full(),
            ),
        )
        .child(
            Button::new("append")
                .small()
                .label(tr("追加"))
                .on_click(move |_, _, cx| {
                    history.update(cx, |s, cx| s.append(1, cx));
                }),
        )
        .into_any_element()
}

pub(super) fn questionnaire(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("start-survey")
        .label(if ui.model().communication.submitted {
            tr("重新填写")
        } else {
            tr("填写问卷")
        })
        .on_click(cx.listener(|ui, _, w, cx| {
            let state = cx.new(|cx| {
                QuestionnaireState::new(
                    vec![
                        QuestionnaireItemDefinition::new("density", tr("偏好的布局"))
                            .with_required(true)
                            .with_choice(QuestionnaireChoiceDefinition::new("compact", tr("紧凑")))
                            .with_choice(QuestionnaireChoiceDefinition::new("comfort", tr("宽松"))),
                        QuestionnaireItemDefinition::new("mode", tr("偏好的主题"))
                            .with_required(true)
                            .with_choice(QuestionnaireChoiceDefinition::new("light", tr("浅色")))
                            .with_choice(QuestionnaireChoiceDefinition::new("dark", tr("深色"))),
                    ],
                    cx,
                )
                .expect("unique demo questions")
            });
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("阅读偏好"), move |_, _, cx| {
                    Questionnaire::new(&state).on_submit(cx.listener(|ui, _, w, cx| {
                        ui.model_mut().communication.submitted = true;
                        ui.dismiss_panel(w, cx);
                        ui.notify_toast(ToastKind::Success, tr("已提交示例答案"));
                        cx.notify();
                    }))
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

// Both adapters are explicitly supplied. No microphone or speech provider is
// consulted, even when the host enabled Kit's optional system speech feature.
struct SampleInput;
impl AudioInput for SampleInput {
    fn start(
        &self,
        _: AudioFormat,
        sink: AudioSink,
        cx: &mut App,
    ) -> Result<Subscription, SpeechError> {
        sink.push(vec![0; 320], cx);
        Ok(Subscription::new(|| {}))
    }
}
struct SampleRecognizer;
struct SampleSession(SpeechSink);
impl SpeechRecognizer for SampleRecognizer {
    fn start(
        &self,
        sink: SpeechSink,
        cx: &mut App,
    ) -> Result<Box<dyn RecognitionSession>, SpeechError> {
        sink.ready(cx);
        sink.hypothesis(tr("整理本周…"), cx);
        Ok(Box::new(SampleSession(sink)))
    }
}
impl RecognitionSession for SampleSession {
    fn push_audio(&mut self, _: &[i16], _: &mut App) {}
    fn finish(&mut self, cx: &mut App) {
        self.0.phrase(tr("整理本周简报"), cx);
        self.0.finish(cx);
    }
}

pub(super) fn speech_input(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let speech = &ui.model().communication.speech;
    let state = speech.read(cx);
    let transcript = state.transcript();
    let label = if state.status().is_active() {
        tr("模拟识别中")
    } else if transcript.is_empty() {
        tr("点击模拟语音")
    } else {
        tr("模拟结果")
    };
    let caption = div().debug_selector(|| "speech-label".into()).child(label);
    let text = div()
        .flex()
        .flex_col()
        .child(caption)
        .when(!transcript.is_empty(), |d| {
            d.child(
                div()
                    .debug_selector(|| "speech-result".into())
                    .text_color(ui.palette().muted)
                    .child(transcript),
            )
        });
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .debug_selector(|| "speech-control".into())
                .child(SpeechButton::new(speech)),
        )
        .child(text)
        .into_any_element()
}

pub(super) fn native_menu(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("native-settings")
        .label(tr("原生菜单预览"))
        .on_click(cx.listener(|ui, _, w, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("原生菜单"), |ui, w, cx| {
                    let by_size = ui.model().communication.sort_by_size;
                    let focus = w
                        .use_keyed_state("native-focus", cx, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone();
                    div()
                        .id("sort-actions")
                        .track_focus(&focus)
                        .on_action(cx.listener(|ui, _: &ByName, _, cx| {
                            ui.model_mut().communication.sort_by_size = false;
                            cx.notify();
                        }))
                        .on_action(cx.listener(|ui, _: &BySize, _, cx| {
                            ui.model_mut().communication.sort_by_size = true;
                            cx.notify();
                        }))
                        .child(
                            Button::new("show-system-menu")
                                .label(if by_size {
                                    tr("按大小排序")
                                } else {
                                    tr("按名称排序")
                                })
                                .icon("ChevronDown")
                                .on_click(move |event, w, cx| {
                                    focus.focus(w, cx);
                                    NativeMenu::new()
                                        .menu_with_check(
                                            tr("按名称排序"),
                                            !by_size,
                                            Box::new(ByName),
                                        )
                                        .menu_with_check(
                                            tr("按大小排序"),
                                            by_size,
                                            Box::new(BySize),
                                        )
                                        .show(event.position(), w, cx);
                                }),
                        )
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}
