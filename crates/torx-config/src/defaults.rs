//! Built-in fallback config used when user files are broken or absent
//! (design doc, section 8.6: fall back to the built-in default and tell
//! the user).

use crate::jsonc::Value;
use crate::keybinds::{self, Action, Keybind};
use crate::types::{Blur, Config, DockConfig, EffectsConfig, GapsConfig, ModeSwitchConfig, SCHEMA_VERSION};
use crate::validate;

/// The default config as JSONC text, the single source of truth shipped
/// to users, also written by `torxctl config dump`.
pub const DEFAULT_JSONC: &str = r##"{
  // Torx desktop configuration (JSONC: comments and trailing commas OK).
  // User path: ~/.config/torx/config.jsonc: this file is the built-in default.
  "schema": 1,

  // Workflow mode: "tiling" | "classic" | "dock" | "strip".
  // v0.1 ships the "dock" engine; the others arrive in later milestones.
  "default_mode": "dock",

  "mode_switch": {
    "cycle": "Super+Shift+M",   // cycle to the next workflow mode
    "picker": "Super+Space"     // open the mode picker / launcher overlay
  },

  // Command launched by Super+Enter, the File menu and the dock's
  // terminal item. Default: screw. Fallbacks: ghostty, kitty, alacritty,
  // wezterm.
  "terminal": "screw",

  "dock": {
    // Desktop file stems or commands. Pinned items always show.
    // "@terminal@" is swapped for the resolved terminal at runtime.
    "pinned": ["@terminal@", "firefox", "org.gnome.Nautilus", "org.gnome.TextEditor"],
    "icon_size": 44,
    "magnify": true,             // hover magnification animation
    "autohide": false
  },

  "gaps": { "outer": 0, "inner": 8 },

  "effects": {
    "animations": true,
    "blur": "auto",              // "auto" | "on" | "off" (backdrop blur)
    "accent": "#7aa2f7",         // UI accent color (#rrggbb)
    "window_radius": 12,         // window corner radius, logical px (0 = square)
    "frost": 2,                  // frosted topbar/dock/launcher: 0..3 blur passes
    "transparent_windows": true  // allow ARGB client windows to blend
  },

  // Trigger syntax: Mod+Mod+Key, mods: Super Ctrl Alt Shift.
  "keybinds": [
    { "trigger": "Super+Q",        "action": "close" },
    { "trigger": "Super+M",        "action": "minimize" },
    { "trigger": "Super+Ctrl+F",   "action": "maximize" },
    { "trigger": "Super+Shift+F",  "action": "fullscreen" },
    { "trigger": "Super+Tab",      "action": "focus-next" },
    { "trigger": "Alt+Tab",        "action": "launcher" },
    { "trigger": "Super+Shift+Tab","action": "focus-prev" },
    { "trigger": "Super+1",        "action": "workspace-1" },
    { "trigger": "Super+2",        "action": "workspace-2" },
    { "trigger": "Super+3",        "action": "workspace-3" },
    { "trigger": "Super+4",        "action": "workspace-4" },
    { "trigger": "Super+Shift+1",  "action": "move-workspace-1" },
    { "trigger": "Super+Shift+2",  "action": "move-workspace-2" },
    { "trigger": "Super+Shift+3",  "action": "move-workspace-3" },
    { "trigger": "Super+Shift+4",  "action": "move-workspace-4" },
    { "trigger": "Ctrl+Alt+Right", "action": "workspace-next" },
    { "trigger": "Ctrl+Alt+Left",  "action": "workspace-prev" },
    { "trigger": "Super+Space",    "action": "launcher" },
    { "trigger": "Super+Shift+M",  "action": "mode-next" },
    { "trigger": "Super+Enter",    "action": "terminal" },
    { "trigger": "Super+Shift+E",  "action": "quit" }
  ]
}
"##;

