//! Small, host-owned examples of composed GPUI Kit controls.
use super::locale::english as gallery_english;
use super::locale::tr;
use super::{View, inspector::suite_options};
use elegant_ui::prelude::*;
use kit::AnyElement;

pub(super) struct State {
    pub interval: Entity<InputState>,
    pub format: SharedString,
    pub select_open: bool,
    pub help: bool,
    pub sync: bool,
    pub alignment: usize,
    pub pinned: bool,
    pub styles: [bool; 3],
    pub domain: Entity<InputState>,
    pub code: Entity<OtpState>,
    pub usage: Entity<SliderState>,
    pub progress: u8,
}

impl State {
    #[cfg(feature = "ui-tests")]
    pub fn apply(&mut self, id: &str, case: &str, w: &mut Window, cx: &mut App) {
        let selected = case == "selected";
        match id {
            "interval_input" => self.interval.update(cx, |field, cx| {
                field.set_value(
                    match case {
                        "invalid" => "0",
                        "empty" => "",
                        _ => "15",
                    },
                    w,
                    cx,
                )
            }),
            "format_select" => self.format = if selected { "svg" } else { "png" }.into(),
            "review_popover" => self.help = case == "expanded",
            "sync_switch" => self.sync = selected,
            "button_group" => self.alignment = usize::from(selected),
            "toggle_button" => self.pinned = selected,
            "toggle_group" => self.styles = [true, selected, selected],
            "input_group" => self.domain.update(cx, |field, cx| {
                field.set_value(
                    match case {
                        "empty" => "",
                        "invalid" => "bad domain",
                        "readonly" => "docs.example.org",
                        "long" => "documents.example.org/teams/design/recently-shared-reports",
                        _ => "example.org",
                    },
                    w,
                    cx,
                );
                if case == "focus" {
                    field.focus(w, cx);
                }
            }),
            "otp_input" => self.code.update(cx, |state, cx| {
                state.set_masked(case == "masked", w, cx);
                state.set_value(
                    match case {
                        "partial" => "123",
                        "masked" => "123456",
                        _ => "",
                    },
                    w,
                    cx,
                );
            }),
            "vertical_slider" => self.usage.update(cx, |state, cx| {
                state.set_value(
                    match case {
                        "min" => 0.,
                        "max" => 100.,
                        _ => 40.,
                    },
                    w,
                    cx,
                );
            }),
            _ => {}
        }
    }

    pub fn new(w: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            interval: cx.new(|cx| InputState::new(w, cx).default_value("15")),
            format: "png".into(),
            select_open: false,
            help: false,
            sync: false,
            alignment: 0,
            pinned: false,
            styles: [true, false, false],
            domain: cx.new(|cx| InputState::new(w, cx).default_value("example.org")),
            code: cx.new(|cx| OtpState::new(6, w, cx)),
            usage: cx.new(|_| {
                SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(40.)
            }),
            progress: 60,
        }
    }
}

pub(super) fn button_group(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    let selected = ui.model().families.alignment;
    let palette = Palette::current(cx);
    ButtonGroup::new("align")
        .outline()
        .with_size(size)
        .disabled(disabled)
        .children(
            [
                ("left", tr("左对齐")),
                ("center", tr("居中")),
                ("right", tr("右对齐")),
            ]
            .into_iter()
            .enumerate()
            .map(|(index, (key, label))| {
                GroupButton::new(key)
                    .label(label)
                    .selected(index == selected)
                    .aria_selected(index == selected)
                    .when(index == selected, |b| {
                        b.font_weight(elegant_ui::theme::LABEL_WEIGHT)
                            .when(ThemeStyle::current().high_contrast, |b| {
                                b.bg(palette.accent).text_color(palette.on_accent)
                            })
                    })
            }),
        )
        .on_change(cx.listener(|ui, indices: &[usize], _, cx| {
            if let Some(&index) = indices.first() {
                ui.model_mut().families.alignment = index;
                cx.notify();
            }
        }))
        .into_any_element()
}

