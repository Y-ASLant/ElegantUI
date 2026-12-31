//! Shared native controls and short, reduced-motion-aware transitions.
use super::*;
use crate::i18n::labels;

/// Shared button faces: plain, accent, danger and ghost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Accent,
    Danger,
    Ghost,
}

/// A deferred piece of work on the desktop: a toast action, a confirmed step.
pub type Handler<T> = Rc<dyn Fn(&mut Surface<T>, &mut Window, &mut Context<Surface<T>>)>;
pub type Pick<T> = Rc<dyn Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>)>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Error,
    Success,
    Info,
}

/// One notice in the lower-right stack.
pub(crate) struct Toast<T: 'static> {
    pub(crate) id: u64,
    pub(crate) kind: ToastKind,
    /// A heading over the text, for a notice that says more than a line.
    pub(crate) title: Option<String>,
    pub(crate) text: String,
    pub(crate) actions: Vec<(String, Handler<T>)>,
    pub(crate) born: Instant,
    /// When it leaves; `None` while the pointer holds it.
    pub(crate) expires: Option<Instant>,
    pub(crate) hovered: bool,
    pub(crate) leaving: Option<Instant>,
}

// A trigger renews its binding on each render. A menu that was explicitly
// relisted can have different rows from the ones still shown in the trigger.
struct SelectBinding<T: 'static> {
    current: Cell<Option<Pick<T>>>,
    original: Option<(Vec<String>, Option<usize>)>,
}

/// A drop-down list that is open, and where its button is.
pub struct OpenSelect<T: 'static> {
    pub(crate) id: SharedString,
    name: SharedString,
    /// The window it opened in, which alone draws it.
    pub(crate) window: WindowId,
    pub(crate) options: Vec<String>,
    pub(crate) selected: Option<usize>,
    pub(crate) active: usize,
    pub(crate) anchor: Bounds<Pixels>,
    pub(crate) pick: Pick<T>,
    // A manually opened popup has no owning trigger.
    binding: Option<SelectBinding<T>>,
    pub(crate) opened: Instant,
    pub(crate) scroll: ScrollHandle,
    /// An option that acts even while it is the selected one (one opening a
    /// dialog).
    pub(crate) again: Option<usize>,
    /// The options are being listed again (`select_relisted`): none is
    /// picked until they come and take the place of those shown (`relist`).
    pub(crate) listing: bool,
}

impl<T: 'static> OpenSelect<T> {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn active(&self) -> usize {
        self.active
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    fn activate(&mut self, index: usize) {
        self.active = index;
        self.scroll.scroll_to_item(index);
    }

    /// Takes the options listed again, with what picking each does, in
    /// place of those shown; `listing` while more are still to come. The
    /// active option stays where the options read the same.
    pub fn relist(
        &mut self,
        options: Vec<String>,
        selected: Option<usize>,
        pick: Pick<T>,
        listing: bool,
    ) {
        let same = options == self.options;
        if let Some(binding) = &mut self.binding
            && binding.original.is_none()
        {
            binding.original = Some((std::mem::take(&mut self.options), self.selected));
        }
        self.options = options;
        self.selected = selected;
        self.pick = pick;
        self.listing = listing;
        if !same {
            self.activate(selected.unwrap_or(0));
        }
    }
}

/// The colour without its transparency (surfaces drawn without blur).
pub fn solid(color: Hsla) -> Hsla {
    Hsla { a: 1., ..color }
}

/// A constant gradient is a normal opaque fallback on every GPUI renderer.
/// Its two stops explicitly identify opt-in surfaces in the Windows scene,
/// without treating unrelated quads of the same color as popup backgrounds.
pub(crate) fn flyout_background(color: Hsla) -> gpui_kit::Background {
    let tint = solid(color);
    gpui_kit::linear_gradient(
        90.,
        gpui_kit::linear_color_stop(tint, 0.),
        gpui_kit::linear_color_stop(tint, 1.),
    )
}

/// A single indicator for searchable, compact and ordinary selectors. At
/// either end paint the native stroke, avoiding resampling a rotated SVG.
#[derive(IntoElement)]
pub(crate) struct DisclosureArrow(pub bool);
impl RenderOnce for DisclosureArrow {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let t = crate::motion::transition(
            "choice-arrow",
            f32::from(self.0),
            crate::design::timing::CONTROL,
            w,
            cx,
        );
        if t >= 1. {
            icon("ChevronUp", p.muted).size(crate::design::glyph::SMALL)
        } else {
            icon("ChevronDown", p.muted)
                .size(crate::design::glyph::SMALL)
                .when(t > 0., |i| i.rotate(radians(std::f32::consts::PI * t)))
        }
    }
}

/// Fluent bottom stroke for a control using the theme border and radius.
pub fn control_edge(p: &Palette) -> Div {
    control_edge_for(
        p,
        crate::design::radius::control(),
        crate::design::border_width(),
    )
}

/// Absolute children begin at the inner border. End the stronger stroke at
/// the two tangency points of the *outer* radius, even on compact controls.
pub(crate) fn control_edge_for(p: &Palette, radius: Pixels, border: Pixels) -> Div {
    let inset = (radius - border).max(px(0.));
    let height = if p.stroke.is_opaque() {
        px(0.)
    } else {
        border.min(px(1.))
    };
    div()
        .absolute()
        .left(inset)
        .right(inset)
        .bottom(-border)
        .h(height)
        .bg(p.control_edge)
}

/// Accent line on a borderless wrapper over a text box.
pub fn accent_edge(color: Hsla, width: Pixels) -> Div {
    accent_edge_for(color, width, crate::design::radius::control())
}

pub(crate) fn accent_edge_for(color: Hsla, width: Pixels, radius: Pixels) -> Div {
    // A rounded end can start one pixel before the straight section.
    let inset = (radius - px(1.)).max(px(0.));
    div()
        .absolute()
        .left(inset)
        .right(inset)
        .bottom_0()
        .h(width)
        .rounded(width / 2.)
        .bg(color)
}

