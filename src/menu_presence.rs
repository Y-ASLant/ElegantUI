// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Whether a context menu is open. Apart from `menus`, so that the shared
//! controls can ask without depending on it.
use gpui_kit::{App, Global, WeakFocusHandle, Window, WindowId};
use std::collections::HashMap;

#[derive(Default)]
struct Menus(HashMap<WindowId, WeakFocusHandle>);
impl Global for Menus {}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Menus::default());
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<Menus>().0.remove(&id);
    })
    .detach();
}
pub(crate) fn track(w: &Window, cx: &mut App) {
    if let Some(focus) = w.focused(cx) {
        cx.global_mut::<Menus>()
            .0
            .insert(w.window_handle().window_id(), focus.downgrade());
    }
}
pub(crate) fn clear(w: &Window, cx: &mut App) {
    cx.global_mut::<Menus>()
        .0
        .remove(&w.window_handle().window_id());
}
/// Hints in another window remain available while a menu is open here.
pub(crate) fn in_window(w: &Window, cx: &App) -> bool {
    cx.try_global::<Menus>()
        .and_then(|menus| menus.0.get(&w.window_handle().window_id()))
        .and_then(WeakFocusHandle::upgrade)
        .is_some()
}
