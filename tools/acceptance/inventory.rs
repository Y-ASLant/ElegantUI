//! A consumer-owned inventory editor. All writes go to a deterministic local service.
mod support;
use elegant_ui::prelude::*;
use std::{collections::BTreeMap, time::Duration};
#[path = "inventory/catalog.rs"]
mod catalog;
use catalog::{Catalog, Product};

#[derive(Clone, Debug, PartialEq)]
struct Item {
    sku: String,
    stock: u32,
    reserved: u32,
}

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    version: u64,
    rows: Vec<Item>,
}

struct Store {
    latest: Snapshot,
    saves: u64,
    history: Vec<String>,
    timeout: bool,
}

impl Item {
    fn stock_key(&self) -> String {
        format!("{}/stock", self.sku)
    }
    fn reserved_key(&self) -> String {
        format!("{}/reserved", self.sku)
    }
}

impl Store {
    fn new(product: Product) -> Self {
        let rows = [("A", 128, 20), ("B", 48, 12), ("C", 37, 0)]
            .into_iter()
            .map(|(sku, stock, reserved)| Item {
                sku: sku.into(),
                stock: stock + product.0,
                reserved,
            })
            .collect();
        Self {
            latest: Snapshot { version: 1, rows },
            saves: 0,
            history: vec![],
            timeout: false,
        }
    }

    fn write(&mut self, draft: &Snapshot) -> Result<Snapshot, FieldError> {
        if std::mem::take(&mut self.timeout) {
            return Err(FieldError::new("batch", "请求超时，草稿已保留，请重试"));
        }
        if draft.version != self.latest.version {
            return Err(FieldError::new(
                "batch",
                "库存版本已变化，请核对后再重新加载",
            ));
        }
        let mut next = draft.clone();
        next.version += 1;
        self.latest.clone_from(&next);
        let total: u64 = next.rows.iter().map(|item| u64::from(item.stock)).sum();
        self.saves += 1;
        self.history.insert(
            0,
            format!(
                "v{} · {} 个批次 · 库存合计 {total}",
                next.version,
                next.rows.len()
            ),
        );
        self.history.truncate(10);
        Ok(next)
    }
}

struct Inventory {
    catalog: Entity<Catalog>,
    _pick: Subscription,
    active: Product,
    pending: Option<Product>,
    other: BTreeMap<Product, Store>,
    next_item: u64,
    store: Store,
    draft: FormModel<Snapshot>,
    grid: Entity<DataGridState>,
    undo: Option<Snapshot>,
    confirm_reload: bool,
}

