use super::*;

pub(in super::super) fn flyout(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("new")
        .label(sample_text!("新建", "New"))
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("file", sample_text!("文档", "Documents")),
                MenuItem::new("folder", sample_text!("文件夹", "Folder")),
                MenuItem::new("cloud", sample_text!("云端", "Cloud")).disabled(true),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
pub(in super::super) fn submenu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("export")
        .label(sample_text!("选择格式", "Choose format"))
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("export", sample_text!("导出", "Export")).submenu(vec![
                    MenuItem::new("image", sample_text!("图像", "Images")).submenu(vec![
                        MenuItem::new("png", "PNG"),
                        MenuItem::new("jpeg", "JPEG"),
                    ]),
                    MenuItem::new("pdf", "PDF"),
                ]),
            ])
            .on_change(|key, w, cx| {
                Toast::new(local_fmt!("导出 {key}", "Export {key}")).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
pub(in super::super) fn tabbed_menu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("views")
        .label(sample_text!("显示选项", "Display options"))
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("view", sample_text!("视图", "View"))
                    .page(MenuPage::new(
                        sample_text!("布局", "Layout"),
                        vec![
                            MenuItem::new("grid", sample_text!("平铺", "Tiles")),
                            MenuItem::new("list", sample_text!("列表", "List")),
                        ],
                    ))
                    .page(MenuPage::new(
                        sample_text!("排序", "Sort"),
                        vec![
                            MenuItem::new("name", sample_text!("按名称", "By name")),
                            MenuItem::new("date", sample_text!("按时间", "By time")),
                        ],
                    )),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
pub(in super::super) fn context_menu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    div()
        .id("context")
        .p_4()
        .child(sample_text!("右键打开菜单", "Right-click to open the menu"))
        .on_mouse_down(kit::MouseButton::Right, |ev, w, cx| {
            Menu::new(vec![
                MenuItem::new("copy", sample_text!("复制", "Copy")),
                MenuItem::new("details", sample_text!("属性", "Properties")),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(ev.position, w, cx);
        })
}
pub(in super::super) fn action_toast(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Toast>();
    Button::new("remove")
        .label(sample_text!("移至回收站", "Move to trash"))
        .on_click(move |_, w, cx| {
            configure(Toast::new(sample_text!("已移动", "Moved")))
                .action(sample_text!("撤销", "Undo"), |w, cx| {
                    Toast::new(sample_text!("已还原", "Restored")).show(w, cx);
                })
                .show(w, cx);
        })
}
pub(in super::super) fn secret(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let input = w.use_keyed_state("password", cx, |w, cx| InputState::new(w, cx).masked(true));
    TextField::new(&input)
        .label(sample_text!("密码", "Password"))
        .mask_toggle()
        .placeholder(sample_text!("输入密码", "Enter password"))
        .configured(props)
}
pub(in super::super) fn scrim(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Dialog::new(sample_text!("遮罩", "Overlay"), |_, _| {
        sample_text!(
            "点击外部或按 Esc 关闭",
            "Click outside or press Esc to close"
        )
    })
    .overlay(true)
    .overlay_closable(true)
    .configured(props)
    .trigger(Button::new("overlay").label(sample_text!("显示遮罩", "Show overlay")))
}
