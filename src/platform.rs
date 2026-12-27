//! Host conventions that can be shared without native system services.
use gpui_kit::SharedString;

pub fn shortcut(key: &str) -> SharedString {
    if cfg!(target_os = "macos") {
        format!("⌘{key}").into()
    } else {
        format!("Ctrl+{key}").into()
    }
}

/// Use native UI and coding fonts where the Windows families aren't installed.
pub(crate) fn system_fonts(mono: bool) -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        if mono {
            &["SF Mono", "Menlo", "Monaco"]
        } else {
            &[".SystemUIFont", "Helvetica Neue", "PingFang SC"]
        }
    } else if cfg!(target_os = "linux") {
        if mono {
            &["JetBrains Mono", "Noto Sans Mono", "DejaVu Sans Mono"]
        } else {
            &["Cantarell", "Noto Sans", "DejaVu Sans"]
        }
    } else {
        &[]
    }
}

pub(crate) fn script_fonts() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &["PingFang SC", "Hiragino Sans", "Apple Color Emoji"]
    } else if cfg!(target_os = "linux") {
        &[
            "Noto Sans CJK SC",
            "WenQuanYi Micro Hei",
            "Noto Color Emoji",
        ]
    } else {
        &[]
    }
}
