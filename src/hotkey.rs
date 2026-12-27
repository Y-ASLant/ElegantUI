// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
pub(crate) const ALT: u32 = 1;
pub(crate) const CTRL: u32 = 2;
pub(crate) const SHIFT: u32 = 4;
pub(crate) const WIN: u32 = 8;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Table {
    keys: Vec<Key>,
    reserved: Vec<String>,
    task_manager: Vec<String>,
    editing: Vec<String>,
}

/// A main key a combination may have.
#[derive(Deserialize)]
pub(crate) struct Key {
    /// Stable settings identifier, paired with a Windows virtual key.
    pub(crate) code: String,
    vk: u16,
    pub(crate) group: String,
    /// What a keyboard prints on it, for a key the layout gives no character.
    #[serde(default)]
    pub(crate) label: Option<String>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../resources/hotkey-table.json")).expect("hotkey-table.json")
});

/// The key `code` names, in any case.
pub(crate) fn key_by_code(code: &str) -> Option<&'static Key> {
    key_index(code).map(|index| &TABLE.keys[index])
}

fn key_index(code: &str) -> Option<usize> {
    TABLE
        .keys
        .iter()
        .position(|k| k.code.eq_ignore_ascii_case(code))
}

/// The stored form of a combination: `Ctrl+Alt+Shift+Super+<code>`, the
/// modifiers in that order.
pub(crate) fn stored_form(mods: u32, code: &str) -> String {
    let mut parts = Vec::new();
    for (bit, name) in [
        (CTRL, "Ctrl"),
        (ALT, "Alt"),
        (SHIFT, "Shift"),
        (WIN, "Super"),
    ] {
        if mods & bit != 0 {
            parts.push(name);
        }
    }
    parts.push(code);
    parts.join("+")
}

/// Maps the active keyboard layout's character back to RegisterHotKey's VK.
/// The UI receives characters, so US punctuation tables would misrecord AZERTY
/// digits, German OEM keys and Cyrillic letters.
#[cfg(windows)]
pub(crate) fn character_key(text: &str) -> Option<(String, bool)> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT, VkKeyScanW};
    let mut chars = text.chars();
    let character = chars.next()?;
    if chars.next().is_some() || character.len_utf16() != 1 {
        return None;
    }
    // MapVirtualKey produces uppercase non-Latin letters even without Shift.
    let non_latin_letter = !character.is_ascii() && character.is_alphabetic();
    let character = if non_latin_letter {
        character.to_lowercase().next()?
    } else {
        character
    };
    let mapped = unsafe { VkKeyScanW(character as u16) };
    let (code, shifted) = layout_key(mapped)?;
    let shifted = if non_latin_letter {
        (unsafe { GetKeyState(VK_SHIFT.0 as i32) }) < 0
    } else {
        shifted
    };
    Some((code, shifted))
}

#[cfg(windows)]
fn layout_key(mapped: i16) -> Option<(String, bool)> {
    if mapped == -1 {
        return None;
    }
    let mapped = mapped as u16;
    // AltGr, Hankaku and layout-specific shift states are text input modifiers.
    if mapped >> 8 & !1 != 0 {
        return None;
    }
    let key = TABLE.keys.iter().find(|key| key.vk == mapped & 0xff)?;
    Some((key.code.clone(), mapped >> 8 & 1 != 0))
}

/// A printable VK label from the current layout; stored accelerator codes stay stable.
#[cfg(windows)]
pub(crate) fn character_label(code: &str) -> Option<String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyW};
    let key = TABLE.keys.iter().find(|key| key.code == code)?;
    if !matches!(key.group.as_str(), "letter" | "digit" | "symbol") {
        return None;
    }
    mapped_label(unsafe { MapVirtualKeyW(key.vk as u32, MAPVK_VK_TO_CHAR) })
}

#[cfg(windows)]
fn mapped_label(mapped: u32) -> Option<String> {
    // The high bit marks a dead key; the low word still names its printed glyph.
    char::from_u32(mapped & 0xffff)
        .filter(|c| !c.is_control())
        .map(|c| c.to_string())
}

/// A parsed combination: modifier bits and an index into the key table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accelerator {
    mods: u32,
    key: usize,
}

impl Accelerator {
    pub(crate) fn key(&self) -> &'static Key {
        &TABLE.keys[self.key]
    }

    /// The stored form (`stored_form`).
    pub fn canonical(&self) -> String {
        stored_form(self.mods, &self.key().code)
    }

    /// Within the 0x0000–0xBFFF that RegisterHotKey leaves to applications.
    pub fn id(&self) -> i32 {
        1 + ((self.mods << 8) | u32::from(self.key().vk)) as i32
    }

    /// RegisterHotKey's modifier bits.
    pub(crate) fn modifiers(&self) -> u32 {
        self.mods
    }

    /// The virtual key RegisterHotKey takes.
    pub fn virtual_key(&self) -> u16 {
        self.key().vk
    }
}

