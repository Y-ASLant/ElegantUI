use super::*;

pub(in super::super) fn message_scroller(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("thread", cx, |_, cx| {
        MessageScrollerState::new(100, cx).with_uniform_item_height(px(32.))
    });
    div().w_full().h(px(126.)).child(
        MessageScroller::new("history", state, |i, _, _| {
            div()
                .h(px(32.))
                .child(local_fmt!("第 {} 条消息", "Message {}", i + 1))
        })
        .configured(props),
    )
}
pub(in super::super) fn speech_input(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("voice", cx, |_, cx| {
        SpeechState::new(cx).system_fallback(false)
    });
    SpeechButton::new(&state)
        .show_when_unsupported(true)
        .configured(props)
}
pub(in super::super) fn native_menu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("sort")
        .label(sample_text!("排序", "Sort"))
        .on_click(|event, w, cx| {
            NativeMenu::new()
                .menu(
                    sample_text!("全选", "Select all"),
                    Box::new(kit::component::input::SelectAll),
                )
                .show(event.position(), w, cx);
        })
}
pub(in super::super) fn questionnaire(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("survey", cx, |_, cx| {
        QuestionnaireState::new(
            vec![
                QuestionnaireItemDefinition::new(
                    "density",
                    sample_text!("布局密度", "Layout density"),
                )
                .with_required(true)
                .with_choice(QuestionnaireChoiceDefinition::new(
                    "compact",
                    sample_text!("紧凑", "Compact"),
                ))
                .with_choice(QuestionnaireChoiceDefinition::new(
                    "normal",
                    sample_text!("标准", "Standard"),
                )),
            ],
            cx,
        )
        .expect("distinct item keys")
    });
    div().w_full().child(
        Questionnaire::new(&state)
            .configured(props)
            .on_submit(|_, w, cx| {
                Toast::new(sample_text!("已提交", "Submitted")).show(w, cx);
            }),
    )
}
pub(in super::super) fn settings(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("settings", cx, SettingsState::new);
    let saved = w.use_keyed_state("save", cx, |_, _| true);
    let read = saved.clone();
    let toggle = SettingField::switch(
        move |cx| *read.read(cx),
        move |v, cx| {
            saved.update(cx, |current, cx| {
                *current = v;
                cx.notify();
            })
        },
    );
    let group = SettingGroup::new()
        .title(sample_text!("常规", "General"))
        .item(SettingItem::new(sample_text!("自动保存", "Auto save"), toggle).id("auto"));
    div().w_full().h(px(230.)).child(
        Settings::new("page")
            .state(&state)
            .page(SettingPage::new(sample_text!("工作区", "Workspace")).group(group))
            .configured(props),
    )
}
pub(in super::super) fn plot_primitives(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    struct Bars;
    impl IntoElement for Bars {
        type Element = PlotElement<Self>;
        fn into_element(self) -> Self::Element {
            PlotElement::new(self)
        }
    }
    impl Plot for Bars {
        fn paint(&mut self, bounds: kit::Bounds<kit::Pixels>, w: &mut Window, cx: &mut App) {
            let color = Palette::current(cx).accent;
            for (i, value) in [0.3, 0.5, 0.8].into_iter().enumerate() {
                let h = bounds.size.height * value;
                let p = kit::point(bounds.left() + px(36. * i as f32), bounds.bottom() - h);
                w.paint_quad(kit::fill(kit::Bounds::new(p, kit::size(px(24.), h)), color));
            }
        }
    }
    div().w(px(108.)).h(px(100.)).child(Bars)
}
pub(in super::super) fn searchable_list(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    struct Results(Vec<&'static str>);
    impl ListDelegate for Results {
        type Item = ListItem;
        fn items_count(&self, _: usize, _: &App) -> usize {
            self.0.len()
        }
        fn set_selected_index(
            &mut self,
            _: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) {
        }
        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) -> Option<ListItem> {
            let item = *self.0.get(ix.row)?;
            Some(ListItem::new(item, item))
        }
        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            cx: &mut Context<SearchableListState<Self>>,
        ) -> kit::Task<()> {
            self.0 = [
                sample_text!("草稿", "Draft"),
                sample_text!("项目", "Project"),
                sample_text!("已完成", "Complete"),
            ]
            .into_iter()
            .filter(|s| s.contains(query))
            .collect();
            cx.notify();
            kit::Task::ready(())
        }
    }
    let state = w.use_keyed_state("results", cx, |w, cx| {
        SearchableListState::new(
            Results(vec![
                sample_text!("草稿", "Draft"),
                sample_text!("项目", "Project"),
                sample_text!("已完成", "Complete"),
            ]),
            w,
            cx,
        )
        .searchable(true)
    });
    div().h(px(148.)).w_full().child(
        SearchableList::new(&state)
            .search_placeholder(sample_text!("输入关键词", "Enter keywords"))
            .configured(props),
    )
}
pub(in super::super) fn data_table(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    struct Rows;
    impl TableDelegate for Rows {
        fn columns_count(&self, _: &App) -> usize {
            2
        }
        fn rows_count(&self, _: &App) -> usize {
            100
        }
        fn column(&self, i: usize, _: &App) -> TableColumn {
            TableColumn::new(
                format!("col-{i}"),
                [
                    sample_text!("编号", "ID"),
                    sample_text!("文件名", "File name"),
                ][i],
            )
            .width(px(140.))
        }
        fn render_td(
            &mut self,
            row: usize,
            col: usize,
            _: &mut Window,
            _: &mut Context<TableState<Self>>,
        ) -> impl IntoElement {
            div().child(if col == 0 {
                row.to_string()
            } else {
                local_fmt!("文档 {row}", "Document {row}")
            })
        }
    }
    let state = w.use_keyed_state("table", cx, |w, cx| TableState::new(Rows, w, cx));
    div().w_full().h(px(200.)).child(
        DataTable::new(&state)
            .accessibility_label(sample_text!("全部文档", "All documents"))
            .configured(props),
    )
}
