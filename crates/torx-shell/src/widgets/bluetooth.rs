//! Bluetooth indicator (BlueZ over D-Bus arrives later).

use crate::state::ShellState;
use crate::tree::WidgetNode;

pub fn build(_state: &ShellState) -> Option<WidgetNode> {
    // v0.1: no BlueZ service yet, so nothing is shown, the bar simply has
    // no bluetooth slot until the service lands (lazy services rule).
    None
}
