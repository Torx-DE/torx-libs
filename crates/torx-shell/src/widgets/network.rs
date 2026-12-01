//! Network indicator (NetworkManager/iwd over D-Bus arrives later; v0.1
//! shows a generic connected/offline glyph).

use crate::state::ShellState;
use crate::tree::WidgetNode;

pub fn build(state: &ShellState) -> Option<WidgetNode> {
    let (name, connected) = state.network.clone()?;
    let theme_icon = if connected { "network-wireless-signal-excellent" } else { "network-offline" };
    let icon = crate::icons::fallback(theme_icon, "torx-wifi");
    Some(
        WidgetNode::new("item")
            .id("network")
            .icon(crate::text::IconSpec::new(icon, 15).bitmap(true))
            .text(crate::text::TextSpec::new(name, 12.0)),
    )
}
