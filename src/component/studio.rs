//! Retained advanced layouts. GPUI Kit owns the drag targets, keyboard model,
//! live resize, tab order and serialized layout format.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
pub use dock::{
    DockArea as DockState, DockAreaState, DockEvent, DockLayout, DockPlacement, PanelEvent,
};
use gpui_kit::component::{carousel as slides, dock, grid_layout as grid};
pub use grid::{GridArea, GridItem, GridLayoutEvent, GridLayoutState, grid_drag_handle};
pub use slides::{CarouselEvent, CarouselState};

type DrawPane = Box<dyn Fn(&mut Window, &mut Context<DockPane>) -> AnyElement>;

/// A focusable panel with a stable name for DockAreaState. Keep its entity in the host.
pub struct DockPane {
    name: &'static str,
    title: SharedString,
    focus: FocusHandle,
    closable: bool,
    draw: DrawPane,
}
impl DockPane {
    pub fn new<E: IntoElement>(
        name: &'static str,
        title: impl Into<SharedString>,
        cx: &mut App,
        draw: impl Fn(&mut Window, &mut Context<Self>) -> E + 'static,
    ) -> Self {
        Self {
            name,
            title: title.into(),
            focus: cx.focus_handle(),
            closable: true,
            draw: Box::new(move |w, cx| draw(w, cx).into_any_element()),
        }
    }
    pub fn closable(mut self, value: bool) -> Self {
        self.closable = value;
        self
    }
}
impl Focusable for DockPane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl EventEmitter<PanelEvent> for DockPane {}
impl dock::BasePanel for DockPane {
    fn panel_name(&self) -> &'static str {
        self.name
    }
    fn closable(&self, _: &App) -> bool {
        self.closable
    }
}
impl dock::Panel for DockPane {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .text_size(design::typography::body())
            .child(self.title.clone())
    }
    fn inner_padding(&self, _: &App) -> bool {
        false
    }
}
impl Render for DockPane {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_inset(w, cx);
        div()
            .id("pane")
            .track_focus(&self.focus)
            .size_full()
            .min_w_0()
            .min_h_0()
            .text_size(design::typography::body())
            .text_color(p.ink)
            .bg(p.layer)
            .child((self.draw)(w, cx))
    }
}

