pub fn segments(points: &[(f64, Option<f64>)]) -> Vec<Vec<(f64, f64)>> {
    let mut runs = Vec::new();
    let mut run = Vec::new();
    for &(at, value) in points {
        if let Some(value) = value.filter(|v| v.is_finite() && at.is_finite()) {
            run.push((at, value));
        } else if !run.is_empty() {
            runs.push(std::mem::take(&mut run));
        }
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}
pub fn curve_at(points: &[(f64, Option<f64>)], at: f64) -> Option<f64> {
    let known = |index: usize| {
        points
            .get(index)
            .and_then(|p| p.1.filter(|v| v.is_finite()).map(|v| (p.0, v)))
    };
    let right = points.partition_point(|p| p.0 < at);
    if right == 0 || right >= points.len() || points[right].0 == at {
        return known(right).filter(|p| p.0 == at).map(|p| p.1);
    }
    let (before, after) = (known(right - 1)?, known(right)?);
    // Tangents depend only on neighbouring slopes, so four points reproduce the run's.
    let middle = Slope::between(before, after);
    let left = right
        .checked_sub(2)
        .and_then(known)
        .map_or(middle.value, |p| Slope::between(p, before).tangent(middle));
    let right = known(right + 1).map_or(middle.value, |p| middle.tangent(Slope::between(after, p)));
    let span = middle.span;
    let t = ((at - before.0) / span).clamp(0., 1.);
    let (t2, t3) = (t * t, t * t * t);
    Some(
        (2. * t3 - 3. * t2 + 1.) * before.1
            + (t3 - 2. * t2 + t) * span * left
            + (-2. * t3 + 3. * t2) * after.1
            + (t3 - t2) * span * right,
    )
}

#[derive(Clone, Copy)]
struct Slope {
    span: f64,
    value: f64,
}

impl Slope {
    fn between(a: (f64, f64), b: (f64, f64)) -> Self {
        let span = (b.0 - a.0).max(f64::EPSILON);
        Self {
            span,
            value: (b.1 - a.1) / span,
        }
    }

    fn tangent(self, next: Self) -> f64 {
        if self.value * next.value > 0. {
            let left = 2. * next.span + self.span;
            let right = next.span + 2. * self.span;
            (left + right) / (left / self.value + right / next.value)
        } else {
            0.
        }
    }
}

/// Both Hermite tangents per segment. The next slope suffices to finish
/// the current segment, including on a long, unevenly sampled curve.
fn curve_tangents(points: &[(f64, f64)]) -> impl Iterator<Item = (f64, f64)> {
    let mut slopes = points
        .windows(2)
        .map(|p| Slope::between(p[0], p[1]))
        .peekable();
    let mut previous = None;
    std::iter::from_fn(move || {
        let slope = slopes.next()?;
        let left = previous.unwrap_or(slope.value);
        let right = slopes
            .peek()
            .map_or(slope.value, |&next| slope.tangent(next));
        previous = Some(right);
        Some((left, right))
    })
}

pub fn smooth_run(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let subdivisions = 12;
    let mut geometry = Vec::with_capacity((points.len() - 1) * subdivisions + 1);
    for (index, (left, right)) in curve_tangents(points).enumerate() {
        let (x, y) = points[index];
        let (end_x, end_y) = points[index + 1];
        let span = end_x - x;
        for step in 0..subdivisions {
            let t = step as f64 / subdivisions as f64;
            let t2 = t * t;
            let t3 = t2 * t;
            let value = (2. * t3 - 3. * t2 + 1.) * y
                + (t3 - 2. * t2 + t) * span * left
                + (-2. * t3 + 3. * t2) * end_y
                + (t3 - t2) * span * right;
            geometry.push((x + span * t, value.clamp(y.min(end_y), y.max(end_y))));
        }
    }
    geometry.push(*points.last().unwrap());
    geometry
}

pub fn nice_max(value: f64) -> f64 {
    if !value.is_finite() || value <= 0. {
        return 1.;
    }
    let unit = 10f64.powf(value.log10().floor());
    (value / unit).ceil() * unit
}
#[cfg(test)]
mod tests {
    use super::{segments, smooth_run};
    #[test]
    fn an_exact_sample_after_a_gap_is_readable() {
        let samples = [(0., None), (1., Some(5.)), (2., Some(7.))];
        assert_eq!(super::curve_at(&samples, 1.), Some(5.));
        assert_eq!(super::curve_at(&samples, 0.5), None);
    }
    #[test]
    fn smoothing_preserves_peaks_and_uneven_sample_times() {
        let points = [
            (0., 0.),
            (3., 15.),
            (10., 100.),
            (37., 20.),
            (40., 20.),
            (100., 80.),
        ];
        let readings = points.map(|(at, value)| (at, Some(value)));
        let curve = smooth_run(&points);
        for point in points {
            assert!(curve.contains(&point));
        }
        for (at, value) in curve {
            assert!((super::curve_at(&readings, at).unwrap() - value).abs() < 1e-8);
            let right = points.partition_point(|p| p.0 < at).min(points.len() - 1);
            let left = right.saturating_sub(1);
            assert!(value >= points[left].1.min(points[right].1) - 1e-8);
            assert!(value <= points[left].1.max(points[right].1) + 1e-8);
        }
    }
    #[test]
    pub fn unavailable_readings_split_the_line() {
        let runs = segments(&[(1., Some(2.)), (2., None), (3., Some(4.))]);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].len(), 1);
        assert_eq!(runs[1].len(), 1);
    }
}

