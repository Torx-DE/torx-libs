//! Input handling for the shell: pointer hover/click over surfaces and
//! keyboard input into the launcher.

use torx_layout::Point;

use crate::actions::ShellAction;
use crate::state::{Overlay, ShellState};
use crate::surface::ShellSurface;

/// Pointer interaction result for one frame.
#[derive(Debug, Clone, PartialEq)]
pub enum ClickResult {
    /// The click triggered a shell action.
    Action(ShellAction),
    /// Click landed on shell chrome but activated nothing.
    Swallowed,
    /// Click passed through to windows.
    Miss,
}

/// Handle a pointer press on a surface. Returns the action (if any).
pub fn handle_click(state: &ShellState, surface: &ShellSurface, p: Point) -> ClickResult {
    let _ = state;
    if !surface.zone.contains(p) {
        return ClickResult::Miss;
    }
    match crate::hit_test::hit_test(&surface.root, p) {
        Some(hit) => match hit.action {
            Some(action) => ClickResult::Action(action),
            None => ClickResult::Swallowed,
        },
        None => ClickResult::Swallowed,
    }
}

/// Update hover state for all surfaces. Returns the surface id hovered
/// (first match), for CSS :hover styling on the next frame.
pub fn update_hover<'s>(surfaces: &'s [ShellSurface], p: Point) -> Option<&'s str> {
    for s in surfaces {
        if crate::hit_test::contains_point(&s.root, p) {
            return Some(&s.id);
        }
    }
    None
}

/// Feed a character into the launcher overlay. Returns true when the
/// state changed (needs rebuild).
pub fn launcher_input(state: &mut ShellState, ch: char) -> bool {
    if state.overlay != Overlay::Launcher {
        return false;
    }
    state.launcher_query.push(ch);
    filter_launcher(state);
    true
}

pub fn launcher_backspace(state: &mut ShellState) -> bool {
    if state.overlay != Overlay::Launcher {
        return false;
    }
    state.launcher_query.pop();
    filter_launcher(state);
    true
}

/// Move the launcher selection; returns true when changed.
pub fn launcher_move(state: &mut ShellState, delta: i32) -> bool {
    if state.overlay != Overlay::Launcher || state.launcher_results.is_empty() {
        return false;
    }
    let len = state.launcher_results.len() as i32;
    let cur = state.launcher_selected as i32;
    let next = (cur + delta).rem_euclid(len);
    if next != cur {
        state.launcher_selected = next as usize;
        true
    } else {
        false
    }
}

/// The action for the currently selected launcher entry.
pub fn launcher_accept(state: &ShellState) -> Option<ShellAction> {
    state
        .launcher_results
        .get(state.launcher_selected)
        .map(|e| ShellAction::Launch(e.app_id.clone()))
}

fn filter_launcher(state: &mut ShellState) {
    let q = state.launcher_query.to_lowercase();
    state.launcher_results.retain(|e| {
        q.is_empty()
            || e.name.to_lowercase().contains(&q)
            || e.app_id.to_lowercase().contains(&q)
    });
    state.launcher_selected = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::WidgetNode;

    fn surface() -> ShellSurface {
        ShellSurface {
            id: "dock".into(),
            kind: crate::surface::SurfaceKind::Dock,
            zone: torx_layout::Rect::new(0, 1040, 400, 40),
            paint_area: torx_layout::Rect::new(0, 1040, 400, 40),
            root: WidgetNode::new("dock")
                .id("dock")
                .rect(torx_layout::Rect::new(0, 1040, 400, 40))
                .child(
                    WidgetNode::new("item")
                        .id("foot")
                        .rect(torx_layout::Rect::new(10, 1044, 32, 32))
                        .on_click(ShellAction::OpenTerminal),
                ),
            overlay: false,
        }
    }

    #[test]
    fn click_action_and_miss() {
        let s = ShellState::default();
        let surf = surface();
        assert_eq!(handle_click(&s, &surf, Point::new(20, 1060)), ClickResult::Action(ShellAction::OpenTerminal));
        assert_eq!(handle_click(&s, &surf, Point::new(50, 1060)), ClickResult::Swallowed);
        assert_eq!(handle_click(&s, &surf, Point::new(900, 1060)), ClickResult::Miss);
    }

    #[test]
    fn launcher_typing_and_filter() {
        let mut s = ShellState::default();
        s.overlay = Overlay::Launcher;
        s.launcher_results = vec![
            crate::state::LauncherEntry {
                app_id: "foot".into(),
                name: "Foot".into(),
                icon: "foot".into(),
                comment: "terminal".into(),
            },
            crate::state::LauncherEntry {
                app_id: "firefox".into(),
                name: "Firefox".into(),
                icon: "firefox".into(),
                comment: "browser".into(),
            },
        ];
        assert!(launcher_input(&mut s, 'f'));
        assert_eq!(s.launcher_query, "f");
        assert_eq!(s.launcher_results.len(), 2, "both contain f");
        assert!(launcher_input(&mut s, 'o'));
        assert_eq!(s.launcher_results.len(), 2, "foot and firefox contain 'fo'");
        assert!(launcher_backspace(&mut s));
        assert_eq!(s.launcher_query, "f");
        s.launcher_results.push(crate::state::LauncherEntry {
            app_id: "nautilus".into(),
            name: "Files".into(),
            icon: "nautilus".into(),
            comment: String::new(),
        });
        assert!(launcher_input(&mut s, 'i'));
        assert_eq!(s.launcher_results.len(), 2, "query 'fi' matches Firefox and Files");
        let ids: Vec<&str> = s.launcher_results.iter().map(|e| e.app_id.as_str()).collect();
        assert!(ids.contains(&"firefox") && ids.contains(&"nautilus"));
    }

    #[test]
    fn launcher_selection_wraps() {
        let mut s = ShellState::default();
        s.overlay = Overlay::Launcher;
        s.launcher_results = vec![
            crate::state::LauncherEntry { app_id: "a".into(), name: "A".into(), icon: String::new(), comment: String::new() },
            crate::state::LauncherEntry { app_id: "b".into(), name: "B".into(), icon: String::new(), comment: String::new() },
        ];
        assert!(launcher_move(&mut s, 1));
        assert_eq!(s.launcher_selected, 1);
        assert!(launcher_move(&mut s, 1));
        assert_eq!(s.launcher_selected, 0, "wraps to top");
        assert!(launcher_move(&mut s, -1));
        assert_eq!(s.launcher_selected, 1, "wraps backwards");
    }
}
