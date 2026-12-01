//! The mode picker overlay (design doc, section 6.6): press 1-4 or click.

use torx_model::Mode;

use crate::actions::ShellAction;
use crate::state::{Overlay, ShellState};
use crate::text::{TextSpec, Weight};
use crate::tree::{Axis, WidgetNode};

pub fn build(state: &ShellState) -> WidgetNode {
    let mut panel = WidgetNode::new("modepicker")
        .id("mode-picker")
        .axis(Axis::Vertical)
        .gap(6.0);

    panel = panel.child(
        WidgetNode::new("item")
            .class("title")
            .text(TextSpec::new("Choose a workflow", 15.0).weight(Weight::Semibold as u32)),
    );

    for (idx, mode) in Mode::ALL.iter().enumerate() {
        let active = *mode == state.mode;
        panel = panel.child(
            WidgetNode::new("item")
                .id(&format!("mode-{}", mode.id()))
                .classes(if active { vec!["active".into()] } else { vec![] })
                .axis(Axis::Horizontal)
                .on_click(ShellAction::CycleMode)
                .icon(crate::text::IconSpec::new(format!("torx-mode-{}", mode.id()), 20))
                .text(
                    TextSpec::new(format!("{}. {}: {}", idx + 1, mode.display(), mode.blurb()), 13.0),
                ),
        );
    }
    panel
}

pub fn is_open(state: &ShellState) -> bool {
    state.overlay == Overlay::ModePicker
}
