//! Spaces pills (workspace indicator + switcher).

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::tree::{Axis, WidgetNode};

pub fn build(state: &ShellState) -> WidgetNode {
    let mut container = WidgetNode::new("item")
        .id("spaces")
        .class("spaces")
        .axis(Axis::Horizontal)
        .gap(6.0);

    for ws in 1..=state.space_count.max(1) {
        let active = ws == state.space;
        let pill = WidgetNode::new("pill")
            .id(&format!("space-{ws}"))
            .classes(if active { vec!["active".into()] } else { vec![] })
            .on_click(ShellAction::SwitchSpace(ws));
        container = container.child(pill);
    }
    container
}
