//! Propagate an already painted card fill through GPUI's lazy child traversal.
use gpui_kit::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, WindowId,
};
use std::cell::Cell;

thread_local! {
    static BASE: Cell<Option<(WindowId, Hsla)>> = const { Cell::new(None) };
}

pub(super) fn background(window: WindowId) -> Option<Hsla> {
    BASE.get()
        .filter(|(id, _)| *id == window)
        .map(|(_, color)| color)
}

fn inside<R>(id: WindowId, fill: Hsla, visit: impl FnOnce() -> R) -> R {
    struct Restore(Option<(WindowId, Hsla)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            BASE.set(self.0);
        }
    }
    let _restore = Restore(BASE.replace(Some((id, fill))));
    visit()
}

/// Resolve inset brushes over the actual fill already painted by a parent.
/// Pass the same color used in `.bg(fill)`. The child keeps its original
/// layout and focus order. Do not use this on an unpainted container.
pub fn card_content(fill: Hsla, content: impl IntoElement) -> AnyElement {
    let child = content.into_any_element();
    if cfg!(windows) {
        Content { child, fill }.into_any_element()
    } else {
        child
    }
}

struct Content {
    child: AnyElement,
    fill: Hsla,
}

impl Element for Content {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = inside(w.window_handle().window_id(), self.fill, || {
            self.child.request_layout(w, cx)
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        // Virtual lists can build descendants during prepaint.
        inside(w.window_handle().window_id(), self.fill, || {
            self.child.prepaint(w, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        cx: &mut App,
    ) {
        inside(w.window_handle().window_id(), self.fill, || {
            self.child.paint(w, cx)
        });
    }
}

#[cfg(all(test, feature = "ui-tests"))]
#[test]
fn acrylic_parent_is_scoped_to_the_current_card_and_window() {
    use gpui_kit::{Empty, TestAppContext, black, white};
    let mut app = TestAppContext::single();
    let mut window = || {
        let (_, cx) = app.add_window_view(|_, _| Empty);
        cx.update(|w, _| w.window_handle().window_id())
    };
    let first = window();
    let second = window();
    assert_ne!(first, second);
    assert_eq!(background(first), None);
    inside(first, black(), || {
        assert_eq!(background(first), Some(black()));
        assert_eq!(background(second), None);
        inside(first, white(), || {
            assert_eq!(background(first), Some(white()))
        });
        assert_eq!(background(first), Some(black()));
        inside(second, white(), || {
            assert_eq!(background(first), None);
            assert_eq!(background(second), Some(white()));
        });
        assert_eq!(background(first), Some(black()));
    });
    assert_eq!(background(first), None);
    assert_eq!(background(second), None);
}

#[cfg(all(test, windows, feature = "ui-tests"))]
#[test]
fn setting_card_provides_its_fill_to_a_lazy_control_but_not_its_sibling() {
    use crate::component::SettingCard;
    use gpui_kit::{AppContext, Context, Entity, ParentElement, Render, TestAppContext, div};

    #[derive(Default)]
    struct Probe {
        rendered: bool,
        parent: Option<Hsla>,
    }
    impl Render for Probe {
        fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.rendered = true;
            self.parent = background(w.window_handle().window_id());
            div()
        }
    }
    struct Pair(Entity<Probe>, Entity<Probe>);
    impl Render for Pair {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(SettingCard::new("owner", "Options").control(self.0.clone()))
                .child(self.1.clone())
        }
    }
    let mut app = TestAppContext::single();
    app.update(crate::init);
    let (view, cx) = app
        .add_window_view(|_, cx| Pair(cx.new(|_| Probe::default()), cx.new(|_| Probe::default())));
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let fill = super::Palette::for_surface(w, cx, super::MaterialLayer::Card).layer;
        let pair = view.read(cx);
        let inner = pair.0.read(cx);
        let sibling = pair.1.read(cx);
        assert!(inner.rendered && sibling.rendered);
        assert_eq!(inner.parent, Some(fill));
        assert_eq!(sibling.parent, None);
    });
}