use super::*;
pub fn swatch(color: Hsla, dashed: bool, width: Pixels) -> AnyElement {
    if !dashed {
        return div()
            .w(width)
            .h(px(2.))
            .bg(color)
            .flex_shrink_0()
            .into_any_element();
    }
    let dash = px(4.);
    let gap = px(3.);
    let count = ((f32::from(width) + f32::from(gap)) / f32::from(dash + gap)).ceil() as usize;
    div()
        .w(width)
        .h(px(2.))
        .flex()
        .gap(gap)
        .overflow_hidden()
        .flex_shrink_0()
        .children((0..count).map(|_| div().w(dash).h_full().flex_shrink_0().bg(color)))
        .into_any_element()
}
impl<T: 'static> Surface<T> {
    pub fn legend(&self, entries: Vec<(String, Hsla, bool)>) -> AnyElement {
        self.legend_faded(entries, None)
    }
    /// A legend whose entry `fade.0` is drawn at opacity `fade.1`. The entry
    /// keeps its place, so the others do not move as it comes and goes.
    fn legend_faded(
        &self,
        entries: Vec<(String, Hsla, bool)>,
        fade: Option<(usize, f32)>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_wrap()
            .flex_shrink_0()
            .gap_x_4()
            .mt(px(6.))
            .text_size(crate::design::typography::caption())
            .text_color(self.nav.palette.muted)
            .children(
                entries
                    .into_iter()
                    .enumerate()
                    .map(|(index, (name, color, dashed))| {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .when_some(
                                fade.filter(|(faded, _)| *faded == index),
                                |entry, (_, opacity)| entry.opacity(opacity),
                            )
                            .child(swatch(color, dashed, px(14.)))
                            .child(name)
                    }),
            )
            .into_any_element()
    }
}

/// Samples are ordered by time. Missing values split the stroke and fill.
#[derive(Clone, PartialEq)]
pub struct Series {
    color: Hsla,
    samples: Rc<[(f64, Option<f64>)]>,
    dashed: bool,
    area: bool,
    step: bool,
    name: SharedString,
    prepared: Option<std::sync::Arc<Curves>>,
}
impl Series {
    pub fn new(color: Hsla, samples: impl Into<Rc<[(f64, Option<f64>)]>>) -> Self {
        Self {
            color,
            samples: samples.into(),
            dashed: false,
            area: true,
            step: false,
            name: "".into(),
            prepared: None,
        }
    }
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self.area = false;
        self
    }
    pub fn area(mut self, show: bool) -> Self {
        self.area = show;
        self
    }
    pub fn named(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
    pub fn stepped(mut self) -> Self {
        self.step = true;
        self.prepared = None;
        self
    }
    /// Build interpolation geometry off the UI thread before adding a dense line.
    pub fn prepared(color: Hsla, data: Prepared) -> Self {
        let mut line = Self::new(color, data.samples);
        line.prepared = Some(std::sync::Arc::new(data.curves));
        line
    }
    pub fn value(&self, at: f64) -> Option<f64> {
        if self.step {
            let end = self.samples.partition_point(|(t, _)| *t <= at);
            if end == 0 || at > self.samples.last()?.0 {
                return None;
            }
            return self.samples[end - 1].1.filter(|v| v.is_finite());
        }
        curve_at(&self.samples, at)
    }
}

