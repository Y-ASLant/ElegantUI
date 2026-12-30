//! Independent demos for the data-entry and workflow controls.
use super::View;
use super::locale::tr;
use elegant_ui::{self as ui, component::*};
use gpui_kit::AppContext;
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement, SharedString, Styled, Task, Window,
    div, px,
};
use std::time::Duration;

pub(super) struct State {
    pub tree: Vec<SharedString>,
    pub path: Vec<SharedString>,
    loaded: bool,
    fetch: Option<Task<()>>,
    pub transferred: Vec<SharedString>,
    pub properties: Vec<Property>,
    pub grid: Entity<DataGridState>,
    date: Entity<DatePickerState>,
    pub mask: Entity<InputState>,
    pub number: Entity<InputState>,
    pub completion: Entity<InputState>,
    suggestions: Vec<SharedString>,
    query_task: Option<Task<()>>,
    pub file: Option<SharedString>,
    pub percent: f32,
    pub step: Option<usize>,
    tour: [TourStep; 2],
    pub expanded: Vec<SharedString>,
}
impl State {
    pub(super) fn cancel_pending(&mut self) {
        self.fetch = None;
        self.query_task = None;
    }

    pub fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            tree: vec!["docs".into()],
            path: vec![],
            loaded: false,
            fetch: None,
            transferred: vec!["views".into()],
            properties: vec![
                Property::new("visible", tr("显示标题"), PropertyValue::Toggle(true)),
                Property::new(
                    "alignment",
                    tr("对齐方式"),
                    PropertyValue::Choice {
                        value: tr("居中").into(),
                        choices: vec![tr("靠左").into(), tr("居中").into(), tr("靠右").into()],
                    },
                ),
            ],
            grid: cx.new(|cx| {
                DataGridState::new(
                    [tr("项目"), tr("数量"), tr("单位")],
                    [
                        [tr("画板"), "12", tr("张")],
                        [tr("图标"), "32", tr("枚")],
                        [tr("草稿"), "8", tr("份")],
                    ],
                    w,
                    cx,
                )
                .validate(|e| {
                    if e.column == 1 && e.value.parse::<u32>().is_err() {
                        Err(tr("数量必须是非负整数").into())
                    } else {
                        Ok(())
                    }
                })
            }),
            date: cx.new(|cx| DateTimePicker::state(TimePrecision::Minute, w, cx)),
            mask: cx.new(|cx| MaskedInput::state("AA-9999", w, cx)),
            number: cx
                .new(|cx| NumberInput::state(0.0..=120.0, 0.25, 2, w, cx).default_value("12.50")),
            completion: cx.new(|cx| InputState::new(w, cx)),
            suggestions: vec!["Fluent".into(), "Fluent Light".into(), "Fluent Dark".into()],
            query_task: None,
            file: None,
            percent: 0.,
            step: None,
            tour: [
                TourStep::new(tr("添加项目"), tr("使用加号在工作区新建项目。")),
                TourStep::new(tr("查看收藏"), tr("点亮星标后可在收藏页找到项目。")),
            ],
            expanded: vec![],
        }
    }
}
fn pane(body: impl IntoElement) -> AnyElement {
    field_pane(400., body)
}

fn field_pane(width: f32, body: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .max_w(px(width))
        .min_w_0()
        .child(body)
        .into_any_element()
}
pub(super) fn tree_select(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    TreeSelect::new("project-folders")
        .with_size(size)
        .disabled(disabled)
        .placeholder(tr("选择文件夹"))
        .item(ChoiceNode::new("work", tr("工作区")).children([
            ChoiceNode::new("docs", tr("文档")),
            ChoiceNode::new("assets", tr("素材")),
            ChoiceNode::new("draft", tr("草稿")),
        ]))
        .item(ChoiceNode::new("archive", tr("归档")).disabled(true))
        .selected(ui.model().examples.suite.tree.clone())
        .on_change(cx.listener(|ui, keys: &[SharedString], _, cx| {
            ui.model_mut().examples.suite.tree = keys.to_vec();
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn cascader(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    let state = &ui.model().examples.suite;
    let mut design = ChoiceNode::new("design", tr("设计")).lazy(true);
    if state.loaded {
        design = design.children([
            ChoiceNode::new("icons", tr("图标")),
            ChoiceNode::new("layout", tr("布局")),
        ]);
    }
    Cascader::new("project-cascade")
        .with_size(size)
        .disabled(disabled)
        .item(design)
        .item(ChoiceNode::new("dev", tr("开发")).child(ChoiceNode::new("rust", "Rust")))
        .selected(state.path.clone())
        .on_change(cx.listener(|ui, path: &[SharedString], _, cx| {
            ui.model_mut().examples.suite.path = path.to_vec();
            cx.notify();
        }))
        .on_request(cx.listener(|ui, _: &[SharedString], _, cx| {
            ui.model_mut().examples.suite.fetch = Some(cx.spawn(async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(320))
                    .await;
                let _ = view.update(cx, |ui, cx| {
                    ui.model_mut().examples.suite.loaded = true;
                    cx.notify();
                });
            }));
        }))
        .into_any_element()
}

pub(super) fn transfer_list(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Small);
    pane(
        TransferList::new("display-columns")
            .with_size(size)
            .disabled(disabled)
            .items([
                ChoiceNode::new("title", tr("名称")),
                ChoiceNode::new("views", tr("浏览")),
                ChoiceNode::new("date", tr("日期")),
            ])
            .selected(ui.model().examples.suite.transferred.clone())
            .on_change(cx.listener(|ui, keys: &[SharedString], _, cx| {
                ui.model_mut().examples.suite.transferred = keys.to_vec();
                cx.notify();
            })),
    )
}

pub(super) fn property_grid(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Small);
    pane(
        PropertyGrid::new("card-props")
            .with_size(size)
            .disabled(disabled)
            .group(tr("卡片属性"), ui.model().examples.suite.properties.clone())
            .on_change(cx.listener(|ui, value: &Property, _, cx| {
                if let Some(row) = ui
                    .model_mut()
                    .examples
                    .suite
                    .properties
                    .iter_mut()
                    .find(|item| item.key == value.key)
                {
                    row.value = value.value.clone();
                    cx.notify();
                }
            })),
    )
}

