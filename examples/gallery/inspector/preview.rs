use super::*;
impl Inspector {
    pub(super) fn preview(&self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> AnyElement {
        let s = &self.props;
        let id = "live-control";
        let size = SIZES[s.size];
        let label = SharedString::from(s.text.clone());
        let status = COLORS[s.color];
        let checked = |ui: &mut View, value: &bool, _: &mut Window, cx: &mut Context<View>| {
            events::log(ui, format_args!("on_change({value})"), cx);
            update(ui, cx, |s| s.checked = *value)
        };
        let child = match s.kind {
            Button => c::Button::new(id)
                .label(label)
                .variant(TONES[s.tone])
                .corner_radius(px(RADII[s.radius] as f32))
                .when(s.paint != 0, |b| b.accent(rgb(PAINTS[s.paint]).into()))
                .preview_state(STATES[s.button_state])
                .loading(s.busy)
                .when(s.icon != 0, |b| b.icon(ICONS[s.icon]))
                .with_size(size)
                .disabled(s.disabled)
                .on_click(cx.listener(|ui, _, _, cx| {
                    events::log(ui, "on_click()", cx);
                    ui.notify_toast(ui::ToastKind::Success, "已触发点击");
                    cx.notify();
                }))
                .configured(s)
                .into_any_element(),
            Switch => c::Switch::new(id)
                .show_label(s.show_label)
                .label(label)
                .checked(s.checked)
                .with_size(size)
                .disabled(s.disabled)
                .on_change(cx.listener(checked))
                .configured(s)
                .into_any_element(),
            Checkbox => c::Checkbox::new(id)
                .label(label)
                .checked(s.checked)
                .with_size(size)
                .disabled(s.disabled)
                .on_change(cx.listener(checked))
                .configured(s)
                .into_any_element(),
            Radio => c::Radio::new(id)
                .label(label)
                .checked(s.checked)
                .with_size(size)
                .disabled(s.disabled)
                .on_change(cx.listener(checked))
                .configured(s)
                .into_any_element(),
            Progress => c::Progress::new(id)
                .label(label)
                .value((s.value * 20) as f32)
                .indeterminate(s.busy)
                .variant(status)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Ring => c::ProgressCircle::new(id)
                .accessibility_label("导出进度")
                .with_size(size)
                .value((s.value * 20) as f32)
                .loading(s.busy)
                .configured(s)
                .into_any_element(),
            Pill => c::StatusPill::new(label)
                .variant(status)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Tag => c::Tag::new(id)
                .when(s.outline, |t| t.outline())
                .label(label)
                .variant(status)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Badge => c::Badge::new()
                .inline(true)
                .count(s.value * 20)
                .child(label)
                .variant(status)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Alert => c::Alert::new(id, label)
                .banner(s.banner)
                .variant(status)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Avatar => c::Avatar::new(id)
                .name(label)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Label => c::Label::new(label)
                .masked(s.masked)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Link => c::Link::new(id)
                .on_click(cx.listener(|ui, _, _, cx| {
                    ui.notify_toast(ui::ToastKind::Info, "已触发链接");
                    cx.notify();
                }))
                .label(label)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Rating => c::Rating::new(id)
                .value(s.value)
                .with_size(size)
                .disabled(s.disabled)
                .on_change(cx.listener(|ui, v: &usize, _, cx| update(ui, cx, |s| s.value = *v)))
                .configured(s)
                .into_any_element(),
            Spinner => c::Spinner::new(id)
                .running(s.busy)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Keycaps => c::Keycaps::new(s.text.split('+').map(str::to_owned))
                .with_size(size)
                .configured(s)
                .into_any_element(),
            EmptyState => c::Empty::new(id)
                .title(label)
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Skeleton => c::Skeleton::new(id)
                .lines(s.value.max(1))
                .loading(s.busy)
                .child("Ready")
                .with_size(size)
                .configured(s)
                .into_any_element(),
            Input => c::TextField::new(&self.input)
                .invalid(s.invalid)
                .readonly(s.readonly)
                .placeholder(label)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Search => c::SearchField::new(&self.input)
                .readonly(s.readonly)
                .placeholder(label)
                .with_size(size)
                .disabled(s.disabled)
                .configured(s)
                .into_any_element(),
            Scenario if s.picker() => s.preview_select(cx),
            Scenario => w.with_id((self.entry.id, self.revision), |w| {
                live_sample(self.entry.id, w, cx, s)
                    .unwrap_or_else(|| (self.entry.render)(ui, w, cx))
            }),
        };
        let child = if s.kind == Input {
            div().w_full().min_w_0().child(child).into_any_element()
        } else if s.kind == Progress {
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().truncate().child(s.text.clone()))
                .child(child)
                .into_any_element()
        } else if s.kind == Switch {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(s.text.clone())
                .child(child)
                .into_any_element()
        } else {
            child
        };
        self.preview_frame(child, ui, cx)
    }

    pub(super) fn preview_frame(
        &self,
        child: AnyElement,
        ui: &View,
        cx: &mut Context<View>,
    ) -> AnyElement {
        let s = &self.props;
        div()
            .id("live-frame")
            .when(self.events.is_some(), |d| {
                d.capture_any_mouse_down(cx.listener(|ui, ev: &MouseDownEvent, _, cx| {
                    events::log(ui, format_args!("pointer · {:?}", ev.button), cx)
                }))
                .capture_key_down(cx.listener(|ui, e: &KeyDownEvent, _, cx| {
                    let key = if e.keystroke.key.chars().count() > 1 {
                        e.keystroke.key.as_str()
                    } else {
                        "输入"
                    };
                    events::log(ui, format_args!("keyboard · {key}"), cx);
                }))
            })
            .debug_selector(|| "live-preview".into())
            .w_full()
            .min_h(px(160.))
            .flex()
            .justify_center()
            .items_center()
            .p_3()
            .child(s.frame(child, ui.palette()))
            .into_any_element()
    }
}
