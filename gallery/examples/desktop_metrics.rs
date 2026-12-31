//! A small instrumented consumer for latency and long-running native window checks.
//! Use the same file against both SDK versions. No preferences or system input.
use anyhow::{Context as _, Result, ensure};
use elegant_ui::{self as ui, motion::trace, prelude::*};
use kit::{
    AnyWindowHandle, AsyncApp, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, Task,
    WindowBounds, WindowOptions, point, px, size,
};
use serde_json::json;
use std::{
    cell::Cell,
    collections::VecDeque,
    io::Write,
    rc::Rc,
    time::{Duration, Instant},
};

const INTERVAL: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Lifetime {
    callbacks: Cell<usize>,
    tasks: Cell<usize>,
}

struct TaskGuard(Rc<Lifetime>);
impl Drop for TaskGuard {
    fn drop(&mut self) {
        self.0.tasks.set(self.0.tasks.get() - 1);
    }
}

struct Feed;
impl kit::EventEmitter<()> for Feed {}

struct Controller;
impl Render for Controller {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct Desktop {
    clicks: u32,
    rendered: u32,
    grid: Option<Entity<Grid>>,
    points: VecDeque<(f64, Option<f64>)>,
    next: u64,
    _listener: Subscription,
    _ticker: Option<Task<()>>,
}

impl Desktop {
    fn new(feed: Entity<Feed>, lifetime: Rc<Lifetime>, live: bool, cx: &mut Context<Self>) -> Self {
        let observer = lifetime.clone();
        let listener = cx.subscribe(&feed, move |_, _, _: &(), _| {
            observer.callbacks.set(observer.callbacks.get() + 1);
        });
        let ticker = live.then(|| {
            lifetime.tasks.set(lifetime.tasks.get() + 1);
            let guard = TaskGuard(lifetime);
            cx.spawn(async move |owner, cx| {
                let _guard = guard;
                loop {
                    cx.background_executor().timer(INTERVAL).await;
                    if owner
                        .update(cx, |view, cx| {
                            view.advance();
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });
        let mut view = Self {
            clicks: 0,
            rendered: 0,
            grid: None,
            points: VecDeque::with_capacity(300),
            next: 0,
            _listener: listener,
            _ticker: ticker,
        };
        if live {
            for _ in 0..300 {
                view.advance();
            }
        }
        view
    }

    fn advance(&mut self) {
        if self.points.len() == 300 {
            self.points.pop_front();
        }
        let tick = self.next as f64;
        self.points
            .push_back((tick, Some(50. + (tick / 8.).sin() * 30.)));
        self.next += 1;
    }

    fn show_table(&mut self, cx: &mut Context<Self>) {
        let rows = (0..20_000)
            .map(|i| {
                let mut row = Row::new(i.to_string(), format!("物料 {i:05}"));
                for c in 1..=6 {
                    let value = (i * 1337 * c) % 2017;
                    row = row.cell(CellValue::new(value.to_string(), value as f64));
                }
                row
            })
            .collect();
        let cols = (0..=6)
            .map(|c| Column::new(c.to_string(), format!("字段 {c}"), px(96.)))
            .collect();
        self.grid = Some(cx.new(|cx| Grid::new(cols, rows, cx)));
        cx.notify();
    }
}

impl Render for Desktop {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.rendered != self.clicks || self.rendered == 0 {
            trace::mark("response");
        }
        self.rendered = self.clicks;
        let p = Palette::current(cx);
        let main = div()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .gap_3()
            .bg(p.background)
            .text_color(p.ink);
        if let Some(grid) = self.grid.as_ref() {
            return main.child(grid.clone());
        }
        let mut panel = main
            .child(
                layout::row_for(cx)
                    .child(
                        Button::new("save")
                            .label("保存设置")
                            .variant(Tone::Accent)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.clicks += 1;
                                cx.notify();
                            })),
                    )
                    .child(format!("已保存 {} 次", self.clicks)),
            )
            .child(
                SettingCard::new("reminders", "库存提醒")
                    .description("提交后显示本次保存状态")
                    .control(Switch::new("alerts").checked(!self.clicks.is_multiple_of(2))),
            );
        if !self.points.is_empty() {
            let end = self.next as f64;
            let line = Series::new(p.accent, self.points.iter().copied().collect::<Vec<_>>());
            panel = panel.child(
                div().h(px(120.)).w_full().child(
                    TimePlot::new("load", end - 300.0..end, 100.)
                        .line(line)
                        .cursor(false),
                ),
            );
        }
        panel
    }
}

async fn open(
    cx: &mut AsyncApp,
    feed: Entity<Feed>,
    lifetime: Rc<Lifetime>,
    live: bool,
) -> Result<(AnyWindowHandle, Entity<Desktop>)> {
    cx.update(|cx| {
        let bounds = WindowBounds::centered(None, size(px(768.), px(480.)), cx);
        kit::open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                show: !live,
                focus: !live,
                ..Default::default()
            },
            cx,
            move |w, cx| {
                w.set_window_title("ElegantUI · Windows 验收");
                ui::motion::measure_frames(!live, w, cx);
                cx.new(|cx| Desktop::new(feed, lifetime, live, cx))
            },
        )
    })
    .await
}