impl Inventory {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let owner = cx.weak_entity();
        w.on_window_should_close(cx, move |w, cx| {
            let Some(owner) = owner.upgrade() else {
                return true;
            };
            if !owner.read(cx).has_edits(cx) {
                return true;
            }
            if !Dialog::is_open(w, cx) {
                owner.update(cx, |s, cx| {
                    s.draft.cancel_validation();
                    cx.notify();
                });
                Dialog::new(
                    "放弃尚未保存的修改？",
                    |_, _| "关闭后，本次编辑的库存数量将丢失。",
                )
                .footer(|_, cx| {
                    layout::row_for(cx)
                        .child(
                            Button::new("stay")
                                .label("继续编辑")
                                .on_click(|_, w, cx| dismiss_dialog(w, cx)),
                        )
                        .child(
                            Button::new("discard")
                                .label("放弃并关闭")
                                .variant(Tone::Danger)
                                .on_click(|_, w, _| w.remove_window()),
                        )
                })
                .show(w, cx);
            }
            false
        });
        let catalog = cx.new(|cx| Catalog::new(w, cx));
        let pick = cx.subscribe_in(&catalog, w, |s, _, product, w, cx| {
            s.select(*product, w, cx)
        });
        let active = Product(0);
        let store = Store::new(active);
        Self {
            catalog,
            _pick: pick,
            active,
            pending: None,
            other: BTreeMap::new(),
            grid: Self::editor(&store.latest, w, cx),
            draft: FormModel::new(store.latest.clone()),
            store,
            undo: None,
            next_item: 1,
            confirm_reload: false,
        }
    }

    fn has_edits(&self, cx: &App) -> bool {
        self.draft.is_dirty() || self.grid.read(cx).is_editing()
    }

    fn select(&mut self, target: Product, w: &mut Window, cx: &mut Context<Self>) {
        self.pending = None;
        if target == self.active {
            cx.notify();
        } else if self.has_edits(cx) {
            self.draft.cancel_validation();
            self.pending = Some(target);
            self.catalog.update(cx, |s, cx| s.follow(self.active, cx));
            cx.notify();
        } else {
            self.switch_to(target, w, cx);
        }
    }

    fn switch_to(&mut self, target: Product, w: &mut Window, cx: &mut Context<Self>) {
        let next = self
            .other
            .remove(&target)
            .unwrap_or_else(|| Store::new(target));
        let old = std::mem::replace(&mut self.store, next);
        self.other.insert(self.active, old);
        self.active = target;
        self.catalog.update(cx, |s, cx| s.follow(target, cx));
        self.undo = None;
        self.replace(self.store.latest.clone(), w, cx);
    }

    fn editor(
        snapshot: &Snapshot,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<DataGridState> {
        let keys: Vec<_> = snapshot.rows.iter().map(|item| item.sku.clone()).collect();
        let rows = snapshot
            .rows
            .iter()
            .map(|r| [r.sku.clone(), r.stock.to_string(), r.reserved.to_string()]);
        cx.new(|cx| {
            DataGridState::new(["批次", "库存", "已预留"], rows, w, cx).validate(move |edit| {
                match edit.column {
                    0 if edit.value.as_ref() != keys[edit.row] => Err("批次不能覆盖".into()),
                    1 | 2 if edit.value.parse::<u32>().is_err() => Err("数量必须为非负整数".into()),
                    _ => Ok(()),
                }
            })
        })
    }

    fn replace(&mut self, snapshot: Snapshot, w: &mut Window, cx: &mut Context<Self>) {
        self.grid = Self::editor(&snapshot, w, cx);
        self.draft = FormModel::new(snapshot);
        self.pending = None;
        self.confirm_reload = false;
        cx.notify();
    }

    fn changed(&mut self, changes: &[CellEdit], cx: &mut Context<Self>) {
        self.confirm_reload = false;
        self.undo = Some(self.draft.value().clone());
        // A paste generates one validated batch. Do not publish anything to the service yet.
        let mut touched = vec!["batch".to_owned()];
        for edit in changes {
            let row = &self.draft.value().rows[edit.row];
            // Reserved depends on stock. A row index is valid only for this grid.
            if edit.column == 1 {
                touched.push(row.stock_key());
            }
            touched.push(row.reserved_key());
        }
        self.draft.edit_fields(touched, |draft| {
            for edit in changes {
                let row = &mut draft.rows[edit.row];
                let Ok(n) = edit.value.parse() else { continue };
                match edit.column {
                    1 => row.stock = n,
                    2 => row.reserved = n,
                    _ => {}
                }
            }
        });
        cx.notify();
    }

    fn request_save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.draft.is_dirty() || self.draft.is_validating() || self.grid.read(cx).is_editing() {
            return;
        }
        let Some(ticket) = self.draft.begin_validation() else {
            return;
        };
        let snapshot = self.draft.value().clone();
        let owner = cx.weak_entity();
        w.spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(180))
                .await;
            if ticket.is_cancelled() {
                return;
            }
            let issues = snapshot
                .rows
                .iter()
                .filter(|item| item.stock > 100_000)
                .map(|item| {
                    FieldError::new(
                        item.stock_key(),
                        format!("批次 {} 的库存超过仓位容量", item.sku),
                    )
                })
                .collect();
            let _ = cx.update(|w, cx| {
                owner.update(cx, |s, cx| {
                    if s.grid.read(cx).is_editing() {
                        s.draft.cancel_validation();
                        cx.notify();
                    } else if s.draft.resolve_validation(ticket, issues) {
                        s.save(w, cx);
                    }
                })
            });
        })
        .detach();
        cx.notify();
    }

    // Local and remote validation finish separately. Both the error banner
    // and keyboard focus follow the current visual order of the batches.
    fn first_invalid_cell(&self) -> Option<(usize, usize, &str)> {
        self.draft
            .value()
            .rows
            .iter()
            .enumerate()
            .find_map(|(i, row)| {
                self.draft
                    .error(&row.stock_key())
                    .map(|e| (i, 1, e))
                    .or_else(|| self.draft.error(&row.reserved_key()).map(|e| (i, 2, e)))
            })
    }

    fn save(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.confirm_reload = false;
        let result = self.draft.submit(|draft| {
            draft
                .rows
                .iter()
                .filter(|r| r.reserved > r.stock)
                .map(|r| {
                    FieldError::new(r.reserved_key(), format!("批次 {} 的预留量超过库存", r.sku))
                })
                .collect()
        });
        match result {
            Err(_) => {
                if let Some((row, col, _)) = self.first_invalid_cell() {
                    self.grid.update(cx, |g, cx| g.focus_cell(row, col, w, cx));
                }
            }
            Ok(None) => {}
            Ok(Some(snapshot)) => match self.store.write(snapshot) {
                Ok(committed) => {
                    self.undo = None;
                    self.replace(committed, w, cx);
                }
                Err(issue) => self.draft.finish(Err(issue)),
            },
        }
        cx.notify();
    }

    fn reshape(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Vec<Item>),
    ) {
        let mut draft = self.draft.value().clone();
        change(&mut draft.rows);
        let kept: std::collections::HashSet<_> =
            draft.rows.iter().map(|item| item.sku.as_str()).collect();
        let removed = self
            .draft
            .value()
            .rows
            .iter()
            .filter(|r| !kept.contains(r.sku.as_str()))
            .flat_map(|r| [r.stock_key(), r.reserved_key()])
            .collect::<Vec<_>>();
        self.undo = Some(self.draft.value().clone());
        self.draft.edit_fields(removed, |d| *d = draft);
        self.grid = Self::editor(self.draft.value(), w, cx);
        self.confirm_reload = false;
        cx.notify();
    }

    fn undo(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(old) = self.undo.take() {
            self.draft.reset();
            self.draft.edit("batch", |draft| *draft = old);
            self.grid = Self::editor(self.draft.value(), w, cx);
            self.confirm_reload = false;
            cx.notify();
        }
    }

    fn reload(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.confirm_reload && self.has_edits(cx) {
            self.draft.cancel_validation();
            self.confirm_reload = true;
            cx.notify();
            return;
        }
        self.undo = None;
        self.replace(self.store.latest.clone(), w, cx);
    }
}

