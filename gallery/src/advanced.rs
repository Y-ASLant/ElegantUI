//! Advanced components with local, editable demo data. No files are executed or written.
use super::View;
use super::locale::tr;
use elegant_ui::{panel::Panel, prelude::*};
use gpui_kit::{AnyElement, FontWeight, Pixels};

const SOURCE: &str = "fn greeting(name: &str) -> String {\n    format!(\"你好，{name}\")\n}\n\nfn main() {\n    println!(\"{}\", greeting(\"ElegantUI\"));\n}\n";
const PATCH: &str = r#"diff --git a/src/theme.rs b/src/theme.rs
--- a/src/theme.rs
+++ b/src/theme.rs
@@ -1,6 +1,7 @@
 pub struct Theme {
     pub accent: u32,
+    pub radius: f32,
 }
 // Layout tokens
-pub const SPACING: u32 = 6;
-pub const FADE_MS: u32 = 100;
+pub const SPACING: u32 = 8;
+pub const FADE_MS: u32 = 167;
@@ -22,3 +23,3 @@
 fn caption() -> &'static str {
-    "Preview"
+    "ElegantUI Gallery"
 }
"#;

pub(super) struct State {
    pub(super) dock: Option<Workspace>,
    editor: Option<Entity<EditorState>>,
    readonly: bool,
    diff: Entity<DiffState>,
    command: Entity<CommandState>,
    last_command: Option<SharedString>,
    pub(super) grid: Entity<GridLayoutState>,
    html: bool,
    chart: usize,
    carousel: Entity<CarouselState>,
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            dock: None,
            editor: None,
            readonly: false,
            diff: cx.new(|cx| {
                DiffState::new(DiffFile::parse(PATCH).expect("bundled unified patch"), cx)
            }),
            command: cx.new(|cx| CommandState::new(w, cx)),
            last_command: None,
            grid: cx.new(|cx| {
                GridLayoutState::new(cx)
                    .cols(6)
                    .draggable(true)
                    .resizable(true)
                    .default_areas(areas())
            }),
            html: false,
            chart: 0,
            carousel: cx.new(|_| CarouselState::new(3).with_looping(true)),
        }
    }
}
fn body_height(w: &Window) -> Pixels {
    (w.viewport_size().height - px(246.)).clamp(px(180.), px(460.))
}

pub(super) struct Workspace {
    pub(super) dock: Entity<DockState>,
    panes: [Entity<DockPane>; 3],
}
impl Workspace {
    fn layout(panes: &[Entity<DockPane>; 3], cx: &App) -> DockLayout {
        DockLayout::h_split()
            .child(Dock::tabs([panes[0].clone(), panes[1].clone()], cx), None)
            .child(Dock::tabs([panes[2].clone()], cx), Some(px(242.)))
    }
    fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        let panes = [
            (
                "outline",
                tr("大纲"),
                tr("章节"),
                "DocumentIcon",
                [tr("概述"), tr("设计原则"), tr("交互规范")],
            ),
            (
                "assets",
                tr("资源"),
                tr("项目文件"),
                "FolderIcon",
                [tr("配色方案"), tr("图标资源"), tr("布局示例")],
            ),
            (
                "inspector",
                tr("属性"),
                tr("当前文档"),
                "InfoIcon",
                [tr("类型   设计稿"), tr("状态   草稿"), tr("版本   3")],
            ),
        ]
        .map(|(key, title, heading, glyph, rows)| {
            cx.new(|cx| {
                DockPane::new(key, title, cx, move |_, cx| {
                    let p = Palette::current(cx);
                    div()
                        .size_full()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(icon(glyph, p.accent))
                                .child(div().font_weight(theme::LABEL_WEIGHT).child(heading)),
                        )
                        .children(rows.map(|label| div().text_color(p.muted).child(label)))
                })
                .closable(false)
            })
        });
        let dock = Dock::state("gallery-workspace", Self::layout(&panes, cx), w, cx);
        Self { dock, panes }
    }
}

