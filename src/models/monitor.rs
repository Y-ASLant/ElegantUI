//! Resource monitor tiles with proportional bars, curves and threshold colours.
use super::heat::Level;
use elegant_ui::{Palette, charts::TimePlot, design, theme};
use gpui_kit::{prelude::FluentBuilder as _, *};
/// The room between two tiles, and around them.
pub const TILE_GAP: f32 = 8.;
/// The least a tile takes.
const TILE_LEAST: f32 = 144.;
/// Where the tiles go in `width`: the rows in turn, each tile its index and
/// how many columns it takes; and how many columns there are. A tile takes
/// two when `wide` says so and there are two; the last of a row takes what
/// is left of it.
pub fn tile_rows(width: f32, wide: &[bool]) -> (usize, Vec<Vec<(usize, usize)>>) {
    let asked = |wide: bool| if wide { 2 } else { 1 };
    let units = wide.iter().map(|wide| asked(*wide)).sum::<usize>().max(1);
    let fit = ((width - TILE_GAP) / (TILE_LEAST + TILE_GAP)).floor();
    let columns = (fit.max(1.) as usize).min(units);
    let mut rows: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut left = 0;
    for (index, wide) in wide.iter().enumerate() {
        let span = asked(*wide).min(columns);
        if span > left {
            if let Some((_, last)) = rows.last_mut().and_then(|row| row.last_mut()) {
                *last += left;
            }
            rows.push(Vec::new());
            left = columns;
        }
        if let Some(row) = rows.last_mut() {
            row.push((index, span));
        }
        left -= span;
    }
    if let Some((_, last)) = rows.last_mut().and_then(|row| row.last_mut()) {
        *last += left;
    }
    (columns, rows)
}
pub fn pieces(text: &str) -> Vec<(String, bool)> {
    let chars = text.chars().collect::<Vec<_>>();
    let mut pieces: Vec<(String, bool)> = Vec::new();
    for (index, &c) in chars.iter().enumerate() {
        let digit = |at: Option<&char>| at.is_some_and(char::is_ascii_digit);
        if c.is_whitespace() {
            let next = chars.get(index + 1);
            match pieces.last_mut() {
                Some((piece, false))
                    if digit(index.checked_sub(1).map(|i| &chars[i])) && digit(next) =>
                {
                    piece.push(c)
                }
                Some((piece, true)) if next.is_some_and(|n| !n.is_whitespace()) && !digit(next) => {
                    piece.push(c)
                }
                _ => {}
            }
            continue;
        }
        let unit =
            !(c.is_ascii_digit() || matches!(c, '.' | ',' | ':' | '+' | '-' | '−' | '–' | '—'));
        match pieces.last_mut() {
            Some((piece, kind)) if *kind == unit => piece.push(c),
            _ => pieces.push((c.to_string(), unit)),
        }
    }
    pieces
}
#[derive(Clone, Copy)]
struct Face {
    figure: f32,
    unit: f32,
    display: bool,
}
/// The room between pieces of a value: before a unit, and before a figure
/// after one ("5 天 14 小时").
fn spacing(unit: bool) -> f32 {
    if unit { 2. } else { 4. }
}
fn value(text: &str, size: Face, color: Hsla, unit: Hsla) -> Div {
    let display = size.display.then(theme::display_font);
    div()
        .flex()
        .flex_none()
        .items_baseline()
        .whitespace_nowrap()
        .children(
            pieces(text)
                .into_iter()
                .enumerate()
                .map(|(index, (piece, is_unit))| {
                    let line = div()
                        .when(index > 0, |piece| piece.ml(px(spacing(is_unit))))
                        .text_size(theme::font(if is_unit { size.unit } else { size.figure }))
                        .font_weight(if is_unit {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_color(if is_unit { unit } else { color })
                        .when_some(display.clone().filter(|_| !is_unit), |piece, face| {
                            piece.font_family(face)
                        });
                    line.child(piece)
                }),
        )
}

/// The colour of a value at `level`: amber when high, red when critical,
/// none while normal.
fn level_color(level: Level, p: &Palette) -> Option<Hsla> {
    match level {
        Level::Normal => None,
        Level::High => Some(p.heat),
        Level::Critical => Some(p.danger),
    }
}
/// A bar of `height` px filled to the gauge's fraction; an empty dashed
/// slot where the value says why there is none.
fn bar(gauge: &Gauge, height: f32, p: &Palette) -> Div {
    if gauge.fraction.is_none() {
        return div()
            .flex_1()
            .min_w(px(28.))
            .h(px(height))
            .rounded(px(height / 2.))
            .border_1()
            .border_dashed()
            .border_color(p.stroke_strong);
    }
    div()
        .flex_1()
        .min_w(px(28.))
        .h(px(height))
        .rounded(px(height / 2.))
        .bg(p.stroke_strong)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(gauge.fraction.unwrap_or(0.) as f32))
                .rounded(px(height / 2.))
                .bg(level_color(gauge.level, p).unwrap_or(gauge.color)),
        )
}

