//! Optional application models and demo-specific views.
//!
//! This adapter uses only ElegantUI's public API. The standalone Gallery
//! includes this module itself unless the host requested the compatibility
//! feature, so building the library never needs the Gallery.
pub mod cores;
pub mod domain;
pub mod featured;
pub mod heat;
pub mod history;
pub mod kernel_fade;
pub mod monitor;
pub mod rate_scale;
pub mod stage;
pub mod value_format;