pub(crate) use crate::design::elevation::keyboard_outline;

/// Focus ring around a keyboard-focused box: a 2 px outline 1 px outside
/// its edge, around its 4 px corners. `border` is the box's own border
/// width, which absolutely placed children start inside of. The box must be
/// `relative`.
pub fn focus_ring(color: Hsla, border: Pixels) -> Div {
    let out = -(border + px(3.));
    div()
        .absolute()
        .top(out)
        .bottom(out)
        .left(out)
        .right(out)
        .border_2()
        .border_color(color)
        .rounded(crate::design::radius::inner_surface())
}

/// Paint a selectable row behind its contents. Apply before adding children.
/// The last logical pixel stays clear without changing hit testing, column
/// borders, text baselines or the height measured by a virtual list.
pub fn row_highlight<R>(row: R, palette: Palette, selected: bool, tint: Option<Hsla>) -> R
where
    R: InteractiveElement + ParentElement + Styled,
{
    const GROUP: &str = "elegant-row";
    let fill = if selected {
        Some(palette.accent.opacity(theme::SELECTED_TINT))
    } else {
        tint
    };
    let (hover, press) = row_feedback(palette, selected);
    let face = div()
        .id("row-highlight")
        .absolute()
        .inset_0()
        .bottom(crate::design::space::ROW_GAP)
        .rounded(crate::design::radius::control())
        .when_some(fill, |d, color| d.bg(color))
        .group_hover(GROUP, move |s| s.bg(hover))
        .group_active(GROUP, move |s| s.bg(press));
    let row = row.relative().group(GROUP).child(face);
    if selected {
        row.child(selection_mark(palette.accent))
    } else {
        row
    }
}

fn row_feedback(p: Palette, selected: bool) -> (Hsla, Hsla) {
    if selected {
        (
            p.accent.opacity(crate::design::opacity::SELECTED_HOVER),
            p.accent.opacity(crate::design::opacity::SELECTED_PRESS),
        )
    } else {
        (p.hover, p.press)
    }
}

/// The mark at the start of a selected row, option or current item: a 3 by
/// 16 px bar in `color` (the accent), centred on the row, as Fluent's list
/// selection indicator. The mark is what sets the selection apart, at over
/// 3:1 against the row and the surface in either theme; a tint or a raised
/// face alone stays near 1:1 on the light theme's near-white surfaces. The row
/// must be `relative`; callers may move the mark (`left`).
pub fn selection_mark(color: Hsla) -> Div {
    selection_mark_at(color, false)
}

fn selection_mark_at(color: Hsla, rtl: bool) -> Div {
    div()
        .absolute()
        .when_else(rtl, |d| d.right_0(), |d| d.left_0())
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .child(
            div()
                .w(crate::design::navigation::MARK_WIDTH)
                .h(crate::design::navigation::MARK_HEIGHT)
                .rounded_full()
                .bg(color),
        )
}

/// A popup keeps the whole pitch clickable, including the two half gaps.
#[derive(Clone, Copy)]
pub(crate) struct OptionLayout {
    row: Pixels,
    pub(crate) pitch: Pixels,
    pub(crate) inset: Pixels,
    pub(crate) vertical: Pixels,
    pub(crate) border: Pixels,
    pub(crate) padding: Pixels,
    pub(crate) rtl: bool,
}

impl OptionLayout {
    pub(crate) fn new(row: Pixels, cx: &App) -> Self {
        use crate::design::space;
        let gap = space::scaled(space::TIGHT);
        let inset = space::scaled(space::COMPACT);
        Self {
            row,
            pitch: row + gap,
            inset,
            vertical: inset - gap / 2.,
            border: crate::design::border_width(),
            padding: space::scaled(space::CONTROL),
            rtl: gpui_kit::base::LayoutDirection::global(cx).is_rtl(),
        }
    }

    pub(crate) fn height(self, count: usize) -> Pixels {
        self.pitch * count as f32 + (self.border + self.vertical) * 2.
    }

    /// Position a popup in window coordinates. Use the space above its trigger
    /// if it cannot fit below, and constrain both axes to the viewport.
    pub(crate) fn popup_bounds(
        self,
        trigger: Bounds<Pixels>,
        viewport: Size<Pixels>,
        wanted: Size<Pixels>,
    ) -> (Bounds<Pixels>, bool) {
        let margin = px(8.).min(viewport.width / 2.).min(viewport.height / 2.);
        let gap = px(4.);
        let below = viewport.height - margin - trigger.bottom() - gap;
        let above = trigger.top() - margin - gap;
        let flip = below < wanted.height && above > below;
        let height = wanted
            .height
            .min(if flip { above } else { below }.max(px(12.)))
            .min(viewport.height - margin * 2.)
            .max(px(0.));
        let width = wanted.width.min(viewport.width - margin * 2.).max(px(0.));
        let x = if self.rtl {
            trigger.right() - width
        } else {
            trigger.left()
        };
        let y = if flip {
            trigger.top() - gap - height
        } else {
            trigger.bottom() + gap
        };
        let origin = point(
            x.min(viewport.width - margin - width).max(margin),
            y.min(viewport.height - margin - height).max(margin),
        );
        (Bounds::new(origin, size(width, height)), flip)
    }

    pub(crate) fn face(self, p: Palette, selected: bool, active: bool) -> Stateful<Div> {
        use crate::design::radius;
        let (hover, press) = row_feedback(p, selected);
        div()
            .id("option-face")
            .relative()
            .w_full()
            .h(self.row)
            .flex()
            .items_center()
            .when(self.rtl, |d| d.justify_end())
            .px(self.padding)
            .rounded(radius::nested(radius::surface(), self.inset + self.border))
            .when(selected, |d| {
                d.bg(p.accent.opacity(theme::SELECTED_TINT))
                    .child(selection_mark_at(p.accent, self.rtl))
            })
            .when(active, |d| {
                d.bg(if selected { hover } else { p.hover_strong })
            })
            .when(!active, |d| d.hover(move |s| s.bg(hover)))
            .active(move |s| s.bg(press))
    }
}

