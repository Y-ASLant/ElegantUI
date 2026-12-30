//! On-demand animation and process diagnostics. No work while paused.
use super::locale::english as gallery_english;
use super::locale::tr;
use super::{View, ui};
use gpui_kit::*;
use std::time::{Duration, Instant};
use ui::{
    animation::{Curve, Spring, Track},
    component::{Button, Disableable, Select, Sizable, Tone},
};

const END: u64 = 2200;
const CURVES: [Curve; 3] = [
    Curve::Fluent,
    Curve::Spring(Spring::new(2.4, 0.5)),
    Curve::Cubic([0.42, 0., 0.58, 1.]),
];

#[derive(Default)]
struct Lab {
    curve: usize,
    time: u64,
    speed: usize,
    play: Option<(Instant, u64)>,
    last: Option<Instant>,
    frame_ms: f32,
    slow: u32,
    cpu: Option<(f32, u64)>,
    sample: Option<Task<()>>,
}
pub(super) fn section(tokens: &[String], w: &mut Window, cx: &mut Context<View>) -> Option<Div> {
    if !ui::section_search::card_matches(
        tokens,
        tr("动效实验室"),
        &[tr("曲线 弹簧 贝塞尔 动画 性能 内存 CPU FPS 慢放").into()],
    ) {
        return None;
    }
    let lab = w.use_keyed_state("animation-lab", cx, |_, _| Lab::default());
    Some(
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .child(
                div()
                    .font_weight(ui::theme::LABEL_WEIGHT)
                    .child(tr("动效实验室")),
            )
            .child(lab),
    )
}

impl Lab {
    fn advance(&mut self, delta: i64) {
        self.play = None;
        self.time = self.time.saturating_add_signed(delta).min(END);
        self.last = None;
    }
    fn start(&mut self, cx: &mut Context<Self>) {
        self.frame_ms = 0.;
        self.slow = 0;
        self.last = None;
        if self.time == END {
            self.time = 0;
        }
        self.play = Some((cx.background_executor().now(), self.time));
    }
    fn sample_process(&mut self, cx: &mut Context<Self>) {
        if self.sample.is_some() {
            return;
        }
        let job = cx.background_executor().spawn(async move {
            use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
            let id = Pid::from_u32(std::process::id());
            let mut system = System::new();
            let kind = ProcessRefreshKind::new().with_cpu().with_memory();
            system.refresh_processes_specifics(ProcessesToUpdate::Some(&[id]), kind);
            (system, id, kind)
        });
        self.sample = Some(cx.spawn(async move |owner, cx| {
            let (mut sys, id, kind) = job.await;
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            let metrics = cx
                .background_executor()
                .spawn(async move {
                    sys.refresh_processes_specifics(sysinfo::ProcessesToUpdate::Some(&[id]), kind);
                    sys.process(id).map(|p| (p.cpu_usage(), p.memory()))
                })
                .await;
            let _ = owner.update(cx, |s, cx| {
                s.cpu = metrics;
                s.sample = None;
                cx.notify();
            });
        }));
    }
}