fn click(w: &mut Window, cx: &mut App) {
    let position = point(px(54.), px(39.));
    w.simulate_mouse_move(position, cx);
    w.dispatch_event(
        PlatformInput::MouseDown(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
    w.dispatch_event(
        PlatformInput::MouseUp(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count: 1,
            ..Default::default()
        }),
        cx,
    );
}

type FrameMark = (Duration, &'static str);

// A layout pass may finish before the platform submits any pixels. In particular,
// a Present from an earlier update cannot acknowledge a later selection change.
fn submission(marks: &[FrameMark], response_stage: Option<&str>) -> Option<(Duration, Duration)> {
    let mut marks = marks.iter();
    let (input, response) = match response_stage {
        Some(stage) => {
            let input = marks.find(|(_, tag)| *tag == "input")?.0;
            let response = marks.find(|(_, tag)| *tag == stage)?.0;
            (input, response)
        }
        None => (Duration::ZERO, Duration::ZERO),
    };
    let present = marks.find(|(_, tag)| *tag == "present")?.0;
    Some((response - input, present - input))
}

async fn await_submission(
    handle: AnyWindowHandle,
    cx: &mut AsyncApp,
    draws: u64,
    start: Instant,
    response_stage: Option<&str>,
) -> Result<(Duration, Duration)> {
    let mut marks = Vec::new();
    let mut offset = Duration::ZERO;
    loop {
        cx.background_executor()
            .timer(Duration::from_millis(1))
            .await;
        ensure!(
            start.elapsed() < Duration::from_secs(5),
            "timed out waiting for Present: {marks:?}"
        );
        let updated = handle.update(cx, |_, w, cx| {
            ui::motion::frame_totals(w, cx).is_some_and(|n| n.draws > draws)
        })?;
        if !updated {
            continue;
        }
        let batch = trace::take().context("submission tracing not active")?;
        marks.extend(batch.into_iter().map(|(time, tag)| (offset + time, tag)));
        if let Some(timing) = submission(&marks, response_stage) {
            return Ok(timing);
        }
        if offset.is_zero() {
            eprintln!("DEFERRED_PRESENT {response_stage:?} {marks:?}");
        }
        // The trace is thread-local. Re-arm before yielding to the next UI
        // callback and keep the original clock, including the waiting time.
        trace::start();
        offset = start.elapsed();
    }
}

fn sync_compositor() -> Result<()> {
    #[cfg(windows)]
    // SAFETY: DwmFlush takes no handles and waits only for this caller's queued work.
    unsafe {
        windows::Win32::Graphics::Dwm::DwmFlush()?;
    }
    Ok(())
}

async fn interaction(cx: &mut AsyncApp, feed: Entity<Feed>, launched: Instant) -> Result<()> {
    trace::start();
    let start = Instant::now();
    let initialization = start.duration_since(launched);
    let (window, view) = open(cx, feed, Default::default(), false).await?;
    window.update(cx, |_, w, _| w.refresh())?;
    let (_, first) = await_submission(window, cx, 0, start, None).await?;
    sync_compositor()?;
    let startup = launched.elapsed();
    let info = window.update(cx, |_, w, cx| {
        let specs = w.gpu_specs();
        json!({"gpu":specs.as_ref().map(|g|&g.device_name),
               "software":specs.as_ref().map(|g|g.is_software_emulated),
               "displays":cx.displays().len(),"scale":w.scale_factor()})
    })?;
    println!(
        "START {}",
        json!({"first_present_us":(initialization + first).as_micros(),"first_flush_us":startup.as_micros(),"environment":info})
    );
    cx.background_executor()
        .timer(Duration::from_millis(500))
        .await;
    let totals =
        |cx: &mut AsyncApp| window.update(cx, |_, w, cx| ui::motion::frame_totals(w, cx).unwrap());
    let before = totals(cx)?;
    cx.background_executor()
        .timer(Duration::from_secs(10))
        .await;
    let after = totals(cx)?;
    println!(
        "IDLE {}",
        json!({"scheduled":after.scheduled-before.scheduled,"draws":after.draws-before.draws})
    );
    ensure!(
        after.scheduled == before.scheduled,
        "unexpected idle frame demand"
    );

    for i in 1..=105 {
        let draws = totals(cx)?.draws;
        let timing = measure_input(window, cx, draws, "response", click).await?;
        ensure!(
            cx.update(|cx| view.read(cx).rendered) == i,
            "a click did not update the view exactly once"
        );
        if i > 5 {
            println!("INPUT {timing}");
        }
    }
    let draws = totals(cx)?.draws;
    trace::start();
    let start = Instant::now();
    view.update(cx, |s, cx| s.show_table(cx));
    await_submission(window, cx, draws, start, None).await?;
    sync_compositor()?;
    let first_table = start.elapsed();
    let quads = window.update(cx, |_, w, _| w.painted_quads().len())?;
    ensure!(
        quads > 0 && quads < 5000,
        "unbounded or empty painted scene"
    );
    println!(
        "TABLE {}",
        json!({"records":20000,"fields":6,"build_to_flush_us":first_table.as_micros(),"quads":quads})
    );
    let grid = focus_grid(&view, window, cx)?;
    let changes = Rc::new(Cell::new(0));
    let count = changes.clone();
    let _subscription = cx.update(|cx| {
        cx.subscribe(&grid, move |_, event: &GridEvent, _| {
            if let GridEvent::Selection(_) = event {
                count.set(count.get() + 1);
                trace::mark("selection");
            }
        })
    });
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    for i in 1..=105 {
        let (key, id) = if i % 2 == 0 {
            ("home", "0")
        } else {
            ("end", "19999")
        };
        let draws = totals(cx)?.draws;
        let timing = measure_input(window, cx, draws, "selection", |w, cx| {
            w.dispatch_keystroke(kit::Keystroke::parse(key).unwrap(), cx);
        })
        .await?;
        ensure!(
            changes.get() == i && cx.update(|cx| grid.read(cx).selected() == [id]),
            "wrong selected row or event count after {key}"
        );
        if i > 5 {
            println!("TABLE_INPUT {timing}");
        }
    }
    window.update(cx, |_, w, _| w.remove_window())?;
    Ok(())
}

fn focus_grid(
    view: &Entity<Desktop>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
) -> Result<Entity<Grid>> {
    window.update(cx, |_, w, cx| {
        let grid = view.read(cx).grid.clone().expect("table is open");
        grid.read(cx).focus_handle(cx).focus(w, cx);
        grid
    })
}

async fn measure_input(
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
    draws: u64,
    response_stage: &str,
    dispatch: impl FnOnce(&mut Window, &mut App),
) -> Result<serde_json::Value> {
    trace::start();
    let start = Instant::now();
    window.update(cx, |_, w, cx| -> Result<()> {
        ensure!(w.is_window_active(), "input window lost focus");
        trace::mark("input");
        dispatch(w, cx);
        Ok(())
    })??;
    let (response, present) =
        await_submission(window, cx, draws, start, Some(response_stage)).await?;
    sync_compositor()?;
    Ok(
        json!({"dispatch_us": response.as_micros(), "present_us": present.as_micros(),
             "flush_us":start.elapsed().as_micros()}),
    )
}

fn sample(i: usize, phase: &str, ticks: u64) {
    println!("SAMPLE {} {i} {phase} {ticks}", std::process::id());
    let _ = std::io::stdout().flush();
}

// Drive the same keyboard path as interactive navigation, at 60 input slots/s.
// Keep input delivery, application frames and actual scan-out distinct.
async fn scroll(cx: &mut AsyncApp, feed: Entity<Feed>, seconds: u64) -> Result<()> {
    ensure!((1..=300).contains(&seconds), "use 1..300 seconds");
    let (window, view) = open(cx, feed, Default::default(), false).await?;
    view.update(cx, |s, cx| s.show_table(cx));
    let grid = focus_grid(&view, window, cx)?;
    let timer = cx.background_executor().clone();
    timer.timer(Duration::from_millis(500)).await;
    window.update(cx, |_, w, cx| {
        w.dispatch_keystroke(kit::Keystroke::parse("home").unwrap(), cx);
    })?;
    timer.timer(Duration::from_millis(300)).await;
    ensure!(
        cx.update(|cx| grid.read(cx).selected() == ["0"]),
        "table did not reach first row"
    );
    let events = Rc::new(Cell::new(0_u64));
    let count = events.clone();
    let _subscription = cx.update(|cx| {
        cx.subscribe(&grid, move |_, event: &GridEvent, _| {
            if let GridEvent::Selection(_) = event {
                count.set(count.get() + 1);
                trace::mark("selection");
            }
        })
    });
    let totals =
        |cx: &mut AsyncApp| window.update(cx, |_, w, cx| ui::motion::frame_totals(w, cx).unwrap());
    let start_totals = totals(cx)?;
    let slots = seconds * 60;
    let key = kit::Keystroke::parse("down").unwrap();
    let (mut next, mut sent) = (0, 0);
    trace::start();
    trace::mark("begin");
    let start = Instant::now();
    while next < slots {
        let due = Duration::from_secs_f64(next as f64 / 60.);
        if let Some(wait) = due.checked_sub(start.elapsed()) {
            timer.timer(wait).await;
        }
        let position = (start.elapsed().as_nanos() * 60 / 1_000_000_000) as u64;
        if position >= slots {
            break;
        }
        next = next.max(position) + 1;
        window.update(cx, |_, w, cx| -> Result<()> {
            ensure!(w.is_window_active(), "scroll window lost focus");
            trace::mark("scroll");
            ensure!(
                w.dispatch_keystroke(key.clone(), cx),
                "grid lost keyboard focus"
            );
            Ok(())
        })??;
        sent += 1;
    }
    timer
        .timer(Duration::from_secs(seconds).saturating_sub(start.elapsed()))
        .await;
    trace::mark("end");
    let elapsed = start.elapsed();
    let end_totals = totals(cx)?;
    let trace = trace::take().context("scroll trace missing")?;
    ensure!(
        sent > 0
            && events.get() == sent
            && cx.update(|cx| grid.read(cx).selected() == [sent.to_string()]),
        "mismatched grid events or row after scrolling"
    );
    timer.timer(Duration::from_millis(400)).await;
    let before = totals(cx)?;
    timer.timer(Duration::from_secs(10)).await;
    let after = totals(cx)?;
    let info = window.update(cx, |_, w, cx| -> Result<_> {
        ensure!(w.is_window_active(), "scroll window lost focus");
        let gpu = w.gpu_specs().context("missing scroll adapter")?;
        Ok(
            json!({"gpu":gpu.device_name,"software":gpu.is_software_emulated,
                  "scale":w.scale_factor(),"displays":cx.displays().len()}),
        )
    })??;
    let draws = end_totals.draws - start_totals.draws;
    let quads = window.update(cx, |_, w, _| w.painted_quads().len())?;
    ensure!(
        draws > 0 && quads > 0 && quads < 5000,
        "empty or unbounded scroll workload"
    );
    ensure!(
        before.scheduled == after.scheduled,
        "scroll created idle frame demand"
    );
    println!(
        "SCROLL {}",
        json!({
            "records":20000,"fields":6,"slots":slots,"sent":sent,"events":events.get(),
            "draws":draws,"elapsed_us":elapsed.as_micros(),"idle_draws":after.draws-before.draws,
            "idle_scheduled":after.scheduled-before.scheduled,"quads":quads,"environment":info
        })
    );
    for (at, stage) in trace {
        println!("TRACE {},{}", at.as_micros(), stage);
    }
    window.update(cx, |_, w, _| w.remove_window())?;
    Ok(())
}

async fn soak(cx: &mut AsyncApp, feed: Entity<Feed>, seconds: u64, cycles: usize) -> Result<()> {
    ensure!(
        cycles > 0 && seconds as f64 / cycles as f64 >= 2.0,
        "use at least two seconds for each native window"
    );
    // Closing the last HWND can exit the native message loop with code zero.
    // Keep one hidden controller alive for the entire run.
    let controller = cx
        .update(|cx| {
            cx.open_window(
                WindowOptions {
                    show: false,
                    focus: false,
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Controller),
            )
        })
        .await?;
    let start = Instant::now();
    let period = Duration::from_secs_f64(seconds as f64 / cycles as f64);
    let grace = (period / 4).min(Duration::from_secs(2));
    for i in 1..=cycles {
        let lifetime = Rc::new(Lifetime::default());
        let (handle, view) = open(cx, feed.clone(), lifetime.clone(), true).await?;
        // A hidden Win32 window defers its initial placement. Wait for the
        // client-size event rather than measuring a 1 × 1 placeholder texture.
        #[cfg(windows)]
        let native_window = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            use windows::Win32::{
                Foundation::HWND,
                UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos},
            };
            let (hwnd, scale) = handle.update(cx, |_, w, _| -> Result<_> {
                let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(w)
                    .map_err(|e| anyhow::anyhow!("{e}"))?
                    .as_raw()
                else {
                    anyhow::bail!("expected a Windows test handle")
                };
                Ok((HWND(handle.hwnd.get() as *mut _), w.scale_factor()))
            })??;
            // SAFETY: This thread owns the newly-created window. The ordinary
            // resize path can activate a hidden window, so explicitly forbid it.
            unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    (800. * scale) as i32,
                    (540. * scale) as i32,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER,
                )?;
            }
            hwnd
        };
        #[cfg(not(windows))]
        handle.update(cx, |_, w, _| w.resize(size(px(768.), px(480.))))?;
        let resizing = Instant::now();
        while handle.update(cx, |_, w, _| {
            w.viewport_size().width < px(640.) || w.viewport_size().height < px(360.)
        })? {
            ensure!(
                resizing.elapsed() < Duration::from_secs(3),
                "native resize timeout"
            );
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
        if i == 1 {
            let device = handle
                .update(cx, |_, w, _| w.gpu_specs())?
                .context("no graphics adapter on the test window")?;
            let viewport = handle.update(cx, |_, w, _| w.viewport_size())?;
            println!("NATIVE {viewport:?}");
            println!(
                "DEVICE {} software={}",
                device.device_name, device.is_software_emulated
            );
        }
        let deadline = start + period.mul_f64(i as f64);
        let opened = Instant::now();
        let mut rounds = 0usize;
        let mut menu = false;
        let mut readings = 0;
        let mut next_read = opened;
        while Instant::now() + grace < deadline {
            let next = handle.update(cx, |_, w, cx| -> Result<u64> {
                ensure!(!w.is_window_active(), "hidden test window took focus");
                if rounds.is_multiple_of(8) {
                    ensure!(
                        Menu::new(vec![
                            MenuItem::new("info", "负载详情"),
                            MenuItem::new("retry", "重试")
                        ])
                        .show_at(point(px(318.), px(120.)), w, cx),
                        "menu did not open"
                    );
                    menu = true;
                } else if menu {
                    ui::component::dismiss_menu(w, cx);
                    menu = false;
                }
                w.refresh();
                w.draw(cx).clear(cx);
                let image = w.render_to_image()?;
                ensure!(
                    image.width() >= 640
                        && image.height() >= 360
                        && image.pixels().any(|p| p[3] > 0 && *p != image[(0, 0)]),
                    "empty native readback: target={:?}, viewport={:?}, quads={}, cycle={i}, tick={rounds}",
                    image.dimensions(), w.viewport_size(), w.painted_quads().len()
                );
                Ok(view.read(cx).next - 300)
            })??;
            readings = next;
            if Instant::now() >= next_read {
                sample(i, "active", readings);
                next_read = Instant::now() + Duration::from_secs(10);
            }
            rounds += 1;
            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;
        }
        ensure!(
            rounds >= 2 && readings > 0,
            "no live readings during cycle {i}"
        );
        feed.update(cx, |_, cx| cx.emit(()));
        ensure!(
            lifetime.callbacks.get() == 1 && lifetime.tasks.get() == 1,
            "duplicate or missing subscription"
        );
        let weak = view.downgrade();
        drop(view);
        handle.update(cx, |_, w, _| w.remove_window())?;
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        #[cfg(windows)]
        // SAFETY: IsWindow only queries the handle of this test window. No new
        // test window has been created since it was removed.
        ensure!(
            !unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindow(Some(native_window)) }
                .as_bool(),
            "cycle {i} left a native HWND alive"
        );
        feed.update(cx, |_, cx| cx.emit(()));
        ensure!(
            weak.upgrade().is_none()
                && lifetime.callbacks.get() == 1
                && lifetime.tasks.get() == 0
                && cx.update(|cx| cx.windows() == [controller.into()]),
            "cycle {i} leaked a view, listener, task or window"
        );
        sample(i, "closed", readings);
        cx.background_executor()
            .timer(deadline.saturating_duration_since(Instant::now()))
            .await;
    }
    println!(
        "SOAK native cycles={cycles} elapsed_s={:.2} retained=0 callbacks_after_close=0 tasks=0",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn main() {
    let start = Instant::now();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !matches!(
        args.first().map(String::as_str),
        Some("--interaction" | "--soak" | "--scroll")
    ) {
        eprintln!("desktop_metrics --interaction | --soak SECONDS CYCLES | --scroll SECONDS");
        std::process::exit(2);
    }
    let stress = args[0] == "--soak";
    kit::application().with_assets(Assets).run(move |cx| {
        ui::init(cx);
        ui::set_reduce_motion(true, cx);
        if !stress {
            cx.activate(true)
        }
        cx.spawn(async move |cx| {
            let feed = cx.update(|cx| cx.new(|_| Feed));
            let result = if stress {
                match (
                    args.get(1).and_then(|s| s.parse().ok()),
                    args.get(2).and_then(|s| s.parse().ok()),
                ) {
                    (Some(secs), Some(cycles)) => soak(cx, feed, secs, cycles).await,
                    _ => Err(anyhow::anyhow!("provide seconds and cycle count")),
                }
            } else if args[0] == "--scroll" {
                match args.get(1).and_then(|s| s.parse().ok()) {
                    Some(seconds) => scroll(cx, feed, seconds).await,
                    None => Err(anyhow::anyhow!("provide a scroll duration in seconds")),
                }
            } else {
                interaction(cx, feed, start).await
            };
            if let Err(e) = result {
                eprintln!("Native metrics failed: {e:#}");
                std::process::exit(1);
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_without_a_submission_is_not_a_first_frame() {
        let mut marks = vec![(Duration::ZERO, "root"), (Duration::from_millis(2), "done")];
        assert_eq!(submission(&marks, None), None);
        let delayed = Duration::from_millis(38);
        marks.push((delayed, "present"));
        assert_eq!(submission(&marks, None), Some((Duration::ZERO, delayed)));
    }

    #[test]
    fn input_uses_the_first_present_after_its_own_response() {
        let ms = Duration::from_millis;
        let mut marks = vec![
            (ms(0), "selection"),
            (ms(1), "input"),
            (ms(2), "present"),
            (ms(4), "selection"),
            (ms(6), "done"),
        ];
        assert_eq!(submission(&marks, Some("selection")), None);
        marks.extend([(ms(27), "present"), (ms(49), "present")]);
        assert_eq!(submission(&marks, Some("selection")), Some((ms(3), ms(26))));
        assert_eq!(submission(&marks, Some("response")), None);
    }
}
