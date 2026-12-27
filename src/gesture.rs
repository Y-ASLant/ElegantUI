//! Drag handles shared by pane dividers, column edges, reorder grips and time ranges.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Start,
    Move,
    End,
    Cancel,
}
#[derive(Clone, Copy)]
pub struct Drag {
    phase: Phase,
    origin: Point<Pixels>,
    position: Point<Pixels>,
    bounds: Bounds<Pixels>,
}
impl Drag {
    pub fn phase(self) -> Phase {
        self.phase
    }
    pub fn position(self) -> Point<Pixels> {
        self.position
    }
    pub fn delta(self) -> Point<Pixels> {
        self.position - self.origin
    }
    pub fn vertical(self) -> f32 {
        (f32::from(self.position.y - self.bounds.top())
            / f32::from(self.bounds.size.height).max(1.))
        .clamp(0., 1.)
    }
    pub fn fraction(self) -> f32 {
        (f32::from(self.position.x - self.bounds.left())
            / f32::from(self.bounds.size.width).max(1.))
        .clamp(0., 1.)
    }
    pub fn start_fraction(self) -> f32 {
        Self {
            position: self.origin,
            ..self
        }
        .fraction()
    }
}
#[derive(Default)]
struct Capture {
    origin: Cell<Option<(Point<Pixels>, Bounds<Pixels>)>>,
    escape: RefCell<Option<Subscription>>,
}
impl Capture {
    fn take(&self) -> Option<(Point<Pixels>, Bounds<Pixels>)> {
        let captured = self.origin.take()?;
        self.escape.borrow_mut().take();
        Some(captured)
    }
}
/// A full-size handle. Once grabbed, it follows the pointer outside its initial bounds.
pub fn grip(
    id: impl Into<ElementId>,
    w: &mut Window,
    cx: &mut App,
    callback: impl Fn(Drag, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let start = w
        .use_keyed_state((id.clone(), "grab"), cx, |_, _| Rc::new(Capture::default()))
        .read(cx)
        .clone();
    let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let measured = bounds.clone();
    let callback = Rc::new(callback);
    let begin = callback.clone();
    let pressed = start.clone();
    div()
        .id(id)
        .size_full()
        .relative()
        .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
            let bounds = bounds.get();
            pressed.origin.set(Some((ev.position, bounds)));
            let owner = w.window_handle().window_id();
            let capture = Rc::downgrade(&pressed);
            let cancel = begin.clone();
            *pressed.escape.borrow_mut() = Some(cx.intercept_keystrokes(move |key, w, cx| {
                if key.keystroke.key == "escape"
                    && w.window_handle().window_id() == owner
                    && let Some((origin, bounds)) = capture.upgrade().and_then(|s| s.take())
                {
                    cancel(
                        Drag {
                            phase: Phase::Cancel,
                            origin,
                            position: w.mouse_position(),
                            bounds,
                        },
                        w,
                        cx,
                    );
                    cx.stop_propagation();
                }
            }));
            begin(
                Drag {
                    phase: Phase::Start,
                    origin: ev.position,
                    position: ev.position,
                    bounds,
                },
                w,
                cx,
            );
            cx.stop_propagation();
        })
        .child(
            canvas(
                move |b, _, _| measured.set(b),
                move |_, _, w, _| {
                    let motion = start.clone();
                    let notify = callback.clone();
                    w.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture {
                            return;
                        }
                        if let Some((origin, bounds)) = motion.origin.get() {
                            let phase = if ev.pressed_button == Some(MouseButton::Left) {
                                Phase::Move
                            } else {
                                motion.take();
                                Phase::Cancel
                            };
                            notify(
                                Drag {
                                    phase,
                                    origin,
                                    position: ev.position,
                                    bounds,
                                },
                                window,
                                cx,
                            );
                            cx.stop_propagation();
                        }
                    });
                    w.on_mouse_event(move |ev: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture
                            && ev.button == MouseButton::Left
                            && let Some((origin, bounds)) = start.take()
                        {
                            callback(
                                Drag {
                                    phase: Phase::End,
                                    origin,
                                    position: ev.position,
                                    bounds,
                                },
                                window,
                                cx,
                            );
                            cx.stop_propagation();
                        }
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
}

/// A draggable right pane. Width stays within the supplied range while the window resizes.
#[derive(Clone)]
pub struct Divider {
    width: f32,
    range: std::ops::RangeInclusive<f32>,
    start: f32,
}
impl Divider {
    pub fn new(width: f32, min: f32, max: f32) -> Self {
        Self {
            width: width.clamp(min, max.max(min)),
            range: min..=max.max(min),
            start: width,
        }
    }
    pub fn width(&self) -> Pixels {
        px(self.width)
    }
    pub fn nudge(&mut self, by: f32) {
        self.width = (self.width + by).clamp(*self.range.start(), *self.range.end());
    }
    pub fn drag(&mut self, event: Drag) {
        match event.phase {
            Phase::Start => self.start = self.width,
            Phase::Cancel => self.width = self.start,
            _ => {
                self.width = self.start;
                self.nudge(-f32::from(event.delta().x));
            }
        }
    }
}

/// Divider with a wide hit target and a one-pixel resting line.
pub fn split(
    id: &'static str,
    p: Palette,
    w: &mut Window,
    cx: &mut App,
    resize: impl Fn(Drag, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    grip(id, w, cx, resize)
        .debug_selector(move || format!("divider-{id}"))
        .w(px(10.))
        .flex_shrink_0()
        .flex()
        .justify_center()
        .cursor(CursorStyle::ResizeLeftRight)
        .hover(move |s| s.bg(p.accent.opacity(0.12)))
        .child(div().w(px(1.)).h_full().bg(p.stroke_strong))
}