pub(super) fn toggle_button(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    Toggle::new("pin")
        .label(tr("置顶"))
        .outline()
        .checked(ui.model().families.pinned)
        .with_size(size)
        .disabled(disabled)
        .on_change(cx.listener(|ui, checked: &bool, _, cx| {
            ui.model_mut().families.pinned = *checked;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn toggle_group(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    let styles = ui.model().families.styles;
    ToggleGroup::new("format")
        .accessibility_label(tr("文字样式"))
        .segmented()
        .outline()
        .with_size(size)
        .disabled(disabled)
        .children(
            [
                ("bold", tr("粗体")),
                ("italic", tr("斜体")),
                ("underline", tr("下划线")),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (id, label))| Toggle::new(id).label(label).checked(styles[i])),
        )
        .on_change(cx.listener(|ui, values: &[bool], _, cx| {
            ui.model_mut().families.styles.copy_from_slice(values);
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn input_group(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    let domain = ui.model().families.domain.clone();
    div()
        .w_full()
        .max_w(px(320.))
        .child(
            InputGroup::new("website")
                .with_size(size)
                .disabled(disabled)
                .aria_label(tr("域名"))
                .input(InputGroupInput::new(&domain).text_left())
                .addon(
                    InputGroupAddon::new("scheme")
                        .when(kit::base::LayoutDirection::global(cx).is_rtl(), |a| {
                            a.align(InputGroupAddonAlignment::InlineEnd)
                        })
                        .child(InputGroupText::new().child("https://")),
                )
                .addon(
                    InputGroupAddon::new("actions")
                        .align(InputGroupAddonAlignment::InlineEnd)
                        .child(InputGroupButton::new("clear").label(tr("清空")).on_click(
                            move |_, w, cx| {
                                domain.update(cx, |s, cx| {
                                    s.set_value("", w, cx);
                                    s.focus(w, cx);
                                });
                            },
                        )),
                ),
        )
        .into_any_element()
}

pub(super) fn otp_input(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let normal = if ui.model().detail.is_some() {
        ControlSize::Medium
    } else {
        ControlSize::Small
    };
    let (size, disabled) = suite_options(ui, normal);
    let code = &ui.model().families.code;
    let count = code.read(cx).value().chars().count();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(
            OtpInput::new(code)
                .with_size(size)
                .groups(2)
                .disabled(disabled)
                .on_change(cx.listener(|_, _, _, cx| cx.notify()))
                .on_complete(cx.listener(|ui, _, _, cx| {
                    ui.notify_toast(ToastKind::Success, tr("已填满六位数字"));
                    cx.notify();
                })),
        )
        .child(
            div()
                .text_color(ui.palette().muted)
                .text_size(design::typography::caption())
                .child(local_fmt!(
                    "已输入 {count} / 6 位",
                    "{count} of 6 digits entered"
                )),
        )
        .into_any_element()
}

pub(super) fn vertical_slider(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    let usage = &ui.model().families.usage;
    let left = 100. - usage.read(cx).value().end();
    div()
        .flex()
        .items_center()
        .gap_3()
        .h(px(108.))
        .child(
            div()
                .debug_selector(|| "vertical-usage".into())
                .h_full()
                .child(
                    Slider::new(usage)
                        .label(tr("用量"))
                        .vertical()
                        .reverse()
                        .with_size(size)
                        .disabled(disabled)
                        .on_change(cx.listener(|_, _, _, cx| cx.notify())),
                ),
        )
        .child(
            div()
                .w(px(100.))
                .child(local_fmt!("剩余 {left:.0}%", "{left:.0}% left")),
        )
        .into_any_element()
}

pub(super) fn progress_circle(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let value = ui.model().families.progress;
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            ProgressCircle::new("export")
                .accessibility_label(tr("导出进度"))
                .size(design::layout::extent(56.))
                .value(f32::from(value))
                .child(
                    div()
                        .text_size(design::typography::caption())
                        .child(format!("{value}%")),
                ),
        )
        .child(
            Button::new("advance-progress")
                .label(if value == 100 {
                    tr("重置")
                } else {
                    tr("推进")
                })
                .on_click(cx.listener(|ui, _, _, cx| {
                    let value = &mut ui.model_mut().families.progress;
                    *value = if *value == 100 { 0 } else { *value + 20 };
                    cx.notify();
                })),
        )
        .into_any_element()
}

pub(super) fn interval_input(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    let model = &ui.model().families.interval;
    let text = model.read(cx).value();
    let invalid = !text.is_empty() && !matches!(text.parse::<u16>(), Ok(1..=60));
    div()
        .w_full()
        .max_w(px(220.))
        .flex()
        .flex_col()
        .gap_1()
        .child(
            TextField::new(model)
                .label(tr("刷新间隔"))
                .accessibility_id("refresh-minutes")
                .prefix(tr("每"))
                .suffix(tr("分钟"))
                .placeholder("1–60")
                .invalid(invalid)
                .with_size(size)
                .disabled(disabled)
                .on_change(cx.listener(|_, _, _, cx| cx.notify())),
        )
        .when(invalid, |d| {
            d.child(
                div()
                    .debug_selector(|| "interval-error".into())
                    .text_size(elegant_ui::design::typography::caption())
                    .text_color(Palette::current(cx).danger)
                    .child(tr("请输入 1–60 的整数")),
            )
        })
        .into_any_element()
}

pub(super) fn format_select(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    Select::new("format-choice")
        .label(tr("导出格式"))
        .search_placeholder(tr("搜索格式"))
        .highlight_matches(true)
        .empty(|_, cx| {
            div()
                .text_color(Palette::current(cx).muted)
                .child(tr("无匹配格式"))
        })
        .selected(ui.model().families.format.clone())
        .item("png", tr("PNG 位图"))
        .item_disabled("pdf", tr("PDF（不可用）"), true)
        .item("svg", tr("SVG 矢量图"))
        .item("webp", tr("WebP 位图"))
        .menu_width(px(208.))
        .menu_max_h(px(128.))
        .with_size(size)
        .disabled(disabled)
        .on_open_change(cx.listener(|ui, open: &bool, _, cx| {
            ui.model_mut().families.select_open = *open;
            cx.notify();
        }))
        .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
            ui.model_mut().families.format = key.clone();
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn review_popover(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    Popover::new("review")
        .label(tr("查看导出说明"))
        .icon("InfoIcon")
        .offset(design::space::RELATED)
        .overlay_closable(false)
        .open(ui.model().families.help)
        .content(|_, _, _| tr("导出会保留原图。按 Esc 关闭说明。"))
        .with_size(size)
        .disabled(disabled)
        .on_change(cx.listener(|ui, open: &bool, _, cx| {
            ui.model_mut().families.help = *open;
            cx.notify();
        }))
        .into_any_element()
}

pub(super) fn sync_switch(ui: &View, _: &mut Window, cx: &mut Context<View>) -> AnyElement {
    let (size, disabled) = suite_options(ui, ControlSize::Medium);
    Switch::new("sync")
        .label(tr("自动同步"))
        .label_side(Side::Right)
        .tooltip(tr("自动同步"))
        .color(ui.palette().success)
        .checked(ui.model().families.sync)
        .with_size(size)
        .disabled(disabled)
        .on_change(cx.listener(|ui, next: &bool, _, cx| {
            ui.model_mut().families.sync = *next;
            cx.notify();
        }))
        .into_any_element()
}
