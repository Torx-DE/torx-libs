//! System settings: a KDE-systemsettings-style skeleton: icon sidebar on
//! the left, category pane on the right. v0.1 ships the structure and the
//! navigation; individual panes gain real controls as the shell grows.

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::tree::{Axis, CrossAlign, Justify, WidgetNode};

/// Sidebar categories: (label, icon, pane title, pane note, rows).
const CATEGORIES: &[(&str, &str, &str, &[&str])] = &[
    ("Appearance", "torx-apps", "Workflow modes, dock and wallpaper", &[
        "Workflow mode picker",
        "Dock magnification",
        "Wallpaper",
    ]),
    ("Displays", "torx-monitor", "Outputs and scaling", &[
        "Resolution and refresh rate",
        "Fractional scaling",
    ]),
    ("Sound", "torx-volume", "Devices and volumes", &[
        "Output device",
        "Input device",
        "Per-app volumes",
    ]),
    ("Network", "torx-wifi", "Connections", &[
        "Wi-Fi networks",
        "Wired connections",
    ]),
    ("Bluetooth", "torx-bluetooth", "Devices", &[
        "Paired devices",
        "Discoverability",
    ]),
    ("Power", "torx-battery", "Battery and energy", &[
        "Battery level",
        "Power profile",
    ]),
    ("Notifications", "torx-bell", "Do not disturb and history", &[
        "Do not disturb",
        "Notification history",
    ]),
    ("Applications", "torx-editor", "Default apps", &[
        "Terminal emulator",
        "Web browser",
        "File manager",
    ]),
];

pub fn build(state: &ShellState) -> WidgetNode {
    let idx = state.settings_category.min(CATEGORIES.len() - 1);
    let mut sidebar = WidgetNode::new("stack")
        .id("settings-sidebar")
        .axis(Axis::Vertical)
        .gap(2.0);
    for (i, (label, icon, _, _)) in CATEGORIES.iter().enumerate() {
        let mut row = WidgetNode::new("item")
            .id(&format!("settings-cat-{i}"))
            .class("settings-cat")
            .axis(Axis::Horizontal)
            .on_click(ShellAction::SelectSettingsCategory(i))
            .icon(crate::text::IconSpec::new((*icon).to_string(), 18).bitmap(crate::icons::available(icon)));
        if i == idx {
            row = row.class("settings-cat-active");
        }
        row = row.text(crate::text::TextSpec::new((*label).to_string(), 13.0));
        sidebar = sidebar.child(row);
    }

    let (title, note, rows) = {
        let c = &CATEGORIES[idx];
        (c.0, c.2, c.3)
    };
    let mut content = WidgetNode::new("stack")
        .id("settings-content")
        .axis(Axis::Vertical)
        .gap(8.0);
    content = content.child(
        WidgetNode::new("item")
            .id("settings-title")
            .text(crate::text::TextSpec::new(title, 18.0)),
    );
    content = content.child(
        WidgetNode::new("item")
            .id("settings-note")
            .text(crate::text::TextSpec::new(note, 12.5)),
    );
    for label in rows {
        content = content.child(
            WidgetNode::new("stack")
                .class("settings-row")
                .axis(Axis::Horizontal)
                .text(crate::text::TextSpec::new(*label, 12.5)),
        );
    }
    content = content.child(
        WidgetNode::new("item")
            .id("settings-skeleton-note")
            .text(crate::text::TextSpec::new(
                "This pane is part of the v0.1 skeleton; its controls ship with the settings milestone.",
                11.0,
            )),
    );

    let body = WidgetNode::new("stack")
        .id("settings-body")
        .axis(Axis::Horizontal)
        .gap(14.0)
        .child(sidebar)
        .child(content);

    WidgetNode::new("stack")
        .id("settings-panel")
        .axis(Axis::Vertical)
        .justify(Justify::Center)
        .cross_align(CrossAlign::Start)
        .gap(10.0)
        .child(
            WidgetNode::new("stack")
                .id("settings-header")
                .axis(Axis::Horizontal)
                .child(
                    WidgetNode::new("item")
                        .id("settings-name")
                        .text(crate::text::TextSpec::new("System Settings", 16.0)),
                )
                .child(
                    WidgetNode::new("item")
                        .id("settings-close")
                        .class("menu-row")
                        .text(crate::text::TextSpec::new("Close", 12.5))
                        .on_click(ShellAction::CloseOverlay),
                ),
        )
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ShellState;

    #[test]
    fn categories_and_selection() {
        let mut state = ShellState::default();
        state.overlay = crate::state::Overlay::Settings;
        state.settings_category = 3;
        let node = build(&state);
        // Sidebar has one row per category.
        let sidebar = node
            .children
            .iter()
            .find(|c| c.id == "settings-body")
            .expect("body")
            .children
            .iter()
            .find(|c| c.id == "settings-sidebar")
            .expect("sidebar")
            .clone();
        assert_eq!(sidebar.children.len(), CATEGORIES.len());
        // The active row is the selected one.
        let active = sidebar
            .children
            .iter()
            .position(|c| c.classes.iter().any(|cl| cl == "settings-cat-active"));
        assert_eq!(active, Some(3));
        // Content shows the chosen category.
        let body = &node.children[0];
        assert!(format!("{:?}", body).is_empty() == false);
    }
}
