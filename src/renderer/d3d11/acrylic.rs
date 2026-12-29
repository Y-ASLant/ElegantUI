//! In-app Acrylic reads the content already drawn in this window. A desktop
//! backdrop, in contrast, is composed behind the HWND by DWM.
use super::directx_renderer::{DirectXRendererDevices, RENDER_TARGET_FORMAT};
use anyhow::{Context, Result};
use gpui_kit::Quad;
use windows::Win32::Graphics::{
    Direct3D11::{
        D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_BOX,
        D3D11_RESOURCE_MISC_GENERATE_MIPS, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
        ID3D11ShaderResourceView, ID3D11Texture2D,
    },
    Dxgi::Common::DXGI_SAMPLE_DESC,
};

pub(super) struct Scratch {
    texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    width: u32,
    height: u32,
}

impl Scratch {
    fn new(devices: &DirectXRendererDevices, width: u32, height: u32) -> Result<Self> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 4,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_RENDER_TARGET).0 as u32,
            MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
            ..Default::default()
        };
        let mut texture = None;
        let mut view = None;
        // SAFETY: the SRV spans the mip chain of the texture owned by Scratch.
        unsafe {
            devices
                .device
                .CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.context("missing Acrylic texture")?;
            devices
                .device
                .CreateShaderResourceView(&texture, None, Some(&mut view))?;
            Ok(Self {
                texture,
                view: view.context("missing Acrylic view")?,
                width,
                height,
            })
        }
    }

    /// Copy only the visible popup plus the filter margin. A single growing
    /// scratch texture is reused across submenus and released on resize.
    pub(super) fn capture(
        cache: &mut Option<Self>,
        devices: &DirectXRendererDevices,
        target: &ID3D11Texture2D,
        viewport: [u32; 2],
        quad: &Quad,
        scale: f32,
    ) -> Result<(ID3D11ShaderResourceView, [u32; 2])> {
        let [width, height] = viewport;
        anyhow::ensure!(width >= 8 && height >= 8, "tiny Acrylic target");
        let pad = (32. * scale).ceil() as u32;
        let bounds = quad.bounds;
        let axis = |start: f32, extent: f32, limit: u32| {
            let start_px = (start.floor() as u32).saturating_sub(pad).min(limit);
            let end_px = (((start + extent).ceil() as u32).saturating_add(pad)).min(limit);
            let span = end_px
                .saturating_sub(start_px)
                .max(8)
                .next_multiple_of(8)
                .min(limit);
            (start_px, span)
        };
        let (x, w) = axis(bounds.origin.x.0, bounds.size.width.0, width);
        let (y, h) = axis(bounds.origin.y.0, bounds.size.height.0, height);
        if cache.as_ref().is_none_or(|s| s.width < w || s.height < h) {
            let (w, h) = cache
                .as_ref()
                .map_or((w, h), |s| (s.width.max(w), s.height.max(h)));
            *cache = Some(Self::new(devices, w, h)?);
        }
        let scratch = cache.as_ref().context("missing Acrylic scratch")?;
        let left = x.min(width - scratch.width);
        let top = y.min(height - scratch.height);
        let region = D3D11_BOX {
            left,
            top,
            front: 0,
            right: left + scratch.width,
            bottom: top + scratch.height,
            back: 1,
        };
        // SAFETY: the source and destination have identical BGRA formats,
        // the region is inside the current target and fills the whole mip 0.
        unsafe {
            devices.device_context.CopySubresourceRegion(
                &scratch.texture,
                0,
                0,
                0,
                0,
                target,
                0,
                Some(&region),
            );
            devices.device_context.GenerateMips(&scratch.view);
        }
        Ok((scratch.view.clone(), [left, top]))
    }
}
