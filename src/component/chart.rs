//! Categorical plots share a small facade. GPUI Kit owns axis layout,
//! pointer picking, hover tooltips, path caches and entrance animation.
use super::*;
use crate::i18n::labels;
use crate::theme;
use gpui_kit::component::chart as kit;
pub use gpui_kit::component::plot::shape::SankeyLink;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChartKind {
    #[default]
    Bar,
    Line,
    Area,
    Pie,
    Radar,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Candle {
    pub label: SharedString,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}
impl Candle {
    pub fn new(label: impl Into<SharedString>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            label: label.into(),
            open,
            high,
            low,
            close,
        }
    }
    fn valid(&self) -> bool {
        [self.open, self.high, self.low, self.close]
            .iter()
            .all(|v| v.is_finite())
            && self.high >= self.open.max(self.close)
            && self.low <= self.open.min(self.close)
    }
}
enum Data {
    Values(Vec<(SharedString, f64)>),
    Candles(Vec<Candle>),
    Flow(Vec<SharedString>, Vec<SankeyLink>),
}

#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    data: Data,
    kind: ChartKind,
    label: SharedString,
    color: Option<Hsla>,
    interactive: bool,
    animate: bool,
    unit: SharedString,
    legend: bool,
}
impl Chart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            data: Data::Values(vec![]),
            kind: ChartKind::Bar,
            label: labels().chart.into(),
            color: None,
            interactive: true,
            animate: true,
            unit: SharedString::default(),
            legend: false,
        }
    }
    pub fn data<K: Into<SharedString>>(
        mut self,
        values: impl IntoIterator<Item = (K, f64)>,
    ) -> Self {
        self.data = Data::Values(
            values
                .into_iter()
                .filter(|(_, v)| v.is_finite())
                .map(|(s, v)| (s.into(), v))
                .collect(),
        );
        self
    }
    /// Choose a representation for categorical data.
    pub fn variant(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn candlesticks(
        id: impl Into<ElementId>,
        values: impl IntoIterator<Item = Candle>,
    ) -> Self {
        Self {
            data: Data::Candles(values.into_iter().filter(Candle::valid).collect()),
            ..Self::new(id)
        }
    }
    pub fn sankey(
        id: impl Into<ElementId>,
        nodes: impl IntoIterator<Item = impl Into<SharedString>>,
        links: impl IntoIterator<Item = SankeyLink>,
    ) -> Self {
        let nodes: Vec<_> = nodes.into_iter().map(Into::into).collect();
        let links = links
            .into_iter()
            .filter(|l| {
                l.source < nodes.len()
                    && l.target < nodes.len()
                    && l.source != l.target
                    && l.value.is_finite()
                    && l.value > 0.
            })
            .collect();
        Self {
            data: Data::Flow(nodes, links),
            ..Self::new(id)
        }
    }
    pub fn label(mut self, name: impl Into<SharedString>) -> Self {
        self.label = name.into();
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    /// Include a measurement unit in the accessible chart name and value legend.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Show a wrapping, text-labelled key below a categorical chart.
    pub fn legend(mut self, visible: bool) -> Self {
        self.legend = visible;
        self
    }
    pub fn interactive(mut self, value: bool) -> Self {
        self.interactive = value;
        self
    }
    pub fn animate(mut self, value: bool) -> Self {
        self.animate = value;
        self
    }
}
impl RenderOnce for Chart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let accent = self.color.unwrap_or(p.accent);
        let colors = [accent, p.memory, p.network, p.io, p.gpu, p.npu];
        let appear = self.animate && crate::motion::Preferences::charts_enabled(cx);
        let label = if self.unit.is_empty() {
            self.label
        } else {
            format!("{} ({})", self.label, self.unit).into()
        };
        let legend = if let Data::Values(values) = &self.data
            && self.legend
            && !values.is_empty()
            && (self.kind != ChartKind::Radar || values.len() >= 3)
        {
            let pie = self.kind == ChartKind::Pie;
            let mut rows = values
                .iter()
                .enumerate()
                .filter(|(_, (_, v))| !pie || *v > 0.)
                .peekable();
            rows.peek().is_some().then(|| {
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .items_center()
                    .gap_x(crate::design::space::scaled(crate::design::space::CONTROL))
                    .gap_y(crate::design::space::scaled(crate::design::space::TIGHT))
                    .text_size(crate::design::typography::caption())
                    .text_color(p.ink)
                    .font_features(theme::tabular())
                    .children(rows.map(|(i, (key, value))| {
                        div()
                            .flex()
                            .items_center()
                            .min_w_0()
                            .gap(crate::design::space::scaled(crate::design::space::COMPACT))
                            .when(pie, |d| {
                                d.child(
                                    div()
                                        .size(crate::design::space::RELATED)
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(colors[i % colors.len()]),
                                )
                            })
                            .child(div().min_w_0().truncate().child(key.clone()))
                            .child(format!("{value}{}", self.unit))
                    }))
            })
        } else {
            None
        };
        let empty = || {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.muted)
                .child(labels().no_data)
                .into_any_element()
        };
        macro_rules! plot {
            ($chart:expr) => {
                $chart
                    .id(self.id)
                    .accessibility_label(label)
                    .interactive(self.interactive)
                    .appear(appear)
                    .appear_key(self.kind)
                    .into_any_element()
            };
        }
        let plot = match self.data {
            Data::Candles(data) if !data.is_empty() => plot!(
                kit::CandlestickChart::new(data)
                    .x(|v| v.label.clone())
                    .open(|v| v.open)
                    .high(|v| v.high)
                    .low(|v| v.low)
                    .close(|v| v.close)
                    .bullish(p.network)
                    .bearish(p.danger)
                    .grid(true)
            ),
            Data::Flow(nodes, links) if !links.is_empty() => plot!(
                kit::SankeyChart::new(nodes.into_iter().enumerate(), links)
                    .node_label(|(_, s)| s.clone())
                    .node_color(move |(i, _)| colors[*i % colors.len()])
                    .node_corner_radius(crate::design::radius::inset())
            ),
            Data::Values(data) if !data.is_empty() => match self.kind {
                ChartKind::Bar => plot!(
                    kit::BarChart::new(data)
                        .band(|v| v.0.clone())
                        .value(|v| v.1)
                        .fill(move |_, _, _, _| accent)
                        .corner_radii(crate::design::radius::inset())
                        .grid(true)
                ),
                ChartKind::Line => plot!(
                    kit::LineChart::new(data)
                        .x(|v| v.0.clone())
                        .y(|v| v.1)
                        .stroke(accent)
                        .linear()
                        .dot()
                        .grid(true)
                ),
                ChartKind::Area => plot!(
                    kit::AreaChart::new(data)
                        .x(|v| v.0.clone())
                        .y(|v| v.1)
                        .stroke(accent)
                        .fill(linear_gradient(
                            180.,
                            linear_color_stop(accent.opacity(0.3), 0.),
                            linear_color_stop(accent.opacity(0.), 1.)
                        ))
                        .grid(true)
                ),
                ChartKind::Pie => {
                    let peak = data.iter().map(|v| v.1).fold(0., f64::max);
                    if peak == 0. {
                        return empty();
                    }
                    plot!(
                        kit::PieChart::new(data.into_iter().enumerate().filter(|(_, v)| v.1 > 0.))
                            .value(move |(_, v)| (v.1 / peak) as f32)
                            .tooltip_name(|(_, v)| v.0.clone())
                            .tooltip_value(move |(_, v), _, percent| format!(
                                "{}{} · {percent:.1}%",
                                v.1, self.unit
                            )
                            .into())
                            .inner_radius_ratio(0.52)
                            .pad_angle(0.025)
                            .color(move |(i, _)| colors[*i % colors.len()])
                    )
                }
                ChartKind::Radar if data.len() >= 3 => plot!(
                    kit::RadarChart::new(data)
                        .value(|v| v.1.max(0.))
                        .label(|v| v.0.clone())
                        .dot()
                        .stroke(accent)
                        .fill(accent.opacity(0.14))
                        .grid(true)
                ),
                ChartKind::Radar => empty(),
            },
            _ => empty(),
        };
        if let Some(legend) = legend {
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(crate::design::space::scaled(crate::design::space::COMPACT))
                .child(div().flex_1().min_h_0().child(plot))
                .child(legend)
                .into_any_element()
        } else {
            plot
        }
    }
}
