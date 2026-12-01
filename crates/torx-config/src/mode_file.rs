//! Per-mode surface and widget definitions (modes/dock.jsonc). A mode
//! file overrides structure (which widgets, in which order) but not
//! styling: that stays in CSS (torx-style).

/// Widget types the shell understands (design doc, section 8.7).
pub const WIDGET_TYPES: &[&str] = &[
    "logo",
    "app-name",
    "app-menu",
    "workspaces",
    "window-list",
    "taskbar",
    "battery",
    "volume",
    "network",
    "bluetooth",
    "notifications",
    "tray",
    "clock",
    "pinned",
    "running",
    "minimized",
    "separator",
    "custom",
];

/// Anchor edges for a shell surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Top,
    Bottom,
    Left,
    Right,
}

impl Anchor {
    pub fn parse(s: &str) -> Option<Anchor> {
        match s {
            "top" => Some(Anchor::Top),
            "bottom" => Some(Anchor::Bottom),
            "left" => Some(Anchor::Left),
            "right" => Some(Anchor::Right),
            _ => None,
        }
    }
}

/// Surface kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceKind {
    Bar,
    Dock,
}

/// One widget instance in a surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WidgetDef {
    pub kind: String,
    /// Widget id for CSS matching.
    pub id: Option<String>,
    /// For `clock`: strftime-style format.
    pub format: Option<String>,
    /// For `pinned`: app list override.
    pub apps: Option<Vec<String>>,
}

/// One shell surface (a bar or the dock).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceDef {
    pub id: String,
    pub kind: SurfaceKind,
    pub anchor: Anchor,
    pub height: u32,
    /// Whether the surface reserves screen space (exclusive zone).
    pub exclusive: bool,
    /// Widget lists by section.
    pub left: Vec<WidgetDef>,
    pub center: Vec<WidgetDef>,
    pub right: Vec<WidgetDef>,
}

/// A parsed mode file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeFile {
    pub schema: u32,
    pub mode: String,
    pub surfaces: Vec<SurfaceDef>,
}

/// Parse a mode file's JSONC text.
pub fn parse(text: &str, file: &str) -> Result<ModeFile, crate::error::ConfigError> {
    let v = crate::jsonc::parse(text).map_err(|mut e| {
        e.file = file.to_string();
        e
    })?;
    let surfaces_v = v
        .get("surfaces")
        .and_then(|s| s.as_array())
        .ok_or_else(|| crate::error::ConfigError::new(file, Default::default(), "missing \"surfaces\" array"))?;

    let mut surfaces = Vec::new();
    for sv in surfaces_v {
        let id = sv
            .get("id")
            .and_then(|i| i.as_str())
            .ok_or_else(|| crate::error::ConfigError::new(file, Default::default(), "surface missing \"id\""))?
            .to_string();
        let kind = match sv.get("type").and_then(|t| t.as_str()) {
            Some("bar") => SurfaceKind::Bar,
            Some("dock") => SurfaceKind::Dock,
            other => {
                return Err(crate::error::ConfigError::new(
                    file,
                    Default::default(),
                    format!("surface {id}: unknown type {other:?} (bar|dock)"),
                ))
            }
        };
        let anchor = Anchor::parse(sv.get("anchor").and_then(|a| a.as_str()).unwrap_or("top"))
            .ok_or_else(|| crate::error::ConfigError::new(file, Default::default(), format!("surface {id}: bad anchor")))?;
        let height = sv.get("height").and_then(|h| h.as_u32()).unwrap_or(28);
        let exclusive = sv.get("exclusive_zone").and_then(|e| e.as_bool()).unwrap_or(true);

        let section = |name: &str| -> Vec<WidgetDef> {
            sv.get(name)
                .and_then(|s| s.as_array())
                .map(|items| {
                    items
                        .iter()
                        .map(|w| WidgetDef {
                            kind: w.get("type").and_then(|t| t.as_str()).unwrap_or("separator").to_string(),
                            id: w.get("id").and_then(|i| i.as_str()).map(str::to_string),
                            format: w.get("format").and_then(|f| f.as_str()).map(str::to_string),
                            apps: w.get("apps").and_then(|a| a.as_array()).map(|list| {
                                list.iter().filter_map(|s| s.as_str().map(str::to_string)).collect()
                            }),
                        })
                        .collect()
                })
                .unwrap_or_default()
        };

        surfaces.push(SurfaceDef {
            id,
            kind,
            anchor,
            height,
            exclusive,
            left: section("left"),
            center: section("center"),
            right: section("right"),
        });
    }

    let mode = v
        .get("mode")
        .and_then(|m| m.as_str())
        .unwrap_or("dock")
        .to_string();

    let mf = ModeFile { schema: v.get("schema").and_then(|s| s.as_u32()).unwrap_or(1), mode, surfaces };
    validate(&mf)?;
    Ok(mf)
}

/// Validate widget types and structure.
pub fn validate(mf: &ModeFile) -> Result<(), crate::error::ConfigError> {
    if mf.schema != crate::types::SCHEMA_VERSION {
        return Err(crate::error::ConfigError::new(
            "<mode-file>",
            Default::default(),
            format!("unsupported mode file schema {}", mf.schema),
        ));
    }
    for s in &mf.surfaces {
        for section in [&s.left, &s.center, &s.right] {
            for w in section {
                if !WIDGET_TYPES.contains(&w.kind.as_str()) {
                    return Err(crate::error::ConfigError::new(
                        "<mode-file>",
                        Default::default(),
                        format!("surface {}: unknown widget type {:?}", s.id, w.kind),
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dock_mode_file() {
        let text = r#"{
            "schema": 1,
            "mode": "dock",
            "surfaces": [
                {
                    "id": "topbar", "type": "bar", "anchor": "top", "height": 28,
                    "left": [ { "type": "logo" }, { "type": "app-name" } ],
                    "right": [ { "type": "clock", "format": "%H:%M" } ]
                },
                {
                    "id": "dock", "type": "dock", "anchor": "bottom", "height": 68,
                    "left": [ { "type": "pinned", "apps": ["foot", "firefox"] },
                              { "type": "running" } ]
                }
            ]
        }"#;
        let mf = parse(text, "dock.jsonc").unwrap();
        assert_eq!(mf.surfaces.len(), 2);
        assert_eq!(mf.surfaces[0].left[0].kind, "logo");
        assert_eq!(mf.surfaces[0].right[0].format.as_deref(), Some("%H:%M"));
        assert_eq!(mf.surfaces[1].left[0].apps.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn unknown_widget_rejected() {
        let text = r#"{ "schema": 1, "mode": "dock", "surfaces": [
            { "id": "topbar", "type": "bar", "anchor": "top",
              "left": [ { "type": "hologram" } ] } ] }"#;
        assert!(parse(text, "x.jsonc").is_err());
    }

    #[test]
    fn unknown_anchor_rejected() {
        let text = r#"{ "schema": 1, "surfaces": [
            { "id": "x", "type": "bar", "anchor": "diagonal" } ] }"#;
        assert!(parse(text, "x.jsonc").is_err());
    }
}
