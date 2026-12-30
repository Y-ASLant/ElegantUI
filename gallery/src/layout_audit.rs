//! Measure each sample and both caption actions in the actual Gallery layout.
use super::{ENTRIES, Entry, View, card, gallery, metrics, preview};
use gpui_kit::{
    AppContext, Bounds, Context, Div, Global, InteractiveElement, ParentElement, Pixels, Stateful,
    Styled, TestAppContext, Window, base, div, px, size,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
pub(super) struct Probe {
    entry: &'static Entry,
    width: Pixels,
    pub(super) child: Rc<Cell<Option<Bounds<Pixels>>>>,
}
impl Global for Probe {}

impl Probe {
    pub(super) fn render(self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> Stateful<Div> {
        let content = if ui.model().detail.is_some() {
            preview(ui, self.entry, w, cx).w(self.width)
        } else {
            div()
                .w(self.width)
                .flex()
                .child(card(ui, self.entry, w, cx))
                .id("probe-card")
        };
        div().id("layout-probe").size_full().child(content)
    }
}

#[test]
fn all_samples_fit_the_preview_at_supported_type_sizes() {
    measure_previews(false);
}

#[test]
fn english_previews_at_minimum_width_keep_their_gutters_and_localized_names() {
    super::locale::scoped(true, || measure_previews(true));
}

fn measure_previews(english: bool) {
    let _locale = super::locale::test_locale_guard();
    let mut app = TestAppContext::single();
    app.update(elegant_ui::init);
    app.update(|cx| {
        super::locale::apply(english, cx);
        cx.set_reduce_motion(true);
    });
    let mut view = None;
    let (_, cx) = app.add_window_view(|w, cx| {
        let g = cx.new(|cx| gallery(w, cx));
        view = Some(g.clone());
        base::Root::new(g, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(size(px(super::MIN_WINDOW_WIDTH), px(560.)));
    let child = Rc::new(Cell::new(None));
    let mut issues = Vec::new();
    if english {
        cx.simulate_accessibility_activation();
    }
    for font in [12., 13., 16.] {
        cx.update(|w, cx| {
            elegant_ui::theme::set_font_size(font);
            elegant_ui::apply(gpui_kit::component::ThemeMode::Light, w, cx);
        });
        let border = px(2. * super::BORDER);
        let chrome = elegant_ui::component::WindowChrome::default();
        let page = chrome
            .content_size(
                size(px(super::MIN_WINDOW_WIDTH), px(560.)),
                metrics::extent(super::SIDE),
            )
            .width
            - super::page_gutter(chrome) * 2.;
        for mode in ["grid", "list", "detail"] {
            let list = mode == "list";
            let detail = mode == "detail";
            for entry in ENTRIES {
                let width = if detail {
                    page - border
                } else if list {
                    page
                } else {
                    metrics::extent(super::MIN_CARD)
                };
                child.set(None);
                cx.update(|w, cx| {
                    cx.set_global(Probe {
                        entry,
                        width,
                        child: child.clone(),
                    });
                    view.update(cx, |ui, cx| {
                        ui.model_mut().detail = detail.then_some(entry);
                        ui.model_mut().list = list;
                        cx.notify();
                    });
                    w.draw(cx).clear(cx);
                    w.draw(cx).clear(cx);
                    if english && font == 13. && mode == "grid" {
                        let tree: serde_json::Value = serde_json::from_str(
                            &w.debug_a11y_tree_json().expect("Accessibility enabled"),
                        )
                        .unwrap();
                        for node in tree["nodes"].as_object().unwrap().values() {
                            let aria = &node["aria"];
                            for property in ["label", "description", "placeholder", "value"] {
                                if let Some(text) = aria[property].as_str()
                                    && text.chars().any(|ch| ('一'..='鿿').contains(&ch))
                                {
                                    issues.push(format!("{} {property}={text}", entry.id));
                                }
                            }
                        }
                    }
                });
                let frame = cx
                    .debug_bounds(if detail {
                        "gallery-detail-preview"
                    } else {
                        "preview-frame"
                    })
                    .expect(entry.id);
                if !detail {
                    let footer = cx.debug_bounds("caption-frame").expect(entry.id);
                    let source = cx.debug_bounds("caption-source").expect(entry.id);
                    let star = cx.debug_bounds("caption-favorite").expect(entry.id);
                    let edge =
                        elegant_ui::design::space::scaled(elegant_ui::design::space::COMPACT);
                    let divider = if list { px(0.) } else { px(super::BORDER) };
                    let gaps = [
                        source.left() - footer.left(),
                        star.left() - source.right(),
                        footer.right() - star.right(),
                        source.top() - footer.top() - divider,
                        footer.bottom() - source.bottom(),
                        star.top() - footer.top() - divider,
                        footer.bottom() - star.bottom(),
                    ];
                    if gaps.iter().any(|actual| (*actual - edge).abs() > px(1.)) {
                        issues.push(format!(
                            "{mode} {font} {}: expected {edge:?}, got {gaps:?}",
                            entry.id
                        ));
                    }
                }
                let actual = child
                    .get()
                    .unwrap_or_else(|| panic!("unmeasured {}", entry.id));
                let x = actual.left() - frame.left();
                let y = actual.top() - frame.top();
                let right = frame.right() - actual.right();
                let bottom = frame.bottom() - actual.bottom();
                // Allow one logical pixel for rounding. The border and
                // focus ring still need a clear gutter around the sample.
                let inset = super::card_inset() - px(1.);
                if x < inset
                    || right < inset
                    || y < px(7.)
                    || bottom < px(7.)
                    || (x - right).abs() > px(1.)
                    || (y - bottom).abs() > px(1.)
                {
                    issues.push(format!(
                        "{mode} {font} {}: x={x:?}/{right:?}, y={y:?}/{bottom:?}",
                        entry.id
                    ));
                }
            }
        }
    }
    elegant_ui::theme::set_font_size(elegant_ui::theme::base_font_size());
    assert!(issues.is_empty(), "{}", issues.join("\n"));
}
