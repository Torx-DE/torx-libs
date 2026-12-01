//! Shell actions: what a click or keybind asks the compositor to do.
//! The compositor maps these onto the window model / layout engine.

use torx_layout::WindowId;

/// Actions the shell can request. IPC (`torxctl`) uses the same set.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellAction {
    /// Toggle the launcher overlay.
    ToggleLauncher,
    /// Toggle the top-left app menu (About Torx, Quit).
    ToggleMenu,
    /// Open the About Torx window.
    ShowAbout,
    /// Open the system settings window.
    ShowSettings,
    /// Pick a category in the settings sidebar.
    SelectSettingsCategory(usize),
    /// Close whatever overlay is open (menu, about, launcher…).
    CloseOverlay,
    /// Hide the launcher overlay.
    CloseLauncher,
    /// Dismiss the boot splash.
    CloseSplash,
    /// Launch a desktop entry (stem or command).
    Launch(String),
    /// Focus a window and raise it.
    FocusWindow(WindowId),
    /// Minimize a window (Dock mode: fly into the dock).
    MinimizeWindow(WindowId),
    /// Close a window.
    CloseWindow(WindowId),
    /// Switch to a numbered space (1-based).
    SwitchSpace(u32),
    /// Toggle the mode picker overlay.
    ToggleModePicker,
    /// Cycle to the next workflow mode.
    CycleMode,
    /// Open the configured terminal.
    OpenTerminal,
    /// Open one of the app menus: 0 File, 1 Edit, 2 View, 3 Window, 4 Help.
    OpenAppMenu(usize),
    /// Close the focused window.
    CloseFocused,
    /// Minimize the focused window.
    MinimizeFocused,
    /// Toggle maximize ("zoom") on the focused window.
    ToggleMaximizeFocused,
    /// Toggle fullscreen on the focused window.
    ToggleFullscreenFocused,
    /// Switch to the next space (wraps).
    NextSpace,
    /// Switch to the previous space (wraps).
    PrevSpace,
    /// Send a key chord to the focused client: (evdev keycodes, modifiers
    /// pressed first). Edit-menu Cut/Copy/Paste route through this.
    SendChord(Vec<u32>, Vec<bool>), // (keycodes in press order, true = modifier)
    /// Re-read the config file.
    ReloadConfig,
    /// Quit the compositor.
    Quit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_clone_compare() {
        let a = ShellAction::Launch("foot".into());
        assert_eq!(a.clone(), a);
    }
}