/// Why a combination is refused; the page explains each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Issue {
    /// Not of the form `Modifier+…+Key`.
    Invalid,
    /// Modifiers only.
    NoKey,
    /// Not in the key table, a media key, or Pause with Ctrl.
    Unsupported,
    LockKey,
    /// Neither Ctrl, Alt nor Win (F13–F24 and Shift+F1–F11 aside; Shift+F10
    /// is reserved).
    NeedsModifier,
    /// Used by Windows or by every program (Alt+F4, F12, ...).
    Reserved,
    /// Ctrl+Shift+Esc, which opens the task manager.
    TaskManager,
    /// Copy, paste and the like.
    Editing,
}

impl Issue {
    /// The name the issue is told by, which the page's texts are keyed by.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::NoKey => "noKey",
            Self::Unsupported => "unsupported",
            Self::LockKey => "lockKey",
            Self::NeedsModifier => "needsModifier",
            Self::Reserved => "reserved",
            Self::TaskManager => "taskManager",
            Self::Editing => "editing",
        }
    }
}

/// Reads a stored or hand-written combination: any case, a few aliases, and
/// `NumpadEnter` as `Enter` (the same key to Windows).
pub fn parse(text: &str) -> Result<Accelerator, Issue> {
    let tokens: Vec<&str> = text.split('+').map(str::trim).collect();
    if tokens.iter().any(|t| t.is_empty()) {
        return Err(Issue::Invalid);
    }
    let (last, rest) = tokens.split_last().ok_or(Issue::Invalid)?;
    let mut mods = 0;
    for token in rest {
        mods |= modifier(token).ok_or(Issue::Invalid)?;
    }
    if modifier(last).is_some() {
        return Err(Issue::NoKey);
    }
    let key = key_named(last).ok_or(Issue::Unsupported)?;
    Ok(Accelerator { mods, key })
}

fn modifier(token: &str) -> Option<u32> {
    match token.to_ascii_lowercase().as_str() {
        "ctrl" | "control" | "commandorcontrol" | "commandorctrl" | "cmdorctrl"
        | "cmdorcontrol" => Some(CTRL),
        "alt" | "option" => Some(ALT),
        "shift" => Some(SHIFT),
        "super" | "win" | "meta" | "cmd" | "command" => Some(WIN),
        _ => None,
    }
}

/// The key a combination's last part names, by its code or an alias.
fn key_named(token: &str) -> Option<usize> {
    let lower = token.to_ascii_lowercase();
    let name = match lower.as_str() {
        "esc" => "Escape".to_string(),
        "numpadenter" => "Enter".to_string(),
        "up" | "down" | "left" | "right" => format!("Arrow{lower}"),
        s if s.len() == 1 && s.as_bytes()[0].is_ascii_lowercase() => format!("Key{s}"),
        s if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => format!("Digit{s}"),
        _ => lower,
    };
    key_index(&name)
}

/// The rules for a new combination. Saved ones are registered as they are,
/// so tightening these never takes a working hotkey away.
pub fn check(a: &Accelerator) -> Result<(), Issue> {
    let key = a.key();
    match key.group.as_str() {
        "media" => return Err(Issue::Unsupported),
        "lock" => return Err(Issue::LockKey),
        _ => {}
    }
    let name = a.canonical();
    if TABLE.reserved.contains(&name) {
        return Err(Issue::Reserved);
    }
    if TABLE.task_manager.contains(&name) {
        return Err(Issue::TaskManager);
    }
    if TABLE.editing.contains(&name) {
        return Err(Issue::Editing);
    }
    // With Ctrl down the keyboard sends Break, which Windows reports as
    // VK_CANCEL: a hotkey on Ctrl+…+VK_PAUSE would never fire.
    if key.code == "Pause" && a.mods & CTRL != 0 {
        return Err(Issue::Unsupported);
    }
    let shift_function = a.mods == SHIFT && key.group == "function";
    if a.mods & (CTRL | ALT | WIN) == 0 && key.group != "extra" && !shift_function {
        return Err(Issue::NeedsModifier);
    }
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn character_key(text: &str) -> Option<(String, bool)> {
    key_named(text).map(|i| (TABLE.keys[i].code.clone(), false))
}
#[cfg(not(windows))]
pub(crate) fn character_label(_: &str) -> Option<String> {
    None
}