/// Fixed time window with optional grid and cursor. Use motion::Clock::end for a scrolling viewport.
#[derive(IntoElement)]
pub struct TimePlot {
    id: ElementId,
    series: Vec<Series>,
    start: f64,
    end: f64,
    ceiling: f64,
    grid: bool,
    cursor: bool,
    gaps: Vec<(f64, f64, SharedString)>,
    animate: bool,
    readout: bool,
}
impl TimePlot {
    pub fn new(id: impl Into<ElementId>, time: std::ops::Range<f64>, ceiling: f64) -> Self {
        Self {
            id: id.into(),
            series: vec![],
            start: time.start,
            end: time.end,
            ceiling,
            grid: true,
            cursor: true,
            gaps: vec![],
            animate: false,
            readout: false,
        }
    }
    pub fn line(mut self, line: Series) -> Self {
        self.series.push(line);
        self
    }
    pub fn gap(mut self, range: std::ops::Range<f64>, label: impl Into<SharedString>) -> Self {
        if range.start.is_finite() && range.end.is_finite() && range.start < range.end {
            self.gaps.push((range.start, range.end, label.into()));
        }
        self
    }
    pub fn animate_scale(mut self, enabled: bool) -> Self {
        self.animate = enabled;
        self
    }
    pub fn readout(mut self, show: bool) -> Self {
        self.readout = show;
        self
    }
    pub fn grid(mut self, show: bool) -> Self {
        self.grid = show;
        self
    }
    pub fn cursor(mut self, show: bool) -> Self {
        self.cursor = show;
        self
    }
}
impl RenderOnce for TimePlot {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = window
            .use_keyed_state((self.id.clone(), "plot-state"), cx, |_, _| {
                Rc::new(RefCell::new(PlotMemory::default()))
            })
            .read(cx)
            .clone();
        let owner = window.current_view();
        let now = Instant::now();
        if self.animate && crate::motion::Preferences::charts_enabled(cx) {
            let mut state = memory.borrow_mut();
            if state.scale.to != self.ceiling {
                state.scale = Rescale {
                    from: state.scale.at(now).unwrap_or(state.scale.to),
                    to: self.ceiling,
                    start: Some(now),
                };
            }
            if let Some(ceiling) = state.scale.at(now) {
                self.ceiling = ceiling;
                crate::motion::request_chart_frame(window, cx);
            }
        } else {
            memory.borrow_mut().scale = Rescale {
                to: self.ceiling,
                ..Default::default()
            };
        }
        let p = Palette::current(cx);
        let tone = self.series.first().map_or(p.stroke, |line| line.color);
        let span = self.end - self.start;
        div()
            .id(self.id.clone())
            .size_full()
            .overflow_hidden()
            .when(self.cursor, |d| {
                // Input callbacks run outside paint. Capture the view while rendering.
                d.on_mouse_move(move |_, _, cx| cx.notify(owner))
                    .on_hover(move |_, _, cx| cx.notify(owner))
            })
            .child(
                canvas(
                    |b, window, _| window.insert_hitbox(b, HitboxBehavior::Normal),
                    move |b, hit, window, cx| {
                        if !span.is_finite()
                            || span <= 0.
                            || !self.ceiling.is_finite()
                            || self.ceiling <= 0.
                            || b.size.width <= px(0.)
                            || b.size.height <= px(0.)
                            || !window.content_mask().bounds.intersects(&b)
                        {
                            return;
                        }
                        let x = |t: f64| b.left() + b.size.width * ((t - self.start) / span) as f32;
                        let y = |v: f64| {
                            b.bottom() - b.size.height * (v / self.ceiling).clamp(0., 1.) as f32
                        };
                        #[cfg(feature = "ui-tests")]
                        crate::motion::trace::mark("plot-start");
                        let rule = |origin, sz| fill(Bounds::new(origin, sz), tone.opacity(0.13));
                        if self.grid {
                            let layout = &theme::design()["layout"];
                            let rows = layout["chartGridRows"].as_u64().unwrap_or(5);
                            let cols = layout["chartGridColumns"].as_u64().unwrap_or(10);
                            for i in 1..rows {
                                window.paint_quad(rule(
                                    point(
                                        b.left(),
                                        b.top() + b.size.height * (i as f32 / rows as f32),
                                    ),
                                    size(b.size.width, px(1.)),
                                ));
                            }
                            for i in 1..cols {
                                window.paint_quad(rule(
                                    point(
                                        b.left() + b.size.width * (i as f32 / cols as f32),
                                        b.top(),
                                    ),
                                    size(px(1.), b.size.height),
                                ));
                            }
                        }

                        let mut memory = memory.borrow_mut();
                        let pixels = f32::from(b.size.width) * window.scale_factor();
                        memory.layers.truncate(self.series.len());
                        for (index, line) in self.series.iter().enumerate() {
                            if memory
                                .layers
                                .get(index)
                                .is_none_or(|layer| !layer.matches(&self, line, b, pixels))
                            {
                                // Vertical rescaling and scrolling the containing view do
                                // not change the time-domain envelope or its discontinuities.
                                let runs = memory
                                    .layers
                                    .get_mut(index)
                                    .filter(|l| l.same_data(&self, line, pixels))
                                    .map(|l| std::mem::take(&mut l.runs))
                                    .unwrap_or_else(|| self.visible_curves(line, pixels));
                                #[cfg(feature = "ui-tests")]
                                crate::motion::trace::mark("plot-project");
                                let layer = Layer {
                                    bounds: b,
                                    start: self.start,
                                    end: self.end,
                                    max: self.ceiling,
                                    width: pixels,
                                    line: line.clone(),
                                    paths: self.build_paths(line, b, pixels, &runs),
                                    runs,
                                };
                                if index == memory.layers.len() {
                                    memory.layers.push(layer);
                                } else {
                                    memory.layers[index] = layer;
                                }
                            }
                            #[cfg(feature = "ui-tests")]
                            crate::motion::trace::mark("plot-emit");
                            for (path, fill) in &memory.layers[index].paths {
                                if let Some(ratio) = fill {
                                    // The gradient is relative to the whole plot, even for
                                    // a low series or a path split by missing samples.
                                    window.paint_path(
                                        path.clone(),
                                        linear_gradient(
                                            180.,
                                            linear_color_stop(line.color.opacity(0.3 * ratio), 0.),
                                            linear_color_stop(line.color.opacity(0.), 1.),
                                        ),
                                    );
                                } else {
                                    window.paint_path(path.clone(), line.color);
                                }
                            }
                        }
                        drop(memory);
                        for (start, end, label) in &self.gaps {
                            if *end > self.start && *start < self.end {
                                let a = x(start.max(self.start));
                                let z = x(end.min(self.end));
                                hatch(
                                    Bounds::new(point(a, b.top()), size(z - a, b.size.height)),
                                    label,
                                    p,
                                    window,
                                    cx,
                                );
                            }
                        }
                        let hover = self.cursor && hit.is_hovered(window);
                        let mx = window.mouse_position().x;
                        let at = self.start + span * f64::from((mx - b.left()) / b.size.width);
                        if hover {
                            window.paint_quad(fill(
                                Bounds::new(point(mx, b.top()), size(px(1.), b.size.height)),
                                p.muted.opacity(0.55),
                            ));
                        }

                        let gap = self.gaps.iter().find(|(a, b, _)| at >= *a && at < *b);
                        let mut lines = vec![];
                        if hover && self.readout {
                            if let Some((_, _, label)) = gap {
                                lines.push((label.to_string(), p.muted));
                            } else {
                                lines.push((format!("{at:.1}"), p.muted));
                            }
                        }
                        for line in &self.series {
                            if hover
                                && gap.is_none()
                                && let Some(v) = line.value(at)
                            {
                                if self.readout {
                                    lines.push((format!("{}  {v:.1}", line.name), line.color));
                                }
                                let dot = Bounds::new(
                                    point(mx - px(3.), y(v) - px(3.)),
                                    size(px(6.), px(6.)),
                                );
                                window.paint_quad(quad(
                                    dot,
                                    px(3.),
                                    line.color,
                                    px(1.),
                                    p.raised,
                                    BorderStyle::Solid,
                                ));
                            }
                        }

                        if !lines.is_empty() {
                            paint_readout(b, mx, lines, p, window, cx);
                        }
                        #[cfg(feature = "ui-tests")]
                        crate::motion::trace::mark("plot-end");
                    },
                )
                .size_full(),
            )
    }
}

