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
    #[cfg(windows)]
    presentations: Option<Vec<Presentation>>,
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
        #[cfg(windows)]
        presentations: None,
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

#[cfg(windows)]
struct Presentation {
    at: Duration,
    submitted: Result<u32, i32>,
    stats: Result<windows::Win32::Graphics::Dxgi::DXGI_FRAME_STATISTICS, i32>,
}

/// Enable per-swap-chain counters for a single-window benchmark only.
#[cfg(windows)]
pub fn enable_presentations() {
    TRACE.with_borrow_mut(|state| {
        if let Some(trace) = state {
            trace.presentations = Some(Vec::with_capacity(4096));
        }
    });
}

#[cfg(windows)]
pub(crate) fn presented(chain: &windows::Win32::Graphics::Dxgi::IDXGISwapChain1) {
    TRACE.with_borrow_mut(|state| {
        let Some(trace) = state else { return };
        let Some(samples) = &mut trace.presentations else {
            return;
        };
        let at = trace.start.elapsed();
        let mut stats = Default::default();
        // SAFETY: the successful Present and both queries use the same live
        // swap chain on its owning thread. The output struct is initialized.
        let (submitted, result) = unsafe {
            (
                chain.GetLastPresentCount(),
                chain.GetFrameStatistics(&mut stats),
            )
        };
        samples.push(Presentation {
            at,
            submitted: submitted.map_err(|e| e.code().0),
            stats: result.map(|()| stats).map_err(|e| e.code().0),
        });
    });
}

/// Write after sampling, before taking the CPU trace. Keep failures explicit.
#[cfg(windows)]
pub fn write_presentations(out: &mut impl std::io::Write) -> std::io::Result<()> {
    let samples = TRACE.with_borrow_mut(|state| state.as_mut()?.presentations.take());
    writeln!(
        out,
        "us,submitted,presented,refresh,sync_refresh,sync_qpc,submit_error,stats_error"
    )?;
    for sample in samples.unwrap_or_default() {
        write!(out, "{},", sample.at.as_micros())?;
        if let Ok(id) = sample.submitted {
            write!(out, "{id}")?;
        }
        match sample.stats {
            Ok(s) => write!(
                out,
                ",{},{},{},{}",
                s.PresentCount, s.PresentRefreshCount, s.SyncRefreshCount, s.SyncQPCTime
            )?,
            Err(_) => write!(out, ",,,,")?,
        }
        writeln!(
            out,
            ",{},{}",
            sample.submitted.err().unwrap_or_default(),
            sample.stats.err().unwrap_or_default()
        )?;
    }
    Ok(())
}
