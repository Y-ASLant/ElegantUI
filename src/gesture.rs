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
#[derive(Clone, Copy, PartialEq)]
enum Pointer {
    Mouse,
    Touch,
}

#[derive(Clone, Copy)]
struct Grab {
    source: Pointer,
    origin: Point<Pixels>,
    bounds: Bounds<Pixels>,
}

type DragHandler = Rc<dyn Fn(Drag, &mut Window, &mut App)>;

#[derive(Default)]
struct Capture {
    grab: Cell<Option<Grab>>,
    escape: RefCell<Option<Subscription>>,
}
impl Capture {
    fn take(&self) -> Option<Grab> {
        let captured = self.grab.take()?;
        self.escape.borrow_mut().take();
        Some(captured)
    }

    fn begin(self: &Rc<Self>, grab: Grab, notify: &DragHandler, w: &mut Window, cx: &mut App) {
        if self.grab.get().is_some() {
            return;
        }
        self.grab.set(Some(grab));
        let owner = w.window_handle().window_id();
        let capture = Rc::downgrade(self);
        let cancel = notify.clone();
        *self.escape.borrow_mut() = Some(cx.intercept_keystrokes(move |key, w, cx| {
            if key.keystroke.key == "escape"
                && w.window_handle().window_id() == owner
                && let Some(grab) = capture.upgrade().and_then(|s| s.take())
            {
                cancel(grab.event(Phase::Cancel, w.mouse_position()), w, cx);
                cx.stop_propagation();
            }
        }));
        if grab.source == Pointer::Touch {
            // Claim only gestures starting inside this handle. A pan elsewhere
            // must remain available to the nearest scrollable ancestor.
            w.prevent_default();
        }
        notify(grab.event(Phase::Start, grab.origin), w, cx);
        cx.stop_propagation();
    }

    fn update(
        &self,
        source: Pointer,
        phase: Phase,
        position: Point<Pixels>,
        notify: &DragHandler,
        w: &mut Window,
        cx: &mut App,
    ) {
        let Some(grab) = self.grab.get().filter(|grab| grab.source == source) else {
            return;
        };
        if matches!(phase, Phase::End | Phase::Cancel) {
            self.take();
        }
        notify(grab.event(phase, position), w, cx);
        cx.stop_propagation();
    }
}

impl Grab {
    fn event(self, phase: Phase, position: Point<Pixels>) -> Drag {
        Drag {
            phase,
            position,
            origin: self.origin,
            bounds: self.bounds,
        }
    }
}

/// A drag handle shared by mouse and touch. Moving outside keeps the grab.
/// A lost press, platform cancellation or Escape rolls back without committing.
pub fn grip(
    id: impl Into<ElementId>,
    w: &mut Window,
    cx: &mut App,
    callback: impl Fn(Drag, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let capture = w
        .use_keyed_state((id.clone(), "grab"), cx, |_, _| Rc::new(Capture::default()))
        .read(cx)
        .clone();
    let bounds = Rc::new(Cell::new(Bounds::<Pixels>::default()));
    let measured = bounds.clone();
    let callback: DragHandler = Rc::new(callback);
    let begin = callback.clone();
    let pressed = capture.clone();
    div()
        .id(id)
        .size_full()
        .relative()
        .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
            pressed.begin(
                Grab {
                    source: Pointer::Mouse,
                    origin: ev.position,
                    bounds: bounds.get(),
                },
                &begin,
                w,
                cx,
            );
        })
        .child(
            canvas(
                move |b, w, _| {
                    measured.set(b);
                    w.insert_hitbox(b, HitboxBehavior::Normal)
                },
                move |bounds, hitbox, w, _| {
                    let touch = capture.clone();
                    let change = callback.clone();
                    let hitbox = hitbox.clone();
                    w.on_mouse_event(move |ev: &TouchDragEvent, phase, w, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        let next = match ev.phase {
                            TouchPhase::Started => {
                                if !w.default_prevented()
                                    && bounds.contains(&ev.start_position)
                                    && hitbox.is_hovered(w)
                                {
                                    touch.begin(
                                        Grab {
                                            source: Pointer::Touch,
                                            origin: ev.start_position,
                                            bounds,
                                        },
                                        &change,
                                        w,
                                        cx,
                                    );
                                }
                                return;
                            }
                            TouchPhase::Moved => Phase::Move,
                            TouchPhase::Ended => Phase::End,
                            TouchPhase::Cancelled => Phase::Cancel,
                        };
                        if touch
                            .grab
                            .get()
                            .is_some_and(|g| g.origin == ev.start_position)
                        {
                            touch.update(Pointer::Touch, next, ev.position, &change, w, cx);
                        }
                    });
                    let motion = capture.clone();
                    let notify = callback.clone();
                    w.on_mouse_event(move |ev: &MouseMoveEvent, phase, w, cx| {
                        if phase == DispatchPhase::Capture {
                            let next = if ev.pressed_button == Some(MouseButton::Left) {
                                Phase::Move
                            } else {
                                Phase::Cancel
                            };
                            motion.update(Pointer::Mouse, next, ev.position, &notify, w, cx);
                        }
                    });
                    w.on_mouse_event(move |ev: &MouseUpEvent, phase, w, cx| {
                        if phase == DispatchPhase::Capture && ev.button == MouseButton::Left {
                            capture.update(
                                Pointer::Mouse,
                                Phase::End,
                                ev.position,
                                &callback,
                                w,
                                cx,
                            );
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
/// Tab to it and press Left or Right to resize. Shift adjusts by one pixel.
pub fn split(
    id: &'static str,
    p: Palette,
    w: &mut Window,
    cx: &mut App,
    resize: impl Fn(Drag, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let move_divider = Rc::new(resize);
    let pointer = move_divider.clone();
    let labels = crate::i18n::labels();
    grip(id, w, cx, move |event, w, cx| pointer(event, w, cx))
        .debug_selector(move || format!("divider-{id}"))
        .role(Role::Splitter)
        .aria_label(labels.splitter)
        .aria_description(labels.splitter_keys)
        .tab_index(0)
        .focus_visible(move |style| style.shadow(crate::widgets::keyboard_outline(p)))
        .on_key_down(move |event, w, cx| {
            let modifiers = event.keystroke.modifiers;
            if modifiers.control || modifiers.alt || modifiers.platform {
                return;
            }
            let step = if modifiers.shift { px(1.) } else { px(8.) };
            let offset = match event.keystroke.key.as_str() {
                "left" => -step,
                "right" => step,
                _ => return,
            };
            let start = Drag {
                phase: Phase::Start,
                origin: Point::default(),
                position: Point::default(),
                bounds: Bounds::default(),
            };
            move_divider(start, w, cx);
            move_divider(
                Drag {
                    phase: Phase::End,
                    position: point(offset, px(0.)),
                    ..start
                },
                w,
                cx,
            );
            cx.stop_propagation();
        })
        .w(px(10.))
        .flex_shrink_0()
        .flex()
        .justify_center()
        .cursor(CursorStyle::ResizeLeftRight)
        .hover(move |s| s.bg(p.accent.opacity(0.12)))
        .child(div().w(px(1.)).h_full().bg(p.stroke_strong))
}