pub(super) fn data_grid(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Small);
    pane(
        div()
            .h(ui::design::control_height(size) * 4. + px(2.))
            .child(
                DataGrid::new(&ui.model().examples.suite.grid)
                    .numeric_columns([1])
                    .with_size(size)
                    .disabled(disabled),
            ),
    )
}

pub(super) fn date_time_picker(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    field_pane(
        300.,
        DateTimePicker::new(&ui.model().examples.suite.date)
            .with_size(size)
            .disabled(disabled)
            .placeholder(tr("选择截止日期和时间"))
            .clearable(true)
            .on_change(cx.listener(|ui, event: &DatePickerEvent, _, cx| {
                let DatePickerEvent::Change(value) = event;
                let text = value
                    .format("%Y-%m-%d %H:%M")
                    .unwrap_or_else(|| tr("已清空").into());
                ui.notify_toast(ui::ToastKind::Info, text);
                cx.notify();
            })),
    )
}

pub(super) fn masked_input(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    field_pane(
        240.,
        MaskedInput::new(&ui.model().examples.suite.mask)
            .with_size(size)
            .disabled(disabled)
            .label(tr("编号　AA-9999")),
    )
}

pub(super) fn file_drop_zone(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    let s = &ui.model().examples.suite;
    pane(
        FileDropZone::new("local-files")
            .with_size(size)
            .disabled(disabled)
            .label(
                s.file
                    .clone()
                    .unwrap_or_else(|| tr("拖入文件或模拟传输").into()),
            )
            .progress(s.percent)
            .on_change(cx.listener(|ui, paths: &[std::path::PathBuf], _, cx| {
                if let Some(path) = paths.first() {
                    let state = &mut ui.model_mut().examples.suite;
                    state.file = path
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string().into());
                    state.percent = 25.;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|ui, _, _, cx| {
                let state = &mut ui.model_mut().examples.suite;
                if state.percent >= 100. {
                    state.percent = 0.;
                    state.file = None;
                } else {
                    state.percent += 25.;
                    state.file.get_or_insert_with(|| "sample.png".into());
                }
                cx.notify();
            })),
    )
}

pub(super) fn number_input(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    field_pane(
        200.,
        NumberInput::new(&ui.model().examples.suite.number)
            .with_size(size)
            .disabled(disabled)
            .label(tr("字间距"))
            .unit("px"),
    )
}

pub(super) fn auto_complete(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    field_pane(
        320.,
        AutoComplete::new(&ui.model().examples.suite.completion)
            .with_size(size)
            .disabled(disabled)
            .items(ui.model().examples.suite.suggestions.clone())
            .placeholder(tr("输入 Fluent 或 Elegant"))
            .on_change(cx.listener(|ui, text: &SharedString, _, cx| {
                let term = ui::search_fold::fold(text);
                ui.model_mut().examples.suite.query_task = Some(cx.spawn(async move |view, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(100))
                        .await;
                    let _ = view.update(cx, |ui, cx| {
                        ui.model_mut().examples.suite.suggestions = [
                            "Fluent",
                            "Fluent Light",
                            "Fluent Dark",
                            "ElegantUI",
                            "Elegant Gallery",
                        ]
                        .into_iter()
                        .filter(|s| ui::search_fold::contains(s, &term))
                        .map(SharedString::from)
                        .collect();
                        cx.notify();
                    });
                }));
            }))
            .on_confirm(cx.listener(|ui, name: &SharedString, _, cx| {
                ui.notify_toast(ui::ToastKind::Info, name.clone());
                cx.notify();
            })),
    )
}

pub(super) fn tour(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Medium);
    let s = &ui.model().examples.suite;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(s.tour[0].target(ui::icon("PlusIcon", ui.palette().ink)))
        .child(
            Button::new("start-tour")
                .label(tr("开始引导"))
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.model_mut().examples.suite.step = Some(0);
                    cx.notify();
                })),
        )
        .child(s.tour[1].target(ui::icon("StarIcon", ui.palette().ink)))
        .child(
            Tour::new("project-tour")
                .with_size(size)
                .disabled(disabled)
                .items(s.tour.clone())
                .current(s.step)
                .on_change(cx.listener(|ui, step: &Option<usize>, _, cx| {
                    ui.model_mut().examples.suite.step = *step;
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn event_timeline(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = super::inspector::suite_options(ui, ControlSize::Small);
    pane(
        Timeline::new("build-stages")
            .with_size(size)
            .disabled(disabled)
            .item(
                TimelineItem::new("start", tr("构建"))
                    .timestamp("09:12")
                    .variant(Status::Success)
                    .detail(tr("组件编译完成")),
            )
            .item(
                TimelineItem::new("test", tr("测试"))
                    .timestamp("09:15")
                    .variant(Status::Success)
                    .detail(tr("交互检查通过")),
            )
            .item(
                TimelineItem::new("ship", tr("发布"))
                    .timestamp("09:18")
                    .variant(Status::Warning)
                    .detail(tr("等待确认")),
            )
            .expanded(ui.model().examples.suite.expanded.clone())
            .on_change(cx.listener(|ui, v: &[SharedString], _, cx| {
                ui.model_mut().examples.suite.expanded = v.to_vec();
                cx.notify();
            })),
    )
}
