//! Battery indicator (UPower over D-Bus arrives later; v0.1 reads
//! `/sys/class/power_supply` via torx-services).

use crate::state::ShellState;
use crate::text::TextSpec;
use crate::tree::WidgetNode;

pub fn build(state: &ShellState) -> Option<WidgetNode> {
    let pct = state.battery_percent?;
    let icon_name = if state.battery_charging {
        format!("battery-charging")
    } else if pct <= 15 {
        format!("battery-level-10")
    } else if pct <= 40 {
        format!("battery-level-30")
    } else if pct <= 70 {
        format!("battery-level-60")
    } else {
        format!("battery-full")
    };
    let brand = if state.battery_charging { "torx-battery-charging" } else { "torx-battery" };
    let icon_name = crate::icons::fallback(&icon_name, brand);
    Some(
        WidgetNode::new("item")
            .id("battery")
            .icon(crate::text::IconSpec::new(icon_name, 15).bitmap(true))
            .text(TextSpec::new(format!("{pct}%"), 12.0)),
    )
}
