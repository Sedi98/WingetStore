//! Tiny persisted preferences: one text file per setting in `%APPDATA%\WingetStore`.
use std::path::PathBuf;

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Window};

fn file(name: &str) -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("APPDATA")?)
            .join("WingetStore")
            .join(format!("{name}.txt")),
    )
}

pub fn read(name: &str) -> Option<String> {
    let text = std::fs::read_to_string(file(name)?).ok()?;
    Some(text.trim().to_string()).filter(|t| !t.is_empty())
}

pub fn write(name: &str, value: &str) {
    if let Some(f) = file(name) {
        if let Some(dir) = f.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(f, value);
    }
}

/// Colour scheme choice; `System` follows the Windows setting.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.code() == code)
    }

    /// Saved preference, `System` when none.
    pub fn load() -> Self {
        read("theme")
            .and_then(|c| Self::from_code(&c))
            .unwrap_or_default()
    }

    /// Apply to the running app and remember it.
    pub fn apply(self, window: &mut Window, cx: &mut App) {
        match self {
            Self::System => Theme::sync_system_appearance(Some(window), cx),
            Self::Light => Theme::change(ThemeMode::Light, Some(window), cx),
            Self::Dark => Theme::change(ThemeMode::Dark, Some(window), cx),
        }
    }

    pub fn save(self) {
        write("theme", self.code());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for p in ThemePref::ALL {
            assert_eq!(ThemePref::from_code(p.code()), Some(p));
        }
        assert_eq!(ThemePref::from_code("nope"), None);
    }
}
