//! Optional process-local diagnostics for the Gallery frame benchmark.
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

struct Trace {
    start: Instant,
    events: Vec<(Duration, &'static str)>,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub fn start() {
    let events = Vec::with_capacity(32_768);
    TRACE.set(Some(Trace {
        start: Instant::now(),
        events,
    }));
}

pub fn mark(stage: &'static str) {
    TRACE.with_borrow_mut(|state| {
        if let Some(trace) = state {
            trace.events.push((trace.start.elapsed(), stage));
        }
    });
}

pub fn take() -> Option<Vec<(Duration, &'static str)>> {
    TRACE.take().map(|trace| trace.events)
}
