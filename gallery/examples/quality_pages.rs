//! Render complete page compositions in a real window, without reading Gallery preferences.
use anyhow::{Result, ensure};
use elegant_ui::{self as ui, prelude::*};
use std::{path::Path, time::Duration};

#[derive(Clone, Copy)]
enum Page {
    Settings,
    Inventory,
    Edit,
    Monitor,
}

struct Pages {
    page: Page,
    search: Entity<InputState>,
    quantity: Entity<InputState>,
    grid: Entity<DataGridState>,
}

impl Pages {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Settings,
            search: cx.new(|cx| InputState::new(w, cx)),
            quantity: cx.new(|cx| InputState::new(w, cx)),
            grid: cx.new(|cx| {
                DataGridState::new(
                    ["物料", "库存", "单位"],
                    [
                        ["棉纱", "128", "卷"],
                        ["织带", "48", "箱"],
                        ["衬布", "315", "米"],
                        ["标签", "921", "枚"],
                    ],
                    w,
                    cx,
                )
            }),
        }
    }
}

impl Render for Pages {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let narrow = w.viewport_size().width < px(640.);
        let page = div()
            .size_full()
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .bg(p.background)
            .text_size(ui::design::typography::body())
            .text_color(p.ink);
        match self.page {
            Page::Settings => page
                .child(layout::heading(p, "工作区设置"))
                .child(
                    SettingCard::new("sync", "自动同步")
                        .icon("RefreshIcon")
                        .description("保存时同步到工作区")
                        .control(Switch::new("sync-value").checked(true)),
                )
                .child(
                    SettingCard::new("alerts", "库存提醒")
                        .icon("SettingsIcon")
                        .description("库存低于阈值时显示通知")
                        .control(Switch::new("alert-value").checked(false)),
                ),
            Page::Inventory | Page::Edit => page
                .child(layout::heading(p, "物料库存"))
                .child(
                    layout::toolbar_for(cx)
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(SearchField::new(&self.search).placeholder("搜索物料")),
                        )
                        .when(!narrow, |d| d.child(Button::new("export").label("导出")))
                        .child(Button::new("edit").label("编辑库存").variant(Tone::Accent)),
                )
                .child(
                    div()
                        .min_h_0()
                        .flex_1()
                        .child(DataGrid::new(&self.grid).numeric_columns([1])),
                ),
            Page::Monitor => {
                let series = Series::new(
                    p.accent,
                    (0..=60)
                        .map(|i| {
                            let t = i as f64;
                            (t, Some(45. + 12. * (t / 4.).sin() + 5. * (t / 1.6).cos()))
                        })
                        .collect::<Vec<_>>(),
                );
                page.child(layout::heading(p, "设备监控")).child(
                    layout::panel(p)
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            layout::row_for(cx)
                                .justify_between()
                                .child("织机负载")
                                .child("最近 60 秒"),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(if narrow { 120. } else { 180. }))
                                .child(
                                    TimePlot::new("load", 0.0..60., 100.)
                                        .line(series)
                                        .cursor(false),
                                ),
                        )
                        .child(
                            div()
                                .text_color(p.muted)
                                .child("采样间隔 1 秒 · 最近一次连接正常"),
                        ),
                )
            }
        }
    }
}

async fn capture(view: Entity<Pages>, cx: &mut kit::AsyncWindowContext) -> Result<()> {
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/visual/pages");
    std::fs::create_dir_all(&out)?;
    for (width, height) in [(480, 360), (960, 640)] {
        let size = kit::size(px(width as f32), px(height as f32));
        cx.update(|w, _| w.resize(size))?;
        for _ in 0..50 {
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
            if cx.update(|w, _| w.viewport_size() == size)? {
                break;
            }
        }
        for (theme, mode) in [("light", ThemeMode::Light), ("dark", ThemeMode::Dark)] {
            cx.update(|w, cx| ui::apply(mode, w, cx))?;
            for (name, page) in [
                ("settings", Page::Settings),
                ("inventory", Page::Inventory),
                ("edit", Page::Edit),
                ("monitor", Page::Monitor),
            ] {
                cx.update(|w, cx| -> Result<()> {
                    ensure!(
                        w.viewport_size() == size,
                        "expected {size:?}, got {:?}",
                        w.viewport_size()
                    );
                    view.update(cx, |v, cx| {
                        v.page = page;
                        cx.notify();
                    });
                    if matches!(page, Page::Edit) {
                        let quantity = view.read(cx).quantity.clone();
                        ensure!(
                            Dialog::new("编辑棉纱库存", move |_, cx| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        TextField::new(&quantity)
                                            .label("数量")
                                            .invalid(true)
                                            .placeholder("请输入库存数量"),
                                    )
                                    .child(
                                        div()
                                            .text_size(ui::design::typography::body())
                                            .text_color(Palette::current(cx).danger)
                                            .child("数量必须为非负整数"),
                                    )
                            })
                            .width(px(360.))
                            .footer(|_, cx| layout::row_for(cx)
                                .child(
                                    Button::new("cancel")
                                        .label("取消")
                                        .on_click(|_, w, cx| dismiss_dialog(w, cx))
                                )
                                .child(
                                    Button::new("save")
                                        .label("保存")
                                        .variant(Tone::Accent)
                                        .disabled(true)
                                ))
                            .show(w, cx),
                            "missing dialog host"
                        );
                    }
                    w.refresh();
                    w.draw(cx).clear(cx);
                    Ok(())
                })??;
                cx.background_executor()
                    .timer(Duration::from_millis(60))
                    .await;
                let image = cx.update(|w, cx| {
                    w.draw(cx).clear(cx);
                    let image = w.render_to_image();
                    if matches!(page, Page::Edit) {
                        dismiss_dialog(w, cx);
                    }
                    image
                })??;
                ensure!(image.pixels().any(|p| *p != image[(0, 0)]), "blank {name}");
                image.save(out.join(format!("{name}-{theme}-{width}.png")))?;
            }
        }
    }
    println!("16 page captures in {}", out.display());
    Ok(())
}

fn main() {
    kit::application().with_assets(Assets).run(|cx| {
        ui::init(cx);
        ui::set_reduce_motion(true, cx);
        let options = kit::WindowOptions {
            window_bounds: Some(kit::WindowBounds::centered(
                None,
                kit::size(px(480.), px(360.)),
                cx,
            )),
            ..Default::default()
        };
        kit::open_window(options, cx, |w, cx| {
            let view = cx.new(|cx| Pages::new(w, cx));
            let pages = view.clone();
            w.spawn(cx, async move |cx| {
                if let Err(error) = capture(pages, cx).await {
                    eprintln!("Page capture failed: {error:#}");
                    std::process::exit(1);
                }
                let _ = cx.update(|_, cx| cx.quit());
            })
            .detach();
            view
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