/// A resource summary with a full-width sparkline and a fading leading edge.
pub fn vital(
    p: Palette,
    title: impl Into<SharedString>,
    figure: impl Into<SharedString>,
    unit: impl Into<SharedString>,
    detail: impl Into<SharedString>,
    plot: TimePlot,
) -> Div {
    let color = plot.series.first().map_or(p.accent, |s| s.color);
    let bg = p.background.blend(p.layer);
    let unit = unit.into();
    let scale = format!("{} {}", plot.ceiling, unit);
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .h(theme::dimension("vitalsHeight"))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .inset_0()
                .pt(px(20.))
                .child(plot.grid(false).cursor(false)),
        )
        .child(div().absolute().inset_0().bg(linear_gradient(
            90.,
            linear_color_stop(bg, 0.22),
            linear_color_stop(bg.opacity(0.), 0.66),
        )))
        .child(
            div()
                .absolute()
                .top(px(19.5))
                .left_0()
                .right_0()
                .h(px(1.))
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(color.opacity(0.), 0.22),
                    linear_color_stop(color.opacity(0.3), 0.66),
                )),
        )
        .child(
            div()
                .absolute()
                .top(px(3.))
                .right(px(16.))
                .text_color(p.muted)
                .text_size(crate::design::typography::detail())
                .child(scale),
        )
        .child(
            div()
                .relative()
                .pt(crate::design::space::inside(crate::design::space::CONTROL))
                .px(crate::design::space::SECTION)
                .flex()
                .flex_col()
                .gap_1()
                .text_color(p.muted)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().rounded_full().size(px(6.)).bg(color))
                        .child(title.into()),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_1()
                        .child(
                            div()
                                .font_family(theme::display_font())
                                .font_weight(FontWeight::LIGHT)
                                .text_size(theme::font_dimension("figureSize"))
                                .text_color(p.ink)
                                .child(figure.into()),
                        )
                        .child(unit),
                )
                .child(
                    div()
                        .text_size(crate::design::typography::caption())
                        .child(detail.into()),
                ),
        )
}

/// How long a chart takes to ease to a new top.
const RESCALE: Duration = Duration::from_millis(420);
#[derive(Clone, Copy, Default)]
struct Rescale {
    from: f64,
    to: f64,
    start: Option<Instant>,
}
impl Rescale {
    /// The top on screen at `now`: geometric, easing out, with an eased scale transition.
    fn at(&self, now: Instant) -> Option<f64> {
        let start = self.start?;
        let progress = now.saturating_duration_since(start).as_secs_f64() / RESCALE.as_secs_f64();
        if progress >= 1. || self.from <= 0. || self.to <= 0. || self.from == self.to {
            return None;
        }
        let eased = 1. - (1. - progress.max(0.)).powi(3);
        Some(self.from * (self.to / self.from).powf(eased))
    }
}

type Curves = Vec<Vec<(f64, f64)>>;
/// Interpolated samples can cross the worker boundary. No GPUI handles are needed here.
pub struct Prepared {
    samples: Vec<(f64, Option<f64>)>,
    curves: Curves,
}
impl Prepared {
    pub fn new(samples: Vec<(f64, Option<f64>)>) -> Self {
        let curves = geometry(&samples, false);
        Self { samples, curves }
    }
    pub fn background(samples: Vec<(f64, Option<f64>)>, cx: &App) -> Task<Self> {
        cx.background_executor()
            .spawn(async move { Self::new(samples) })
    }
}
fn geometry(samples: &[(f64, Option<f64>)], step: bool) -> Curves {
    segments(samples)
        .into_iter()
        .map(|run| {
            if !step {
                return smooth_run(&run);
            }
            let mut result = Vec::with_capacity(run.len() * 2);
            result.push(run[0]);
            for pair in run.windows(2) {
                result.push((pair[1].0, pair[0].1));
                result.push(pair[1]);
            }
            result
        })
        .collect()
}
#[derive(Default)]
struct PlotMemory {
    scale: Rescale,
    layers: Vec<Layer>,
}

