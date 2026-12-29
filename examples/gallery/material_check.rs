//! Native backdrop regression. Inspect the previous frame before changing
//! settings and check DWM before the next scene can be submitted.
use super::{Scheme, View, change, theme::Material, toggle_page};
use anyhow::{Result, ensure};
use gpui_kit::{App, AsyncWindowContext, Entity, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{
        DWM_SYSTEMBACKDROP_TYPE, DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW,
        DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DwmGetWindowAttribute,
    },
};

fn native(w: &Window) -> Result<DWM_SYSTEMBACKDROP_TYPE> {
    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(w)
        .map_err(|e| anyhow::anyhow!("{e}"))?
        .as_raw()
    else {
        anyhow::bail!("Expected a Windows window");
    };
    let mut kind = DWMSBT_NONE;
    // SAFETY: GPUI owns this HWND and the output is a live DWM_SYSTEMBACKDROP_TYPE.
    unsafe {
        DwmGetWindowAttribute(
            HWND(handle.hwnd.get() as *mut _),
            DWMWA_SYSTEMBACKDROP_TYPE,
            std::ptr::from_mut(&mut kind).cast(),
            std::mem::size_of_val(&kind) as u32,
        )?;
    }
    Ok(kind)
}

// Sample in the frame callback, before drawing the next scene. This pairs
// the last submitted GPUI image with the backdrop Windows is using now.
async fn frame(cx: &mut AsyncWindowContext) -> Result<(DWM_SYSTEMBACKDROP_TYPE, u8)> {
    let (tx, rx) = async_channel::bounded(1);
    cx.on_next_frame(move |w, _| {
        let _ = tx.try_send(native(w).and_then(|kind| {
            let image = w.render_to_image()?;
            Ok((kind, image.pixels().map(|p| p[3]).min().unwrap()))
        }));
    });
    rx.recv().await?
}

async fn settled(cx: &mut AsyncWindowContext, target: Material) -> Result<()> {
    let start = std::time::Instant::now();
    loop {
        let (kind, alpha) = frame(cx).await?;
        ensure!(
            kind != DWMSBT_NONE || alpha == 255,
            "uncovered frame, alpha {alpha}"
        );
        ensure!(
            kind != DWMSBT_TRANSIENTWINDOW || alpha >= 215,
            "untinted acrylic frame, alpha {alpha}"
        );
        let ready = match target {
            Material::Solid => kind == DWMSBT_NONE,
            Material::Mica => kind == DWMSBT_MAINWINDOW && alpha == 0,
            Material::MicaAlt => kind == DWMSBT_TABBEDWINDOW && alpha == 0,
            Material::Acrylic => kind == DWMSBT_TRANSIENTWINDOW && alpha <= 218,
        };
        if ready {
            return Ok(());
        }
        ensure!(
            start.elapsed().as_secs() < 3,
            "{target:?} stalled at DWM {} alpha {alpha}",
            kind.0
        );
    }
}

fn select(view: &Entity<View>, target: Material, cx: &mut AsyncWindowContext) -> Result<()> {
    cx.update(|w, cx| -> Result<()> {
        let before = native(w)?;
        view.update(cx, |ui, cx| {
            change(ui, w, cx, |p| p.select_material(target))
        });
        ensure!(
            native(w)? == before,
            "DWM changed inside the input event for {target:?}"
        );
        Ok(())
    })?
}

// The minimum alone can be a single uncovered pixel at the window edge.
// Report the dominant surface opacities before DWM adds the wallpaper.
fn check_layers(cx: &mut AsyncWindowContext, target: Material, dark: bool) -> Result<()> {
    cx.update(|w, _| -> Result<()> {
        let image = w.render_to_image()?;
        let mut histogram = [0usize; 256];
        for pixel in image.pixels() {
            histogram[pixel[3] as usize] += 1;
        }
        let total = image.width() as usize * image.height() as usize;
        let layers: Vec<_> = histogram
            .iter()
            .enumerate()
            .filter(|(_, count)| **count > total / 20)
            .map(|(alpha, count)| (alpha, count * 100 / total))
            .collect();
        println!(
            "{target:?}: DWM={}, (alpha, % of window) {layers:?}",
            native(w)?.0
        );
        if target == Material::Solid {
            ensure!(histogram[255] == total, "translucent solid window");
            return Ok(());
        }
        let (root, card) = super::super::visual::expected_card_alpha(target, dark);
        // Check large regions, not a single transparent pixel along an edge.
        let coverage = |expected: u8| {
            histogram
                .iter()
                .enumerate()
                .filter(|(alpha, _)| (*alpha as u8).abs_diff(expected) <= 1)
                .map(|(_, count)| *count)
                .sum::<usize>()
        };
        ensure!(
            coverage(root) > total / 4,
            "{target:?}: unexpected content background"
        );
        ensure!(
            coverage(card) > total / 5,
            "{target:?}: wrong settings card fill"
        );
        Ok(())
    })?
}

