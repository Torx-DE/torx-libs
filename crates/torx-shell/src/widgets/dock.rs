//! The dock: pinned apps, running apps, minimized section.

use crate::actions::ShellAction;
use crate::state::{DockItem, ShellState};
use crate::tree::{Axis, WidgetNode};

/// Build the dock pill content (items row). The container itself is
/// assembled in [`crate::build`].
pub fn build(state: &ShellState) -> WidgetNode {
    // Plain layout row: the #dock styling lives on the pill wrapper in
    // build.rs, otherwise padding/background would apply twice.
    let mut row = WidgetNode::new("dock-items")
        .axis(Axis::Horizontal)
        .gap(8.0);

    for item in &state.dock_items {
        row = row.child(build_item(item));
    }
    row
}

/// One dock item: icon plus running/minimized indicator dots.
pub fn build_item(item: &DockItem) -> WidgetNode {
    // The search slot opens the spotlight launcher.
    if item.app_id == "@search@" {
        return WidgetNode::new("item")
            .id("dock-search")
            .class("dock-item")
            .axis(Axis::Vertical)
            .on_click(ShellAction::ToggleLauncher)
            .icon(
                crate::text::IconSpec::new("torx-search", 0)
                    .bitmap(crate::icons::available("torx-search")),
            );
    }
    let action = if let Some(win) = item.focused_window {
        ShellAction::FocusWindow(win)
    } else if item.has_minimized && !item.running {
        // Click on a fully-minimized app: focus its window (compositor
        // resolves unminimize); the id doubles as the window hint.
        ShellAction::Launch(item.app_id.clone())
    } else {
        ShellAction::Launch(item.app_id.clone())
    };

    let mut node = WidgetNode::new("item")
        .id(&format!("dock-{}", item.app_id))
        .class("dock-item")
        .axis(Axis::Vertical)
        .on_click(action)
        .icon(
            crate::text::IconSpec::new(item.icon.clone(), 0) // size from CSS/state
                .bitmap(crate::icons::available(&item.icon)),
        );

    if item.running {
        let mut dot = WidgetNode::new("dot").class("dot");
        if item.has_minimized {
            dot = dot.class("dim");
        }
        node = node.child(dot);
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_have_actions() {
        let mut state = ShellState::default();
        state.dock_items = vec![
            DockItem {
                app_id: "foot".into(),
                name: "Foot".into(),
                icon: "foot".into(),
                running: false,
                windows: 0,
                focused_window: None,
                has_minimized: false,
            },
            DockItem {
                app_id: "firefox".into(),
                name: "Firefox".into(),
                icon: "firefox".into(),
                running: true,
                windows: 1,
                focused_window: Some(3),
                has_minimized: false,
            },
        ];
        let dock = build(&state);
        assert_eq!(dock.children.len(), 2);
        assert_eq!(
            dock.children[1].on_click,
            Some(ShellAction::FocusWindow(3)),
            "running app click focuses its window"
        );
    }

    #[test]
    fn running_items_show_dots() {
        let state = ShellState::default();
        let item = DockItem {
            app_id: "x".into(),
            name: "X".into(),
            icon: "x".into(),
            running: true,
            windows: 1,
            focused_window: None,
            has_minimized: false,
        };
        let node = build_item(&item);
        assert!(matches!(node.on_click, Some(ShellAction::Launch(_))));
        assert_eq!(node.children.len(), 1, "one dot child");
    }
}
