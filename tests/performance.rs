//! Manual same-machine measurements. Never gate CI on wall clock timings.
#![cfg(feature = "ui-tests")]
use elegant_ui::{
    charts::{Series, TimePlot},
    grid::Grid,
    table::{CellValue, Column, Row},
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px,
};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, mut run: impl FnMut()) {
    run();
    let mut durations = [0u128; 9];
    for value in &mut durations {
        let start = Instant::now();
        run();
        *value = start.elapsed().as_micros();
    }
    durations.sort();
    println!("{name} median {} us", durations[4]);
}

#[test]
#[ignore = "run explicitly on an idle machine"]
fn grid_and_chart() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let data: Vec<Row> = (0..20000)
        .map(|i| {
            let mut row = Row::new(format!("k{i}"), format!("item {i}"));
            for n in 1..=6 {
                let value = (i * 1337 * n) % 2017;
                row = row.cell(CellValue::new(value.to_string(), value as f64));
            }
            row
        })
        .collect();
    let columns = (0..=6)
        .map(|n| Column::new(format!("col{n}"), format!("Field {n}"), px(100.)))
        .collect();
    let (view, cx) = app.add_window_view(|_, cx| Grid::new(columns, data, cx));
    cx.update(|_, cx| {
        measure("grid/20k/sort", || {
            view.update(cx, |g, cx| g.sort_by(3, cx))
        });
        measure("grid/20k/filter+clear", || {
            view.update(cx, |g, cx| {
                g.set_filter(0, "item 1", cx);
                black_box(g.visible_rows().count());
                g.set_filter(0, "", cx);
            })
        });
    });
    struct Plot(Series, f64);
    impl Render for Plot {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(320.)).h(px(100.)).child(
                TimePlot::new("dense", 0.0..10000., self.1)
                    .cursor(false)
                    .line(self.0.clone()),
            )
        }
    }
    let values = (0..10000)
        .map(|i| {
            let x = i as f64;
            (x, Some(50. + 40. * (x / 100.).sin()))
        })
        .collect::<Vec<_>>();
    let (plot, cx) = app.add_window_view(|_, _| Plot(Series::new(gpui_kit::black(), values), 100.));
    for change in [false, true] {
        measure(
            if change {
                "plot/10k/rescale"
            } else {
                "plot/10k/cache-hit"
            },
            || {
                cx.update(|w, cx| {
                    plot.update(cx, |s, cx| {
                        if change {
                            s.1 += 1.;
                        }
                        cx.notify();
                    });
                    w.refresh();
                    w.draw(cx).clear(cx);
                })
            },
        );
    }
}

/// Runs the real Grid model and GPUI's virtualized row layout, including
/// long jumps. Large counts are opt-in so ordinary CI stays deterministic.
#[test]
#[ignore = "large resident-memory stress run"]
fn six_and_seven_digit_tables() {
    use gpui_kit::{Focusable, size};
    for count in [100_000usize, 1_000_000] {
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let start = Instant::now();
        let data = (0..count).map(|i| Row::new(i.to_string(), "row")).collect();
        let columns = (0..300)
            .map(|i| Column::new(i.to_string(), format!("column {i}"), px(105.)))
            .collect();
        let (view, cx) = app.add_window_view(|_, cx| Grid::new(columns, data, cx));
        cx.simulate_resize(size(px(900.), px(520.)));
        let setup = start.elapsed();
        let start = Instant::now();
        cx.update(|w, cx| {
            view.read(cx).focus_handle(cx).focus(w, cx);
            w.draw(cx).clear(cx);
        });
        cx.simulate_keystrokes("end");
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert_eq!(view.read(cx).selected(), [(count - 1).to_string()]);
            assert!(w.painted_quads().len() < 5000);
        });
        println!(
            "GRID {count} x 300 logical cells / build {setup:?} / draw+jump {:?}",
            start.elapsed()
        );
    }
}
