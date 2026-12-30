//! Consumer-facing examples. These controls need no Gallery/Surface-specific callbacks.
use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use elegant_ui::{
    self as ui,
    component::*,
    kit::{
        AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString,
        Styled, Window, div, px,
    },
};

pub(super) struct State {
    sizes: usize,
    flag: bool,
    reversed: bool,
    selected: SharedString,
    last: SharedString,
    input: Entity<InputState>,
    pub(super) search: Entity<InputState>,
    query: SharedString,
    dense: Series,
    maximum: f64,
    running: bool,
}

impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        let samples = (0..10000)
            .map(|i| {
                let x = i as f64;
                let y = if i % 1700 == 0 {
                    100.
                } else {
                    45. + 24. * (x / 500.).sin() + 15. * (x / 72.).sin()
                };
                (x, (!(4320..4840).contains(&i)).then_some(y))
            })
            .collect::<Vec<_>>();
        Self {
            sizes: 1,
            flag: true,
            reversed: false,
            selected: "long".into(),
            last: "".into(),
            input: cx.new(|cx| InputState::new(w, cx)),
            search: cx.new(|cx| InputState::new(w, cx)),
            query: "".into(),
            dense: Series::new(ui::Palette::current(cx).memory, samples),
            maximum: 100.,
            running: false,
        }
    }
}

