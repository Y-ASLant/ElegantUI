use super::*;
impl Props {
    // These are embeddable builders. The host owns entity state and callbacks.
    fn builder(&self, layout: bool) -> String {
        let label = "text";
        let declaration = if self.kind.text() {
            format!("    let text = {:?};\n", self.text)
        } else {
            String::new()
        };
        let mut args = "";
        let mut code = match self.kind {
            Button => {
                let mut b = format!(
                    "Button::new(\"action\").label({label}).variant(Tone::{:?}).loading({})",
                    TONES[self.tone], self.busy
                );
                b.push_str(&format!(".corner_radius(px({}.0))", RADII[self.radius]));
                if let Some(paint) = self.paint {
                    b.push_str(&format!(".accent(kit::rgb(0x{:06x}).into())", paint));
                }
                if self.icon != 0 {
                    b.push_str(&format!(".icon({:?})", ICONS[self.icon]));
                }
                b
            }
            Switch | Checkbox | Radio => {
                let kind = match self.kind {
                    Switch => "Switch",
                    Checkbox => "Checkbox",
                    _ => "Radio",
                };
                format!("{kind}::new(\"choice\").label({label}).checked(checked)")
            }
            Progress => format!(
                "Progress::new(\"progress\").label({label}).value({}.0).indeterminate({})",
                self.value * 20,
                self.busy
            ),
            Ring => format!(
                "ProgressCircle::new(\"export\").accessibility_label({:?}).value({}.0).loading({})",
                tr("导出进度"),
                self.value * 20,
                self.busy
            ),
            Pill => format!("StatusPill::new({label})"),
            Tag => format!("Tag::new(\"tag\").label({label})"),
            Alert => format!("Alert::new(\"alert\", {label})"),
            Badge => format!(
                "Badge::new().inline(true).count({}).child({label})",
                self.value * 20
            ),
            Avatar => format!("Avatar::new(\"avatar\").name({label})"),
            Link => format!("Link::new(\"link\").label({label})"),
            Label => format!("Label::new({label})"),
            Rating => "Rating::new(\"score\").value(rating)".to_owned(),
            Spinner => format!("Spinner::new(\"busy\").running({})", self.busy),
            EmptyState => format!("Empty::new(\"empty\").title({label})"),
            Skeleton => format!(
                "Skeleton::new(\"lines\").lines({}).loading({}).child(\"Ready\")",
                self.value.max(1),
                self.busy
            ),
            Keycaps => format!("Keycaps::new({label}.split('+'))"),
            Input | Search => {
                args = "input: &Entity<InputState>";
                let kind = if self.kind == Input {
                    "TextField"
                } else {
                    "SearchField"
                };
                format!("{kind}::new(input).placeholder({label})")
            }
            Scenario => {
                args = "content: impl IntoElement";
                "content".to_owned()
            }
        };
        if self.kind.status() {
            code.push_str(&format!(".variant(Status::{:?})", COLORS[self.color]));
        }
        if self.kind != Scenario {
            let size = ["XSmall", "Small", "Medium", "Large"][self.size];
            code.push_str(&format!(".with_size(ControlSize::{size})"));
        }
        if matches!(self.kind, Input | Search) && self.readonly {
            code.push_str(".readonly(true)");
        }
        match self.kind {
            Input if self.invalid => code.push_str(".invalid(true)"),
            Tag if self.outline => code.push_str(".outline()"),
            Alert if self.banner => code.push_str(".banner(true)"),
            Label if self.masked => code.push_str(".masked(true)"),
            Switch if self.show_label => code.push_str(".show_label(true)"),
            _ => {}
        }
        if self.kind.disabled() {
            code.push_str(&format!(".disabled({})", self.disabled));
        }
        let frame = self.frame_source();
        if self.kind.toggle() {
            args = "checked: bool, changed: impl Fn(&bool, &mut Window, &mut App) + 'static";
            code.push_str(".on_change(changed)");
        } else if self.kind == Rating {
            args = "rating: usize, changed: impl Fn(&usize, &mut Window, &mut App) + 'static";
            code.push_str(".on_change(changed)");
        } else if matches!(self.kind, Button | Link) {
            args = "click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static";
            code.push_str(".on_click(click)");
        }
        let comma = if args.is_empty() { "" } else { ",\n    " };
        let row = if self.kind == Radio {
            "    let child = RadioGroup::new(\"choices\").nested(props, 0).child(child);\n"
        } else if self.kind == Input {
            "    let child = div().w_full().min_w_0().child(child);\n"
        } else if self.kind == Progress {
            "    let child = div().w_full().min_w_0().flex().flex_col().gap_2().child(div().truncate().child(text)).child(child);\n"
        } else if self.kind == Switch {
            "    let child = div().flex().items_center().gap_2().child(text).child(child);\n"
        } else {
            ""
        };
        let row = row.replace(".nested(props, 0)", &self.child_edits(0));
        let code = code.replace(").", ")\n        .") + &self.edits();
        let target = if layout {
            format!("{frame}\n        .child(child)")
        } else {
            "child".into()
        };
        let args = if layout {
            format!(
                "{args}{comma}{}: Palette",
                if self.border || self.tinted {
                    "p"
                } else {
                    "_p"
                }
            )
        } else {
            args.to_owned()
        };
        let library = if self.kind == Scenario {
            "elegant_ui_gallery"
        } else {
            "elegant_ui"
        };
        format!(
            "use {library}::prelude::*;\n\npub fn sample({args}) -> impl IntoElement {{\n{declaration}    let child = {code};\n{row}    {target}\n}}\n"
        )
    }
    fn frame_source(&self) -> String {
        let align = ["start", "center", "end"][self.align];
        let mut frame = format!(
            "div().w_full().min_w_0().flex().items_center()\n        .justify_{align}().p(px({}.0))",
            PADDING[self.padding]
        );
        if self.width != 0 {
            frame.push_str(&format!("\n        .max_w(px({}.0))", WIDTH[self.width]));
        }
        if self.border {
            frame.push_str("\n        .border_1().border_color(p.stroke_strong)");
        }
        if self.tinted {
            frame.push_str("\n        .bg(p.accent.opacity(0.08))");
        }
        frame.push_str("\n        .rounded(design::radius::surface())");
        frame
    }
    pub(super) fn config_chain(&self) -> String {
        let mut chain = String::new();
        if self.enabled_method("with_size") {
            chain.push_str(&format!(
                "\n        .with_size(ControlSize::{:?})",
                SIZES[self.size]
            ));
        }
        if self.enabled_method("disabled") {
            chain.push_str(&format!("\n        .disabled({})", self.disabled));
        }
        chain.push_str(&self.edits());
        chain
    }

