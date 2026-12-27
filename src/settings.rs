// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! The frames of the settings cards (a setting, a feature with its state,
//! the outline of a card pointed out from elsewhere) and the controls they
//! share: toggles that run a command, segmented choices, inline text boxes.
//! The About and Components pages and the history's settings use them too.
use super::*;
use crate::design;
use crate::i18n::labels;

/// A titled, searchable group of Fluent setting cards. Parse the search
/// query once with [`crate::section_search::parse_query`] for the whole page.
/// An empty group produces no heading.
pub struct Group<'a> {
    name: SharedString,
    terms: &'a [String],
    cards: Vec<AnyElement>,
}

impl<'a> Group<'a> {
    pub fn new(name: impl Into<SharedString>, terms: &'a [String]) -> Self {
        Self {
            name: name.into(),
            terms,
            cards: Vec::new(),
        }
    }

    pub fn add(
        &mut self,
        id: impl Into<SharedString>,
        icon: &str,
        title: impl Into<SharedString>,
        description: &str,
        control: impl IntoElement,
    ) {
        let id = id.into();
        let title = title.into();
        if !self.terms.is_empty()
            && !crate::section_search::card_matches(
                self.terms,
                &self.name,
                &[id.to_string(), title.to_string(), description.to_string()],
            )
        {
            return;
        }
        self.cards.push(
            crate::component::SettingCard::new(id.clone(), title)
                .icon(icon)
                .description(description.to_owned())
                .control(
                    div()
                        .debug_selector(move || format!("setting-control-{id}"))
                        .child(control),
                )
                .into_any_element(),
        );
    }

    pub fn build(self) -> Option<Div> {
        (!self.cards.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap_1()
                .child(
                    div()
                        .mb_1()
                        .text_size(design::typography::label())
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(self.name),
                )
                .children(self.cards)
        })
    }
}

/// How far a card's body sits in under its title: past the icon and the gap
/// beside it.
pub const BODY_INDENT: f32 = 36.;

pub(crate) fn body_indent() -> Pixels {
    design::enlarged(design::glyph::SETTING) + design::space::scaled(design::space::SECTION)
}

