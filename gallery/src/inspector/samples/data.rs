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
            .child(
                resizable_panel()
                    .size(px(100.))
                    .child(sample_text!("大纲", "Outline")),
            )
            .child(resizable_panel().child(sample_text!("正文", "Body")))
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
            let tabs = [
                sample_text!("大纲", "Outline"),
                sample_text!("正文", "Body"),
            ]
            .map(|name| cx.new(|cx| DockPane::new(name, name, cx, move |_, _| div().child(name))));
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
                GridItem::new("a").child(sample_text!("项目", "Project")),
                GridItem::new("b").child(sample_text!("进度", "Progress")),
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
            .children(
                [
                    sample_text!("草稿", "Draft"),
                    sample_text!("审核", "Review"),
                    sample_text!("发布", "Release"),
                ]
                .map(|s| div().p_3().child(s)),
            )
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
            TreeItem::new("docs", sample_text!("文档", "Documents"))
                .expanded(true)
                .child(TreeItem::new("notes", sample_text!("笔记", "Notes"))),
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
    props: &Props,
) -> impl IntoElement {
    let grid = w.use_keyed_state("large", cx, |_, cx| {
        Grid::new(
            vec![Column::new(
                "title",
                sample_text!("文档", "Documents"),
                px(200.),
            )],
            (0..20_000)
                .map(|i| Row::new(format!("file-{i}"), local_fmt!("文档 {i}", "Document {i}")))
                .collect(),
            cx,
        )
        .configured(props)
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
        Row::new("a", sample_text!("文档", "Documents")).cell(CellValue::new("24", 24.)),
        Row::new("b", sample_text!("图片", "Pictures")).cell(CellValue::new("12", 12.)),
    ];
    let table = MetricTable::new(
        "summary",
        vec![
            Column::new("name", sample_text!("项目", "Project"), px(0.)),
            Column::new("count", sample_text!("数量", "Quantity"), px(80.)),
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
    TextView::markdown(
        "help",
        sample_text!(
            "**文档**\n\n按 Esc 关闭。",
            "**Document**\n\nPress Esc to close."
        ),
    )
    .configured(props)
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
                local_fmt!("核心 {i}", "Core {i}"),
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
    Dialog::new(sample_text!("日历", "Calendar"), move |_, _| {
        Calendar::new(&calendar)
    })
    .trigger(Button::new("calendar").label(sample_text!("选择日期", "Choose date")))
}
pub(in super::super) fn description_list(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    DescriptionList::new()
        .bordered(true)
        .item(
            sample_text!("文件名", "File name"),
            sample_text!("月报", "Monthly report"),
            1,
        )
        .item(
            sample_text!("状态", "Status"),
            sample_text!("已归档", "Archived"),
            1,
        )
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
        .content(MarkerContent::new().text(sample_text!("以下为新消息", "New messages below")))
        .configured(props)
}
pub(in super::super) fn caption(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<WindowFrame>();
    Button::new("workspace")
        .label(sample_text!("新建窗口", "New window"))
        .on_click(move |_, _, cx| {
            let frame = configure.clone();
            struct Workspace<F>(F);
            impl<F: Fn(WindowFrame) -> WindowFrame + 'static> Render for Workspace<F> {
                fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                    (self.0)(
                        WindowFrame::new("workspace")
                            .title_bar(sample_text!("工作区", "Workspace"))
                            .content(sample_text!("文档", "Documents")),
                    )
                }
            }
            kit::open_window(
                kit::component::TitleBar::window_options(),
                cx,
                move |_, cx| cx.new(|_| Workspace(frame)),
            )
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
                .label(sample_text!("文字样式", "Text style"))
                .child(Button::new("bold").label(sample_text!("加粗", "Bold")))
                .child(Button::new("italic").label(sample_text!("倾斜", "Italic"))),
        )
        .configured(props)
}
