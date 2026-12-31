//! A deterministic product service. No network and no reference to Gallery state.
use elegant_ui::{
    flow::{PageRequest, PagedResource},
    prelude::*,
};
use std::{num::NonZeroUsize, time::Duration};

const SIZE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Product(pub u32);
impl Product {
    pub fn title(self) -> String {
        let label = ["棉纱", "织带", "衬布", "标签"][self.0 as usize % 4];
        format!("{label} · {:03}", self.0 + 1)
    }
    fn key(self) -> String {
        format!("sku-{}", self.0)
    }
}

#[derive(Clone, Default, PartialEq)]
struct Query {
    filter: String,
    reverse: bool,
}

type Job = PageRequest<Query>;
type Reply = Result<(usize, Vec<Product>), String>;

fn fetch(job: &Job) -> Reply {
    let q = job.query();
    let mut list: Vec<_> = (0..64)
        .map(Product)
        .filter(|p| p.title().contains(&q.filter))
        .collect();
    if q.reverse {
        list.reverse()
    }
    let range = job.range();
    Ok((
        list.len(),
        list.into_iter()
            .skip(range.start)
            .take(range.len())
            .collect(),
    ))
}

pub(super) struct Catalog {
    grid: Entity<Grid>,
    active: Product,
    query: Query,
    search: Entity<InputState>,
    data: PagedResource<Query, Product>,
    _selection: Subscription,
}

impl kit::EventEmitter<Product> for Catalog {}

impl Catalog {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let grid = cx.new(|cx| {
            Grid::new(vec![Column::new("name", "商品", px(212.))], vec![], cx).multi_select(false)
        });
        let selection = cx.subscribe(&grid, |s, _, event, cx| {
            let GridEvent::Selection(keys) = event else {
                return;
            };
            let Some(key) = keys.first() else { return };
            if let Some(product) = s.data.rows().iter().find(|item| item.key() == *key) {
                cx.emit(*product);
            }
        });
        let mut catalog = Self {
            grid,
            active: Product(0),
            query: Query::default(),
            search: cx.new(|cx| InputState::new(w, cx)),
            data: PagedResource::new(NonZeroUsize::new(SIZE).unwrap(), 3),
            _selection: selection,
        };
        if let Some(job) = catalog.data.request(catalog.query.clone(), 0) {
            let reply = fetch(&job);
            catalog.deliver(job, reply, cx);
        }
        catalog
    }

    pub fn follow(&mut self, product: Product, cx: &mut Context<Self>) {
        self.active = product;
        let key = self.data.rows().contains(&product).then(|| product.key());
        self.grid.update(cx, |grid, cx| {
            grid.set_selected_key(key.as_deref(), cx);
        });
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        let rows = self
            .data
            .rows()
            .iter()
            .map(|p| Row::new(p.key(), p.title()))
            .collect();
        self.grid.update(cx, |grid, cx| grid.replace_rows(rows, cx));
        self.follow(self.active, cx);
        cx.notify();
    }

    fn deliver(&mut self, job: Job, reply: Reply, cx: &mut Context<Self>) {
        if self.data.resolve(job, reply) {
            self.show(cx)
        }
    }

    fn request(&mut self, start: usize, cx: &mut Context<Self>) {
        let Some(job) = self.data.request(self.query.clone(), start) else {
            self.show(cx);
            return;
        };
        // Clear the previous page before accepting a click for the new query.
        self.show(cx);
        let delay = if job.query().filter.chars().count() == 1 {
            350
        } else {
            60
        };
        cx.spawn(async move |owner, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(delay))
                .await;
            if job.is_cancelled() {
                return;
            }
            let result = fetch(&job);
            let _ = owner.update(cx, |s, cx| s.deliver(job, result, cx));
        })
        .detach();
    }
}

