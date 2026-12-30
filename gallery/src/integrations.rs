//! Compositions built directly from the public prelude and delegate APIs.
use super::View;
use super::locale::english as gallery_english;
use super::locale::tr;
use elegant_ui::component::{plot, setting, table};
use elegant_ui::{self as ui, prelude::*};
use gpui_kit::{AnyElement, Bounds, Pixels, Task, fill, point, size};
use ui::panel::Panel;

pub(super) struct State {
    pub(super) expanded: bool,
    calendar: Entity<CalendarState>,
    notifications: usize,
    alternate: bool,
    placement: usize,
    pub(super) tabs: Vec<&'static str>,
    pub(super) selected: &'static str,
    pub(super) bold: bool,
    pub(super) italic: bool,
    hints: bool,
    options: Entity<Options>,
}
#[derive(Default)]
struct Options {
    autosave: bool,
    preview: bool,
}
impl State {
    pub(super) fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            expanded: false,
            calendar: cx.new(|cx| CalendarState::new(w, cx)),
            notifications: 0,
            alternate: false,
            placement: 0,
            tabs: vec![tr("首页"), tr("文件"), tr("动态")],
            selected: tr("首页"),
            bold: false,
            italic: false,
            hints: false,
            options: cx.new(|_| Options::default()),
        }
    }
}

