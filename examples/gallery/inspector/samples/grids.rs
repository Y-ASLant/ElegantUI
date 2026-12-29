use super::*;

fn grid_demo(cx: &mut Context<Grid>) -> Grid {
    let cols = vec![
        Column::new("name", "项目", px(154.)),
        Column::new("count", "数量", px(130.)).heat_by(|n| n as f32 / 100.),
        Column::new("size", "大小", px(124.)),
    ];
    let rows = ["封面", "插画", "图标", "海报"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let v = (i + 1) * 18;
            Row::new(name, name)
                .cell(CellValue::new(v.to_string(), v as f64))
                .cell(CellValue::new(format!("{v} KB"), v as f64))
        })
        .collect();
    Grid::new(cols, rows, cx)
}
pub(in super::super) fn resize(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("resize", cx, |_, cx| grid_demo(cx));
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn multiple(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("select-rows", cx, |_, cx| grid_demo(cx).multi_select(true));
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn pinned(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("fixed", cx, |_, cx| grid_demo(cx));
    div().w(px(248.)).h(px(172.)).child(grid)
}
pub(in super::super) fn tree(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("tree", cx, |_, cx| {
        let mut g = grid_demo(cx);
        g.set_children(
            "封面",
            vec![Row::new("front", "正面"), Row::new("back", "背面")],
            cx,
        );
        g.expand("封面".into(), cx);
        g
    });
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn groups(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("groups", cx, |_, cx| {
        let p = Palette::current(cx);
        let mut g = Grid::new(
            vec![Column::new("doc", "文档分类", px(220.))],
            vec![Row::new("group", "已发布").group(p.group_apps)],
            cx,
        );
        g.set_children("group", vec![Row::new("guide", "使用指南")], cx);
        g.expand("group".into(), cx);
        g
    });
    div().w_full().h(px(144.)).child(grid)
}
pub(in super::super) fn filters(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("filter-grid", cx, |_, cx| grid_demo(cx));
    let input = w.use_keyed_state("filter", cx, InputState::new);
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            TextField::new(&input)
                .placeholder("按项目名称筛选")
                .on_change(move |query, _, cx| {
                    target.update(cx, |g, cx| g.set_filter_background(0, query, cx))
                }),
        )
        .child(div().h(px(144.)).child(grid))
}
pub(in super::super) fn column_manager(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("columns", cx, |_, cx| grid_demo(cx));
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("toggle")
                .label("切换大小列")
                .on_click(move |_, _, cx| {
                    target.update(cx, |g, cx| {
                        let show = !g.visible_columns().any(|i| i == 2);
                        g.set_visible(2, show, cx);
                    });
                }),
        )
        .child(div().h(px(150.)).child(grid))
}
pub(in super::super) fn export_rows(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("records", cx, |_, cx| grid_demo(cx));
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("copy")
                .label("复制表格")
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(kit::ClipboardItem::new_string(
                        target.read(cx).export_tsv(false),
                    ));
                }),
        )
        .child(div().h(px(150.)).child(grid))
}
