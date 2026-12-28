//! Identity and content states. GPUI Kit resolves images and handles fallbacks.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
use gpui_kit::component::{avatar, empty};

#[derive(IntoElement)]
pub struct Avatar {
    placeholder: Option<gpui_kit::component::Icon>,
    id: ElementId,
    name: SharedString,
    source: Option<ImageSource>,
    status: Option<Status>,
    click: Option<Callback<ClickEvent>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl Avatar {
    pub fn placeholder(mut self, icon: impl Into<gpui_kit::component::Icon>) -> Self {
        self.placeholder = Some(icon.into());
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: "".into(),
            placeholder: None,
            source: None,
            status: None,
            click: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }
    pub fn src(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = Some(source.into());
        self
    }
    pub fn status(mut self, status: Status) -> Self {
        self.status = Some(status);
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Avatar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let size = height(self.size);
        let portrait = avatar::Avatar::new()
            .with_size(size)
            .placeholder(
                self.placeholder
                    .unwrap_or_else(|| crate::icon("UserIcon", p.muted).size(size * 0.55)),
            )
            .when(!self.name.trim().is_empty(), |a| a.name(self.name.clone()))
            .when_some(self.source, |a, src| a.src(src));
        let face = div()
            .size(size)
            .relative()
            .flex_shrink_0()
            .child(portrait)
            .when_some(self.status, |d, status| {
                let color = match status {
                    Status::Success => p.success,
                    Status::Warning => p.warning,
                    Status::Error => p.danger,
                    Status::Busy => p.accent,
                    Status::Neutral => p.faint,
                };
                d.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .right_0()
                        .size((size * 0.32).clamp(px(8.), px(16.)))
                        .rounded_full()
                        .border_2()
                        .border_color(p.raised)
                        .bg(color),
                )
            });
        if let Some(click) = self.click {
            let response = action::Response::sample(&self.id, self.disabled, w, cx);
            let opacity = 1. - 0.12 * response.hover - 0.18 * response.press;
            response
                .bind(base::Button::new(self.id))
                .size(size)
                .rounded_full()
                .disabled(self.disabled)
                .accessibility_label(if self.name.is_empty() {
                    labels().avatar.into()
                } else {
                    self.name
                })
                .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
                .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                .when(!self.disabled, |b| b.opacity(opacity))
                .child(face)
                .on_click(move |event, w, cx| click(event, w, cx))
                .into_any_element()
        } else {
            face.id(self.id)
                .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
                .into_any_element()
        }
    }
}

/// A reusable zero-results view. The optional action belongs to the host.
#[derive(IntoElement)]
pub struct Empty {
    header: Option<empty::EmptyHeader>,
    content: Option<empty::EmptyContent>,
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    glyph: Option<SharedString>,
    action: Option<AnyElement>,
    pub(super) size: ControlSize,
}
impl Empty {
    pub fn header(mut self, header: empty::EmptyHeader) -> Self {
        self.header = Some(header);
        self
    }
    pub fn content(mut self, content: empty::EmptyContent) -> Self {
        self.content = Some(content);
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: labels().empty.into(),
            header: None,
            content: None,
            description: None,
            glyph: None,
            action: None,
            size: ControlSize::Medium,
        }
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = Some(name.into());
        self
    }
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}
impl RenderOnce for Empty {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let h = height(self.size);
        div().id(self.id).w_full().flex().child(
            empty::Empty::new()
                .gap(design::space::inside(design::space::ICON_TEXT))
                .p_0()
                .text_color(p.ink)
                .when_else(
                    self.header.is_some(),
                    |d| d.children(self.header),
                    |d| {
                        d.when_some(self.glyph, |d, name| {
                            d.child(crate::icon(&name, p.faint).size(h * 0.8))
                        })
                        .child(
                            div()
                                .text_size(design::typography::label())
                                .font_weight(theme::LABEL_WEIGHT)
                                .child(self.title),
                        )
                        .when_some(self.description, |d, text| {
                            d.child(
                                div()
                                    .text_size(design::typography::caption())
                                    .text_color(p.muted)
                                    .child(text),
                            )
                        })
                    },
                )
                .children(self.content)
                .children(self.action),
        )
    }
}

/// Static under reduced motion. A single canvas drives all visible placeholder lines.
#[derive(IntoElement)]
pub struct Skeleton {
    secondary: bool,
    id: ElementId,
    lines: usize,
    avatar: bool,
    loading: bool,
    content: Option<AnyElement>,
    pub(super) size: ControlSize,
}
impl Skeleton {
    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            lines: 1,
            secondary: false,
            avatar: false,
            loading: true,
            content: None,
            size: ControlSize::Medium,
        }
    }
    pub fn lines(mut self, count: usize) -> Self {
        self.lines = count.max(1);
        self
    }
    pub fn avatar(mut self, visible: bool) -> Self {
        self.avatar = visible;
        self
    }
    pub fn loading(mut self, value: bool) -> Self {
        self.loading = value;
        self
    }
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}
impl RenderOnce for Skeleton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        if !self.loading {
            return reveal(
                id.clone(),
                div().id(id).w_full().children(self.content),
                w,
                cx,
            );
        }
        let p = Palette::current(cx);
        let clock = crate::motion::LoopClock::new(&id, true, w, cx);
        let avatar = if self.avatar {
            height(self.size)
        } else {
            px(0.)
        };
        let line = (height(self.size) * 0.31).round().max(px(4.));
        let gap = px(7.);
        let total = (line + gap) * self.lines as f32 - gap;
        div()
            .id(id)
            .w_full()
            .h(total.max(avatar))
            .flex_shrink_0()
            .role(Role::Status)
            .aria_label(labels().loading)
            .child(
                canvas(
                    |_, _, _| {},
                    move |b, _, w, cx| {
                        let clip = w.content_mask().bounds;
                        if !b.intersects(&clip) || b.size.width <= px(0.) {
                            return;
                        }
                        let alpha = clock.elapsed(w, cx).map_or(0.13, |elapsed| {
                            0.13 + 0.035 * (elapsed.as_secs_f32() * std::f32::consts::PI).cos()
                        });
                        let alpha = if self.secondary { alpha * 0.55 } else { alpha };
                        let mut left = b.left();
                        if self.avatar {
                            let side = avatar.min(b.size.width);
                            let bounds = Bounds::new(
                                point(left, b.center().y - side / 2.),
                                size(side, side),
                            );
                            w.paint_quad(quad(
                                bounds,
                                side / 2.,
                                p.ink.opacity(alpha),
                                px(0.),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                            left += side + px(10.);
                        }
                        let room = b.right() - left;
                        if room <= px(0.) {
                            return;
                        }
                        let top = b.center().y - total / 2.;
                        let first = ((f32::from(clip.top() - top) / f32::from(line + gap))
                            .floor()
                            .max(0.)) as usize;
                        for i in first..self.lines {
                            let y = top + (line + gap) * i as f32;
                            if y >= clip.bottom() {
                                break;
                            }
                            let width = if self.lines > 1 && i + 1 == self.lines {
                                room * 0.64
                            } else {
                                room
                            };
                            let bounds = Bounds::new(point(left, y), size(width, line));
                            w.paint_quad(quad(
                                bounds,
                                px(3.),
                                p.ink.opacity(alpha),
                                px(0.),
                                transparent_black(),
                                BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}
