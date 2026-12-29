//! An ordinary GPUI view with no application host, also builds with --no-default-features.
use elegant_ui::{self as ui, prelude::*};

struct Preferences {
    enabled: bool,
    name: Entity<InputState>,
}

impl Render for Preferences {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui::Palette::current(cx);
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(palette.background)
            .text_color(palette.ink)
            .child(
                div()
                    .w(px(280.))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(ui::layout::heading(palette, "提醒设置"))
                    .child(
                        TextField::new(&self.name)
                            .placeholder("提醒名称")
                            .clearable(true),
                    )
                    .child(
                        ui::layout::row_for(cx)
                            .justify_between()
                            .child("允许提醒")
                            .child(Switch::new("alerts").label("允许提醒").bind(
                                self,
                                cx,
                                |view| &mut view.enabled,
                            )),
                    )
                    .child(
                        Button::new("apply")
                            .label("应用")
                            .icon("CheckIcon")
                            .variant(Tone::Accent)
                            .on_click(cx.listener(|view, _, w, cx| {
                                let text = if view.enabled {
                                    "已开启提醒"
                                } else {
                                    "已关闭提醒"
                                };
                                Toast::new(text)
                                    .title(view.name.read(cx).value().to_string())
                                    .variant(ToastKind::Success)
                                    .show(w, cx);
                            })),
                    ),
            )
    }
}

fn main() {
    ElegantApp::new()
        .title("提醒设置")
        .size(460., 320.)
        .locale("zh-CN")
        .run(|window, cx| Preferences {
            enabled: false,
            name: cx.new(|cx| InputState::new(window, cx)),
        });
}