pub struct Gauge {
    title: SharedString,
    label: String,
    color: Hsla,
    fraction: Option<f64>,
    level: Level,
    wide: bool,
    curve: Option<TimePlot>,
}
impl Gauge {
    pub fn new(title: impl Into<SharedString>, label: impl Into<String>, color: Hsla) -> Self {
        Self {
            title: title.into(),
            label: label.into(),
            color,
            fraction: None,
            level: Level::Normal,
            wide: false,
            curve: None,
        }
    }
    pub fn fraction(mut self, fraction: f64) -> Self {
        self.fraction = fraction.is_finite().then_some(fraction.clamp(0., 1.));
        self
    }
    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }
    pub fn curve(mut self, plot: TimePlot) -> Self {
        self.curve = Some(plot);
        self
    }
    fn tile(mut self, p: Palette, width: f32) -> Div {
        let tint = level_color(self.level, &p).unwrap_or(self.color);
        let curve = self.curve.take();
        let text = value(
            &self.label,
            Face {
                figure: if curve.is_some() { 23. } else { 18. },
                unit: 12.,
                display: true,
            },
            level_color(self.level, &p).unwrap_or(p.ink),
            p.muted,
        );
        let title = div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(theme::font(12.5))
            .min_w_0()
            .overflow_hidden()
            .child(div().size(px(6.)).flex_shrink_0().rounded_full().bg(tint))
            .child(self.title.clone());
        let frame = elegant_ui::layout::panel(p)
            .w(px(width))
            .flex()
            .flex_col()
            .justify_between()
            .h(px(72.))
            .py(px(9.))
            .px(px(12.));
        if let Some(plot) = curve {
            frame
                .child(
                    div()
                        .absolute()
                        .left(px(68.))
                        .right_0()
                        .bottom_0()
                        .h(px(44.))
                        .child(plot.grid(false).cursor(false)),
                )
                .child(title)
                .child(text)
        } else {
            frame
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .justify_between()
                        .child(title)
                        .child(text),
                )
                .child(div().flex().mb_1().child(bar(&self, 5., &p)))
        }
    }
}
/// Lays out every reading once. Width includes the outer gutters.
pub fn tiles(p: Palette, width: f32, gauges: Vec<Gauge>) -> Div {
    let (columns, rows) = tile_rows(width, &gauges.iter().map(|g| g.wide).collect::<Vec<_>>());
    let column = ((width - TILE_GAP * (columns + 1) as f32) / columns as f32).max(0.);
    let mut readings = gauges.into_iter();
    div()
        .w(px(width))
        .flex()
        .flex_col()
        .gap(px(TILE_GAP))
        .p(px(TILE_GAP))
        .children(rows.into_iter().map(|row| {
            div()
                .flex()
                .gap(px(TILE_GAP))
                .children(row.into_iter().filter_map(|(_, span)| {
                    readings
                        .next()
                        .map(|g| g.tile(p, column * span as f32 + TILE_GAP * (span - 1) as f32))
                }))
        }))
}
/// The five taskbar presentations. The host chooses the window or panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum StripStyle {
    #[default]
    Labels,
    Graphs,
    Curves,
    Capsules,
    Figures,
}
impl StripStyle {
    pub const ALL: [Self; 5] = [
        Self::Labels,
        Self::Graphs,
        Self::Curves,
        Self::Capsules,
        Self::Figures,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Labels => super::caption("标签", "Labels"),
            Self::Graphs => super::caption("条形", "Bars"),
            Self::Curves => super::caption("曲线", "Curves"),
            Self::Capsules => super::caption("胶囊", "Capsules"),
            Self::Figures => super::caption("数字", "Numbers"),
        }
    }
}
impl Gauge {
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    /// A device preview in the performance rail, 58 px tall with a 76 px graph.
    pub fn device(
        self,
        id: impl Into<ElementId>,
        selected: bool,
        p: Palette,
    ) -> gpui_kit::base::Button {
        let tone = level_color(self.level, &p).unwrap_or(self.color);
        gpui_kit::base::Button::new(id)
            .w_full()
            .h(px(58.))
            .gap(design::space::scaled(design::space::FIELD))
            .px(design::space::scaled(design::space::CONTROL))
            .justify_start()
            .rounded(design::radius::control())
            .selected(selected)
            .accessibility_label(self.title.clone())
            .map(|b| elegant_ui::widgets::row_highlight(b, p, selected, None))
            .focus_visible(move |s| s.shadow(design::elevation::keyboard_outline(p)))
            .child(
                div()
                    .w(px(76.))
                    .h(px(42.))
                    .border_1()
                    .border_color(tone.opacity(0.4))
                    .children(self.curve.map(|plot| plot.grid(false).cursor(false))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .items_start()
                    .gap_1()
                    .child(self.title)
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(self.label),
                    ),
            )
    }
}

