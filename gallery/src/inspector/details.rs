//! Property metadata is shared with the external compile test. The live
//! preview never evaluates text entered as Rust code.
use super::schema::Method;
use super::*;

impl Method {
    pub(super) fn integration(self) -> Option<String> {
        (!self.template.is_empty()).then(|| {
            format!(
                "use elegant_ui::prelude::*;\n\n{}\n",
                self.template.replace("\\n", "\n")
            )
        })
    }

    pub(super) fn usage(self, ty: &str) -> String {
        if self.kind == "event" {
            return self.trigger(ty).to_owned();
        }
        let specific = match (ty, self.name) {
            (_, "bind") => tr("渲染时读字段，用户变更后写回。需要校验或延迟提交时用 on_change。"),
            (_, "write_to") => tr("实体继续持有交互状态，回调仅在值变化时更新宿主字段。"),
            (_, "track_focus" | "for_control") => tr("由宿主持有稳定的 FocusHandle，重绘时复用。"),
            (_, "tab_index") => tr("配合 Tab 导航使用。-1 跳过，0–32767 指定顺序。"),
            (_, "accessibility_label" | "aria_label") => {
                tr("为屏幕阅读器提供名称，纯图标控件请填写可理解的动作。")
            }
            (_, "accessibility_id") => tr("同一界面内保持唯一且稳定，便于辅助工具定位。"),
            ("AccordionItem", "open") => tr("父级显式设置展开键时，优先使用父级状态。"),
            ("FormField", "required") => tr("控制必填标识，提交校验由表单处理。"),
            ("Select" | "Combobox", "highlight_matches") => {
                tr("搜索启用后，高亮当前查询的匹配部分。")
            }
            ("Select", "cleanable") => tr("在常用属性中启用。清除时调用 on_clear，不生成空键。"),
            ("Select", "variable_item_height") => tr("在常用属性中为多行选项启用动态测量。"),
            ("Button", "preview_state") => tr("只影响预览，复制时不会写入任何模拟状态。"),
            ("Button", "loading_icon") => tr("加载中时显示。请使用图标库中登记的名称。"),
            ("Button", "loading") => tr("在常用属性中切换。加载中阻止重复激活，导出保留真实值。"),
            ("Button", "icon_size") => tr("需先选择图标，预览范围 8–64 px。"),
            (_, "tooltip_show_delay") => tr("需先填写悬停提示，范围 1–10000 ms。"),
            (_, "configure_input") => {
                tr("传入构建闭包，复用原来的输入实体，避免在 render 中重复订阅。")
            }
            (_, "new" | "state")
                if self.signature.contains("Entity<") || self.signature.contains("Context<") =>
            {
                tr("在宿主初始化时创建实体或委托，保留到视图关闭，重绘时复用。")
            }
            (_, "new") if self.signature.contains("ElementId") => {
                tr("同级实例使用不同的稳定 ID。切换文字、状态和语言时保留 ID。")
            }
            _ if self.kind == "template" && self.signature.contains("Fn") => {
                tr("在闭包中构造自定义内容或连接宿主行为，勿捕获短期借用。")
            }
            _ if self.kind == "template" && self.signature.contains("IntoIterator") => {
                tr("从宿主传入类型匹配的集合，重排时保留稳定的键。")
            }
            _ if self.kind == "template" && self.signature.contains("Entity<") => {
                tr("由宿主持有状态实体，传入引用或克隆句柄。")
            }
            _ => return self.hint(),
        };
        specific.to_owned()
    }

