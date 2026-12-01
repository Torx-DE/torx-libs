//! App menu area (macOS-style menu titles in the topbar).
//!
//! Wayland has no universal global-menu protocol: until DBusMenu lands,
//! Torx provides the standard set (File/Edit/View/Window/Help) itself,
//! with items acting on the focused window or the shell.

use crate::actions::ShellAction;
use crate::state::ShellState;
use crate::text::TextSpec;
use crate::tree::WidgetNode;

/// The menu titles shown in the topbar, in order.
pub const MENU_TITLES: &[&str] = &["File", "Edit", "View", "Window", "Help"];

/// Key chord shorthand: (evdev keycode, ctrl, shift).
fn chord(code: u32, ctrl: bool, shift: bool) -> ShellAction {
    ShellAction::SendChord(vec![code], vec![ctrl, shift])
}

/// (label, action) per menu slot. 0 File, 1 Edit, 2 View, 3 Window, 4 Help.
/// A function: ShellAction values are not const-constructible.
pub fn menu_items(slot: usize) -> Vec<(&'static str, ShellAction)> {
    match slot {
        0 => vec![
            ("New Terminal", ShellAction::OpenTerminal),
            ("Open Settings\u{2026}", ShellAction::ShowSettings),
            ("Close Window", ShellAction::CloseFocused),
            ("Quit Torx", ShellAction::Quit),
        ],
        1 => vec![
            ("Undo", chord(46, true, false)),
            ("Redo", chord(34, true, true)),
            ("Cut", chord(45, true, false)),
            ("Copy", chord(54, true, false)),
            ("Paste", chord(55, true, false)),
            ("Select All", chord(30, true, false)),
        ],
        2 => vec![
            ("Enter Fullscreen", ShellAction::ToggleFullscreenFocused),
            ("Next Space", ShellAction::NextSpace),
            ("Previous Space", ShellAction::PrevSpace),
            ("Reload Config", ShellAction::ReloadConfig),
        ],
        3 => vec![
            ("Minimize", ShellAction::MinimizeFocused),
            ("Zoom", ShellAction::ToggleMaximizeFocused),
            ("Close", ShellAction::CloseFocused),
        ],
        _ => vec![
            ("About Torx", ShellAction::ShowAbout),
            ("System Settings\u{2026}", ShellAction::ShowSettings),
        ],
    }
}

/// The menu titles in the bar. Hidden while an overlay is open.
pub fn build(state: &ShellState) -> Option<WidgetNode> {
    if state.focused_app.is_none() || state.overlay != crate::state::Overlay::None {
        return None;
    }
    let mut row = WidgetNode::new("stack")
        .id("app-menu")
        .axis(crate::tree::Axis::Horizontal)
        .gap(10.0);
    for (i, title) in MENU_TITLES.iter().enumerate() {
        row = row.child(
            WidgetNode::new("item")
                .id(&format!("menu-title-{i}"))
                .text(TextSpec::new((*title).to_string(), 12.0))
                .on_click(ShellAction::OpenAppMenu(i)),
        );
    }
    Some(row)
}

/// The dropdown panel for one menu slot, shown under the bar.
pub fn dropdown(slot: usize) -> WidgetNode {
    let items = menu_items(slot);
    let mut panel = WidgetNode::new("stack")
        .id("appmenu-panel")
        .axis(crate::tree::Axis::Vertical)
        .gap(2.0);
    for (i, (label, action)) in items.iter().enumerate() {
        panel = panel.child(
            WidgetNode::new("item")
                .id(&format!("appmenu-item-{slot}-{i}"))
                .class("menu-row")
                .text(TextSpec::new((*label).to_string(), 13.0))
                .on_click(action.clone()),
        );
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_has_items() {
        assert_eq!(MENU_TITLES.len(), 5);
        for i in 0..MENU_TITLES.len() {
            assert!(!menu_items(i).is_empty());
        }
    }

    #[test]
    fn dropdown_rows_carry_actions() {
        let panel = dropdown(0);
        assert_eq!(panel.children.len(), menu_items(0).len());
        assert!(matches!(
            panel.children[0].on_click,
            Some(ShellAction::OpenTerminal)
        ));
    }

    #[test]
    fn edit_chords_are_modifier_first() {
        // Copy = Ctrl+C: keycode 54, ctrl pressed, shift up.
        let items = menu_items(1);
        let copy = items.iter().find(|(l, _)| *l == "Copy").unwrap();
        assert!(matches!(
            &copy.1,
            ShellAction::SendChord(keys, mods) if keys == &vec![54] && mods == &vec![true, false]
        ));
    }
}
