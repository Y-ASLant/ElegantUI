// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Flyouts and tabbed submenus with placement and motion helpers.
use super::*;
use crate::design::{glyph, radius, space, typography};
use gpui_kit::base::Button;
const ROW: f32 = 30.;
const INSET: f32 = 4.;
const TAB_HEIGHT: f32 = 34.;
const TAB_GAP: f32 = 4.;
const TAB_STRIP: f32 = TAB_HEIGHT + 3.;
const FRAME: f32 = INSET + 1.;
const SEPARATOR: f32 = 9.;
const MIN_WIDTH: f32 = 220.;
const MARGIN: f32 = 8.;
const SUBMENU_DELAY: Duration = crate::design::timing::SUBMENU_DELAY;
/// Enter and leave use separate clocks. Hit targets vanish on dismissal.
const ENTER_SECONDS: f32 = crate::design::timing::CONTROL.as_secs_f32();

// The closing layer is passive. Share the live layout so dismissing a menu
// never shifts its text, icons, separator or tab strip.
fn tab_strip(p: Palette) -> Div {
    div()
        .flex()
        .h(px(TAB_HEIGHT))
        .gap(px(TAB_GAP))
        .mb(px(TAB_STRIP - TAB_HEIGHT))
        .border_b_1()
        .border_color(p.stroke)
        .flex_shrink_0()
}

