use super::View;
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
        .layers
        .menu
        .clone()
        .unwrap_or_else(|| "显示菜单".into());
    ui.btn("open-menu", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new("文档", "文档").icon("DocumentIcon"),
                    MenuItem::new("文件夹", "文件夹").icon("FolderIcon"),
                    MenuItem::new("cloud", "云端").disabled(true),
                    MenuItem::new("下载", "下载")
                        .icon("DownloadIcon")
                        .divider_before(),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().layers.menu = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn submenu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let title = ui
        .model()
        .layers
        .submenu
        .clone()
        .unwrap_or_else(|| "选择格式".into());
    ui.btn("open-submenu", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new("export", "导出")
                        .icon("DownloadIcon")
                        .submenu(vec![
                            MenuItem::new("image", "图像").submenu(vec![
                                MenuItem::new("PNG", "PNG"),
                                MenuItem::new("JPEG", "JPEG"),
                            ]),
                            MenuItem::new("PDF", "PDF"),
                        ]),
                    MenuItem::new("原始文件", "原始文件"),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().layers.submenu = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn tabbed_menu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let title = ui
        .model()
        .layers
        .tabbed
        .clone()
        .unwrap_or_else(|| "显示选项".into());
    ui.btn("open-tabbed", title, Some("ChevronDown"), Tone::Plain)
        .on_click(cx.listener(|ui, event: &ClickEvent, window, cx| {
            ui.show_menu(
                event.position(),
                vec![
                    MenuItem::new("view", "视图")
                        .icon("PanelIcon")
                        .page(MenuPage::new(
                            "布局",
                            vec![
                                MenuItem::new("平铺", "平铺").icon("AppsIcon"),
                                MenuItem::new("列表", "列表").icon("ListIcon"),
                            ],
                        ))
                        .page(MenuPage::new(
                            "排序",
                            vec![
                                MenuItem::new("按名称", "按名称").icon("SortAscendingIcon"),
                                MenuItem::new("按时间", "按时间").icon("TimerIcon"),
                            ],
                        )),
                ],
                window,
                cx,
                |ui, key, _, _| ui.model_mut().layers.tabbed = Some(key),
            );
        }))
        .into_any_element()
}

pub(super) fn context_menu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = |ui: &mut View, pos, win: &mut Window, cx: &mut Context<View>| {
        let checked = ui.model().layers.checked;
        ui.show_menu(
            pos,
            vec![
                MenuItem::new("details", "显示详情").checked(checked),
                MenuItem::new("about", "说明").icon("InfoIcon"),
            ],
            win,
            cx,
            move |ui, key, _, _| {
                if key == "details" {
                    ui.model_mut().layers.checked = !checked;
                } else {
                    ui.notify_toast(ToastKind::Info, "可以使用鼠标或键盘选择一项");
                }
            },
        );
    };
    ui.btn(
        "context",
        if ui.model().layers.checked {
            "已显示详情"
        } else {
            "右键试试"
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
    ui.btn("open-dialog", "提醒偏好", Some("PanelIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, window, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new("提醒偏好", |ui, window, cx| {
                    let p = ui.palette();
                    div().flex().flex_col().gap_4().child(ui::layout::setting(
                        p,
                        "BellIcon",
                        "显示提醒",
                        "关闭面板后保留本次选择",
                        ui.switch(
                            "alerts",
                            "提醒",
                            ui.model().layers.dialog,
                            false,
                            |ui, value, _, _| ui.model_mut().layers.dialog = value,
                            window,
                            cx,
                        ),
                    ))
                })
                .footer(|ui, _, cx| {
                    ui.btn("done", "完成", None, Tone::Accent)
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
    ui.btn("open-side", "打开侧栏", Some("PanelIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, window, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new("打开侧栏", |ui, window, cx| {
                    let p = ui.palette();
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(ui::layout::setting(
                            p,
                            "BellIcon",
                            "显示提醒",
                            "关闭面板后保留本次选择",
                            ui.switch(
                                "alerts",
                                "提醒",
                                ui.model().layers.side,
                                false,
                                |ui, value, _, _| ui.model_mut().layers.side = value,
                                window,
                                cx,
                            ),
                        ))
                        .child(div().flex().justify_end().child(
                            ui.btn("done", "完成", None, Tone::Accent).on_click(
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
    ui.btn("scrim", "显示遮罩", None, Tone::Plain)
        .on_click(cx.listener(|ui, _, window, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new("预览遮罩", |_, _, _| {
                    div().child("单击遮罩可关闭此窗口。")
                })
                .width(px(320.))
                .close_on_outside(true),
                window,
                cx,
            );
        }))
        .into_any_element()
}
