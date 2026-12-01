//! Boot splash: a fully black screen with the torx mark centered and a
//! loading ring under it. Shown for a couple of seconds at session
//! start; the first click or keybind dismisses it early.

use crate::state::ShellState;
use crate::tree::{Axis, Justify, WidgetNode};

/// The splash content: a full-screen black layer with the mark in the
/// middle and the loading ring beneath it.
pub fn build(state: &ShellState) -> WidgetNode {
    let column = WidgetNode::new("stack")
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .gap(36.0)
        .child(
            WidgetNode::new("item")
                .id("splash-mark")
                .icon(crate::text::IconSpec::new("torx-mark", 176).no_tint()),
        )
        .child(
            WidgetNode::new("item")
                .id("splash-spinner")
                .spinner(64, state.spinner_deg),
        );
    WidgetNode::new("wallpaper")
        .id("splash")
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .child(column)
}
