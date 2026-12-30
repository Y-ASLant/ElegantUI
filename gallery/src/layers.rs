use super::View;
use super::locale::tr;
use elegant_ui::{
    self as ui, ToastKind, Tone,
    menu::{MenuItem, MenuPage},
    panel::Panel,
};
use gpui_kit::*;
#[derive(Default)]
pub(super) struct State {
    pub(super) menu: Option<SharedString>,
    pub(super) submenu: Option<SharedString>,
    pub(super) tabbed: Option<SharedString>,
    pub(super) checked: bool,
    pub(super) dialog: bool,
    pub(super) side: bool,
}
pub(super) fn flyout(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let title = ui
        .model()
        .examples
        .layers
        .menu
        .clone()
        .unwrap_or_else(|| tr("显示菜单").into());
    ui.btn("open-menu", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new(tr("文档"), tr("文档")).icon("DocumentIcon"),
                    MenuItem::new(tr("文件夹"), tr("文件夹")).icon("FolderIcon"),
                    MenuItem::new("cloud", tr("云端")).disabled(true),
                    MenuItem::new(tr("下载"), tr("下载"))
                        .icon("DownloadIcon")
                        .divider_before(),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().examples.layers.menu = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn submenu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let title = ui
        .model()
        .examples
        .layers
        .submenu
        .clone()
        .unwrap_or_else(|| tr("选择格式").into());
    ui.btn("open-submenu", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new("export", tr("导出"))
                        .icon("DownloadIcon")
                        .submenu(vec![
                            MenuItem::new("image", tr("图像")).submenu(vec![
                                MenuItem::new("PNG", "PNG"),
                                MenuItem::new("JPEG", "JPEG"),
                            ]),
                            MenuItem::new("PDF", "PDF"),
                        ]),
                    MenuItem::new(tr("原始文件"), tr("原始文件")),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().examples.layers.submenu = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn tabbed_menu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let title = ui
        .model()
        .examples
        .layers
        .tabbed
        .clone()
        .unwrap_or_else(|| tr("显示选项").into());
    ui.btn("open-tabbed", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new("view", tr("视图"))
                        .icon("PanelIcon")
                        .page(MenuPage::new(
                            tr("布局"),
                            vec![
                                MenuItem::new(tr("平铺"), tr("平铺")).icon("AppsIcon"),
                                MenuItem::new(tr("列表"), tr("列表")).icon("ListIcon"),
                            ],
                        ))
                        .page(MenuPage::new(
                            tr("排序"),
                            vec![
                                MenuItem::new(tr("按名称"), tr("按名称")).icon("SortAscendingIcon"),
                                MenuItem::new(tr("按时间"), tr("按时间")).icon("TimerIcon"),
                            ],
                        )),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().examples.layers.tabbed = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn context_menu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = |ui: &mut View, pos, win: &mut Window, cx: &mut Context<View>| {
        let checked = ui.model().examples.layers.checked;
        ui.show_menu(
            pos,
            vec![
                MenuItem::new("details", tr("显示详情")).checked(checked),
                MenuItem::new("about", tr("说明")).icon("InfoIcon"),
            ],
            win,
            cx,
            move |ui, key, _, _| {
                if key == "details" {
                    ui.model_mut().examples.layers.checked = !checked;
                } else {
                    ui.notify_toast(ToastKind::Info, tr("可以使用鼠标或键盘选择一项"));
                }
            },
        );
    };
    ui.btn(
        "context",
        if ui.model().examples.layers.checked {
            tr("已显示详情")
        } else {
            tr("右键试试")
        },
        Some("MoreIcon"),
        Tone::Plain,
    )
    .on_mouse_down(
        MouseButton::Right,
        cx.listener(move |ui, e: &MouseDownEvent, win, cx| {
            show(ui, e.position, win, cx);
            cx.stop_propagation();
        }),
    )
    .on_click(
        cx.listener(move |ui, event: &ClickEvent, win, cx| show(ui, event.position(), win, cx)),
    )
    .into_any_element()
}

pub(super) fn modal(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn(
        "open-dialog",
        tr("提醒偏好"),
        Some("PanelIcon"),
        Tone::Plain,
    )
    .on_click(cx.listener(|ui, _, window, cx| {
        ui.show_panel(
            Panel::<super::Gallery>::new(tr("提醒偏好"), |ui, window, cx| {
                let p = ui.palette();
                div().flex().flex_col().gap_4().child(ui::layout::setting(
                    p,
                    "BellIcon",
                    tr("显示提醒"),
                    tr("关闭面板后保留本次选择"),
                    ui.switch(
                        "alerts",
                        tr("提醒"),
                        ui.model().examples.layers.dialog,
                        false,
                        |ui, value, _, _| ui.model_mut().examples.layers.dialog = value,
                        window,
                        cx,
                    ),
                ))
            })
            .footer(|ui, _, cx| {
                ui.btn("done", tr("完成"), None, Tone::Accent)
                    .min_w(px(96.))
                    .on_click(cx.listener(|ui, _, window, cx| ui.dismiss_panel(window, cx)))
            })
            .on_enter(|ui, w, cx| ui.dismiss_panel(w, cx)),
            window,
            cx,
        );
    }))
    .into_any_element()
}

pub(super) fn sheet(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("open-side", tr("打开侧栏"), Some("PanelIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, window, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("打开侧栏"), |ui, window, cx| {
                    let p = ui.palette();
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(ui::layout::setting(
                            p,
                            "BellIcon",
                            tr("显示提醒"),
                            tr("关闭面板后保留本次选择"),
                            ui.switch(
                                "alerts",
                                tr("提醒"),
                                ui.model().examples.layers.side,
                                false,
                                |ui, value, _, _| ui.model_mut().examples.layers.side = value,
                                window,
                                cx,
                            ),
                        ))
                        .child(div().flex().justify_end().child(
                            ui.btn("done", tr("完成"), None, Tone::Accent).on_click(
                                cx.listener(|ui, _, window, cx| ui.dismiss_panel(window, cx)),
                            ),
                        ))
                })
                .sheet()
                .width(px(380.)),
                window,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn scrim(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("scrim", tr("显示遮罩"), None, Tone::Plain)
        .on_click(cx.listener(|ui, _, window, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("预览遮罩"), |_, _, _| {
                    div().child(tr("单击遮罩可关闭此窗口。"))
                })
                .width(px(320.))
                .close_on_outside(true),
                window,
                cx,
            );
        }))
        .into_any_element()
}
