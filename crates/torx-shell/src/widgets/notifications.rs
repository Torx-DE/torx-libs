//! Notifications bell with unread count. The notification server itself
//! is a services milestone; the widget is ready for its data.

use crate::state::ShellState;
use crate::text::TextSpec;
use crate::tree::WidgetNode;

pub fn build(state: &ShellState) -> Option<WidgetNode> {
    let count = state.unread_notifications;
    let icon = crate::icons::fallback("notification-symbolic", "torx-bell");
    let mut node = WidgetNode::new("item")
        .id("notifications")
        .icon(crate::text::IconSpec::new(icon, 15).bitmap(true));
    if count > 0 {
        node = node.text(TextSpec::new(count.to_string(), 11.0));
    }
    Some(node)
}
