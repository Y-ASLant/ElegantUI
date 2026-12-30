use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use super::models::heat::heat_alpha;
use elegant_ui::{
    self as ui, ToastKind, Tone,
    grid::{self, Grid},
    panel::Panel,
    table::{CellValue, Column, Row},
};
use gpui_kit::{
    component::input::{InputEvent, InputState},
    *,
};
pub(super) struct State {
    pub(super) resize: Entity<Grid>,
    pub(super) tree: Entity<Grid>,
    fixed: Entity<Grid>,
    filter: Entity<Grid>,
    cols: Entity<Grid>,
    multi: Entity<Grid>,
    export: Entity<Grid>,
    heat: Entity<Grid>,
    pub(super) group: Entity<Grid>,
    query: Entity<InputState>,
    _subs: Vec<Subscription>,
}
fn model(cx: &mut Context<Grid>) -> Grid {
    let cols = vec![
        Column::new("name", tr("项目"), px(112.)),
        Column::new("cpu", tr("占比"), px(78.)).heat_by(|v| heat_alpha("cpu", v)),
        Column::new("count", tr("数量"), px(86.)),
        Column::new("io", tr("速率"), px(102.)).heat_by(|v| heat_alpha("io", v)),
    ];
    let rows = [
        tr("封面"),
        tr("插画"),
        tr("图标"),
        tr("插图"),
        tr("海报"),
        tr("海报草稿"),
        tr("贴纸"),
        tr("剪辑"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, name)| {
        let n = ((i * 13 + 5) % 43) as f64;
        Row::new(name, name)
            .icon("FolderIcon")
            .cell(CellValue::new(format!("{n}%"), n))
            .cell(CellValue::new(format!("{}", i + 1), i as f64 + 1.))
            .cell(CellValue::new(format!("{n} MB/s"), n * 1048576.))
    })
    .collect();
    Grid::new(cols, rows, cx)
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        let tree = cx.new(model);
        tree.update(cx, |grid, cx| {
            grid.set_children(
                tr("封面"),
                vec![Row::new("front", tr("正面")), Row::new("back", tr("背面"))],
                cx,
            );
            grid.set_children("front", vec![Row::new("logo", tr("标识"))], cx);
        });
        let p = ui::Palette::current(cx);
        let group = cx.new(|cx| {
            let mut grid = Grid::new(
                vec![Column::new("label", tr("文档分类"), px(188.))],
                vec![
                    Row::new("docs", tr("已发布"))
                        .group(p.group_apps)
                        .icon("FolderIcon"),
                    Row::new("draft", tr("草稿"))
                        .group(p.group_background)
                        .icon("FolderIcon"),
                ],
                cx,
            );
            grid.set_children(
                "docs",
                vec![
                    Row::new("guide", tr("使用指南")),
                    Row::new("index", tr("索引")),
                ],
                cx,
            );
            grid.set_children("draft", vec![Row::new("notice", tr("公告"))], cx);
            grid
        });
        let cols = cx.new(model);
        let multi = cx.new(model);
        let filter = cx.new(model);
        let query = cx.new(|cx| InputState::new(w, cx));
        let target = filter.clone();
        let watch = cx.subscribe(&query, move |_, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let q = input.read(cx).value();
                target.update(cx, |g, cx| g.set_filter_background(0, &q, cx));
            }
        });
        let columns = cx.subscribe(&cols, |_, _, _, cx| cx.notify());
        let selection = cx.subscribe(&multi, |_, _, _, cx| cx.notify());
        Self {
            resize: cx.new(model),
            tree,
            fixed: cx.new(model),
            filter,
            cols,
            multi,
            export: cx.new(model),
            heat: cx.new(model),
            group,
            query,
            _subs: vec![watch, columns, selection],
        }
    }
}
fn frame(ui: &View, table: &Entity<Grid>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(604.))
        .h(px(if ui.model().detail.is_some() {
            194.
        } else {
            104.
        }))
        .child(table.clone())
        .into_any_element()
}

pub(super) fn resize(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    frame(ui, &ui.model().examples.tables.resize)
}

pub(super) fn tree(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    frame(ui, &ui.model().examples.tables.tree)
}

pub(super) fn groups(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    frame(ui, &ui.model().examples.tables.group)
}

pub(super) fn pinned(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(276.))
        .h(px(104.))
        .child(ui.model().examples.tables.fixed.clone())
        .into_any_element()
}

pub(super) fn column_manager(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("columns", tr("管理列"), Some("ColumnsIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("管理列"), |ui, _, cx| {
                    let s = &ui.model().examples.tables;
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(grid::column_editor(&s.cols, cx))
                        .child(div().h(px(164.)).child(s.cols.clone()))
                        .child(
                            ui.btn_small("reset-cols", tr("恢复默认"), None, Tone::Plain)
                                .on_click(cx.listener(|ui, _, _, cx| {
                                    ui.model()
                                        .examples
                                        .tables
                                        .cols
                                        .update(cx, |g, cx| g.reset_columns(cx))
                                })),
                        )
                })
                .width(px(514.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn filters(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn(
        "column-filter-trigger",
        tr("筛选项目"),
        Some("FilterIcon"),
        Tone::Plain,
    )
    .on_click(cx.listener(|ui, _, win, cx| {
        ui.show_panel(
            Panel::<super::Gallery>::new(tr("筛选项目"), |ui, _, cx| {
                let s = &ui.model().examples.tables;
                let _ = cx;
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        ui::component::SearchField::new(&s.query)
                            .placeholder(tr("筛选项目名称"))
                            .label(tr("筛选项目")),
                    )
                    .child(div().h(px(224.)).child(s.filter.clone()))
            })
            .width(px(514.)),
            win,
            cx,
        );
    }))
    .into_any_element()
}

pub(super) fn multiple(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("multi", tr("选择多行"), Some("ListIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("选择多行"), |ui, _, cx| {
                    let s = &ui.model().examples.tables;
                    let n = s.multi.read(cx).selected().len();
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(local_fmt!("已选择 {n} 项", "Selected · {n}"))
                        .child(div().h(px(296.)).child(s.multi.clone()))
                })
                .width(px(514.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn export_rows(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("export", tr("复制表格"), Some("CopyIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("复制表格"), |ui, _, cx| {
                    let s = &ui.model().examples.tables;
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().h(px(224.)).child(s.export.clone()))
                        .child(
                            ui.btn(
                                "copy-rows",
                                tr("复制全部行"),
                                Some("CopyIcon"),
                                Tone::Accent,
                            )
                            .on_click(cx.listener(|ui, _, _, cx| {
                                let text =
                                    ui.model().examples.tables.export.read(cx).export_tsv(false);
                                cx.write_to_clipboard(ClipboardItem::new_string(text));
                                ui.notify_toast(ToastKind::Success, tr("已复制表格"));
                                cx.notify();
                            })),
                        )
                })
                .width(px(514.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn heat_cells(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    frame(ui, &ui.model().examples.tables.heat)
}
