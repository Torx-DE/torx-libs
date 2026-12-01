//! The launcher overlay (spotlight-style search box + result list).

use crate::actions::ShellAction;
use crate::state::{Overlay, ShellState};
use crate::text::{Align, TextSpec};
use crate::tree::{Axis, WidgetNode};

pub fn build(state: &ShellState) -> WidgetNode {
    let mut panel = WidgetNode::new("launcher")
        .id("launcher")
        .axis(Axis::Vertical)
        .gap(8.0);

    panel = panel.child(
        WidgetNode::new("item")
            .id("launcher-input")
            .class("search")
            .text(TextSpec::new(display_query(&state.launcher_query), 18.0).align(Align::Left)),
    );

    for (idx, entry) in state.launcher_results.iter().take(8).enumerate() {
        let selected = idx == state.launcher_selected;
        // Icon, name and comment are separate children: node content is a
        // single enum, so .icon() followed by .text() would silently drop
        // the icon and squeeze the comment over the name.
        let mut row = WidgetNode::new("item")
            .id(&format!("launcher-row-{}", entry.app_id))
            .classes(if selected { vec!["selected".into()] } else { vec![] })
            .class("row")
            .axis(Axis::Horizontal)
            .gap(12.0)
            .on_click(ShellAction::Launch(entry.app_id.clone()))
            .child(
                WidgetNode::new("icon")
                    .class("row-icon")
                    .icon(
                        crate::text::IconSpec::new(entry.icon.clone(), 28)
                            .bitmap(crate::icons::available(&entry.icon)),
                    ),
            )
            .child(
                WidgetNode::new("name")
                    .text(TextSpec::new(entry.name.clone(), 15.0).align(Align::Left)),
            );
        if !entry.comment.is_empty() {
            row = row.child(
                WidgetNode::new("item")
                    .class("comment")
                    .grow(1.0)
                    .text(TextSpec::new(fit(&entry.comment, 38), 12.0).align(Align::Right)),
            );
        }
        panel = panel.child(row);
    }

    if state.launcher_results.is_empty() {
        panel = panel.child(
            WidgetNode::new("item")
                .class("empty")
                .text(TextSpec::new("No results", 13.0)),
        );
    }
    panel
}

/// Truncate to `max` chars with an ellipsis so single-line rows stay
/// inside the 528px panel (the rasterizer does not wrap).
fn fit(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{cut}…")
}

/// Show a blinking-cursor-style display of the query.
fn display_query(q: &str) -> String {
    if q.is_empty() {
        "Search apps…".to_string()
    } else {
        format!("{q}▏")
    }
}

/// The overlay open check used by build.rs.
pub fn is_open(state: &ShellState) -> bool {
    state.overlay == Overlay::Launcher
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_shows_hint_and_no_rows() {
        let mut s = ShellState::default();
        s.overlay = Overlay::Launcher;
        let panel = build(&s);
        // input row + "No results"
        assert_eq!(panel.children.len(), 2);
        let first = &panel.children[0];
        if let crate::tree::Content::Text(t) = &first.content {
            assert_eq!(t.content, "Search apps…");
        } else {
            panic!("expected text input row");
        }
    }

    #[test]
    fn rows_highlight_selection() {
        let mut s = ShellState::default();
        s.overlay = Overlay::Launcher;
        s.launcher_query = "f".into();
        s.launcher_results = vec![
            crate::state::LauncherEntry { app_id: "foot".into(), name: "Foot".into(), icon: "foot".into(), comment: "terminal".into() },
            crate::state::LauncherEntry { app_id: "firefox".into(), name: "Firefox".into(), icon: "firefox".into(), comment: String::new() },
        ];
        s.launcher_selected = 1;
        let panel = build(&s);
        assert_eq!(panel.children.len(), 3, "input + 2 rows");
        let second = &panel.children[2];
        assert!(second.classes.contains(&"selected".to_string()));
    }
}
