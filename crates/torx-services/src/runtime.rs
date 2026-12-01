//! Service runtime: where the async D-Bus clients will live. v0.1
//! services are synchronous and cheap (sysfs, file scans).
//! The type is a placeholder so the shell and IPC code can be written
//! against the final API.

/// Milestone that implements this service.
pub const MILESTONE: &str = "C8";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ServiceStub;
