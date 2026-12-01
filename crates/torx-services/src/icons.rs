//! Icon theme lookup and PNG loading, following the freedesktop icon
//! theme spec minimally: `$XDG_DATA_DIRS/icons/<theme>/<size>/apps/`
//! plus `/usr/share/pixmaps`, falling back to hicolor. XPM is not
//! supported; apps with only XPM icons get a letter tile instead.

use std::path::{Path, PathBuf};

/// A decoded RGBA icon bitmap.
#[derive(Debug, Clone)]
pub struct IconBitmap {
    pub width: u32,
    pub height: u32,
    /// RGBA, row-major, 8 bits per channel.
    pub rgba: Vec<u8>,
}

/// Candidate icon file paths for a name, in lookup order.
pub fn icon_search_paths(name: &str, theme: &str, size: u32) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/share/icons"));
        dirs.push(PathBuf::from(&home).join(".icons"));
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_DIRS") {
        for d in xdg.split(':').filter(|s| !s.is_empty()) {
            dirs.push(Path::new(d).join("icons"));
        }
    } else {
        dirs.push(PathBuf::from("/usr/share/icons"));
    }
    dirs.push(PathBuf::from("/usr/share/pixmaps"));

    let mut out = Vec::new();
    let sizes = [size, 48, 64, 128, 256, 512];
    for base in &dirs {
        for theme_name in [theme, "hicolor"] {
            for sz in sizes {
                for ctx in ["apps", "status", "places"] {
                    out.push(
                        base.join(theme_name)
                            .join(format!("{sz}x{sz}"))
                            .join(ctx)
                            .join(format!("{name}.png")),
                    );
                    out.push(
                        base.join(theme_name)
                            .join("scalable")
                            .join(ctx)
                            .join(format!("{name}.svg")),
                    );
                }
            }
        }
        // pixmaps has no theme structure.
        out.push(base.join(format!("{name}.png")));
        out.push(base.join(format!("{name}.xpm")));
    }
    out
}

/// Find the first existing icon file for a name.
pub fn find_icon_path(name: &str, theme: &str, size: u32) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    icon_search_paths(name, theme, size).into_iter().find(|p| p.is_file())
}

/// Load a PNG icon into an RGBA bitmap. SVG paths are reported as found
/// but v0.1 cannot rasterize them, callers fall back to a letter tile.
pub fn load_icon(path: &Path) -> Option<IconBitmap> {
    if path.extension().map(|e| e == "svg").unwrap_or(false) {
        return None; // SVG rasterization ships with the effects milestone
    }
    let file = std::fs::File::open(path).ok()?;
    let decoder = png::Decoder::new(file);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bpp = info.color_type.samples();
    if info.color_type != png::ColorType::Rgba {
        // Convert RGB(A-less) formats the decoder already expanded to RGBA
        // when possible; otherwise bail to the letter tile fallback.
        if info.color_type != png::ColorType::Rgb {
            return None;
        }
        let mut rgba = Vec::with_capacity((info.width * info.height * 4) as usize);
        for px in buf[..(info.width * info.height * 3) as usize].chunks_exact(3) {
            rgba.extend_from_slice(&[px[0], px[1], px[2], 255]);
        }
        return Some(IconBitmap { width: info.width, height: info.height, rgba });
    }
    let _ = bpp;
    Some(IconBitmap {
        width: info.width,
        height: info.height,
        rgba: buf[..info.buffer_size()].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_paths_cover_pixmaps() {
        let paths = icon_search_paths("foot", "breeze", 44);
        assert!(paths.iter().any(|p| p.ends_with("pixmaps/foot.png")));
        assert!(paths.iter().any(|p| {
            p.to_string_lossy().contains("/hicolor/48x48/apps/foot.png")
        }));
    }

    #[test]
    fn svg_reported_but_not_decoded() {
        // No filesystem assumptions: an SVG path yields None from load_icon.
        assert!(load_icon(Path::new("/nonexistent/icon.svg")).is_none());
    }

    #[test]
    fn empty_name_no_paths() {
        assert_eq!(find_icon_path("", "hicolor", 44), None);
    }
}
