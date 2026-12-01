//! The About Torx window (opens from the top-left app menu).

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::tree::{Axis, Justify, WidgetNode};

pub fn build(_state: &ShellState) -> WidgetNode {
    let header = WidgetNode::new("stack")
        .axis(Axis::Horizontal)
        .gap(14.0)
        .justify(Justify::Center)
        .child(
            WidgetNode::new("item")
                .id("about-mark")
                .icon(crate::text::IconSpec::new("torx-mark", 64).no_tint()),
        )
        .child(
            WidgetNode::new("stack")
                .axis(Axis::Vertical)
                .gap(4.0)
                .child(
                    WidgetNode::new("item")
                        .id("about-name")
                        .text(crate::text::TextSpec::new("Torx", 24.0)),
                )
                .child(
                    WidgetNode::new("item")
                        .id("about-version")
                        .text(crate::text::TextSpec::new(
                    &format!("Version {} (v0.1)", env!("CARGO_PKG_VERSION")),
                    12.0,
                )),
                ),
        );
    let body = WidgetNode::new("stack")
        .axis(Axis::Vertical)
        .gap(6.0)
        .justify(Justify::Center)
        .child(
            WidgetNode::new("item")
                .id("about-tagline")
                .text(crate::text::TextSpec::new(
                    "A Wayland compositor and desktop shell in one engine.",
                    12.5,
                )),
        )
        .child(
            WidgetNode::new("item")
                .id("about-copy")
                .text(crate::text::TextSpec::new(
                    "Four workflow modes \u{b7} declarative shell \u{b7} small footprint",
                    11.5,
                )),
        );
    let panel = WidgetNode::new("stack")
        .id("about-panel")
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .gap(18.0)
        .child(header)
        .child(WidgetNode::new("item").class("menu-sep"))
        .child(body)
        .child(
            WidgetNode::new("item")
                .id("about-close")
                .class("menu-row")
                .text(crate::text::TextSpec::new("Close", 13.0))
                .on_click(ShellAction::CloseOverlay),
        );
    panel
}
