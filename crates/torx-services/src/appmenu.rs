//! Global menu (DBusMenu/appmenu). Not implemented yet.
//! Wayland has no universal global-menu protocol, so support would only
//! cover apps that export their menus.
//! The type is a placeholder so the shell and IPC code can be written
//! against the final API.

/// Milestone that implements this service.
pub const MILESTONE: &str = "C8";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceStub;
