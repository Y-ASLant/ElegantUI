//! Windows presentation for GPUI Kit. The platform retains ownership of its
//! HWND, input, IME, accessibility, frame clock and display notifications.
//! Device changes happen before layout so a frame never mixes two atlases.
mod acrylic;
mod adapter_path;
mod directx_atlas;
mod directx_devices;
mod directx_renderer;
use super::{Adapter, Graphics};
use anyhow::{Context, Result};
use directx_devices::DirectXDevices;
use directx_renderer::D3D11Renderer;
use gpui_kit::{DevicePixels, PlatformWindow, size};
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::{
    Win32::Graphics::{
        DirectWrite::{
            DWRITE_FACTORY_TYPE_SHARED, DWRITE_PIXEL_GEOMETRY_BGR, DWriteCreateFactory,
            IDWriteFactory5, IDWriteRenderingParams1,
        },
        Dxgi::{
            CreateDXGIFactory2, DXGI_ADAPTER_DESC1, DXGI_ADAPTER_FLAG_SOFTWARE,
            DXGI_ERROR_NOT_FOUND, IDXGIAdapter1, IDXGIFactory6,
        },
    },
    core::Interface,
};

#[derive(Clone, Copy)]
struct FontRenderingParams {
    gamma_ratios: [f32; 4],
    grayscale_enhanced_contrast: f32,
    subpixel_enhanced_contrast: f32,
    is_bgr: bool,
}

fn text_parameters() -> Result<FontRenderingParams> {
    // SAFETY: only queries the immutable system rendering settings via COM.
    unsafe {
        let factory: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let params: IDWriteRenderingParams1 = factory.CreateRenderingParams()?.cast()?;
        Ok(FontRenderingParams {
            gamma_ratios: gpui_kit::get_gamma_correction_ratios(params.GetGamma()),
            grayscale_enhanced_contrast: params.GetGrayscaleEnhancedContrast(),
            subpixel_enhanced_contrast: params.GetEnhancedContrast(),
            is_bgr: params.GetPixelGeometry() == DWRITE_PIXEL_GEOMETRY_BGR,
        })
    }
}

fn key(info: &DXGI_ADAPTER_DESC1) -> Adapter {
    let id = info.AdapterLuid;
    Adapter {
        vendor_id: info.VendorId,
        device_id: info.DeviceId,
        sub_sys_id: Some(info.SubSysId),
        luid: Some((i64::from(id.HighPart) << 32) | i64::from(id.LowPart)),
    }
}

fn enumerate(
    factory: &IDXGIFactory6,
    preferred: Option<i64>,
) -> Result<Vec<(IDXGIAdapter1, DXGI_ADAPTER_DESC1)>> {
    let mut all = Vec::new();
    for index in 0.. {
        // SAFETY: EnumAdapters1 returns an owned COM reference or NOT_FOUND.
        let adapter = match unsafe { factory.EnumAdapters1(index) } {
            Ok(value) => value,
            Err(e) if e.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(e) => return Err(e.into()),
        };
        let info = unsafe { adapter.GetDesc1() }?;
        if info.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 == 0 {
            all.push((adapter_path::Path::new(info.AdapterLuid), (adapter, info)));
        }
    }
    Ok(adapter_path::distinct(all, preferred))
}

pub(super) fn adapters() -> Result<Vec<(Adapter, String)>> {
    let factory: IDXGIFactory6 = unsafe { CreateDXGIFactory2(Default::default()) }?;
    Ok(enumerate(&factory, None)?
        .into_iter()
        .map(|(_, desc)| {
            (
                key(&desc),
                String::from_utf16_lossy(&desc.Description)
                    .trim_end_matches('\0')
                    .to_owned(),
            )
        })
        .collect())
}

fn candidates(factory: &IDXGIFactory6, mode: Graphics) -> Result<Vec<IDXGIAdapter1>> {
    if mode == Graphics::Software {
        return Ok(vec![unsafe { factory.EnumWarpAdapter() }?]);
    }
    let preferred = match mode {
        Graphics::Adapter(id) => id.luid,
        _ => None,
    };
    let mut found = enumerate(factory, preferred)?;
    if let Graphics::Adapter(id) = mode {
        found.retain(|(_, info)| {
            let item = key(info);
            item.vendor_id == id.vendor_id
                && item.device_id == id.device_id
                && id.sub_sys_id.is_none_or(|s| s == info.SubSysId)
        });
    }
    Ok(found.into_iter().map(|(a, _)| a).collect())
}