pub(super) fn calendar(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let state = ui.model().examples.integrations.calendar.clone();
    let date = state
        .read(cx)
        .date()
        .format("%Y-%m-%d")
        .unwrap_or_else(|| tr("选择日期").into());
    Button::new("monthly")
        .label(date)
        .icon("CalendarRangeIcon")
        .on_click(cx.listener(move |ui, _, w, cx| {
            let state = state.clone();
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("日历"), move |_, _, _| {
                    div().flex().justify_center().child(Calendar::new(&state))
                })
                .width(px(376.))
                .footer(|ui, _, cx| {
                    ui.btn("done", tr("完成"), None, Tone::Accent)
                        .on_click(cx.listener(|ui, _, w, cx| ui.dismiss_panel(w, cx)))
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn collapsible(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(320.))
        .child(
            Collapsible::new("summary")
                .label(tr("更多信息"))
                .open(ui.model().examples.integrations.expanded)
                .content(tr("此区域可以放置任意 GPUI 元素。"))
                .on_change(cx.listener(|ui, next: &bool, _, cx| {
                    ui.model_mut().examples.integrations.expanded = *next;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn notification(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let next = ui.model().examples.integrations.notifications + 1;
    Button::new("notify-center")
        .icon("BellIcon")
        .label(tr("推送通知"))
        .on_click(cx.listener(move |ui, _, w, cx| {
            ui.model_mut().examples.integrations.notifications = next;
            w.push_notification(
                Notification::success(local_fmt!("已完成第 {next} 次同步", "Sync {next} complete"))
                    .title(tr("工作区")),
                cx,
            );
            cx.notify();
        }))
        .into_any_element()
}

struct SamplePlot([f32; 6]);
impl IntoElement for SamplePlot {
    type Element = plot::PlotElement<Self>;
    fn into_element(self) -> Self::Element {
        plot::PlotElement::new(self)
    }
}
impl plot::Plot for SamplePlot {
    fn paint(&mut self, bounds: Bounds<Pixels>, w: &mut Window, cx: &mut App) {
        let step = bounds.size.width / self.0.len() as f32;
        let p = Palette::current(cx);
        for (i, v) in self.0.iter().enumerate() {
            let h = bounds.size.height * v.clamp(0., 1.);
            let rect = Bounds::new(
                point(
                    bounds.left() + step * (i as f32 + 0.13),
                    bounds.bottom() - h,
                ),
                size(step * 0.74, h),
            );
            w.paint_quad(fill(rect, p.accent.opacity(0.55 + 0.45 * v)).corner_radii(px(2.)));
        }
    }
}
pub(super) fn plot_primitives(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let next = ui.model().examples.integrations.alternate;
    let t = elegant_ui::motion::transition(
        "bars",
        f32::from(next),
        std::time::Duration::from_millis(250),
        w,
        cx,
    );
    let a = [0.38, 0.57, 0.51, 0.78, 0.43, 0.66];
    let b = [0.80, 0.48, 0.67, 0.37, 0.88, 0.52];
    let bars = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    div()
        .w_full()
        .max_w(px(340.))
        .flex()
        .gap_3()
        .items_center()
        .child(div().flex_1().h(px(72.)).child(SamplePlot(bars)))
        .child(
            Button::new("new-bars")
                .small()
                .label(tr("切换数据"))
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().examples.integrations.alternate = !next;
                    cx.notify();
                })),
        )
        .into_any_element()
}

fn folders() -> [(&'static str, [&'static str; 3]); 2] {
    [
        (tr("项目"), [tr("交互设计"), tr("组件开发"), tr("文档校对")]),
        (tr("文件"), [tr("设计规范"), tr("项目计划"), tr("图标清单")]),
    ]
}
struct GroupedResults {
    sections: Vec<Vec<&'static str>>,
    selected: Option<IndexPath>,
}
impl GroupedResults {
    fn matches(query: &str) -> Vec<Vec<&'static str>> {
        folders()
            .iter()
            .map(|(group, items)| {
                items
                    .iter()
                    .copied()
                    .filter(|text| group.contains(query) || text.contains(query))
                    .collect()
            })
            .collect()
    }
    fn label(&self, ix: IndexPath) -> Option<&'static str> {
        self.sections.get(ix.section)?.get(ix.row).copied()
    }
}
impl ListDelegate for GroupedResults {
    type Item = ListItem;
    fn sections_count(&self, _: &App) -> usize {
        self.sections.len()
    }
    fn items_count(&self, section: usize, _: &App) -> usize {
        self.sections.get(section).map_or(0, Vec::len)
    }
    fn render_section_header(
        &mut self,
        section: usize,
        _: &mut Window,
        cx: &mut Context<SearchableListState<Self>>,
    ) -> Option<impl IntoElement> {
        Some(
            div()
                .px_2()
                .py_1()
                .text_color(Palette::current(cx).muted)
                .child(folders().get(section)?.0),
        )
    }
    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<SearchableListState<Self>>,
    ) -> Option<Self::Item> {
        let text = self.label(ix)?;
        Some(ListItem::new(text, text))
    }
    fn item_accessibility_label(&self, ix: IndexPath, _: &App) -> Option<SharedString> {
        self.label(ix).map(Into::into)
    }
    fn perform_search(
        &mut self,
        q: &str,
        _: &mut Window,
        cx: &mut Context<SearchableListState<Self>>,
    ) -> Task<()> {
        self.sections = Self::matches(q.trim());
        self.selected = None;
        cx.notify();
        Task::ready(())
    }
    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<SearchableListState<Self>>,
    ) {
        self.selected = ix;
    }
    fn confirm(&mut self, _: bool, w: &mut Window, cx: &mut Context<SearchableListState<Self>>) {
        if let Some(text) = self.selected.and_then(|ix| self.label(ix)) {
            Toast::new(local_fmt!("已选择{text}", "Selected {text}")).show(w, cx);
        }
    }
}
pub(super) fn searchable_list(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("group-search")
        .icon("SearchIcon")
        .label(tr("搜索项目"))
        .on_click(cx.listener(|ui, _, w, cx| {
            let state = cx.new(|cx| {
                SearchableListState::new(
                    GroupedResults {
                        sections: GroupedResults::matches(""),
                        selected: None,
                    },
                    w,
                    cx,
                )
                .searchable(true)
            });
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("分组搜索"), move |_, _, _| {
                    div()
                        .h(px(322.))
                        .child(SearchableList::new(&state).search_placeholder(tr("搜索项目或文件")))
                }),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn settings(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let options = ui.model().examples.integrations.options.clone();
    Button::new("preferences-page")
        .icon("SettingsIcon")
        .label(tr("打开设置"))
        .on_click(cx.listener(move |ui, _, w, cx| {
            let options = options.clone();
            let state = cx.new(|cx| SettingsState::new(w, cx));
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("偏好设置"), move |_, w, _| {
                    let read = options.clone();
                    let write = options.clone();
                    let preview = options.clone();
                    let apply = options.clone();
                    let general = SettingGroup::new()
                        .title(tr("编辑"))
                        .item(
                            SettingItem::new(
                                tr("自动保存"),
                                setting::SettingField::switch(
                                    move |cx| read.read(cx).autosave,
                                    move |v, cx| {
                                        write.update(cx, |s, cx| {
                                            s.autosave = v;
                                            cx.notify();
                                        })
                                    },
                                ),
                            )
                            .id("save"),
                        )
                        .item(
                            SettingItem::new(
                                tr("显示预览"),
                                setting::SettingField::checkbox(
                                    move |cx| preview.read(cx).preview,
                                    move |v, cx| {
                                        apply.update(cx, |s, cx| {
                                            s.preview = v;
                                            cx.notify();
                                        })
                                    },
                                ),
                            )
                            .id("preview"),
                        );
                    div()
                        .h((w.viewport_size().height - px(220.)).clamp(px(220.), px(370.)))
                        .child(
                            Settings::new("preferences")
                                .state(&state)
                                .searchable(true)
                                .sidebar_width(px(178.))
                                .page(SettingPage::new(tr("工作区")).group(general)),
                        )
                })
                .width(px(706.)),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn side_sheet(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.integrations.placement;
    let (side, label) = [
        (Placement::Right, tr("右侧")),
        (Placement::Bottom, tr("下方")),
        (Placement::Left, tr("左侧")),
        (Placement::Top, tr("上方")),
    ][i];
    div()
        .flex()
        .gap_2()
        .items_center()
        .child(
            Button::new("placement")
                .variant(Tone::Ghost)
                .label(label)
                .on_click(cx.listener(move |ui, _, _, cx| {
                    ui.model_mut().examples.integrations.placement = (i + 1) % 4;
                    cx.notify();
                })),
        )
        .child(
            Button::new("show-sheet")
                .label(tr("打开抽屉"))
                .on_click(move |_, w, cx| {
                    w.open_sheet_at(side, cx, move |sheet, _, _| {
                        sheet
                            .title(local_fmt!("{label}抽屉", "{label} sheet"))
                            .size(px(284.))
                            .resizable(true)
                            .child(div().p_3().child(tr("拖动边缘调整尺寸。")))
                            .footer(
                                Button::new("close-sheet")
                                    .label(tr("完成"))
                                    .on_click(|_, w, cx| w.close_sheet(cx)),
                            )
                    });
                }),
        )
        .into_any_element()
}

#[derive(Clone)]
struct MovingTab(&'static str);
impl Render for MovingTab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        div()
            .bg(p.raised)
            .rounded(ui::design::radius::control())
            .px_3()
            .py_1()
            .text_color(p.ink)
            .child(self.0)
    }
}
pub(super) fn tab_bar(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let state = &ui.model().examples.integrations;
    let selected = state
        .tabs
        .iter()
        .position(|s| *s == state.selected)
        .unwrap_or(0);
    let owner = cx.weak_entity();
    TabBar::new("workspace-tabs")
        .underline()
        .selected_index(selected)
        .children(state.tabs.iter().enumerate().map(|(to, &name)| {
            let owner = owner.clone();
            Tab::new()
                .label(name)
                .debug_selector(move || format!("workspace-tab-{to}"))
                .on_drag(MovingTab(name), |item, _, _, cx| cx.new(|_| item.clone()))
                .on_drop(move |drag: &MovingTab, _, cx| {
                    let _ = owner.update(cx, |ui, cx| {
                        let tabs = &mut ui.model_mut().examples.integrations.tabs;
                        if let Some(from) = tabs.iter().position(|s| *s == drag.0)
                            && from != to
                            && to < tabs.len()
                        {
                            let item = tabs.remove(from);
                            tabs.insert(to, item);
                            cx.notify();
                        }
                    });
                })
        }))
        .on_change(cx.listener(|ui, index: &usize, _, cx| {
            let state = &mut ui.model_mut().examples.integrations;
            if let Some(name) = state.tabs.get(*index) {
                state.selected = name;
                cx.notify();
            }
        }))
        .into_any_element()
}

struct Documents {
    rows: Vec<(&'static str, usize)>,
    sort: Option<(usize, table::ColumnSort)>,
}
fn files() -> [(&'static str, usize); 5] {
    [
        (tr("项目简报"), 24),
        (tr("会议纪要"), 12),
        (tr("插画清单"), 36),
        (tr("设计稿"), 82),
        (tr("日程"), 8),
    ]
}
impl TableDelegate for Documents {
    fn row_key(&self, index: usize, _: &App) -> Option<kit::component::SelectionKey> {
        self.rows.get(index).map(|row| row.0.into())
    }

    fn columns_count(&self, _: &App) -> usize {
        2
    }
    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }
    fn column(&self, index: usize, _: &App) -> TableColumn {
        let (key, label, width) = if index == 0 {
            ("title", tr("文件名"), 244.)
        } else {
            ("size", tr("大小 (KB)"), 152.)
        };
        let order = self
            .sort
            .filter(|(i, _)| *i == index)
            .map(|(_, s)| s)
            .unwrap_or_default();
        TableColumn::new(key, label).width(px(width)).sort(order)
    }
    fn perform_sort(
        &mut self,
        col: usize,
        order: table::ColumnSort,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        use table::ColumnSort;
        self.sort = Some((col, order));
        self.rows = files().to_vec();
        if order != ColumnSort::Default {
            self.rows.sort_by(|a, b| {
                let compared = if col == 0 {
                    a.0.cmp(b.0)
                } else {
                    a.1.cmp(&b.1)
                };
                if order == ColumnSort::Descending {
                    compared.reverse()
                } else {
                    compared
                }
            });
        }
        cx.notify();
    }
    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div().child(self.text(row, col))
    }
    fn cell_label(&self, row: usize, col: usize, _: &App) -> Option<SharedString> {
        Some(self.text(row, col).into())
    }
    fn cell_text(&self, row: usize, col: usize, _: &App) -> String {
        self.text(row, col)
    }
}
impl Documents {
    fn text(&self, row: usize, col: usize) -> String {
        let (title, n) = self.rows[row];
        if col == 0 {
            title.to_owned()
        } else {
            n.to_string()
        }
    }
}
pub(super) fn data_table(_: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    Button::new("all-documents")
        .icon("ColumnsIcon")
        .label(tr("打开数据表"))
        .on_click(cx.listener(|ui, _, w, cx| {
            let table = cx.new(|cx| {
                TableState::new(
                    Documents {
                        rows: files().to_vec(),
                        sort: None,
                    },
                    w,
                    cx,
                )
                .cell_selectable(true)
                .multiple(true)
            });
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("文件列表"), move |_, _, _| {
                    div().h(px(240.)).child(
                        DataTable::new(&table)
                            .accessibility_label(tr("文件列表"))
                            .stripe(true)
                            .bordered(true),
                    )
                })
                .width(px(528.)),
                w,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn toolbar_group(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let state = &ui.model().examples.integrations;
    let tone = |active| if active { Tone::Accent } else { Tone::Ghost };
    Toolbar::new("formatting")
        .small()
        .child(
            ToolbarGroup::new("style")
                .label(tr("文字样式"))
                .child(
                    Button::new("bold")
                        .label(tr("加粗"))
                        .variant(tone(state.bold))
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().examples.integrations;
                            s.bold = !s.bold;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("italic")
                        .label(tr("斜体"))
                        .variant(tone(state.italic))
                        .on_click(cx.listener(|ui, _, _, cx| {
                            let s = &mut ui.model_mut().examples.integrations;
                            s.italic = !s.italic;
                            cx.notify();
                        })),
                ),
        )
        .child(
            Button::new("clear")
                .icon("ResetIcon")
                .accessibility_label(tr("清除样式"))
                .on_click(cx.listener(|ui, _, _, cx| {
                    let s = &mut ui.model_mut().examples.integrations;
                    s.bold = false;
                    s.italic = false;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn rich_tooltip(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let show = ui.model().examples.integrations.hints;
    ui.btn(
        "explainer",
        if show {
            tr("简短提示")
        } else {
            tr("详细提示")
        },
        Some("InfoIcon"),
        Tone::Plain,
    )
    .tooltip(move |w, cx| {
        Tooltip::element(move |_, cx| {
            let p = Palette::current(cx);
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(ui::icon("InfoIcon", p.accent))
                .child(if show {
                    tr("只读预览，修改不会保存。")
                } else {
                    tr("只读预览")
                })
        })
        .build(w, cx)
    })
    .on_click(cx.listener(move |ui, _, _, cx| {
        ui.model_mut().examples.integrations.hints = !show;
        cx.notify();
    }))
    .into_any_element()
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn document_table_copies_the_selected_rectangle() {
    struct Preview(Entity<TableState<Documents>>);
    impl Render for Preview {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DataTable::new(&self.0)
        }
    }
    let mut app = kit::TestAppContext::single();
    app.update(ui::init);
    let (view, cx) = app.add_window_view(|w, cx| {
        Preview(cx.new(|cx| {
            TableState::new(
                Documents {
                    rows: files().to_vec(),
                    sort: None,
                },
                w,
                cx,
            )
            .cell_selectable(true)
            .multiple(true)
        }))
    });
    cx.simulate_resize(size(px(680.), px(260.)));
    let table = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let table = view.read(cx).0.clone();
        table.update(cx, |state, cx| {
            state.set_selected_cell(0, 0, cx);
            state.focus_handle(cx).focus(w, cx);
        });
        w.draw(cx).clear(cx);
        table
    });
    cx.simulate_keystrokes("shift-right shift-down");
    cx.update(|_, cx| assert_eq!(table.read(cx).selected_cells(), Some((0..2, 0..2))));
    cx.dispatch_action(kit::component::input::Copy);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("项目简报\t24\n会议纪要\t12")
    );
    cx.update(|w, cx| {
        table.update(cx, |s, cx| {
            s.scroll_to_row(4, cx);
            s.delegate_mut()
                .perform_sort(1, table::ColumnSort::Ascending, w, cx);
            assert_eq!(s.delegate().rows.first(), Some(&("日程", 8)));
        })
    });
}