fn menu_row<T: Styled + ParentElement + IntoElement>(
    row: T,
    item: &MenuItem,
    p: Palette,
    interactive: bool,
    opens_left: bool,
) -> T {
    let color = if !item.enabled {
        p.faint
    } else if item.danger {
        p.danger
    } else {
        p.ink
    };
    let mark = if item.checked == Some(true) {
        Some("CheckIcon")
    } else {
        item.icon.as_deref()
    };
    row.w_full()
        .h(px(ROW))
        .line_height(theme::line_height())
        .flex()
        .items_center()
        .px(space::FIELD)
        .gap(space::FIELD)
        .justify_start()
        .rounded(radius::nested(radius::surface(), px(FRAME)))
        .text_color(color)
        .map(|row| match mark {
            Some(icon) => crate::icon_motion::action_icon(
                row,
                icon.to_owned(),
                color,
                glyph::DEFAULT,
                interactive && item.enabled,
            ),
            None => row.child(div().size(glyph::DEFAULT).flex_shrink_0()),
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(item.label.clone()),
        )
        .when_some(item.shortcut.clone(), |row, text| {
            row.child(
                div()
                    .text_color(p.faint)
                    .text_size(typography::caption())
                    .child(text),
            )
        })
        .when(!item.pages.is_empty(), |row| {
            row.child(
                icon(
                    if opens_left {
                        "ChevronLeft"
                    } else {
                        "ChevronRight"
                    },
                    p.faint,
                )
                .size(glyph::SMALL),
            )
        })
}

fn separator(p: Palette) -> Div {
    div()
        .my(space::COMPACT)
        .mx(px(-INSET))
        .h(space::HAIRLINE)
        .bg(p.stroke)
}

/// How much shows of a surface that opened at `since` (`flyout-in`).
fn entered(since: Instant, now: Instant, reduce: bool) -> f32 {
    if reduce {
        1.
    } else {
        theme::ease_out(
            (crate::motion::elapsed(now.saturating_duration_since(since)).as_secs_f32()
                / ENTER_SECONDS)
                .min(1.),
        )
    }
}
/// `menu_origin` in an interface read right to left or not.
fn menu_origin_in(
    at: Point<Pixels>,
    menu: Size<Pixels>,
    viewport: Size<Pixels>,
    right_to_left: bool,
) -> Point<Pixels> {
    let margin = px(MARGIN);
    let fits_right = at.x + menu.width <= viewport.width - margin;
    let fits_left = at.x - menu.width >= margin;
    let x = if !fits_right || (right_to_left && fits_left) {
        (at.x - menu.width).max(margin)
    } else {
        at.x
    };
    let y = if at.y + menu.height > viewport.height - margin {
        (at.y - menu.height).max(margin)
    } else {
        at.y
    };
    point(x.max(px(0.)), y.max(px(0.)))
}
/// `key` inside a submenu placed `on_left` of its owner or not, named the
/// way a submenu on the right reads them: "right" goes in, "left" goes back.
fn submenu_key(key: &str, on_left: bool) -> &str {
    match key {
        "left" if on_left => "right",
        "right" if on_left => "left",
        other => other,
    }
}

/// `submenu_origin` in an interface read right to left or not.
fn submenu_origin_in(
    menu: Point<Pixels>,
    menu_size: Size<Pixels>,
    owner_top: f32,
    sub: Size<Pixels>,
    viewport: Size<Pixels>,
    right_to_left: bool,
) -> Point<Pixels> {
    let margin = px(MARGIN);
    let left = menu.x + px(FRAME);
    let right = menu.x + menu_size.width - px(FRAME);
    let top = menu.y + px(owner_top);
    let fits_right = right + sub.width <= viewport.width - margin;
    let fits_left = left - sub.width + px(4.) >= margin;
    // When neither side fits, cover as little of the parent as possible.
    let on_left = match (fits_left, fits_right) {
        (false, false) => left > viewport.width - right,
        (true, true) => right_to_left,
        (left_only, _) => left_only,
    };
    let x = if on_left {
        (left - sub.width + px(4.)).max(margin)
    } else {
        right - px(4.)
    };
    let y = (top - px(5.))
        .min(viewport.height - margin - sub.height)
        .max(margin);
    point(x, y)
}
/// A submenu may have multiple named pages, avoiding an extra level of flyouts.
#[derive(Clone)]
pub struct MenuPage {
    title: SharedString,
    items: Rc<[MenuItem]>,
}
impl MenuPage {
    pub fn new(title: impl Into<SharedString>, items: Vec<MenuItem>) -> Self {
        Self {
            title: title.into(),
            items: items.into(),
        }
    }
}
#[derive(Clone)]
pub struct MenuItem {
    key: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    shortcut: Option<SharedString>,
    checked: Option<bool>,
    enabled: bool,
    danger: bool,
    pages: Vec<MenuPage>,
    divider: bool,
}
impl MenuItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: None,
            enabled: true,
            danger: false,
            pages: vec![],
            divider: false,
        }
    }
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(glyph.into());
        self
    }
    pub fn shortcut(mut self, label: impl Into<SharedString>) -> Self {
        self.shortcut = Some(label.into());
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }
    pub fn divider_before(mut self) -> Self {
        self.divider = true;
        self
    }
    pub fn submenu(self, items: Vec<Self>) -> Self {
        self.page(MenuPage::new("", items))
    }
    pub fn page(mut self, page: MenuPage) -> Self {
        self.pages.push(page);
        self
    }
}
struct Level {
    pages: Vec<MenuPage>,
    tab: usize,
    active: Option<usize>,
    owner: Option<usize>,
    tab_focused: bool,
    born: Instant,
    scroll: ScrollHandle,
    opens_left: Cell<bool>,
}
impl Level {
    fn new(pages: Vec<MenuPage>, born: Instant) -> Self {
        let active = pages[0].items.iter().position(|i| i.enabled);
        Self {
            pages,
            tab: 0,
            active,
            owner: None,
            tab_focused: false,
            born,
            scroll: ScrollHandle::new(),
            opens_left: Cell::new(false),
        }
    }
    fn child(pages: Vec<MenuPage>, index: usize, now: Instant) -> Self {
        Self {
            tab_focused: pages.len() > 1,
            owner: Some(index),
            ..Self::new(pages, now)
        }
    }
    fn items(&self) -> &[MenuItem] {
        &self.pages[self.tab].items
    }
    fn pick_tab(&mut self, index: usize) {
        self.tab = index;
        self.tab_focused = true;
        self.active = self.items().iter().position(|i| i.enabled);
        self.scroll.set_offset(Point::default());
    }
    // Left and right on the header follow the order of the tabs even if
    // the popover opened to the left to stay inside the window.
    fn tab_key(&mut self, key: &str) -> bool {
        let count = self.pages.len();
        if count < 2 {
            return false;
        }
        let first = self.items().iter().position(|i| i.enabled);
        let last = self.items().iter().rposition(|i| i.enabled);
        match key {
            "left" if self.tab_focused => self.pick_tab((self.tab + count - 1) % count),
            "right" if self.tab_focused => self.pick_tab((self.tab + 1) % count),
            "up" | "down" | "enter" | "space" if self.tab_focused => {
                if let Some(i) = if key == "up" { last } else { first } {
                    self.tab_focused = false;
                    self.active = Some(i);
                    self.scroll.scroll_to_item(i);
                }
            }
            "up" if self.active == first => self.pick_tab(self.tab),
            "down" if self.active == last => self.pick_tab(self.tab),
            _ => return false,
        }
        true
    }
    fn step(&mut self, delta: isize) {
        let len = self.items().len();
        for n in 1..=len {
            let index = (self
                .active
                .map_or(if delta > 0 { -1 } else { 0 }, |i| i as isize)
                + delta * n as isize)
                .rem_euclid(len as isize) as usize;
            if self.items()[index].enabled {
                self.active = Some(index);
                self.scroll.scroll_to_item(index);
                break;
            }
        }
    }
    fn top(&self, index: usize) -> f32 {
        let header = if self.pages.len() > 1 { TAB_STRIP } else { 0. };
        header
            + FRAME
            + ROW * index as f32
            + SEPARATOR
                * self
                    .items()
                    .iter()
                    .take(index)
                    .filter(|i| i.divider)
                    .count() as f32
    }
}
type Select<T> = Rc<dyn Fn(&mut Surface<T>, SharedString, &mut Window, &mut Context<Surface<T>>)>;
/// An exiting layer holds no focus handles, callbacks, timers or subscriptions.
pub(crate) struct Closing {
    at: Instant,
    origin: Point<Pixels>,
    stack: Vec<Level>,
}