impl Render for Inventory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let version = self.draft.value().version;
        let key = self.grid.downgrade();
        let dirty = self.draft.is_dirty();
        let editing = self.grid.read(cx).is_editing();
        let message = self
            .draft
            .error("batch")
            .or_else(|| self.first_invalid_cell().map(|(_, _, text)| text))
            .map(str::to_owned);
        let detail =
            div()
                .flex_1()
                .min_w_0()
                .size_full()
                .flex()
                .flex_col()
                .p_5()
                .gap_3()
                .bg(p.background)
                .text_color(p.ink)
                .text_size(elegant_ui::design::typography::body())
                .child(layout::heading(
                    p,
                    format!("库存调整 · {}", self.active.title()),
                ))
                .when_some(self.pending, |d, target| {
                    d.child(
                        layout::row_for(cx)
                            .flex_wrap()
                            .child(format!("放弃草稿并切换到 {}？", target.title()))
                            .child(Button::new("discard").label("放弃并切换").on_click(
                                cx.listener(move |s, _, w, cx| s.switch_to(target, w, cx)),
                            ))
                            .child(Button::new("stay").label("继续编辑").on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.pending = None;
                                    cx.notify();
                                },
                            ))),
                    )
                })
                .child(
                    layout::row_for(cx)
                        .flex_wrap()
                        .child(format!(
                            "草稿 v{version} · 服务端 v{} · 已保存 {} 次",
                            self.store.latest.version, self.store.saves
                        ))
                        .child(
                            Button::new("history")
                                .label("保存历史")
                                .disabled(self.store.history.is_empty())
                                .on_click(cx.listener(|s, _, w, cx| {
                                    let lines = s.store.history.clone();
                                    Dialog::new(
                                        format!("{} · 最近十次保存", s.active.title()),
                                        move |_, _| {
                                            layout::column().gap_2().children(lines.clone())
                                        },
                                    )
                                    .footer(|_, _| {
                                        Button::new("close-history")
                                            .label("关闭")
                                            .on_click(|_, w, cx| dismiss_dialog(w, cx))
                                    })
                                    .show(w, cx);
                                })),
                        ),
                )
                .child(
                    layout::row_for(cx)
                        .flex_wrap()
                        .child(
                            Button::new("reverse")
                                .label("反转顺序")
                                .disabled(editing)
                                .on_click(cx.listener(|s, _, w, cx| {
                                    s.reshape(w, cx, |rows| rows.reverse());
                                })),
                        )
                        .child(
                            Button::new("insert")
                                .label("添加批次")
                                .disabled(editing)
                                .on_click(cx.listener(|s, _, w, cx| {
                                    let sku = format!("N{}", s.next_item);
                                    s.next_item += 1;
                                    s.reshape(w, cx, |rows| {
                                        rows.push(Item {
                                            sku,
                                            stock: 0,
                                            reserved: 0,
                                        })
                                    });
                                })),
                        )
                        .child(
                            Button::new("remove")
                                .label("移除末行")
                                .disabled(editing || self.draft.value().rows.len() < 2)
                                .on_click(cx.listener(|s, _, w, cx| {
                                    s.reshape(w, cx, |rows| {
                                        rows.pop();
                                    })
                                })),
                        )
                        .child(
                            Button::new("timeout")
                                .label("模拟下次超时")
                                .disabled(self.store.timeout)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.store.timeout = true;
                                    cx.notify();
                                })),
                        )
                        .child(Button::new("conflict").label("模拟并发修改").on_click(
                            cx.listener(|s, _, _, cx| {
                                s.store.latest.version += 1;
                                let stock = &mut s.store.latest.rows[0].stock;
                                *stock = stock.saturating_add(1);
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    div().flex_1().min_h_0().child(
                        DataGrid::new(&self.grid)
                            .numeric_columns([1, 2])
                            .on_change(cx.listener(move |s, changes: &[CellEdit], _, cx| {
                                if key.upgrade().is_some_and(|grid| grid == s.grid) {
                                    s.changed(changes, cx);
                                }
                            })),
                    ),
                )
                .when_some(message, |d, message| {
                    d.child(div().text_color(p.danger).child(message))
                })
                .when(editing, |d| {
                    d.child("按 Enter 确认当前单元格，或按 Esc 取消")
                })
                .child(
                    layout::row_for(cx)
                        .flex_wrap()
                        .child(
                            Button::new("undo")
                                .label("撤销一批")
                                .disabled(editing || self.undo.is_none())
                                .on_click(cx.listener(|s, _, w, cx| s.undo(w, cx))),
                        )
                        .child(
                            Button::new("reload")
                                .label(if self.confirm_reload {
                                    "放弃草稿并加载"
                                } else {
                                    "重新加载"
                                })
                                .on_click(cx.listener(|s, _, w, cx| s.reload(w, cx))),
                        )
                        .child(layout::spacer())
                        .child(
                            Button::new("save")
                                .label("保存")
                                .variant(Tone::Accent)
                                .disabled(!dirty || editing)
                                .loading(self.draft.is_validating())
                                .on_click(cx.listener(|s, _, w, cx| s.request_save(w, cx))),
                        ),
                );
        div()
            .size_full()
            .flex()
            .bg(p.background)
            .text_color(p.ink)
            .child(div().w(px(256.)).p_3().child(self.catalog.clone()))
            .child(detail)
    }
}

fn main() {
    support::run(
        ElegantApp::new()
            .title("库存调整")
            .size(1140., 640.)
            .locale("zh-CN"),
        Inventory::new,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::TestAppContext;

    #[test]
    fn validation_belongs_to_the_draft_and_the_product_that_started_it() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Inventory::new);
        cx.simulate_resize(kit::size(px(1140.), px(640.)));
        let settle = |cx: &mut kit::VisualTestContext| {
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(220));
            cx.run_until_parked();
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            });
        };
        settle(cx);
        let paste = |cx: &mut kit::VisualTestContext, value: &str| {
            cx.update(|w, cx| {
                let grid = view.read(cx).grid.clone();
                grid.update(cx, |g, cx| {
                    assert!(g.focus_cell(0, 1, w, cx));
                    g.paste_tsv(value, cx).unwrap();
                });
            });
        };
        let save = |cx: &mut kit::VisualTestContext| {
            cx.update(|w, cx| {
                view.update(cx, |v, cx| {
                    v.request_save(w, cx);
                    v.request_save(w, cx);
                    assert!(v.draft.is_validating());
                })
            })
        };
        paste(cx, "100001\t20\n1\t3");
        save(cx);
        settle(cx);
        cx.update(|_, cx| {
            let v = view.read(cx);
            assert!(v.draft.error("A/stock").is_some());
            assert!(v.draft.error("B/reserved").is_some());
            assert!(v.first_invalid_cell().unwrap().2.contains('A'));
            assert_eq!(v.grid.read(cx).cursor(), (0, 1));
            assert!(v.store.history.is_empty());
        });
        paste(cx, "44\t20\n10\t3");
        save(cx);
        paste(cx, "45");
        settle(cx);
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                assert!(
                    v.store.history.is_empty(),
                    "late response saved an edited draft"
                );
                assert_eq!(v.draft.value().rows[0].stock, 45);
                assert!(v.has_edits(cx));
                v.select(Product(1), w, cx);
                assert_eq!(v.active, Product(0));
                assert_eq!(v.pending, Some(Product(1)));
                v.select(Product(0), w, cx);
                assert!(v.pending.is_none());
            })
        });
        save(cx);
        settle(cx);
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                assert_eq!(v.store.history.len(), 1);
                assert_eq!(v.store.history, ["v2 · 3 个批次 · 库存合计 92"]);
                assert!(!v.has_edits(cx));
                v.select(Product(1), w, cx);
                assert_eq!(v.active, Product(1));
                assert_eq!(v.draft.value().rows[0].stock, 129);
                v.select(Product(0), w, cx);
                assert_eq!(v.draft.value().rows[0].stock, 45);
            })
        });
    }

    #[test]
    fn history_keeps_only_the_ten_latest_successful_commits() {
        let mut store = Store::new(Product(2));
        let mut draft = store.latest.clone();
        for i in 1..=14 {
            draft.rows[0].stock = i;
            draft = store.write(&draft).unwrap();
        }
        store.timeout = true;
        assert!(store.write(&draft).is_err());
        assert_eq!(store.saves, 14);
        assert_eq!(store.history.len(), 10);
        assert!(store.history[0].starts_with("v15 "));
        assert!(store.history[9].starts_with("v6 "));
    }

    #[test]
    fn paste_retry_and_conflict_preserve_identity_and_atomicity() {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let (view, cx) = app.add_window_view(Inventory::new);
        let draw = |cx: &mut kit::VisualTestContext| {
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                w.draw(cx).clear(cx);
            })
        };
        draw(cx);
        let paste = |cx: &mut kit::VisualTestContext, text: &str| {
            let result = cx.update(|_, cx| {
                view.read(cx)
                    .grid
                    .clone()
                    .update(cx, |g, cx| g.paste_tsv(text, cx))
            });
            draw(cx);
            result
        };
        assert!(paste(cx, "A\t25\t2\nB\tbad\t1").is_err());
        assert!(paste(cx, "B\t25\t2").is_err());
        assert!(paste(cx, "A\t25\t2\textra").is_err());
        cx.update(|_, cx| {
            let v = view.read(cx);
            assert_eq!(v.grid.read(cx).cell(0, 1), Some("128"));
            assert!(v.undo.is_none());
        });
        paste(cx, "A\t25\t2\nB\t1\t3").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.save(w, cx);
                assert!(v.draft.error("B/reserved").unwrap().contains('B'));
                assert_eq!(v.grid.read(cx).cursor(), (1, 2));
                assert!(v.grid.read(cx).focus_handle(cx).is_focused(w));
                assert!(v.grid.update(cx, |grid, cx| grid.focus_cell(0, 0, w, cx)));
                assert!(v.store.history.is_empty());
            })
        });
        paste(cx, "A\t25\t2\nB\t10\t3").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.store.timeout = true;
                v.save(w, cx);
                assert!(v.draft.error("batch").unwrap().contains("超时"));
                assert_eq!(v.store.latest.rows[0].stock, 128);
                v.save(w, cx);
                assert_eq!(v.store.latest.rows[0].stock, 25);
                assert_eq!(v.store.latest.rows[1].stock, 10);
                assert_eq!(v.store.history.len(), 1);
            })
        });
        draw(cx);
        paste(cx, "A\t36\t3").unwrap();
        cx.update(|w, cx| {
            view.update(cx, |v, cx| {
                v.store.latest.version += 1;
                v.save(w, cx);
                assert!(v.draft.error("batch").unwrap().contains("版本"));
                assert_eq!(v.store.latest.rows[0].stock, 25);
                v.reload(w, cx);
                assert_eq!(v.draft.value().rows[0].stock, 36);
                v.reload(w, cx);
                assert_eq!(v.draft.value(), &v.store.latest);
                v.reshape(w, cx, |rows| rows.reverse());
                assert_eq!(v.draft.value().rows[2].sku, "A");
                assert_eq!(v.draft.value().rows[2].stock, 25);
                v.reshape(w, cx, |rows| {
                    rows.pop();
                });
                assert_eq!(v.draft.value().rows.len(), 2);
                v.undo(w, cx);
                assert_eq!(v.draft.value().rows[2].sku, "A");
                assert_eq!(v.store.latest.rows[0].sku, "A");
            })
        });
    }
}
