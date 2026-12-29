//! Independent examples for the navigation, layout and collection controls.
use super::View;
use elegant_ui::prelude::*;
use gpui_kit::{AnyElement, Pixels, ScrollStrategy, Size, size};
use std::rc::Rc;

pub(super) struct State {
    pub(super) expanded: Vec<SharedString>,
    person: usize,
    pub(super) page: usize,
    format: SharedString,
    time: Entity<TimeFieldState>,
    twelve: bool,
    has_item: bool,
    loading: bool,
    collapsed: bool,
    section: SharedString,
    panels: Entity<ResizableState>,
    tree: Entity<TreeState>,
    list: Entity<ListState>,
    scroll: VirtualListScrollHandle,
    selected_row: Option<usize>,
    end: bool,
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        let time = cx.new(|cx| TimeFieldState::new(w, cx).precision(TimePrecision::Second));
        time.update(cx, |state, cx| {
            state.set_time("09:30:00".parse().unwrap(), w, cx)
        });
        let list = cx.new(|cx| {
            List::state(
                [
                    ListItem::new("report", "季度报告")
                        .icon("DocumentIcon")
                        .detail("文档"),
                    ListItem::new("gallery", "组件画廊")
                        .icon("AppsIcon")
                        .detail("项目"),
                    ListItem::new("locked", "只读归档")
                        .icon("FolderIcon")
                        .disabled(true),
                    ListItem::new("notes", "会议记录")
                        .icon("DocumentIcon")
                        .detail("文档"),
                    ListItem::new("resources", "设计资源")
                        .icon("FolderIcon")
                        .detail("文件夹"),
                ],
                w,
                cx,
            )
            .searchable(true)
        });
        let tree = cx.new(|cx| {
            TreeState::new(cx).items(vec![
                TreeItem::new("design", "设计资源")
                    .expanded(true)
                    .child(TreeItem::new("layout", "布局规范"))
                    .child(TreeItem::new("icons", "图标").child(TreeItem::new("logo", "标志.svg"))),
                TreeItem::new("docs", "文档").child(TreeItem::new("guide", "入门指南")),
            ])
        });
        Self {
            expanded: vec!["sync".into()],
            person: 0,
            page: 1,
            format: "PNG".into(),
            time,
            twelve: false,
            has_item: false,
            loading: true,
            collapsed: false,
            section: "home".into(),
            panels: cx.new(|_| ResizableState::default()),
            tree,
            list,
            scroll: VirtualListScrollHandle::new(),
            selected_row: None,
            end: false,
        }
    }
}

