//! Clock widget. The text is pre-formatted by the compositor (it owns
//! timezone handling); this widget only displays it.

use crate::state::ShellState;
use crate::text::TextSpec;
use crate::tree::WidgetNode;

pub fn build(state: &ShellState) -> WidgetNode {
    WidgetNode::new("item")
        .id("clock")
        .text(TextSpec::new(state.clock_text.clone(), 13.0))
}
