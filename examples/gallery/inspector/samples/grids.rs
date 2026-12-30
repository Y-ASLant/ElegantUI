use super::*;

fn grid_demo(cx: &mut Context<Grid>) -> Grid {
    let cols = vec![
        Column::new("name", sample_text!("项目", "Project"), px(154.)),
        Column::new("count", sample_text!("数量", "Quantity"), px(130.))
            .heat_by(|n| n as f32 / 100.),
        Column::new("size", sample_text!("大小", "Size"), px(124.)),
    ];
    let rows = [
        sample_text!("封面", "Cover"),
        sample_text!("插画", "Illustration"),
        sample_text!("图标", "Icon"),
        sample_text!("海报", "Poster"),
    ]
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
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("resize", cx, |_, cx| grid_demo(cx).configured(props));
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn multiple(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("select-rows", cx, |_, cx| {
        grid_demo(cx).multi_select(true).configured(props)
    });
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn pinned(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("fixed", cx, |_, cx| grid_demo(cx).configured(props));
    div().w(px(248.)).h(px(172.)).child(grid)
}
pub(in super::super) fn tree(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("tree", cx, |_, cx| {
        let mut g = grid_demo(cx).configured(props);
        g.set_children(
            sample_text!("封面", "Cover"),
            vec![
                Row::new("front", sample_text!("正面", "Front")),
                Row::new("back", sample_text!("背面", "Back")),
            ],
            cx,
        );
        g.expand(sample_text!("封面", "Cover").into(), cx);
        g
    });
    div().w_full().h(px(172.)).child(grid)
}
pub(in super::super) fn groups(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("groups", cx, |_, cx| {
        let p = Palette::current(cx);
        let mut g = Grid::new(
            vec![Column::new(
                "doc",
                sample_text!("文档分类", "Document categories"),
                px(220.),
            )],
            vec![Row::new("group", sample_text!("已发布", "Published")).group(p.group_apps)],
            cx,
        )
        .configured(props);
        g.set_children(
            "group",
            vec![Row::new("guide", sample_text!("使用指南", "User guide"))],
            cx,
        );
        g.expand("group".into(), cx);
        g
    });
    div().w_full().h(px(144.)).child(grid)
}
pub(in super::super) fn filters(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("filter-grid", cx, |_, cx| grid_demo(cx).configured(props));
    let input = w.use_keyed_state("filter", cx, InputState::new);
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            TextField::new(&input)
                .placeholder(sample_text!("按项目名称筛选", "Filter by project name"))
                .on_change(move |query, _, cx| {
                    target.update(cx, |g, cx| g.set_filter_background(0, query, cx))
                }),
        )
        .child(div().h(px(144.)).child(grid))
}
pub(in super::super) fn column_manager(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("columns", cx, |_, cx| grid_demo(cx).configured(props));
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("toggle")
                .label(sample_text!("切换大小列", "Toggle size column"))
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
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("records", cx, |_, cx| grid_demo(cx).configured(props));
    let target = grid.clone();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            Button::new("copy")
                .label(sample_text!("复制表格", "Copy table"))
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(kit::ClipboardItem::new_string(
                        target.read(cx).export_tsv(false),
                    ));
                }),
        )
        .child(div().h(px(150.)).child(grid))
}
