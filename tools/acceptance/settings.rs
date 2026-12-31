//! A downstream application built against the unpacked SDK. No Gallery dependency.
mod support;
use elegant_ui::{self as ui, prelude::*};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Options {
    reminders: bool,
    dark: bool,
}

impl Options {
    fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => match bytes.as_slice() {
                [1, reminders @ 0..=1, dark @ 0..=1] => Ok(Self {
                    reminders: *reminders != 0,
                    dark: *dark != 0,
                }),
                _ => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "无法识别设置文件",
                )),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    fn save(self, path: &Path) -> io::Result<()> {
        let pending = path.with_added_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&pending)?;
        let write = file
            .write_all(&[1, self.reminders.into(), self.dark.into()])
            .and_then(|_| file.sync_all());
        drop(file);
        let result = write.and_then(|_| fs::rename(&pending, path));
        if result.is_err() {
            let _ = fs::remove_file(pending);
        }
        result
    }

    fn preview(self, w: &mut Window, cx: &mut App) {
        ui::apply(
            if self.dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            w,
            cx,
        );
    }
}

struct Settings {
    path: PathBuf,
    saved: Options,
    draft: Options,
    search: Entity<InputState>,
    page: SharedString,
    problem: Option<String>,
}

impl Settings {
    fn new(path: PathBuf, saved: Options, w: &mut Window, cx: &mut Context<Self>) -> Self {
        saved.preview(w, cx);
        Self {
            path,
            saved,
            draft: saved,
            page: "general".into(),
            problem: None,
            search: cx.new(|cx| InputState::new(w, cx)),
        }
    }

    fn save(&mut self) {
        match self.draft.save(&self.path) {
            Ok(()) => {
                self.saved = self.draft;
                self.problem = None;
            }
            Err(error) => self.problem = Some(format!("无法保存，修改已保留。{error}")),
        }
    }

    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.draft = self.saved;
        self.draft.preview(w, cx);
        self.problem = None;
        cx.notify();
    }

    fn visible(&self, section: &str, label: &str, cx: &App) -> bool {
        let query = self.search.read(cx).value();
        let query = query.trim();
        if query.is_empty() {
            self.page == section
        } else {
            label.contains(query)
        }
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::current(cx);
        let general = self.visible("general", "库存提醒", cx);
        let appearance = self.visible("appearance", "深色主题", cx);
        let dirty = self.saved != self.draft;
        div()
            .size_full()
            .bg(palette.background)
            .text_color(palette.ink)
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .child(layout::heading(palette, "工作区设置"))
            .child(
                SearchField::new(&self.search)
                    .placeholder("搜索全部设置")
                    .on_change(cx.listener(|_, _: &SharedString, _, cx| cx.notify())),
            )
            .child(
                Segments::new("pages")
                    .items([
                        Segment::new("general", "常规"),
                        Segment::new("appearance", "外观"),
                    ])
                    .selected(self.page.clone())
                    .on_change(cx.listener(|view, page: &SharedString, w, cx| {
                        view.page = page.clone();
                        view.search.update(cx, |s, cx| s.set_value("", w, cx));
                        cx.notify();
                    })),
            )
            .when(general, |d| {
                d.child(
                    SettingCard::new("alerts", "库存提醒").control(
                        Switch::new("reminders")
                            .label("库存提醒")
                            .checked(self.draft.reminders)
                            .on_change(cx.listener(|view, enabled: &bool, _, cx| {
                                view.draft.reminders = *enabled;
                                cx.notify();
                            })),
                    ),
                )
            })
            .when(appearance, |d| {
                d.child(
                    SettingCard::new("theme", "深色主题").control(
                        Switch::new("dark")
                            .label("深色主题")
                            .checked(self.draft.dark)
                            .on_change(cx.listener(|view, dark: &bool, w, cx| {
                                view.draft.dark = *dark;
                                view.draft.preview(w, cx);
                                cx.notify();
                            })),
                    ),
                )
            })
            .when(!appearance && !general, |d| d.child("没有匹配的设置"))
            .child(layout::spacer())
            .when_some(self.problem.clone(), |d, error| {
                d.child(div().text_color(palette.danger).child(error))
            })
            .child(
                layout::row_for(cx)
                    .child(if dirty {
                        "有未保存的修改"
                    } else {
                        "当前设置已同步"
                    })
                    .child(layout::spacer())
                    .child(
                        Button::new("cancel")
                            .label("撤销")
                            .disabled(!dirty)
                            .on_click(cx.listener(|view, _, w, cx| view.reset(w, cx))),
                    )
                    .child(
                        Button::new("save")
                            .variant(Tone::Accent)
                            .label("保存")
                            .disabled(!dirty)
                            .on_click(cx.listener(|view, _, _, cx| {
                                view.save();
                                cx.notify();
                            })),
                    ),
            )
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("workspace-settings.bin"));
    let saved = Options::load(&path)?;
    support::run(
        ElegantApp::new()
            .title("工作区设置")
            .size(560., 460.)
            .locale("zh-CN"),
        move |w, cx| Settings::new(path, saved, w, cx),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::TestAppContext;

    #[test]
    fn failure_preserves_draft_and_reopening_loads_only_the_committed_value() {
        let root = PathBuf::from("settings-fixture");
        fs::create_dir(&root).unwrap();
        let path = root.join("settings.bin");
        let mut app = TestAppContext::single();
        app.update(ui::init);
        let (view, cx) =
            app.add_window_view(|w, cx| Settings::new(path.clone(), Options::default(), w, cx));
        cx.update(|w, cx| {
            view.update(cx, |s, cx| {
                s.draft.reminders = true;
                s.page = "appearance".into();
                s.search
                    .update(cx, |query, cx| query.set_value("库存", w, cx));
                assert!(s.visible("general", "库存提醒", cx));
                assert!(!s.visible("appearance", "深色主题", cx));
                s.save();
                assert!(s.problem.is_none());
                s.draft.dark = true;
                s.draft.preview(w, cx);
                assert!(Palette::current(cx).dark);
                s.path = root.join("missing").join("settings.bin");
                s.save();
                assert!(s.problem.is_some() && s.draft.dark);
                assert_eq!(Options::load(&path).unwrap(), s.saved);
                s.reset(w, cx);
                assert!(!s.draft.dark && !Palette::current(cx).dark);
                s.path = path.clone();
                s.draft.dark = true;
                s.save();
                assert!(s.problem.is_none());
                s.draft.reminders = false;
            });
            w.remove_window();
        });
        drop(view);
        app.run_until_parked();
        let saved = Options::load(&path).unwrap();
        let (view, cx) = app.add_window_view(|w, cx| Settings::new(path.clone(), saved, w, cx));
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert_eq!(
                view.read(cx).draft,
                Options {
                    reminders: true,
                    dark: true
                }
            );
            assert!(Palette::current(cx).dark);
        });
        fs::remove_file(&path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
