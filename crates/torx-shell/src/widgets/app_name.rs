//! Focused application name.

use crate::state::ShellState;
use crate::text::{TextSpec, Weight};
use crate::tree::WidgetNode;

pub fn build(state: &ShellState) -> Option<WidgetNode> {
    let name = state.focused_app.clone().unwrap_or_else(|| "Torx".to_string());
    Some(
        WidgetNode::new("item")
            .id("app-name")
            .text(TextSpec::new(name, 13.0).weight(Weight::Semibold as u32)),
    )
}