pub(crate) struct Popup<T: 'static> {
    origin: Point<Pixels>,
    focus: FocusHandle,
    restore: Option<FocusHandle>,
    stack: Vec<Level>,
    timer: Option<Task<()>>,
    pending: Option<(usize, usize)>,
    hovered: Option<(usize, usize)>,
    keyboard: bool,
    choose: Select<T>,
    _watches: [Subscription; 2],
}
impl<T: 'static> Surface<T> {
    pub fn show_menu(
        &mut self,
        at: Point<Pixels>,
        items: Vec<MenuItem>,
        w: &mut Window,
        cx: &mut Context<Self>,
        choose: impl Fn(&mut Self, SharedString, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.close_select();
        self.dismiss_menu(w, cx);
        if items.is_empty() {
            return;
        }
        let restore = w.focused(cx);
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        // A flyout is anchored in the current window's coordinate system.
        // Drop both watches with the popup, including when another replaces it.
        let viewport = w.viewport_size();
        let activation = cx.observe_window_activation(w, |ui, w, cx| {
            if !w.is_window_active() {
                ui.dismiss_menu(w, cx);
            }
        });
        let bounds = cx.observe_window_bounds(w, move |ui, w, cx| {
            if w.viewport_size() != viewport {
                ui.dismiss_menu(w, cx);
            }
        });
        self.overlay.menu_exit = None;
        self.overlay.menu = Some(Popup {
            _watches: [activation, bounds],
            origin: at,
            focus,
            restore,
            stack: vec![Level::new(
                vec![MenuPage::new("", items)],
                cx.background_executor().now(),
            )],
            timer: None,
            pending: None,
            hovered: None,
            keyboard: false,
            choose: Rc::new(choose),
        });
        menu_presence::track(w, cx);
        cx.notify();
    }
    pub fn menu_open(&self) -> bool {
        self.overlay.menu.is_some()
    }
    pub fn dismiss_menu(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = self.overlay.menu.take() {
            if let Some(handle) = menu.restore {
                handle.focus(w, cx);
            }
            if !cx.reduce_motion() {
                self.overlay.menu_exit = Some(Closing {
                    at: cx.background_executor().now(),
                    origin: menu.origin,
                    stack: menu.stack,
                });
            }
            menu_presence::clear(w, cx);
            cx.notify();
        }
    }
    fn menu_activate(
        &mut self,
        depth: usize,
        index: usize,
        hover: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = &mut self.overlay.menu else {
            return;
        };
        let Some(item) = menu
            .stack
            .get(depth)
            .and_then(|l| l.items().get(index))
            .filter(|item| item.enabled)
            .cloned()
        else {
            return;
        };
        menu.pending = None;
        menu.timer = None;
        menu.stack.truncate(depth + 1);
        menu.stack[depth].active = Some(index);
        if !item.pages.is_empty() {
            menu.stack.push(Level::child(
                item.pages,
                index,
                cx.background_executor().now(),
            ));
        } else if !hover {
            let choose = menu.choose.clone();
            self.dismiss_menu(w, cx);
            choose(self, item.key, w, cx);
        }
        cx.notify();
    }
    fn menu_hover(&mut self, depth: usize, index: usize, cx: &mut Context<Self>) {
        let Some(menu) = self.overlay.menu.as_mut() else {
            return;
        };
        menu.pending = None;
        menu.timer = None;
        menu.keyboard = false;
        menu.hovered = Some((depth, index));
        cx.notify();
        let open_owner = menu.stack.get(depth + 1).and_then(|next| next.owner);
        let Some(level) = menu.stack.get_mut(depth) else {
            return;
        };
        let Some(item) = level.items().get(index) else {
            return;
        };
        let branch = item.enabled && !item.pages.is_empty();
        let hovered = item.enabled.then_some(index);
        level.tab_focused = false;
        level.active = hovered;
        // Plain rows need no timer unless a sibling submenu is still visible.
        if open_owner == Some(index) || (!branch && open_owner.is_none()) {
            return;
        }
        menu.pending = Some((depth, index));
        menu.timer = Some(cx.spawn(async move |view, cx| {
            cx.background_executor().timer(SUBMENU_DELAY).await;
            let _ = view.update(cx, |ui, cx| {
                let Some(menu) = ui.overlay.menu.as_mut() else {
                    return;
                };
                let Some(level) = menu.stack.get(depth) else {
                    return;
                };
                if menu.pending != Some((depth, index)) || level.active != hovered {
                    return;
                }
                menu.pending = None;
                let pages = level.items()[index].pages.clone();
                menu.stack.truncate(depth + 1);
                if branch {
                    menu.stack
                        .push(Level::child(pages, index, cx.background_executor().now()));
                }
                cx.notify();
            });
        }));
    }
    fn menu_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &mut self.overlay.menu else {
            return;
        };
        menu.pending = None;
        menu.timer = None;
        let depth = menu.stack.len() - 1;
        menu.keyboard = true;
        menu.hovered = None;
        let level = &mut menu.stack[depth];
        if level.tab_key(key) {
            cx.notify();
            return;
        }
        let key = submenu_key(key, level.opens_left.get());
        match key {
            "escape" | "left" if depth > 0 => {
                let owner = menu.stack.pop().and_then(|closed| closed.owner);
                menu.stack[depth - 1].active = owner;
            }
            "escape" | "tab" => self.dismiss_menu(w, cx),
            "up" => level.step(-1),
            "down" => level.step(1),
            "home" | "end" => {
                level.tab_focused = false;
                level.active = if key == "home" {
                    level.items().iter().position(|i| i.enabled)
                } else {
                    level.items().iter().rposition(|i| i.enabled)
                };
                if let Some(i) = level.active {
                    level.scroll.scroll_to_item(i);
                }
            }
            "pageup" | "pagedown" if level.pages.len() > 1 => {
                let n = level.pages.len();
                level.pick_tab((level.tab + if key == "pageup" { n - 1 } else { 1 }) % n);
            }
            "enter" | "space" | "right" => {
                if let Some(index) = level.active {
                    self.menu_activate(depth, index, key == "right", w, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }
    pub(crate) fn menu_layer(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let now = cx.background_executor().now();
        let duration = crate::motion::duration(crate::design::timing::FAST);
        if self.overlay.menu_exit.as_ref().is_some_and(|exit| {
            cx.reduce_motion() || now.saturating_duration_since(exit.at) >= duration
        }) {
            self.overlay.menu_exit = None;
        }
        let active = self.overlay.menu.as_ref();
        let (stack, position, exit) = if let Some(menu) = active {
            (&menu.stack, menu.origin, None)
        } else {
            let leaving = self.overlay.menu_exit.as_ref()?;
            crate::motion::request_frame(w, cx);
            (&leaving.stack, leaving.origin, Some(leaving.at))
        };
        let p = self.palette();
        let viewport = w.viewport_size();
        let mut layer = if let Some(menu) = active {
            div()
                .id("menu-layer")
                .size_full()
                .track_focus(&menu.focus)
                .occlude()
                .capture_key_down(cx.listener(|ui, ev: &KeyDownEvent, w, cx| {
                    ui.menu_key(&ev.keystroke.key, w, cx);
                    cx.stop_propagation();
                }))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|ui, _, w, cx| {
                                ui.dismiss_menu(w, cx);
                                cx.stop_propagation();
                            }),
                        )
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(|ui, _, w, cx| {
                                ui.dismiss_menu(w, cx);
                                cx.stop_propagation();
                            }),
                        ),
                )
        } else {
            div()
                .id("exiting-menu")
                .size_full()
                .debug_selector(|| "exiting-menu".into())
        };
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let mut parent: Option<(Point<Pixels>, Size<Pixels>, f32)> = None;
        for (depth, level) in stack.iter().enumerate() {
            let items = level.items();
            let wide = level.pages.len() > 1;
            // The full tab strip and the largest page determine the footprint.
            // Switching pages near an edge must leave tab targets stationary.
            let tabs_width = if wide {
                level
                    .pages
                    .iter()
                    .map(|page| {
                        theme::text_width(&page.title, crate::design::typography::body(), w, cx)
                            .ceil()
                            + px(16.)
                    })
                    .fold(px(FRAME * 2.), |a, b| a + b)
                    + px(TAB_GAP) * level.pages.len().saturating_sub(1) as f32
            } else {
                px(0.)
            };
            let width = level
                .pages
                .iter()
                .flat_map(|page| page.items.iter())
                .map(|item| {
                    theme::text_width(&item.label, crate::design::typography::body(), w, cx)
                        + px(82.)
                        + item.shortcut.as_ref().map_or(px(0.), |s| {
                            theme::text_width(s, crate::design::typography::caption(), w, cx)
                        })
                })
                .fold(px(if wide { 246. } else { MIN_WIDTH }), Pixels::max)
                .max(tabs_width)
                .min((viewport.width - px(16.)).max(px(1.)));
            let height = level
                .pages
                .iter()
                .map(|page| {
                    let dividers = page.items.iter().filter(|it| it.divider).count();
                    px(FRAME * 2.
                        + if wide { TAB_STRIP } else { 0. }
                        + ROW * page.items.len() as f32
                        + SEPARATOR * dividers as f32)
                })
                .fold(px(0.), Pixels::max)
                .min((viewport.height - px(16.)).max(px(1.)));
            let extent = size(width, height);
            let origin = if let Some((at, area, y)) = parent {
                // Continue away from the root instead of doubling back over
                // an ancestor. For the first branch reserve room for one more
                // ordinary level when the opposite side can fit the cascade.
                let mut prefer_left = if depth > 1 {
                    stack[depth - 1].opens_left.get()
                } else {
                    rtl
                };
                if depth == 1
                    && level
                        .pages
                        .iter()
                        .flat_map(|page| page.items.iter())
                        .any(|item| item.enabled && !item.pages.is_empty())
                {
                    let needed = width + px(MIN_WIDTH + MARGIN);
                    let left = at.x >= needed;
                    let right = viewport.width - at.x - area.width >= needed;
                    if left != right {
                        prefer_left = left;
                    }
                }
                let pos = submenu_origin_in(at, area, y, extent, viewport, prefer_left);
                level.opens_left.set(pos.x < at.x);
                pos
            } else {
                menu_origin_in(position, extent, viewport, rtl)
            };
            // A pointer crossing the adjacent row must not move the open submenu.
            let next = stack.get(depth + 1);
            let owner = next.and_then(|sub| sub.owner);
            let anchor = owner.or(level.active).unwrap_or(0);
            let divider_height = if items.get(anchor).is_some_and(|i| i.divider) {
                SEPARATOR
            } else {
                0.
            };
            parent = Some((
                origin,
                extent,
                level.top(anchor) + divider_height + f32::from(level.scroll.offset().y),
            ));
            let shown = entered(
                level.born,
                cx.background_executor().now(),
                cx.reduce_motion(),
            );
            if shown < 1. {
                crate::motion::request_frame(w, cx);
            }
            let scrolls = px(level.top(items.len()) + FRAME) > height;
            if let Some(at) = exit {
                let fraction =
                    now.saturating_duration_since(at).as_secs_f32() / duration.as_secs_f32();
                let amount = entered(level.born, at, false) * (1. - theme::ease_in(fraction));
                // Reuse the final measured bounds. Paint passive rows so a
                // click through the fading menu reaches the current view.
                let face = div()
                    .id(("leaving-flyout", depth))
                    .absolute()
                    .left(origin.x)
                    .top(origin.y)
                    .w(width)
                    .h(height)
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .bg(widgets::solid(p.flyout))
                    .text_size(typography::body())
                    .line_height(theme::line_height())
                    .whitespace_nowrap()
                    .p(px(INSET))
                    .rounded(crate::design::radius::surface())
                    .border_1()
                    .border_color(p.stroke_strong)
                    .when(wide, |d| {
                        d.child(tab_strip(p).children(level.pages.iter().map(|page| {
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_grow(1.)
                                .px(space::RELATED)
                                .child(page.title.clone())
                        })))
                    })
                    .child(
                        div()
                            .relative()
                            .top(level.scroll.offset().y)
                            .when(scrolls, |d| d.pr(px(scrollbar::SIZE)))
                            .children(items.iter().enumerate().map(|(i, item)| {
                                let left = owner == Some(i)
                                    && next.is_some_and(|sub| sub.opens_left.get());
                                div()
                                    .when(item.divider, |d| d.child(separator(p)))
                                    .child(menu_row(div(), item, p, false, left))
                            })),
                    );
                layer = layer.child(presence::Transform::flyout(amount).paint(face));
                continue;
            }
            let Some(menu) = active else { continue };
            let tabs = tab_strip(p).children(level.pages.iter().enumerate().map(|(i, page)| {
                Button::new(("menu-tab", i))
                    .line_height(theme::line_height())
                    .debug_selector(move || format!("menu-tab-{depth}-{i}"))
                    .relative()
                    .flex_grow(1.)
                    .px(crate::design::space::RELATED)
                    .role(Role::Tab)
                    .selected(i == level.tab)
                    .aria_selected(i == level.tab)
                    .rounded(crate::design::radius::control())
                    .text_color(if i == level.tab { p.ink } else { p.muted })
                    .when(i == level.tab && level.tab_focused && menu.keyboard, |b| {
                        b.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(crate::design::radius::control())
                                .border_2()
                                .border_color(p.ink),
                        )
                    })
                    .when(i == level.tab, |b| {
                        b.child(
                            div()
                                .absolute()
                                .left(px(8.))
                                .right(px(8.))
                                .bottom_0()
                                .h(px(2.))
                                .rounded(crate::design::radius::HAIRLINE)
                                .bg(p.accent),
                        )
                    })
                    .hover(move |s| s.bg(p.hover))
                    .active(move |s| s.bg(p.press))
                    .child(page.title.clone())
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        if let Some(menu) = &mut ui.overlay.menu {
                            menu.pending = None;
                            menu.timer = None;
                            menu.stack.truncate(depth + 1);
                            menu.keyboard = false;
                            menu.hovered = None;
                            menu.stack[depth].pick_tab(i);
                            cx.notify();
                        }
                    }))
            }));
            let list = div()
                .id("items")
                .relative()
                .when(scrolls, |d| d.pr(px(scrollbar::SIZE)))
                .on_scroll(|_, _, cx| cx.stop_propagation())
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&level.scroll)
                .children(items.iter().enumerate().map(|(i, item)| {
                    let left = owner == Some(i) && next.is_some_and(|sub| sub.opens_left.get());
                    let lit = item.enabled
                        && (menu.hovered == Some((depth, i))
                            || (menu.keyboard
                                && depth + 1 == menu.stack.len()
                                && !level.tab_focused
                                && level.active == Some(i))
                            || owner == Some(i));
                    div()
                        .id(("menu-row", i))
                        .debug_selector(move || format!("menu-{depth}-{i}"))
                        .on_hover(cx.listener(move |ui, over: &bool, _, cx| {
                            if *over {
                                ui.menu_hover(depth, i, cx);
                            } else if let Some(menu) = &mut ui.overlay.menu {
                                if menu.hovered == Some((depth, i)) {
                                    menu.hovered = None;
                                    cx.notify();
                                }
                                if menu.pending == Some((depth, i)) {
                                    menu.pending = None;
                                    menu.timer = None;
                                }
                            }
                        }))
                        .when(item.divider, |d| d.child(separator(p)))
                        .child(
                            menu_row(
                                Button::new(item.key.clone()).relative(),
                                item,
                                p,
                                true,
                                left,
                            )
                            .role(Role::MenuItem)
                            .disabled(!item.enabled)
                            .accessibility_label(item.label.clone())
                            .when(lit, |b| b.bg(p.hover))
                            .when(item.enabled, |b| b.active(move |s| s.bg(p.press)))
                            .when(!item.pages.is_empty(), |b| {
                                b.aria_expanded(owner == Some(i))
                            })
                            .on_click(cx.listener(
                                move |ui, _, w, cx| ui.menu_activate(depth, i, false, w, cx),
                            )),
                        )
                }));
            let flyout = div()
                .id(("flyout", depth))
                .debug_selector(move || format!("flyout-{depth}"))
                .absolute()
                .occlude()
                .left(origin.x)
                .top(origin.y)
                .flex()
                .flex_col()
                .overflow_hidden()
                .w(width)
                .role(Role::Menu)
                .h(height)
                .text_size(crate::design::typography::body())
                .line_height(theme::line_height())
                .whitespace_nowrap()
                .when(depth > 0, |d| {
                    d.on_hover(cx.listener(move |ui, over: &bool, _, _| {
                        // Entering a child cancels the parent's pending change,
                        // never the timer its own first row just installed.
                        if *over
                            && let Some(menu) = &mut ui.overlay.menu
                            && menu.pending.is_some_and(|(parent, _)| parent < depth)
                        {
                            menu.pending = None;
                            menu.timer = None;
                        }
                    }))
                })
                .p(px(INSET))
                .rounded(crate::design::radius::surface())
                .bg(widgets::solid(p.flyout))
                .border_1()
                .border_color(p.stroke_strong)
                .when(wide, |d| d.child(tabs))
                .child(list)
                .when(scrolls, |d| {
                    d.child(scrollbar::scrollbar("menu-scroll", &level.scroll, p.dark))
                });
            layer = layer.child(presence::Transform::flyout(shown).paint(flyout));
        }
        Some(div().absolute().inset_0().child(layer).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{Level, MenuItem, MenuPage, menu_origin_in, submenu_origin_in};
    use gpui_kit::{point, px, size};
    #[test]
    fn key_navigation_skips_disabled_rows_and_wraps() {
        let mut level = Level::new(
            vec![MenuPage::new(
                "",
                vec![
                    MenuItem::new("a", "A"),
                    MenuItem::new("b", "B").disabled(true),
                    MenuItem::new("c", "C"),
                ],
            )],
            std::time::Instant::now(),
        );
        level.step(1);
        assert_eq!(level.active, Some(2));
        level.step(1);
        assert_eq!(level.active, Some(0));
    }
    #[test]
    fn flyouts_flip_away_from_screen_edges() {
        let vp = size(px(800.), px(600.));
        let s = size(px(220.), px(150.));
        let pos = menu_origin_in(point(px(790.), px(580.)), s, vp, false);
        assert_eq!(pos, point(px(570.), px(430.)));
        let sub = submenu_origin_in(pos, s, 95., s, vp, false);
        assert!(sub.x < pos.x && sub.y + s.height <= vp.height - px(8.));
    }
}
