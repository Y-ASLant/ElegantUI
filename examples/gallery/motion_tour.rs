//! Native Gallery smoke run for developers. Only built with ui-tests.
//! Never moves the system pointer, hits an OS control or launches a demo action.
use super::{ENTRIES, View, open};
use gpui_kit::{
    App, Bounds, Div, Entity, Global, ParentElement, Pixels, Point, Stateful, Styled, Window,
    canvas, point, px,
};
use std::{cell::Cell, rc::Rc, time::Duration};

type PreviewSample = (&'static str, Bounds<Pixels>);

#[derive(Default, Clone)]
struct Meter {
    preview: Rc<Cell<Option<PreviewSample>>>,
    frames: Rc<Cell<usize>>,
}
impl Global for Meter {}

pub(super) fn measure(preview: Stateful<Div>, id: &'static str, cx: &App) -> Stateful<Div> {
    let Some(meter) = cx.try_global::<Meter>().cloned() else {
        return preview;
    };
    preview.relative().child(
        canvas(
            |_, _, _| {},
            move |bounds, _, _, _| {
                meter.preview.set(Some((id, bounds)));
                meter.frames.set(meter.frames.get() + 1);
            },
        )
        .absolute()
        .inset_0(),
    )
}

pub(super) fn start(view: &Entity<View>, w: &mut Window, cx: &mut App) {
    let meter = Meter::default();
    cx.set_global(meter.clone());
    elegant_ui::set_reduce_motion(false, cx);
    let view = view.downgrade();
    w.spawn(cx, async move |cx| {
        let timer = cx.background_executor().clone();
        let mut verified = 0;
        for entry in ENTRIES {
            meter.preview.set(None);
            meter.frames.set(0);
            if cx
                .update(|w, cx| {
                    w.simulate_mouse_move(point(px(204.), px(180.)), cx);
                    let _ = view.update(cx, |ui, cx| open(ui, entry, w, cx));
                })
                .is_err()
            {
                return;
            }
            let opened = timer.now();
            timer.timer(Duration::from_millis(330)).await;
            // Compositor callbacks may pause while the desktop is busy.
            // Keep the original observation interval and report late paints.
            // Never force an extra draw to satisfy the two-frame check.
            if meter.frames.get() < 2 {
                while meter.frames.get() < 2
                    && timer.now().duration_since(opened) < Duration::from_secs(2)
                {
                    timer.timer(Duration::from_millis(30)).await;
                }
                eprintln!(
                    "LATE {} elapsed={:?} frames={}",
                    entry.id,
                    timer.now().duration_since(opened),
                    meter.frames.get()
                );
            }
            let Some((id, area)) = meter.preview.get() else {
                println!("MISS {} did not paint", entry.id);
                continue;
            };
            if id != entry.id || area.size.height < px(200.) || meter.frames.get() < 2 {
                println!("MISS {} frames={} id={id}", entry.id, meter.frames.get());
                continue;
            }
            let entrance = meter.frames.get();
            if cx
                .update(|w, cx| w.simulate_mouse_move(target(id, area), cx))
                .is_err()
            {
                return;
            }
            timer.timer(Duration::from_millis(180)).await;
            println!(
                "PAINT {id} entrance={entrance} hover={}",
                meter.frames.get() - entrance
            );
            verified += 1;
        }
        println!("TOUR {verified}/{}", ENTRIES.len());
        if verified != ENTRIES.len() {
            std::process::exit(1);
        }
        let _ = cx.update(|w, _| w.remove_window());
    })
    .detach();
}

// Test window coordinates in logical pixels, relative to the measured preview.
pub(super) fn target(id: &str, area: Bounds<Pixels>) -> Point<Pixels> {
    let (x, y) = match id {
        "breadcrumb" | "live_region" | "link" | "speech_input" => (-32, 0),
        "group_box" => (102, 15),
        "description_list" => (136, 21),
        "separator" | "marker" => (0, 14),
        "message" => (124, 0),
        "message_scroller" => (156, 0),
        "status_bar" => (160, 0),
        "shimmer_text" => (34, 0),
        "plot_primitives" => (135, 0),
        "side_sheet" => (29, 0),
        "transfer_list" => (-184, -40),
        "property_grid" => (0, -32),
        "event_timeline" => (0, -26),
        "number_input" => (84, -5),
        "button" => (-25, 0),
        "otp_input" => (-24, -12),
        "vertical_slider" => (-56, -24),
        "sync_switch" => (-16, 0),
        "progress_circle" => (34, 0),
        "segments" => (44, 0),
        "search_field" | "input_event" => (0, -14),
        "text_view" => (98, 30),
        "chart" => (36, 94),
        "carousel" => (48, 83),
        "accordion" => (0, -19),
        "avatar" => (-38, 0),
        "pagination" => (-39, -12),
        "dropdown_button" => (40, 0),
        "time_field" => (52, 0),
        "empty_state" => (0, 27),
        "skeleton" => (0, 22),
        "side_menu" => (-96, -36),
        "resizable" => (-136, 0),
        "tree_view" => (-70, -36),
        "list_view" => (0, -36),
        "virtual_list" => (195, -93),
        "checkbox" => (-65, 0),
        "radio" => (-12, 0),
        "slider" => (-44, 0),
        "form" => (173, 30),
        "label" => (-108, 0),
        "badge" => (-44, 0),
        "progress" => (163, 7),
        "icon_buttons" => (20, 0),
        "setting" => (175, 0),
        "table" => (-80, -60),
        "tones" => (-89, 0),
        "small" => (-42, 0),
        "disabled" | "overridden" | "relisted" => (-42, 0),
        "toggle" | "mica" | "theme_accent" => (17, 0),
        "secret" => (87, 0),
        "locate" => (146, 0),
        "reorder" => (-90, -34),
        "wrap_order" => (-93, -17),
        "scroll_thumb" | "elastic" => (95, -35),
        "change_range" => (0, -14),
        "history_map" => (12, -12),
        "alert" => (168, 0),
        "tag" => (-52, 0),
        "stepper" => (43, -7),
        "color" => (-31, 0),
        "keyed" => (-25, 0),
        "divider" => (80, 0),
        "resize" => (-190, -80),
        "tree" | "groups" => (-289, -48),
        "heat_cells" => (-151, -80),
        "pinned" => (-51, -3),
        "legend" => (30, 36),
        "hatching" => (-40, 0),
        "rescale" | "zoom" | "clock" => (0, 35),
        "timeline" => (0, 34),
        "rate" | "watch" => (31, 0),
        "side_nav" => (0, 20),
        "toolbar" => (-36, 0),
        "device" => (0, 29),
        "threshold_editor" => (36, 0),
        "composition" => (85, 13),
        "units" | "format" | "average" | "order_hold" => (0, 13),
        "report" => (0, 41),
        "sizes" => (23, 0),
        "dense" => (0, 95),
        _ => (0, 0),
    };
    area.center() + point(px(x as f32), px(y as f32))
}
