//! A workspace (called a "Space" in Dock mode).

/// Workspaces are numbered 1..=N. Dock mode fixes four spaces for v0.1.
pub type WorkspaceId = u32;

/// Number of spaces in Dock mode.
pub const SPACE_COUNT: u32 = 4;

/// Validate a workspace index coming from user input (keybinds, IPC).
pub fn valid_workspace(id: WorkspaceId) -> bool {
    id >= 1 && id <= SPACE_COUNT
}
