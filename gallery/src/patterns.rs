use super::View;
use super::locale::tr;
use super::models::{
    cores,
    domain::{CorePicker, Rule, RuleEditor},
};
use elegant_ui::ButtonExt as _;
use elegant_ui::component::{ColorPicker, ColorPickerState, DatePicker, DatePickerState};
use elegant_ui::{
    self as ui, ToastKind, Tone, layout,
    panel::Panel,
    patterns::{self, SectionRail, Step},
};
use gpui_kit::*;
use std::rc::Rc;

pub(super) struct State {
    cores: Entity<CorePicker>,
    rules: Entity<RuleEditor>,
    pub(super) step: usize,
    rail: Rc<SectionRail>,
    pub(super) color: Entity<ColorPickerState>,
    date: Entity<DatePickerState>,
    range: Entity<DatePickerState>,
    page: usize,
    side: usize,
    active: bool,
    marked: bool,
    arrive: usize,
    detail: bool,
}
impl State {
    pub(super) fn new(window: &mut Window, cx: &mut Context<View>) -> Self {
        let cpu =
            cores::CpuInfo::from_threads((0..16).map(|i| {
                cores::CpuThread::new(i as u8, if i < 12 { i / 2 } else { i - 6 }, i >= 12)
            }));
        let layout = cores::Layout::of(&cpu).unwrap_or_default();
        let accent = ui::Palette::current(cx).accent;
        Self {
            cores: cx.new(|_| CorePicker::new(layout)),
            rules: cx.new(|_| {
                RuleEditor::new(
                    Rule::new(tr("容量提醒")),
                    vec![tr("空间").into(), tr("配额").into()],
                )
            }),
            step: 0,
            rail: Default::default(),
            color: cx.new(|cx| ColorPickerState::new(window, cx).default_value(accent)),
            date: cx.new(|cx| DatePickerState::new(window, cx)),
            range: cx.new(|cx| DatePickerState::range(window, cx)),
            page: 0,
            side: 0,
            active: true,
            marked: false,
            arrive: 0,
            detail: false,
        }
    }
}