impl<T: 'static> Surface<T> {
    /// Highlight a setting by its stable identifier for 1.8 seconds.
    pub fn locate_setting(&mut self, id: impl Into<String>, cx: &mut Context<Self>) {
        self.nav.located = Some((id.into(), Instant::now()));
        cx.notify();
    }
    /// A card glyph at the cards' 20 px.
    pub fn glyph(&self, name: &str) -> AnyElement {
        icon(name, self.nav.palette.ink)
            .size(design::enlarged(design::glyph::SETTING))
            .into_any_element()
    }

    /// The outline a card pointed out from elsewhere wears for a moment.
    pub fn located_tint(&self, id: &str) -> f32 {
        self.nav
            .located
            .as_ref()
            .filter(|(target, _)| target == id)
            .map(|(_, at)| 1. - theme::ease_out((at.elapsed().as_secs_f32() / 1.8).min(1.)))
            .unwrap_or(0.)
    }

    /// A located card's border and fill: eased
    /// from the accent and from 12 % accent back to the card's own.
    pub fn located_colors(&self, tint: f32) -> (Hsla, Hsla) {
        let p = self.nav.palette;
        if tint <= 0. {
            return (p.stroke, p.layer);
        }
        (
            theme::mix(p.stroke, p.accent, tint),
            theme::mix(p.layer, theme::mix(p.layer, p.accent, 0.12), tint),
        )
    }

    /// A located card's 1 px accent ring just outside its border (the
    /// keyframe's `box-shadow: 0 0 0 1px`), fading with it. Absolute inside
    /// the card: a GPUI shadow would tint the translucent card under it.
    pub fn located_ring(&self, tint: f32) -> Option<AnyElement> {
        (tint > 0.).then(|| {
            div()
                .absolute()
                .top(px(-2.))
                .left(px(-2.))
                .right(px(-2.))
                .bottom(px(-2.))
                .rounded(design::radius::inner_surface())
                .border_1()
                .border_color(self.nav.palette.accent.opacity(tint))
                .into_any_element()
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn setting_card(
        &self,
        id: &str,
        glyph: AnyElement,
        title: impl IntoElement,
        desc: Option<AnyElement>,
        error: Option<AnyElement>,
        controls: Vec<AnyElement>,
        body: Option<AnyElement>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let body = body.map(|body| {
            div()
                .pt(crate::design::space::scaled(design::space::FIELD))
                .pl(body_indent())
                .text_size(design::typography::body())
                .text_color(p.ink)
                .child(body)
                .into_any_element()
        });
        self.setting_frame(id, glyph, title, desc, error, controls, body)
    }

    /// A setting's card with `below` under its header, up to the card's sides:
    /// what sits there keeps its own room and indent, so that it can fold away
    /// with them.
    #[allow(clippy::too_many_arguments)]
    pub fn setting_frame(
        &self,
        id: &str,
        glyph: AnyElement,
        title: impl IntoElement,
        desc: Option<AnyElement>,
        error: Option<AnyElement>,
        controls: Vec<AnyElement>,
        below: Option<AnyElement>,
    ) -> AnyElement {
        let tint = self.located_tint(id);
        let (border, fill) = self.located_colors(tint);
        crate::component::SettingCard::new(id.to_owned(), title)
            .parts(glyph, desc, error, controls, below)
            .build(self.palette(), border, fill, self.located_ring(tint))
    }
}

/// The room the cards of a section keep between them.
const CARD_GAP: f32 = 4.;
/// A card's unfolding: its height on the Fluent move curve, the cards after
/// the first a little later each, up to `FOLD_STAGGER_MOST`; folding away is
/// quicker and all at once.
const FOLD_OPEN_MS: u64 = design::timing::EXPAND.as_millis() as u64;
const FOLD_CLOSE_MS: u64 = design::timing::COLLAPSE.as_millis() as u64;
const FOLD_STAGGER_MS: u64 = design::timing::STAGGER.as_millis() as u64;
const FOLD_STAGGER_MOST: u64 = design::timing::MAX_STAGGER.as_millis() as u64;
/// How far a card's content slides as it unfolds or folds away.
const FOLD_SLIDE: f32 = 8.;

/// One card inside a section, paired with the localized text searched by the
/// section rail's search box.
#[non_exhaustive]
pub struct SectionCard {
    pub terms: Vec<String>,
    pub element: AnyElement,
    /// A setting of a feature that may be off: shown only while it is on.
    pub fold: Option<Fold>,
}

/// Whether a card of a feature's settings shows (`SectionCard::folded`).
#[non_exhaustive]
pub struct Fold {
    /// Names the card among the page's: what its unfolding is kept under.
    pub key: SharedString,
    pub open: bool,
}

impl Fold {
    /// Initial expansion state for a settings card.
    pub fn new(key: impl Into<SharedString>, open: bool) -> Self {
        Self {
            key: key.into(),
            open,
        }
    }
}

impl SectionCard {
    pub fn new(element: AnyElement, terms: impl IntoIterator<Item = String>) -> Self {
        Self {
            terms: terms.into_iter().filter(|t| !t.is_empty()).collect(),
            element,
            fold: None,
        }
    }

    /// A setting that matters only while its feature is on: the card folds
    /// away while `open` is false and unfolds when it turns true, its height
    /// easing as its content fades and slides. A search shows it either
    /// way. A card folded already stays under its first key, shown only
    /// while both say so.
    pub fn folded(mut self, key: impl Into<SharedString>, open: bool) -> Self {
        self.fold = Some(match self.fold.take() {
            Some(fold) => Fold {
                key: fold.key,
                open: fold.open && open,
            },
            None => Fold {
                key: key.into(),
                open,
            },
        });
        self
    }

    pub fn with_terms(mut self, extra: impl IntoIterator<Item = String>) -> Self {
        self.terms
            .extend(extra.into_iter().filter(|t| !t.is_empty()));
        self
    }
}

/// Folds `content` away while `open` is false and unfolds it, `delay` ms
/// later, when it turns true: its height eases between none and its own,
/// the content fading in as there is room for it and sliding into place.
/// `gap` is the room its parent keeps above it, folded away with it. None
/// once folded; `content` is needed while it folds away, too. Under reduced
/// motion it shows and goes at once.
pub fn folding(
    id: SharedString,
    open: bool,
    delay: u64,
    gap: f32,
    content: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let unfolded = crate::motion::transition_with(
        id.clone(),
        if open { 1f32 } else { 0. },
        std::time::Duration::from_millis(if open { FOLD_OPEN_MS } else { FOLD_CLOSE_MS }),
        std::time::Duration::from_millis(if open { delay } else { 0 }),
        crate::animation::Curve::Fluent,
        window,
        cx,
    );
    // The content's height as last laid out, its gap included: what an
    // unfolding eases to. Unknown before it is first laid out, which is in
    // the first frame of its first unfolding, all but closed anyway.
    let height = window
        .use_keyed_state(SharedString::from(format!("{id}-height")), cx, |_, _| {
            Rc::new(Cell::new(0f32))
        })
        .read(cx)
        .clone();
    if !open && unfolded <= 0. {
        return None;
    }
    let measured = height.clone();
    let content = div()
        .relative()
        .flex_shrink_0()
        .pt(px(gap))
        .child(content)
        .child(
            canvas(
                move |bounds, _, _| measured.set(f32::from(bounds.size.height)),
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        );
    // Over the gap above it, which its content keeps instead.
    let selector = id.clone();
    let frame = div()
        .id(id)
        .debug_selector(move || format!("fold-{selector}"))
        .mt(px(-gap))
        .flex()
        .flex_col();
    if open && unfolded >= 1. {
        return Some(frame.child(content).into_any_element());
    }
    // The content shows once there is room for some of it, and leaves
    // before the room does.
    let shown = ((unfolded - 0.2) / 0.8).clamp(0., 1.);
    Some(
        frame
            .h(px(height.get() * unfolded))
            .overflow_hidden()
            .child(content.opacity(shown).top(px((unfolded - 1.) * FOLD_SLIDE)))
            .into_any_element(),
    )
}

/// Filter related controls before rendering. A matching search reveals folded content.
pub fn section(
    name: &str,
    query: &str,
    cards: Vec<SectionCard>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let tokens = section_search::parse_query(query);
    let mut stagger = 0;
    let mut content = vec![];
    for card in cards {
        if !section_search::card_matches(&tokens, name, &card.terms) {
            continue;
        }
        if let Some(fold) = card.fold {
            let open = fold.open || !tokens.is_empty();
            let shown = folding(fold.key, open, stagger, CARD_GAP, card.element, window, cx);
            content.extend(shown);
            if open {
                stagger = (stagger + FOLD_STAGGER_MS).min(FOLD_STAGGER_MOST);
            }
        } else {
            content.push(card.element);
            stagger = 0;
        }
    }
    let empty = content.is_empty() && !tokens.is_empty();
    div()
        .flex()
        .flex_col()
        .gap(px(CARD_GAP))
        .flex_shrink_0()
        .children(content)
        .when(empty, |d| {
            d.p_4()
                .text_color(Palette::current(cx).muted)
                .child(labels().no_settings)
        })
}