async fn check(view: &Entity<View>, cx: &mut AsyncWindowContext) -> Result<()> {
    use Material::{Acrylic, Mica, MicaAlt, Solid};
    ensure!(
        super::theme::supports_mica(),
        "Windows system backdrops unavailable"
    );
    // Exercise the first transition from an opaque swap chain, just like a new profile.
    settled(cx, Solid).await?;
    cx.update(|w, cx| view.update(cx, |ui, cx| toggle_page(ui, w, cx)))?;
    let mut report = String::from("theme,material,layout,entry,min_alpha,mean_alpha,max_alpha\n");
    for scheme in [Scheme::Light, Scheme::Dark] {
        for animations in [false, true] {
            cx.update(|w, cx| {
                view.update(cx, |ui, cx| {
                    change(ui, w, cx, |p| {
                        p.animations = animations;
                        p.scheme = scheme;
                    })
                })
            })?;
            for (index, target) in [Solid, Mica, MicaAlt, Acrylic, Solid, Acrylic, MicaAlt, Mica]
                .into_iter()
                .enumerate()
            {
                select(view, target, cx)?;
                settled(cx, target).await?;
                if !animations && index < 4 {
                    check_layers(cx, target, scheme == Scheme::Dark)?;
                    super::super::visual::measure_material_cards(view, cx, target, &mut report)
                        .await?;
                }
            }
            // Reverse while a commit or a fade may still be queued.
            select(view, Solid, cx)?;
            frame(cx).await?;
            select(view, Acrylic, cx)?;
            select(view, Mica, cx)?;
            frame(cx).await?;
            settled(cx, Mica).await?;
            for contrast in [true, false] {
                cx.update(|w, cx| {
                    view.update(cx, |ui, cx| {
                        change(ui, w, cx, |p| p.style.high_contrast = contrast)
                    })
                })?;
                settled(cx, if contrast { Solid } else { Mica }).await?;
            }
            println!(
                "{scheme:?}, animations={animations}: eight switches, rapid reversal and high contrast passed"
            );
        }
    }
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual/materials");
    std::fs::create_dir_all(&output)?;
    std::fs::write(output.join("coverage.csv"), report)?;
    Ok(())
}

async fn graphics(view: &Entity<View>, cx: &mut AsyncWindowContext) -> Result<()> {
    use super::{Graphics, adapters};
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/visual/devices");
    std::fs::create_dir_all(&folder)?;
    let mut devices = vec![Graphics::Auto, Graphics::Software];
    let hardware = adapters();
    println!("GPU choices: {hardware:?}");
    cx.update(|w, cx| {
        view.update(cx, |ui, cx| {
            toggle_page(ui, w, cx);
            ensure!(
                ui.model().preferences.adapters == hardware,
                "GPU picker differs from the renderer"
            );
            Ok::<_, anyhow::Error>(())
        })
    })??;
    devices.extend(hardware.into_iter().map(|(id, _)| Graphics::Adapter(id)));
    devices.push(Graphics::Auto);
    for (index, device) in devices.into_iter().enumerate() {
        eprintln!("Selecting graphics device {index}: {device:?}");
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                change(ui, w, cx, |opt| {
                    opt.hardware = device != Graphics::Software;
                    opt.adapter = if let Graphics::Adapter(id) = device {
                        Some(id)
                    } else {
                        None
                    };
                })
            })
        })?;
        for _ in 0..5 {
            frame(cx).await?;
        }
        cx.update(|w, _| -> Result<()> {
            let actual = w
                .gpu_specs()
                .ok_or_else(|| anyhow::anyhow!("missing active adapter"))?;
            println!(
                "{device:?} -> {} software={}",
                actual.device_name, actual.is_software_emulated
            );
            ensure!(
                matches!(device, Graphics::Software) == actual.is_software_emulated,
                "device switch did not take effect"
            );
            if let Graphics::Adapter(id) = device {
                ensure!(
                    elegant_ui::renderer::active_adapter(w) == Some(id),
                    "wrong DXGI adapter, expected {id:?}"
                );
            }
            let shot = w.render_to_image()?;
            ensure!(
                shot.pixels().filter(|p| p[3] > 200).count() > 5000,
                "empty render target"
            );
            shot.save(folder.join(format!("device-{index}.png")))?;
            Ok(())
        })??;
    }
    Ok(())
}

pub(in super::super) fn start(view: &Entity<View>, w: &mut Window, cx: &mut App, devices: bool) {
    let view = view.clone();
    w.spawn(cx, async move |cx| {
        let result = if devices {
            graphics(&view, cx).await
        } else {
            check(&view, cx).await
        };
        if let Err(error) = result {
            let check = if devices { "graphics" } else { "material" };
            eprintln!("Gallery {check} check failed: {error:#}");
            std::process::exit(1);
        }
        let _ = cx.update(|w, _| w.remove_window());
    })
    .detach();
}
