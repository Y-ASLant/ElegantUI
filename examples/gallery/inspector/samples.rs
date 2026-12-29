//! Source shared by the live inspector, the exported view and reference pages.
//! The exporter substitutes typed builder calls and owned callback settings.
use super::ui;
use super::{Configure, Props, View};
use ui::prelude::*;

#[path = "samples/forms.rs"]
mod forms;
pub(super) use forms::*;
#[path = "samples/navigation.rs"]
mod navigation;
pub(super) use navigation::*;
#[path = "samples/overlays.rs"]
mod overlays;
pub(super) use overlays::*;
#[path = "samples/data.rs"]
mod data;
pub(super) use data::*;
#[path = "samples/delegates.rs"]
mod delegates;
pub(super) use delegates::*;
#[path = "samples/controls.rs"]
mod controls;
pub(super) use controls::*;
#[path = "samples/menus.rs"]
mod menus;
pub(super) use menus::*;
#[path = "samples/charts.rs"]
mod charts;
pub(super) use charts::*;
#[path = "samples/grids.rs"]
mod grids;
pub(super) use grids::*;
#[path = "samples/interactions.rs"]
mod interactions;
pub(super) use interactions::*;

pub(super) const SOURCE: &str = concat!(
    include_str!("samples/forms.rs"),
    include_str!("samples/navigation.rs"),
    include_str!("samples/overlays.rs"),
    include_str!("samples/data.rs"),
    include_str!("samples/delegates.rs"),
    include_str!("samples/controls.rs"),
    include_str!("samples/menus.rs"),
    include_str!("samples/charts.rs"),
    include_str!("samples/grids.rs"),
    include_str!("samples/interactions.rs"),
);