pub(super) fn dock(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("workspace")
        .icon("NavSideIcon")
        .label(tr("打开工作区"))
        .on_click(cx.listener(|ui, _, w, cx| {
            let s = &mut ui.model_mut().examples.advanced;
            let state = s
                .dock
                .get_or_insert_with(|| Workspace::new(w, cx))
                .dock
                .clone();
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("停靠面板"), move |_, w, _| {
                    div().h(body_height(w)).child(Dock::new(&state))
                })
                .width(px(872.))
                .footer(|ui, _, cx| {
                    ui.btn("reset-dock", tr("还原布局"), Some("ResetIcon"), Tone::Plain)
                        .debug_selector(|| "reset-dock".into())
                        .on_click(cx.listener(|ui, _, w, cx| {
                            if let Some(workspace) = &ui.model().examples.advanced.dock {
                                let layout = Workspace::layout(&workspace.panes, cx);
                                workspace
                                    .dock
                                    .update(cx, |s, cx| s.set_center(layout, w, cx));
                                // A dock reset can remove the tab group that previously owned focus.
                                workspace.dock.focus_handle(cx).focus(w, cx);
                            }
                        }))
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn editor(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("edit-code")
        .icon("MonoFontIcon")
        .label(tr("编辑 Rust 示例"))
        .on_click(cx.listener(|ui, _, w, cx| {
            let editor = ui
                .model_mut()
                .examples
                .advanced
                .editor
                .get_or_insert_with(|| {
                    cx.new(|cx| {
                        EditorState::new(w, cx)
                            .language("rust")
                            .line_number(true)
                            .searchable(true)
                            .soft_wrap(false)
                            .default_value(tr(SOURCE))
                    })
                })
                .clone();
            let reset = editor.clone();
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("代码编辑器"), move |ui, w, _| {
                    let s = &ui.model().examples.advanced;
                    div().h(body_height(w)).child(
                        Editor::new(&editor)
                            .label(tr("Rust 示例"))
                            .readonly(s.readonly),
                    )
                })
                .width(px(760.))
                .footer(move |ui, w, cx| {
                    let reset = reset.clone();
                    let readonly = ui.model().examples.advanced.readonly;
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(tr("只读"))
                        .child(ui.switch(
                            "read-only",
                            tr("只读"),
                            readonly,
                            false,
                            |ui, value, _, _| ui.model_mut().examples.advanced.readonly = value,
                            w,
                            cx,
                        ))
                        .child(
                            ui.btn(
                                "reset-source",
                                tr("还原示例"),
                                Some("ResetIcon"),
                                Tone::Plain,
                            )
                            .on_click(move |_, w, cx| {
                                reset.update(cx, |s, cx| s.set_value(tr(SOURCE), w, cx))
                            }),
                        )
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn diff(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("compare")
        .icon("ColumnsIcon")
        .label(tr("查看改动"))
        .on_click(cx.listener(|ui, _, w, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("代码差异"), |ui, w, _| {
                    div().h(body_height(w)).child(
                        Diff::new(&ui.model().examples.advanced.diff)
                            .line_number(true)
                            .syntax_highlight(true)
                            .sticky_header(true),
                    )
                })
                .width(px(920.))
                .footer(|ui, _, cx| {
                    let split =
                        ui.model().examples.advanced.diff.read(cx).mode() == DiffMode::Split;
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            ui.btn("next", tr("下一处改动"), Some("ChevronDown"), Tone::Plain)
                                .on_click(cx.listener(|ui, _, _, cx| {
                                    ui.model()
                                        .examples
                                        .advanced
                                        .diff
                                        .update(cx, |s, cx| s.next_change(cx))
                                })),
                        )
                        .child(
                            ui.btn(
                                "mode",
                                if split {
                                    tr("统一视图")
                                } else {
                                    tr("左右分栏")
                                },
                                Some("ColumnsIcon"),
                                Tone::Accent,
                            )
                            .on_click(cx.listener(
                                move |ui, _, _, cx| {
                                    ui.model().examples.advanced.diff.update(cx, |s, cx| {
                                        s.set_mode(
                                            if split {
                                                DiffMode::Unified
                                            } else {
                                                DiffMode::Split
                                            },
                                            cx,
                                        )
                                    });
                                    cx.notify();
                                },
                            )),
                        )
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn command(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let label = ui
        .model()
        .examples
        .advanced
        .last_command
        .clone()
        .unwrap_or_else(|| tr("搜索命令").into());
    Button::new("palette")
        .label(label)
        .icon("SearchIcon")
        .on_click(cx.listener(|ui, _, w, cx| {
            let state = ui.model().examples.advanced.command.clone();
            state.update(cx, |s, cx| s.set_query("", w, cx));
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("命令面板"), |ui, _, cx| {
                    Command::new(&ui.model().examples.advanced.command)
                        .placeholder(tr("输入命令或英文关键词"))
                        .height(px(202.))
                        .highlight_matches(true)
                        .footer(|_, _, cx| {
                            div()
                                .px_2()
                                .py_1()
                                .text_sm()
                                .text_color(Palette::current(cx).muted)
                                .child(tr("↑ ↓ 选择    Enter 执行    Esc 取消"))
                        })
                        .item(
                            CommandItem::new("theme", tr("切换明暗主题"))
                                .icon("ThemeIcon")
                                .keywords(["theme"]),
                        )
                        .item(
                            CommandItem::new("motion", tr("切换减少动效"))
                                .icon("MotionIcon")
                                .keywords(["motion"]),
                        )
                        .item(
                            CommandItem::new("layout", tr("切换网格与列表"))
                                .icon("ListIcon")
                                .keywords(["layout"]),
                        )
                        .separator()
                        .item(CommandItem::new("save", tr("保存到云端")).disabled(true))
                        .on_confirm(cx.listener(|ui, key: &SharedString, w, cx| {
                            ui.dismiss_panel(w, cx);
                            let message = match key.as_ref() {
                                "theme" => {
                                    super::preferences::toggle_theme(ui, w, cx);
                                    tr("已切换主题")
                                }
                                "motion" => {
                                    super::preferences::animations(ui, cx.reduce_motion(), w, cx);
                                    tr("已切换动效偏好")
                                }
                                "layout" => {
                                    super::set_list(ui, !ui.model().list);
                                    tr("已切换布局")
                                }
                                _ => return,
                            };
                            ui.model_mut().examples.advanced.last_command =
                                Some(tr("再次搜索命令").into());
                            ui.notify_toast(ToastKind::Success, message);
                            cx.notify();
                        }))
                })
                .width(px(500.))
                .close_on_outside(true),
                w,
                cx,
            );
            w.defer(cx, move |w, cx| state.focus_handle(cx).focus(w, cx));
        }))
        .into_any_element()
}

fn areas() -> [GridArea; 4] {
    [
        GridArea::new("docs").col(0).row(0).col_span(3).row_span(2),
        GridArea::new("review")
            .col(3)
            .row(0)
            .col_span(3)
            .row_span(2),
        GridArea::new("ideas").col(0).row(2).col_span(2).row_span(2),
        GridArea::new("active")
            .col(2)
            .row(2)
            .col_span(4)
            .row_span(2),
    ]
}
pub(super) fn grid_layout(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("arrange")
        .icon("AppsIcon")
        .label(tr("编辑网格"))
        .on_click(cx.listener(|ui, _, w, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("自由网格"), |ui, w, _| {
                    let p = ui.palette();
                    let items = [
                        ("docs", tr("文档"), "28", p.accent),
                        ("review", tr("待审核"), "6", p.io),
                        ("ideas", tr("灵感"), "14", p.memory),
                        ("active", tr("进行中"), "3", p.network),
                    ];
                    div()
                        .id("grid-viewport")
                        .max_h(body_height(w))
                        .overflow_y_scroll()
                        .p_1()
                        .child(
                            GridLayout::new("dashboard", &ui.model().examples.advanced.grid)
                                .row_height(px(48.))
                                .gap(px(8.))
                                .items(items.map(|(key, label, value, color)| {
                                    GridItem::new(key).accessibility_label(label).child(
                                        div()
                                            .debug_selector(move || format!("tile-{key}"))
                                            .flex()
                                            .flex_col()
                                            .justify_center()
                                            .size_full()
                                            .px_3()
                                            .overflow_hidden()
                                            .child(div().text_color(p.muted).child(label))
                                            .child(
                                                div()
                                                    .text_color(color)
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_size(theme::font(19.))
                                                    .child(value),
                                            ),
                                    )
                                })),
                        )
                })
                .width(px(710.))
                .footer(|ui, _, cx| {
                    ui.btn(
                        "reset-layout",
                        tr("还原布局"),
                        Some("ResetIcon"),
                        Tone::Plain,
                    )
                    .debug_selector(|| "reset-layout".into())
                    .on_click(cx.listener(|ui, _, _, cx| {
                        ui.model()
                            .examples
                            .advanced
                            .grid
                            .update(cx, |s, cx| s.set_areas(areas(), cx))
                    }))
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn text_view(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let html = ui.model().examples.advanced.html;
    let text = if html {
        TextView::html(
            "html-sample",
            tr("<p><strong>界面规范</strong></p><p>使用 <em>强调色</em> 标记主操作。</p>"),
        )
    } else {
        TextView::markdown("md-sample", tr("**交互规范**\n\n按 `Esc` 返回目录。"))
    };
    div()
        .w_full()
        .max_w(px(280.))
        .flex()
        .flex_col()
        .gap_2()
        .child(text.selectable(true))
        .child(
            div().flex().justify_end().child(
                Button::new("mode")
                    .small()
                    .label(if html {
                        tr("切换 Markdown")
                    } else {
                        tr("切换 HTML")
                    })
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        ui.model_mut().examples.advanced.html = !html;
                        cx.notify();
                    })),
            ),
        )
        .into_any_element()
}

pub(super) fn chart(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.advanced.chart;
    let names = [
        tr("柱状图"),
        tr("折线图"),
        tr("面积图"),
        tr("环形图"),
        tr("雷达图"),
        tr("蜡烛图"),
        tr("桑基图"),
        tr("散点图"),
        tr("径向条形图"),
    ];
    let data = [
        (tr("周一"), 18.),
        (tr("周二"), 36.),
        (tr("周三"), 24.),
        (tr("周四"), 42.),
        (tr("周五"), 30.),
    ];
    let graph = match i {
        5 => Chart::candlesticks(
            "bars",
            [
                Candle::new(tr("一"), 12., 23., 10., 19.),
                Candle::new(tr("二"), 19., 21., 13., 15.),
                Candle::new(tr("三"), 15., 28., 14., 24.),
                Candle::new(tr("四"), 24., 26., 15., 19.),
                Candle::new(tr("五"), 19., 27., 16., 23.),
            ],
        ),
        6 => Chart::sankey(
            "flow",
            [tr("草稿"), tr("评审"), tr("完成"), tr("待改")],
            [
                SankeyLink::new(0, 1, 12.),
                SankeyLink::new(1, 2, 9.),
                SankeyLink::new(1, 3, 3.),
            ],
        ),
        7 => Chart::scatter(
            "points",
            [(1., 18.), (2., 36.), (3., 24.), (4., 42.), (5., 30.)],
        )
        .label(tr("工作日与处理量"))
        .unit(tr("件"))
        .legend(ui.model().detail.is_some()),
        8 => Chart::radial_bars("rings", data, 50.)
            .label(tr("每周处理量"))
            .unit(tr("件"))
            .legend(ui.model().detail.is_some()),
        _ => Chart::new("series")
            .variant(
                [
                    ChartKind::Bar,
                    ChartKind::Line,
                    ChartKind::Area,
                    ChartKind::Pie,
                    ChartKind::Radar,
                ][i],
            )
            .data(data)
            .unit(tr("件"))
            .legend(ui.model().detail.is_some()),
    };
    let step = |forward: bool| {
        Button::new(if forward { "next" } else { "prev" })
            .small()
            .variant(Tone::Ghost)
            .icon(if forward {
                "ChevronRight"
            } else {
                "ChevronLeft"
            })
            .accessibility_label(if forward {
                tr("下一种图表")
            } else {
                tr("上一种图表")
            })
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().examples.advanced.chart =
                    (i + if forward { 1 } else { names.len() - 1 }) % names.len();
                cx.notify();
            }))
    };
    div()
        .w_full()
        .max_w(px(580.))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .w_full()
                .h(px(if ui.model().detail.is_some() {
                    184.
                } else {
                    84.
                }))
                .child(graph.label(names[i])),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap_2()
                .child(step(false))
                .child(names[i])
                .child(step(true)),
        )
        .into_any_element()
}

pub(super) fn carousel(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    let cards = [
        ("DocumentIcon", tr("整理文档"), "01", p.accent),
        ("GuideIcon", tr("阅读指南"), "02", p.memory),
        ("CheckIcon", tr("完成审核"), "03", p.network),
    ];
    div()
        .w_full()
        .max_w(px(430.))
        .h(px(if ui.model().detail.is_some() {
            190.
        } else {
            110.
        }))
        .child(
            Carousel::new("slides", &ui.model().examples.advanced.carousel)
                .label(tr("工作步骤"))
                .children(cards.map(|(glyph, title, index, color)| {
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_4()
                        .rounded(elegant_ui::design::radius::group())
                        .bg(color.opacity(0.09))
                        .child(icon(glyph, color).size(px(24.)))
                        .child(title)
                        .child(div().flex_1())
                        .child(
                            div()
                                .text_color(p.muted)
                                .text_size(theme::font(16.))
                                .child(index),
                        )
                })),
        )
        .into_any_element()
}