    fn sample_source(&self) -> Option<(String, bool)> {
        if self.picker() {
            return Some((self.select_source(), true));
        }
        let name = sample_name(self.id)?;
        let source = samples::source()?;
        let start = source.find(&format!("pub(in super::super) fn {name}("))?;
        let body = &source[start..];
        let end = body.find("\n}")? + 2;
        let definition = &body[..end];
        let (signature, body) = definition.split_at(definition.find("impl IntoElement")?);
        let window = if signature.contains("_w:") { "_w" } else { "w" };
        let context = if signature.contains("_cx:") {
            "_cx"
        } else {
            "cx"
        };
        // Substitute the trusted sample before inserting any user-authored literals.
        // A replacement must never parse a value as another code placeholder.
        let helper = if body.contains("grid_demo(") {
            let grid = &source[source.find("fn grid_demo(")?..];
            &grid[..grid.find("\n}")? + 2]
        } else {
            ""
        };
        let ty = self.primary();
        let mut replacements = vec![
            (".configured(props)".to_owned(), self.config_chain()),
            (
                format!("props.configurator::<{ty}>()"),
                format!("|item: {ty}| item{}", self.config_chain()),
            ),
        ];
        for slot in 0..self.items.len() {
            replacements.push((format!(".nested(props, {slot})"), self.child_edits(slot)));
        }
        let scoped = body.contains(".use_keyed_state(") || helper.contains(".use_keyed_state(");
        let mut rest = body;
        let mut body = String::new();
        while let Some((offset, token, value)) = replacements
            .iter()
            .filter_map(|(token, value)| rest.find(token).map(|i| (i, token, value)))
            .min_by_key(|(i, _, _)| *i)
        {
            body.push_str(&rest[..offset]);
            body.push_str(value);
            rest = &rest[offset + token.len()..];
        }
        body.push_str(rest);
        Some((
            format!(
                "pub fn sample<V: Render>({window}: &mut Window, {context}: &mut Context<V>) -> {body}\n{helper}\n"
            ),
            scoped,
        ))
    }

    pub(super) fn standalone(&self) -> bool {
        self.kind != Scenario || self.picker() || sample_name(self.id).is_some()
    }