#[derive(IntoElement)]
pub struct Dock {
    state: Entity<DockState>,
    change: Option<Callback<DockEvent>>,
}
impl Dock {
    pub fn tabs(panes: impl IntoIterator<Item = Entity<DockPane>>, cx: &App) -> DockLayout {
        panes.into_iter().fold(DockLayout::tabs(), |tabs, pane| {
            tabs.panel_view(dock::panel_handle(pane), cx)
        })
    }
    /// Install the styled renderer once, before any pane enters the layout.
    pub fn state(
        id: impl Into<SharedString>,
        layout: DockLayout,
        w: &mut Window,
        cx: &mut App,
    ) -> Entity<DockState> {
        let (state, skin) = dock::DockSkin::dock_area(id, None, w, cx);
        skin.set_panel_style(dock::PanelStyle::TabBar, cx);
        state.update(cx, |area, cx| area.set_center(layout, w, cx));
        state
    }
    pub fn new(state: &Entity<DockState>) -> Self {
        Self {
            state: state.clone(),
            change: None,
        }
    }
    pub fn on_change(mut self, f: impl Fn(&DockEvent, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Dock {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(f) = self.change {
            watch_event(
                &self.state,
                "dock-events",
                move |event, w, cx| f(event, w, cx),
                w,
                cx,
            );
        }
        let p = Palette::for_inset(w, cx);
        div()
            .size_full()
            .min_h_0()
            .min_w_0()
            .relative()
            .overflow_hidden()
            .rounded(design::radius::surface())
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .text_color(p.ink)
            .text_size(design::typography::body())
            .child(self.state)
    }
}

#[derive(IntoElement)]
pub struct GridLayout {
    id: ElementId,
    state: Entity<GridLayoutState>,
    items: Vec<GridItem>,
    row: Pixels,
    gap: Pixels,
    change: Option<Callback<GridLayoutEvent>>,
}
impl GridLayout {
    pub fn new(id: impl Into<ElementId>, state: &Entity<GridLayoutState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            items: vec![],
            row: px(44.),
            gap: px(8.),
            change: None,
        }
    }
    pub fn row_height(mut self, px_height: Pixels) -> Self {
        self.row = px_height.max(px(1.));
        self
    }
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap.max(px(0.));
        self
    }
    pub fn item(mut self, item: GridItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = GridItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&GridLayoutEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for GridLayout {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(f) = self.change {
            watch_event(
                &self.state,
                "grid-layout-events",
                move |e, w, cx| f(e, w, cx),
                w,
                cx,
            );
        }
        let p = Palette::for_inset(w, cx);
        let state = self.state.read(cx);
        let editable = state.is_draggable() || state.is_resizable();
        let radius = design::radius::group();
        // An outer spread paints through translucent tiles and expands the
        // silhouette without increasing its corner radius. An inset stroke
        // shares the tile's contour and does not move its content or grip.
        let outline = |color| BoxShadow {
            inset: true,
            ..base::box_shadow(0., 0., 0., px(2.), color)
        };
        grid::grid_layout(self.id, &self.state, cx)
            .w_full()
            .gap(self.gap)
            .row_height(rems(f32::from(self.row) / f32::from(w.rem_size())))
            .transition(theme::transition_slow(cx))
            .when(editable, |grid| {
                grid.selected_item(|s| {
                    s.border_color(transparent_black())
                        .bg(p.raised.blend(p.accent.opacity(design::opacity::SELECTED)))
                        .shadow(vec![outline(p.accent)])
                })
            })
            .focused_item(|s| {
                s.border_color(transparent_black())
                    .shadow(vec![outline(p.ink)])
            })
            .dragging_item(|s| s.bg(p.raised).border_color(p.accent).shadow_lg())
            .placeholder(move |_, _| {
                div()
                    .size_full()
                    .rounded(radius)
                    .bg(p.accent.opacity(0.08))
                    .border_1()
                    .border_dashed()
                    .border_color(p.accent.opacity(0.5))
                    .into_any_element()
            })
            .items(self.items.into_iter().map(|item| {
                item.rounded(radius)
                    .border_1()
                    .border_color(p.stroke)
                    .bg(p.layer_strong)
                    .text_color(p.ink)
                    .text_size(design::typography::body())
            }))
    }
}

/// A manually controlled sequence. The kit owns gestures, looping and arrow navigation.
#[derive(IntoElement)]
pub struct Carousel {
    accessibility_id: Option<SharedString>,
    id: ElementId,
    state: Entity<CarouselState>,
    slides: Vec<AnyElement>,
    label: SharedString,
    change: Option<Callback<usize>>,
}
impl Carousel {
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    pub fn new(id: impl Into<ElementId>, state: &Entity<CarouselState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: labels().carousel.into(),
            slides: vec![],
            accessibility_id: None,
            change: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn child(mut self, item: impl IntoElement) -> Self {
        self.slides.push(item.into_any_element());
        self
    }
    pub fn children<E: IntoElement>(mut self, items: impl IntoIterator<Item = E>) -> Self {
        self.slides
            .extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Carousel {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let count = self.slides.len();
        if count != self.state.read(cx).item_count() {
            self.state.update(cx, |s, cx| s.set_item_count(count, cx));
        }
        if let Some(f) = self.change {
            watch_event(
                &self.state,
                "slide-events",
                move |event: &CarouselEvent, w, cx| {
                    let CarouselEvent::Change(index) = event;
                    f(index, w, cx);
                },
                w,
                cx,
            );
        }
        let selected = self.state.read(cx).selected_index();
        let content = slides::CarouselContent::new(&self.state)
            .flex_1()
            .min_h_0()
            .rounded(design::radius::group())
            .children(self.slides.into_iter().enumerate().map(|(i, slide)| {
                slides::CarouselItem::new(("slide", i), i, &self.state)
                    .h_full()
                    .child(slide)
            }));
        let arrow = |back: bool| {
            let state = self.state.clone();
            let (icon, label, enabled) = if back {
                (
                    "ChevronLeft",
                    labels().previous_slide,
                    state.read(cx).has_previous(),
                )
            } else {
                (
                    "ChevronRight",
                    labels().next_slide,
                    state.read(cx).has_next(),
                )
            };
            Button::new(icon)
                .small()
                .variant(Tone::Ghost)
                .icon(icon)
                .accessibility_label(label)
                .disabled(!enabled)
                .on_click(move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        if back {
                            s.select_previous(cx)
                        } else {
                            s.select_next(cx)
                        }
                    });
                })
        };
        let previous = arrow(true);
        let next = arrow(false);
        let buttons = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(design::space::COMPACT)
            .flex_shrink_0()
            .child(previous)
            .children((0..count).map(|i| {
                let state = self.state.clone();
                let active = selected == Some(i);
                let level = crate::motion::transition(
                    (self.id.clone(), SharedString::from(format!("page-{i}"))),
                    f32::from(active),
                    crate::design::timing::CONTROL,
                    w,
                    cx,
                );
                base::Button::new(("page", i))
                    .rounded(design::radius::control())
                    .when(!active, |b| {
                        b.hover(move |s| s.bg(p.hover))
                            .active(move |s| s.bg(p.press))
                    })
                    .w(px(20.))
                    .h(px(24.))
                    .selected(active)
                    .accessibility_label(crate::i18n::interpolate(labels().slide, i + 1))
                    .child(
                        div()
                            .rounded_full()
                            .w(px(6. + 10. * level))
                            .h(px(6.))
                            .bg(theme::mix(p.stroke_strong, p.accent, level)),
                    )
                    .on_click(move |_, _, cx| {
                        state.update(cx, |s, cx| s.select_index(i, cx));
                    })
            }))
            .child(next);
        slides::Carousel::new(self.id, &self.state)
            .when_some(self.accessibility_id, |v, id| v.accessibility_id(id))
            .accessibility_label(self.label)
            .size_full()
            .min_h_0()
            .gap(design::space::COMPACT)
            .child(content)
            .when(count > 1, |d| d.child(buttons))
    }
}