struct Layer {
    bounds: Bounds<Pixels>,
    start: f64,
    end: f64,
    max: f64,
    width: f32,
    line: Series,
    runs: Curves,
    paths: Vec<(gpui_kit::Path, Option<f32>)>,
}
impl Layer {
    fn matches(&self, plot: &TimePlot, line: &Series, bounds: Bounds<Pixels>, width: f32) -> bool {
        self.bounds == bounds && self.max == plot.ceiling && self.same_data(plot, line, width)
    }
    fn same_data(&self, plot: &TimePlot, line: &Series, width: f32) -> bool {
        self.width == width
            && self.start == plot.start
            && self.end == plot.end
            && self.line.area == line.area
            && self.line.dashed == line.dashed
            && self.line.step == line.step
            && self.line.prepared.is_some() == line.prepared.is_some()
            && (Rc::ptr_eq(&self.line.samples, &line.samples) || self.line.samples == line.samples)
    }
}

/// Preserve endpoints, extrema and time order in each device-pixel column.
/// Each run is reduced independently, so a missing sample still leaves a gap.
fn envelope(
    run: &[(f64, f64)],
    start: f64,
    end: f64,
    width: usize,
    step: bool,
) -> std::borrow::Cow<'_, [(f64, f64)]> {
    if run.len() <= width.saturating_mul(3) {
        return std::borrow::Cow::Borrowed(run);
    }
    let pixel = |t: f64| ((t - start) / (end - start) * width as f64).floor() as i64;
    let mut result = Vec::with_capacity(width.saturating_mul(4).min(run.len()));
    let mut first = 0;
    while first < run.len() {
        let bucket = pixel(run[first].0);
        let (mut low, mut high) = (first, first);
        let mut next = first + 1;
        while next < run.len() && pixel(run[next].0) == bucket {
            if run[next].1 < run[low].1 {
                low = next;
            }
            if run[next].1 > run[high].1 {
                high = next;
            }
            next += 1;
        }
        let mut last = usize::MAX;
        for i in [first, low.min(high), low.max(high), next - 1] {
            if i == last {
                continue;
            }
            if step && last != usize::MAX && i > last + 1 {
                // A pulse may start and end within one pixel. Keep its first
                // departure, then enter the next retained level vertically.
                // These disjoint spans scan the column at most once more.
                let held = run[last].1;
                if let Some(&edge) = run[last + 1..i].iter().find(|p| p.1 != held) {
                    append_step(&mut result, edge);
                }
                if run[i - 1].0 == run[i].0 {
                    append_step(&mut result, run[i - 1]);
                }
                append_step(&mut result, run[i]);
            } else {
                result.push(run[i]);
            }
            last = i;
        }
        first = next;
    }
    std::borrow::Cow::Owned(result)
}

fn append_step(out: &mut Vec<(f64, f64)>, point: (f64, f64)) {
    if let Some(&(time, held)) = out.last() {
        if (time, held) == point {
            return;
        }
        if time != point.0 && held != point.1 {
            out.push((point.0, held));
        }
    }
    out.push(point);
}

/// Drop a vertex only when both neighbours are kept, the segment is
/// monotone, and replacing it changes y by at most 1/16 of a device pixel.
/// Local extrema and vertical edges therefore retain their exact positions.
fn redundant_vertex(a: Point<Pixels>, b: Point<Pixels>, c: Point<Pixels>, scale: f32) -> bool {
    if !(a.x < b.x && b.x < c.x && b.y >= a.y.min(c.y) && b.y <= a.y.max(c.y)) {
        return false;
    }
    let t = f32::from(b.x - a.x) / f32::from(c.x - a.x);
    f32::from((a.y + (c.y - a.y) * t - b.y).abs()) * scale <= 0.0625
}

impl TimePlot {
    fn visible_curves(&self, line: &Series, width: f32) -> Curves {
        let from = line
            .samples
            .partition_point(|s| s.0 < self.start)
            .saturating_sub(2);
        let to = (line.samples.partition_point(|s| s.0 < self.end) + 2).min(line.samples.len());
        let pixels = width.ceil().max(1.) as usize;
        let local;
        let curves = if let Some(prepared) = &line.prepared {
            prepared.as_ref()
        } else {
            let samples = &line.samples[from.min(to)..to];
            local = if samples.len() > pixels.saturating_mul(2) && !line.step {
                segments(samples)
            } else {
                geometry(samples, line.step)
            };
            &local
        };
        curves
            .iter()
            .filter_map(|run| {
                let start = run.partition_point(|s| s.0 < self.start).saturating_sub(1);
                let end = (run.partition_point(|s| s.0 < self.end) + 1).min(run.len());
                (end > start + 1).then(|| {
                    envelope(&run[start..end], self.start, self.end, pixels, line.step).into_owned()
                })
            })
            .collect()
    }

