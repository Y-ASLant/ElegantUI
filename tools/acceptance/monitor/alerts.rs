//! History uses an SDK DataTable delegate and the same page policy as inventory.
use elegant_ui::{
    flow::{PageRequest, PagedResource},
    prelude::*,
};
use std::{num::NonZeroUsize, time::Duration};

const PAGE: usize = 10;
#[derive(Clone, PartialEq, Default)]
struct Query {
    source: u64,
    critical: bool,
    newest: bool,
}

struct Alarm {
    id: u64,
    caption: String,
    critical: bool,
}

#[derive(Default)]
struct Records(std::sync::Arc<[Alarm]>);
impl TableDelegate for Records {
    fn columns_count(&self, _: &App) -> usize {
        2
    }
    fn rows_count(&self, _: &App) -> usize {
        self.0.len()
    }
    fn column(&self, col: usize, _: &App) -> TableColumn {
        if col == 0 {
            TableColumn::new("alarm", "历史告警").width(px(250.))
        } else {
            TableColumn::new("status", "级别").width(px(130.))
        }
    }
    fn row_key(&self, row: usize, _: &App) -> Option<kit::component::SelectionKey> {
        self.0.get(row).map(|a| a.id.into())
    }
    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let alarm = &self.0[row];
        if col == 0 {
            div().child(alarm.caption.clone())
        } else {
            div().child(if alarm.critical { "高" } else { "一般" })
        }
    }
}

type Job = PageRequest<Query>;
fn read(job: &Job) -> (usize, Vec<Alarm>) {
    let q = job.query();
    let mut ids: Vec<u64> = (0..90).filter(|i| !q.critical || i % 3 == 0).collect();
    if q.newest {
        ids.reverse();
    }
    let total = ids.len();
    let range = job.range();
    let rows = ids
        .into_iter()
        .skip(range.start)
        .take(range.len())
        .map(|i| Alarm {
            id: q.source * 100 + i,
            critical: i % 3 == 0,
            caption: format!("织机 {} · 记录 {:03}", q.source % 2 + 1, i + 1),
        })
        .collect();
    (total, rows)
}

pub(super) struct Alerts {
    data: PagedResource<Query, Alarm>,
    table: Entity<TableState<Records>>,
    query: Query,
}

impl Alerts {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            table: cx.new(|cx| TableState::new(Records::default(), w, cx)),
            query: Query {
                newest: true,
                ..Default::default()
            },
            data: PagedResource::new(NonZeroUsize::new(PAGE).unwrap(), 2),
        };
        // The local stream includes an initial snapshot. Paging and changing
        // sources use the asynchronous path below.
        if let Some(job) = view.data.request(view.query.clone(), 0) {
            let page = read(&job);
            view.data.resolve(job, Ok(page));
            view.show(cx);
        }
        view
    }
    pub fn switch_to(&mut self, source: u64, cx: &mut Context<Self>) {
        self.query.source = source;
        self.load(0, false, cx);
    }
    fn show(&mut self, cx: &mut Context<Self>) {
        self.table.update(cx, |table, cx| {
            table.delegate_mut().0 = match self.data.state() {
                LoadState::Ready(page) => page.clone(),
                _ => Default::default(),
            };
            table.refresh(cx);
        });
        cx.notify();
    }

    fn load(&mut self, start: usize, fail: bool, cx: &mut Context<Self>) {
        if fail {
            self.data.invalidate();
        }
        let job = self.data.request(self.query.clone(), start);
        self.show(cx);
        if let Some(job) = job {
            cx.spawn(async move |owner, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                if job.is_cancelled() {
                    return;
                }
                let answer = if fail {
                    Err("读取告警超时".to_string())
                } else {
                    Ok(read(&job))
                };
                let _ = owner.update(cx, |s, cx| {
                    if s.data.resolve(job, answer) {
                        s.show(cx);
                    }
                });
            })
            .detach();
        }
    }
}

impl Render for Alerts {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let start = self.data.start();
        let total = self.data.total().unwrap_or(0);
        let failed = matches!(self.data.state(), LoadState::Failed(_));
        let status = match self.data.state() {
            LoadState::Loading => "正在读取告警".to_string(),
            LoadState::Failed(e) => e.to_string(),
            _ => format!("{} 条 · 第 {} 页", total, start / PAGE + 1),
        };
        layout::column()
            .size_full()
            .child(
                layout::row_for(cx)
                    .flex_wrap()
                    .child(status)
                    .child(layout::spacer())
                    .child(
                        Button::new("filter")
                            .label(if self.query.critical {
                                "全部"
                            } else {
                                "高优先级"
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.query.critical = !s.query.critical;
                                s.load(0, false, cx);
                            })),
                    )
                    .child(
                        Button::new("sort")
                            .label(if self.query.newest {
                                "倒序"
                            } else {
                                "正序"
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.query.newest = !s.query.newest;
                                s.load(0, false, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(DataTable::new(&self.table).accessibility_label("历史告警")),
            )
            .child(
                layout::row_for(cx)
                    .child(
                        Button::new("fail")
                            .label(if failed { "重试" } else { "模拟超时" })
                            .on_click(cx.listener(move |s, _, _, cx| s.load(start, !failed, cx))),
                    )
                    .child(layout::spacer())
                    .child(
                        Button::new("prev")
                            .label("上一页")
                            .disabled(start == 0)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.load(start.saturating_sub(PAGE), false, cx)
                            })),
                    )
                    .child(
                        Button::new("next")
                            .label("下一页")
                            .disabled(start + PAGE >= total)
                            .on_click(
                                cx.listener(move |s, _, _, cx| s.load(start + PAGE, false, cx)),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_pages_do_not_inherit_selection_and_a_failed_retry_can_recover() {
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Alerts::new);
        let settle = |cx: &mut kit::VisualTestContext| {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(120));
            cx.run_until_parked();
            cx.update(|w, cx| w.draw(cx).clear(cx));
        };
        settle(cx);
        let table = cx.update(|_, cx| view.read(cx).table.clone());
        table.update(cx, |t, cx| {
            assert_eq!(t.delegate().0.len(), PAGE);
            t.set_selected_row(0, cx);
            assert_eq!(t.selected_row(), Some(0));
        });
        view.update(cx, |s, cx| s.load(PAGE, false, cx));
        settle(cx);
        cx.update(|_, cx| {
            assert_eq!(table.read(cx).selected_row(), None);
            assert_eq!(table.read(cx).delegate().0[0].id, 79);
        });
        view.update(cx, |s, cx| s.load(PAGE, true, cx));
        settle(cx);
        cx.update(|_, cx| assert!(matches!(view.read(cx).data.state(), LoadState::Failed(_))));
        view.update(cx, |s, cx| s.load(PAGE, false, cx));
        settle(cx);
        cx.update(|_, cx| assert_eq!(table.read(cx).delegate().0[0].id, 79));
        view.update(cx, |s, cx| {
            s.load(PAGE * 2, false, cx);
            s.query.critical = true;
            s.switch_to(1, cx);
        });
        settle(cx);
        cx.update(|_, cx| {
            let s = view.read(cx);
            assert_eq!(s.data.total(), Some(30));
            assert_eq!(s.data.cached_pages(), 1);
            assert!(s.data.rows().iter().all(|a| a.critical && a.id >= 100));
        });
    }
}