impl Render for Catalog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let start = self.data.start();
        let total = self.data.total().unwrap_or_default();
        let title = match self.data.state() {
            LoadState::Loading => "查询中".into(),
            LoadState::Failed(e) => e.to_string(),
            LoadState::Empty => "没有符合条件的商品".into(),
            _ => format!("第 {} 页 · 共 {total} 件", start / SIZE + 1),
        };
        layout::column()
            .size_full()
            .gap_2()
            .child(
                SearchField::new(&self.search)
                    .placeholder("筛选商品")
                    .on_change(cx.listener(|s, term: &SharedString, _, cx| {
                        s.query.filter = term.trim().to_owned();
                        s.request(0, cx);
                    })),
            )
            .child(
                layout::row_for(cx).justify_between().child(title).child(
                    Button::new("direction")
                        .label(if self.query.reverse {
                            "倒序"
                        } else {
                            "正序"
                        })
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.query.reverse = !s.query.reverse;
                            s.request(0, cx);
                        })),
                ),
            )
            .child(div().flex_1().min_h_0().child(self.grid.clone()))
            .child(
                layout::row_for(cx)
                    .justify_between()
                    .child(
                        Button::new("prev")
                            .label("上一页")
                            .disabled(start == 0)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.request(start.saturating_sub(SIZE), cx)
                            })),
                    )
                    .child(
                        Button::new("next")
                            .label("下一页")
                            .disabled(start + SIZE >= total)
                            .on_click(cx.listener(move |s, _, _, cx| s.request(start + SIZE, cx))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_follows_the_product_across_pages_and_unsaved_edits() {
        use crate::Inventory;
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Inventory::new);
        cx.simulate_resize(kit::size(px(1140.), px(640.)));
        let catalog = cx.update(|_, cx| view.read(cx).catalog.clone());
        let grid = cx.update(|_, cx| catalog.read(cx).grid.clone());
        let draw = |cx: &mut kit::VisualTestContext| {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(230));
            cx.run_until_parked();
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            });
        };
        draw(cx);
        cx.update(|_, cx| assert_eq!(grid.read(cx).selected(), ["sku-0"]));
        catalog.update(cx, |s, cx| {
            s.query.filter = "织带".into();
            s.query.reverse = true;
            s.request(SIZE, cx);
        });
        draw(cx);
        cx.update(|_, cx| assert!(grid.read(cx).selected().is_empty()));
        cx.simulate_click(kit::point(px(65.), px(142.)), Default::default());
        draw(cx);
        cx.update(|w, cx| {
            assert_eq!(grid.read(cx).selected(), ["sku-29"]);
            view.update(cx, |v, cx| {
                assert_eq!(v.active, Product(29));
                v.reshape(w, cx, |rows| rows.reverse());
            });
        });
        draw(cx);
        cx.simulate_click(kit::point(px(65.), px(172.)), Default::default());
        draw(cx);
        cx.update(|w, cx| {
            assert_eq!(grid.read(cx).selected(), ["sku-29"]);
            view.update(cx, |v, cx| {
                assert_eq!(v.pending, Some(Product(25)));
                v.select(Product(29), w, cx);
                v.request_save(w, cx);
            });
        });
        draw(cx);
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                assert_eq!(v.store.history.len(), 1);
                assert_eq!(v.store.latest.rows[0].sku, "C");
                v.select(Product(25), w, cx);
                assert_eq!(v.store.latest.rows[0].sku, "A");
                assert!(v.store.history.is_empty());
                v.select(Product(29), w, cx);
                assert_eq!(v.draft.value().rows[0].sku, "C");
            });
        });
        catalog.update(cx, |s, cx| s.request(0, cx));
        draw(cx);
        cx.update(|_, cx| assert!(grid.read(cx).selected().is_empty()));
        catalog.update(cx, |s, cx| s.request(SIZE, cx));
        draw(cx);
        cx.update(|_, cx| assert_eq!(grid.read(cx).selected(), ["sku-29"]));
    }

    #[test]
    fn settling_queries_in_reverse_order_only_updates_the_latest_grid() {
        let mut app = kit::TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Catalog::new);
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            view.update(cx, |s, cx| {
                let first = s
                    .data
                    .request(
                        Query {
                            filter: "棉".into(),
                            reverse: false,
                        },
                        0,
                    )
                    .unwrap();
                let stale = fetch(&first);
                let second = s
                    .data
                    .request(
                        Query {
                            filter: "织带".into(),
                            reverse: true,
                        },
                        SIZE,
                    )
                    .unwrap();
                let fresh = fetch(&second);
                s.deliver(second, fresh, cx);
                let expected = s
                    .grid
                    .read(cx)
                    .visible_rows()
                    .map(|r| r.key().to_string())
                    .collect::<Vec<_>>();
                assert_eq!(expected.len(), SIZE);
                assert_eq!(expected[0], "sku-29");
                s.deliver(first, stale, cx);
                assert_eq!(s.data.total(), Some(16));
                assert_eq!(
                    s.grid
                        .read(cx)
                        .visible_rows()
                        .map(|r| r.key().to_string())
                        .collect::<Vec<_>>(),
                    expected
                );
            });
        });
    }
}
