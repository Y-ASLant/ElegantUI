//! Compact indicators and inline feedback using the same palette as window notices.
use super::*;
use crate::i18n::labels;
use crate::theme;

fn tone(status: Status, p: Palette) -> Hsla {
    match status {
        Status::Busy => p.accent,
        Status::Success => p.success,
        Status::Warning => p.warning,
        Status::Error => p.danger,
        Status::Neutral => p.muted,
    }
}

/// A numeric indicator or a dot. Use `inline(true)` beside a text child.
#[derive(IntoElement)]
pub struct Badge {
    inline: bool,
    color: Option<Hsla>,
    glyph: Option<SharedString>,
    count: Option<usize>,
    max: usize,
    show_zero: bool,
    status: Status,
    child: Option<AnyElement>,
    pub(super) size: ControlSize,
}
impl Default for Badge {
    fn default() -> Self {
        Self {
            color: None,
            glyph: None,
            count: None,
            inline: false,
            max: 99,
            show_zero: false,
            status: Status::Error,
            child: None,
            size: ControlSize::Medium,
        }
    }
}
impl Badge {
    pub fn new() -> Self {
        Self::default()
    }
    /// Reserve space beside the child instead of covering its trailing corner.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }
    pub fn count(mut self, value: usize) -> Self {
        self.glyph = None;
        self.count = Some(value);
        self
    }
    pub fn dot(mut self) -> Self {
        self.glyph = None;
        self.count = None;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.count = None;
        self.glyph = Some(name.into());
        self
    }
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }
    pub fn show_zero(mut self, visible: bool) -> Self {
        self.show_zero = visible;
        self
    }
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}
impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let attached = self.child.is_some() && !self.inline;
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let scale = (f32::from(height(self.size)) / 32.).clamp(0.8, 1.4);
        let h = px(if self.count.is_some() || self.glyph.is_some() {
            18.
        } else {
            8.
        }) * scale;
        let custom = control_color(self.color);
        let fill = custom.unwrap_or_else(|| tone(self.status, p));
        let ink = match self.status {
            Status::Error if custom.is_none() => p.on_danger,
            Status::Busy if custom.is_none() => p.on_accent,
            _ => theme::legible_ink(fill, p.background),
        };
        let mark = div()
            .id("badge-mark")
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .h(h)
            .min_w(h)
            .flex_shrink_0()
            .text_size(crate::design::typography::compact_label(
                self.size,
                crate::design::typography::detail(),
            ))
            .line_height(relative(1.))
            .font_weight(theme::LABEL_WEIGHT)
            .text_color(ink)
            .bg(fill)
            .when_some(self.glyph, |d, name| {
                d.aria_label(crate::i18n::icon_label(Some(&name)))
                    .child(crate::icon(&name, ink).size(h * 0.7))
            })
            .when(attached, |d| {
                d.absolute().top(-h * 0.45).when_else(
                    rtl,
                    |d| d.left(-h * 0.6),
                    |d| d.right(-h * 0.6),
                )
            })
            .when_some(self.count, |d, count| {
                d.px(crate::design::space::inside(
                    crate::design::space::ICON_TEXT,
                ))
                .aria_label(count.to_string())
                .child(if count > self.max {
                    format!("{}+", self.max)
                } else {
                    count.to_string()
                })
            });
        div()
            .relative()
            .flex()
            .items_center()
            .when(self.inline, |d| {
                d.min_w_0()
                    .gap(crate::design::space::scaled(
                        crate::design::space::ICON_TEXT,
                    ))
                    .when(rtl, |d| d.flex_row_reverse())
            })
            .children(self.child)
            .when(self.count != Some(0) || self.show_zero, |d| d.child(mark))
    }
}

