//! Optional process-local diagnostics for the Gallery frame benchmark.
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct Trace {
    start: Instant,
    events: Vec<(Duration, &'static str)>,
    grid_rows: usize,
    grid_cells: usize,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub fn start() {
    let events = Vec::with_capacity(32_768);
    TRACE.set(Some(Trace {
        start: Instant::now(),
        events,
        grid_rows: 0,
        grid_cells: 0,
    }));
}

pub fn mark(stage: &'static str) {
    TRACE.with_borrow_mut(|state| {
        if let Some(trace) = state {
            trace.events.push((trace.start.elapsed(), stage));
        }
    });
}

/// Count constructed body rows and cells, including measurement and prefetch.
pub(crate) fn grid_range(rows: usize, columns: usize) {
    TRACE.with_borrow_mut(|state| {
        if let Some(trace) = state {
            trace.grid_rows += rows;
            trace.grid_cells += rows * columns;
        }
    });
}

pub fn grid_builds() -> Option<(usize, usize)> {
    TRACE.with_borrow(|state| {
        state
            .as_ref()
            .map(|trace| (trace.grid_rows, trace.grid_cells))
    })
}

pub fn take() -> Option<Vec<(Duration, &'static str)>> {
    TRACE.take().map(|trace| trace.events)
}
