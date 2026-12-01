//! Separator: a thin vertical or horizontal rule.

use crate::tree::{Axis, WidgetNode};

pub fn build(axis: Axis) -> WidgetNode {
    WidgetNode::new("separator")
        .class(match axis {
            Axis::Horizontal => "sep-h",
            Axis::Vertical => "sep-v",
        })
        .axis(axis)
}
