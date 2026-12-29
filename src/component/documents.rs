//! Source editing, patch review and rich text. Keep document state in the host.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
pub use diff::{
    DiffEvent, DiffFile, DiffLinePosition, DiffLineRange, DiffMode, DiffParseError, DiffSide,
    DiffState,
};
use gpui_kit::component::{diff, input, text as rich};
pub use input::EditorState;
pub use rich::{TaskToggleEvent, TextViewState};

fn document_frame(p: Palette) -> Div {
    div()
        .relative()
        .size_full()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        .border(design::border_width())
        .border_color(p.stroke)
        .rounded(design::radius::group())
        .bg(p.control_face)
        .text_color(p.ink)
        .text_size(design::typography::body())
        .line_height(theme::line_height())
}

/// A code editor with the kit's undo history, selections, IME and search.
#[derive(IntoElement)]
pub struct Editor {
    state: Entity<EditorState>,
    input: input::Editor,
    event: Option<Callback<InputEvent>>,
    label: SharedString,
    readonly: bool,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    change: Option<Callback<SharedString>>,
}
editing_options!(Editor, input::Editor);
impl Editor {
    pub fn new(state: &Entity<EditorState>) -> Self {
        Self {
            state: state.clone(),
            input: input::Editor::new(state),
            event: None,
            label: labels().code_editor.into(),
            readonly: false,
            disabled: false,
            size: ControlSize::Medium,
            change: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Editor {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let focused = !self.disabled && self.state.focus_handle(cx).is_focused(w);
        if let Some(event) = self.event {
            watch_event(
                &self.state,
                "input-events",
                move |e, w, cx| event(e, w, cx),
                w,
                cx,
            );
        }
        let id = self.state.entity_id();
        if let Some(f) = self.change {
            let state = self.state.clone();
            watch_event(
                &self.state,
                "editor-events",
                move |event: &InputEvent, w, cx| {
                    if matches!(event, InputEvent::Change) {
                        f(&state.read(cx).value(), w, cx);
                    }
                },
                w,
                cx,
            );
        }
        div()
            .size_full()
            .relative()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(
                document_frame(p)
                    .font_family(theme::mono_font())
                    .when(!focused, |d| {
                        d.child(widgets::control_edge_for(
                            &p,
                            design::radius::group(),
                            design::border_width(),
                        ))
                    })
                    .child(
                        self.input
                            .appearance(false)
                            .bordered(false)
                            .readonly(self.readonly)
                            .disabled(self.disabled)
                            .aria_label(self.label)
                            .with_size(self.size)
                            .h(relative(1.))
                            .font_family(theme::mono_font())
                            .text_size(design::typography::body())
                            .line_height(relative(1.55)),
                    ),
            )
            .child(field::focus_line(id, p.accent, focused).radius(design::radius::group()))
    }
}

/// Review a parsed unified patch. DiffState owns selection, file folds and split mode.
#[derive(IntoElement)]
pub struct Diff {
    state: Entity<DiffState>,
    diff: diff::Diff,
    change: Option<Callback<DiffEvent>>,
}
impl Diff {
    kit_options!(diff;
        syntax_highlight(enabled: bool),
        sticky_header(enabled: bool),
        hover_highlight(highlight: diff::DiffHoverHighlight),
        hunk_separator(separator: diff::DiffHunkSeparator),
        change_indicator(indicator: diff::DiffChangeIndicator),
        change_background(enabled: bool),
        horizontal_scrollbar_mode(mode: scroll::ScrollbarMode),
        annotations(items: impl IntoIterator<Item = diff::DiffAnnotation>),
        decorations(items: impl IntoIterator<Item = diff::DiffDecoration>),
        span_highlights(items: impl IntoIterator<Item = diff::DiffSpanHighlight>),
        gutter_markers(items: impl IntoIterator<Item = diff::DiffGutterMarker>),
        text_cursor(cursor: CursorStyle),
        on_add_annotation(handler: impl Fn(&DiffLineRange, &mut Window, &mut App) + 'static),
        on_line_hover(handler: impl Fn(Option<&DiffLinePosition>, &mut Window, &mut App) + 'static),
        on_text_hover(handler: impl Fn(Option<&diff::DiffTextPosition>, Modifiers, &mut Window, &mut App) + 'static),
        on_text_click(handler: impl Fn(&diff::DiffTextPosition, &ClickEvent, &mut Window, &mut App) -> bool + 'static),
    );
    pub fn notice<E: IntoElement>(
        mut self,
        draw: impl Fn(&DiffFile, &mut Window, &mut App) -> Option<E> + 'static,
    ) -> Self {
        self.diff = self.diff.notice(draw);
        self
    }
    pub fn new(state: &Entity<DiffState>) -> Self {
        Self {
            state: state.clone(),
            diff: diff::Diff::new(state),
            change: None,
        }
    }
    pub fn header_visible(mut self, value: bool) -> Self {
        self.diff = self.diff.header_visible(value);
        self
    }
    pub fn line_number(mut self, value: bool) -> Self {
        self.diff = self.diff.line_number(value);
        self
    }
    pub fn soft_wrap(mut self, value: bool) -> Self {
        self.diff = self.diff.soft_wrap(value);
        self
    }
    pub fn split_ratio(mut self, value: f32) -> Self {
        self.diff = self.diff.split_ratio(value);
        self
    }
    pub fn on_line_click(
        mut self,
        f: impl Fn(&DiffLinePosition, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.diff = self.diff.on_line_click(f);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&DiffEvent, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
macro_rules! diff_slots {
    ($($method:ident => $native:ident($data:ty)),+ $(,)?) => {
        impl Diff {
            $(pub fn $method<E: IntoElement>(mut self, draw: impl Fn(&$data, &mut Window, &mut App) -> E + 'static) -> Self {
                self.diff = self.diff.$native(draw);
                self
            })+
        }
    };
}
diff_slots! {
    render_annotation => render_annotation(diff::DiffAnnotation),
    annotation_content => render_annotation(diff::DiffAnnotation),
    render_gutter_marker => render_gutter_marker(diff::DiffGutterMarker),
    render_header => render_header(DiffFile),
    render_header_prefix => render_header_prefix(DiffFile),
    render_header_title_suffix => render_header_title_suffix(DiffFile),
    render_header_suffix => render_header_suffix(DiffFile),
    header => render_header(DiffFile),
    header_prefix => render_header_prefix(DiffFile),
    header_title_suffix => render_header_title_suffix(DiffFile),
    header_suffix => render_header_suffix(DiffFile),
}
impl RenderOnce for Diff {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(f) = self.change {
            watch_event(
                &self.state,
                "diff-events",
                move |event, w, cx| f(event, w, cx),
                w,
                cx,
            );
        }
        document_frame(Palette::current(cx))
            .font_family(theme::mono_font())
            .child(self.diff.size_full())
    }
}

/// Selectable Markdown or HTML. Use a persistent TextViewState for changing documents.
#[derive(Clone, IntoElement)]
pub struct TextView {
    inner: rich::TextView,
    fade: bool,
    custom_code_style: bool,
}
impl TextView {
    kit_options!(inner;
        image_source(resolver: impl Fn(&SharedUri) -> ImageSource + Send + Sync + 'static),
        style(style: rich::TextViewStyle),
        list_style(style: StyleRefinement),
        blockquote_style(style: StyleRefinement),
        selection_format(format: rich::SelectionFormat),
        max_lines(count: usize),
        link(resolve: impl Fn(&base::text::Link, &App) -> Option<base::text::Link> + Send + Sync + 'static),
        link_tooltip(build: impl Fn(&SharedString, &mut Window, &mut App) -> AnyView + Send + Sync + 'static),
        on_link_hover(f: impl Fn(Option<&SharedString>, &mut Window, &mut App) + Send + Sync + 'static),
        on_reveal(f: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static),
        markdown_extensions(value: rich::MarkdownExtensions),
        markdown_block_parser(parser: impl for<'a> Fn(&rich::markdown_ast::Node, &rich::MarkdownParseContext<'a>) -> Option<rich::MarkdownNode> + Send + Sync + 'static),
        motion(motion: rich::TextViewMotion),
        plugin(plugin: impl rich::TextViewPlugin),
    );
    pub fn inline_code_style(mut self, style: StyleRefinement) -> Self {
        self.custom_code_style = true;
        self.inner = self.inner.inline_code_style(style);
        self
    }
    pub fn markdown_mdx(mut self) -> Self {
        self.inner = self.inner.markdown_mdx();
        self
    }
    pub fn code_block_actions<E: IntoElement>(
        mut self,
        draw: impl Fn(&base::text::CodeBlock, &mut Window, &mut App) -> E + Send + Sync + 'static,
    ) -> Self {
        self.inner = self.inner.code_block_actions(draw);
        self
    }
    pub fn table_actions<E: IntoElement>(
        mut self,
        draw: impl Fn(&rich::TableData, &mut Window, &mut App) -> E + Send + Sync + 'static,
    ) -> Self {
        self.inner = self.inner.table_actions(draw);
        self
    }
    pub fn markdown_block_renderer<E: IntoElement>(
        mut self,
        name: impl Into<SharedString>,
        draw: impl Fn(&rich::MarkdownNode, &mut Window, &mut App) -> E + Send + Sync + 'static,
    ) -> Self {
        self.inner = self.inner.markdown_block_renderer(name, draw);
        self
    }
    pub fn new(state: &Entity<TextViewState>) -> Self {
        Self {
            inner: rich::TextView::new(state),
            custom_code_style: false,
            fade: false,
        }
    }
    pub fn markdown(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            inner: rich::TextView::markdown(id, source),
            custom_code_style: false,
            fade: false,
        }
    }
    pub fn html(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            inner: rich::TextView::html(id, source),
            custom_code_style: false,
            fade: false,
        }
    }
    pub fn selectable(mut self, value: bool) -> Self {
        self.inner = self.inner.selectable(value);
        self
    }
    pub fn scrollable(mut self, value: bool) -> Self {
        self.inner = self.inner.scrollable(value);
        self
    }
    pub fn stream_fade(mut self, value: bool) -> Self {
        self.fade = value;
        self
    }
    pub fn on_link_click(
        mut self,
        f: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.inner = self.inner.on_link_click(f);
        self
    }
    pub fn on_task_toggle(
        mut self,
        f: impl Fn(&TaskToggleEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.inner = self.inner.on_task_toggle(f);
        self
    }

    /// Measure with the same typography and inline code style used when rendered.
    /// Call during render or prepaint. This parses the document synchronously.
    pub fn measure(
        &self,
        width: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<Size<Pixels>, SharedString> {
        self.clone().styled_view(cx).measure(width, window, cx)
    }
    fn styled_view(self, cx: &App) -> rich::TextView {
        let p = Palette::current(cx);
        self.inner
            .stream_fade(self.fade && !cx.reduce_motion())
            .w_full()
            .text_color(p.ink)
            .text_size(design::typography::body())
            .line_height(relative(1.55))
            .when(!self.custom_code_style, |view| {
                view.inline_code_style(
                    StyleRefinement::default()
                        .font_family(theme::mono_font())
                        .bg(p.hover_strong)
                        .text_color(p.accent)
                        .rounded(design::radius::inset())
                        .px(design::space::COMPACT),
                )
            })
    }
}
impl RenderOnce for TextView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.styled_view(cx)
    }
}
