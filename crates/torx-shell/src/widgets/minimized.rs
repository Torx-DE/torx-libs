//! Minimized windows section of the dock/taskbar.

use crate::state::ShellState;
use crate::tree::{Axis, WidgetNode};

pub fn build(_state: &ShellState) -> WidgetNode {
    WidgetNode::new("minimized")
        .id("minimized")
        .axis(Axis::Horizontal)
    // Minimized windows appear in the dock as normal items with a dimmed
    // dot (see dock.rs), so this container stays empty in Dock mode and
    // fills up once Classic mode (taskbar) ships.
}
