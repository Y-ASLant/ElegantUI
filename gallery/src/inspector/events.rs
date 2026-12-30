//! Developer mode keeps only the current preview's recent events in memory.
use super::super::locale::english as gallery_english;
use super::super::locale::tr;
use super::*;
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct EventLog {
    entries: VecDeque<String>,
    pub(super) open: bool,
}

impl Inspector {
    pub(in super::super) fn set_developer_mode(&mut self, enabled: bool) {
        self.events = enabled.then(EventLog::default);
    }

    pub(super) fn record(&mut self, event: impl ToString) {
        if let Some(log) = &mut self.events {
            if log.entries.len() >= 40 {
                log.entries.pop_front();
            }
            log.entries.push_back(event.to_string());
        }
    }
}

fn current(ui: &mut View) -> Option<&mut EventLog> {
    ui.model_mut().inspector.as_mut()?.events.as_mut()
}

impl EventLog {
    pub(super) fn toggle(&self, ui: &View, cx: &mut Context<View>) -> gpui_kit::base::Button {
        ui.btn_small(
            "events",
            local_fmt!("事件 {}", "Events {}", self.entries.len()),
            None,
            Tone::Ghost,
        )
        .on_click(cx.listener(|ui, _, _, cx| {
            if let Some(log) = current(ui) {
                log.open = !log.open;
                cx.notify();
            }
        }))
    }

    pub(super) fn panel(&self, ui: &View, cx: &mut Context<View>) -> Div {
        let p = ui.palette();
        div()
            .debug_selector(|| "inspector-events".into())
            .border_t_1()
            .border_color(p.stroke)
            .p_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(tr("事件日志"))
                    .child(
                        ui.btn_small("clear-log", tr("清空"), None, Tone::Ghost)
                            .on_click(cx.listener(|ui, _, _, cx| {
                                if let Some(log) = current(ui) {
                                    log.entries.clear();
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .child(
                div()
                    .id("event-list")
                    .max_h(px(116.))
                    .overflow_y_scroll()
                    .font_family(ui::theme::mono_font())
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .when(self.entries.is_empty(), |d| {
                        d.debug_selector(|| "inspector-events-empty".into())
                            .child(tr("操作预览或修改属性以查看事件"))
                    })
                    .children(
                        self.entries
                            .iter()
                            .enumerate()
                            .rev()
                            .map(|(i, text)| div().child(format!("{:02}  {text}", i + 1))),
                    ),
            )
    }
}

pub(super) fn log(ui: &mut View, message: impl ToString, cx: &mut Context<View>) {
    if let Some(lab) = ui.model_mut().inspector.as_mut()
        && lab.events.is_some()
    {
        lab.record(message);
        cx.notify();
    }
}
