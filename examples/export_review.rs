//! A local export preview. No files are written.
use elegant_ui::{self as ui, component::dialog, prelude::*};

struct Review {
    format: SharedString,
    scale: usize,
    applied: Option<String>,
}

impl Render for Review {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let summary = format!("{} · {}×", self.format.to_uppercase(), self.scale + 1);
        let message = summary.clone();
        let owner = cx.weak_entity();
        let review = Dialog::new("确认预设", move |_, _| {
            div().child(format!("保存本次预览设置  {message}"))
        })
        .centered()
        .max_w(px(380.))
        .overlay_closable(false)
        .footer(|_, _| {
            dialog::DialogFooter::new()
                .child(dialog::DialogClose::new().trigger(|b| b.label("取消")))
                .child(
                    dialog::DialogAction::new()
                        .child(Button::new("apply").label("应用").variant(Tone::Accent)),
                )
        })
        .on_ok(move |_, _, cx| {
            let _ = owner.update(cx, |s, cx| {
                s.applied = Some(summary.clone());
                cx.notify();
            });
            true
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .p_6()
            .gap_4()
            .bg(p.background)
            .text_color(p.ink)
            .child(ui::layout::heading(p, "导出预览"))
            .child(
                StepIndicator::new("steps")
                    .items(["选择格式", "确认预设"].map(|s| StepperItem::new().child(s)))
                    .selected_index(usize::from(self.applied.is_some())),
            )
            .child(
                SettingCard::new("format", "文件格式").control(
                    Select::new("output")
                        .label("文件格式")
                        .menu_width(px(240.))
                        .search_placeholder("输入格式或关键词")
                        .highlight_matches(true)
                        .empty(|_, _| div().child("无匹配格式"))
                        .item("png", "PNG 位图")
                        .item_disabled("pdf", "PDF 文档", true)
                        .item("svg", "SVG 矢量图")
                        .item("webp", "WebP 位图")
                        .selected(self.format.clone())
                        .on_change(cx.listener(|s, key: &SharedString, _, cx| {
                            s.format = key.clone();
                            s.applied = None;
                            cx.notify();
                        })),
                ),
            )
            .child(
                SettingCard::new("scale", "缩放倍数").control(
                    RadioButtonGroup::horizontal("ratio")
                        .children(
                            ["1×", "2×", "3×"].map(|label| GroupRadio::new(label).label(label)),
                        )
                        .selected_index(Some(self.scale))
                        .on_change(cx.listener(|s, index: &usize, _, cx| {
                            s.scale = *index;
                            s.applied = None;
                            cx.notify();
                        })),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_color(p.muted)
                            .child(self.applied.as_ref().map_or_else(
                                || "仅在当前窗口预览".into(),
                                |value| format!("已应用  {value}"),
                            )),
                    )
                    .child(
                        review.trigger(
                            Button::new("review")
                                .label("检查设置")
                                .variant(Tone::Accent),
                        ),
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
        let options = kit::WindowOptions {
            window_bounds: Some(kit::WindowBounds::centered(
                None,
                kit::size(px(500.), px(400.)),
                cx,
            )),
            ..Default::default()
        };
        kit::open_window(options, cx, |w, cx| {
            ThemeStyle::default().apply(w.appearance().into(), w, cx);
            cx.new(|_| Review {
                format: "png".into(),
                scale: 0,
                applied: None,
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn export_selection_is_applied_only_after_confirmation() {
    let mut app = kit::TestAppContext::single();
    app.update(ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut handle = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let view = cx.new(|_| Review {
            format: "png".into(),
            scale: 0,
            applied: None,
        });
        handle = Some(view.clone());
        kit::base::Root::new(view, w, cx)
    });
    let handle = handle.unwrap();
    let draw = |cx: &mut kit::VisualTestContext| {
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            w.draw(cx).clear(cx);
        })
    };
    let click = |id: &'static str, cx: &mut kit::VisualTestContext| {
        let p = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(p, Default::default());
        draw(cx);
    };
    cx.simulate_resize(kit::size(px(500.), px(400.)));
    draw(cx);
    click("select-trigger", cx);
    cx.simulate_input("svg");
    draw(cx);
    cx.simulate_keystrokes("enter");
    draw(cx);
    cx.update(|_, cx| assert_eq!(handle.read(cx).format.as_ref(), "svg"));
    click("button-review", cx);
    cx.update(|w, cx| assert!(w.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    draw(cx);
    cx.update(|w, cx| {
        assert!(!w.has_active_dialog(cx));
        assert!(handle.read(cx).applied.is_none());
    });
    click("button-review", cx);
    click("button-apply", cx);
    cx.update(|w, cx| {
        assert!(!w.has_active_dialog(cx));
        assert_eq!(handle.read(cx).applied.as_deref(), Some("SVG · 1×"));
    });
}
