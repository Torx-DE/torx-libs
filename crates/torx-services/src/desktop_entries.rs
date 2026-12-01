//! XDG Desktop Entry parsing and the launcher index (design doc, section
//! 9.1). The parsed index is cached so opening the launcher never rescans
//! the disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// One parsed application entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    /// Desktop file stem: the app id used across the shell.
    pub app_id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: String,
    pub icon: String,
    /// Exec with field codes (%f, %u …) intact; expanded on launch.
    pub exec: String,
    pub try_exec: Option<String>,
    /// Terminal applications open in the user's terminal instead.
    pub terminal: bool,
    /// Hidden/NoDisplay entries never reach the launcher.
    pub visible: bool,
    pub categories: Vec<String>,
    pub path: PathBuf,
}

impl DesktopEntry {
    /// Expand field codes the minimal way: drop %f/%F/%u/%U/%i/%c/%k
    /// arguments (we never pass files) and keep the rest.
    pub fn command(&self) -> String {
        let mut out = String::new();
        let mut chars = self.exec.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '%' {
                match chars.next() {
                    Some('%') => out.push('%'),
                    Some('f' | 'F' | 'u' | 'U' | 'd' | 'D' | 'n' | 'N' | 'i' | 'c' | 'k' | 'v' | 'm') => {}
                    Some(other) => {
                        out.push('%');
                        out.push(other);
                    }
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        // Collapse runs of whitespace left behind by stripped field codes.
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Launch via `sh -c`, detached from the compositor.
    pub fn launch(&self) -> std::io::Result<()> {
        self.launch_with_env(&[])
    }

    /// Launch with extra environment overrides, the compositor pins
    /// `WAYLAND_DISPLAY` to its own socket so children join THIS session.
    pub fn launch_with_env(&self, env: &[(&str, &str)]) -> std::io::Result<()> {
        let cmd = self.command();
        Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .envs(env.iter().copied())
            .spawn()
            .map(|_| ())
    }
}

/// Cached index of all visible applications.
#[derive(Debug, Default, Clone)]
pub struct DesktopIndex {
    entries: HashMap<String, DesktopEntry>,
}

impl DesktopIndex {
    /// Scan the XDG application directories. Later scans replace the cache
    /// wholesale (cheap enough at desktop scale: a few hundred files).
    pub fn scan() -> DesktopIndex {
        let mut dirs = Vec::new();
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join(".local/share/applications"));
        }
        if let Ok(xdg_data) = std::env::var("XDG_DATA_HOME") {
            if !xdg_data.is_empty() {
                dirs.push(PathBuf::from(xdg_data).join("applications"));
            }
        }
        if let Ok(xdg_dirs) = std::env::var("XDG_DATA_DIRS") {
            for d in xdg_dirs.split(':').filter(|s| !s.is_empty()) {
                dirs.push(Path::new(d).join("applications"));
            }
        } else {
            dirs.push(PathBuf::from("/usr/local/share/applications"));
            dirs.push(PathBuf::from("/usr/share/applications"));
        }

        let mut entries = HashMap::new();
        for dir in dirs {
            let Ok(read) = std::fs::read_dir(&dir) else { continue };
            for file in read.flatten() {
                let path = file.path();
                if path.extension().map(|e| e != "desktop").unwrap_or(true) {
                    continue;
                }
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if let Some(entry) = parse_desktop_file(&text, &path) {
                        if entry.visible {
                            entries.insert(entry.app_id.clone(), entry);
                        }
                    }
                }
            }
        }
        DesktopIndex { entries }
    }

    pub fn get(&self, app_id: &str) -> Option<&DesktopEntry> {
        self.entries.get(app_id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn all(&self) -> impl Iterator<Item = &DesktopEntry> {
        self.entries.values()
    }

    /// Fuzzy-ish filter for the launcher: substring match on name, app id
    /// and comment, ranked by where the match landed.
    pub fn search(&self, query: &str, limit: usize) -> Vec<DesktopEntry> {
        let q = query.to_lowercase();
        let mut scored: Vec<(i32, &DesktopEntry)> = self
            .entries
            .values()
            .filter_map(|e| {
                let name = e.name.to_lowercase();
                let id = e.app_id.to_lowercase();
                let score = if q.is_empty() {
                    0
                } else if name.starts_with(&q) {
                    0
                } else if id.starts_with(&q) {
                    1
                } else if name.contains(&q) || id.contains(&q) {
                    2
                } else if e.comment.to_lowercase().contains(&q)
                    || e.categories.iter().any(|c| c.to_lowercase().contains(&q))
                {
                    3
                } else {
                    return None;
                };
                Some((score, e))
            })
            .collect();
        scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.name.cmp(&b.1.name)));
        scored.into_iter().take(limit).map(|(_, e)| e.clone()).collect()
    }
}