impl Render for Lab {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refresh = w.refresh_interval(cx);
        let budget = ui::motion::FrameRate::current(cx).interval(refresh);
        let tick = refresh.unwrap_or(budget).as_secs_f64();
        // A fractional target can legitimately span one extra display tick.
        let limit = ((budget.as_secs_f64() / tick).ceil() + 0.5) * tick;
        let speeds = [1., 0.5, 0.25];
        let now = cx.background_executor().now();
        if let Some((start, offset)) = self.play {
            let elapsed = now
                .saturating_duration_since(start)
                .mul_f64(speeds[self.speed]);
            self.time = (elapsed.as_millis() as u64 + offset).min(END);
            if let Some(prev) = self.last {
                let ms = now.saturating_duration_since(prev).as_secs_f32() * 1000.;
                if ms > 0. {
                    self.frame_ms = ms;
                }
                if f64::from(ms) > limit * 1000. {
                    self.slow += 1;
                }
            }
            self.last = Some(now);
            if self.time == END || cx.reduce_motion() {
                self.play = None;
            } else {
                ui::motion::request_frame(w, cx);
            }
        }
        let ms = Duration::from_millis;
        let at = ms(self.time);
        let curve = CURVES[self.curve];
        let x = Track::new(0.)
            .to(1., ms(1000), curve)
            .hold(ms(200))
            .to(0., ms(1000), curve)
            .at(at);
        let opacity = Track::new(0.55)
            .to(1., ms(300), Curve::Fluent)
            .hold(ms(1600))
            .to(0.55, ms(300), Curve::Fluent)
            .at(at);
        let p = ui::Palette::current(cx);
        let playing = self.play.is_some();
        let stats = self
            .cpu
            .map(|(cpu, mem)| {
                local_fmt!(
                    "CPU {cpu:.1}%　内存 {:.1} MiB",
                    "CPU {cpu:.1}%   Memory {:.1} MiB",
                    mem as f64 / 1048576.
                )
            })
            .unwrap_or_else(|| tr("仅采样当前进程").to_owned());
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(p.layer)
            .border_1()
            .border_color(p.stroke)
            .p_4()
            .rounded(ui::design::radius::group())
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Select::new("curve")
                            .label(tr("曲线"))
                            .item("fluent", "Fluent")
                            .item("spring", tr("阻尼弹簧"))
                            .item("bezier", tr("贝塞尔"))
                            .selected(["fluent", "spring", "bezier"][self.curve])
                            .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                                s.curve = match v.as_ref() {
                                    "spring" => 1,
                                    "bezier" => 2,
                                    _ => 0,
                                };
                                cx.notify();
                            })),
                    )
                    .child(
                        Select::new("speed")
                            .label(tr("预览速度"))
                            .items(["1×", "0.5×", "0.25×"])
                            .selected(["1×", "0.5×", "0.25×"][self.speed])
                            .on_change(cx.listener(|s, v: &SharedString, _, cx| {
                                s.speed = match v.as_ref() {
                                    "0.5×" => 1,
                                    "0.25×" => 2,
                                    _ => 0,
                                };
                                if s.play.is_some() {
                                    s.play = Some((cx.background_executor().now(), s.time));
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lab-back")
                            .label("−16 ms")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.advance(-16);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lab-play")
                            .variant(Tone::Accent)
                            .label(if playing { tr("暂停") } else { tr("播放") })
                            .disabled(cx.reduce_motion())
                            .on_click(cx.listener(|s, _, _, cx| {
                                if s.play.is_some() {
                                    s.advance(0)
                                } else {
                                    s.start(cx)
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lab-step")
                            .label("+16 ms")
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.advance(16);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("lab-reset")
                            .label(tr("复位"))
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.advance(-(END as i64));
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .h(px(36.))
                    .w_full()
                    .relative()
                    .rounded(ui::design::radius::control())
                    .bg(p.hover)
                    .child(
                        div()
                            .absolute()
                            .top(px(6.))
                            .left(relative(0.14 + 0.65 * x))
                            .debug_selector(|| "lab-marker".into())
                            .size(px(24.))
                            .rounded_full()
                            .bg(p.accent)
                            .opacity(opacity),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .child(local_fmt!(
                        "{} / {END} ms　绘制间隔 {:.1} ms　目标 {:.1} ms　慢帧 {}",
                        "{} / {END} ms   Interval {:.1} ms   Target {:.1} ms   Slow frames {}",
                        self.time,
                        self.frame_ms,
                        budget.as_secs_f32() * 1000.,
                        self.slow
                    ))
                    .child(div().flex_1())
                    .child(stats)
                    .child(
                        Button::new("sample-process")
                            .label(if self.sample.is_some() {
                                tr("采样中")
                            } else {
                                tr("采样 0.5 s")
                            })
                            .small()
                            .disabled(self.sample.is_some())
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.sample_process(cx);
                                cx.notify();
                            })),
                    ),
            )
    }
}
