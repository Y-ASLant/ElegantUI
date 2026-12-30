use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use super::models::domain::TaskForm;
use elegant_ui::{
    ToastKind, Tone,
    dialogs::{self, FontChooser},
    layout,
    panel::Panel,
};
use gpui_kit::*;

pub(super) struct State {
    fonts: Option<Entity<FontChooser>>,
    task: Entity<TaskForm>,
    _submit: Subscription,
    checked: bool,
    hidden: bool,
    report: bool,
    kept: bool,
    can_close: bool,
    tab: usize,
}
impl State {
    pub(super) fn new(win: &mut Window, cx: &mut Context<View>) -> Self {
        let task = cx.new(|cx| TaskForm::new(win, cx));
        let submit = cx.subscribe(&task, |ui, _, request, cx| {
            let message = local_fmt!(
                "已检查 {}，没有执行任何程序",
                "Checked {}. No program was run.",
                request.target()
            );
            ui.notify_toast(ToastKind::Success, message);
            cx.notify();
        });
        Self {
            fonts: None,
            task,
            _submit: submit,
            checked: false,
            hidden: false,
            report: false,
            kept: false,
            can_close: false,
            tab: 0,
        }
    }
}

pub(super) fn fonts(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("fonts", tr("选择字体"), Some("FontFamilyIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let fonts = ui
                .model_mut()
                .dialogs
                .fonts
                .get_or_insert_with(|| cx.new(|cx| FontChooser::new(win, cx)))
                .clone();
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("字体预览"), move |_, _, _| fonts.clone())
                    .width(px(616.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn task(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("task", tr("任务表单"), Some("RunTaskIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("任务表单"), |ui, win, cx| {
                let _ = (win, cx);
                ui.model().dialogs.task.clone()
            });
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn locks(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("locks", tr("文件占用报告"), Some("LockIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("文件占用报告"), |ui, _, _| {
                let p = ui.palette();
                let released = ui.model().dialogs.checked;
                let rows = vec![
                    (tr("文件").into(), tr("设计稿.svg").into()),
                    (
                        tr("状态").into(),
                        if released {
                            tr("可用")
                        } else {
                            tr("被占用")
                        }
                        .into(),
                    ),
                    (
                        tr("持有者").into(),
                        if released {
                            tr("无")
                        } else {
                            tr("设计工具")
                        }
                        .into(),
                    ),
                ];
                dialogs::facts(p, rows)
            })
            .footer(|ui, _, cx| {
                let recheck = ui
                    .btn("recheck", tr("重新检查"), Some("RefreshIcon"), Tone::Plain)
                    .on_click(cx.listener(|ui, _, _, cx| {
                        let checked = &mut ui.model_mut().dialogs.checked;
                        *checked = !*checked;
                        cx.notify();
                    }));
                dialogs::info_actions(ui, recheck, cx)
            })
            .on_enter(|ui, w, cx| ui.dismiss_panel(w, cx));
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn hide_tray(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("hide-tray", tr("托盘可见性"), Some("TrayIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("托盘可见性"), |ui, win, cx| {
                let p = ui.palette();
                let value = ui.model().dialogs.hidden;
                let choice = ui.switch(
                    "hidden",
                    tr("隐藏托盘图标"),
                    value,
                    false,
                    |ui, v, _, _| ui.model_mut().dialogs.hidden = v,
                    win,
                    cx,
                );
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(layout::panel(p).child(layout::setting(
                        p,
                        "TrayIcon",
                        tr("隐藏托盘图标"),
                        tr("隐藏后可通过快捷键再次打开窗口"),
                        choice,
                    )))
            })
            .footer(|ui, _, cx| {
                dialogs::actions(
                    ui,
                    tr("确认"),
                    Tone::Accent,
                    |ui, win, cx| {
                        ui.dismiss_panel(win, cx);
                        ui.notify_toast(ToastKind::Info, tr("已确认示例选项，未更改系统"));
                    },
                    cx,
                )
            });
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn exit_prompt(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn(
        "close-behavior",
        tr("关闭行为"),
        Some("PanelIcon"),
        Tone::Plain,
    )
    .on_click(cx.listener(|ui, _, win, cx| {
        let panel = Panel::<super::Gallery>::new(tr("关闭行为"), |ui, win, cx| {
            let p = ui.palette();
            let value = ui.model().dialogs.can_close;
            let choice = ui.switch(
                "can_close",
                tr("关闭时退出"),
                value,
                false,
                |ui, v, _, _| ui.model_mut().dialogs.can_close = v,
                win,
                cx,
            );
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(layout::panel(p).child(layout::setting(
                    p,
                    "PanelIcon",
                    tr("关闭时退出"),
                    tr("关闭此开关则默认隐藏到托盘"),
                    choice,
                )))
        })
        .footer(|ui, _, cx| {
            dialogs::actions(
                ui,
                tr("应用"),
                Tone::Accent,
                |ui, win, cx| {
                    ui.dismiss_panel(win, cx);
                    ui.notify_toast(ToastKind::Info, tr("已确认示例选项，未更改系统"));
                },
                cx,
            )
        });
        ui.show_panel(panel, win, cx);
    }))
    .into_any_element()
}

pub(super) fn cleanup(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("clean", tr("清理选项"), Some("ArchiveIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("清理选项"), |ui, win, cx| {
                let p = ui.palette();
                let value = ui.model().dialogs.kept;
                let choice = ui.switch(
                    "kept",
                    tr("保留偏好设置"),
                    value,
                    false,
                    |ui, v, _, _| ui.model_mut().dialogs.kept = v,
                    win,
                    cx,
                );
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(layout::panel(p).child(layout::setting(
                        p,
                        "ArchiveIcon",
                        tr("保留偏好设置"),
                        tr("保留界面语言、配色与布局"),
                        choice,
                    )))
            })
            .footer(|ui, _, cx| {
                dialogs::actions(
                    ui,
                    tr("确认选项"),
                    Tone::Accent,
                    |ui, win, cx| {
                        ui.dismiss_panel(win, cx);
                        ui.notify_toast(ToastKind::Info, tr("已确认示例选项，未更改系统"));
                    },
                    cx,
                )
            });
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn support(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("support", tr("支持报告"), Some("BugIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("支持报告"), |ui, win, cx| {
                let details = ui.model().dialogs.report;
                let p = ui.palette();
                let flag = ui.toggle(
                    "attach",
                    tr("包含示例数据"),
                    details,
                    false,
                    |ui, v, _, _| ui.model_mut().dialogs.report = v,
                    win,
                    cx,
                );
                let text = report_text(details);
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(layout::setting(
                        p,
                        "DocumentIcon",
                        tr("包含示例数据"),
                        tr("仅追加固定的演示文字"),
                        flag,
                    ))
                    .child(layout::panel(p).p_3().h(px(148.)).child(text))
            })
            .footer(|ui, _, cx| {
                dialogs::actions(
                    ui,
                    tr("复制报告"),
                    Tone::Accent,
                    move |ui, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(report_text(
                            ui.model().dialogs.report,
                        )));
                        ui.notify_toast(ToastKind::Success, tr("报告已复制"));
                        cx.notify();
                    },
                    cx,
                )
            });
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

pub(super) fn property_sheet(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("properties", tr("属性页"), Some("ListIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            let panel = Panel::<super::Gallery>::new(tr("属性页"), |ui, win, cx| {
                let owner = cx.weak_entity();
                let i = ui.model().dialogs.tab;
                let nav = layout::navigation(
                    "sheet-tabs",
                    if gallery_english() {
                        &[
                            ("main", "General", "DocumentIcon"),
                            ("values", "Resources", "GaugeIcon"),
                        ]
                    } else {
                        &[
                            ("main", "常规", "DocumentIcon"),
                            ("values", "资源", "GaugeIcon"),
                        ]
                    },
                    i,
                    layout::Placement::Top,
                    win,
                    cx,
                    move |i, _, cx| {
                        let _ = owner.update(cx, |ui, cx| {
                            ui.model_mut().dialogs.tab = i;
                            cx.notify();
                        });
                    },
                );
                let pairs = if i == 0 {
                    [
                        (tr("名称"), tr("设计工具")),
                        (tr("类型"), tr("本地示例")),
                        (tr("状态"), tr("运行中")),
                    ]
                } else {
                    [
                        (tr("内存"), "126 MB"),
                        (tr("线程"), "12"),
                        (tr("句柄"), "42"),
                    ]
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(nav)
                    .child(dialogs::facts(
                        ui.palette(),
                        pairs
                            .map(|(name, value)| (name.into(), value.into()))
                            .to_vec(),
                    ))
            });
            ui.show_panel(panel, win, cx);
        }))
        .into_any_element()
}

fn report_text(details: bool) -> String {
    let mut text = tr("ElegantUI · 演示报告").to_owned();
    if details {
        text.push_str(tr("\n界面布局    网格\n示例数据    12 项\n状态    正常"));
    }
    text
}
