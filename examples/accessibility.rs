//! A small, side-effect-free form for testing the native input method, focus,
//! screen readers and touch. All state belongs to the window.
use elegant_ui::{self as ui, gesture::Divider, prelude::*};

struct Document {
    name: Entity<InputState>,
    format: SharedString,
    notify: bool,
    invalid: bool,
    status: SharedString,
    saves: usize,
    changes: usize,
    choices: usize,
    popup: bool,
    divider: Divider,
    scroll: kit::ScrollHandle,
    english: bool,
}

impl Document {
    fn new(english: bool, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(w, cx));
        name.update(cx, |field, cx| field.focus(w, cx));
        Self {
            name,
            format: "png".into(),
            notify: true,
            invalid: false,
            status: "".into(),
            saves: 0,
            changes: 0,
            choices: 0,
            popup: false,
            divider: Divider::new(164., 100., 240.),
            scroll: kit::ScrollHandle::new(),
            english,
        }
    }

    fn label(&self, zh: &'static str, en: &'static str) -> &'static str {
        if self.english { en } else { zh }
    }

    fn save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value();
        self.invalid = name.trim().is_empty();
        if self.invalid {
            self.name.update(cx, |field, cx| field.focus(w, cx));
            self.status = self.label("请输入文档名称", "Enter a document name").into();
        } else {
            self.saves += 1;
            self.status = format!(
                "{} · {} · {} · {}",
                self.label("已保存", "Saved"),
                self.saves,
                name,
                self.format.to_uppercase()
            )
            .into();
            if self.notify {
                Toast::new(self.label("文档设置已保存", "Document settings saved"))
                    .variant(ToastKind::Success)
                    .show(w, cx);
            }
        }
        cx.notify();
    }

    fn panes(&self, p: Palette, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let list = self.label("文档", "Document");
        let pane = || {
            div()
                .rounded(design::radius::control())
                .min_w_0()
                .p_2()
                .bg(p.layer)
        };
        let owner = cx.weak_entity();
        let divider = ui::gesture::split("documents", p, w, cx, move |event, _, cx| {
            let _ = owner.update(cx, |view, cx| {
                view.divider.drag(event);
                cx.notify();
            });
        });
        div()
            .flex()
            .w_full()
            .h(px(128.))
            .child(
                pane()
                    .id("documents")
                    .debug_selector(|| "documents-list".into())
                    .flex_1()
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .children((1..=30).map(|n| {
                        div()
                            .h(design::control_height(ControlSize::Medium))
                            .child(format!("{list} {n:02}"))
                    })),
            )
            .child(divider)
            .child(pane().w(self.divider.width()).child(self.label(
                "拖动分隔条，或聚焦后用方向键调整。",
                "Drag the divider or focus it and press an arrow key.",
            )))
    }
}

