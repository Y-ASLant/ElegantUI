//! Optional Release measurements for the packaged SDK. No wall-clock assertions.
use elegant_ui::{
    flow::PagedResource,
    kit::{self, Focusable, TestAppContext},
    motion::trace,
    prelude::*,
};
use std::{num::NonZeroUsize, time::Instant};

fn columns() -> Vec<Column> {
    std::iter::once(Column::new("key", "物料", px(210.)))
        .chain((1..=12).map(|n| Column::new(format!("v{n}"), format!("值 {n}"), px(110.))))
        .collect()
}

fn item(i: usize) -> Row {
    let name = match i % 4 {
        0 => "织机 A · 工作区",
        1 => "Inspection station / long description",
        2 => "テスト装置",
        _ => "المخزون",
    };
    (1..=12).fold(Row::new(i.to_string(), format!("{name} {i}")), |row, c| {
        let n = (i * 17 + c * 101) % 65537;
        let label = if c == 12 && i.is_multiple_of(97) {
            "—".to_owned()
        } else {
            n.to_string()
        };
        row.cell(CellValue::new(label, n as f64))
    })
}

// Count the virtual list's actual construction ranges, not paint primitives.
fn sample_builds(cx: &mut kit::VisualTestContext) -> (usize, usize) {
    trace::start();
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    });
    let (rows, cells) = trace::grid_builds().unwrap();
    trace::take();
    assert!((1..64).contains(&rows), "unexpected row count: {rows}");
    assert!((rows..=13 * rows).contains(&cells));
    (rows, cells)
}

#[test]
fn resident_records_are_filled_sorted_patched_and_windowed() {
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let t = Instant::now();
    let rows = (0..100_000).map(item).collect();
    let (grid, cx) = app.add_window_view(|_, cx| Grid::new(columns(), rows, cx));
    let build = t.elapsed();
    let t = Instant::now();
    cx.simulate_resize(kit::size(px(960.), px(640.)));
    cx.update(|w, cx| {
        grid.read(cx).focus_handle(cx).focus(w, cx);
        w.draw(cx).clear(cx);
    });
    let first = t.elapsed();
    let initial = sample_builds(cx);
    let t = Instant::now();
    cx.simulate_keystrokes("home pagedown end");
    let quads = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(grid.read(cx).selected(), ["99999"]);
        w.painted_quads().len()
    });
    let jump = t.elapsed();
    let last = sample_builds(cx);
    assert!(quads < 5000, "unexpected paint growth: {quads}");
    let t = Instant::now();
    grid.update(cx, |g, cx| g.sort_by_background(1, cx));
    cx.run_until_parked();
    let sort = t.elapsed();
    let t = Instant::now();
    grid.update(cx, |g, cx| {
        assert!(!g.is_updating());
        g.patch_rows([item(100_000)], &["99999".into()], cx);
    });
    cx.run_until_parked();
    let patch = t.elapsed();
    cx.update(|_, cx| {
        let g = grid.read(cx);
        assert!(!g.is_updating() && g.selected().is_empty());
        assert_eq!(g.visible_rows().count(), 100_000);
        assert!(g.visible_rows().any(|r| r.key() == "100000"));
    });
    println!(
        "RESIDENT 100000 x 12 + key, build={build:?} first={first:?} jump={jump:?} sort={sort:?} patch={patch:?} quads={quads} initial={initial:?} last={last:?}"
    );
}

#[test]
fn a_million_logical_records_only_materialize_requested_pages() {
    const ROWS: usize = 1_000_000;
    const SIZE: usize = 128;
    const LIMIT: usize = 4;
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    let (grid, cx) = app.add_window_view(|_, cx| Grid::new(columns(), vec![], cx));
    cx.simulate_resize(kit::size(px(960.), px(640.)));
    let mut pages = PagedResource::<_, Row>::new(NonZeroUsize::new(SIZE).unwrap(), LIMIT);
    let mut hits = 0;
    let mut loaded = 0;
    let mut max_rows = 0;
    let mut max_cells = 0;
    let mut first = None;
    trace::start();
    let t = Instant::now();
    let requests = [0, 128, 256, 128, 384, 512, 256, 999_999, 0, 999_999];
    for id in requests {
        if let Some(request) = pages.request(("inventory", "key"), id) {
            let range = request.range();
            let rows: Vec<_> = (range.start..range.end.min(ROWS)).map(item).collect();
            loaded += rows.len();
            assert!(pages.resolve(request, Ok((ROWS, rows))));
        } else {
            hits += 1;
        }
        assert_eq!(pages.total(), Some(ROWS));
        grid.update(cx, |g, cx| g.replace_rows(pages.rows().to_vec(), cx));
        let before = trace::grid_builds().unwrap();
        cx.update(|w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
            let mut visible = grid.read(cx).visible_rows();
            assert_eq!(
                visible.nth(id - pages.start()).unwrap().key(),
                id.to_string()
            );
        });
        first.get_or_insert_with(|| t.elapsed());
        let (rows, cells) = trace::grid_builds().unwrap();
        assert!(rows > before.0 && cells > before.1);
        max_rows = max_rows.max(rows - before.0);
        max_cells = max_cells.max(cells - before.1);
        assert!(pages.cached_pages() <= LIMIT);
    }
    trace::take();
    assert_eq!(hits, 3);
    assert_eq!(loaded, 832);
    assert!((1..64).contains(&max_rows) && max_cells <= max_rows * 13);
    println!(
        "PAGED logical={ROWS} page_size={SIZE} limit={LIMIT} hits={hits}/10 loaded={loaded} elapsed={:?} first={:?} max_rows={max_rows} max_cells={max_cells}",
        t.elapsed(),
        first.unwrap()
    );
}