#[derive(IntoElement)]
pub struct Tag {
    kit_variant: Option<tag::TagVariant>,
    color: Option<Hsla>,
    radius: Option<Pixels>,
    outline: bool,
    id: ElementId,
    text: SharedString,
    status: Status,
    remove: Option<Callback<ClickEvent>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Tag {
    pub fn primary(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Primary)
    }
    pub fn secondary(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Secondary)
    }
    pub fn success(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Success)
    }
    pub fn warning(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Warning)
    }
    pub fn info(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Info)
    }
    pub fn danger(id: impl Into<ElementId>) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Danger)
    }
    pub fn custom(id: impl Into<ElementId>, color: Hsla, foreground: Hsla, border: Hsla) -> Self {
        Self::new(id).with_variant(tag::TagVariant::Custom {
            color,
            foreground,
            border,
        })
    }
    pub fn with_variant(mut self, variant: tag::TagVariant) -> Self {
        self.kit_variant = Some(variant);
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: "".into(),
            status: Status::Neutral,
            remove: None,
            kit_variant: None,
            color: None,
            radius: None,
            outline: false,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.text = label.into();
        self
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.kit_variant = None;
        self.status = status;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.kit_variant = None;
        self.color = Some(color.into());
        self
    }
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
    pub fn rounded(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius.max(px(0.)));
        self
    }
    pub fn rounded_full(self) -> Self {
        self.rounded(px(f32::MAX))
    }
    pub fn on_remove(
        mut self,
        remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.remove = Some(Rc::new(remove));
        self
    }
}
impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let custom = control_color(self.color);
        let color = custom.unwrap_or_else(|| tone(self.status, p));
        let neutral = custom.is_none() && self.status == Status::Neutral;
        use crate::design::{self, radius, space};
        let h = (height(self.size) - space::ICON_TEXT).max(px(20.));
        let border = design::border_width();
        let inset =
            space::scaled(space::TIGHT).min(((h - design::glyph::SMALL) / 2. - border).max(px(0.)));
        let outer = self.radius.unwrap_or_else(radius::control).min(h * 0.5);
        let name = crate::i18n::interpolate(labels().remove, &self.text);
        let colors = self.kit_variant.map(|variant| {
            use gpui_kit::component::ActiveTheme as _;
            use tag::TagVariant::*;
            let t = cx.theme();
            match variant {
                Primary => (p.accent, p.on_accent, p.accent),
                Secondary => (p.control_face, p.ink, p.stroke),
                Danger => (p.danger, p.on_danger, p.danger),
                Success => (p.success, theme::legible_ink(p.success, p.ink), p.success),
                Warning => (p.warning, theme::legible_ink(p.warning, p.ink), p.warning),
                Info => (t.info, t.info_foreground, t.info),
                Color(c) => {
                    let bg = c.scale(if p.dark { 950 } else { 50 });
                    (bg, theme::legible_ink(bg, p.ink), c.scale(500))
                }
                Custom {
                    color,
                    foreground,
                    border,
                } => (color, foreground, border),
            }
        });
        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(crate::design::space::scaled(crate::design::space::COMPACT))
            .pl(crate::design::space::scaled(crate::design::space::RELATED))
            .pr(if self.remove.is_some() {
                inset
            } else {
                space::scaled(space::RELATED)
            })
            .min_w_0()
            .h(h)
            .rounded(outer)
            .border(border)
            .border_color(if self.outline {
                color
            } else if neutral {
                p.stroke
            } else {
                color.opacity(0.24)
            })
            .bg(if self.outline {
                transparent_black()
            } else if neutral {
                p.control_face
            } else {
                color.opacity(0.11)
            })
            .text_color(p.ink)
            .when_some(colors, |d, (bg, fg, edge)| {
                d.border_color(edge)
                    .when(!self.outline, |d| d.bg(bg).text_color(fg))
            })
            .text_size(crate::design::typography::caption())
            .when(self.disabled, |d| {
                d.opacity(crate::design::opacity::DISABLED)
            })
            .child(div().min_w_0().truncate().child(self.text))
            .when_some(self.remove, |d, remove| {
                d.child(
                    base::Button::new("remove")
                        .debug_selector(|| "tag-remove".into())
                        .accessibility_label(name)
                        .disabled(self.disabled)
                        .size(h - (inset + border) * 2.)
                        .flex_shrink_0()
                        .rounded(radius::nested(outer, inset + border))
                        .when(!self.disabled, |b| {
                            b.hover(move |s| s.bg(p.hover_strong))
                                .active(move |s| s.bg(p.press))
                        })
                        .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                        .relative()
                        .map(|b| {
                            crate::icon_motion::action_icon(
                                b,
                                "DismissIcon",
                                p.ink,
                                px(12.),
                                !self.disabled,
                            )
                        })
                        .on_click(move |e, w, cx| {
                            cx.stop_propagation();
                            remove(e, w, cx);
                        }),
                )
            })
    }
}