impl Render for Document {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let name = self.label("文档名称", "Document name");
        let format = self.label("文件格式", "File format");
        let notify = self.label("保存后提醒", "Notify after saving");
        let english = self.english;
        let mut status = LiveRegion::new("result", self.status.clone());
        if self.invalid {
            status = status.assertive();
        }
        div()
            .id("document-form")
            .size_full()
            .overflow_y_scroll()
            .bg(p.background)
            .text_color(p.ink)
            .p_5()
            .child(
                layout::column()
                    .w_full()
                    .gap_3()
                    .child(layout::heading(
                        p,
                        self.label("文档设置", "Document settings"),
                    ))
                    .child(
                        layout::column().child(name).child(
                            div().debug_selector(|| "name-field".into()).child(
                                TextField::new(&self.name)
                                    .label(name)
                                    .accessibility_id("document-name")
                                    .invalid(self.invalid)
                                    .placeholder(self.label("输入名称", "Enter a name"))
                                    .on_change(cx.listener(|view, _, _, cx| {
                                        view.changes += 1;
                                        view.invalid = false;
                                        view.status = "".into();
                                        cx.notify();
                                    }))
                                    .on_event(cx.listener(|view, event: &InputEvent, w, cx| {
                                        if matches!(event, InputEvent::PressEnter { .. }) {
                                            view.save(w, cx);
                                        }
                                    })),
                            ),
                        ),
                    )
                    .child(
                        layout::row_for(cx).justify_between().child(format).child(
                            Select::new("format")
                                .label(format)
                                .accessibility_id("document-format")
                                .item("png", "PNG")
                                .item_disabled("pdf", "PDF", true)
                                .item("svg", "SVG")
                                .selected(self.format.clone())
                                .on_open_change(cx.listener(|view, open: &bool, _, cx| {
                                    view.popup = *open;
                                    cx.notify();
                                }))
                                .on_change(cx.listener(|view, value: &SharedString, _, cx| {
                                    view.format = value.clone();
                                    view.choices += 1;
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        layout::row_for(cx).justify_between().child(notify).child(
                            div().debug_selector(|| "notify-control".into()).child(
                                Switch::new("notify")
                                    .label(notify)
                                    .accessibility_id("document-notify")
                                    .bind(self, cx, |view| &mut view.notify),
                            ),
                        ),
                    )
                    .child(self.panes(p, w, cx))
                    .child(
                        layout::row_for(cx).justify_end().child(
                            div().debug_selector(|| "save-action".into()).child(
                                Button::new("save")
                                    .label(if english { "Save" } else { "保存" })
                                    .accessibility_id("document-save")
                                    .variant(Tone::Accent)
                                    .on_click(cx.listener(|view, _, w, cx| view.save(w, cx))),
                            ),
                        ),
                    )
                    .child(
                        div()
                            .min_h(design::control_height(ControlSize::Small))
                            .text_color(if self.invalid { p.danger } else { p.ink })
                            .child(status),
                    ),
            )
    }
}

fn main() {
    let english = std::env::args().any(|arg| arg == "--english");
    let mut theme = ThemeStyle::default();
    theme.high_contrast = std::env::args().any(|arg| arg == "--contrast");
    ElegantApp::new()
        .size(600., 516.)
        .title(if english {
            "ElegantUI · Document settings"
        } else {
            "ElegantUI · 文档设置"
        })
        .locale(if english { "en" } else { "zh-CN" })
        .style(theme)
        .run(move |w, cx| Document::new(english, w, cx));
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::*;
    use kit::{
        EntityInputHandler, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext,
        point, size,
    };

    pub(super) fn session(
        app: &mut TestAppContext,
        english: bool,
    ) -> (Entity<Document>, &mut VisualTestContext) {
        app.update(ui::init);
        app.update(|cx| {
            set_locale(if english { "en" } else { "zh-CN" }, cx);
            set_reduce_motion(true, cx);
        });
        let mut document = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let view = cx.new(|cx| Document::new(english, w, cx));
            document = Some(view.clone());
            kit::base::Root::new(view, w, cx)
        });
        cx.simulate_resize(size(px(600.), px(516.)));
        cx.simulate_accessibility_activation();
        draw(cx);
        (document.unwrap(), cx)
    }

    pub(super) fn draw(cx: &mut VisualTestContext) {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
        });
    }

    // Only the opt-in, synthetic fixture is exported. No desktop input or
    // system clipboard content is read by this test.
    fn check_status(w: &Window, expected: &str, stage: &str) {
        let raw = w.debug_a11y_tree_json().unwrap();
        let tree: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        assert_eq!(
            nodes
                .values()
                .filter(|n| n["aria"]["role"] == "Status" && n["aria"]["label"] == expected)
                .count(),
            1
        );
        if let Some(dir) = std::env::var_os("ELEGANT_A11Y_REPORT_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(format!("{stage}.json")), raw).unwrap();
        }
    }

    fn tap(cx: &mut VisualTestContext, id: u64, selector: &'static str, cancel: bool) {
        let position = cx.debug_bounds(selector).expect(selector).center();
        for phase in [
            TouchPhase::Started,
            if cancel {
                TouchPhase::Cancelled
            } else {
                TouchPhase::Ended
            },
        ] {
            cx.simulate_event(TouchEvent {
                id: TouchId(id),
                phase,
                position,
                ..Default::default()
            });
            draw(cx);
        }
    }

    #[test]
    fn composing_across_redraw_and_scale_changes_emits_one_committed_change() {
        let mut app = TestAppContext::single();
        let (view, cx) = session(&mut app, true);
        let name = cx.update(|_, cx| view.read(cx).name.clone());
        for (text, dpi) in [("ni", 1.), ("你", 1.25), ("你好", 1.5), ("你好🦀", 2.)] {
            cx.update(|w, cx| {
                name.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(None, text, None, w, cx);
                    assert_eq!(
                        input.marked_text_range(w, cx),
                        Some(0..text.encode_utf16().count())
                    );
                })
            });
            cx.simulate_scale_factor_change(dpi);
            draw(cx);
            cx.update(|w, cx| {
                assert!(name.read(cx).focus_handle(cx).is_focused(w));
                assert_eq!(view.read(cx).changes, 0);
                assert_eq!(view.read(cx).saves, 0);
            });
        }
        cx.update(|w, cx| {
            name.update(cx, |input, cx| {
                input.unmark_text(w, cx);
                input.unmark_text(w, cx);
            })
        });
        draw(cx);
        cx.update(|_, cx| {
            assert_eq!(name.read(cx).value().as_ref(), "你好🦀");
            assert_eq!(view.read(cx).changes, 1);
        });
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).saves, 1));
    }

    #[test]
    fn pasted_unicode_survives_repeated_cancel_and_is_undone_as_one_edit() {
        use kit::component::input::{Paste, Undo};
        let mut app = TestAppContext::single();
        let (view, cx) = session(&mut app, true);
        let name = cx.update(|_, cx| view.read(cx).name.clone());
        let text = "库存🙂・帳票 · Report ".repeat(64);
        // TestAppContext has an isolated clipboard, separate from the desktop.
        cx.write_to_clipboard(kit::ClipboardItem::new_string(text.clone()));
        cx.dispatch_action(Paste);
        draw(cx);
        for (preedit, scale) in [("拼音", 1.), ("にほん", 1.25), ("한국어", 1.5), ("🙂", 2.)]
        {
            cx.update(|w, cx| {
                assert_eq!(name.read(cx).value().as_ref(), text);
                name.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(None, preedit, None, w, cx);
                });
            });
            cx.simulate_scale_factor_change(scale);
            draw(cx);
            cx.simulate_keystrokes("enter escape");
            draw(cx);
            cx.update(|w, cx| {
                let input = name.read(cx);
                assert!(!input.is_composing());
                assert!(input.focus_handle(cx).is_focused(w));
                assert_eq!(input.value().as_ref(), text);
                assert_eq!(view.read(cx).saves, 0);
            });
        }
        cx.dispatch_action(Undo);
        draw(cx);
        cx.update(|w, cx| {
            let i = name.read(cx);
            assert!(i.value().is_empty());
            assert!(!i.is_composing(), "undo resurrected a marked range");
            assert!(i.focus_handle(cx).is_focused(w));
            assert_eq!(view.read(cx).changes, 2);
        });
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|w, cx| {
            assert_eq!(view.read(cx).changes, 2);
            assert!(view.read(cx).invalid);
            assert_eq!(view.read(cx).saves, 0);
            check_status(w, "Enter a document name", "name-error");
        });
        cx.simulate_input("approved");
        draw(cx);
        cx.simulate_keystrokes("enter");
        draw(cx);
        cx.update(|w, cx| {
            let model = view.read(cx);
            assert_eq!(model.saves, 1);
            check_status(w, "Saved · 1 · approved · PNG", "name-saved");
        });
    }

    #[test]
    fn tap_cancel_and_key_confirmation_preserve_the_selection_and_focus() {
        let mut app = TestAppContext::single();
        let (view, cx) = session(&mut app, true);
        for (id, cancelled, enabled) in [(1, true, true), (2, false, false)] {
            tap(cx, id, "notify-control", cancelled);
            cx.update(|w, cx| {
                assert_eq!(view.read(cx).notify, enabled);
                let tree: serde_json::Value =
                    serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
                let aria = tree["nodes"]
                    .as_object()
                    .unwrap()
                    .values()
                    .map(|n| &n["aria"])
                    .find(|node| node["label"] == "Notify after saving")
                    .unwrap();
                assert_eq!(aria["role"], "Switch");
                assert_eq!(aria["toggled"], if enabled { "True" } else { "False" });
                // Narrator already voices the Toggle state. Repeating it in the
                // description produces a second announcement on focus and change.
                assert!(aria["description"].is_null(), "{aria}");
            });
        }
        tap(cx, 3, "select-trigger", false);
        assert!(cx.update(|_, cx| view.read(cx).popup));
        cx.simulate_keystrokes("down escape");
        draw(cx);
        cx.update(|w, cx| {
            let model = view.read(cx);
            assert!(!model.popup);
            assert_eq!(model.choices, 0);
            assert_eq!(model.format.as_ref(), "png");
            assert!(w.focused(cx).is_some());
        });
        cx.simulate_keystrokes("enter");
        draw(cx);
        assert!(cx.update(|_, cx| view.read(cx).popup));
        cx.simulate_keystrokes("down enter");
        draw(cx);
        cx.update(|_, cx| {
            let model = view.read(cx);
            assert_eq!(model.format.as_ref(), "svg");
            assert_eq!(model.choices, 1);
        });
        tap(cx, 4, "save-action", false);
        cx.update(|w, cx| {
            let model = view.read(cx);
            assert!(model.invalid);
            assert_eq!(model.saves, 0);
            assert!(model.name.read(cx).focus_handle(cx).is_focused(w));
        });
    }

    #[test]
    fn splitter_has_an_accessible_name_and_keyboard_and_touch_agree() {
        let mut app = TestAppContext::single();
        let (view, cx) = session(&mut app, true);
        let width = |cx: &mut VisualTestContext| cx.update(|_, cx| view.read(cx).divider.width());
        cx.update(|w, _| {
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let nodes = tree["nodes"].as_object().unwrap();
            for name in [
                "Document name",
                "File format",
                "Notify after saving",
                "Resize panes",
                "Save",
            ] {
                assert!(
                    nodes.values().any(|n| n["aria"]["label"] == name),
                    "{name}: {nodes:?}"
                );
            }
        });
        let initial = width(cx);
        for _ in 0..8 {
            cx.simulate_keystrokes("tab");
            draw(cx);
            cx.simulate_keystrokes("left");
            draw(cx);
            if width(cx) != initial {
                break;
            }
        }
        assert_eq!(width(cx), initial + px(8.));
        cx.simulate_keystrokes("shift-right");
        draw(cx);
        assert_eq!(width(cx), initial + px(7.));
        let start = cx.debug_bounds("divider-documents").unwrap().center();
        for (phase, dx) in [
            (TouchPhase::Started, 0.),
            (TouchPhase::Moved, 37.),
            (TouchPhase::Cancelled, 37.),
        ] {
            cx.simulate_event(TouchEvent {
                id: TouchId(12),
                phase,
                position: start + point(px(dx), px(0.)),
                ..Default::default()
            });
            draw(cx);
            let expected = if phase == TouchPhase::Moved {
                initial - px(30.)
            } else {
                initial + px(7.)
            };
            assert_eq!(width(cx), expected);
        }
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod focus_tests {
    use super::*;
    #[test]
    fn select_reports_the_keyboard_cursor_without_committing_it() {
        let mut app = kit::TestAppContext::single();
        let (view, cx) = super::tests::session(&mut app, true);
        let focus = |cx: &mut kit::VisualTestContext| {
            super::tests::draw(cx);
            cx.update(|w, _| {
                let tree: serde_json::Value =
                    serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
                let name = |key: &str| {
                    tree[key]
                        .as_str()
                        .and_then(|id| tree["nodes"][id]["aria"]["label"].as_str())
                        .unwrap_or("")
                        .to_owned()
                };
                (name("gpui_focus"), name("active_descendant_focus"))
            })
        };
        assert_eq!(focus(cx).0, "Document name");
        cx.simulate_keystrokes("tab");
        assert_eq!(focus(cx).0, "File format");
        cx.simulate_keystrokes("enter");
        super::tests::draw(cx);
        cx.simulate_keystrokes("down");
        let (label, active) = focus(cx);
        assert_eq!(label, "File format");
        assert_eq!(active, "SVG");
        cx.update(|w, _| {
            let tree: serde_json::Value =
                serde_json::from_str(&w.debug_a11y_tree_json().unwrap()).unwrap();
            let nodes = tree["nodes"].as_object().unwrap();
            for (index, label) in ["PNG", "PDF", "SVG"].iter().enumerate() {
                let aria = nodes
                    .values()
                    .map(|n| &n["aria"])
                    .find(|node| node["label"] == *label)
                    .expect("visible option");
                assert_eq!(aria["position_in_set"], index, "{label}");
                assert_eq!(aria["size_of_set"], 3);
            }
        });
        assert_eq!(cx.update(|_, cx| view.read(cx).choices), 0);
        cx.simulate_keystrokes("escape");
        assert_eq!(focus(cx), ("File format".into(), String::new()));
        cx.simulate_keystrokes("tab");
        assert_eq!(focus(cx).0, "Notify after saving");
        cx.simulate_keystrokes("tab");
        assert_eq!(focus(cx).0, "Resize panes");
        cx.simulate_keystrokes("tab");
        assert_eq!(focus(cx).0, "Save");
    }
}
