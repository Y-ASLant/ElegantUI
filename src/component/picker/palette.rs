//! Presentation for the two panels of GPUI Kit's controlled color picker.
use super::*;
use crate::theme;
use design::{radius, space};
use gpui_kit::component::{ActiveTheme as _, slider::Slider as ChannelSlider, theme as colors};

const SCALES: [usize; 11] = [950, 900, 800, 700, 600, 500, 400, 300, 200, 100, 50];
const RAMPS: [fn(usize) -> Hsla; 9] = [
    colors::stone,
    colors::red,
    colors::orange,
    colors::yellow,
    colors::green,
    colors::cyan,
    colors::blue,
    colors::purple,
    colors::pink,
];

pub(super) fn panel(
    state: &Entity<ColorPickerState>,
    featured: Option<Vec<Hsla>>,
    w: &mut Window,
    cx: &mut App,
) -> Div {
    state.update(cx, |s, cx| s.sync_pending_value(w, cx));
    let picker = state.read(cx);
    let p = Palette::current(cx);
    let hsla_tab = picker.active_tab() != 0;
    let preview = picker.displayed_color();
    let tabs = state.clone();
    let mode = Segments::new("color-mode")
        .full_width(true)
        .item(Segment::new("palette", labels().color_palette))
        .item(Segment::new("hsla", "HSLA"))
        .selected(if hsla_tab { "hsla" } else { "palette" })
        .on_change(move |key, w, cx| {
            tabs.update(cx, |s, cx| {
                s.clear_preview(w, cx);
                s.set_active_tab(usize::from(key == "hsla"), cx);
            });
        });
    let body = if hsla_tab {
        channels(picker, p)
    } else {
        let featured = featured.unwrap_or_else(|| {
            let t = cx.theme();
            vec![
                t.red,
                t.red_light,
                t.blue,
                t.blue_light,
                t.green,
                t.green_light,
                t.yellow,
                t.yellow_light,
                t.cyan,
                t.cyan_light,
                t.magenta,
                t.magenta_light,
            ]
        });
        palette(state, picker.value(), &featured, p)
    };
    div()
        .debug_selector(|| "color-panel".into())
        .flex()
        .flex_col()
        .gap(space::scaled(space::CONTROL))
        .child(mode)
        .child(body)
        .child(
            div()
                .flex()
                .items_center()
                .gap(space::scaled(space::RELATED))
                .child(
                    div()
                        .size(px(20.))
                        .flex_shrink_0()
                        .rounded(radius::inset())
                        .bg(preview.unwrap_or(p.control_face))
                        .border_1()
                        .border_color(p.stroke_strong),
                )
                .child(
                    div().flex_1().min_w_0().child(
                        TextField::new(picker.hex_input())
                            .label("HEX")
                            .placeholder("#RRGGBB")
                            .small(),
                    ),
                ),
        )
}

fn palette(
    state: &Entity<ColorPickerState>,
    value: Option<Hsla>,
    featured: &[Hsla],
    p: Palette,
) -> Div {
    let gap = space::scaled(space::COMPACT);
    let row = |group: &'static str, index: usize, colors: &[Hsla]| {
        div()
            .id((group, index))
            .flex()
            .gap(gap)
            .children(colors.iter().enumerate().map(|(column, &color)| {
                let hover = state.clone();
                let commit = state.clone();
                let selected = value == Some(color);
                base::ColorSwatch::new(("swatch", column), color)
                    .debug_selector(move || format!("color-{group}-{index}-{column}"))
                    .selected(selected)
                    .flex_1()
                    .min_w_0()
                    .when(colors.len() < 6, |s| s.max_w(px(40.)))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(color)
                    .rounded(radius::inset())
                    .border_1()
                    .border_color(p.stroke)
                    .hover(move |s| s.border_color(p.ink))
                    .active(move |s| s.border_color(p.ink).bg(color.darken(0.1)))
                    .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                    .when(selected, |s| {
                        s.child(
                            crate::icon("CheckIcon", theme::legible_ink(color, p.ink))
                                .size(design::glyph::SMALL),
                        )
                    })
                    .on_hover(move |color, entered, w, cx| {
                        if entered {
                            hover.update(cx, |s, cx| s.preview_color(color, w, cx));
                        }
                    })
                    .on_click(move |color, _, w, cx| {
                        commit.update(cx, |s, cx| s.select_color(color, w, cx));
                    })
            }))
    };
    // Give the twelve featured colors and the eleven shades separate grids.
    // Flex sizing absorbs fractional DPI rounding without wrapping the last cell.
    div()
        .flex()
        .flex_col()
        .gap(gap)
        .when(!featured.is_empty(), |d| {
            d.children(
                featured
                    .chunks(12)
                    .enumerate()
                    .map(|(i, items)| row("featured", i, items)),
            )
            .child(div().my(gap).h(space::HAIRLINE).bg(p.stroke))
        })
        .children(
            RAMPS
                .iter()
                .enumerate()
                .map(|(i, ramp)| row("shade", i, &SCALES.map(ramp))),
        )
}

fn channels(picker: &ColorPickerState, p: Palette) -> Div {
    let color = picker.displayed_color().unwrap_or_else(black);
    let sliders = picker.sliders();
    let l = labels();
    let row = |id: &'static str,
               name: &'static str,
               slider: &Entity<SliderState>,
               value: f32,
               stops: &[Hsla]| {
        let track = div()
            .absolute()
            .w_full()
            .h(px(8.))
            .flex()
            .rounded_full()
            .overflow_hidden()
            .children(stops.windows(2).map(|pair| {
                div().flex_1().h_full().bg(linear_gradient(
                    90.,
                    linear_color_stop(pair[0], 0.),
                    linear_color_stop(pair[1], 1.),
                ))
            }));
        div()
            .flex()
            .items_center()
            .gap(space::scaled(space::RELATED))
            .text_size(design::typography::caption())
            .text_color(p.muted)
            .child(div().w(design::enlarged(px(64.))).child(name))
            .child(
                div()
                    .debug_selector(move || id.into())
                    .relative()
                    .flex_1()
                    .flex()
                    .items_center()
                    .h(height(ControlSize::Medium))
                    .child(track)
                    .child(
                        ChannelSlider::new(slider)
                            .accessibility_label(name)
                            .flex_1()
                            .text_color(p.ink)
                            .bg(transparent_black()),
                    ),
            )
            .child(
                div()
                    .w(design::enlarged(px(28.)))
                    .text_right()
                    .child(format!("{value:.0}")),
            )
    };
    let hue = [0, 1, 2, 3, 4, 5, 6].map(|i| hsla(i as f32 / 6., 1., 0.5, 1.));
    let saturation = [0., 1.].map(|s| hsla(color.h, s, color.l, 1.));
    let lightness = [0., 0.5, 1.].map(|l| hsla(color.h, color.s, l, 1.));
    let alpha = [0., 1.].map(|a| Hsla { a, ..color });
    div()
        .debug_selector(|| "color-channels".into())
        .flex()
        .flex_col()
        .gap(space::scaled(space::COMPACT))
        .child(row("color-hue", l.hue, sliders.hue(), color.h * 360., &hue))
        .child(row(
            "color-saturation",
            l.saturation,
            sliders.saturation(),
            color.s * 100.,
            &saturation,
        ))
        .child(row(
            "color-lightness",
            l.lightness,
            sliders.lightness(),
            color.l * 100.,
            &lightness,
        ))
        .child(row(
            "color-alpha",
            l.alpha,
            sliders.alpha(),
            color.a * 100.,
            &alpha,
        ))
}
