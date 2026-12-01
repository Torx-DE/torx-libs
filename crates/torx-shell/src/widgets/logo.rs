//! Top-left brand button: opens the app menu (About Torx, Quit), the
//! macOS \u{1F34E}-menu position the design doc calls for.

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::tree::WidgetNode;

pub fn build(_state: &ShellState) -> WidgetNode {
    WidgetNode::new("item")
        .id("logo")
        .class("logo")
        .on_click(ShellAction::ToggleMenu)
        .icon(crate::text::IconSpec::new("torx-mark", 20).no_tint())
}