/// An inline, caller-dismissed alert. It never takes focus or expires on a timer.
#[derive(IntoElement)]
pub struct Alert {
    glyph: Option<SharedString>,
    banner: bool,
    visible: bool,
    id: ElementId,
    message: SharedString,
    title: Option<SharedString>,
    status: Status,
    close: Option<Callback<ClickEvent>>,
    pub(super) size: ControlSize,
}
impl Alert {
    pub fn with_variant(self, variant: alert::AlertVariant) -> Self {
        self.variant(match variant {
            alert::AlertVariant::Default | alert::AlertVariant::Info => Status::Neutral,
            alert::AlertVariant::Warning => Status::Warning,
            alert::AlertVariant::Error => Status::Error,
            alert::AlertVariant::Success => Status::Success,
        })
    }
    pub fn info(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::new(id, text).variant(Status::Neutral)
    }
    pub fn warning(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::new(id, text).variant(Status::Warning)
    }
    pub fn error(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::new(id, text).variant(Status::Error)
    }
    pub fn success(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::new(id, text).variant(Status::Success)
    }

    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            title: None,
            glyph: None,
            banner: false,
            visible: true,
            status: Status::Neutral,
            close: None,
            size: ControlSize::Medium,
        }
    }
    pub fn title(mut self, value: impl Into<SharedString>) -> Self {
        self.title = Some(value.into());
        self
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = Some(name.into());
        self
    }
    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    pub fn on_close(
        mut self,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}
impl RenderOnce for Alert {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::for_inset(w, cx);
        if !self.visible {
            return div().size(px(0.)).into_any_element();
        }
        let color = if self.status == Status::Neutral {
            p.accent
        } else {
            tone(self.status, p)
        };
        let compact = self.title.is_none();
        let glyph = self.glyph.as_deref().unwrap_or(match self.status {
            Status::Success => "CheckIcon",
            Status::Error | Status::Warning => "WarningIcon",
            _ => "InfoIcon",
        });
        let pad = (height(self.size) * 0.25).clamp(px(5.), px(12.));
        let id = self.id;
        let alert = div()
            .id(id.clone())
            .role(Role::Alert)
            .relative()
            .w_full()
            .flex()
            .gap(crate::design::space::scaled(crate::design::space::FIELD))
            .when_else(compact, |d| d.items_center(), |d| d.items_start())
            .py(pad)
            .pl(crate::design::space::scaled(crate::design::space::CONTROL))
            .pr(if self.close.is_some() {
                pad
            } else {
                crate::design::space::scaled(crate::design::space::CONTROL)
            })
            .when_else(
                self.banner,
                |d| d.border_b(crate::design::border_width()),
                |d| {
                    d.rounded(crate::design::radius::surface())
                        .border(crate::design::border_width())
                },
            )
            .border_color(p.stroke)
            .bg(p
                .layer
                .blend(color.opacity(if p.dark { 0.12 } else { 0.07 })))
            .text_color(p.ink)
            .text_size(crate::design::typography::body())
            .line_height(theme::line_height())
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(crate::design::enlarged(crate::design::glyph::SETTING))
                    .flex_shrink_0()
                    .child(if self.status == Status::Busy && self.glyph.is_none() {
                        Spinner::new("alert-busy")
                            .with_size(crate::design::enlarged(crate::design::glyph::DEFAULT))
                            .color(color)
                            .into_any_element()
                    } else {
                        crate::icon(glyph, color)
                            .size(crate::design::enlarged(crate::design::glyph::DEFAULT))
                            .into_any_element()
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .gap(crate::design::space::inside(crate::design::space::COMPACT))
                    .when_some(self.title, |d, title| {
                        d.child(div().font_weight(theme::LABEL_WEIGHT).child(title))
                    })
                    .child(
                        div()
                            .when(!compact, |d| d.text_color(p.muted))
                            .child(self.message),
                    ),
            )
            .when_some(self.close, |d, f| {
                d.child(
                    Button::new((id.clone(), "close"))
                        .variant(Tone::Ghost)
                        .small()
                        .icon("DismissIcon")
                        .accessibility_label(labels().dismiss_alert)
                        .on_click(move |ev, w, cx| f(ev, w, cx))
                        .render_button(w, cx)
                        .debug_selector(|| "alert-close".into()),
                )
            });
        super::reveal(id, alert, w, cx)
    }
}

