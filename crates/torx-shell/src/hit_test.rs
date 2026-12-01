//! Hit testing over the laid-out tree: point → widget path → action.

use torx_layout::Point;

use crate::actions::ShellAction;
use crate::tree::WidgetNode;

/// The deepest clickable node containing `p`, plus its action.
pub struct Hit {
    pub node_id: String,
    pub action: Option<ShellAction>,
}

/// Find the deepest node at `p` that carries an `on_click` action.
/// Overlays naturally win because they are hit-tested first by callers.
pub fn hit_test(root: &WidgetNode, p: Point) -> Option<Hit> {
    fn walk(node: &WidgetNode, p: Point) -> Option<Hit> {
        if !node.rect.contains(p) {
            return None;
        }
        // Children first (topmost drawn wins).
        for child in node.children.iter().rev() {
            if let Some(hit) = walk(child, p) {
                return Some(hit);
            }
        }
        if let Some(action) = &node.on_click {
            return Some(Hit { node_id: node.id.clone(), action: Some(action.clone()) });
        }
        None
    }
    walk(root, p)
}

/// True when the point is over any node of the tree (even non-clickable),
/// used by the dock's hover magnification and bar cursor changes.
pub fn contains_point(root: &WidgetNode, p: Point) -> bool {
    if root.rect.contains(p) {
        return true;
    }
    root.children.iter().any(|c| contains_point(c, p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::TextSpec;

    fn tree() -> WidgetNode {
        WidgetNode::new("dock")
            .id("dock")
            .rect(torx_layout::Rect::new(0, 1040, 200, 40))
            .child(
                WidgetNode::new("item")
                    .id("foot")
                    .rect(torx_layout::Rect::new(10, 1044, 32, 32))
                    .on_click(ShellAction::Launch("foot".into()))
                    .text(TextSpec::new("f", 12.0)),
            )
            .child(
                WidgetNode::new("item")
                    .id("spacer")
                    .rect(torx_layout::Rect::new(50, 1044, 32, 32)),
            )
    }

    #[test]
    fn finds_clickable() {
        let t = tree();
        let hit = hit_test(&t, Point::new(20, 1060)).unwrap();
        assert_eq!(hit.node_id, "foot");
        assert_eq!(hit.action, Some(ShellAction::Launch("foot".into())));
    }

    #[test]
    fn non_clickable_is_none() {
        let t = tree();
        assert!(hit_test(&t, Point::new(60, 1060)).is_none());
        assert!(hit_test(&t, Point::new(500, 500)).is_none());
    }

    #[test]
    fn contains_any() {
        let t = tree();
        assert!(contains_point(&t, Point::new(30, 1050)));
        assert!(!contains_point(&t, Point::new(500, 500)));
    }
}
