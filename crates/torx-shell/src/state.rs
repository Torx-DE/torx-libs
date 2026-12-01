//! Shell state: everything the widget builders read. The compositor
//! updates this each frame or on events; the tree is rebuilt from it.

use torx_layout::WindowId;
use torx_model::Mode;
use torx_model::WorkspaceId;

use crate::actions::ShellAction;

/// One dock item as the state exposes it.
#[derive(Debug, Clone, PartialEq)]
pub struct DockItem {
    /// App id (desktop file stem) or command line.
    pub app_id: String,
    /// Display name.
    pub name: String,
    pub icon: String,
    /// Whether any window on any space runs this app.
    pub running: bool,
    /// How many windows this app has (badge dot).
    pub windows: u32,
    /// One focused instance, if any (click focuses instead of launching).
    pub focused_window: Option<WindowId>,
    /// Whether at least one instance is minimized.
    pub has_minimized: bool,
}

/// One launcher result row.
#[derive(Debug, Clone, PartialEq)]
pub struct LauncherEntry {
    pub app_id: String,
    pub name: String,
    pub icon: String,
    pub comment: String,
}

/// Which overlay (if any) is on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Overlay {
    #[default]
    None,
    Launcher,
    ModePicker,
    /// Top-left app menu (like the macOS  menu): About, Quit.
    Menu,
    /// The About Torx window.
    About,
    /// System settings (KDE-systemsettings-style sidebar + panes).
    Settings,
    /// An app menu dropdown under the topbar (0 File, 1 Edit, 2 View,
    /// 3 Window, 4 Help).
    AppMenu(usize),
}

/// The full shell state snapshot the tree is built from.
#[derive(Debug, Clone, PartialEq)]
pub struct ShellState {
    pub mode: Mode,
    /// Current space (1-based).
    pub space: WorkspaceId,
    /// Number of spaces.
    pub space_count: WorkspaceId,
    /// Focused window's app name (top bar left side).
    pub focused_app: Option<String>,
    /// Focused window id, if any.
    pub focused_window: Option<WindowId>,
    /// Clock text, formatted by the compositor (keeps TZ handling there).
    pub clock_text: String,
    /// Dock items in display order: pinned first, then running-only apps.
    pub dock_items: Vec<DockItem>,
    /// Windows on the current space, focus-ordered (for window lists).
    pub windows_on_space: Vec<WindowId>,
    /// Launcher.
    pub overlay: Overlay,
    pub launcher_query: String,
    pub launcher_results: Vec<LauncherEntry>,
    pub launcher_selected: usize,
    /// Selected category in the settings overlay (sidebar index).
    pub settings_category: usize,
    /// Battery percentage 0..100, when a battery exists.
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    /// Network state summary (name, connected).
    pub network: Option<(String, bool)>,
    /// Unread notification count.
    pub unread_notifications: u32,
    /// Boot splash visible (compositor clears it after a few seconds or
    /// on the first click).
    pub splash: bool,
    /// Loading-ring phase for the splash (degrees, updated per frame).
    pub spinner_deg: f32,
    /// Measured x positions of the topbar menu titles (File, Edit, View,
    /// Window, Help), set by the compositor after the topbar layout pass.
    /// The app-menu dropdown panels align to these.
    pub menu_offsets: [f32; 5],
}

impl Default for ShellState {
    fn default() -> Self {
        ShellState {
            mode: Mode::Dock,
            space: 1,
            space_count: 4,
            focused_app: None,
            focused_window: None,
            clock_text: "--:--".into(),
            dock_items: Vec::new(),
            windows_on_space: Vec::new(),
            overlay: Overlay::None,
            launcher_query: String::new(),
            launcher_results: Vec::new(),
            launcher_selected: 0,
            settings_category: 0,
            battery_percent: None,
            battery_charging: false,
            network: None,
            unread_notifications: 0,
            splash: false,
            spinner_deg: 0.0,
            menu_offsets: [12.0, 80.0, 140.0, 200.0, 260.0],
        }
    }
}

impl ShellState {
    /// The action for clicking a dock item: focus a running instance,
    /// unminimize, or launch.
    pub fn dock_item_action(&self, item: &DockItem) -> ShellAction {
        if let Some(win) = item.focused_window {
            return ShellAction::FocusWindow(win);
        }
        ShellAction::Launch(item.app_id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_item_click_prefers_focus() {
        let mut s = ShellState::default();
        let item = DockItem {
            app_id: "foot".into(),
            name: "Foot".into(),
            icon: "foot".into(),
            running: true,
            windows: 1,
            focused_window: Some(7),
            has_minimized: false,
        };
        assert_eq!(s.dock_item_action(&item), ShellAction::FocusWindow(7));
        let idle = DockItem { focused_window: None, ..item };
        assert_eq!(s.dock_item_action(&idle), ShellAction::Launch("foot".into()));
    }
}
