use super::*;

pub(in super::super) fn flyout(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("new").label("新建").on_click(|event, w, cx| {
        Menu::new(vec![
            MenuItem::new("file", "文档"),
            MenuItem::new("folder", "文件夹"),
            MenuItem::new("cloud", "云端").disabled(true),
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
        .label("选择格式")
        .on_click(|event, w, cx| {
            Menu::new(vec![MenuItem::new("export", "导出").submenu(vec![
                MenuItem::new("image", "图像").submenu(vec![
                    MenuItem::new("png", "PNG"),
                    MenuItem::new("jpeg", "JPEG"),
                ]),
                MenuItem::new("pdf", "PDF"),
            ])])
            .on_change(|key, w, cx| {
                Toast::new(format!("导出 {key}")).show(w, cx);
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
        .label("显示选项")
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("view", "视图")
                    .page(MenuPage::new(
                        "布局",
                        vec![MenuItem::new("grid", "平铺"), MenuItem::new("list", "列表")],
                    ))
                    .page(MenuPage::new(
                        "排序",
                        vec![
                            MenuItem::new("name", "按名称"),
                            MenuItem::new("date", "按时间"),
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
        .child("右键打开菜单")
        .on_mouse_down(kit::MouseButton::Right, |ev, w, cx| {
            Menu::new(vec![
                MenuItem::new("copy", "复制"),
                MenuItem::new("details", "属性"),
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
        .label("移至回收站")
        .on_click(move |_, w, cx| {
            configure(Toast::new("已移动"))
                .action("撤销", |w, cx| {
                    Toast::new("已还原").show(w, cx);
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
        .label("密码")
        .mask_toggle()
        .placeholder("输入密码")
        .configured(props)
}
pub(in super::super) fn scrim(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Dialog::new("遮罩", |_, _| "点击外部或按 Esc 关闭")
        .overlay(true)
        .overlay_closable(true)
        .configured(props)
        .trigger(Button::new("overlay").label("显示遮罩"))
}
