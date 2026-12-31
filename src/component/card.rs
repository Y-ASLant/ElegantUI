use super::*;
use crate::design;
use crate::settings::body_indent;
use crate::theme;

#[derive(IntoElement)]
pub struct SettingCard {
    id: SharedString,
    title: AnyElement,
    desc: Option<AnyElement>,
    error: Option<AnyElement>,
    controls: Vec<AnyElement>,
    below: Option<AnyElement>,
    glyph: Option<AnyElement>,
}
impl SettingCard {
    pub fn new(id: impl Into<SharedString>, title: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            title: title.into_any_element(),
            desc: None,
            error: None,
            controls: vec![],
            below: None,
            glyph: None,
        }
    }
    pub fn icon(mut self, name: &str) -> Self {
        self.glyph = Some(
            theme::glyph(name)
                .size(design::enlarged(design::glyph::SETTING))
                .into_any_element(),
        );
        self
    }
    pub fn description(mut self, element: impl IntoElement) -> Self {
        self.desc = Some(element.into_any_element());
        self
    }
    pub fn error(mut self, element: impl IntoElement) -> Self {
        self.error = Some(element.into_any_element());
        self
    }
    pub fn control(mut self, element: impl IntoElement) -> Self {
        self.controls.push(element.into_any_element());
        self
    }
    pub fn body(mut self, element: impl IntoElement) -> Self {
        self.below = Some(
            div()
                .pt(crate::design::space::scaled(design::space::FIELD))
                .pl(body_indent())
                .child(element)
                .into_any_element(),
        );
        self
    }
    pub(crate) fn parts(
        mut self,
        glyph: AnyElement,
        desc: Option<AnyElement>,
        error: Option<AnyElement>,
        controls: Vec<AnyElement>,
        below: Option<AnyElement>,
    ) -> Self {
        self.glyph = Some(glyph);
        self.desc = desc;
        self.error = error;
        self.controls = controls;
        self.below = below;
        self
    }
    pub(crate) fn build(
        self,
        p: Palette,
        border: Hsla,
        fill: Hsla,
        ring: Option<AnyElement>,
    ) -> AnyElement {
        let Self {
            id,
            title,
            desc,
            error,
            controls,
            below,
            glyph,
        } = self;
        let glyph = glyph.unwrap_or_else(|| div().into_any_element());

        let description = div()
            .min_w_0()
            .flex_grow(1.)
            // Leave room for one switch or a short action on a narrow card.
            .flex_basis(design::layout::SETTING_TEXT_WIDTH)
            .flex()
            .items_center()
            .gap(crate::design::space::scaled(design::space::SECTION))
            // A card is at least 68 high: this less its padding and border.
            .min_h(design::layout::extent(design::layout::SETTING_TEXT_HEIGHT))
            .child(
                div()
                    .w(design::enlarged(design::glyph::SETTING))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_color(p.ink)
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(title),
                    )
                    .when_some(desc, |d, desc| {
                        d.child(
                            div()
                                .mt(design::space::scaled(design::space::TIGHT))
                                .text_size(design::typography::caption())
                                .text_color(p.muted)
                                .child(desc),
                        )
                    })
                    .when_some(error, |d, error| {
                        d.child(
                            div()
                                .mt(design::space::scaled(design::space::COMPACT))
                                .text_size(design::typography::caption())
                                .text_color(p.danger)
                                .child(error),
                        )
                    }),
            );
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(crate::design::space::scaled(design::space::SECTION))
            .gap_y(crate::design::space::scaled(design::space::RELATED))
            .child(description)
            .when(!controls.is_empty(), |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("setting-{id}-controls")))
                        .max_w_full()
                        .ml_auto()
                        .overflow_x_scroll()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(crate::design::space::scaled(design::space::RELATED))
                        .children(controls),
                )
            });
        let frame = div()
            .id(SharedString::from(format!("setting-{id}")))
            .flex()
            .flex_col()
            .px(crate::design::space::scaled(design::space::SECTION))
            .py(crate::design::space::scaled(design::space::CONTROL))
            .border(crate::design::border_width())
            .border_color(border)
            .rounded(design::radius::group())
            .bg(fill)
            .children(ring)
            .child(header)
            .children(below);
        theme::card_content(fill, frame)
    }
}
impl RenderOnce for SettingCard {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::for_surface(w, cx, theme::MaterialLayer::Card);
        self.build(p, p.stroke, p.layer, None)
    }
}