pub(super) fn sizes(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let sizes = [ControlSize::Small, ControlSize::Medium, ControlSize::Large];
    let i = ui.model().api.sizes;
    let size = sizes[i];
    div()
        .flex()
        .gap_3()
        .items_center()
        .child(
            Switch::new("size-check")
                .with_size(size)
                .label(tr("示例选项"))
                .checked(ui.model().api.flag)
                .on_change(cx.listener(|ui, v: &bool, _, cx| {
                    ui.model_mut().api.flag = *v;
                    cx.notify();
                })),
        )
        .child(
            Button::new("size")
                .with_size(size)
                .variant(Tone::Accent)
                .label([tr("小号"), tr("中号"), tr("大号")][i])
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().api.sizes = (i + 1) % 3;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn keyed(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().api;
    let list = Select::new("keyed")
        .label(tr("项目"))
        .selected(s.selected.clone());
    let list = if s.reversed {
        list.item("long", tr("长文档")).item("short", tr("短文档"))
    } else {
        list.item("short", tr("短文档")).item("long", tr("长文档"))
    };
    div()
        .flex()
        .gap_2()
        .items_center()
        .child(list.on_change(cx.listener(|ui, key: &SharedString, _, cx| {
            ui.model_mut().api.selected = key.clone();
            cx.notify();
        })))
        .child(
            Button::new("reverse")
                .label(tr("反转"))
                .on_click(cx.listener(|ui, _, _, cx| {
                    let data = &mut ui.model_mut().api;
                    data.reversed = !data.reversed;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn input_event(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().api;
    div()
        .w(px(205.))
        .flex()
        .flex_col()
        .gap_2()
        .child(
            TextField::new(&s.input)
                .label(tr("标题"))
                .placeholder(tr("输入标题"))
                .clearable(true)
                .on_change(cx.listener(|ui, v: &SharedString, _, cx| {
                    ui.model_mut().api.last = v.clone();
                    cx.notify();
                })),
        )
        .child(div().text_color(ui.palette().muted).child(local_fmt!(
            "已输入 {} 个字符",
            "Characters entered · {}",
            s.last.chars().count()
        )))
        .into_any_element()
}

pub(super) fn loading_button(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("check-update")
        .variant(Tone::Plain)
        .icon("RefreshIcon")
        .label(tr("检查更新"))
        .loading(ui.model().api.running)
        .on_click(cx.listener(|ui, _, _, cx| {
            if ui.model().api.running {
                return;
            }
            ui.model_mut().api.running = true;
            cx.notify();
            cx.spawn(async move |owner, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(2400))
                    .await;
                let _ = owner.update(cx, |ui, cx| {
                    ui.model_mut().api.running = false;
                    ui.notify_toast(ToastKind::Success, tr("模拟检查完成"));
                    cx.notify();
                });
            })
            .detach();
        }))
        .into_any_element()
}

pub(super) fn menu(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    Button::new("new-menu")
        .label(tr("选择视图"))
        .icon("MenuIcon")
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("grid", tr("网格")).icon("AppsIcon"),
                MenuItem::new("list", tr("列表")).icon("ListIcon"),
            ])
            .on_change(|key, w, cx| {
                Toast::new(local_fmt!("选中 {key}", "Selected {key}")).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
        .into_any_element()
}

pub(super) fn window_dialog(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    Button::new("window-dialog")
        .label(tr("打开弹窗"))
        .on_click(|_, w, cx| {
            let save = |w: &mut Window, cx: &mut App| {
                dismiss_dialog(w, cx);
                Toast::new(tr("已确认")).show(w, cx);
            };
            Dialog::new(tr("保存更改"), |_, _| {
                div().child(tr("示例只演示窗口内的确认操作。"))
            })
            .footer(move |_, _| {
                Button::new("ok")
                    .variant(Tone::Accent)
                    .label(tr("确认"))
                    .on_click(move |_, w, cx| save(w, cx))
            })
            .on_enter(save)
            .close_on_outside(true)
            .show(w, cx);
        })
        .into_any_element()
}

pub(super) fn window_sheet(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    Button::new("window-sheet")
        .label(tr("打开抽屉"))
        .icon("PanelIcon")
        .on_click(|_, w, cx| {
            Dialog::new(tr("阅读列表"), |_, _| {
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(tr("可用 Esc 关闭侧栏。"))
                    .child(
                        Button::new("close")
                            .label(tr("关闭"))
                            .on_click(|_, w, cx| dismiss_dialog(w, cx)),
                    )
            })
            .sheet()
            .width(px(340.))
            .show(w, cx);
        })
        .into_any_element()
}

pub(super) fn action_notice(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    Button::new("notice")
        .label(tr("通知与撤销"))
        .icon("BellIcon")
        .on_click(|_, w, cx| {
            Toast::new(tr("文档已归档"))
                .title(tr("操作完成"))
                .variant(ToastKind::Success)
                .action(tr("撤销"), |w, cx| {
                    Toast::new(tr("已撤销")).show(w, cx);
                })
                .show(w, cx);
        })
        .into_any_element()
}

pub(super) fn dense(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let s = &ui.model().api;
    let plot = TimePlot::new("dense-draw", 0.0..9999., s.maximum)
        .animate_scale(true)
        .line(s.dense.clone().named(tr("样本")))
        .gap(4320.0..4840.0, tr("无记录"))
        .readout(true);
    div()
        .w_full()
        .max_w(px(720.))
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .child(
            div()
                .h(px(if ui.model().detail.is_some() {
                    186.
                } else {
                    76.
                }))
                .w_full()
                .child(plot),
        )
        .child(
            Button::new("scale")
                .small()
                .label(tr("切换量程"))
                .on_click(cx.listener(|ui, _, _, cx| {
                    let s = &mut ui.model_mut().api;
                    s.maximum = if s.maximum == 100. { 180. } else { 100. };
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn large_grid(_: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    Button::new("open-large")
        .label(tr("浏览两万行"))
        .icon("ColumnsIcon")
        .on_click(|_, w, cx| {
            let columns = vec![
                Column::new("doc", tr("条目"), px(200.)),
                Column::new("score", tr("评分"), px(124.)).heat_by(|n| n as f32 / 250.),
                Column::new("visits", tr("浏览次数"), px(126.)),
            ];
            let rows = (0..20_000)
                .map(|i| {
                    let score = (i * 73) % 101;
                    Row::new(
                        format!("record-{i}"),
                        local_fmt!("文档 {:05}", "Document {:05}", i + 1),
                    )
                    .icon("DocumentIcon")
                    .cell(CellValue::new(score.to_string(), score as f64))
                    .cell(CellValue::new((i * 17).to_string(), (i * 17) as f64))
                })
                .collect();
            let view = cx.new(|cx| Grid::new(columns, rows, cx));
            Dialog::new(tr("虚拟表格 · 20,000 行"), move |w, _| {
                div()
                    .h((w.viewport_size().height - px(200.)).min(px(440.)))
                    .child(view.clone())
            })
            .width(px(540.))
            .show(w, cx);
        })
        .into_any_element()
}

pub(super) fn search_field(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let data = &ui.model().api;
    let search = SearchField::new(&data.search)
        .placeholder(tr("搜索文件名称"))
        .on_change(cx.listener(|ui, q: &SharedString, _, cx| {
            ui.model_mut().api.query = q.clone();
            cx.notify();
        }));
    let search = if ui.model().detail.is_some() {
        search.shortcut(elegant_ui::platform::shortcut("F"))
    } else {
        search
    };
    let results = [tr("封面"), tr("插图"), tr("文档")]
        .into_iter()
        .filter(|s| s.contains(data.query.trim()))
        .collect::<Vec<_>>();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .max_w(px(384.))
        .child(search)
        .child(
            div()
                .text_color(ui.palette().muted)
                .text_size(px(12.))
                .child(if results.is_empty() {
                    tr("没有匹配项").into()
                } else {
                    results.join("   ·   ")
                }),
        )
        .into_any_element()
}