/// Parse one .desktop file's `[Desktop Entry]` group.
pub fn parse_desktop_file(text: &str, path: &Path) -> Option<DesktopEntry> {
    let app_id = path.file_stem()?.to_string_lossy().to_string();
    let mut in_main = false;
    let mut fields: HashMap<&str, String> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main || line.starts_with('#') || line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            // First locale-less key wins (Name before Name[xx]).
            fields.entry(k.trim()).or_insert_with(|| v.trim().to_string());
        }
    }
    let name = fields.get("Name")?.clone();
    let no_display = fields.get("NoDisplay").map(|v| v == "true").unwrap_or(false);
    let hidden = fields.get("Hidden").map(|v| v == "true").unwrap_or(false);
    Some(DesktopEntry {
        app_id,
        name,
        generic_name: fields.get("GenericName").cloned(),
        comment: fields.get("Comment").cloned().unwrap_or_default(),
        icon: fields.get("Icon").cloned().unwrap_or_default(),
        exec: fields.get("Exec").cloned().unwrap_or_default(),
        try_exec: fields.get("TryExec").cloned(),
        terminal: fields.get("Terminal").map(|v| v == "true").unwrap_or(false),
        visible: !no_display && !hidden,
        categories: fields
            .get("Categories")
            .map(|c| c.split(';').filter(|s| !s.is_empty()).map(str::to_string).collect())
            .unwrap_or_default(),
        path: path.to_path_buf(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[Desktop Entry]
Type=Application
Name=Foot
GenericName=Terminal
Comment=A simple terminal for Wayland
Exec=foot
Icon=foot
Terminal=false
Categories=System;TerminalEmulator;
"#;

    #[test]
    fn parses_entry() {
        let e = parse_desktop_file(SAMPLE, Path::new("/usr/share/applications/foot.desktop")).unwrap();
        assert_eq!(e.app_id, "foot");
        assert_eq!(e.name, "Foot");
        assert_eq!(e.icon, "foot");
        assert!(e.visible);
        assert_eq!(e.command(), "foot");
        assert_eq!(e.categories, vec!["System".to_string(), "TerminalEmulator".to_string()]);
    }

    #[test]
    fn field_codes_stripped() {
        let e = parse_desktop_file(SAMPLE, Path::new("/x/firefox.desktop")).unwrap();
        let mut e2 = e.clone();
        e2.exec = "firefox %u".into();
        assert_eq!(e2.command(), "firefox");
        e2.exec = "code %F --new-window %U".into();
        assert_eq!(e2.command(), "code --new-window");
        e2.exec = "echo 50%%".into();
        assert_eq!(e2.command(), "echo 50%");
    }

    #[test]
    fn no_display_hidden_entries() {
        let text = SAMPLE.replace("Terminal=false", "NoDisplay=true");
        let e = parse_desktop_file(&text, Path::new("/x/foot.desktop")).unwrap();
        assert!(!e.visible);
    }

    #[test]
    fn search_ranks_prefix_first() {
        let mut idx = DesktopIndex::default();
        let mut text = SAMPLE.to_string();
        text = text.replace("Name=Foot", "Name=Firefox");
        if let Some(e) = parse_desktop_file(&text, Path::new("/x/firefox.desktop")) {
            idx.entries.insert("firefox".into(), e);
        }
        let mut text2 = SAMPLE.replace("Name=Foot", "Terminal");
        text2 = text2.replace("Exec=foot", "Exec=foot");
        if let Some(e) = parse_desktop_file(&text2, Path::new("/x/foot.desktop")) {
            idx.entries.insert("foot".into(), e);
        }
        let res = idx.search("fi", 5);
        assert_eq!(res[0].app_id, "firefox", "prefix match on name ranks first");
    }
}
