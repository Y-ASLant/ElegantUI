//! Live end-to-end measurement on the actual Gallery detail pages.
use super::{ENTRIES, View, open};
use anyhow::{Result, ensure};
use elegant_ui::motion::{FrameRate, FrameTotals, Mode, Preferences, frame_totals, trace};
use gpui_kit::{App, AsyncWindowContext, Entity, Task, Window};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

struct Sample {
    at: Instant,
    active: bool,
    totals: FrameTotals,
}

impl Sample {
    fn read(cx: &mut AsyncWindowContext) -> Result<Self> {
        cx.update(|w, cx| Self {
            at: Instant::now(),
            active: w.is_window_active(),
            totals: frame_totals(w, cx).expect("benchmark enables per-window measurement"),
        })
    }

    fn report(&self, label: &str, end: &Self) -> f64 {
        let secs = end.at.duration_since(self.at).as_secs_f64();
        let frames = end.totals.draws - self.totals.draws;
        let requested = end.totals.scheduled - self.totals.scheduled;
        let missed = end.totals.missed - self.totals.missed;
        let fps = frames as f64 / secs;
        let work =
            (end.totals.work - self.totals.work).as_secs_f64() * 1000. / frames.max(1) as f64;
        let drops = 100. * missed as f64 / (missed + requested).max(1) as f64;
        println!(
            "{label} FPS={fps:.1} work={work:.3}ms missed={drops:.2}% ticks={requested} draws={frames} skipped={missed} elapsed={:.2}ms",
            secs * 1000.
        );
        fps
    }
}

fn save_trace() -> Result<()> {
    use std::io::Write as _;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/perf");
    std::fs::create_dir_all(&out)?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(out.join("trace.csv"))?);
    if let Some(events) = trace::take() {
        for (dt, stage) in events {
            writeln!(file, "{},{}", dt.as_micros(), stage)?;
        }
    }
    file.flush()?;
    Ok(())
}

pub(super) fn start(view: &Entity<View>, w: &mut Window, cx: &mut App) {
    let view = view.clone();
    elegant_ui::set_reduce_motion(false, cx);
    w.spawn(cx, async move |cx| {
        if let Err(e) = run(&view, cx).await {
            eprintln!("Frame check failed: {e:#}");
            std::process::exit(1);
        }
        let _ = cx.update(|w, _| w.remove_window());
    })
    .detach();
}

