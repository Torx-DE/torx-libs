//! D-Bus connection seam. There is deliberately no zbus dependency yet:
//! the D-Bus services will all sit behind this module.
//! The type is a placeholder so the shell and IPC code can be written
//! against the final API.

/// Milestone that implements this service.
pub const MILESTONE: &str = "C8";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceStub;