/// The chosen option of a segmented control whose options do not slide (the
/// tray monitor's tabs), drawn as `Surface<T>::segments` draws its pill: the
/// raised face inside a 1 px `Palette::stroke` ring, with the light theme's
/// shadow, so that it stands out of the track as that pill does rather than
/// by a face all but as light as the track. Laid first in the option, which
/// must be `relative` with 4 px corners; it leaves the option's size alone.
pub fn segment_face(p: Palette) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(crate::design::radius::control())
        .border_1()
        .border_color(p.stroke)
        .child(
            div()
                .size_full()
                .rounded(crate::design::radius::inset())
                .bg(p.control_checked),
        )
        .when(p.control_checked.a >= 1., |face| {
            face.shadow(crate::design::elevation::selected())
        })
}

/// A text box's placeholder: `Palette::faint` in the interface face at the
/// 13 px base size, whatever the box's own font. The library's built-in
/// placeholder takes the input's font and `Palette::muted`, so boxes leave
/// theirs empty and draw this one under the text, where the caret stays
/// visible. It takes the input's line height, so it sits on the line the text
/// will. `left` and `right` are the box's padding, where its text starts and
/// ends.
pub fn placeholder(text: SharedString, left: Pixels, right: Pixels, p: &Palette) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(left)
        .right(right)
        .flex()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(crate::design::typography::body())
        .line_height(rems(1.25))
        .text_color(p.faint)
        // The input under it is named by the same text: assistive technology
        // would read it twice.
        .child(Text::new_inaccessible(text))
}

/// The input element of every text box, with its context menu in the
/// interface's language. The library's own menu reads a catalog that lacks
/// most of these languages, so the items are built here, under the same rules:
/// Cut and Copy need a selection, Cut and Paste a box that can change.
pub fn input(state: &Entity<InputState>) -> Input {
    use gpui_kit::component::input::{Copy, Cut, Paste, SelectAll};
    let source = state.downgrade();
    Input::new(state).context_menu(move |menu, _, cx| {
        let Some(source) = source.upgrade() else {
            return menu;
        };
        let capabilities = source.read(cx).context_menu_capabilities();
        let editable = !capabilities.is_disabled() && !capabilities.is_readonly();
        let copyable = capabilities.is_copyable();
        menu.menu_with_disabled(labels().cut, !(editable && copyable), Box::new(Cut))
            .menu_with_disabled(labels().copy, !copyable, Box::new(Copy))
            .menu_with_disabled(labels().paste, !editable, Box::new(Paste))
            .separator()
            .menu(labels().select_all, Box::new(SelectAll))
    })
}

/// Tooltip text size: the system's tooltip font, 9 pt at 96 dpi.
/// It follows the font size setting
/// like the rest of the interface's text.
const TOOLTIP_SIZE: f32 = 12.;
/// Tooltip lines are as tall as the tooltip font's own line spacing (Segoe
/// UI's ascent and descent, 1.33 em), as the system draws tooltip text.
const TOOLTIP_LINE_HEIGHT: f32 = 4. / 3.;

/// A hover hint as it shows: not at all while a context menu is open
/// (`menu_presence::in_window`).
struct Hint(AnyView);

impl Render for Hint {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if menu_presence::in_window(window, cx) {
            div().into_any_element()
        } else {
            self.0.clone().into_any_element()
        }
    }
}