    fn build_paths(
        &self,
        line: &Series,
        b: Bounds<Pixels>,
        pixels: f32,
        runs: &Curves,
    ) -> Vec<(gpui_kit::Path, Option<f32>)> {
        let mut paths = Vec::new();
        let x =
            |t: f64| b.left() + b.size.width * ((t - self.start) / (self.end - self.start)) as f32;
        let y = |v: f64| b.bottom() - b.size.height * (v / self.ceiling).clamp(0., 1.) as f32;
        let scale = pixels / f32::from(b.size.width).max(1.);
        for curve in runs {
            let mut stroke = PathBuilder::stroke(px(1.5));
            let mut area = PathBuilder::fill();
            let mut prev = point(x(curve[0].0), y(curve[0].1));
            let mut top = prev.y;
            let mut phase = 0f64;
            stroke.move_to(prev);
            if line.area {
                area.move_to(point(prev.x, b.bottom()));
                area.line_to(prev);
            }
            // Smooth interpolation also creates nearly collinear vertices in
            // sparse scrolling plots. Apply the same device-pixel error bound
            // at any density. Keep dashed lengths and step corners exact.
            let simplify = !line.step && !line.dashed;
            let mut skipped = false;
            for i in 1..curve.len() {
                let (t, v) = curve[i];
                let pos = point(x(t), y(v));
                if simplify && !skipped && i + 1 < curve.len() {
                    let (nt, nv) = curve[i + 1];
                    let next = point(x(nt), y(nv));
                    if redundant_vertex(prev, pos, next, scale) {
                        skipped = true;
                        continue;
                    }
                }
                skipped = false;
                if line.area {
                    top = top.min(pos.y);
                    area.line_to(pos);
                }
                if line.dashed {
                    let length = f32::from(pos.x - prev.x).hypot(f32::from(pos.y - prev.y));
                    let length = f64::from(length);
                    let mut d = 0.;
                    while d < length && length.is_finite() && length < 1e6 {
                        let draw = phase < 4.;
                        let step = (if draw { 4. } else { 7. }) - phase;
                        let advance = step.min(length - d);
                        d += advance;
                        let pt = prev + (pos - prev) * (d / length) as f32;
                        if draw {
                            stroke.line_to(pt)
                        } else {
                            stroke.move_to(pt)
                        }
                        phase = if advance >= step {
                            if draw { 4. } else { 0. }
                        } else {
                            phase + advance
                        };
                    }
                } else {
                    stroke.line_to(pos);
                }
                prev = pos;
            }
            if line.area {
                area.line_to(point(prev.x, b.bottom()));
                area.close();
                if let Ok(path) = area.build() {
                    let ratio = f32::from(b.bottom() - top) / f32::from(b.size.height);
                    paths.push((path, Some(ratio.clamp(0., 1.))));
                }
            }
            if let Ok(path) = stroke.build() {
                paths.push((path, None));
            }
        }

        paths
    }
}

fn hatch(b: Bounds<Pixels>, label: &SharedString, p: Palette, w: &mut Window, cx: &mut App) {
    let mut lines = PathBuilder::stroke(px(1.));
    let mut d = px(0.);
    while d < b.size.width + b.size.height {
        let x = d.min(b.size.width);
        let y = d.min(b.size.height);
        lines.move_to(point(b.left() + x, b.top() + d - x));
        lines.line_to(point(b.left() + d - y, b.top() + y));
        d += px(7.);
    }
    w.paint_quad(fill(b, widgets::solid(p.chart_surface)));
    if let Ok(path) = lines.build() {
        w.paint_path(path, p.faint.opacity(0.22));
    }
    let height = crate::design::typography::detail() * 1.4;
    if b.size.width > px(58.) && b.size.height >= height && !label.is_empty() {
        let mut run = theme::text_run(label, FontWeight::NORMAL, cx);
        run.color = p.faint;
        let line = w.text_system().shape_line(
            label.clone(),
            crate::design::typography::detail(),
            &[run],
            None,
        );
        if line.width() + px(8.) <= b.size.width {
            let origin = b.center() - point(line.width() / 2., height / 2.);
            let _ = line.paint(origin, height, TextAlign::Left, None, w, cx);
        }
    }
}

fn paint_readout(
    bounds: Bounds<Pixels>,
    pointer: Pixels,
    lines: Vec<(String, Hsla)>,
    p: Palette,
    w: &mut Window,
    cx: &mut App,
) {
    let h = crate::design::typography::heading();
    let available = (f32::from(bounds.size.height - px(10.)) / f32::from(h))
        .floor()
        .max(0.) as usize;
    let shaped: Vec<_> = lines
        .into_iter()
        .take(available)
        .map(|(text, color)| {
            let text = text.replace(['\r', '\n'], " ");
            let mut run = theme::text_run(&text, FontWeight::MEDIUM, cx);
            run.color = color;
            w.text_system().shape_line(
                text.into(),
                crate::design::typography::caption(),
                &[run],
                None,
            )
        })
        .collect();
    if shaped.is_empty() {
        return;
    }
    let width = shaped
        .iter()
        .map(|line| line.width())
        .max()
        .unwrap_or_default()
        + px(16.);
    let left = if pointer + width + px(12.) < bounds.right() {
        pointer + px(10.)
    } else {
        (pointer - width - px(10.)).max(bounds.left())
    };
    let origin = point(left, bounds.top() + px(2.));
    let frame = Bounds::new(origin, size(width, h * shaped.len() as f32 + px(8.)));
    w.paint_quad(quad(
        frame,
        px(5.),
        widgets::solid(p.flyout),
        px(1.),
        p.stroke_strong,
        BorderStyle::Solid,
    ));
    for (i, line) in shaped.iter().enumerate() {
        let at = origin + point(px(8.), px(4.) + h * i as f32);
        let _ = line.paint(at, h, TextAlign::Left, None, w, cx);
    }
}

