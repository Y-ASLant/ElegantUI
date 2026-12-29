//! Exercise the component builders used by the live preview.
use super::*;

pub(in super::super) fn cases(entry: &Entry) -> Vec<&'static str> {
    let kind = Kind::for_id(entry.id);
    if entry.module == "families" {
        return match entry.id {
            "interval_input" => vec!["control", "disabled", "empty", "invalid"],
            "format_select" | "sync_switch" => vec!["control", "disabled", "selected"],
            "review_popover" => vec!["control", "disabled", "expanded"],
            "button_group" | "toggle_group" | "toggle_button" => {
                vec!["control", "disabled", "selected"]
            }
            "input_group" => vec!["control", "disabled", "empty"],
            "otp_input" => vec!["control", "disabled", "partial", "masked"],
            "vertical_slider" => vec!["control", "disabled", "min", "max"],
            "progress_circle" => vec!["control", "min", "max", "busy"],
            _ => panic!("unregistered control {}", entry.id),
        };
    }
    if entry.id == "transfer_list" {
        return vec!["control", "disabled", "item-disabled"];
    }
    if entry.module == "suite" {
        return vec!["control", "disabled"];
    }
    if kind == Scenario {
        return match entry.id {
            "segments" => vec!["control", "disabled", "selected", "long", "item-disabled"],
            "breadcrumb" => vec!["control", "disabled", "long", "item-disabled"],
            "pagination" => vec!["control", "disabled", "first", "last", "compact"],
            "accordion" => vec!["control", "disabled", "expanded", "long", "item-disabled"],
            "collapsible" => vec!["control", "disabled", "expanded", "long"],
            "select" | "keyed" => vec!["control", "disabled", "selected", "long", "plain"],
            "dropdown_button" | "popover" => vec!["control", "disabled", "long"],
            "time_field" => vec!["control", "disabled", "invalid"],
            "slider" => vec!["control", "disabled", "min", "max"],
            "combobox" | "textarea" | "date" | "date_range" => vec!["control", "disabled", "long"],
            "color" | "editor" | "stepper" | "recorder" => vec!["control", "disabled"],
            "command" => vec!["control", "item-disabled", "header", "no-search"],
            "list_view" => vec!["control", "item-disabled", "suffix", "selected"],
            "side_menu" => vec!["control", "item-disabled", "selected", "collapsed"],
            _ => vec![],
        };
    }
    let mut result = Vec::new();
    if kind == Button {
        result.extend(["hover", "pressed", "focus"]);
    }
    if kind.disabled() {
        result.push("disabled");
    }
    if kind.toggle() {
        result.extend(["checked", "unchecked"]);
    }
    if kind == Checkbox {
        result.push("mixed");
    }
    if matches!(kind, Button | Progress | Spinner | Skeleton) {
        result.push("busy");
    }
    if matches!(kind, Alert | Tag | Pill | Badge) {
        result.push("error");
    }
    if matches!(kind, Input | Search) {
        result.push("focus");
    }
    if kind == Input {
        result.push("invalid");
    }
    match kind {
        Input | Search => result.push("readonly"),
        Tag => result.push("outline"),
        Alert => result.push("banner"),
        Label => result.push("masked"),
        Switch => result.push("labeled"),
        _ => {}
    }
    if kind.text() {
        result.push("long");
    }
    if !result.is_empty() {
        result.insert(0, "control");
    }
    result
}

pub(in super::super) fn apply(
    lab: &mut Inspector,
    case: &'static str,
    w: &mut Window,
    cx: &mut App,
) {
    lab.case = case;
    let s = &mut lab.props;
    s.busy = case == "busy";
    s.disabled = case == "disabled";
    s.readonly = case == "readonly";
    s.invalid = case == "invalid";
    s.outline = case == "outline";
    s.banner = case == "banner";
    s.masked = case == "masked";
    s.show_label = case == "labeled";
    s.checked = case != "unchecked";
    s.button_state = match case {
        "hover" => 1,
        "pressed" => 2,
        "focus" => 3,
        _ => 0,
    };
    if case == "error" {
        s.set_status(3);
    }
    if case == "min" {
        s.value = 0;
    } else if case == "max" {
        s.value = 5;
    }
    if case == "long" {
        s.text = "同步するフォルダー · 작업 공간 · Shared documents".to_owned();
    }
    if s.readonly {
        lab.input
            .update(cx, |v, cx| v.set_value("只读内容 · 001", w, cx));
    }
    if case == "focus" && matches!(s.kind, Input | Search) {
        lab.input.update(cx, |v, cx| v.focus(w, cx));
    }
    lab.code.take();
}

