//! Top-left app menu (like the macOS apple menu): About Torx, Quit.

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::tree::{Axis, CrossAlign, Justify, WidgetNode};

pub fn build(_state: &ShellState) -> WidgetNode {
    let panel = WidgetNode::new("stack")
        .id("menu-panel")
        .axis(Axis::Vertical)
        .gap(2.0)
        .child(
            WidgetNode::new("item")
                .id("menu-settings")
                .class("menu-row")
                .text(crate::text::TextSpec::new("System Settings…", 13.0))
                .on_click(ShellAction::ShowSettings),
        )
        .child(
            WidgetNode::new("item")
                .id("menu-about")
                .class("menu-row")
                .text(crate::text::TextSpec::new("About Torx", 13.0))
                .on_click(ShellAction::ShowAbout),
        )
        .child(WidgetNode::new("item").class("menu-sep"))
        .child(
            WidgetNode::new("item")
                .id("menu-quit")
                .class("menu-row")
                .text(crate::text::TextSpec::new("Quit Torx", 13.0))
                .on_click(ShellAction::Quit),
        );
    // Full-screen transparent root; the panel sits just under the bar at
    // the left edge, pinned to the top by justify Start.
    WidgetNode::new("menu-root")
        .id("menu-root")
        .axis(Axis::Vertical)
        .justify(Justify::Start)
        .child(
            WidgetNode::new("menu-top")
                .axis(Axis::Horizontal)
                .cross_align(CrossAlign::Start)
                .child(panel),
        )
}