pub(super) fn accordion(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    div()
        .w_full()
        .max_w(px(400.))
        .child(
            Accordion::new("sections")
                .small()
                .expanded(ui.model().controls.expanded.iter().cloned())
                .item(AccordionItem::new(
                    "sync",
                    "同步设置",
                    div().text_color(p.muted).child("连接网络时同步更改"),
                ))
                .item(AccordionItem::new(
                    "backup",
                    "本地备份",
                    div().text_color(p.muted).child("每天保留一份副本"),
                ))
                .on_change(cx.listener(|ui, keys: &[SharedString], _, cx| {
                    ui.model_mut().controls.expanded = keys.to_vec();
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn avatar(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (name, status, note) = [
        ("Lin Yu", Status::Success, "在线"),
        ("陈雨", Status::Busy, "工作中"),
        ("", Status::Neutral, "离线"),
    ][ui.model().controls.person];
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            Avatar::new("profile")
                .large()
                .name(name)
                .status(status)
                .on_click(cx.listener(|ui, _, _, cx| {
                    let s = &mut ui.model_mut().controls;
                    s.person = (s.person + 1) % 3;
                    cx.notify();
                })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(px(64.))
                .child(if name.is_empty() { "访客" } else { name })
                .child(
                    div()
                        .text_size(theme::font(12.))
                        .text_color(ui.palette().muted)
                        .child(note),
                ),
        )
        .into_any_element()
}

pub(super) fn pagination(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let page = ui.model().controls.page;
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(
            Pagination::new("pages", page, 18)
                // The 1.2 paginator reserves an extra page at either end.
                .with_size(
                    if ui.model().detail.is_none() && theme::font(13.) > px(14.) {
                        ControlSize::XSmall
                    } else {
                        ControlSize::Small
                    },
                )
                .on_change(cx.listener(|ui, n: &usize, _, cx| {
                    ui.model_mut().controls.page = *n;
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_size(theme::font(12.))
                .text_color(ui.palette().muted)
                .child(format!("第 {}–{} 项，共 180 项", page * 10 - 9, page * 10)),
        )
        .into_any_element()
}

pub(super) fn dropdown_button(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let current = &ui.model().controls.format;
    DropdownButton::new("export")
        .label(format!("导出为 {current}"))
        .variant(Tone::Accent)
        .items(
            ["PNG", "JPEG", "SVG"]
                .map(|kind| MenuItem::new(kind, kind).checked(current.as_ref() == kind)),
        )
        .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
            ui.model_mut().controls.format = key.clone();
            cx.notify();
        }))
        .on_click(cx.listener(|ui, _, _, cx| {
            let kind = ui.model().controls.format.clone();
            ui.notify_toast(ToastKind::Success, format!("已选择 {kind} 格式"));
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn time_field(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().controls;
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(TimeField::new(&s.time))
        .child(
            Button::new("cycle")
                .small()
                .label(if s.twelve { "24 小时" } else { "12 小时" })
                .on_click(cx.listener(|ui, _, w, cx| {
                    let s = &mut ui.model_mut().controls;
                    s.twelve = !s.twelve;
                    let cycle = if s.twelve {
                        HourCycle::H12
                    } else {
                        HourCycle::H23
                    };
                    s.time.update(cx, |t, cx| t.set_hour_cycle(cycle, w, cx));
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn empty_state(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    if ui.model().controls.has_item {
        return div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon("DocumentIcon", ui.palette().accent))
            .child("新文档")
            .child(
                Button::new("delete")
                    .small()
                    .label("移除")
                    .on_click(cx.listener(|ui, _, _, cx| {
                        ui.model_mut().controls.has_item = false;
                        cx.notify();
                    })),
            )
            .into_any_element();
    }
    Empty::new("empty-docs")
        .icon("FolderIcon")
        .title("暂无文档")
        .action(
            Button::new("create")
                .small()
                .icon("PlusIcon")
                .label("新建文档")
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().controls.has_item = true;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn skeleton(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let loading = ui.model().controls.loading;
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(px(218.))
        .gap_3()
        .items_center()
        .child(
            Skeleton::new("placeholder")
                .lines(2)
                .avatar(true)
                .loading(loading)
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .items_center()
                        .child(Avatar::new("author").name("Li Chen"))
                        .child(
                            div().flex().flex_col().child("Li Chen").child(
                                div()
                                    .text_size(theme::font(12.))
                                    .text_color(ui.palette().muted)
                                    .child("共享了设计规范"),
                            ),
                        ),
                ),
        )
        .child(
            Button::new("load")
                .small()
                .label(if loading {
                    "完成加载"
                } else {
                    "重新加载"
                })
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().controls.loading = !loading;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn side_menu(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().controls;
    let title = match s.section.as_ref() {
        "home" => "主页",
        "docs" => "文档",
        "images" => "图像",
        _ => "项目",
    };
    div()
        .flex()
        .w_full()
        .max_w(px(350.))
        .h(design::layout::extent(if ui.model().detail.is_some() {
            188.
        } else if ui.model().list {
            88.
        } else {
            128.
        }))
        .items_center()
        .gap_2()
        .child(
            Sidebar::new("mini-nav")
                .width(design::layout::extent(144.))
                .when(ui.model().detail.is_none() && ui.model().list, |sidebar| {
                    sidebar.small()
                })
                .selected(s.section.clone())
                .collapsed(s.collapsed)
                .item(SidebarItem::new("home", "主页").icon("AppsIcon"))
                .item(
                    SidebarItem::new("project", "项目")
                        .icon("FolderIcon")
                        .child(SidebarItem::new("docs", "文档"))
                        .child(SidebarItem::new("images", "图像")),
                )
                .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
                    ui.model_mut().controls.section = key.clone();
                    cx.notify();
                })),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(
                    Button::new("collapse")
                        .variant(Tone::Ghost)
                        .icon("MenuIcon")
                        .accessibility_label("展开或折叠侧栏")
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().controls;
                            s.collapsed = !s.collapsed;
                            cx.notify();
                        })),
                )
                .child(title),
        )
        .into_any_element()
}

pub(super) fn resizable(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let state = &ui.model().controls.panels;
    div()
        .w_full()
        .max_w(px(480.))
        .h(px(82.))
        .child(
            Resizable::new("split")
                .with_state(state)
                .child(
                    resizable_panel()
                        .size(px(102.))
                        .size_range(px(60.)..px(360.))
                        .child(
                            div()
                                .debug_selector(|| "left-pane".into())
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(elegant_ui::design::radius::control())
                                .bg(p.accent.opacity(0.08))
                                .child("目录"),
                        ),
                )
                .child(
                    resizable_panel().size_range(px(72.)..px(480.)).child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Button::new("restore").small().label("还原").on_click(
                                cx.listener(|ui, _, w, cx| {
                                    ui.model()
                                        .controls
                                        .panels
                                        .update(cx, |s, cx| s.resize_panel(0, px(102.), w, cx));
                                    cx.notify();
                                }),
                            )),
                    ),
                ),
        )
        .into_any_element()
}

pub(super) fn tree_view(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(design::layout::extent(240.))
        // Keep the first four rows stable as branches open and close.
        .h(design::control_height(ControlSize::Small) * 4.)
        .child(Tree::new(&ui.model().controls.tree).small())
        .into_any_element()
}

pub(super) fn list_view(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(440.))
        .h(design::control_height(ControlSize::Small)
            * if ui.model().detail.is_some() { 6. } else { 5. }
            + design::space::HAIRLINE)
        .child(
            List::new(&ui.model().controls.list)
                .small()
                .search_placeholder("搜索项目或类型")
                .on_confirm(cx.listener(|ui, key: &SharedString, _, cx| {
                    let list = ui.model().controls.list.read(cx);
                    let title = list
                        .selected_index()
                        .and_then(|ix| list.delegate().item(ix.row))
                        .map(ListItem::label)
                        .unwrap_or(key);
                    ui.notify_toast(ToastKind::Info, format!("已选择 {title}"));
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn virtual_list(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().controls;
    let p = ui.palette();
    let small = design::control_height(ControlSize::Small);
    let large = design::control_height(ControlSize::Medium);
    // Keep measurement and paint in sync when the user changes text size
    // or density. Build the 10,000 estimates only when row metrics change.
    let sizes = w
        .use_keyed_state(("record-sizes", f32::from(small) as usize), cx, |_, _| {
            Rc::new(
                (0..10_000)
                    .map(|i| size(px(0.), if i % 5 == 0 { large } else { small }))
                    .collect::<Vec<Size<Pixels>>>(),
            )
        })
        .read(cx)
        .clone();
    let count = if ui.model().detail.is_some() { 7 } else { 3 };
    let viewport = sizes
        .iter()
        .take(count)
        .map(|row| row.height)
        .sum::<Pixels>();
    let gap = design::space::scaled(design::space::COMPACT);
    let rows = VirtualList::new("rows", cx.entity(), sizes.clone(), move |ui, i, _, cx| {
        let c = &ui.model().controls;
        let active = c.selected_row == Some(i);
        kit::base::Button::new(("record", i))
            .h(sizes[i].height)
            .w_full()
            .justify_start()
            .px_2()
            .rounded(elegant_ui::design::radius::control())
            .selected(active)
            .map(|d| elegant_ui::widgets::row_highlight(d, p, active, None))
            .child(format!("记录 {:05}", i + 1))
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().controls.selected_row = Some(i);
                cx.notify();
            }))
    })
    .track_scroll(&s.scroll);
    div()
        .w_full()
        .max_w(px(440.))
        .h(small + gap + viewport)
        .flex()
        .flex_col()
        .gap(gap)
        .child(
            div()
                .flex()
                .justify_between()
                .items_center()
                .child("10,000 项")
                .child(
                    Button::new("jump")
                        .small()
                        .label(if s.end {
                            "回到开头"
                        } else {
                            "跳到末尾"
                        })
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().controls;
                            s.end = !s.end;
                            if s.end {
                                s.scroll.scroll_to_bottom();
                            } else {
                                s.scroll.scroll_to_item(0, ScrollStrategy::Top);
                            }
                            cx.notify();
                        })),
                ),
        )
        .child(div().flex_1().min_h_0().child(rows))
        .into_any_element()
}
