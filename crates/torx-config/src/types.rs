//! Typed configuration structures.

use crate::keybinds::Keybind;
use crate::mode_file::ModeFile;

/// The schema version this build understands. Files with a different
/// schema go through [`crate::migrate`].
pub const SCHEMA_VERSION: u32 = 1;

/// Blur policy (design doc, section 8.5: blur is opt-in and capped).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blur {
    /// On when composited effects are affordable, off on battery.
    Auto,
    On,
    Off,
}

impl Blur {
    pub fn parse(s: &str) -> Option<Blur> {
        match s {
            "auto" => Some(Blur::Auto),
            "on" => Some(Blur::On),
            "off" => Some(Blur::Off),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Blur::Auto => "auto",
            Blur::On => "on",
            Blur::Off => "off",
        }
    }
}

/// Mode switch bindings (design doc, section 6.6: the original
/// `Super+Tab+S` chord is intentionally replaced).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeSwitchConfig {
    /// Cycle to the next mode. Default `Super+Shift+M`.
    pub cycle: String,
    /// Open the mode picker overlay. Default `Super+Space`, shared with
    /// the launcher; the picker only takes over when more than one mode is
    /// compiled in.
    pub picker: String,
}

impl Default for ModeSwitchConfig {
    fn default() -> Self {
        Self {
            cycle: "Super+Shift+M".into(),
            picker: "Super+Space".into(),
        }
    }
}

/// The dock: pinned apps, size and animation behaviour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockConfig {
    /// Desktop file stems or raw commands, e.g. `["firefox", "foot"]`.
    pub pinned: Vec<String>,
    /// Icon size in logical pixels.
    pub icon_size: u32,
    /// Hover magnification animation.
    pub magnify: bool,
    /// Auto-hide when no window overlaps the dock area.
    pub autohide: bool,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            // The terminal slot is resolved at runtime (defaults::builtin
            // swaps in the first installed terminal).
            pinned: vec!["@terminal@".into(), "firefox".into()],
            icon_size: 44,
            magnify: true,
            autohide: false,
        }
    }
}

/// Workspace gaps and shell sizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GapsConfig {
    pub outer: u32,
    pub inner: u32,
}

impl Default for GapsConfig {
    fn default() -> Self {
        Self { outer: 0, inner: 8 }
    }
}

/// Animation and effects policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectsConfig {
    pub animations: bool,
    pub blur: Blur,
    /// UI accent color as #rrggbb (drives --accent in the shell theme,
    /// traffic-light hover, selection highlights).
    pub accent: String,
    /// Window corner radius in logical px (0 = square).
    pub window_radius: u32,
    /// Frosted-chrome strength 0..=3 (topbar/dock/launcher backdrop blur
    /// passes; 0 disables).
    pub frost: u32,
    /// Let client windows use alpha transparency (ARGB buffers blend
    /// against what is behind them). When false, alpha is forced to 1.
    pub transparent_windows: bool,
}

impl Default for EffectsConfig {
    fn default() -> Self {
        Self {
            animations: true,
            blur: Blur::Auto,
            accent: "#7aa2f7".into(),
            window_radius: 12,
            frost: 2,
            transparent_windows: true,
        }
    }
}

/// The top-level configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub schema: u32,
    /// One of `Mode::ALL` ids. v0.1 forces `dock` at runtime when other
    /// engines are not compiled in.
    pub default_mode: String,
    pub mode_switch: ModeSwitchConfig,
    /// Command run by Super+Enter.
    pub terminal: String,
    pub dock: DockConfig,
    pub gaps: GapsConfig,
    pub effects: EffectsConfig,
    pub keybinds: Vec<Keybind>,
    /// Optional per-mode shell structure override (modes/dock.jsonc).
    pub mode_file: Option<ModeFile>,
    /// Doc 6.1: focus-follows-mouse is optional per mode; v0.1 exposes it
    /// as a global flag (default off, click to focus).
    pub focus_follows_mouse: bool,
}

impl Default for Config {
    fn default() -> Self {
        crate::defaults::builtin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.schema, SCHEMA_VERSION);
        assert_eq!(c.default_mode, "dock");
        assert!(!c.dock.pinned.is_empty());
        assert!(!c.keybinds.is_empty());
        assert_eq!(c.mode_switch.cycle, "Super+Shift+M");
    }
}