pub(super) fn welcome(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("start", tr("开始引导"), Some("SparkleIcon"), Tone::Accent)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.model_mut().examples.patterns.step = 0;
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("欢迎使用 ElegantUI"), |ui, _, cx| {
                    let steps = [
                        Step::new(
                            tr("浏览组件"),
                            tr("在侧栏选择分类，直接试用控件。"),
                            "AppsIcon",
                        ),
                        Step::new(
                            tr("查看示例"),
                            tr("点击组件名称，查看对应的 Rust 渲染函数。"),
                            "MonoFontIcon",
                        ),
                        Step::new(
                            tr("收藏常用组件"),
                            tr("点击星标，在当前会话中快速找到组件。"),
                            "StarIcon",
                        ),
                    ];
                    let owner = cx.weak_entity();
                    patterns::wizard(
                        &steps,
                        ui.model().examples.patterns.step,
                        ui.palette(),
                        cx,
                        move |step, win, cx| {
                            let _ = owner.update(cx, |ui, cx| {
                                if let Some(step) = step {
                                    ui.model_mut().examples.patterns.step = step;
                                } else {
                                    ui.dismiss_panel(win, cx);
                                    ui.notify_toast(ToastKind::Success, tr("引导完成"));
                                }
                                cx.notify();
                            });
                        },
                    )
                }),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn cores(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("cores", tr("选择核心"), Some("CpuIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("选择核心"), |ui, _, _| {
                    ui.model().examples.patterns.cores.clone()
                })
                .width(px(496.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn rules(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("rules", tr("编辑规则"), Some("RulesIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("编辑规则"), |ui, _, _| {
                    ui.model().examples.patterns.rules.clone()
                })
                .width(px(530.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn rail(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn("rail", tr("浏览章节"), Some("ListIcon"), Tone::Plain)
        .on_click(cx.listener(|ui, _, win, cx| {
            ui.show_panel(
                Panel::<super::Gallery>::new(tr("浏览章节"), |ui, win, cx| {
                    let p = ui.palette();
                    let sections = [tr("外观"), tr("排版"), tr("交互"), tr("数据"), tr("快捷键")]
                        .map(|title| {
                            let body = layout::panel(p).children((1..=4).map(|i| {
                                layout::detail(
                                    p,
                                    "InfoIcon",
                                    p.accent,
                                    format!("{title} · {i}"),
                                    tr("示例选项"),
                                    tr("滚动右侧内容或点击章节名称"),
                                )
                            }));
                            (title.into(), body.into_any_element())
                        });
                    div()
                        .h(px(360.))
                        .child(
                            ui.model()
                                .examples
                                .patterns
                                .rail
                                .view(Vec::from(sections), win, cx),
                        )
                })
                .width(px(614.)),
                win,
                cx,
            );
        }))
        .into_any_element()
}

pub(super) fn date(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(240.))
        .child(
            DatePicker::new(&ui.model().examples.patterns.date)
                .placeholder(tr("选择日期"))
                .clearable(true)
                .number_of_months(1),
        )
        .into_any_element()
}

pub(super) fn date_range(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    div()
        .w_full()
        .max_w(px(320.))
        .child(
            DatePicker::new(&ui.model().examples.patterns.range)
                .placeholder(tr("选择时间范围"))
                .clearable(true)
                .number_of_months(2),
        )
        .into_any_element()
}

pub(super) fn color(ui: &View, _: &mut Window, _: &mut Context<View>) -> AnyElement {
    let p = ui.palette();
    ColorPicker::new(&ui.model().examples.patterns.color)
        .featured_colors(vec![p.accent, p.cpu, p.memory, p.network, p.io, p.gpu])
        .label(tr("选择颜色"))
        .into_any_element()
}

pub(super) fn page_switch(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let i = ui.model().examples.patterns.page;
    let body = layout::detail(
        ui.palette(),
        "DocumentIcon",
        ui.palette().accent,
        if i == 0 {
            tr("第一项")
        } else {
            tr("第二项")
        },
        tr("文档预览"),
        tr("点击切换"),
    );
    gpui_kit::base::Button::new("change")
        .w(ui::design::layout::extent(150.))
        .h(ui::design::layout::extent(86.))
        .overflow_hidden()
        .child(layout::page(
            ("doc", i),
            if i == 0 { -1. } else { 1. },
            layout::Placement::Top,
            body.h_full(),
            cx,
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.patterns.page = 1 - i;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn side_nav(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let owner = cx.weak_entity();
    layout::navigation(
        "side-nav",
        &[
            ("home", tr("首页"), "AppsIcon"),
            ("prefs", tr("偏好设置"), "SettingsIcon"),
        ],
        ui.model().examples.patterns.side,
        layout::Placement::Side,
        w,
        cx,
        move |i, _, cx| {
            let _ = owner.update(cx, |ui, cx| {
                ui.model_mut().examples.patterns.side = i;
                cx.notify();
            });
        },
    )
    .into_any_element()
}

pub(super) fn details(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let expanded = ui.model().examples.patterns.detail;
    gpui_kit::base::Button::new("detail")
        .child(layout::detail(
            ui.palette(),
            "DocumentIcon",
            ui.palette().memory,
            tr("文档"),
            tr("使用指南"),
            if expanded {
                tr("12 页 · 2.7 MB")
            } else {
                tr("点击查看属性")
            },
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            ui.model_mut().examples.patterns.detail = !expanded;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn toolbar(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let state = &ui.model().examples.patterns;
    layout::toolbar_for(cx)
        .child(
            ui.btn(
                "arrange",
                tr("排序"),
                Some(if state.active {
                    "SortAscendingIcon"
                } else {
                    "SortDescendingIcon"
                }),
                Tone::Plain,
            )
            .on_click(cx.listener(|ui, _, _, cx| {
                let s = &mut ui.model_mut().examples.patterns;
                s.active = !s.active;
                cx.notify();
            })),
        )
        .child(
            ui.btn(
                "filter",
                tr("筛选"),
                Some("FilterIcon"),
                if state.marked {
                    Tone::Accent
                } else {
                    Tone::Plain
                },
            )
            .on_click(cx.listener(|ui, _, _, cx| {
                let s = &mut ui.model_mut().examples.patterns;
                s.marked = !s.marked;
                cx.notify();
            })),
        )
        .into_any_element()
}

pub(super) fn stagger(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let open = ui.model().examples.patterns.arrive == 1;
    let items = [tr("标题"), tr("日期"), tr("作者")].map(|name| {
        ui::settings::SectionCard::new(
            div().text_size(px(12.)).child(name).into_any_element(),
            [name.to_owned()],
        )
        .folded(name, open)
    });
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .child(
            ui.btn_small(
                "details",
                if open {
                    tr("收起字段")
                } else {
                    tr("展开字段")
                },
                None,
                Tone::Plain,
            )
            .debug_selector(|| "toggle-stagger".into())
            .on_click(cx.listener(move |ui, _, _, cx| {
                ui.model_mut().examples.patterns.arrive = usize::from(!open);
                cx.notify();
            })),
        )
        .child(ui::settings::section(
            tr("字段"),
            "",
            Vec::from(items),
            w,
            cx,
        ))
        .into_any_element()
}

pub(super) fn mica(ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let enabled = ui::theme::has_material(w, cx);
    ui.toggle(
        "material",
        tr("窗口材质"),
        enabled,
        !ui::theme::supports_mica() || ui::theme::ThemeStyle::current().requires_solid_background(),
        super::preferences::mica,
        w,
        cx,
    )
}

pub(super) fn caption(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    ui.btn(
        "window",
        tr("新建示例窗口"),
        Some("ExternalIcon"),
        Tone::Plain,
    )
    .on_click(cx.listener(|ui, _, parent, cx| {
        let initial = ui.model().preferences.profile.options.chrome.style;
        let material = ui::theme::has_material(parent, cx);
        let options = WindowOptions {
            window_background: if material {
                ui::theme::preferred_background()
            } else {
                gpui_kit::WindowBackgroundAppearance::Opaque
            },
            window_bounds: Some(WindowBounds::centered(None, size(px(620.), px(340.)), cx)),
            window_min_size: Some(size(px(520.), px(280.))),
            ..gpui_kit::component::TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, move |win, cx| {
            ui::theme::mica(material, win, cx);
            win.set_window_title(tr("标题栏示例"));
            cx.new(|cx| {
                ui::Surface::new((initial, 0usize), cx, |preview, _, cx| {
                    use ui::component::{Button, WindowFrame, WindowStyle};
                    let (style, selected) = *preview.model();
                    let pages = [tr("项目"), tr("最近"), tr("收藏")];
                    let styles = WindowStyle::ALL;
                    let picker = preview.select(
                        "example-window-style",
                        tr("窗口样式"),
                        super::preferences::style_labels(),
                        styles.iter().position(|s| *s == style),
                        false,
                        move |preview, i, _, cx| {
                            preview.model_mut().0 = styles[i];
                            cx.notify();
                        },
                        cx,
                    );
                    let sidebar = div().w(rems(7.)).p_2().flex().flex_col().gap_1().children(
                        pages.into_iter().enumerate().map(|(i, name)| {
                            Button::new(("preview-nav", i))
                                .label(name)
                                .variant(if i == selected {
                                    Tone::Plain
                                } else {
                                    Tone::Ghost
                                })
                                .on_click(cx.listener(move |preview, _, _, cx| {
                                    preview.model_mut().1 = i;
                                    cx.notify();
                                }))
                        }),
                    );
                    WindowFrame::new("caption-example")
                        .chrome(style)
                        .title_bar(
                            div()
                                .px_4()
                                .font_weight(ui::theme::LABEL_WEIGHT)
                                .child(tr("标题栏示例")),
                        )
                        .sidebar(sidebar)
                        .content(
                            div()
                                .p_4()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_3()
                                .child(super::heading(pages[selected]))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(tr("窗口样式"))
                                        .child(picker),
                                )
                                .child(
                                    div()
                                        .text_size(ui::design::typography::caption())
                                        .text_color(preview.palette().muted)
                                        .child(tr("仅在此窗口预览，不更改画廊设置。")),
                                ),
                        )
                })
            })
        })
        .detach_and_log_err(cx);
    }))
    .into_any_element()
}