fn acquire(request: Graphics) -> Result<DirectXDevices> {
    DirectXDevices::new(request).or_else(|error| {
        log::warn!("Device {request:?} unavailable: {error:#}");
        DirectXDevices::new(Graphics::Auto).or_else(|_| DirectXDevices::new(Graphics::Software))
    })
}

thread_local! {
    static WINDOWS: RefCell<std::collections::HashMap<gpui_kit::WindowId, std::rc::Weak<Output>>> = RefCell::default();
}

pub(crate) fn active_adapter(w: &gpui_kit::Window) -> Option<Adapter> {
    WINDOWS.with_borrow(|windows| {
        let output = windows.get(&w.window_handle().window_id())?.upgrade()?;
        output.renderer.borrow().active_adapter()
    })
}

pub(crate) fn set_surfaces(
    w: &gpui_kit::Window,
    color: Option<gpui_kit::Rgba>,
    acrylic: Option<gpui_kit::Background>,
) {
    WINDOWS.with_borrow(|windows| {
        if let Some(output) = windows
            .get(&w.window_handle().window_id())
            .and_then(std::rc::Weak::upgrade)
        {
            let mut renderer = output.renderer.borrow_mut();
            renderer.acrylic = acrylic.map(|brush| (brush, w.scale_factor()));
            renderer.backdrop = color.map_or([0.; 4], |c| [c.r, c.g, c.b, 1.]);
        }
    });
}

pub(super) struct Output {
    id: gpui_kit::WindowId,
    pub renderer: RefCell<D3D11Renderer>,
    selected: std::cell::Cell<Graphics>,
    lost: Arc<AtomicBool>,
}

impl Output {
    pub fn new(id: gpui_kit::WindowId, window: &dyn PlatformWindow) -> Result<std::rc::Rc<Self>> {
        let request = Graphics::current();
        let devices = acquire(request)?;
        let lost = Arc::new(AtomicBool::new(false));
        let renderer = D3D11Renderer::new(
            window.get_raw_handle(),
            &devices,
            false,
            text_parameters()?,
            lost.clone(),
        )
        .context("Creating the window composition target")?;
        let this = std::rc::Rc::new(Self {
            id,
            renderer: RefCell::new(renderer),
            selected: std::cell::Cell::new(request),
            lost,
        });
        WINDOWS.with_borrow_mut(|windows| windows.insert(id, std::rc::Rc::downgrade(&this)));
        this.resize(window);
        Ok(this)
    }

    fn resize(&self, window: &dyn PlatformWindow) {
        let pixels = window.content_size();
        let dpi = window.scale_factor();
        let physical =
            |p: gpui_kit::Pixels| DevicePixels((f32::from(p) * dpi).round().max(1.) as i32);
        self.renderer
            .borrow_mut()
            .resize(size(physical(pixels.width), physical(pixels.height)));
    }

    pub fn prepare(&self, window: &dyn PlatformWindow) -> bool {
        let request = Graphics::current();
        let refresh = self.lost.swap(false, Ordering::AcqRel) || self.selected.get() != request;
        if refresh {
            let result = acquire(request)
                .and_then(|device| self.renderer.borrow_mut().handle_device_lost(&device));
            if let Err(error) = result {
                self.lost.store(true, Ordering::Release);
                log::error!("Restoring graphics device: {error:#}");
                return true;
            }
            self.selected.set(request);
        }
        self.resize(window);
        refresh
    }

    pub fn draw(&self, scene: &gpui_kit::Scene, background: gpui_kit::WindowBackgroundAppearance) {
        if self.lost.load(Ordering::Acquire) {
            return;
        }
        if let Err(error) = self.renderer.borrow_mut().draw(scene, background) {
            log::error!("Submitting the window frame: {error:#}");
            self.lost.store(true, Ordering::Release);
        }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = WINDOWS.try_with(|windows| windows.borrow_mut().remove(&self.id));
    }
}