/// Parse the built-in default into a [`Config`]. Panics only if the
/// shipped default itself is broken, caught by a unit test.
pub fn builtin() -> Config {
    let v = crate::jsonc::parse(DEFAULT_JSONC).expect("built-in default config parses");
    from_value(&v, "<default>").expect("built-in default config validates")
}

/// First installed terminal from the usual suspects (doc section 14:
/// the test-client list ships several). Never hardcodes one terminal.
pub fn resolve_terminal() -> &'static str {
    for c in CANDIDATE_TERMINALS {
        if which(c) {
            return c;
        }
    }
    "xterm"
}

const CANDIDATE_TERMINALS: &[&str] = &[
    "screw",
    "ghostty",
    "kitty",
    "alacritty",
    "wezterm",
    "gnome-terminal",
    "konsole",
    "xfce4-terminal",
    "tilix",
    "foot",
];

/// Minimal PATH lookup (no external dependency).
fn which(bin: &str) -> bool {
    if bin.contains('/') {
        return std::path::Path::new(bin).is_file();
    }
    std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .any(|dir| !dir.is_empty() && std::path::Path::new(dir).join(bin).is_file())
}

/// Convert a parsed JSONC value into a typed [`Config`].
pub fn from_value(v: &Value, file: &str) -> Result<Config, crate::error::ConfigError> {
    let mut cfg = Config {
        schema: v.get("schema").and_then(|s| s.as_u32()).unwrap_or(SCHEMA_VERSION),
        default_mode: v
            .get("default_mode")
            .and_then(|m| m.as_str())
            .unwrap_or("dock")
            .to_string(),
        mode_switch: ModeSwitchConfig::default(),
        terminal: v
            .get("terminal")
            .and_then(|t| t.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| resolve_terminal().to_string()),
        dock: DockConfig::default(),
        gaps: GapsConfig::default(),
        effects: EffectsConfig::default(),
        keybinds: keybinds::defaults(),
        mode_file: None,
        focus_follows_mouse: v
            .get("input")
            .and_then(|i| i.get("focus_follows_mouse"))
            .and_then(|b| b.as_bool())
            .unwrap_or(false),
    };
    // The terminal slot resolves at runtime in EVERY config path (builtin,
    // user file, round-trip) so the dock never shows a literal marker.
    let term = cfg.terminal.clone();
    for slot in cfg.dock.pinned.iter_mut() {
        if slot == "@terminal@" {
            *slot = term.clone();
        }
    }
    if let Some(ms) = v.get("mode_switch") {
        if let Some(c) = ms.get("cycle").and_then(|c| c.as_str()) {
            cfg.mode_switch.cycle = c.to_string();
        }
        if let Some(p) = ms.get("picker").and_then(|p| p.as_str()) {
            cfg.mode_switch.picker = p.to_string();
        }
    }

    if let Some(d) = v.get("dock") {
        if let Some(pinned) = d.get("pinned").and_then(|p| p.as_array()) {
            cfg.dock.pinned = pinned
                .iter()
                .filter_map(|s| s.as_str().map(str::to_string))
                .collect();
        }
        if let Some(size) = d.get("icon_size").and_then(|s| s.as_u32()) {
            cfg.dock.icon_size = size.clamp(16, 128);
        }
        if let Some(m) = d.get("magnify").and_then(|m| m.as_bool()) {
            cfg.dock.magnify = m;
        }
        if let Some(a) = d.get("autohide").and_then(|a| a.as_bool()) {
            cfg.dock.autohide = a;
        }
    }

    if let Some(g) = v.get("gaps") {
        if let Some(o) = g.get("outer").and_then(|o| o.as_u32()) {
            cfg.gaps.outer = o;
        }
        if let Some(i) = g.get("inner").and_then(|i| i.as_u32()) {
            cfg.gaps.inner = i;
        }
    }

    if let Some(e) = v.get("effects") {
        if let Some(a) = e.get("animations").and_then(|a| a.as_bool()) {
            cfg.effects.animations = a;
        }
        if let Some(b) = e.get("blur").and_then(|b| b.as_str()) {
            if let Some(b) = Blur::parse(b) {
                cfg.effects.blur = b;
            }
        }
        if let Some(a) = e.get("accent").and_then(|a| a.as_str()) {
            let a = a.trim();
            if crate::validate::is_hex_color(a) {
                cfg.effects.accent = a.to_lowercase();
            }
        }
        if let Some(r) = e.get("window_radius").and_then(|r| r.as_u32()) {
            cfg.effects.window_radius = r.min(28);
        }
        if let Some(f) = e.get("frost").and_then(|f| f.as_u32()) {
            cfg.effects.frost = f.min(3);
        }
        if let Some(t) = e.get("transparent_windows").and_then(|t| t.as_bool()) {
            cfg.effects.transparent_windows = t;
        }
    }

    if let Some(kb) = v.get("keybinds").and_then(|k| k.as_array()) {
        let mut binds = Vec::new();
        for item in kb {
            let trigger = item.get("trigger").and_then(|t| t.as_str()).unwrap_or("");
            let action = item
                .get("action")
                .and_then(|a| a.as_str())
                .and_then(Action::parse);
            match (trigger.is_empty(), action) {
                (false, Some(action)) => binds.push(Keybind { trigger: trigger.to_string(), action }),
                _ => {
                    return Err(crate::error::ConfigError::new(
                        file,
                        crate::error::Span::default(),
                        format!("invalid keybind entry: {item}"),
                    ))
                }
            }
        }
        if !binds.is_empty() {
            cfg.keybinds = binds;
        }
    }

    // The terminal slot resolves at runtime in EVERY config path (builtin,
    // user file, round-trips) so the dock never shows a literal marker.
    let term = cfg.terminal.clone();
    for slot in cfg.dock.pinned.iter_mut() {
        if slot == "@terminal@" {
            *slot = term.clone();
        }
    }
    cfg.dock.pinned.retain(|p| p != "@terminal@");

    validate::validate(&cfg)?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_parses_and_validates() {
        let cfg = builtin();
        assert_eq!(cfg.schema, SCHEMA_VERSION);
        assert_eq!(cfg.default_mode, "dock");
        assert!(cfg.keybinds.len() >= 15);
        assert_eq!(cfg.dock.icon_size, 44);
    }

    #[test]
    fn from_value_respects_overrides() {
        let v = crate::jsonc::parse(
            r#"{ "schema": 1, "default_mode": "dock", "terminal": "alacritty",
                 "dock": { "pinned": ["org.gnome.Nautilus"], "icon_size": 50 } }"#,
        )
        .unwrap();
        let cfg = from_value(&v, "test").unwrap();
        assert_eq!(cfg.terminal, "alacritty");
        assert_eq!(cfg.dock.pinned, vec!["org.gnome.Nautilus".to_string()]);
        assert_eq!(cfg.dock.icon_size, 50);
        // Defaults preserved for unspecified sections.
        assert_eq!(cfg.keybinds, keybinds::defaults());
    }

    #[test]
    fn unknown_action_is_rejected() {
        let v = crate::jsonc::parse(
            r#"{ "schema": 1, "keybinds": [ { "trigger": "Super+Z", "action": "frobnicate" } ] }"#,
        )
        .unwrap();
        assert!(from_value(&v, "test").is_err());
    }

    #[test]
    fn config_round_trips_through_jsonc() {
        let cfg = builtin();
        // Serialize the parsed value of the default and reparse.
        let v = crate::jsonc::parse(DEFAULT_JSONC).unwrap();
        let text = v.to_jsonc_pretty();
        let v2 = crate::jsonc::parse(&text).unwrap();
        let cfg2 = from_value(&v2, "round").unwrap();
        assert_eq!(cfg, cfg2, "serialization must preserve the config");
        let _ = cfg; // silence unused when tests change
        let _ = validate::validate(&cfg2);
    }
}
