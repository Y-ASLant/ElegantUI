// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
/// Which of the two families a choice is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// Every interface text: labels, figures, titles and hints.
    Interface,
    /// Paths, command lines, addresses and ports.
    Mono,
}

impl FontRole {
    pub const ALL: [FontRole; 2] = [FontRole::Interface, FontRole::Mono];

    /// The preference the family is saved under.
    pub const fn key(self) -> &'static str {
        match self {
            FontRole::Interface => "fontFamily",
            FontRole::Mono => "monoFontFamily",
        }
    }

    /// The role whose preference is `key`.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    /// The name of the role in dialog arguments and control identifiers.
    pub const fn as_str(self) -> &'static str {
        match self {
            FontRole::Interface => "interface",
            FontRole::Mono => "mono",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.as_str() == name)
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}
pub fn fallbacks(family: &str, list: &[&str], script: &[&str]) -> Vec<String> {
    let rest = match list.iter().position(|name| *name == family) {
        Some(at) => &list[at + 1..],
        None => list,
    };
    let mut out: Vec<String> = Vec::new();
    for name in rest
        .iter()
        .filter(|name| !script.contains(name))
        .chain(script)
    {
        if *name != family && !out.iter().any(|kept| kept == name) {
            out.push((*name).to_owned());
        }
    }
    out
}

/// Reject symbol faces for prose and proportional advances for code.
/// Some symbol fonts expose fallback metrics for letters. Exclude known icon
/// families before comparing the advances GPUI uses to draw text.
pub(crate) fn supports_role(system: &gpui_kit::TextSystem, name: &str, role: FontRole) -> bool {
    let lower = name.to_ascii_lowercase();
    if name.starts_with('@')
        || [
            "wingdings",
            "webdings",
            "icons",
            "symbol",
            "emoji",
            "mdl2 assets",
        ]
        .iter()
        .any(|term| lower.contains(term))
    {
        return false;
    }
    let id = system.resolve_font(&gpui_kit::font(name.to_string()));
    let width = |ch| {
        system
            .advance(id, gpui_kit::px(32.), ch)
            .ok()
            .map(|s| f32::from(s.width))
    };
    let Some(zero) = width('0') else { return false };
    zero > 0.
        && ['i', 'W', 'm', '1'].into_iter().all(|ch| {
            width(ch)
                .is_some_and(|w| w > 0. && (role == FontRole::Interface || (w - zero).abs() < 0.05))
        })
}
