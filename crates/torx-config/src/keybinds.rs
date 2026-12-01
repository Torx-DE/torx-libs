//! Keybinding definitions and parsing.

/// Modifier keys used in triggers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mod {
    Super,
    Ctrl,
    Alt,
    Shift,
}

impl Mod {
    pub fn parse(s: &str) -> Option<Mod> {
        match s.to_ascii_lowercase().as_str() {
            "super" | "logo" | "cmd" | "meta" => Some(Mod::Super),
            "ctrl" | "control" => Some(Mod::Ctrl),
            "alt" => Some(Mod::Alt),
            "shift" => Some(Mod::Shift),
            _ => None,
        }
    }
}

/// What a keybind does. The compositor maps these onto window/session
/// operations; IPC can trigger the same actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Close,
    Minimize,
    MaximizeToggle,
    FullscreenToggle,
    FocusNext,
    FocusPrev,
    /// Switch to a numbered space (1-based).
    Workspace(u32),
    WorkspaceNext,
    WorkspacePrev,
    /// Move the focused window to a numbered space and follow it.
    MoveToWorkspace(u32),
    /// Open the launcher / mode picker overlay.
    Launcher,
    /// Cycle the workflow mode.
    ModeNext,
    /// Run the configured terminal.
    Terminal,
    /// Quit the compositor session.
    Quit,
}

impl Action {
    pub fn parse(s: &str) -> Option<Action> {
        Some(match s {
            "close" => Action::Close,
            "minimize" => Action::Minimize,
            "maximize" => Action::MaximizeToggle,
            "fullscreen" => Action::FullscreenToggle,
            "focus-next" => Action::FocusNext,
            "focus-prev" => Action::FocusPrev,
            "workspace-next" => Action::WorkspaceNext,
            "workspace-prev" => Action::WorkspacePrev,
            "launcher" => Action::Launcher,
            "mode-next" => Action::ModeNext,
            "terminal" => Action::Terminal,
            "quit" => Action::Quit,
            other => {
                if let Some(ws) = other.strip_prefix("workspace-") {
                    if let Ok(n) = ws.parse::<u32>() {
                        return Some(Action::Workspace(n));
                    }
                }
                if let Some(ws) = other.strip_prefix("move-workspace-") {
                    if let Ok(n) = ws.parse::<u32>() {
                        return Some(Action::MoveToWorkspace(n));
                    }
                }
                return None;
            }
        })
    }

    pub fn id(&self) -> String {
        match self {
            Action::Close => "close".into(),
            Action::Minimize => "minimize".into(),
            Action::MaximizeToggle => "maximize".into(),
            Action::FullscreenToggle => "fullscreen".into(),
            Action::FocusNext => "focus-next".into(),
            Action::FocusPrev => "focus-prev".into(),
            Action::Workspace(n) => format!("workspace-{n}"),
            Action::WorkspaceNext => "workspace-next".into(),
            Action::WorkspacePrev => "workspace-prev".into(),
            Action::MoveToWorkspace(n) => format!("move-workspace-{n}"),
            Action::Launcher => "launcher".into(),
            Action::ModeNext => "mode-next".into(),
            Action::Terminal => "terminal".into(),
            Action::Quit => "quit".into(),
        }
    }
}

/// One binding: a trigger like `Super+Shift+M` and its action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keybind {
    pub trigger: String,
    pub action: Action,
}

impl Keybind {
    /// Parse the trigger into (modifiers, key), key is the last segment.
    /// Returns `None` when the trigger is malformed.
    pub fn parts(&self) -> Option<(Vec<Mod>, String)> {
        let segs: Vec<&str> = self.trigger.split('+').map(str::trim).collect();
        if segs.len() < 2 || segs.iter().any(|s| s.is_empty()) {
            return None;
        }
        let mut mods = Vec::new();
        for seg in &segs[..segs.len() - 1] {
            mods.push(Mod::parse(seg)?);
        }
        let key = segs[segs.len() - 1].to_string();
        Some((mods, key))
    }
}

/// The default keymap. Deliberately close to macOS muscle memory:
/// Super ≈ Cmd.
pub fn defaults() -> Vec<Keybind> {
    let mk = |trigger: &str, action: Action| Keybind { trigger: trigger.into(), action };
    vec![
        mk("Super+Q", Action::Close),
        mk("Super+M", Action::Minimize),
        mk("Super+Ctrl+F", Action::MaximizeToggle),
        mk("Super+Shift+F", Action::FullscreenToggle),
        mk("Super+Tab", Action::FocusNext),
        mk("Alt+Tab", Action::Launcher),
        mk("Super+Shift+Tab", Action::FocusPrev),
        mk("Super+1", Action::Workspace(1)),
        mk("Super+2", Action::Workspace(2)),
        mk("Super+3", Action::Workspace(3)),
        mk("Super+4", Action::Workspace(4)),
        mk("Super+Shift+1", Action::MoveToWorkspace(1)),
        mk("Super+Shift+2", Action::MoveToWorkspace(2)),
        mk("Super+Shift+3", Action::MoveToWorkspace(3)),
        mk("Super+Shift+4", Action::MoveToWorkspace(4)),
        mk("Ctrl+Alt+Right", Action::WorkspaceNext),
        mk("Ctrl+Alt+Left", Action::WorkspacePrev),
        mk("Super+Space", Action::Launcher),
        mk("Super+Shift+M", Action::ModeNext),
        mk("Super+Enter", Action::Terminal),
        mk("Super+Shift+E", Action::Quit),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modifiers() {
        let kb = Keybind { trigger: "Super+Shift+M".into(), action: Action::ModeNext };
        let (mods, key) = kb.parts().unwrap();
        assert_eq!(mods, vec![Mod::Super, Mod::Shift]);
        assert_eq!(key, "M");
    }

    #[test]
    fn rejects_single_segment() {
        let kb = Keybind { trigger: "X".into(), action: Action::Quit };
        assert!(kb.parts().is_none());
    }

    #[test]
    fn rejects_unknown_modifier() {
        let kb = Keybind { trigger: "Hyper+Q".into(), action: Action::Quit };
        assert!(kb.parts().is_none());
    }

    #[test]
    fn action_round_trip() {
        for a in [
            Action::Close,
            Action::Minimize,
            Action::MaximizeToggle,
            Action::FullscreenToggle,
            Action::FocusNext,
            Action::FocusPrev,
            Action::Workspace(3),
            Action::WorkspaceNext,
            Action::WorkspacePrev,
            Action::MoveToWorkspace(2),
            Action::Launcher,
            Action::ModeNext,
            Action::Terminal,
            Action::Quit,
        ] {
            assert_eq!(Action::parse(&a.id()), Some(a));
        }
    }

    #[test]
    fn default_keymap_has_no_duplicates() {
        let d = defaults();
        let mut triggers: Vec<_> = d.iter().map(|k| k.trigger.clone()).collect();
        triggers.sort();
        triggers.dedup();
        assert_eq!(triggers.len(), d.len(), "duplicate trigger in defaults");
    }
}