pub(in super::super) fn preview(
    lab: &Inspector,
    ui: &View,
    w: &mut Window,
    cx: &mut Context<View>,
) -> AnyElement {
    let case = lab.case;
    let disabled = lab.props.disabled;
    let label = lab.props.text.clone();
    let id = "state-control";
    let body = match lab.entry.id {
        "checkbox" => c::Checkbox::new(id)
            .label(label)
            .checked(lab.props.checked)
            .indeterminate(case == "mixed")
            .disabled(disabled)
            .into_any_element(),
        "segments" => c::Segments::new(id)
            .item(c::Segment::new("a", label))
            .item(c::Segment::new("b", "本月").disabled(case == "item-disabled"))
            .selected(if case == "selected" { "b" } else { "a" })
            .disabled(disabled)
            .into_any_element(),
        "breadcrumb" => c::Breadcrumb::new(id)
            .item(c::BreadcrumbItem::new("home", "主页"))
            .item(c::BreadcrumbItem::new("work", label).disabled(case == "item-disabled"))
            .item(c::BreadcrumbItem::new("draft", "草稿"))
            .on_change(|_, _, _| {})
            .disabled(disabled)
            .into_any_element(),
        "pagination" => c::Pagination::new(
            id,
            match case {
                "first" => 1,
                "last" => 18,
                _ => 9,
            },
            18,
        )
        .when(case == "compact", |p| p.compact())
        .disabled(disabled)
        .into_any_element(),
        "accordion" => c::Accordion::new(id)
            .item(c::AccordionItem::new("a", label, "每日备份"))
            .item(
                c::AccordionItem::new("b", "同步设置", "同步项目")
                    .disabled(case == "item-disabled"),
            )
            .when(case == "expanded", |a| a.expanded(["a"]))
            .disabled(disabled)
            .into_any_element(),
        "collapsible" => c::Collapsible::new(id)
            .label(label)
            .open(case == "expanded")
            .content("显示详细信息")
            .disabled(disabled)
            .into_any_element(),
        "select" | "keyed" => c::Select::new(id)
            .placeholder(label)
            .item("svg", "矢量图")
            .item("png", "位图")
            .when(case == "selected", |s| s.selected("svg"))
            .appearance(case != "plain")
            .disabled(disabled)
            .into_any_element(),
        "dropdown_button" => c::DropdownButton::new(id)
            .label(label)
            .item(c::MenuItem::new("png", "PNG"))
            .on_click(|_, _, _| {})
            .disabled(disabled)
            .into_any_element(),
        "popover" => c::Popover::new(id)
            .label(label)
            .child("详细信息")
            .disabled(disabled)
            .into_any_element(),
        "side_menu" => div()
            .h(px(136.))
            .child(
                c::Sidebar::new(id)
                    .item(c::SidebarItem::new("home", "首页").icon("AppsIcon"))
                    .item(
                        c::SidebarItem::new("work", "工作区")
                            .icon("FolderIcon")
                            .disabled(case == "item-disabled"),
                    )
                    .selected(if case == "selected" { "work" } else { "home" })
                    .collapsed(case == "collapsed"),
            )
            .into_any_element(),
        "time_field" => {
            let state = w.use_keyed_state(id, cx, c::TimeFieldState::new);
            c::TimeField::new(&state)
                .disabled(disabled)
                .invalid(case == "invalid")
                .into_any_element()
        }
        "stepper" => w
            .use_keyed_state(case, cx, |_, cx| {
                c::Stepper::new(3, 1..=10, cx).disabled(disabled)
            })
            .into_any_element(),
        "recorder" => w
            .use_keyed_state(case, cx, |_, cx| {
                c::ShortcutRecorder::new("Ctrl+K", cx).disabled(disabled)
            })
            .into_any_element(),
        "command" => {
            let state = w.use_keyed_state(id, cx, c::CommandState::new);
            c::Command::new(&state)
                .searchable(case != "no-search")
                .when(case == "header", |c| {
                    c.header(|_, _, _| div().px_2().child("最近使用"))
                })
                .height(px(160.))
                .item(c::CommandItem::new("open", "打开"))
                .item(c::CommandItem::new("close", "关闭").disabled(case == "item-disabled"))
                .into_any_element()
        }
        "list_view" => c::ListItem::new("report", "报告")
            .when(case == "suffix", |row| {
                row.suffix(|_, _| div().child("PDF"))
            })
            .selected(case == "selected")
            .disabled(case == "item-disabled")
            .into_any_element(),
        "transfer_list" => div()
            .h(px(190.))
            .w_full()
            .child(
                c::TransferList::new(id)
                    .item(c::ChoiceNode::new("title", "标题"))
                    .item(c::ChoiceNode::new("date", "日期").disabled(case == "item-disabled"))
                    .disabled(disabled),
            )
            .into_any_element(),
        "slider" => {
            let value = match case {
                "min" => 0.,
                "max" => 100.,
                _ => 42.,
            };
            let state = w.use_keyed_state(case, cx, |_, _| {
                c::SliderState::new()
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .default_value(value)
            });
            c::Slider::new(&state)
                .label(label)
                .disabled(disabled)
                .into_any_element()
        }
        "combobox" => {
            let state = w.use_keyed_state(id, cx, |w, cx| {
                c::Combobox::state([c::ComboItem::new("bj", "北京")], w, cx)
            });
            c::Combobox::new(&state)
                .placeholder(label)
                .disabled(disabled)
                .into_any_element()
        }
        "textarea" => {
            let state = w.use_keyed_state(id, cx, |w, cx| c::TextareaState::new(w, cx).rows(3));
            c::Textarea::new(&state)
                .placeholder(label)
                .disabled(disabled)
                .into_any_element()
        }
        "editor" => {
            let state = w.use_keyed_state(id, cx, |w, cx| {
                c::EditorState::new(w, cx).default_value("let value = 42;")
            });
            div()
                .w_full()
                .h(px(150.))
                .child(c::Editor::new(&state).disabled(disabled))
                .into_any_element()
        }
        "date" | "date_range" => {
            let state = w.use_keyed_state(id, cx, |w, cx| {
                if lab.entry.id == "date" {
                    c::DatePickerState::new(w, cx)
                } else {
                    c::DatePickerState::range(w, cx)
                }
            });
            c::DatePicker::new(&state)
                .placeholder(label)
                .disabled(disabled)
                .into_any_element()
        }
        "color" => {
            let state = w.use_keyed_state(id, cx, |w, cx| {
                c::ColorPickerState::new(w, cx).default_value(ui.palette().accent)
            });
            c::ColorPicker::new(&state)
                .label(label)
                .disabled(disabled)
                .into_any_element()
        }
        _ => return lab.preview(ui, w, cx),
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .child(body)
        .into_any_element()
}
