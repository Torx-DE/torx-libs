//! Semantic validation: unknown modes, bad keybinds, out-of-range values.
//! Rejects with a clear error instead of guessing (design doc, section 16,
//! risk 2).

use crate::error::ConfigError;
use crate::mode_file;
use crate::types::Config;

/// Validate a config, returning the first problem found.
pub fn validate(cfg: &Config) -> Result<(), ConfigError> {
    if cfg.schema != crate::types::SCHEMA_VERSION {
        return Err(ConfigError::new(
            "<config>",
            Default::default(),
            format!(
                "unsupported schema {} (this build understands {}); run `torxctl config migrate`",
                cfg.schema,
                crate::types::SCHEMA_VERSION
            ),
        ));
    }

    if !matches!(cfg.default_mode.as_str(), "tiling" | "classic" | "dock" | "strip") {
        return Err(ConfigError::new(
            "<config>",
            Default::default(),
            format!(
                "unknown default_mode {:?}; expected one of tiling|classic|dock|strip",
                cfg.default_mode
            ),
        ));
    }

    if cfg.terminal.trim().is_empty() {
        return Err(ConfigError::new("<config>", Default::default(), "terminal command is empty"));
    }

    if cfg.dock.icon_size < 16 || cfg.dock.icon_size > 128 {
        return Err(ConfigError::new(
            "<config>",
            Default::default(),
            format!("dock.icon_size {} out of range 16..=128", cfg.dock.icon_size),
        ));
    }

    // Keybinds: every trigger must parse into (mods, key); an action must
    // be known; duplicate triggers are a config bug, not a feature.
    let mut seen = std::collections::HashSet::new();
    for kb in &cfg.keybinds {
        if kb.parts().is_none() {
            return Err(ConfigError::new(
                "<config>",
                Default::default(),
                format!("keybind {:?}: trigger must be Mod+...+Key", kb.trigger),
            ));
        }
        if !seen.insert(kb.trigger.clone()) {
            return Err(ConfigError::new(
                "<config>",
                Default::default(),
                format!("keybind {:?}: duplicate trigger", kb.trigger),
            ));
        }
    }

    // Mode file overrides must reference known widget types.
    if let Some(mf) = &cfg.mode_file {
        mode_file::validate(mf)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_passes() {
        assert!(validate(&crate::defaults::builtin()).is_ok());
    }

    #[test]
    fn unknown_mode_rejected() {
        let mut cfg = crate::defaults::builtin();
        cfg.default_mode = "aqua".into();
        let err = validate(&cfg).unwrap_err();
        assert!(err.message.contains("default_mode"));
    }

    #[test]
    fn bad_schema_rejected() {
        let mut cfg = crate::defaults::builtin();
        cfg.schema = 99;
        assert!(validate(&cfg).is_err());
    }

    #[test]
    fn duplicate_trigger_rejected() {
        let mut cfg = crate::defaults::builtin();
        cfg.keybinds.push(crate::keybinds::Keybind {
            trigger: "Super+Q".into(),
            action: crate::keybinds::Action::Quit,
        });
        let err = validate(&cfg).unwrap_err();
        assert!(err.message.contains("duplicate"));
    }

    #[test]
    fn icon_size_bounds() {
        let mut cfg = crate::defaults::builtin();
        cfg.dock.icon_size = 4;
        assert!(validate(&cfg).is_err());
    }
}

/// True when `s` is a #rrggbb color literal.
pub fn is_hex_color(s: &str) -> bool {
    let h = s.strip_prefix('#').unwrap_or(s);
    h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod color_tests {
    #[test]
    fn hex_colors() {
        assert!(super::is_hex_color("#7aa2f7"));
        assert!(super::is_hex_color("7aa2f7"));
        assert!(!super::is_hex_color("#7aa2f"));
        assert!(!super::is_hex_color("blue"));
    }
}