/// Normalized overview range. Drag either handle or pan the span as one unit.
#[derive(Clone, Copy, Debug)]
pub struct Brush {
    from: f32,
    to: f32,
    min: f32,
    initial: (f32, f32),
}
impl Brush {
    pub fn new(from: f32, to: f32, minimum: f32) -> Self {
        let min = minimum.clamp(0.01, 1.);
        let from = from.clamp(0., 1. - min);
        let to = to.clamp((from + min).min(1.), 1.);
        Self {
            from,
            to,
            min,
            initial: (from, to),
        }
    }
    pub fn range(self) -> std::ops::Range<f32> {
        self.from..self.to
    }
    pub fn drag(&mut self, event: gesture::Drag) {
        use gesture::Phase;
        if event.phase() == Phase::Start {
            self.initial = (self.from, self.to);
        }
        let (a, b) = self.initial;
        if event.phase() == Phase::Cancel {
            (self.from, self.to) = (a, b);
            return;
        }
        let x = event.start_fraction();
        let pos = event.fraction();
        let edge = (b - a).min(0.12) * 0.45;
        if (x - a).abs() <= edge {
            self.from = pos.clamp(0., (b - self.min).max(0.));
        } else if (x - b).abs() <= edge {
            self.to = pos.clamp((a + self.min).min(1.), 1.);
        } else {
            let span = b - a;
            let left = if x < a || x > b {
                pos - span / 2.
            } else {
                a + pos - x
            };
            self.from = left.clamp(0., 1. - span);
            self.to = self.from + span;
        }
    }
    pub fn overlay(
        self,
        id: impl Into<ElementId>,
        w: &mut Window,
        cx: &mut App,
        change: impl Fn(gesture::Drag, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let p = Palette::current(cx);
        gesture::grip(id, w, cx, change)
            .debug_selector(|| "brush-track".into())
            .absolute()
            .inset_0()
            .cursor(CursorStyle::ResizeLeftRight)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(self.from))
                    .bg(p.muted.opacity(0.16)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(relative(1. - self.to))
                    .bg(p.muted.opacity(0.16)),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(self.from))
                    .w(relative(self.to - self.from))
                    .border_1()
                    .border_color(p.accent)
                    .rounded(crate::design::radius::control())
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(crate::component::action::Feedback(
                        div().rounded(crate::design::radius::control()),
                    ))
                    .children([0, 1].map(|_| {
                        div()
                            .w(px(4.))
                            .h(px(18.))
                            .rounded(crate::design::radius::INDICATOR)
                            .bg(p.accent)
                    })),
            )
    }
}
#[cfg(test)]
mod rendering_tests {
    use super::{Brush, RESCALE, Rescale, Series, geometry};
    use std::time::Instant;
    #[test]
    fn steps_hold_until_the_next_timestamp() {
        let data = vec![(0., Some(3.)), (2., Some(8.)), (4., None)];
        assert_eq!(geometry(&data, true)[0], vec![(0., 3.), (2., 3.), (2., 8.)]);
        let step = Series::new(gpui_kit::black(), data).stepped();
        assert_eq!(step.value(1.5), Some(3.));
        assert_eq!(step.value(4.), None);
    }
    #[test]
    fn rescaling_starts_from_current_top_and_finishes_exactly() {
        let now = Instant::now();
        let r = Rescale {
            from: 20.,
            to: 100.,
            start: Some(now),
        };
        assert_eq!(r.at(now), Some(20.));
        assert_eq!(r.at(now + RESCALE), None);
        assert!((20.0..100.0).contains(&r.at(now + RESCALE / 2).unwrap()));
    }
    #[test]
    fn brush_enforces_a_positive_span() {
        assert_eq!(Brush::new(1., 0., 0.25).range(), 0.75..1.);
    }
}

#[cfg(test)]
mod decimation_tests {
    use super::{Layer, Series, TimePlot, envelope, segments};
    use gpui_kit::{black, white};
    #[test]
    fn retain_extrema_in_time_order_even_on_a_single_pixel() {
        let data = [
            (0., 4.),
            (1., 30.),
            (2., -4.),
            (3., 2.),
            (4., 10.),
            (5., 3.),
        ];
        let reduced = envelope(&data, 0., 6., 1, false);
        assert_eq!(&*reduced, &[data[0], data[1], data[2], data[5]]);
    }
    #[test]
    fn geometry_budget_is_proportional_to_width_without_joining_missing_samples() {
        let values: Vec<_> = (0..100_000)
            .map(|i| (i as f64, (i != 50000).then_some((i % 243) as f64)))
            .collect();
        let parts = segments(&values);
        assert_eq!(parts.len(), 2);
        for run in parts {
            let path = envelope(&run, 0., 100_000., 250, false);
            assert!(path.len() <= 1000);
            assert_eq!(path.first(), run.first());
            assert_eq!(path.last(), run.last());
            assert!(path.windows(2).all(|pair| pair[1].0 > pair[0].0));
        }
    }
    #[test]
    fn reducing_a_stepped_pulse_never_creates_a_ramp_or_moves_its_falling_edge() {
        let samples = (0..4096)
            .map(|i| {
                let v = match i {
                    1925 => 92.,
                    1928..=1930 => 1.,
                    _ => 30.,
                };
                (i as f64, Some(v))
            })
            .collect::<Vec<_>>();
        let step = Series::new(black(), samples).stepped();
        for (range, width) in [(0.0..4095., 8.), (1900.0..2000., 10.), (1920.0..1940., 80.)] {
            let plot = TimePlot::new("step", range, 100.);
            let runs = plot.visible_curves(&step, width);
            let run = &runs[0];
            assert!(
                run.windows(2).all(|w| w[0].0 == w[1].0 || w[0].1 == w[1].1),
                "step collapsed into a diagonal at width {width}"
            );
            for (t, before, after) in [
                (1925., 30., 92.),
                (1926., 92., 30.),
                (1928., 30., 1.),
                (1931., 1., 30.),
            ] {
                assert!(
                    run.windows(2).any(|w| w == [(t, before), (t, after)]),
                    "lost edge at {t} for width {width}"
                );
                assert_eq!(step.value(t - 0.01), Some(before));
                assert_eq!(step.value(t), Some(after));
            }
        }
    }

