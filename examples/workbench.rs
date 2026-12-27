//! A split desktop workspace with navigation, filtering, and an editable grid.
use elegant_ui::{self as ui, prelude::*};

pub struct Workspace {
    section: SharedString,
    items: Entity<Grid>,
    edits: Entity<DataGridState>,
    query: Entity<InputState>,
}

impl Workspace {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let rows = (1..=5000)
            .map(|i| {
                Row::new(format!("item-{i}"), format!("Design {i:04}"))
                    .cell(CellValue::new(i.to_string(), i as f64))
            })
            .collect();
        Self {
            section: "browse".into(),
            items: cx.new(|cx| {
                Grid::new(
                    vec![
                        Column::new("title", "Name", px(280.)),
                        Column::new("id", "ID", px(150.)),
                    ],
                    rows,
                    cx,
                )
            }),
            edits: cx.new(|cx| {
                DataGridState::new(
                    ["Key", "Value"],
                    [["Owner", "Studio"], ["Mode", "Local"]],
                    w,
                    cx,
                )
            }),
            query: cx.new(|cx| InputState::new(w, cx)),
        }
    }
}
impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let edit = self.section == "edit";
        let content = if edit {
            div().flex_1().min_h_0().child(DataGrid::new(&self.edits))
        } else {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    SearchField::new(&self.query)
                        .placeholder("Filter by name")
                        .on_change(cx.listener(|view, query: &SharedString, _, cx| {
                            view.items
                                .update(cx, |g, cx| g.set_filter_background(0, query, cx));
                        })),
                )
                .child(div().flex_1().min_h_0().child(self.items.clone()))
        };
        div()
            .size_full()
            .flex()
            .bg(p.background)
            .text_color(p.ink)
            .child(
                Sidebar::new("workspace")
                    .width(px(180.))
                    .selected(self.section.clone())
                    .item(SidebarItem::new("browse", "Library").icon("FolderIcon"))
                    .item(SidebarItem::new("edit", "Properties").icon("SettingsIcon"))
                    .on_change(cx.listener(|view, key: &SharedString, _, cx| {
                        view.section = key.clone();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .bg(p.layer)
                    .child(ui::layout::heading(
                        p,
                        if edit { "Properties" } else { "Library" },
                    ))
                    .child(content),
            )
    }
}
pub fn main() {
    kit::application().with_assets(Assets).run(|cx| {
        ui::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        let options = kit::WindowOptions {
            window_bounds: Some(kit::WindowBounds::centered(
                None,
                kit::size(px(880.), px(560.)),
                cx,
            )),
            ..Default::default()
        };
        kit::open_window(options, cx, |w, cx| {
            ui::theme::follow_system(w, cx).detach();
            cx.new(|cx| Workspace::new(w, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