/// A hover hint with one line of text.
pub fn tooltip(text: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> AnyView {
    let view =
        tooltip_text(gpui_kit::component::tooltip::Tooltip::new(text.into())).build(window, cx);
    cx.new(|_| Hint(view)).into()
}

/// A tooltip set in the system tooltip font. Tooltips are laid out apart
/// from the window's root, so nothing of its text style reaches them: without
/// the fallback families, an English system locale draws Chinese in the
/// Japanese Yu Gothic UI.
fn tooltip_text(
    tooltip: gpui_kit::component::tooltip::Tooltip,
) -> gpui_kit::component::tooltip::Tooltip {
    let (family, fallbacks) = theme::tooltip_font();
    let mut tooltip = tooltip
        // Keep hover surfaces shadow-free: 904bc43 / 77251a2 avoid the
        // screen-only halo reported on NVIDIA composition over Mica.
        .shadow_none()
        .font_family(family)
        .font_features(theme::tabular())
        .text_size(theme::font(TOOLTIP_SIZE))
        .line_height(relative(TOOLTIP_LINE_HEIGHT));
    tooltip.text_style().font_fallbacks = Some(fallbacks);
    tooltip
}

/// A tooltip for a sentence or two: it wraps at `max` like a system tooltip
/// (the interface's `title`), where a plain one runs on in a single line, past
/// the window. Tooltips are laid out at their min-content size, which for text
/// is its unwrapped width, so a long text gets the width it wraps at.
pub fn wrapping_tooltip(
    text: SharedString,
    max: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let (family, fallbacks) = theme::tooltip_font();
    let mut tooltip_font = font(family);
    tooltip_font.fallbacks = Some(fallbacks);
    tooltip_font.features = theme::tabular();
    let size = theme::font(TOOLTIP_SIZE);
    let natural = text
        .split('\n')
        .map(|line| {
            let run = TextRun {
                len: line.len(),
                font: tooltip_font.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(SharedString::from(line.to_owned()), size, &[run], None)
                .width
        })
        .fold(px(0.), Pixels::max);
    let view = tooltip_text(gpui_kit::component::tooltip::Tooltip::element(
        move |_, _| div().when(natural > max, |d| d.w(max)).child(text.clone()),
    ))
    .build(window, cx);
    cx.new(|_| Hint(view)).into()
}

/// Lighter, like the interface's `filter: brightness(1.08)` on hover.
pub fn brighter(color: Hsla) -> Hsla {
    Hsla {
        l: (color.l * 1.08).min(1.),
        ..color
    }
}

pub trait ButtonExt {
    /// Give an enabled custom button face the same hover and release timing
    /// as a Fluent button. Apply after the content and disabled state.
    fn with_feedback(self) -> Self;
    /// Disables the button while keeping its resting appearance unchanged.
    fn inert(self, disabled: bool) -> Self;
    /// Disables the button and dims it to half opacity (matching disabled
    /// drop-downs and hotkey controls while recording a key).
    fn inert_dimmed(self, disabled: bool) -> Self;
}
impl ButtonExt for gpui_kit::base::Button {
    fn with_feedback(mut self) -> Self {
        use gpui_kit::gpui::Refineable;
        if self.is_disabled() {
            return self;
        }
        // Paint feedback inside the host's actual outline, including pills
        // and the asymmetric corners of split controls.
        let mut overlay = div().rounded(crate::design::radius::control());
        overlay
            .style()
            .corner_radii
            .refine(&self.style().corner_radii);
        self.relative()
            .child(crate::component::action::Feedback(overlay))
    }

    fn inert(self, disabled: bool) -> Self {
        self.disabled(disabled)
    }
    fn inert_dimmed(self, disabled: bool) -> Self {
        self.disabled(disabled)
            .when(disabled, |b| b.opacity(crate::design::opacity::DISABLED))
    }
}

/// A superseded drop-down at rest (`select_superseded`): as faded as a
/// disabled control (`inert_dimmed`).
const SUPERSEDED_OPACITY: f32 = 0.5;

impl<T: 'static> Surface<T> {
    /// A segmented control: a `Palette::layer` track with a 1 px stroke whose
    /// raised selection pill slides to the chosen option. It glides only when
    /// the choice changes in view; shown again on another page visit it is
    /// already in place.
    pub fn segments(
        &self,
        id: impl Into<SharedString>,
        choices: Vec<(String, Option<&str>, Handler<T>, bool)>,
        cx: &Context<Self>,
    ) -> AnyElement {
        use crate::component::{Segment, Segments};
        let mut segments = Segments::new(id.into());
        let mut actions = Vec::new();
        for (index, (name, glyph, action, selected)) in choices.into_iter().enumerate() {
            let key = SharedString::from(index.to_string());
            if selected {
                segments = segments.selected(key.clone());
            }
            let mut item = Segment::new(key, name);
            if let Some(glyph) = glyph {
                item = item.icon(glyph.to_owned());
            }
            segments = segments.item(item);
            actions.push(action);
        }
        segments
            .on_change(cx.listener(move |ui, key: &SharedString, w, cx| {
                if let Ok(index) = key.parse::<usize>()
                    && let Some(action) = actions.get(index)
                {
                    action(ui, w, cx);
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// A single-line text box drawn as the interface's: 32 px high, the
    /// control face in a 1 px stroke with a stronger bottom edge; focused, the
    /// bottom becomes a 2 px accent line. Drawn around `input` (built by the
    /// caller from `state` with the [`input`] function, with its own font or
    /// read-only state). `enabled` is false while the box is disabled: the
    /// appearance stays unchanged except for the focus ring.
    pub fn text_field(
        &self,
        state: &Entity<InputState>,
        input: Input,
        placeholder_text: SharedString,
        enabled: bool,
        window: &Window,
        cx: &App,
    ) -> Div {
        crate::component::field::frame(state, input, placeholder_text, enabled, px(32.), window, cx)
    }

    /// A Fluent button: 32 px high, 1 px stroke with a stronger bottom edge,
    /// 4 px radius. Callers add `on_click` and, for disabled, `inert`.
    pub fn btn(
        &self,
        id: impl Into<SharedString>,
        text: impl Into<SharedString>,
        glyph: Option<&str>,
        tone: Tone,
    ) -> gpui_kit::base::Button {
        self.button_face(id.into(), text.into(), glyph, tone, false, None)
    }

    /// The small Fluent button variant: 24 px high, 8 px padding.
    pub fn btn_small(
        &self,
        id: impl Into<SharedString>,
        text: impl Into<SharedString>,
        glyph: Option<&str>,
        tone: Tone,
    ) -> gpui_kit::base::Button {
        self.button_face(id.into(), text.into(), glyph, tone, true, None)
    }

    /// A small button with a `size` px glyph. Without text it keeps the 8 px
    /// horizontal padding of a small button rather than shrinking to a square
    /// icon button.
    pub fn btn_small_glyph(
        &self,
        id: impl Into<SharedString>,
        text: impl Into<SharedString>,
        glyph: &str,
        size: f32,
        tone: Tone,
    ) -> gpui_kit::base::Button {
        self.button_face(
            id.into(),
            text.into(),
            Some(glyph),
            tone,
            true,
            Some(px(size)),
        )
    }

    fn button_face(
        &self,
        id: SharedString,
        text: SharedString,
        glyph: Option<&str>,
        tone: Tone,
        small: bool,
        glyph_size: Option<Pixels>,
    ) -> gpui_kit::base::Button {
        let mut button = crate::component::Button::new(id).label(text).variant(tone);
        if small {
            button = gpui_kit::component::Sizable::small(button);
        }
        if let Some(name) = glyph {
            button = button.icon(name.to_owned());
        }
        if let Some(size) = glyph_size {
            button = button.icon_size(size);
        }
        button.build(self.nav.palette)
    }

    /// Stable while the control is drawn. Request it on every render.
    pub fn focus_for(&self, id: &str, cx: &App) -> FocusHandle {
        self.widget_slot(SharedString::from(id.to_owned()), cx)
            .focus
            .clone()
    }

    fn widget_slot(&self, id: SharedString, cx: &App) -> std::cell::RefMut<'_, WidgetSlot> {
        std::cell::RefMut::map(self.nav.widgets.borrow_mut(), |widgets| {
            let slot = widgets.entry(id).or_insert_with(|| WidgetSlot {
                focus: cx.focus_handle(),
                anchor: Default::default(),
                mounted: false,
            });
            slot.mounted = true;
            slot
        })
    }

    pub(crate) fn finish_widgets(&mut self, window: &Window) {
        let widgets = self.nav.widgets.get_mut();
        widgets.retain(|_, slot| std::mem::take(&mut slot.mounted));
        if let Some(open) = &mut self.overlay.select
            && open.window == window.window_handle().window_id()
            && let Some(binding) = &open.binding
        {
            if let Some(pick) = binding.current.take() {
                open.pick = pick;
                if let Some(slot) = widgets.get(&open.id) {
                    open.anchor = slot.anchor.get();
                }
            } else {
                // Never animate an obsolete menu or invoke its captured handler.
                self.overlay.select = None;
                self.overlay.select_leaving = None;
            }
        }
    }

    /// The toggle itself: 40×20, outline only when off, accent when on; the
    /// thumb grows under the pointer and slides on Fluent's move curve.
    #[allow(clippy::too_many_arguments)]
    pub fn toggle(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: bool,
        disabled: bool,
        on_change: impl Fn(&mut Surface<T>, bool, &mut Window, &mut Context<Surface<T>>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let switch = self.switch(id, name, value, disabled, on_change, window, cx);
        crate::component::action::with_label(switch, value, self.nav.palette)
    }

    /// A `toggle` without its state in words, where the words beside it
    /// say what is on.
    #[allow(clippy::too_many_arguments)]
    pub fn switch(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: bool,
        disabled: bool,
        on_change: impl Fn(&mut Surface<T>, bool, &mut Window, &mut Context<Surface<T>>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id: SharedString = id.into();
        gpui_kit::component::Disableable::disabled(
            crate::component::Switch::new(id).label(name).checked(value),
            disabled,
        )
        .on_change(cx.listener(move |ui, next: &bool, window, cx| {
            on_change(ui, *next, window, cx);
            cx.notify();
        }))
        .build(window, cx)
    }

    /// Keycaps: one bordered key per part, dashed when `off`; `flash` (1 → 0)
    /// lights them in `Palette::accent` after a change.
    pub fn keycaps(&self, keys: &[String], off: bool, flash: f32) -> AnyElement {
        crate::component::Keycaps::new(keys.iter().cloned())
            .inactive(off)
            .flash(flash)
            .build(self.nav.palette)
    }
    pub fn spinner(&self, size: f32, color: Hsla) -> AnyElement {
        use gpui_kit::component::Sizable;
        crate::component::Spinner::new("spinner")
            .color(color)
            .with_size(px(size))
            .into_any_element()
    }
    pub fn state_pill(&self, text: String, tone: &str) -> AnyElement {
        use crate::component::{Status, StatusPill};
        let status = match tone {
            "ok" => Status::Success,
            "warn" => Status::Warning,
            "busy" => Status::Busy,
            _ => Status::Neutral,
        };
        StatusPill::new(text).variant(status).into_any_element()
    }

    /// A drop-down: a combo box button as wide as its longest
    /// choice, opening a listbox under it, or above it when there is no room.
    /// Focus stays on the button; the arrow keys move through the list.
    #[allow(clippy::too_many_arguments)]
    pub fn select(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        disabled: bool,
        pick: impl Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.select_with(
            id, name, options, selected, disabled, false, false, None, pick, cx,
        )
    }

    /// A drop-down for a setting that another one overrides for now:
    /// `superseded`, it is faded as a disabled one is, but still opens and
    /// takes a choice, which applies once the setting does again. It comes
    /// up to full strength on hover and while open.
    #[allow(clippy::too_many_arguments)]
    pub fn select_superseded(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        superseded: bool,
        pick: impl Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.select_with(
            id, name, options, selected, false, false, superseded, None, pick, cx,
        )
    }

    /// Any other control of a setting that another one overrides for now,
    /// as `select_superseded` draws a drop-down: faded while `superseded`,
    /// at full strength under the pointer, and still taking a choice.
    pub fn superseded(
        &self,
        id: impl Into<SharedString>,
        control: AnyElement,
        superseded: bool,
    ) -> AnyElement {
        if !superseded {
            return control;
        }
        let id: SharedString = id.into();
        div()
            .id(SharedString::from(format!("{id}-superseded")))
            .opacity(SUPERSEDED_OPACITY)
            .hover(|s| s.opacity(1.))
            .child(control)
            .into_any_element()
    }

    /// `select_superseded` for options that may change while the list is
    /// closed: `opening` lists them again as it opens and holds it
    /// (`OpenSelect<T>::listing`) until they take the place of those shown
    /// (`OpenSelect<T>::relist`).
    #[allow(clippy::too_many_arguments)]
    pub fn select_relisted(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        superseded: bool,
        opening: impl Fn(&mut Surface<T>, &mut Window, &mut Context<Surface<T>>) + 'static,
        pick: impl Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let opening: Handler<T> = Rc::new(opening);
        self.select_with(
            id,
            name,
            options,
            selected,
            false,
            false,
            superseded,
            Some(opening),
            pick,
            cx,
        )
    }

    /// A compact drop-down inside a chart label: the label's size and colour,
    /// a face only on hover or while open, as wide as the current choice; the
    /// same list opens under it.
    #[allow(clippy::too_many_arguments)]
    pub fn select_compact(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        pick: impl Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.select_with(
            id, name, options, selected, false, true, false, None, pick, cx,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn select_with(
        &self,
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        disabled: bool,
        compact: bool,
        superseded: bool,
        opening: Option<Handler<T>>,
        pick: impl Fn(&mut Surface<T>, usize, &mut Window, &mut Context<Surface<T>>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id: SharedString = id.into();
        let p = self.nav.palette;
        let name = name.into();
        let (focus, anchor) = {
            let slot = self.widget_slot(id.clone(), cx);
            (slot.focus.clone(), slot.anchor.clone())
        };
        let pick: Pick<T> = Rc::new(pick);
        let open = !disabled
            && self.overlay.select.as_ref().is_some_and(|open| {
                if open.id != id {
                    return false;
                }
                if let Some(binding) = &open.binding {
                    let same = open.options == options && open.selected == selected;
                    if let Some((initial, index)) = &binding.original {
                        if !same && (*initial != options || *index != selected) {
                            return false;
                        }
                        binding.current.set(Some(open.pick.clone()));
                    } else if same {
                        binding.current.set(Some(pick.clone()));
                    } else {
                        return false;
                    }
                }
                true
            });
        let border = crate::design::border_width();
        let field = crate::design::space::scaled(crate::design::space::FIELD);
        let toggle: Handler<T> = {
            let id = id.clone();
            let name = name.clone();
            let options = options.clone();
            Rc::new(move |this, window, cx| {
                if disabled {
                    return;
                }
                if this.overlay.select.as_ref().is_some_and(|s| s.id == id) {
                    this.close_select();
                } else {
                    this.open_select(
                        id.clone(),
                        options.clone(),
                        selected,
                        None,
                        pick.clone(),
                        window,
                    );
                    if let Some(open) = &mut this.overlay.select {
                        open.name = name.clone();
                        open.binding = Some(SelectBinding {
                            current: Cell::new(None),
                            original: None,
                        });
                    }
                    if let Some(opening) = &opening {
                        opening(this, window, cx);
                    }
                }
                window.refresh();
                cx.notify();
            })
        };
        let is_open = {
            let id = id.clone();
            move |this: &Surface<T>| this.overlay.select.as_ref().is_some_and(|s| s.id == id)
        };
        let step = |this: &mut Surface<T>,
                    delta: isize,
                    window: &mut Window,
                    cx: &mut Context<Surface<T>>| {
            if let Some(open) = &mut this.overlay.select {
                let last = open.options.len().saturating_sub(1) as isize;
                open.activate((open.active as isize + delta).clamp(0, last) as usize);
                window.refresh();
                cx.notify();
            }
        };
        gpui_kit::base::Button::new(ElementId::Name(id.clone()))
            .track_focus(&focus)
            .role(Role::ComboBox)
            .debug_selector(|| format!("surface-select-{id}"))
            .aria_expanded(open)
            .when_some(selected.and_then(|i| options.get(i)), |b, value| {
                b.aria_value(value.clone())
            })
            .line_height(theme::line_height())
            .accessibility_label(name)
            .key_context("Combobox")
            .relative()
            .flex_shrink_0()
            .justify_start()
            .rounded(crate::design::radius::control())
            .border(border)
            .when(!disabled, |b| {
                b.hover(move |s| {
                    let s = s.bg(p.control_hover);
                    if superseded { s.opacity(1.) } else { s }
                })
            })
            .when(superseded && !open, |b| b.opacity(SUPERSEDED_OPACITY))
            .map(|button| {
                if compact {
                    button
                        .min_w_0()
                        .h(crate::design::enlarged(px(18.)))
                        .pl(crate::design::space::scaled(crate::design::space::COMPACT))
                        .pr(crate::design::space::scaled(crate::design::space::TIGHT))
                        .gap(crate::design::space::scaled(crate::design::space::TIGHT))
                        .border_color(gpui_kit::gpui::transparent_black())
                        .when(open, |b| b.bg(p.control_hover))
                        .child(
                            div().min_w_0().truncate().child(
                                selected
                                    .and_then(|i| options.get(i))
                                    .cloned()
                                    .unwrap_or_default(),
                            ),
                        )
                } else {
                    button
                        .h(crate::design::control_height(
                            gpui_kit::component::Size::Medium,
                        ))
                        .pl(crate::design::space::inside(crate::design::space::CONTROL))
                        .pr(field)
                        .gap(field)
                        .border_color(if open { p.accent } else { p.stroke })
                        .bg(if open {
                            p.control_hover
                        } else {
                            p.control_face
                        })
                        .text_color(p.ink)
                        .text_size(crate::design::typography::body())
                        .when(!disabled, |b| b.active(move |s| s.text_color(p.muted)))
                        .when(!open, |b| b.child(control_edge(&p)))
                        .child(
                            // Every label in one column, the others without
                            // height: the button is as wide as the longest.
                            div().flex_1().flex().flex_col().children(
                                options.iter().enumerate().map(|(index, option)| {
                                    div()
                                        .whitespace_nowrap()
                                        .when(Some(index) != selected, |d| {
                                            d.h_0().overflow_hidden().invisible()
                                        })
                                        .child(option.clone())
                                }),
                            ),
                        )
                }
            })
            .child(DisclosureArrow(open))
            // The button's border box, which the list lines up with: an absolute
            // child fills the padding box (`on_prepaint` would measure from where
            // its probe sits after the padding), plus the current border.
            .child(
                canvas(
                    move |bounds, _, _| {
                        anchor.set(bounds.dilate(border));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .inert_dimmed(disabled)
            .on_click({
                let toggle = toggle.clone();
                cx.listener(move |this, _, window, cx| toggle(this, window, cx))
            })
            .on_action({
                let toggle = toggle.clone();
                let is_open = is_open.clone();
                cx.listener(
                    move |this, _: &gpui_kit::base::actions::SelectUp, window, cx| {
                        if is_open(this) {
                            step(this, -1, window, cx);
                        } else {
                            toggle(this, window, cx);
                        }
                    },
                )
            })
            .on_action({
                let toggle = toggle.clone();
                let is_open = is_open.clone();
                cx.listener(
                    move |this, _: &gpui_kit::base::actions::SelectDown, window, cx| {
                        if is_open(this) {
                            step(this, 1, window, cx);
                        } else {
                            toggle(this, window, cx);
                        }
                    },
                )
            })
            .on_action({
                let toggle = toggle.clone();
                let is_open = is_open.clone();
                cx.listener(
                    move |this, _: &gpui_kit::base::actions::Confirm, window, cx| {
                        if is_open(this) {
                            this.pick_select(None, window, cx);
                        } else {
                            toggle(this, window, cx);
                        }
                    },
                )
            })
            .on_action({
                let is_open = is_open.clone();
                cx.listener(
                    move |this, _: &gpui_kit::base::actions::Cancel, window, cx| {
                        if is_open(this) {
                            // Only the list closes, not a dialog around it.
                            this.close_select();
                            window.refresh();
                            cx.notify();
                        } else {
                            cx.propagate();
                        }
                    },
                )
            })
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if !is_open(this) {
                    return;
                }
                let Some(open) = &mut this.overlay.select else {
                    return;
                };
                match event.keystroke.key.as_str() {
                    "home" => open.activate(0),
                    "end" => open.activate(open.options.len().saturating_sub(1)),
                    "tab" => this.close_select(),
                    _ => return,
                }
                window.refresh();
                cx.notify();
                cx.stop_propagation();
            }))
            .into_any_element()
    }

    /// Opens a drop-down's list at the control anchored as `id`: under it, or
    /// over it where there is no room; at least as wide as the control.
    pub fn open_select(
        &mut self,
        id: impl Into<SharedString>,
        options: Vec<String>,
        selected: Option<usize>,
        again: Option<usize>,
        pick: Pick<T>,
        window: &Window,
    ) {
        let id = id.into();
        let anchor = self
            .nav
            .widgets
            .borrow()
            .get(&id)
            .map(|slot| slot.anchor.get())
            .unwrap_or_default();
        let mut open = OpenSelect {
            id,
            name: labels().select.into(),
            window: window.window_handle().window_id(),
            options,
            selected,
            active: 0,
            anchor,
            pick,
            opened: Instant::now(),
            scroll: ScrollHandle::new(),
            again,
            listing: false,
            binding: None,
        };
        open.activate(selected.unwrap_or(0));
        self.overlay.select = Some(open);
    }

    /// Whether a drop-down is open in `window`.
    pub fn select_in(&self, window: &Window) -> bool {
        self.overlay
            .select
            .as_ref()
            .is_some_and(|open| open.window == window.window_handle().window_id())
    }

    /// The keys of an open drop-down whose control does not hold the focus
    /// (one opened from a pill): what a combo box's own keys do.
    pub fn select_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = &mut self.overlay.select else {
            return false;
        };
        if open.window != window.window_handle().window_id() {
            return false;
        }
        let last = open.options.len().saturating_sub(1);
        match key {
            "up" => open.activate(open.active.saturating_sub(1)),
            "down" => open.activate((open.active + 1).min(last)),
            "home" => open.activate(0),
            "end" => open.activate(last),
            "enter" | "space" => {
                self.pick_select(None, window, cx);
                return true;
            }
            "escape" | "tab" => self.close_select(),
            _ => return false,
        }
        window.refresh();
        cx.notify();
        true
    }

    /// Closes the open drop-down; its list fades out.
    pub fn close_select(&mut self) {
        if let Some(open) = self.overlay.select.take() {
            self.overlay.select_leaving = Some((open, Instant::now()));
        }
    }

    /// Takes the active (or given) option of the open drop-down.
    pub fn pick_select(
        &mut self,
        index: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(open) = self.overlay.select.as_ref() else {
            return;
        };
        // An option listed before the list opened may name what is gone
        // since: the list stays open until those listed again take its place.
        if open.listing || open.window != window.window_handle().window_id() {
            return;
        }
        self.close_select();
        let Some((open, _)) = self.overlay.select_leaving.as_ref() else {
            return;
        };
        let pick = open.pick.clone();
        let index = index.unwrap_or(open.active);
        let focus = self
            .nav
            .widgets
            .borrow()
            .get(&open.id)
            .map(|slot| slot.focus.clone());
        if let Some(focus) = focus {
            focus.focus(window, cx);
        }
        if (Some(index) != open.selected || Some(index) == open.again) && index < open.options.len()
        {
            pick(self, index, window, cx);
        }
        window.refresh();
        cx.notify();
    }

    /// The open drop-down's listbox, over everything including dialogs.
    pub fn select_overlay(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let row = crate::design::control_height(gpui_kit::component::Size::Medium);
        const GAP: f32 = 4.;
        const MARGIN: f32 = 8.;
        let reduce = cx.reduce_motion();
        // The list unrolls from its control over 167 ms, decelerating, and a
        // closed one rolls back up toward it over 83 ms, from as far as it had
        // come, without taking input. Neither fades: see `menus::rolled`.
        let unrolled = |open: &OpenSelect<T>, at: Instant| {
            if reduce {
                1.
            } else {
                let elapsed = at.saturating_duration_since(open.opened).as_secs_f32();
                theme::ease_out(
                    (elapsed
                        / crate::motion::duration(crate::design::timing::CONTROL).as_secs_f32())
                    .min(1.),
                )
            }
        };
        let here = window.window_handle().window_id();
        let leaving = self.overlay.select_leaving.as_ref().and_then(|(open, at)| {
            if open.window != here {
                return None;
            }
            let left = 1.
                - at.elapsed().as_secs_f32()
                    / crate::motion::duration(crate::design::timing::FAST).as_secs_f32();
            (!reduce && left > 0.).then(|| (open, left * unrolled(open, *at)))
        });
        let open = self.overlay.select.as_ref();
        let open = open.filter(|open| open.window == here);
        let interactive = open.is_some();
        let (open, shown) = match (open, leaving) {
            (Some(open), _) => (open, unrolled(open, Instant::now())),
            (None, Some((open, shown))) => (open, shown),
            (None, None) => return None,
        };
        let p = self.nav.palette;
        let layout = OptionLayout::new(row, cx);
        let pitch = layout.pitch;
        let inset = layout.inset;
        let viewport = window.viewport_size();
        let anchor = open.anchor;
        let below = f32::from(viewport.height - anchor.bottom()) - GAP - MARGIN;
        let above = f32::from(anchor.top()) - GAP - MARGIN;
        let wanted = f32::from(layout.height(open.options.len()));
        let up = below < wanted && above > below;
        let max_height = (if up { above } else { below }).max(f32::from(pitch) * 3.);
        let height = wanted.min(max_height);
        let scrolls = wanted > max_height;
        let top = if up {
            anchor.top() - px(GAP + height)
        } else {
            anchor.bottom() + px(GAP)
        };
        let left = anchor
            .left()
            .min(viewport.width - px(MARGIN) - anchor.size.width)
            .max(px(MARGIN));
        if shown < 1. {
            crate::motion::request_frame(window, cx);
        }
        let list = div()
            .id("select-list")
            .debug_selector(|| "surface-select-list".into())
            .track_scroll(&open.scroll)
            .when(interactive, |d| {
                d.occlude()
                    .role(Role::ListBox)
                    .aria_label(open.name.clone())
            })
            .min_w(anchor.size.width)
            .max_h(px(max_height))
            .overflow_y_scroll()
            .py(layout.vertical)
            .pl(inset)
            // Reserve the scrollbar gutter only when the list overflows; a
            // list that fits needs no extra room on the right.
            .pr(inset + px(if scrolls { scrollbar::SIZE } else { 0. }))
            .border(layout.border)
            .border_color(p.stroke_strong)
            .rounded(crate::design::radius::surface())
            // The compositor provides in-app blur or an opaque fallback.
            .bg(flyout_background(p.flyout))
            .text_size(crate::design::typography::body())
            .text_color(p.ink)
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .children(open.options.iter().enumerate().map(|(index, option)| {
                let selected = Some(index) == open.selected;
                div()
                    .id(("select-option", index))
                    .when(interactive, |d| {
                        d.role(Role::ListBoxOption)
                            .aria_label(option.clone())
                            .aria_position_in_set(index)
                            .aria_size_of_set(open.options.len())
                            .aria_selected(selected)
                            .when(index == open.active, |d| d.aria_active_descendant())
                    })
                    .h(pitch)
                    .flex()
                    .items_center()
                    .child(
                        layout
                            .face(p, selected, index == open.active)
                            .debug_selector(move || format!("surface-select-face-{index}"))
                            .whitespace_nowrap()
                            .child(div().min_w_0().truncate().child(option.clone())),
                    )
                    .on_mouse_move(cx.listener(move |this, _: &MouseMoveEvent, window, cx| {
                        if let Some(open) = &mut this.overlay.select
                            && open.active != index
                        {
                            open.active = index;
                            window.refresh();
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.pick_select(Some(index), window, cx);
                    }))
            }))
            .when(scrolls, |list| {
                list.child(
                    scrollbar::scrollbar("select-scrollbar", &open.scroll, p.dark).border(1.),
                )
            });
        let list = if shown < 1. {
            // As much of the list as has unrolled, or is left, from the edge
            // at its control (the bottom of a list above it), the list drawn
            // where it stands open.
            let clip = px(height * shown);
            let hidden = if up { px(height) - clip } else { px(0.) };
            div()
                .absolute()
                .left(left)
                .top(top + hidden)
                .h(clip)
                .overflow_hidden()
                .child(list.mt(px(-f32::from(hidden))))
                .into_any_element()
        } else {
            list.absolute().left(left).top(top).into_any_element()
        };
        Some(
            deferred(
                anchored().position(point(px(0.), px(0.))).child(
                    div()
                        .id("select-scrim")
                        .w(viewport.width)
                        .h(viewport.height)
                        .when(interactive, |d| d.occlude())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                this.close_select();
                                window.refresh();
                                cx.notify();
                            }),
                        )
                        .on_scroll(cx.listener(|this, _, window, cx| {
                            this.close_select();
                            window.refresh();
                            cx.notify();
                        }))
                        .child(list)
                        // The trigger retains focus. Announce a candidate
                        // without replacing the committed value on the button.
                        .when(
                            interactive && !open.listing && window.last_input_was_keyboard(),
                            |d| {
                                d.when_some(open.options.get(open.active), |d, value| {
                                    d.child(
                                        crate::component::LiveRegion::new(
                                            "select-candidate",
                                            value.clone(),
                                        )
                                        .absolute()
                                        .size(px(1.))
                                        .overflow_hidden()
                                        .text_color(gpui_kit::transparent_black()),
                                    )
                                })
                            },
                        ),
                ),
            )
            .with_priority(gpui_kit::base::POPUP_PRIORITY + 2)
            .into_any_element(),
        )
    }
}
pub const PAGE_ENTER: Duration = crate::design::timing::NAVIGATION;

pub use crate::design::elevation::flyout_shadow;

#[cfg(all(test, feature = "ui-tests"))]
mod select_tests {
    use super::OpenSelect;
    use gpui_kit::{
        AppContext, Context, InteractiveElement, IntoElement, ParentElement, Render, ScrollHandle,
        StatefulInteractiveElement, Styled, TestAppContext, Window, div, px,
    };
    use std::{rc::Rc, time::Instant};

    struct Options(ScrollHandle);

    impl Render for Options {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                div()
                    .id("options")
                    .w(px(100.))
                    .h(px(96.))
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .children((0..9).map(|_| div().h(px(32.)))),
            )
        }
    }

    #[test]
    fn active_option_scrolls_into_view_on_open_and_keyboard_moves() {
        let mut cx = TestAppContext::single();
        let mut open: OpenSelect<()> = OpenSelect {
            window: Default::default(),
            id: "select".into(),
            name: "Options".into(),
            options: (0..9).map(|i| i.to_string()).collect(),
            selected: Some(8),
            active: 0,
            anchor: Default::default(),
            pick: Rc::new(|_, _, _, _| {}),
            opened: Instant::now(),
            scroll: ScrollHandle::new(),
            again: None,
            listing: false,
            binding: None,
        };
        open.activate(8);
        let window = cx.add_window(|_, _| Options(open.scroll.clone()));
        let mut check = |open: &OpenSelect<()>| {
            cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
            let item = open.scroll.bounds_for_item(open.active).unwrap();
            let view = open.scroll.bounds();
            let offset = open.scroll.offset().y;
            assert!(item.top() + offset >= view.top() && item.bottom() + offset <= view.bottom());
        };
        check(&open);
        open.activate(0);
        check(&open);
        for i in 1..9 {
            open.activate(i);
            check(&open);
        }
    }
}
