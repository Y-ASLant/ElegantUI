use super::*;

pub(in super::super) fn resizable(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let panels = w.use_keyed_state("split", cx, |_, _| ResizableState::default());
    div().w_full().h(px(112.)).child(
        Resizable::new("workspace")
            .with_state(&panels)
            .child(resizable_panel().size(px(100.)).child("大纲"))
            .child(resizable_panel().child("正文"))
            .configured(props),
    )
}
pub(in super::super) fn dock(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let state = w
        .use_keyed_state("dock", cx, |w, cx| {
            let tabs = ["大纲", "正文"].map(|name| {
                cx.new(|cx| DockPane::new(name, name, cx, move |_, _| div().child(name)))
            });
            let layout = DockLayout::h_split().child(Dock::tabs(tabs, cx), None);
            Dock::state("workspace", layout, w, cx)
        })
        .read(cx)
        .clone();
    div().w_full().h(px(200.)).child(Dock::new(&state))
}
pub(in super::super) fn grid_layout(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("tiles", cx, |_, cx| {
        GridLayoutState::new(cx)
            .cols(2)
            .draggable(true)
            .resizable(true)
            .default_areas([
                GridArea::new("a").col(0).row(0),
                GridArea::new("b").col(1).row(0),
            ])
    });
    div().w_full().h(px(156.)).child(
        GridLayout::new("grid", &state)
            .row_height(px(64.))
            .items([
                GridItem::new("a").child("项目"),
                GridItem::new("b").child("进度"),
            ])
            .configured(props),
    )
}
pub(in super::super) fn carousel(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("slides", cx, |_, _| {
        CarouselState::new(3).with_looping(true)
    });
    div().w_full().h(px(112.)).child(
        Carousel::new("gallery", &state)
            .children(["草稿", "审核", "发布"].map(|s| div().p_3().child(s)))
            .configured(props),
    )
}
pub(in super::super) fn tree_view(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let tree = w.use_keyed_state("folders", cx, |_, cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("docs", "文档")
                .expanded(true)
                .child(TreeItem::new("notes", "笔记")),
        ])
    });
    div()
        .w_full()
        .h(px(110.))
        .child(Tree::new(&tree).configured(props))
}
pub(in super::super) fn large_grid(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("large", cx, |_, cx| {
        Grid::new(
            vec![Column::new("title", "文档", px(200.))],
            (0..20_000)
                .map(|i| Row::new(format!("file-{i}"), format!("文档 {i}")))
                .collect(),
            cx,
        )
    });
    div().w_full().h(px(170.)).child(grid)
}
pub(in super::super) fn table(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let scroll = w.use_keyed_state("rows", cx, |_, _| kit::UniformListScrollHandle::new());
    let rows = vec![
        Row::new("a", "文档").cell(CellValue::new("24", 24.)),
        Row::new("b", "图片").cell(CellValue::new("12", 12.)),
    ];
    let table = MetricTable::new(
        "summary",
        vec![
            Column::new("name", "项目", px(0.)),
            Column::new("count", "数量", px(80.)),
        ],
        rows,
        scroll.read(cx),
    );
    div().w_full().h(px(124.)).child(table)
}
pub(in super::super) fn diff(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("diff", cx, |_, cx| {
        let patch = "--- a/file.txt\n+++ b/file.txt\n@@ -1 +1 @@\n-old\n+new\n";
        DiffState::new(DiffFile::parse(patch).expect("valid patch"), cx)
    });
    div()
        .w_full()
        .h(px(164.))
        .child(Diff::new(&state).line_number(true).configured(props))
}
pub(in super::super) fn text_view(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    TextView::markdown("help", "**文档**\n\n按 Esc 关闭。").configured(props)
}
pub(in super::super) fn plot(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let color = Palette::current(cx).accent;
    let series = Series::new(color, vec![(0., Some(8.)), (1., Some(12.)), (2., Some(5.))]);
    div().w_full().h(px(104.)).child(
        TimePlot::new("load", 0.0..2., 16.)
            .line(series)
            .configured(props),
    )
}
pub(in super::super) fn core_grid(
    _w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let color = Palette::current(cx).accent;
    let cards = (0usize..4)
        .map(|i| {
            PlotCard::new(
                format!("plot-{i}"),
                format!("核心 {i}"),
                TimePlot::new(("trace", i), 0.0..2., 8.).line(Series::new(
                    color,
                    vec![(0., Some(3.)), (1., Some(5.)), (2., Some(1.))],
                )),
            )
        })
        .collect();
    div()
        .w_full()
        .h(px(168.))
        .child(PlotGrid::new("overview", cards).configured(props))
}

pub(in super::super) fn calendar(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let calendar = w.use_keyed_state("month", cx, CalendarState::new);
    Dialog::new("日历", move |_, _| Calendar::new(&calendar))
        .trigger(Button::new("calendar").label("选择日期"))
}
pub(in super::super) fn description_list(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    DescriptionList::new()
        .bordered(true)
        .item("文件名", "月报", 1)
        .item("状态", "已归档", 1)
        .configured(props)
}
pub(in super::super) fn marker(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Marker::new()
        .id("read")
        .with_variant(MarkerVariant::Separator)
        .content(MarkerContent::new().text("以下为新消息"))
        .configured(props)
}
pub(in super::super) fn caption(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("workspace")
        .label("新建窗口")
        .on_click(|_, _, cx| {
            struct Workspace;
            impl Render for Workspace {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    WindowFrame::new("workspace")
                        .title_bar("工作区")
                        .content("文档")
                }
            }
            kit::open_window(kit::component::TitleBar::window_options(), cx, |_, cx| {
                cx.new(|_| Workspace)
            })
            .detach_and_log_err(cx);
        })
}
pub(in super::super) fn toolbar_group(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Toolbar::new("tools")
        .child(
            ToolbarGroup::new("text")
                .label("文字样式")
                .child(Button::new("bold").label("加粗"))
                .child(Button::new("italic").label("倾斜")),
        )
        .configured(props)
}
