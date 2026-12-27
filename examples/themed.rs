//! A standalone host that applies a theme without Gallery state or file I/O.
use elegant_ui::{self as ui, prelude::*};

struct Demo {
    dark: Option<bool>,
    compact: bool,
}

impl Demo {
    fn apply(&self, w: &mut Window, cx: &mut App) {
        let mut style = ThemeStyle::default();
        style.radius = 7;
        style.density = if self.compact {
            Density::Compact
        } else {
            Density::Standard
        };
        style.speed = ui::motion::Speed::Normal;
        style.light.accent = Some(ThemeColor::rgb(0, 116, 88));
        style.dark.accent = Some(ThemeColor::rgb(81, 214, 163));
        let mode = match self.dark {
            Some(true) => ThemeMode::Dark,
            Some(false) => ThemeMode::Light,
            None => w.appearance().into(),
        };
        style.apply(mode, w, cx);
    }
}

impl Render for Demo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_6()
            .gap_3()
            .bg(p.background)
            .text_color(p.ink)
            .child(ui::layout::heading(p, "Workspace"))
            .child(
                SettingCard::new("theme", "Dark theme")
                    .icon("ThemeIcon")
                    .control(
                        Switch::new("mode")
                            .label("Dark theme")
                            .checked(p.dark)
                            .on_change(cx.listener(|view, dark: &bool, w, cx| {
                                view.dark = Some(*dark);
                                view.apply(w, cx);
                            })),
                    ),
            )
            .child(
                Checkbox::new("compact")
                    .label("Compact controls")
                    .checked(self.compact)
                    .on_change(cx.listener(|view, compact: &bool, w, cx| {
                        view.compact = *compact;
                        view.apply(w, cx);
                    })),
            )
            .child(
                Button::new("close")
                    .label("Done")
                    .variant(Tone::Accent)
                    .on_click(|_, w, _| w.remove_window()),
            )
    }
}

fn main() {
    kit::application().with_assets(Assets).run(|cx| {
        ui::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = kit::WindowOptions {
            window_bounds: Some(kit::WindowBounds::centered(
                None,
                kit::size(px(420.), px(290.)),
                cx,
            )),
            ..Default::default()
        };
        kit::open_window(options, cx, |w, cx| {
            let view = Demo {
                dark: None,
                compact: false,
            };
            view.apply(w, cx);
            cx.new(|cx| {
                cx.observe_window_appearance(w, |view: &mut Demo, w, cx| {
                    if view.dark.is_none() {
                        view.apply(w, cx);
                    }
                })
                .detach();
                view
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
