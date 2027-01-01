//! Colours for the UI. Views read them with `cx.theme().colors`, never as literals.

use std::sync::Arc;

use gpui::{App, Global, Hsla, SharedString, Window, WindowAppearance, rgb};
use refineable::Refineable;
use serde::Deserialize;

/// Whether a theme is light or dark, and so which built-in theme fills its gaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    Light,
    Dark,
}

impl From<WindowAppearance> for Appearance {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}

/// Colours named by purpose, not by hue.
///
/// The field names are also the keys in theme files, so renaming one breaks users' themes.
/// Adding one is safe: themes that don't set it get the built-in colour.
#[derive(Clone, Debug, PartialEq, Refineable)]
#[refineable(Debug, Deserialize)]
pub struct ThemeColors {
    /// The window itself, behind everything else.
    pub background: Hsla,
    /// Panels set apart from the background, such as a sidebar or toolbar.
    pub surface: Hsla,
    /// Things floating above the window, such as menus and dialogs.
    pub elevated_surface: Hsla,

    pub border: Hsla,
    /// Border of the element with keyboard focus.
    pub border_focused: Hsla,

    pub text: Hsla,
    /// Secondary text, such as file sizes and dates.
    pub text_muted: Hsla,
    pub text_disabled: Hsla,
    /// Text on top of `accent`.
    pub text_on_accent: Hsla,

    /// Emphasis, such as primary buttons and links.
    pub accent: Hsla,
    /// Background of an interactive element under the pointer.
    pub hover: Hsla,
    /// Background of an interactive element being pressed.
    pub pressed: Hsla,
    /// Background of selected items.
    pub selection: Hsla,

    pub error: Hsla,
    pub warning: Hsla,
    pub success: Hsla,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: SharedString,
    pub appearance: Appearance,
    pub colors: ThemeColors,
}

impl Theme {
    /// The built-in theme for an appearance.
    pub fn built_in(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self::light(),
            Appearance::Dark => Self::dark(),
        }
    }

    fn light() -> Self {
        Self {
            name: "Default Light".into(),
            appearance: Appearance::Light,
            colors: ThemeColors {
                background: rgb(0xeff1f5).into(),
                surface: rgb(0xe6e9ef).into(),
                elevated_surface: rgb(0xffffff).into(),
                border: rgb(0xccd0da).into(),
                border_focused: rgb(0x1e66f5).into(),
                text: rgb(0x4c4f69).into(),
                text_muted: rgb(0x6c6f85).into(),
                text_disabled: rgb(0x9ca0b0).into(),
                text_on_accent: rgb(0xffffff).into(),
                accent: rgb(0x1e66f5).into(),
                hover: rgb(0xdce0e8).into(),
                pressed: rgb(0xccd0da).into(),
                selection: rgb(0xc5d5f7).into(),
                error: rgb(0xd20f39).into(),
                warning: rgb(0xdf8e1d).into(),
                success: rgb(0x40a02b).into(),
            },
        }
    }

    fn dark() -> Self {
        Self {
            name: "Default Dark".into(),
            appearance: Appearance::Dark,
            colors: ThemeColors {
                background: rgb(0x1e1e2e).into(),
                surface: rgb(0x181825).into(),
                elevated_surface: rgb(0x313244).into(),
                border: rgb(0x45475a).into(),
                border_focused: rgb(0x89b4fa).into(),
                text: rgb(0xcdd6f4).into(),
                text_muted: rgb(0xa6adc8).into(),
                text_disabled: rgb(0x6c7086).into(),
                text_on_accent: rgb(0x11111b).into(),
                accent: rgb(0x89b4fa).into(),
                hover: rgb(0x313244).into(),
                pressed: rgb(0x45475a).into(),
                selection: rgb(0x3b4a6b).into(),
                error: rgb(0xf38ba8).into(),
                warning: rgb(0xf9e2af).into(),
                success: rgb(0xa6e3a1).into(),
            },
        }
    }
}

/// A theme as written by a user. Colours are hex strings, and any may be left out.
#[derive(Debug, Deserialize)]
#[allow(dead_code)] // Nothing loads theme files yet.
pub struct ThemeFile {
    name: SharedString,
    appearance: Appearance,
    #[serde(default)]
    colors: ThemeColorsRefinement,
}

impl From<ThemeFile> for Theme {
    fn from(file: ThemeFile) -> Self {
        Self {
            name: file.name,
            appearance: file.appearance,
            colors: Self::built_in(file.appearance).colors.refined(file.colors),
        }
    }
}

struct ActiveThemeGlobal(Arc<Theme>);

impl Global for ActiveThemeGlobal {}

/// Gives `cx.theme()` to every GPUI context.
pub trait ActiveTheme {
    fn theme(&self) -> &Arc<Theme>;
}

impl ActiveTheme for App {
    fn theme(&self) -> &Arc<Theme> {
        &self.global::<ActiveThemeGlobal>().0
    }
}

/// Sets the initial theme. Call before opening a window.
pub fn init(cx: &mut App) {
    let appearance = cx.window_appearance().into();
    set_theme(Theme::built_in(appearance), cx);
}

/// Switches between the built-in themes when the system changes between light and dark.
pub fn follow_system_appearance(window: &Window) {
    window
        .observe_window_appearance(|window, cx| {
            let appearance = window.appearance().into();
            if cx.theme().appearance != appearance {
                set_theme(Theme::built_in(appearance), cx);
            }
        })
        .detach();
}

/// Every theme change goes through here, because setting a global doesn't redraw by itself.
fn set_theme(theme: Theme, cx: &mut App) {
    cx.set_global(ActiveThemeGlobal(Arc::new(theme)));
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> serde_json::Result<Theme> {
        serde_json::from_str::<ThemeFile>(json).map(Theme::from)
    }

    #[test]
    fn missing_colors_come_from_the_built_in_theme_of_the_same_appearance() {
        for (key, appearance) in [("light", Appearance::Light), ("dark", Appearance::Dark)] {
            let theme = parse(&format!(
                r##"{{"name": "Mine", "appearance": "{key}", "colors": {{"accent": "#ff0000"}}}}"##
            ))
            .unwrap();

            let mut expected = Theme::built_in(appearance);
            expected.name = "Mine".into();
            expected.colors.accent = rgb(0xff0000).into();
            assert_eq!(theme, expected);
        }
    }

    #[test]
    fn colors_can_be_left_out_entirely() {
        let theme = parse(r#"{"name": "Mine", "appearance": "dark"}"#).unwrap();
        assert_eq!(theme.colors, Theme::dark().colors);
    }

    #[test]
    fn invalid_colors_are_rejected() {
        let json = r#"{"name": "Mine", "appearance": "dark", "colors": {"accent": "red"}}"#;
        assert!(parse(json).is_err());
    }
}
