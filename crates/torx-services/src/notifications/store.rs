//! Notification history store: milestone C8.

/// Capacity-bounded store; the shell reads it for the bell widget.
#[derive(Debug, Default)]
pub struct Store {
    pub unread: u32,
    #[allow(dead_code)]
    max: usize,
}

impl Store {
    pub fn new(max: usize) -> Self {
        Store { unread: 0, max }
    }
}
