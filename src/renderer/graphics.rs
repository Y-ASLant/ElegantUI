//! Per-application rendering preferences. Device handles never enter settings.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Adapter {
    pub vendor_id: u32,
    pub device_id: u32,
    pub sub_sys_id: Option<u32>,
    #[serde(default)]
    pub luid: Option<i64>,
}

impl Adapter {
    /// Match hardware by vendor and device ID without restricting the adapter instance.
    pub fn new(vendor_id: u32, device_id: u32) -> Self {
        Self {
            vendor_id,
            device_id,
            sub_sys_id: None,
            luid: None,
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Graphics {
    #[default]
    Auto,
    Software,
    Adapter(Adapter),
}

#[cfg(windows)]
thread_local! {
    static DEVICE: std::cell::Cell<Graphics> = const { std::cell::Cell::new(Graphics::Auto) };
}

impl Graphics {
    /// Apply before window creation, or refresh open windows after changing.
    pub fn select(self) {
        #[cfg(windows)]
        DEVICE.set(self);
    }
    pub fn current() -> Self {
        #[cfg(windows)]
        {
            DEVICE.get()
        }
        #[cfg(not(windows))]
        {
            Self::Auto
        }
    }
}

/// Hardware renderers selectable by the app. Indirect display paths to the same
/// GPU share one choice. Distinct devices can have identical display names.
pub fn adapters() -> Vec<(Adapter, String)> {
    #[cfg(windows)]
    {
        super::d3d11::adapters().unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Actual device used to submit frames. This can differ from the preference
/// after hot-unplug, driver failure, or fallback to the native renderer.
pub fn active_adapter(window: &gpui_kit::Window) -> Option<Adapter> {
    #[cfg(windows)]
    {
        super::d3d11::active_adapter(window)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}