    fn trigger(self, ty: &str) -> &'static str {
        match (ty, self.name) {
            ("Command", "on_change") => tr("高亮移动时回调，执行命令请用 on_confirm。"),
            ("Command", "on_confirm") => tr("确认后执行所选命令，Esc 不会执行。"),
            ("Select", "on_change") => {
                tr("确认选择时回传稳定键，由宿主写回。高亮移动与取消不提交。")
            }
            ("Dialog", "on_ok" | "on_cancel") => tr("请求确认或取消时触发。返回 false 阻止关闭。"),
            ("Dialog", "on_enter") => tr("按下 Enter 时触发，由宿主决定是否继续提交。"),
            ("Diff", "on_text_click") => tr("点击差异文本时回调，返回值表示是否已处理。"),
            ("Slider", "on_change") => tr("滑块移动时报告新值，持久化可放到 on_release。"),
            ("BreadcrumbItem", "on_click") => {
                tr("激活子项时优先调用，避免与父级的导航回调重复执行。")
            }
            (_, "on_change") if self.extension == "OnChange" => {
                tr("通过 OnChange 特征报告变化，由宿主更新状态。")
            }
            (_, "on_change") => tr("值变更时通知宿主。受控值由宿主回写，实体保留自身交互状态。"),
            (_, "on_click") => tr("激活时触发，禁用时不执行"),
            (_, "on_confirm") => tr("确认选项时触发，取消不执行"),
            (_, "on_cancel") => tr("取消操作时通知宿主，不提交当前高亮项。"),
            (_, "on_clear") => tr("清除时由宿主取消选择，不发送空键"),
            (_, "on_release") => tr("结束拖动时提交最终值"),
            (_, "on_open_change") => tr("用户打开或关闭弹层时触发"),
            (_, "on_submit") => tr("提交表单时调用。校验成功后再保存，避免重复提交。"),
            (_, "on_paste") => tr("粘贴前交给宿主处理，返回值指示是否已处理。"),
            (_, "on_event") => tr("输入实体发出原始事件时调用，区分编辑和按键确认。"),
            (_, "on_close") => tr("关闭时通知宿主清理状态并恢复焦点。"),
            (_, "on_query") => tr("搜索词变化时调用，异步结果应核对请求标识。"),
            (_, "on_select") => tr("选中候选项时通知宿主，保留稳定键。"),
            (_, "on_complete") => tr("所有输入格填满时通知宿主，校验由宿主完成。"),
            (_, "on_resize") => tr("调整面板尺寸时报告最新尺寸。"),
            (_, "on_reorder") => tr("重新排序时报告原位置与目标位置。"),
            (_, "on_retry") => tr("请求重试时重新启动宿主任务。"),
            (_, "on_remove") => tr("请求移除条目时由宿主更新集合。"),
            (_, "on_request") => tr("展开尚未加载的节点时回传路径，由宿主加载子项。"),
            (_, "on_copied") => tr("复制完成后通知宿主显示反馈。"),
            (_, "on_add_annotation") => tr("请求添加批注时回传差异位置。"),
            (_, "on_reveal") => tr("内容显示时回传可见区域。"),
            (_, "on_toggle" | "on_toggle_click" | "on_task_toggle") => {
                tr("切换时将目标及状态交给宿主处理。")
            }
            (_, "on_mouse_down") => tr("指定鼠标按键按下时触发。"),
            (_, "on_mouse_enter") => tr("指针进入子项时调用。"),
            (
                _,
                "on_hover" | "on_token_hover" | "on_line_hover" | "on_text_hover" | "on_link_hover",
            ) => tr("悬停目标变化时触发，不提交选择。"),
            (_, "on_token_click" | "on_link_click" | "on_line_click") => {
                tr("点击对应内容时将目标交给宿主处理。")
            }
            _ => tr("回调由宿主注册，签名见上方"),
        }
    }
}

