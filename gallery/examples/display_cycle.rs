//! Check the same HWND on every attached Windows display.
//! Power events are sent only to the fixture's own platform window.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    probe::run()
}

#[cfg(windows)]
mod probe {
    use anyhow::{Result, ensure};
    use elegant_ui::{self as ui, prelude::*};
    use kit::{AnyWindowHandle, AsyncApp, WindowBounds, WindowOptions, px, size};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{cell::Cell, rc::Rc, time::Duration};
    use windows::{
        Win32::{
            Foundation::{HWND, LPARAM, RECT, WPARAM},
            Graphics::Gdi::{
                EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
                MONITORINFO, MonitorFromWindow,
            },
            UI::WindowsAndMessaging::{
                EnumThreadWindows, GetClassNameW, GetWindowThreadProcessId, IsIconic,
                PBT_APMRESUMEAUTOMATIC, PBT_APMSUSPEND, SW_RESTORE, SWP_NOACTIVATE, SWP_NOSIZE,
                SWP_NOZORDER, SendMessageW, SetWindowPos, ShowWindowAsync, WM_POWERBROADCAST,
            },
        },
        core::BOOL,
    };

    struct Form {
        value: Entity<InputState>,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let p = Palette::current(cx);
            div()
                .size_full()
                .flex()
                .flex_col()
                .p_5()
                .gap_4()
                .bg(p.background)
                .text_color(p.ink)
                .child(layout::heading(p, "显示器与窗口"))
                .child(TextField::new(&self.value).label("文档名称"))
                .child(
                    Select::new("format")
                        .selected("svg")
                        .item("png", "PNG")
                        .item("svg", "SVG"),
                )
                .child(Button::new("save").label("保存").variant(Tone::Accent))
        }
    }

    fn monitors() -> Result<Vec<HMONITOR>> {
        unsafe extern "system" fn add(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
            // SAFETY: EnumDisplayMonitors is synchronous and data points to the caller's vector.
            unsafe { (&mut *(data.0 as *mut Vec<HMONITOR>)).push(m) };
            true.into()
        }
        let mut list: Vec<HMONITOR> = vec![];
        // SAFETY: The stack object outlives enumeration, and the callback runs on this thread.
        unsafe {
            EnumDisplayMonitors(
                None,
                None,
                Some(add),
                LPARAM(std::ptr::from_mut(&mut list) as isize),
            )
            .ok()?
        };
        ensure!(!list.is_empty(), "no attached displays");
        Ok(list)
    }

    fn platform_window(window: HWND) -> Result<HWND> {
        unsafe extern "system" fn find(handle: HWND, data: LPARAM) -> BOOL {
            let mut name = [0u16; 128];
            // SAFETY: The enumeration owns the current handle and name is a live output buffer.
            let len = unsafe { GetClassNameW(handle, &mut name) };
            if len > 0
                && name[..len as usize]
                    .iter()
                    .copied()
                    .eq("Zed::PlatformWindow".encode_utf16())
            {
                // SAFETY: data is the synchronous caller's out-parameter.
                unsafe { *(data.0 as *mut HWND) = handle };
            }
            true.into()
        }
        let mut pid = 0;
        // SAFETY: Only the window created in this executable can supply this handle.
        let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
        ensure!(
            thread != 0 && pid == std::process::id(),
            "unexpected window owner"
        );
        let mut platform = HWND::default();
        // SAFETY: Restrict discovery to this program's GUI thread, never HWND_BROADCAST.
        unsafe {
            EnumThreadWindows(
                thread,
                Some(find),
                LPARAM(std::ptr::from_mut(&mut platform) as isize),
            )
            .ok()?
        };
        ensure!(!platform.is_invalid(), "missing GPUI platform window");
        Ok(platform)
    }

    async fn check(cx: &mut AsyncApp) -> Result<()> {
        let events = Rc::new(Cell::new(0u32));
        let asleep = events.clone();
        let awake = events.clone();
        let _subscriptions = cx.update(|cx| {
            (
                cx.on_system_sleep(move |_| asleep.set(asleep.get() * 10 + 1)),
                cx.on_system_wake(move |_| awake.set(awake.get() * 10 + 2)),
            )
        });
        let (handle, view) = cx
            .update(|cx| {
                kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::centered(
                            None,
                            size(px(600.), px(400.)),
                            cx,
                        )),
                        ..Default::default()
                    },
                    cx,
                    |w, cx| {
                        w.set_window_title("ElegantUI · Display check");
                        cx.new(|cx| {
                            let value = cx.new(|cx| InputState::new(w, cx));
                            value.update(cx, |s, cx| {
                                s.set_value("跨屏🙂 42", w, cx);
                                s.focus(w, cx);
                            });
                            Form { value }
                        })
                    },
                )
            })
            .await?;
        let hwnd = handle.update(cx, |_, w, _| -> Result<HWND> {
            let raw = HasWindowHandle::window_handle(w).map_err(|e| anyhow::anyhow!("{e}"))?;
            let RawWindowHandle::Win32(h) = raw.as_raw() else {
                anyhow::bail!("non-Windows handle")
            };
            Ok(HWND(h.hwnd.get() as *mut _))
        })??;
        let platform = platform_window(hwnd)?;
        let timer = cx.background_executor().clone();
        let displays = monitors()?;
        let mut ids = Vec::new();
        for (index, monitor) in displays.iter().chain(displays.first()).enumerate() {
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            // SAFETY: The monitor is from the enumeration above. Only reposition our test HWND.
            unsafe {
                GetMonitorInfoW(*monitor, &mut info).ok()?;
                SetWindowPos(
                    hwnd,
                    None,
                    info.rcWork.left + 60,
                    info.rcWork.top + 60,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                )?;
            }
            timer.timer(Duration::from_millis(400)).await;
            // SAFETY: handle remains open until the end of this check.
            ensure!(
                unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) } == *monitor,
                "Windows move failed"
            );
            let id = handle
                .update(cx, |_, w, cx| w.display(cx).map(|d| d.id()))?
                .ok_or_else(|| anyhow::anyhow!("no display from GPUI"))?;
            if index < displays.len() {
                ensure!(!ids.contains(&id), "GPUI kept a stale display id");
                ids.push(id);
            } else {
                ensure!(id == ids[0], "wrong display on return");
            }
            for width in [480., 720.] {
                handle.update(cx, |_, w, _| w.resize(size(px(width), px(400.))))?;
                timer.timer(Duration::from_millis(300)).await;
                assert_ready(handle, &view, cx, width)?;
            }
        }
        handle.update(cx, |_, w, _| w.minimize_window())?;
        timer.timer(Duration::from_millis(650)).await;
        // SAFETY: Restore the same test window. No other process is affected.
        unsafe {
            ensure!(IsIconic(hwnd).as_bool(), "window did not minimize");
            ShowWindowAsync(hwnd, SW_RESTORE).ok()?;
        }
        timer.timer(Duration::from_millis(650)).await;
        assert_ready(handle, &view, cx, 720.)?;
        for reason in [PBT_APMSUSPEND, PBT_APMRESUMEAUTOMATIC] {
            // SAFETY: The target is this application's own private platform HWND.
            // Both notifications carry no pointer and do not change system power.
            unsafe {
                SendMessageW(
                    platform,
                    WM_POWERBROADCAST,
                    Some(WPARAM(reason as usize)),
                    None,
                );
            }
            timer.timer(Duration::from_millis(150)).await;
        }
        ensure!(
            events.get() == 12,
            "expected sleep then wake, got {}",
            events.get()
        );
        handle.update(cx, |_, w, _| w.refresh())?;
        timer.timer(Duration::from_millis(350)).await;
        assert_ready(handle, &view, cx, 720.)?;
        println!(
            "DISPLAY count={} resize=yes minimize_restore=yes simulated_power_callbacks=12",
            displays.len()
        );
        handle.update(cx, |_, w, _| w.remove_window())?;
        Ok(())
    }

    fn assert_ready(
        handle: AnyWindowHandle,
        view: &Entity<Form>,
        cx: &mut AsyncApp,
        width: f32,
    ) -> Result<()> {
        handle.update(cx, |_, w, cx| -> Result<()> {
            let input = &view.read(cx).value;
            ensure!(
                input.read(cx).value().as_ref() == "跨屏🙂 42",
                "edit was lost"
            );
            ensure!(
                input.read(cx).focus_handle(cx).is_focused(w),
                "lost focused field"
            );
            ensure!(
                (w.viewport_size().width - px(width)).abs() <= px(1.),
                "wrong viewport {:?}",
                w.viewport_size()
            );
            let img = w.render_to_image()?;
            ensure!(img.pixels().any(|p| *p != img[(0, 0)]), "blank frame");
            println!(
                "display={:?} scale={} size={:?} gpu={:?}",
                w.display(cx).map(|d| d.id()),
                w.scale_factor(),
                img.dimensions(),
                w.gpu_specs().map(|g| g.device_name)
            );
            Ok(())
        })?
    }

    pub fn run() {
        kit::application().with_assets(Assets).run(|cx| {
            ui::init(cx);
            cx.activate(true);
            cx.spawn(async |cx| {
                if let Err(error) = check(cx).await {
                    eprintln!("Display check failed: {error:#}");
                    std::process::exit(1);
                }
                cx.update(|cx| cx.quit());
            })
            .detach();
        })
    }
}
