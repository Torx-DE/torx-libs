//! The four workflow modes. Public names are neutral ("Dock", not
//! "macOS").

/// The workflow mode of the whole session. v0.1 implements [`Mode::Dock`];
/// the others exist in the model so switching code can be written now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Master-stack / BSP keyboard tiling. Not implemented yet.
    Tiling,
    /// Floating with a bottom taskbar ("Classic"). Not implemented yet.
    Classic,
    /// Floating, traffic-light decorations, top bar and dock ("Dock"), 
    /// implemented in v0.1.
    Dock,
    /// Infinite horizontal strip of columns ("Strip"), milestone C4.
    Strip,
}

impl Mode {
    /// All modes in switch-cycle order.
    pub const ALL: [Mode; 4] = [Mode::Tiling, Mode::Classic, Mode::Dock, Mode::Strip];

    /// Stable identifier used in configs and IPC.
    pub fn id(self) -> &'static str {
        match self {
            Mode::Tiling => "tiling",
            Mode::Classic => "classic",
            Mode::Dock => "dock",
            Mode::Strip => "strip",
        }
    }

    /// Human-readable display name for UI and docs.
    pub fn display(self) -> &'static str {
        match self {
            Mode::Tiling => "Tiling",
            Mode::Classic => "Classic",
            Mode::Dock => "Dock",
            Mode::Strip => "Strip",
        }
    }

    /// One-line description shown in the mode picker overlay.
    pub fn blurb(self) -> &'static str {
        match self {
            Mode::Tiling => "Keyboard tiling, master and stack",
            Mode::Classic => "Floating windows with a taskbar",
            Mode::Dock => "Floating windows, dock and top bar",
            Mode::Strip => "Columns on an infinite strip",
        }
    }

    /// Which engine drives this mode.
    pub fn layout_engine(self) -> &'static str {
        match self {
            Mode::Tiling => "tiling",
            Mode::Classic => "floating",
            Mode::Dock => "floating",
            Mode::Strip => "strip",
        }
    }

    /// Whether the mode uses server-side decorations (traffic lights or a
    /// titlebar drawn by the shell).
    pub fn server_decorations(self) -> bool {
        matches!(self, Mode::Classic | Mode::Dock)
    }

    /// Whether the mode has a minimize concept.
    pub fn has_minimize(self) -> bool {
        matches!(self, Mode::Classic | Mode::Dock)
    }

    /// Parse the stable id.
    pub fn from_id(s: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.id() == s)
    }

    /// Next mode in the cycle (Super+Shift+M).
    pub fn next(self) -> Mode {
        let idx = Mode::ALL.iter().position(|&m| m == self).expect("mode in ALL");
        Mode::ALL[(idx + 1) % Mode::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for m in Mode::ALL {
            assert_eq!(Mode::from_id(m.id()), Some(m));
        }
        assert_eq!(Mode::from_id("nope"), None);
    }

    #[test]
    fn cycle_wraps() {
        assert_eq!(Mode::Dock.next(), Mode::Strip);
        assert_eq!(Mode::Strip.next(), Mode::Tiling);
    }

    #[test]
    fn decorations_and_minimize_rules() {
        assert!(Mode::Dock.server_decorations());
        assert!(!Mode::Tiling.server_decorations());
        assert!(Mode::Dock.has_minimize());
        assert!(!Mode::Strip.has_minimize());
    }
}
