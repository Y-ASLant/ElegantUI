//! The command list reports original coordinates after filtering. Convert them
//! to stable application keys before passing an event back to a caller.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
use gpui_kit::component::{IndexPath, command as kit};
pub use kit::CommandState;

pub struct CommandItem {
    key: SharedString,
    item: kit::CommandItem,
}
impl CommandItem {
    kit_options!(item; label(text: impl Into<SharedString>));
    pub fn child<E: IntoElement>(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.item = self.item.child(build);
        self
    }
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            item: kit::CommandItem::new().label(label),
        }
    }
    pub fn icon(mut self, name: &str) -> Self {
        self.item = self.item.icon(theme::glyph(name));
        self
    }
    pub fn keywords(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.item = self.item.keywords(values);
        self
    }
    pub fn checked(mut self, value: bool) -> Self {
        self.item = self.item.checked(value);
        self
    }
    pub fn action(mut self, action: Box<dyn Action>) -> Self {
        self.item = self.item.action(action);
        self
    }
}
impl Disableable for CommandItem {
    fn disabled(mut self, value: bool) -> Self {
        self.item = self.item.disabled(value);
        self
    }
}

#[derive(IntoElement)]
pub struct Command {
    inner: kit::Command,
    items: Vec<SharedString>,
    groups: Vec<Vec<SharedString>>,
    bounce: bool,
    border: bool,
    select: Option<Callback<SharedString>>,
    confirm: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
}
impl Command {
    kit_options!(inner;
        searchable(enabled: bool),
        filterable(enabled: bool),
        highlight_matches(enabled: bool),
        aria_label(text: impl Into<SharedString>),
        accessibility_id(id: impl Into<SharedString>),
        max_h(height: impl Into<DefiniteLength>),
    );
    pub fn separator(mut self) -> Self {
        self.inner = self.inner.separator();
        self
    }
    pub fn scroll_bounce(mut self, enabled: bool) -> Self {
        self.bounce = enabled;
        self
    }
    pub fn bordered(mut self, enabled: bool) -> Self {
        self.border = enabled;
        self
    }
    pub fn header<E: IntoElement>(
        mut self,
        draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.inner = self.inner.header(draw);
        self
    }
    pub fn footer<E: IntoElement>(
        mut self,
        draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.inner = self.inner.footer(draw);
        self
    }
    pub fn empty<E: IntoElement>(
        mut self,
        draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.inner = self.inner.empty(draw);
        self
    }
    pub fn new(state: &Entity<CommandState>) -> Self {
        Self {
            inner: kit::Command::new(state)
                .placeholder(labels().search_commands)
                .aria_label(labels().command_palette)
                .highlight_matches(true)
                .empty(|_, _, cx| {
                    div()
                        .w_full()
                        .py_4()
                        .text_center()
                        .text_size(design::typography::body())
                        .text_color(Palette::current(cx).muted)
                        .child(labels().no_commands)
                }),
            bounce: true,
            border: true,
            items: vec![],
            groups: vec![],
            select: None,
            confirm: None,
            size: ControlSize::Medium,
        }
    }
    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item.key);
        self.inner = self.inner.item(item.item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        for item in items {
            self = self.item(item);
        }
        self
    }
    pub fn group(
        mut self,
        title: impl Into<SharedString>,
        items: impl IntoIterator<Item = CommandItem>,
    ) -> Self {
        let items = items.into_iter().collect::<Vec<_>>();
        if !items.is_empty() {
            self.groups
                .push(items.iter().map(|i| i.key.clone()).collect());
            self.inner = self.inner.group(
                kit::CommandGroup::new()
                    .label(title)
                    .items(items.into_iter().map(|i| i.item)),
            );
        }
        self
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.placeholder(text);
        self
    }
    /// Fix the palette height so filtering does not move a centered dialog.
    pub fn height(mut self, value: Pixels) -> Self {
        self.inner = self.inner.h(value);
        self
    }
    pub fn max_height(mut self, value: Pixels) -> Self {
        self.inner = self.inner.max_h(value);
        self
    }
    pub fn on_query(mut self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_query(f);
        self
    }
    pub fn on_cancel(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_cancel(f);
        self
    }
    /// Compatibility spelling of [Self::on_change].
    pub fn on_select(self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }
    /// Reports the highlighted command key. Use on_confirm for execution.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
    pub fn on_confirm(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.confirm = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Command {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        // Kit's coordinates count ungrouped entries as section zero even
        // when separators and named sections are interleaved on screen.
        let mut keys = self.groups;
        if !self.items.is_empty() {
            keys.insert(0, self.items);
        }
        let keys = Rc::new(keys);
        let dispatch = |f: Callback<SharedString>| {
            let keys = keys.clone();
            move |ix: IndexPath, w: &mut Window, cx: &mut App| {
                if let Some(key) = keys.get(ix.section).and_then(|g| g.get(ix.row)) {
                    f(key, w, cx);
                }
            }
        };
        div()
            .w_full()
            .min_w_0()
            .rounded(design::radius::surface())
            .when(self.border, |d| d.border_1())
            .border_color(p.stroke_strong)
            .bg(widgets::flyout_background(p.flyout))
            .text_color(p.ink)
            .text_size(design::typography::body())
            .overflow_hidden()
            .child(
                self.inner
                    .bordered(false)
                    .with_size(self.size)
                    .scroll_bounce(self.bounce && !cx.reduce_motion())
                    .when_some(self.select, |v, f| v.on_select(dispatch(f)))
                    .when_some(self.confirm, |v, f| v.on_confirm(dispatch(f))),
            )
    }
}
