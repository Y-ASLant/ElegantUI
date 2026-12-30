//! The transfer document deliberately omits device IDs and app-specific settings.
use super::super::locale::english as gallery_english;
use super::super::locale::tr;
use super::{Options, Scheme, View, change, ui};
use anyhow::{Result, ensure};
use gpui_kit::*;
use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::{Path, PathBuf},
};
use ui::{ToastKind, theme::ThemeStyle};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Document {
    version: u8,
    scheme: Scheme,
    style: ThemeStyle,
    font_size: u8,
    families: [Option<String>; 2],
}

impl From<&Options> for Document {
    fn from(p: &Options) -> Self {
        let mut style = p.style;
        if !p.mica {
            style.tokens.material = ui::theme::Material::Solid;
        }
        Self {
            version: 1,
            scheme: p.scheme,
            style,
            font_size: p.font_size,
            families: p.families.clone(),
        }
    }
}

impl Document {
    fn parse(data: &[u8]) -> Result<Self> {
        ensure!(data.len() <= 65536, tr("文件超过 64 KiB"));
        let doc: Self = serde_json::from_slice(data)?;
        ensure!(
            doc.style.tokens.bounded() == doc.style.tokens,
            tr("主题度量超出范围")
        );
        ensure!(doc.version == 1, tr("不支持的主题文件版本"));
        ensure!(
            (12..=16).contains(&doc.font_size),
            tr("字号须在 12 到 16 之间")
        );
        for name in doc.families.iter().flatten() {
            ensure!(
                !name.trim().is_empty() && name.len() <= 512 && !name.chars().any(char::is_control),
                tr("字体名称无效")
            );
        }
        for dark in [false, true] {
            let colors = doc.style.colors(dark);
            let fg = colors
                .foreground
                .map(|v| v.color())
                .unwrap_or_else(|| rgb(if dark { 0xf1f2f6 } else { 0x1b1c22 }).into());
            let bg = colors
                .background
                .map(|v| v.color())
                .unwrap_or_else(|| rgb(if dark { 0x202020 } else { 0xf3f3f3 }).into());
            ensure!(
                ui::theme::contrast_ratio(fg, bg) >= 4.5,
                tr("正文与背景对比度不足 4.5:1")
            );
        }
        Ok(doc)
    }

    fn install(self, options: &mut Options) {
        options.scheme = self.scheme;
        options.style = self.style;
        options.mica = self.style.tokens.material != ui::theme::Material::Solid;
        options.font_size = self.font_size;
        options.families = self.families;
        options.accent = false;
    }
}

fn load(path: PathBuf) -> Result<Document> {
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(65537)
        .read_to_end(&mut data)?;
    Document::parse(&data)
}

pub(super) fn import(_: &View, w: &mut Window, cx: &mut Context<View>) {
    let pick = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(tr("导入主题 JSON").into()),
    });
    let owner = cx.weak_entity();
    w.spawn(cx, async move |cx| {
        let result: Result<_> = async {
            let Some(path) = pick.await??.and_then(|mut paths| paths.pop()) else {
                return Ok(None);
            };
            cx.background_executor()
                .spawn(async move { load(path) })
                .await
                .map(Some)
        }
        .await;
        let _ = cx.update(|w, cx| {
            owner.update(cx, |ui, cx| {
                match result {
                    Ok(Some(doc)) => {
                        change(ui, w, cx, |options| doc.install(options));
                        ui.notify_toast(ToastKind::Success, tr("已导入主题"));
                    }
                    Err(e) => ui.notify_toast(
                        ToastKind::Error,
                        local_fmt!(
                            "导入失败，保留原主题。{e}",
                            "Import failed. Original theme kept. {e}"
                        ),
                    ),
                    Ok(None) => return,
                }
                cx.notify();
            })
        });
    })
    .detach();
}

pub(super) fn export(ui: &View, w: &mut Window, cx: &mut Context<View>) {
    let doc = Document::from(&ui.model().preferences.profile.options);
    let pick = cx.prompt_for_new_path(Path::new("."), Some("ElegantUI.theme.json"));
    let owner = cx.weak_entity();
    w.spawn(cx, async move |cx| {
        let result: Result<_> = async {
            let Some(path) = pick.await?? else {
                return Ok(false);
            };
            cx.background_executor()
                .spawn(async move {
                    std::fs::write(path, serde_json::to_vec_pretty(&doc)?)?;
                    Ok(true)
                })
                .await
        }
        .await;
        let _ = cx.update(|_, cx| {
            owner.update(cx, |ui, cx| {
                match result {
                    Ok(true) => ui.notify_toast(ToastKind::Success, tr("已导出主题")),
                    Err(e) => ui.notify_toast(
                        ToastKind::Error,
                        local_fmt!("导出失败。{e}", "Export failed. {e}"),
                    ),
                    Ok(false) => return,
                }
                cx.notify();
            })
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::{Document, Options};
    #[test]
    fn theme_round_trip_is_portable_and_checked_before_applying() {
        let mut profile = Options {
            font_size: 16,
            hardware: false,
            ..Default::default()
        };
        profile.style.radius = 9;
        let doc = Document::from(&profile);
        let bytes = serde_json::to_vec(&doc).unwrap();
        let mut other = Options::default();
        Document::parse(&bytes).unwrap().install(&mut other);
        assert_eq!(Document::from(&other), doc);
        assert!(other.hardware);
        let mut invalid = serde_json::to_value(doc).unwrap();
        invalid["style"]["light"]["foreground"] = "#FFFFFF".into();
        assert!(Document::parse(&serde_json::to_vec(&invalid).unwrap()).is_err());
        assert!(Document::parse(&[0; 65537]).is_err());
    }
}
