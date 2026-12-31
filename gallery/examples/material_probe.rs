//! A controlled client area for tools/check_windows_wallpaper.ps1.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    windows_probe::run()
}

#[cfg(windows)]
mod windows_probe {
    use anyhow::{Result, ensure};
    use elegant_ui::{self as ui, prelude::*, theme::Material};
    use kit::{AsyncWindowContext, WindowBounds, WindowOptions, point, px, size};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{io::Write, time::Duration};
    use windows::Win32::{
        Foundation::HWND,
        Graphics::Dwm::{
            DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW, DWMSBT_TRANSIENTWINDOW,
            DWMWA_SYSTEMBACKDROP_TYPE, DwmGetWindowAttribute,
        },
    };

    struct Backing(u32);

    impl Render for Backing {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().bg(kit::rgb(self.0))
        }
    }

    struct Probe;

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let p = Palette::current(cx);
            div()
                .size_full()
                .p_6()
                .flex()
                .flex_col()
                .gap_3()
                .text_color(p.ink)
                .child(
                    SettingCard::new("account", "文档设置")
                        .description("文件格式与保存选项")
                        .control(Switch::new("enabled").checked(true).label("提醒")),
                )
                .child(
                    SettingCard::new("error", "保存位置")
                        .error("请选择有效目录")
                        .control(Button::new("choose").label("选择目录")),
                )
                .child(
                    layout::row_for(cx)
                        .child(Button::new("apply").label("保存").variant(Tone::Accent))
                        .child(GroupButton::new("kit-cancel").label("取消"))
                        .child(Button::new("remove").label("删除").variant(Tone::Danger)),
                )
                .child(
                    Segments::new("format")
                        .item(Segment::new("png", "PNG 图像"))
                        .item(Segment::new("svg", "SVG 矢量图"))
                        .selected("svg"),
                )
        }
    }

    fn verify(w: &Window, target: Material) -> Result<isize> {
        let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(w)
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .as_raw()
        else {
            anyhow::bail!("Windows handle unavailable");
        };
        let hwnd = handle.hwnd.get();
        let mut kind = DWMSBT_NONE;
        // SAFETY: The GPUI window is borrowed for the call and kind is a writable DWM value.
        unsafe {
            DwmGetWindowAttribute(
                HWND(hwnd as *mut _),
                DWMWA_SYSTEMBACKDROP_TYPE,
                std::ptr::from_mut(&mut kind).cast(),
                std::mem::size_of_val(&kind) as u32,
            )?;
        }
        let expected = match target {
            Material::Solid => DWMSBT_NONE,
            Material::Mica => DWMSBT_MAINWINDOW,
            Material::MicaAlt => DWMSBT_TABBEDWINDOW,
            Material::Acrylic => DWMSBT_TRANSIENTWINDOW,
        };
        ensure!(kind == expected, "expected {target:?}, got DWM {}", kind.0);
        Ok(hwnd)
    }

    async fn cycle(cx: &mut AsyncWindowContext) -> Result<()> {
        let timer = cx.background_executor().clone();
        for (theme, mode) in [("light", ThemeMode::Light), ("dark", ThemeMode::Dark)] {
            for material in [
                Material::Solid,
                Material::Mica,
                Material::MicaAlt,
                Material::Acrylic,
            ] {
                cx.update(|w, cx| {
                    let mut profile = ThemeStyle::default();
                    profile.tokens.material = material;
                    profile.apply(mode, w, cx);
                    ui::theme::mica(material != Material::Solid, w, cx);
                    w.refresh();
                })?;
                timer.timer(Duration::from_millis(350)).await;
                cx.update(|w, cx| -> Result<()> {
                    ensure!(
                        Menu::new(vec![
                            MenuItem::new("new", "新建文档"),
                            MenuItem::new("recent", "最近使用").checked(true),
                            MenuItem::new("close", "关闭"),
                        ])
                        .show_at(point(px(352.), px(220.)), w, cx),
                        "menu unavailable"
                    );
                    Ok(())
                })??;
                timer.timer(Duration::from_millis(400)).await;
                let hwnd = cx.update(|w, _| verify(w, material))??;
                println!("SAMPLE {theme}-{material:?} {hwnd}");
                std::io::stdout().flush()?;
                timer.timer(Duration::from_millis(500)).await;
                cx.update(ui::component::dismiss_menu)?;
            }
        }
        Ok(())
    }

    fn options(width: f32, height: f32, cx: &App) -> WindowOptions {
        WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                None,
                size(px(width), px(height)),
                cx,
            )),
            ..Default::default()
        }
    }

    pub fn run() {
        let shade = if std::env::args().any(|a| a == "--dark-backing") {
            0x111111
        } else {
            0xfafafa
        };
        kit::application().with_assets(Assets).run(move |cx| {
            ui::init(cx);
            ui::set_reduce_motion(true, cx);
            // Cover the area behind acrylic so the probe never depends on unrelated windows.
            let backing = cx.open_window(options(820., 620., cx), move |_, cx| {
                cx.new(|_| Backing(shade))
            });
            cx.spawn(async move |cx| {
                if let Err(error) = backing.await {
                    eprintln!("Backing window: {error:#}");
                    std::process::exit(1);
                }
                let task = cx.update(|cx| {
                    kit::open_window(options(600., 400., cx), cx, |w, cx| {
                        w.set_window_title("ElegantUI material probe");
                        w.activate_window();
                        w.spawn(cx, async move |cx| {
                            if let Err(error) = cycle(cx).await {
                                eprintln!("Native probe: {error:#}");
                                std::process::exit(1);
                            }
                            let _ = cx.update(|_, cx| cx.quit());
                        })
                        .detach();
                        cx.new(|_| Probe)
                    })
                });
                if let Err(error) = task.await {
                    eprintln!("Probe window: {error:#}");
                    std::process::exit(1);
                }
            })
            .detach();
            cx.activate(true);
        });
    }
}