    pub(super) fn dependency(&self) -> String {
        if !self.standalone() {
            let note = if super::super::locale::english() {
                "This demo uses the local Gallery. Adjust the path to your checkout."
            } else {
                "此演示使用本地 Gallery，请把路径改为源码仓库下的 gallery 目录。"
            };
            return format!(
                "[dependencies]\n# {note}\nelegant-ui-gallery = {{ path = \"../ElegantUI/gallery\", default-features = false }}\n"
            );
        }
        let version = ui::VERSION;
        let note = if super::super::locale::english() {
            format!(
                "Adjust the local path. Once published, replace path with version = {version:?}."
            )
        } else {
            format!("按实际位置修改本地路径。发布后可将 path 换为 version = {version:?}。")
        };
        format!(
            "[dependencies]\n# {note}\nelegant-ui = {{ path = \"../ElegantUI\", default-features = false }}\n"
        )
    }

    pub(super) fn component_source(&self) -> String {
        if let Some((source, scoped)) = self.sample_source() {
            let source = if scoped {
                // Build during layout so an enclosing row's ID also scopes state.
                let body = source
                    .strip_prefix("pub fn sample")
                    .expect("sample builder");
                format!(
                    r#"#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {{
    sample_with_id(core::panic::Location::caller(), cx)
}}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(
    id: impl Into<ElementId>, cx: &Context<V>,
) -> kit::AnyElement {{
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}}

fn build_sample{body}"#
                )
            } else {
                source
            };
            return format!("use elegant_ui::prelude::*;\n\n{source}");
        }
        if self.kind == Scenario {
            return ENTRIES
                .iter()
                .find(|e| e.id == self.id)
                .map_or_else(String::new, |entry| entry.source().to_owned());
        }
        self.builder(false)
    }

    pub(super) fn export(&self, id: &str) -> String {
        debug_assert_eq!(self.id, id);
        if self.picker() || sample_name(id).is_some() {
            let locale = super::super::locale::name();
            let snippet = self.component_source();
            let frame = self.frame_source();
            return format!(
                r#"{snippet}
struct Demo;
impl Render for Demo {{
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {{
        let p = Palette::current(cx);
        let child = sample(w, cx);
        div().size_full().flex().items_center().justify_center().p_4()
            .bg(p.background).text_color(p.ink)
            .child({frame}.child(child))
    }}
}}
fn main() {{
    ElegantApp::new().locale({locale:?}).run(|_, _| Demo);
}}
"#
            );
        }
        self.program()
    }

    fn program(&self) -> String {
        let id = self.id;
        let locale = super::super::locale::name();
        let mut text = self.builder(true);
        if self.kind == Scenario {
            text.push_str(&format!(
                "\nfn main() {{\n    elegant_ui_gallery::run_demo({id:?}, {locale:?}, |child, p| sample(child, p).into_any_element());\n}}\n"
            ));
            return text;
        }
        let (fields, initial, args) = match self.kind {
            Switch | Checkbox | Radio => (
                "checked: bool",
                format!("checked: {}", self.checked),
                "self.checked, cx.listener(|view, next: &bool, _, cx| {view.checked=*next; cx.notify();}), ",
            ),
            Rating => (
                "rating: usize",
                format!("rating: {}", self.value),
                "self.rating, cx.listener(|view, next: &usize, _, cx| {view.rating=*next; cx.notify();}), ",
            ),
            Button | Link => (
                "clicks: usize",
                "clicks: 0".into(),
                "cx.listener(|view, _, _, cx| {view.clicks+=1; cx.notify();}), ",
            ),
            Input | Search => (
                "input: Entity<InputState>",
                "input: _cx.new(|cx| InputState::new(w,cx))".into(),
                "&self.input, ",
            ),
            _ => ("", "".into(), ""),
        };
        let window = if matches!(self.kind, Input | Search) {
            "w"
        } else {
            "_w"
        };
        let feedback = if matches!(self.kind, Button | Link) {
            ".child(format!(\"Clicks · {}\", self.clicks))"
        } else {
            ""
        };
        text.push_str(&format!(
            r#"
pub struct Demo {{ {fields} }}
impl Demo {{
    pub fn new({window}: &mut Window, _cx: &mut Context<Self>) -> Self {{ Self {{ {initial} }} }}
}}
impl Render for Demo {{
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {{
        let p = Palette::current(cx);
        let widget = sample({args}p);
"#
        ));
        text.push_str(&format!("        div().size_full().flex().flex_col().gap_3().items_center().justify_center().p_6().bg(p.background).text_color(p.ink).child(widget){feedback}\n    }}\n}}\nfn main() {{\n    ElegantApp::new().locale({locale:?}).run(Demo::new);\n}}\n"));
        text
    }
}