impl Inspector {
    fn initial_value(&self, method: Method, ty: &'static str) -> String {
        if method.kind == "runtime" {
            return tr("运行时值").into();
        }
        if method.kind == "event" {
            return tr("业务回调由宿主注册").into();
        }
        if method.kind == "constructor" {
            return if method.parameters.is_empty() {
                tr("无构造参数").into()
            } else {
                tr("按签名传入").into()
            };
        }
        let s = Props::initial(self.entry);
        let name = method.name;
        if self.component_index == 0 {
            if let Some(value) = s.extra.get(name) {
                return value.clone();
            }
            if s.picker() {
                let choice = &s.choice;
                match name {
                    "label" => return s.text,
                    "placeholder" => return choice.placeholder.clone(),
                    "search_placeholder" if choice.search => return choice.search_hint.clone(),
                    "search_placeholder" => return tr("未启用搜索").into(),
                    "items" | "item" | "item_disabled" => {
                        return choice
                            .options
                            .iter()
                            .map(|row| row.key.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                    }
                    "selected" => {
                        return choice
                            .selected
                            .clone()
                            .unwrap_or_else(|| tr("未选中").into());
                    }
                    "cleanable" => return choice.clearable.to_string(),
                    "variable_item_height" => return choice.variable.to_string(),
                    "menu_width" if choice.width > 0 => return format!("{} px", choice.width),
                    "menu_max_h" if choice.height > 0 => return format!("{} px", choice.height),
                    "menu_width" | "menu_max_h" => return tr("自动").into(),
                    _ => {}
                }
            }
            if matches!(method.kind, "quick" | "alias") {
                return match name {
                    "with_size" | "xsmall" | "small" | "large" => format!("{:?}", SIZES[s.size]),
                    "variant" if s.kind == Button => format!("{:?}", TONES[s.tone]),
                    "variant" => format!("{:?}", COLORS[s.color]),
                    "label" | "placeholder" | "name" | "title" => s.text,
                    "checked" => s.checked.to_string(),
                    "disabled" => s.disabled.to_string(),
                    "masked" => s.masked.to_string(),
                    "invalid" => s.invalid.to_string(),
                    "readonly" => s.readonly.to_string(),
                    "outline" => s.outline.to_string(),
                    "show_label" => s.show_label.to_string(),
                    "banner" => s.banner.to_string(),
                    "indeterminate" | "loading" | "running" => s.busy.to_string(),
                    "icon" => ICONS[s.icon].into(),
                    "corner_radius" => format!("{} px", RADII[s.radius]),
                    "accent" => tr("主题").into(),
                    "preview_state" => tr("自然").into(),
                    "value" | "lines" if matches!(s.kind, Rating | Skeleton) => s.value.to_string(),
                    "value" | "count" => (s.value * 20).to_string(),
                    _ => tr("沿用示例构造值").into(),
                };
            }
        }
        // Distinguish an omitted setter from an explicit false, zero, or
        // empty string. Host-bound properties are not constant defaults.
        match (ty, name) {
            ("FormField", "label") => tr("项目名称"),
            ("FormField", "required") | ("Grid", "multi_select")
                if self.entry.id == "multiple" || ty == "FormField" =>
            {
                "true"
            }
            ("AccordionItem" | "BreadcrumbItem" | "CommandItem" | "ListItem", "disabled") => {
                "false"
            }
            ("CommandItem", "label") => {
                if self.item_index == 0 {
                    tr("新建文件")
                } else {
                    tr("保存文档")
                }
            }
            ("AccordionItem", "title") => {
                if self.item_index == 0 {
                    tr("常规")
                } else {
                    tr("高级")
                }
            }
            ("AccordionItem", "open") => tr("父级展开键"),
            ("RadioGroup", "axis") => "Horizontal",
            ("Stepper", "step") => "1",
            ("Command", "height") => "132 px",
            ("HoverCard", "open_delay") => "250 ms",
            ("Sheet", "size") => "300 px",
            ("FormField", "visible") => "true",
            (_, "tab_stop") => tr("跟随键盘导航策略"),
            _ if method.kind == "template" => tr("由宿主或示例提供"),
            _ => tr("不覆盖，沿用示例构造值"),
        }
        .into()
    }

    pub(super) fn method_details(
        &self,
        field: Method,
        ty: &'static str,
        ui: &View,
        cx: &mut Context<View>,
    ) -> Div {
        let p = ui.palette();
        let mut title = div().flex().items_center().flex_wrap().gap_2().child(
            div()
                .text_color(p.ink)
                .child(format!("{ty}::{}", field.name)),
        );
        if !field.extension.is_empty() {
            title = title.child(div().text_color(p.muted).child(field.extension));
        }
        if !field.template.is_empty() {
            title = title.child(
                ui.btn_small(
                    "copy-api",
                    tr("复制接入示例"),
                    Some("CopyIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |view: &mut View, _, _, cx| {
                    if let Some(source) = field.integration() {
                        cx.write_to_clipboard(ClipboardItem::new_string(source));
                        view.notify_toast(ui::ToastKind::Success, tr("已复制接入示例"));
                        cx.notify();
                    }
                })),
            );
        }
        let features = if matches!(ty, "Editor" | "Diff" | "TextView") {
            tr("语法着色可选 syntax-highlighting")
        } else {
            tr("无需额外功能")
        };
        let mut panel = div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap_1()
            .text_size(ui::design::typography::caption())
            .child(title)
            .child(div().min_w_0().text_color(p.muted).child(field.signature))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .text_color(p.muted)
                    .child(format!(
                        "{} · {}",
                        tr("示例初值"),
                        self.initial_value(field, ty)
                    ))
                    .child(features),
            );
        if field.kind == "constructor" && !field.parameters.is_empty() {
            panel = panel.child(format!(
                "{} · {}",
                tr("构造参数"),
                field.parameters.replace(',', ", ")
            ));
        }
        if let Some(snippet) = field.integration() {
            panel = panel.child(
                div()
                    .id("api-example")
                    .w_full()
                    .min_w_0()
                    .rounded(ui::design::radius::control())
                    .border_1()
                    .border_color(p.stroke)
                    .bg(p.control_face)
                    .p_2()
                    .overflow_x_scroll()
                    .font_family(ui::theme::mono_font())
                    .text_color(p.ink)
                    .child(div().whitespace_nowrap().child(snippet)),
            );
        }
        panel
    }
}