/// Value is a percentage (0 to 100), as in GPUI Base.
#[derive(IntoElement)]
pub struct Progress {
    color: Option<Hsla>,
    accessibility_id: Option<SharedString>,
    id: ElementId,
    label: SharedString,
    value: f32,
    indeterminate: bool,
    status: Status,
    pub(super) size: ControlSize,
}
impl Progress {
    pub fn loading(self, value: bool) -> Self {
        self.indeterminate(value)
    }
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: labels().progress.into(),
            value: 0.,
            indeterminate: false,
            color: None,
            accessibility_id: None,
            status: Status::Busy,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn value(mut self, value: f32) -> Self {
        self.value = if value.is_nan() {
            0.
        } else {
            value.clamp(0., 100.)
        };
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
    pub fn indeterminate(mut self, enabled: bool) -> Self {
        self.indeterminate = enabled;
        self
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
}
impl RenderOnce for Progress {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let custom = control_color(self.color);
        let color = custom.unwrap_or_else(|| tone(self.status, p));
        let h = match self.size {
            ControlSize::XSmall | ControlSize::Small => px(2.),
            ControlSize::Medium => px(3.),
            ControlSize::Large => px(5.),
            ControlSize::Size(h) => h.max(px(1.)),
        };
        let value = crate::motion::transition(
            (self.id.clone(), "fraction"),
            self.value / 100.,
            if self.indeterminate {
                std::time::Duration::ZERO
            } else {
                crate::design::timing::CONTROL
            },
            w,
            cx,
        );
        let indeterminate = self.indeterminate;
        let clock = crate::motion::LoopClock::new(&self.id, indeterminate, w, cx);
        let track = base::ProgressTrack::new()
            .relative()
            .w_full()
            .h(h)
            .rounded_full()
            .overflow_hidden()
            .bg(color.opacity(0.16));
        base::Progress::new(self.id)
            .value(self.value)
            .indeterminate(indeterminate)
            .accessibility_label(self.label)
            .when_some(self.accessibility_id, |d, id| d.accessibility_id(id))
            .w_full()
            .h(h)
            .flex_shrink_0()
            .child(track.when_else(
                indeterminate,
                |d| {
                    d.child(
                        canvas(
                            |_, _, _| {},
                            move |b, _, w, cx| {
                                if !b.intersects(&w.content_mask().bounds) {
                                    return;
                                }
                                let phase = clock.elapsed(w, cx).map_or(0.5, |elapsed| {
                                    theme::ease_move((elapsed.as_secs_f64() / 1.4).fract() as f32)
                                });
                                let origin =
                                    point(b.left() + b.size.width * (-0.4 + 1.4 * phase), b.top());
                                let bounds = Bounds::new(origin, size(b.size.width * 0.4, h));
                                w.paint_quad(quad(
                                    bounds,
                                    h / 2.,
                                    color,
                                    px(0.),
                                    transparent_black(),
                                    BorderStyle::Solid,
                                ));
                            },
                        )
                        .size_full(),
                    )
                },
                |d| {
                    d.child(
                        base::ProgressIndicator::new()
                            .h_full()
                            .w(relative(value))
                            .rounded_full()
                            .bg(color),
                    )
                },
            ))
    }
}
