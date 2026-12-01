//! Config search order: `$TORX_CONFIG`, then
//! `${XDG_CONFIG_HOME:-~/.config}/torx/config.jsonc`, then
//! `/etc/torx/config.jsonc`, then the built-in default. A file that
//! fails to parse or validate is reported but never crashes the
//! session: the loader falls back to the previous-good config.

use std::path::{Path, PathBuf};

use crate::defaults;
use crate::error::ConfigError;
use crate::jsonc;
use crate::types::Config;

/// Result of a load: the config plus an optional warning (e.g. user file
/// broken, fell back to default).
#[derive(Debug, Clone)]
pub struct Loaded {
    pub config: Config,
    pub source: Source,
    pub warning: Option<ConfigError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Compiled-in default.
    Builtin,
    /// Path that was actually used.
    File(PathBuf),
}

/// Candidate file paths in priority order.
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(explicit) = std::env::var("TORX_CONFIG") {
        if !explicit.is_empty() {
            out.push(PathBuf::from(explicit));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            out.push(Path::new(&xdg).join("torx/config.jsonc"));
        }
    } else if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            out.push(Path::new(&home).join(".config/torx/config.jsonc"));
        }
    }
    out.push(PathBuf::from("/etc/torx/config.jsonc"));
    out
}

/// Load the configuration from the first existing candidate file. Broken
/// files produce the built-in default plus a warning.
pub fn load() -> Loaded {
    let candidates = candidate_paths();
    for path in &candidates {
        if !path.is_file() {
            continue;
        }
        match std::fs::read_to_string(path) {
            Ok(text) => match parse_config_text(&text, &path.to_string_lossy()) {
                Ok(config) => {
                    return Loaded { config, source: Source::File(path.clone()), warning: None };
                }
                Err(err) => {
                    return Loaded {
                        config: defaults::builtin(),
                        source: Source::Builtin,
                        warning: Some(err),
                    };
                }
            },
            Err(err) => {
                return Loaded {
                    config: defaults::builtin(),
                    source: Source::Builtin,
                    warning: Some(ConfigError::new(
                        path.to_string_lossy(),
                        Default::default(),
                        format!("unreadable: {err}"),
                    )),
                };
            }
        }
    }
    Loaded { config: defaults::builtin(), source: Source::Builtin, warning: None }
}

/// Parse + validate text into a Config (shared by loader, hot reload and
/// IPC config commands).
pub fn parse_config_text(text: &str, file: &str) -> Result<Config, ConfigError> {
    let value = jsonc::parse(text).map_err(|mut e| {
        e.file = file.to_string();
        e
    })?;
    crate::schema::check_schema(&value, file)?;
    defaults::from_value(&value, file).map_err(|mut e| {
        e.file = file.to_string();
        e
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ok() {
        let cfg = parse_config_text(r#"{ "schema": 1, "default_mode": "dock" }"#, "t").unwrap();
        assert_eq!(cfg.default_mode, "dock");
    }

    #[test]
    fn parse_broken_reports_location() {
        let err = parse_config_text("{\n  \"schema\": 1,\n  \"bad\": tru\n}", "user.jsonc").unwrap_err();
        assert_eq!(err.file, "user.jsonc");
        assert!(err.at.line >= 2);
    }

    #[test]
    fn candidate_paths_never_empty() {
        assert!(!candidate_paths().is_empty());
    }
}
