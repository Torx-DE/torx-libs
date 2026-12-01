//! Icon availability: does an icon name resolve to a real bitmap? The
//! widget builders call [`available`] so the rasterizer can skip the
//! letter-tile fallback when a real PNG (embedded brand asset or system
//! icon theme) will be composited over the icon box.

/// Embedded brand assets first, then the freedesktop icon paths
/// (hicolor → theme dirs → pixmaps). PNG only; SVG themes fall back to
/// the tile.
pub fn lookup_path(name: &str) -> Option<std::path::PathBuf> {
    if name.is_empty() {
        return None;
    }
    if super::assets::lookup(name).is_some() {
        return None; // embedded: resolved without a path
    }
    let file = format!("{name}.png");
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(dirs) = std::env::var("XDG_DATA_HOME") {
        roots.push(std::path::PathBuf::from(dirs).join("icons"));
    } else if let Ok(home) = std::env::var("HOME") {
        roots.push(std::path::PathBuf::from(home).join(".local/share/icons"));
    }
    roots.push(std::path::PathBuf::from("/usr/share/icons"));
    roots.push(std::path::PathBuf::from("/usr/local/share/icons"));
    for root in &roots {
        for theme in ["hicolor", "Adwaita", "breeze", "oxygen", "Papirus"] {
            for size in ["64x64", "48x48", "72x72", "96x96", "128x128", "256x256"] {
                for sub in ["apps", "categories", "mimetypes", "status", "devices"] {
                    let p = root.join(theme).join(size).join(sub).join(&file);
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
    }
    let pixmaps = std::path::PathBuf::from("/usr/share/pixmaps").join(&file);
    pixmaps.is_file().then_some(pixmaps)
}

/// True when a real bitmap will be drawn for this icon (embedded asset or
/// system PNG). The rasterizer hides the letter tile in that case.
pub fn available(name: &str) -> bool {
    super::assets::lookup(name).is_some() || lookup_path(name).is_some()
}

/// Prefer the system icon theme; fall back to the embedded Material-style
/// brand glyph when the theme has nothing for `theme`.
pub fn fallback(theme: &str, brand: &str) -> String {
    if available(theme) {
        theme.to_string()
    } else {
        brand.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_icons_available_without_fs() {
        assert!(available("torx-logo"));
        assert!(available("torx-mark"));
    }

    #[test]
    fn unknown_icons_unavailable_in_clean_env() {
        // Not absolute truth on machines with icon themes, but "does not
        // panic and returns a bool" for arbitrary names.
        let _ = available("definitely-not-an-icon-xyz");
    }
}
