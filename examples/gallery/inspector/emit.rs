use super::*;
impl Props {
    // These are embeddable builders. The host owns entity state and callbacks.
    fn builder(&self) -> String {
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
                b.push_str(&format!(
                    ".corner_radius(px({}.0)).preview_state(PreviewState::{:?})",
                    RADII[self.radius], STATES[self.button_state]
                ));
                if self.paint != 0 {
                    b.push_str(&format!(
                        ".accent(kit::rgb(0x{:06x}).into())",
                        PAINTS[self.paint]
                    ));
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
                "ProgressCircle::new(\"export\").accessibility_label(\"导出进度\").value({}.0).loading({})",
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
        frame.push_str(&format!("\n        .rounded(px({}.0))", RADII[self.radius]));
        if self.paint > 0 {
            frame.push_str(&format!(
                "\n        .bg(kit::Hsla::from(kit::rgb(0x{:06x})).opacity(0.18))",
                PAINTS[self.paint]
            ));
        }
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
        let row = if self.kind == Input {
            "    let child = div().w_full().min_w_0().child(child);\n"
        } else if self.kind == Progress {
            "    let child = div().w_full().min_w_0().flex().flex_col().gap_2().child(div().truncate().child(text)).child(child);\n"
        } else if self.kind == Switch {
            "    let child = div().flex().items_center().gap_2().child(text).child(child);\n"
        } else {
            ""
        };
        let palette = if self.border || self.tinted {
            "p"
        } else {
            "_p"
        };
        let code = code.replace(").", ")\n        .");
        format!(
            "use elegant_ui::prelude::*;\n\npub fn sample(\n    {args}{comma}{palette}: Palette,\n) -> impl IntoElement {{\n{declaration}    let child = {code};\n{row}    {frame}\n        .child(child)\n}}\n"
        )
    }
}

impl Props {
    pub(super) fn export(&self, id: &str) -> String {
        let mut text = self.builder();
        let recipe = recipes::recipe(id, SIZES[self.size], self.disabled);
        if self.kind == Scenario && recipe.is_none() {
            text.push_str(&format!("\n// Enable the optional elegant-ui feature \"showcase\" for the sample data.\nfn main() {{\n    elegant_ui::showcase::run_demo({id:?}, |child, p| sample(child, p).into_any_element());\n}}\n"));
            return text;
        }
        let (fields, initial, args) = if let Some(recipe) = recipe {
            recipe
        } else {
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
            (fields, initial, args.to_owned())
        };
        let feedback = if matches!(self.kind, Button | Link) {
            ".child(format!(\"Clicks · {}\", self.clicks))"
        } else {
            ""
        };
        text.push_str(&format!(
            r#"
struct Demo {{ {fields} }}

impl Render for Demo {{
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {{
        let p = Palette::current(cx);
        div().size_full().flex().flex_col().gap_3().items_center().justify_center().p_6()
            .bg(p.background).text_color(p.ink)
            .child(sample({args}p)){feedback}
    }}
}}

fn main() {{
    kit::application().with_assets(Assets).run(|cx| {{
        elegant_ui::init(cx);
        elegant_ui::set_locale("zh-CN",cx);
        cx.on_window_closed(|cx, _| {{
            if cx.windows().is_empty() {{ cx.quit(); }}
        }}).detach();
        kit::open_window(kit::WindowOptions::default(),cx, |w,cx| {{
            elegant_ui::theme::follow_system(w, cx).detach();
            cx.new(|_cx| Demo {{ {initial} }})
        }}).detach_and_log_err(cx);
        cx.activate(true);
    }});
}}
"#
        ));
        text
    }
}