pub fn matrix(p: Palette, gauges: Vec<Gauge>) -> Div {
    div()
        .px_3()
        .py(px(6.))
        .flex()
        .flex_col()
        .children(gauges.into_iter().map(|g| {
            let tone = level_color(g.level, &p).unwrap_or(g.color);
            div()
                .flex()
                .h(px(22.))
                .gap_2()
                .items_center()
                .child(if g.level == Level::Normal {
                    div().size(px(8.)).rounded_full().bg(tone)
                } else {
                    div()
                        .size_3()
                        .child(elegant_ui::icon("WarningIcon", tone).size(px(12.)))
                })
                .child(
                    div()
                        .w(px(80.))
                        .truncate()
                        .text_size(theme::font(12.5))
                        .child(g.title),
                )
                .child(div().flex_1())
                .child(value(
                    &g.label,
                    Face {
                        figure: 13.5,
                        unit: 11.,
                        display: false,
                    },
                    level_color(g.level, &p).unwrap_or(p.ink),
                    p.muted,
                ))
        }))
}
pub fn strip(p: Palette, style: StripStyle, gauges: Vec<Gauge>) -> Div {
    use elegant_ui::widgets;
    div()
        .h(px(48.))
        .flex()
        .items_center()
        .gap_2()
        .children(gauges.into_iter().map(|mut gauge| {
            let tone = level_color(gauge.level, &p).unwrap_or(gauge.color);
            let body = div()
                .flex()
                .items_center()
                .gap_1()
                .flex_shrink_0()
                .relative();
            let name = div()
                .text_size(theme::font(11.))
                .text_color(p.muted)
                .child(gauge.title.clone());
            let text = value(
                &gauge.label,
                Face {
                    figure: 14.,
                    unit: 11.,
                    display: true,
                },
                p.ink,
                p.muted,
            );
            let tip = format!("{}  {}", gauge.title, gauge.label);
            let id = SharedString::from(format!("metric-{}", gauge.title));
            let body = match style {
                StripStyle::Labels => body.flex_col().child(name).child(text),
                StripStyle::Figures => body
                    .child(div().size(px(6.)).rounded_full().bg(tone))
                    .child(text),
                StripStyle::Capsules => body
                    .px_2()
                    .h(px(25.))
                    .rounded_full()
                    .bg(tone.opacity(0.14))
                    .child(text),
                StripStyle::Graphs => body
                    .flex_col()
                    .child(text)
                    .child(div().flex().w(px(52.)).child(bar(&gauge, 4., &p))),
                StripStyle::Curves => body.flex_col().child(text).child(
                    div().w(px(56.)).h(px(16.)).children(
                        gauge
                            .curve
                            .take()
                            .map(|plot| plot.grid(false).cursor(false)),
                    ),
                ),
            };
            body.id(id)
                .tooltip(move |w, cx| widgets::tooltip(tip.clone(), w, cx))
        }))
}
/// A proportional composition with one button per non-empty section.
pub fn composition(
    parts: &[(SharedString, Hsla, f64)],
    selected: Option<usize>,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    use elegant_ui::widgets;
    let valid = |n: f64| if n.is_finite() && n > 0. { n } else { 0. };
    let total: f64 = parts.iter().map(|p| valid(p.2)).sum();
    let pick = std::rc::Rc::new(pick);
    div()
        .flex()
        .h(px(24.))
        .rounded(design::radius::control())
        .overflow_hidden()
        .children(
            parts
                .iter()
                .enumerate()
                .filter(|(_, part)| valid(part.2) > 0.)
                .map(|(i, (label, color, n))| {
                    let pick = pick.clone();
                    let percent = n / total;
                    let text = format!("{label}  {:.1}%", percent * 100.);
                    gpui_kit::base::Button::new(("part", i))
                        .w(relative(percent as f32))
                        .h_full()
                        .bg(color.opacity(if selected == Some(i) { 1. } else { 0.6 }))
                        .hover({
                            let color = *color;
                            move |s| s.bg(color)
                        })
                        .accessibility_label(text.clone())
                        .tooltip(move |w, cx| widgets::tooltip(text.clone(), w, cx))
                        .on_click(move |_, w, cx| pick(i, w, cx))
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::tile_rows;
    #[test]
    fn tiles_fill_every_row() {
        let six = [false; 6];
        // Two columns at the usual width, one where only one fits.
        let (columns, rows) = tile_rows(336., &six);
        assert_eq!((columns, rows.len()), (2, 3));
        assert_eq!(tile_rows(172., &six).1.len(), 6);
        // The last of a row takes what is left of it.
        assert_eq!(
            tile_rows(500., &[false; 4]).1,
            [vec![(0, 1), (1, 1), (2, 1)], vec![(3, 3)]]
        );
        assert_eq!(
            tile_rows(336., &[false, true, false]).1,
            [vec![(0, 2)], vec![(1, 2)], vec![(2, 2)]]
        );
        // One asked to be wide takes the one column there is.
        assert_eq!(tile_rows(172., &[true]).1, [vec![(0, 1)]]);
        // No more columns than tiles.
        assert_eq!(tile_rows(1000., &[false, false]).0, 2);
        assert!(tile_rows(336., &[]).1.is_empty());
        for width in 164..=1000 {
            let wide = [false, true, false, false, true, false, true];
            let (columns, rows) = tile_rows(width as f32, &wide);
            for row in &rows {
                assert_eq!(row.iter().map(|(_, span)| span).sum::<usize>(), columns);
            }
            assert_eq!(rows.iter().flatten().count(), wide.len());
        }
    }
}
