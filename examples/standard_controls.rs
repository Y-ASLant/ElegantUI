//! Review a small import with a scrollable table and a confirmation dialog.
use elegant_ui::{
    self as ui,
    component::{dialog::AlertDialog, scroll::ScrollableElement},
    prelude::*,
};
use kit::{StyledImage as _, component::FocusTrapElement as _};

struct ImportReview {
    imported: bool,
    preview: bool,
    scope: kit::FocusHandle,
    previous: kit::FocusHandle,
}

impl ImportReview {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            imported: false,
            preview: false,
            scope: cx.focus_handle(),
            previous: cx.focus_handle(),
        }
    }

    fn dismiss_preview(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.preview = false;
        self.previous.focus(w, cx);
        cx.notify();
    }
}

impl Render for ImportReview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui::Palette::current(cx);
        let owner = cx.weak_entity();
        let table = Table::new()
            .id("import-table")
            .accessibility_label("导入文件")
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .child(TableHead::new().child("文件名"))
                        .child(TableHead::new().child("格式")),
                ),
            )
            .child(TableBody::new().children((1..=20).map(|i| {
                TableRow::new()
                    .child(TableCell::new().child(format!("画板 {i:02}")))
                    .child(TableCell::new().child("SVG"))
            })));
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .bg(palette.background)
            .text_color(palette.ink)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(ui::icon("FolderIcon", palette.accent))
                    .child(ui::layout::heading(
                        palette,
                        if self.imported {
                            "已导入 20 个文件"
                        } else {
                            "检查导入内容"
                        },
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().child(table).overflow_y_scrollbar()),
            )
            .when(self.preview, |d| {
                d.child(
                    div()
                        .focus_trap("preview-scope", &self.scope)
                        .on_key_down(cx.listener(|s, key: &kit::KeyDownEvent, w, cx| {
                            if key.keystroke.key == "escape" {
                                cx.stop_propagation();
                                s.dismiss_preview(w, cx);
                            }
                        }))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(
                            kit::img("icons/inbox.svg")
                                .size(px(48.))
                                .with_fallback(|| div().child("无法预览").into_any_element()),
                        )
                        .child("画板 01")
                        .child(Button::new("hide").label("关闭预览").on_click(cx.listener(
                            |s, _, w, cx| {
                                s.dismiss_preview(w, cx);
                            },
                        ))),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("preview")
                            .label("查看首项")
                            .track_focus(&self.previous)
                            .on_click(cx.listener(|s, _, w, cx| {
                                s.preview = true;
                                s.scope.focus(w, cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("import")
                            .label("导入")
                            .variant(Tone::Accent)
                            .disabled(self.imported)
                            .on_click(move |_, w, cx| {
                                let owner = owner.clone();
                                w.open_alert_dialog(cx, move |alert: AlertDialog, _, _| {
                                    let owner = owner.clone();
                                    alert
                                        .confirm()
                                        .ok_text("确认导入")
                                        .cancel_text("取消")
                                        .title("确认导入")
                                        .description("将这 20 个文件加入当前工作区？")
                                        .on_ok(move |_, _, cx| {
                                            let _ = owner.update(cx, |s, cx| {
                                                s.imported = true;
                                                cx.notify();
                                            });
                                            true
                                        })
                                });
                            }),
                    ),
            )
    }
}

fn main() {
    kit::application().with_assets(Assets).run(|cx| {
        ui::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        kit::open_window(kit::WindowOptions::default(), cx, |w, cx| {
            ThemeStyle::default().apply(w.appearance().into(), w, cx);
            cx.new(ImportReview::new)
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn dismissing_a_preview_or_confirmation_never_imports() {
    let mut app = kit::TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let model = cx.new(ImportReview::new);
        view = Some(model.clone());
        kit::base::Root::new(model, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(kit::size(px(600.), px(480.)));
    let draw = |cx: &mut kit::VisualTestContext| {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
        })
    };
    let click = |id: &'static str, cx: &mut kit::VisualTestContext| {
        let point = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(point, Default::default());
        draw(cx);
    };
    draw(cx);
    click("button-preview", cx);
    assert!(cx.debug_bounds("button-hide").is_some());
    cx.simulate_keystrokes("escape");
    draw(cx);
    assert!(cx.debug_bounds("button-hide").is_none());
    click("button-import", cx);
    cx.update(|w, cx| assert!(w.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|w, cx| {
        assert!(!w.has_active_dialog(cx));
        assert!(!view.read(cx).imported);
    });
    click("button-import", cx);
    cx.run_until_parked();
    draw(cx);
    cx.update(|w, cx| assert!(w.has_active_dialog(cx)));
    // A focused action activates on release.
    let keystroke =
        cx.update(|_, cx| kit::Keystroke::parse_with_os("enter", cx.platform_info().os).unwrap());
    cx.simulate_event(kit::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(kit::KeyUpEvent { keystroke });
    draw(cx);
    cx.update(|_, cx| assert!(view.read(cx).imported));
}
