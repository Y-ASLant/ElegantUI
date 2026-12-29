//! Local files, activity timelines, and an anchored, controlled product tour.
use super::*;
use crate::theme;
use crate::{design, i18n::labels};
use std::{cell::Cell, path::PathBuf};

#[derive(IntoElement)]
pub struct FileDropZone {
    id: ElementId,
    label: SharedString,
    progress: Option<f32>,
    error: Option<SharedString>,
    change: Option<Callback<[PathBuf]>>,
    browse: Option<Callback<ClickEvent>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl FileDropZone {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: labels().select.into(),
            progress: None,
            error: None,
            change: None,
            browse: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn label(mut self, v: impl Into<SharedString>) -> Self {
        self.label = v.into();
        self
    }
    pub fn progress(mut self, v: f32) -> Self {
        self.progress = Some(v);
        self
    }
    pub fn error(mut self, v: impl Into<SharedString>) -> Self {
        self.error = Some(v.into());
        self
    }
    /// Host decides how to browse. No paths are read or uploaded by this control.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.browse = Some(Rc::new(f));
        self
    }
    pub fn on_change(mut self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for FileDropZone {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::for_inset(w, cx);
        let tint = if self.error.is_some() {
            p.danger
        } else {
            p.stroke_strong
        };
        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .p_3()
            .min_h(height(self.size) * 2.)
            .rounded(design::radius::surface())
            .border_1()
            .border_color(tint)
            .bg(p.layer)
            .when(!self.disabled, |d| {
                d.drag_over::<ExternalPaths>(move |s, _, _, _| {
                    s.bg(p.accent.opacity(0.10)).border_color(p.accent)
                })
                .on_drop(move |files: &ExternalPaths, w, cx| {
                    if let Some(f) = &self.change
                        && !files.paths().is_empty()
                    {
                        f(files.paths(), w, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .child(
                Button::new("browse-files")
                    .with_size(self.size)
                    .icon("DocumentIcon")
                    .variant(Tone::Ghost)
                    .label(self.label)
                    .disabled(self.disabled || self.browse.is_none())
                    .when_some(self.browse, |b, f| {
                        b.on_click(move |ev, w, cx| f(ev, w, cx))
                    }),
            )
            .when_some(self.error, |d, error| {
                d.child(div().text_color(p.danger).child(error))
            })
            .when_some(self.progress, |d, progress| {
                d.child(Progress::new("file-progress").value(progress))
            })
    }
}

#[derive(Clone)]
pub struct TimelineItem {
    key: SharedString,
    title: SharedString,
    detail: SharedString,
    timestamp: SharedString,
    status: Status,
}
impl TimelineItem {
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            detail: "".into(),
            timestamp: "".into(),
            status: Status::Neutral,
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = text.into();
        self
    }
    pub fn timestamp(mut self, text: impl Into<SharedString>) -> Self {
        self.timestamp = text.into();
        self
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}
#[derive(IntoElement)]
pub struct Timeline {
    id: ElementId,
    items: Vec<TimelineItem>,
    expanded: Vec<SharedString>,
    change: Option<Callback<[SharedString]>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Timeline {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            expanded: vec![],
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn expanded(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.expanded = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Timeline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let h = height(self.size);
        let total = self.items.len();
        let keys = Rc::new(self.expanded);
        let gap = design::space::scaled(design::space::COMPACT);
        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .gap(gap)
            .children(self.items.into_iter().enumerate().map(|(i, item)| {
                let current = keys.clone();
                let change = self.change.clone();
                let key = item.key;
                let tint = match item.status {
                    Status::Success => p.success,
                    Status::Warning => p.warning,
                    Status::Error => p.danger,
                    Status::Busy => p.accent,
                    Status::Neutral => p.muted,
                };
                div()
                    .flex()
                    .gap_2()
                    .w_full()
                    .child(
                        div()
                            .relative()
                            .w(px(12.))
                            .flex_shrink_0()
                            .when(i + 1 < total, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        .left(px(5.))
                                        .top(h / 2.)
                                        .bottom(-h / 2. - gap)
                                        .w(px(1.))
                                        .bg(p.stroke_strong),
                                )
                            })
                            .child(
                                div()
                                    .absolute()
                                    .top(h / 2. - px(4.))
                                    .left(px(2.))
                                    .size(px(8.))
                                    .rounded_full()
                                    .bg(tint),
                            ),
                    )
                    .child(
                        div()
                            .pt((h - design::typography::caption() * 1.4) / 2.)
                            .text_size(design::typography::caption())
                            .text_color(p.muted)
                            .child(item.timestamp),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            Collapsible::new(key.clone())
                                .label(item.title)
                                .content(item.detail)
                                .open(current.contains(&key))
                                .with_size(self.size)
                                .disabled(self.disabled)
                                .on_change(move |v, w, cx| {
                                    let mut next = current.as_ref().clone();
                                    next.retain(|k| k != &key);
                                    if *v {
                                        next.push(key.clone())
                                    }
                                    if let Some(f) = &change {
                                        f(&next, w, cx);
                                    }
                                }),
                        ),
                    )
            }))
    }
}

/// Keep a step in the view model. Attach its anchor to the actual UI, even
/// outside the tour's own layout subtree.
#[derive(Clone)]
pub struct TourStep {
    title: SharedString,
    body: SharedString,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}
impl TourStep {
    pub fn new(title: impl Into<SharedString>, body: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            bounds: Rc::default(),
        }
    }
    pub fn target(&self, child: impl IntoElement) -> Div {
        let bounds = self.bounds.clone();
        div().relative().child(child).child(
            canvas(
                move |b, w, _| {
                    if bounds.replace(Some(b)) != Some(b) {
                        w.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }
}

#[derive(IntoElement)]
pub struct Tour {
    id: ElementId,
    steps: Vec<TourStep>,
    step: Option<usize>,
    change: Option<Callback<Option<usize>>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Tour {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            steps: vec![],
            step: None,
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn item(mut self, step: TourStep) -> Self {
        self.steps.push(step);
        self
    }
    pub fn items(mut self, steps: impl IntoIterator<Item = TourStep>) -> Self {
        self.steps.extend(steps);
        self
    }
    pub fn current(mut self, index: Option<usize>) -> Self {
        self.step = index;
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Tour {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(index) = self
            .step
            .filter(|i| !self.disabled && *i < self.steps.len())
        else {
            return div().into_any_element();
        };
        let step = &self.steps[index];
        let Some(rect) = step.bounds.get() else {
            return div().into_any_element();
        };
        let p = Palette::current(cx);
        let vp = w.viewport_size();
        let space = px(12.);
        let width = px(296.).min(vp.width - space * 2.).max(px(1.));
        let left =
            (rect.center().x - width / 2.).clamp(space, (vp.width - width - space).max(space));
        let top = if rect.bottom() + px(170.) <= vp.height {
            rect.bottom() + space
        } else {
            (rect.top() - px(160.)).max(space)
        };
        let next = (index + 1 < self.steps.len()).then_some(index + 1);
        let state = w.use_keyed_state((self.id.clone(), "tour-focus"), cx, |w, cx| {
            let old = w.focused(cx);
            let focus = cx.focus_handle();
            focus.focus(w, cx);
            (focus, old)
        });
        let (focus, old) = state.read(cx).clone();
        let action = move |at: Option<usize>, w: &mut Window, cx: &mut App| {
            if at.is_none()
                && let Some(old) = &old
            {
                old.focus(w, cx);
            }
            if let Some(f) = &self.change {
                f(&at, w, cx);
            }
        };
        let back = action.clone();
        let forward = action.clone();
        let close = action.clone();
        let bubble = div()
            .absolute()
            .top(top)
            .left(left)
            .w(width)
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .rounded(design::radius::surface())
            .border_1()
            .border_color(p.stroke_strong)
            .bg(widgets::solid(p.flyout))
            .shadow(design::elevation::flyout_shadow(p.dark))
            .child(
                div()
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(step.title.clone()),
            )
            .child(div().text_color(p.muted).child(step.body.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .child(format!("{} / {}", index + 1, self.steps.len())),
                    )
                    .child(
                        Button::new("tour-back")
                            .with_size(self.size)
                            .label("←")
                            .disabled(index == 0)
                            .on_click(move |_, w, cx| back(index.checked_sub(1), w, cx)),
                    )
                    .child(
                        Button::new("tour-next")
                            .with_size(self.size)
                            .variant(Tone::Accent)
                            .label(if next.is_some() { "→" } else { labels().done })
                            .on_click(move |_, w, cx| forward(next, w, cx)),
                    )
                    .child(
                        Button::new("tour-close")
                            .variant(Tone::Ghost)
                            .with_size(self.size)
                            .label("×")
                            .on_click(move |_, w, cx| close(None, w, cx)),
                    ),
            );
        let b = rect.dilate(px(5.));
        let l = b.left().clamp(px(0.), vp.width);
        let r = b.right().clamp(px(0.), vp.width);
        let t = b.top().clamp(px(0.), vp.height);
        let bottom = b.bottom().clamp(px(0.), vp.height);
        let layer = div()
            .id(self.id)
            .track_focus(&focus)
            .occlude()
            .w(vp.width)
            .h(vp.height)
            .role(Role::Dialog)
            .aria_label(step.title.clone())
            .capture_key_down(move |ev, w, cx| {
                match ev.keystroke.key.as_str() {
                    "escape" => action(None, w, cx),
                    "enter" | "right" => action(next, w, cx),
                    "left" if index > 0 => action(Some(index - 1), w, cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
            .children(
                [
                    (px(0.), px(0.), vp.width, t),
                    (px(0.), bottom, vp.width, vp.height - bottom),
                    (px(0.), t, l, bottom - t),
                    (r, t, vp.width - r, bottom - t),
                ]
                .into_iter()
                .map(|(x, y, width, h)| {
                    div()
                        .absolute()
                        .top(y)
                        .left(x)
                        .w(width)
                        .h(h)
                        .bg(theme::token("scrim", p.dark))
                }),
            )
            .child(
                div()
                    .absolute()
                    .left(l)
                    .top(t)
                    .w(r - l)
                    .h(bottom - t)
                    .border_2()
                    .border_color(p.accent)
                    .rounded(design::radius::group()),
            )
            .child(bubble);
        deferred(anchored().position(Point::default()).child(layer))
            .with_priority(base::POPUP_PRIORITY + 3)
            .into_any_element()
    }
}