async fn run(view: &Entity<View>, cx: &mut AsyncWindowContext) -> Result<()> {
    use FrameRate::{Auto, Balanced, Custom, PowerSaver, Smooth};
    // Inactive windows are throttled by the platform. A loss of focus
    // invalidates the whole sample even if focus returns before its end.
    let interrupted = Rc::new(Cell::new(false));
    let _activation = cx.update(|w, cx| {
        view.update(cx, |_, cx| {
            let interrupted = interrupted.clone();
            cx.observe_window_activation(w, move |_, w, _| {
                if !w.is_window_active() {
                    interrupted.set(true);
                }
            })
        })
    })?;
    let sample = |cx: &mut AsyncWindowContext| -> Result<Sample> {
        let value = Sample::read(cx)?;
        ensure!(
            value.active && !interrupted.get(),
            "measurement interrupted: keep Gallery in the foreground and rerun the frame check"
        );
        Ok(value)
    };
    let timer = cx.background_executor().clone();
    let quick = std::env::args().any(|a| a == "--startup-only");
    let catalog = std::env::args().any(|a| a == "--catalog");
    let chart_only = std::env::args().any(|a| a == "--chart-only");
    ensure!(
        !chart_only || (!quick && !catalog),
        "--chart-only needs its own run"
    );
    for (index, (id, rate, charts)) in [
        ("loading", Auto, Mode::Fluid),
        ("loading", PowerSaver, Mode::Fluid),
        ("loading", Balanced, Mode::Fluid),
        ("loading", Smooth, Mode::Fluid),
        ("loading", Custom(75), Mode::Fluid),
        ("clock", Auto, Mode::Fluid),
        ("clock", Auto, Mode::Balanced),
        ("clock", PowerSaver, Mode::Balanced),
        // Repeat the first case with a warm window. Keep both measurements
        // so startup stalls remain visible in the output.
        ("loading", Auto, Mode::Fluid),
    ]
    .into_iter()
    .enumerate()
    {
        if chart_only && !(id == "clock" && rate == Auto && charts == Mode::Balanced) {
            continue;
        }
        let entry = ENTRIES.iter().find(|e| e.id == id).unwrap();
        let startup = Sample::read(cx)?;
        trace::mark("open");
        if !catalog {
            cx.update(|w, cx| {
                rate.apply(cx);
                let mut prefs = Preferences::current(cx);
                prefs.charts = charts;
                prefs.apply(cx);
                view.update(cx, |ui, cx| {
                    ui.model_mut().loading_preview = (id == "loading").then(|| Task::ready(()));
                    if id == "clock" {
                        ui.model_mut().examples.more.play_clock();
                    }
                    open(ui, entry, w, cx);
                });
            })?;
        }
        timer.timer(Duration::from_millis(450)).await;
        trace::mark("begin");
        let steady = sample(cx)?;
        let screen = cx.update(|w, cx| w.refresh_interval(cx))?;
        if index == 0 {
            startup.report("STARTUP", &steady);
        }
        if catalog {
            // Allow the FPS badge to clear once. Idle draws are not scheduled
            // animation frames, so an FPS-only check cannot catch this leak.
            timer.timer(Duration::from_millis(850)).await;
            let end = sample(cx)?;
            trace::mark("end");
            steady.report("IDLE", &end);
            break;
        }
        timer.timer(Duration::from_secs(2)).await;
        let end = sample(cx)?;
        trace::mark("end");
        let label = format!(
            "{id} {rate:?} charts={charts:?} screen={screen:?} active={}",
            end.active
        );
        let fps = steady.report(&label, &end);
        ensure!(
            end.totals.scheduled > steady.totals.scheduled && fps > 0.,
            "no frames for {id}"
        );
        if quick {
            break;
        }
        if screen.is_some_and(|p| p <= Duration::from_millis(17))
            && charts == Mode::Balanced
            && rate == Auto
        {
            ensure!(
                (50.0..=65.0).contains(&fps),
                "balanced chart did not sustain its 60 FPS target"
            );
        }
    }
    save_trace()?;
    if catalog || quick || chart_only {
        return Ok(());
    }
    // The static snapshot suite deliberately suppresses perpetual animations.
    // Capture the live rings after sampling, outside the timed intervals.
    cx.update(super::visual::capture_loading)?
}

#[cfg(test)]
#[test]
fn chart_frames_reuse_navigation_and_parent_changes_refresh_it() {
    use gpui_kit::{AppContext as _, TestAppContext, base, px, size};
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| cx.set_reduce_motion(true));
    let mut owner = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let gallery = cx.new(|cx| super::gallery(w, cx));
        owner = Some(gallery.clone());
        base::Root::new(gallery, w, cx)
    });
    let view = owner.unwrap();
    cx.simulate_resize(size(px(1200.), px(808.)));
    cx.update(|w, cx| {
        let clock = ENTRIES.iter().find(|entry| entry.id == "clock").unwrap();
        view.update(cx, |ui, cx| open(ui, clock, w, cx));
        w.draw(cx).clear(cx);
    });
    let redraw = |cx: &mut gpui_kit::VisualTestContext, change: bool| {
        trace::start();
        cx.update(|_, cx| {
            view.update(cx, |ui, cx| {
                if change {
                    ui.model_mut().favorites.insert("clock");
                }
                cx.notify();
            })
        });
        cx.update(|w, cx| w.draw(cx).clear(cx));
        trace::take()
            .unwrap()
            .into_iter()
            .filter(|(_, stage)| *stage == "navigation-build")
            .count()
    };
    // Warm up the measured row positions.
    redraw(cx, false);
    redraw(cx, false);
    assert_eq!(redraw(cx, false), 0);
    assert!(redraw(cx, true) > 0);
    redraw(cx, false);
    assert_eq!(redraw(cx, false), 0);
    let at = cx.debug_bounds("gallery-nav-all").unwrap().center();
    cx.simulate_click(at, Default::default());
    cx.update(|_, cx| assert!(view.read(cx).model().detail.is_none()));
}
