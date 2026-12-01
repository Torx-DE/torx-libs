//! One window's record in the shared model.

use crate::per_mode::PerModeState;
use crate::workspace::WorkspaceId;
use torx_layout::WindowId;

/// Everything the compositor knows about a toplevel. Modes read shared
/// fields and only mutate their own slice.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowState {
    pub id: WindowId,
    /// The application id (desktop file stem or `app_id`/`WM_CLASS`).
    pub app_id: String,
    /// Current title from the client.
    pub title: String,
    /// Client pid, when known.
    pub pid: Option<u32>,
    pub workspace: WorkspaceId,
    /// Fullscreen covers the whole output, decorations hidden.
    pub fullscreen: bool,
    /// Urgent (demands attention) flag from the client.
    pub urgent: bool,
    /// Minimized in the modes that support it.
    pub minimized: bool,
    /// Monotonically increasing focus counter; lower = focused more
    /// recently. Used to derive orderings when entering other modes.
    pub focus_order: u64,
    /// Per-mode geometry/state. Missing slices are derived on first
    /// switch into that mode.
    pub per_mode: PerModeState,
}

impl WindowState {
    /// A fresh record for a new window. The creating mode's slice is set
    /// from the engine-provided initial geometry; other slices are absent
    /// until needed.
    pub fn new(id: WindowId, app_id: impl Into<String>, title: impl Into<String>, workspace: WorkspaceId, focus_order: u64) -> Self {
        Self {
            id,
            app_id: app_id.into(),
            title: title.into(),
            pid: None,
            workspace,
            fullscreen: false,
            urgent: false,
            minimized: false,
            focus_order,
            per_mode: PerModeState::default(),
        }
    }
}