    #[test]
    fn dense_steps_remain_axis_aligned_with_bounded_work_per_column() {
        let raw = (0..50_000)
            .map(|i| (i as f64, (i != 23_541).then_some(f64::from(i * 97 % 103))))
            .collect::<Vec<_>>();
        let line = Series::new(black(), raw).stepped();
        for width in [1, 7, 128, 301, 1200] {
            let plot = TimePlot::new("quantized", 0.0..50_000., 103.);
            let curves = plot.visible_curves(&line, width as f32);
            assert_eq!(curves.len(), 2);
            assert!(curves.iter().map(Vec::len).sum::<usize>() <= (width + 1) * 19);
            for run in curves {
                assert!(run.windows(2).all(|points| {
                    let [a, b] = [points[0], points[1]];
                    a.0 == b.0 || (a.0 < b.0 && a.1 == b.1)
                }));
            }
        }
    }

    #[test]
    fn zoom_and_preparation_keep_original_probes_extrema_and_disjoint_runs() {
        let samples = (0..8192)
            .map(|i| {
                let v = match i {
                    4119 => Some(99.),
                    4120 => Some(0.25),
                    4140..=4149 => None,
                    _ => Some(21. + (i % 7) as f64),
                };
                (i as f64, v)
            })
            .collect::<Vec<_>>();
        for series in [
            Series::new(black(), samples.clone()),
            Series::prepared(black(), super::Prepared::new(samples.clone())),
        ] {
            for (range, width) in [
                (0.0..8191., 40.),
                (4000.0..4200., 170.),
                (4117.0..4155., 640.),
            ] {
                let plot = TimePlot::new("zoom", range, 100.);
                let curves = plot.visible_curves(&series, width);
                assert_eq!(curves.len(), 2);
                assert_eq!(curves[0].last().unwrap().0, 4139.);
                assert_eq!(curves[1][0].0, 4150.);
                assert!(curves[0].contains(&(4119., 99.)));
                assert!(curves[0].contains(&(4120., 0.25)));
                for &(t, expected) in &samples[4117..=4154] {
                    assert_eq!(series.value(t), expected);
                }
                assert_eq!(series.value(4149.99), None);
            }
        }
    }

    #[test]
    fn a_colour_or_label_change_reuses_geometry_but_new_data_or_scale_does_not() {
        let plot = TimePlot::new("id", 0.0..1., 1.);
        let line = Series::new(black(), vec![(0., Some(0.)), (1., Some(1.))]);
        let layer = Layer {
            bounds: Default::default(),
            width: 120.,
            start: 0.,
            end: 1.,
            max: 1.,
            line: line.clone(),
            runs: vec![],
            paths: vec![],
        };
        let mut recolored = line.named("renamed");
        recolored.color = white();
        assert!(layer.matches(&plot, &recolored, Default::default(), 120.));
        assert!(!layer.matches(&plot, &recolored, Default::default(), 240.));
        let rescaled = TimePlot::new("id", 0.0..1., 2.);
        assert!(layer.same_data(&rescaled, &recolored, 120.));
        assert!(!layer.matches(&rescaled, &recolored, Default::default(), 120.));
        let next = Series::new(black(), vec![(0., Some(0.)), (1., Some(0.2))]);
        assert!(!layer.matches(&plot, &next, Default::default(), 120.));
    }
}

#[cfg(test)]
mod screen_geometry_tests {
    use super::redundant_vertex;
    use gpui_kit::{point, px};

    #[test]
    fn moving_sparse_curve_preserves_peaks_and_subpixel_error() {
        use super::smooth_run;
        let samples = (0..30)
            .map(|i| {
                let x = i as f64;
                (x, 38. + 24. * (x * 0.51).sin())
            })
            .collect::<Vec<_>>();
        let line = smooth_run(&samples);
        for dpi in [1., 1.25, 1.5, 2.] {
            let points = line
                .iter()
                .map(|(x, y)| point(px((*x * 400. / 24.) as f32), px((*y * 68. / 80.) as f32)))
                .collect::<Vec<_>>();
            let mut reduced = 0;
            for triple in points.windows(3) {
                let (a, b, c) = (triple[0], triple[1], triple[2]);
                if !redundant_vertex(a, b, c, dpi) {
                    continue;
                }
                let pos = f32::from(b.x - a.x) / f32::from(c.x - a.x);
                let error = f32::from((a.y + (c.y - a.y) * pos - b.y).abs()) * dpi;
                assert!(error <= 1. / 16.);
                assert!(b.y >= a.y.min(c.y) && b.y <= a.y.max(c.y));
                reduced += 1;
            }
            assert!(reduced > 0);
        }
    }

    #[test]
    fn subpixel_reduction_keeps_extrema_vertical_edges_and_high_dpi_detail() {
        let a = point(px(0.), px(0.));
        let c = point(px(2.), px(2.));
        let b = point(px(1.), px(1.05));
        assert!(redundant_vertex(a, b, c, 1.));
        assert!(!redundant_vertex(a, b, c, 2.));
        assert!(!redundant_vertex(a, point(px(1.), px(2.001)), c, 1.));
        assert!(!redundant_vertex(a, point(px(0.), px(0.01)), c, 1.));
    }
}
