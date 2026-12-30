//! Desktop monitor preview backgrounds and edge snapping.
use gpui_kit::*;
/// What is behind the monitor on the stage: a dark, a pale and a white
/// desktop, on which a background that lets through can be judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    Night,
    Day,
    White,
}

impl Backdrop {
    pub const ALL: [Self; 3] = [Self::Night, Self::Day, Self::White];

    pub fn key(self) -> &'static str {
        match self {
            Self::Night => "night",
            Self::Day => "day",
            Self::White => "white",
        }
    }

    /// The sky's colours from the top down, then the far and the near hill:
    /// a desktop's, the same in either theme.
    fn colors(self) -> [Hsla; 4] {
        let rgb = |value: u32| Hsla::from(gpui_kit::gpui::rgb(value));
        match self {
            Self::Night => [rgb(0x1D2939), rgb(0x24344A), rgb(0x2C3D54), rgb(0x182232)],
            Self::Day => [rgb(0xD5E1ED), rgb(0xC3D3E3), rgb(0xB1C4D8), rgb(0xDDE7F0)],
            Self::White => [rgb(0xFFFFFF), rgb(0xFFFFFF), rgb(0xF4F5F7), rgb(0xEDEFF2)],
        }
    }
}

/// The desktop behind a monitor: a sky and two hills, filling what holds it,
/// its right corners as round as `corner`.
pub fn backdrop(kind: Backdrop, corner: Pixels) -> impl IntoElement {
    wallpaper(kind, corner, px(0.))
}

/// Standalone wallpaper cards round both sides, unlike the docked editor.
pub fn wallpaper(kind: Backdrop, corner: Pixels, left: Pixels) -> impl IntoElement {
    let [top, bottom, far, near] = kind.colors();
    // Heights from the top, in parts of the box, at even steps across it.
    const FAR: [f32; 6] = [0.62, 0.44, 0.58, 0.36, 0.5, 0.42];
    const NEAR: [f32; 6] = [0.86, 0.78, 0.7, 0.8, 0.88, 0.76];
    div()
        .absolute()
        .inset_0()
        .rounded_r(corner)
        .rounded_l(left)
        .bg(linear_gradient(
            180.,
            linear_color_stop(top, 0.),
            linear_color_stop(bottom, 1.),
        ))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    for (ridge, color) in [(FAR, far), (NEAR, near)] {
                        let mut path = PathBuilder::fill();
                        path.move_to(bounds.bottom_left() - point(px(0.), left));
                        for (at, height) in ridge.iter().enumerate() {
                            let across = at as f32 / (ridge.len() - 1) as f32;
                            path.line_to(
                                bounds.origin
                                    + point(
                                        bounds.size.width * across,
                                        bounds.size.height * *height,
                                    ),
                            );
                        }
                        let end = bounds.bottom_right();
                        path.line_to(end - point(px(0.), corner));
                        path.curve_to(end - point(corner, px(0.)), end);
                        let start = bounds.bottom_left();
                        path.line_to(start + point(left, px(0.)));
                        if left > px(0.) {
                            path.curve_to(start - point(px(0.), left), start);
                        }
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, color);
                        }
                    }
                },
            )
            .size_full(),
        )
}
use super::monitor::{self, Gauge, StripStyle};
use elegant_ui::{Surface, layout};
/// The preview and controls use the host's gauge list and keep changes in its model.
#[derive(Default)]
pub struct Editor {
    style: usize,
    preset: usize,
    offset: f32,
    drag_origin: Option<f32>,
}
fn snapped_offset(wanted: f32) -> f32 {
    (wanted / 4.).round().clamp(-40., 40.) * 4.
}

impl Editor {
    pub fn style(&self) -> StripStyle {
        StripStyle::ALL[self.style]
    }
    pub fn offset(&self) -> f32 {
        self.offset
    }
    pub fn background(&self) -> Backdrop {
        Backdrop::ALL[self.preset]
    }
    pub fn view<T: 'static>(
        &self,
        ui: &Surface<T>,
        gauges: Vec<Gauge>,
        update: fn(&mut T) -> &mut Editor,
        win: &mut Window,
        cx: &mut Context<Surface<T>>,
    ) -> Div {
        let p = ui.palette();
        let s = self;
        let owner = cx.weak_entity();
        let drag = elegant_ui::gesture::grip("offset", win, cx, move |event, _, cx| {
            let _ = owner.update(cx, |ui, cx| {
                use elegant_ui::gesture::Phase;
                let editor = update(ui.model_mut());
                let offset = match event.phase() {
                    Phase::Start => {
                        editor.drag_origin = Some(editor.offset);
                        return;
                    }
                    Phase::Cancel => editor.drag_origin.take().unwrap_or(editor.offset),
                    Phase::Move | Phase::End => {
                        let Some(origin) = editor.drag_origin else {
                            return;
                        };
                        if event.phase() == Phase::End {
                            editor.drag_origin = None;
                        }
                        snapped_offset(origin + f32::from(event.delta().x))
                    }
                };
                if editor.offset != offset {
                    editor.offset = offset;
                    cx.notify();
                }
            });
        })
        .cursor(CursorStyle::ResizeLeftRight);
        let style = self.style();
        let stage = div()
            .h(px(172.))
            .relative()
            .flex()
            .justify_center()
            .items_end()
            .overflow_hidden()
            .child(backdrop(Backdrop::ALL[s.preset], px(8.)))
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .w_full()
                    .h(px(48.))
                    .bg(p.background.opacity(0.7)),
            )
            .child(
                div()
                    .relative()
                    .left(px(s.offset))
                    .child(monitor::strip(p, style, gauges)),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(48.))
                    .child(drag),
            );
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(stage)
            .child(layout::setting(
                p,
                "ThemeIcon",
                super::caption("背景", "Background"),
                super::caption(
                    "比较不同桌面上的可读性",
                    "Compare readability on different desktops",
                ),
                ui.select(
                    "skin",
                    super::caption("背景", "Background"),
                    vec![
                        super::caption("夜间", "Night").into(),
                        super::caption("日间", "Day").into(),
                        super::caption("白色", "White").into(),
                    ],
                    Some(s.preset),
                    false,
                    move |ui, i, _, _| update(ui.model_mut()).preset = i,
                    cx,
                ),
            ))
            .child(layout::setting(
                p,
                "GaugeIcon",
                super::caption("显示样式", "Display style"),
                format!(
                    "{} · {:.0} px",
                    super::caption(
                        "拖动上方条带可调整偏移",
                        "Drag the strip above to adjust the offset"
                    ),
                    self.offset
                ),
                ui.select(
                    "strip",
                    super::caption("样式", "Style"),
                    StripStyle::ALL.map(|s| s.label().to_string()).to_vec(),
                    Some(s.style),
                    false,
                    move |ui, i, _, _| update(ui.model_mut()).style = i,
                    cx,
                ),
            ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn horizontal_drag_snaps_and_stays_inside_limit() {
        for (input, expected) in [
            (1.9, 0.),
            (2.1, 4.),
            (-7., -8.),
            (-191., -160.),
            (186., 160.),
        ] {
            assert_eq!(super::snapped_offset(input), expected);
        }
    }
}
