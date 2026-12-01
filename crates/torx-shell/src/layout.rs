//! Flex-style stack layout over the widget tree. Containers lay children
//! out along their axis, honouring padding, gap and flex-grow; leaf sizes
//! come from content (text measured through the injected measure
//! function) or from explicit width/height style.

use torx_layout::{Rect, Size};
use torx_style::cascade::{collect, NodeState};
use torx_style::computed::{compute, ComputedStyle};
use torx_style::parser::Stylesheet;
use torx_style::selectors::NodeInfo;

use crate::tree::{Axis, Content, WidgetNode};

/// What the layout engine needs to measure text leaves.
pub struct MeasureCtx<'a> {
    /// Returns (width, height) of a text run at a given font size.
    pub measure_text: &'a dyn Fn(&str, f32) -> Size,
}

impl<'a> Default for MeasureCtx<'a> {
    fn default() -> Self {
        MeasureCtx { measure_text: &|text, size| Size::new((text.len() as u32 * 7 * size as u32 / 13).max(1), size as u32 + 2) }
    }
}

/// Ancestor chain entry used during cascading.
struct ChainItem<'a> {
    node: &'a WidgetNode,
}

impl<'a> NodeInfo for ChainItem<'a> {
    fn style_id(&self) -> Option<&str> {
        if self.node.id.is_empty() { None } else { Some(&self.node.id) }
    }
    fn style_classes(&self) -> &[String] {
        &self.node.classes
    }
    fn style_attr(&self, name: &str) -> Option<&str> {
        match name {
            "data-type" => Some(&self.node.type_name),
            _ => None,
        }
    }
    fn style_type(&self) -> &str {
        &self.node.type_name
    }
}

/// Apply the stylesheet to the whole tree (computing per-node styles).
pub fn style_tree(root: &mut WidgetNode, sheet: &Stylesheet, state: NodeState) {
    fn apply(node: &mut WidgetNode, ancestors: &[&WidgetNode], sheet: &Stylesheet, state: NodeState) {
        // Match rules against ancestors + this node.
        let mut items: Vec<ChainItem> = ancestors.iter().map(|n| ChainItem { node: n }).collect();
        items.push(ChainItem { node: &*node });
        let refs: Vec<&dyn NodeInfo> = items.iter().map(|c| c as &dyn NodeInfo).collect();
        let matched = collect(&refs, state, &sheet.rules);
        node.style = compute(&matched, &sheet.root_vars, 100.0);
        // Take children out so the recursion never aliases `node`.
        let mut kids = std::mem::take(&mut node.children);
        let mut chain: Vec<&WidgetNode> = ancestors.to_vec();
        chain.push(&*node);
        for child in kids.iter_mut() {
            apply(child, &chain, sheet, state);
        }
        node.children = kids;
    }
    apply(root, &[], sheet, state);
}

/// Compute sizes: bottom-up intrinsic measurement.
fn intrinsic_size(node: &WidgetNode, ctx: &MeasureCtx) -> Size {
    let pad_w = node.style.padding[1] + node.style.padding[3];
    let pad_h = node.style.padding[0] + node.style.padding[2];
    let content: Size = match &node.content {
        Content::Text(t) => (ctx.measure_text)(&t.content, node.style.font_size),
        Content::Icon(i) => Size::new(i.size, i.size_h.unwrap_or(i.size)),
        Content::Spinner { size, .. } => Size::new(*size, *size),
        Content::None => {
            if node.children.is_empty() {
                Size::new(0, 0)
            } else {
                let mut w = 0u32;
                let mut h = 0u32;
                let gap = node.gap as u32;
                for (i, child) in node.children.iter().enumerate() {
                    let cs = intrinsic_size(child, ctx);
                    match node.axis {
                        Axis::Horizontal => {
                            w += cs.w + if i > 0 { gap } else { 0 };
                            h = h.max(cs.h);
                        }
                        Axis::Vertical => {
                            h += cs.h + if i > 0 { gap } else { 0 };
                            w = w.max(cs.w);
                        }
                    }
                }
                Size::new(w, h)
            }
        }
    };
    // Explicit width/height wins over measured.
    let style_w = node.style.width.as_ref().and_then(|v| v.to_px(0.0));
    let style_h = node.style.height.as_ref().and_then(|v| v.to_px(0.0));
    let extra = node.extra_pad_left as u32;
    Size::new(
        style_w.map(|w| w as u32).unwrap_or(content.w + pad_w as u32 + extra),
        style_h.map(|h| h as u32).unwrap_or(content.h + pad_h as u32),
    )
}

/// Lay out the tree within `area`. Returns the total painted extent.
pub fn layout_tree(root: &mut WidgetNode, area: Rect, ctx: &MeasureCtx) {
    let size = intrinsic_size(root, ctx);
    // Root fills the area unless styled smaller (dock pill centers itself
    // in build code by using an outer container).
    let w = root.style.width.as_ref().and_then(|v| v.to_px(0.0)).map(|v| v as u32).unwrap_or(area.w);
    let h = root.style.height.as_ref().and_then(|v| v.to_px(0.0)).map(|v| v as u32).unwrap_or(area.h);
    let rect = Rect::new(area.x, area.y, w.min(area.w).max(size.w.min(area.w)), h.min(area.h).max(size.h.min(area.h)));
    root.rect = rect;
    layout_children(root, ctx);
}

fn layout_children(node: &mut WidgetNode, ctx: &MeasureCtx) {
    if node.children.is_empty() {
        return;
    }
    let pad = node.style.padding;
    let inner = Rect::new(
        node.rect.x + pad[3] as i32 + node.extra_pad_left as i32,
        node.rect.y + pad[0] as i32,
        (node.rect.w as f32 - pad[1] - pad[3] - node.extra_pad_left).max(0.0) as u32,
        (node.rect.h as f32 - pad[0] - pad[2]).max(0.0) as u32,
    );

    // Measure all children first.
    let mut sizes: Vec<Size> = node.children.iter().map(|c| intrinsic_size(c, ctx)).collect();

    // Distribute leftover space along the main axis by grow factor.
    let gap = node.gap as i32;
    let fixed: i32 = sizes.iter().map(|s| if node.axis == Axis::Horizontal { s.w } else { s.h } as i32).sum();
    let gaps_total = gap * (node.children.len().saturating_sub(1)) as i32;
    let main_avail = if node.axis == Axis::Horizontal { inner.w as i32 } else { inner.h as i32 } - gaps_total;
    let leftover = (main_avail - fixed).max(0);
    let grow_total: f32 = node.children.iter().map(|c| c.grow).sum();
    if grow_total > 0.0 {
        for (child, size) in node.children.iter().zip(sizes.iter_mut()) {
            let share = (leftover as f32 * (child.grow / grow_total)) as u32;
            if node.axis == Axis::Horizontal {
                size.w += share;
            } else {
                size.h += share;
            }
        }
    }

    // Assign rects along the axis, centering cross-axis content.
    // Main-axis justification: shift the start cursor for Center/End.
    let total_main: i32 = sizes
        .iter()
        .map(|s| if node.axis == Axis::Horizontal { s.w } else { s.h } as i32)
        .sum::<i32>()
        + gaps_total;
    let main_span = if node.axis == Axis::Horizontal { inner.w as i32 } else { inner.h as i32 };
    let justify_offset = match node.justify {
        crate::tree::Justify::Start => 0,
        crate::tree::Justify::Center => ((main_span - total_main) / 2).max(0),
        crate::tree::Justify::End => (main_span - total_main).max(0),
    };
    let mut cursor = (if node.axis == Axis::Horizontal { inner.x } else { inner.y }) + justify_offset;
    for (i, child) in node.children.iter_mut().enumerate() {
        let size = sizes[i];
        let rect = match node.axis {
            Axis::Horizontal => {
                // Cross-axis: center by default (bar semantics), or pin to
                // an edge when the child asks for it.
                let ch = size.h.min(inner.h);
                let cy = match child.cross_align {
                    crate::tree::CrossAlign::Center => {
                        inner.y + ((inner.h as f32 - ch as f32) / 2.0).round() as i32
                    }
                    crate::tree::CrossAlign::Start => inner.y,
                    crate::tree::CrossAlign::End => {
                        inner.y + (inner.h as f32 - ch as f32).round() as i32
                    }
                };
                let r = Rect::new(cursor, cy, size.w.min(inner.w), ch);
                cursor += size.w as i32 + gap;
                r
            }
            Axis::Vertical => {
                let cw = size.w.min(inner.w);
                let cx = match child.cross_align {
                    crate::tree::CrossAlign::Center => {
                        inner.x + ((inner.w as f32 - cw as f32) / 2.0).round() as i32
                    }
                    crate::tree::CrossAlign::Start => inner.x,
                    crate::tree::CrossAlign::End => {
                        inner.x + (inner.w as f32 - cw as f32).round() as i32
                    }
                };
                let r = Rect::new(cx, cursor, cw, size.h.min(inner.h));
                cursor += size.h as i32 + gap;
                r
            }
        };
        child.rect = rect;
        layout_children(child, ctx);
    }
}

/// Flatten the tree into a paint list (order: backgrounds first, then
/// content, depth-first).
pub fn paint_tree(node: &WidgetNode, out: &mut crate::paint::PaintList) {
    let st: &ComputedStyle = &node.style;
    if let Some(bg) = st.background {
        if st.opacity > 0.0 {
            let c = bg.with_alpha((bg.a as f32 * st.opacity).round() as u8);
            out.push(crate::paint::PaintCmd::Rect {
                rect: node.rect,
                color: c,
                radius: st.border_radius,
                border_width: st.border_width,
                border_color: st.border_color.unwrap_or(torx_style::Color::TRANSPARENT),
            });
        }
    }
    match &node.content {
        Content::Text(t) => {
            let x = node.rect.x as f32 + st.padding[3];
            let y = node.rect.y as f32 + st.padding[0];
            out.push(crate::paint::PaintCmd::Text {
                pos: (x, y),
                spec: crate::text::TextSpec {
                    color: st.color,
                    size: st.font_size,
                    // Align relative to this node's content box, not the
                    // whole surface (full-screen overlays would otherwise
                    // push right-aligned text to the screen edge).
                    max_width: (node.rect.w as f32 - st.padding[1] - st.padding[3]).max(0.0),
                    ..t.clone()
                },
            });
        }
        Content::Icon(i) => {
            let cx = node.rect.center();
            let box_h = i.size_h.unwrap_or(i.size);
            let half_w = (i.size / 2) as i32;
            let half_h = (box_h / 2) as i32;
            out.push(crate::paint::PaintCmd::Icon {
                pos: ((cx.x - half_w) as f32, (cx.y - half_h) as f32),
                spec: crate::text::IconSpec {
                    // Brand marks keep their own colors.
                    tint: if i.no_tint { None } else { Some(st.color) },
                    ..i.clone()
                },
            });
        }
        Content::Spinner { size, start_deg } => {
            let cx = node.rect.center();
            let width = ((*size) as f32 / 9.0).clamp(2.5, 5.0);
            out.push(crate::paint::PaintCmd::Arc {
                center: (cx.x as f32, cx.y as f32),
                radius: ((*size) as f32 - width) / 2.0,
                width,
                start_deg: *start_deg,
                sweep_deg: 300.0,
                color: st.color,
            });
        }
        Content::None => {}
    }
    for child in &node.children {
        paint_tree(child, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::ShellAction;
    use crate::text::{Align, TextSpec};

    fn exact_measure(text: &str, size: f32) -> Size {
        Size::new(text.len() as u32 * 6, size as u32)
    }

    fn ctx() -> MeasureCtx<'static> {
        MeasureCtx { measure_text: &exact_measure }
    }

    #[test]
    fn horizontal_bar_layout() {
        let mut bar = WidgetNode::new("bar")
            .id("topbar")
            .gap(8.0)
            .child(WidgetNode::new("item").id("logo").class("logo").text(TextSpec::new("T", 13.0)))
            .child(WidgetNode::new("item").id("app").text(TextSpec::new("Foot", 13.0)))
            .child(
                WidgetNode::new("item")
                    .id("clock")
                    .grow(1.0)
                    .text(TextSpec::new("12:00", 13.0).align(Align::Right)),
            );
        let sheet = torx_style::parser::parse_stylesheet(
            "#topbar { height: 28px; padding: 0 8px; background: rgba(0,0,0,0.7); } \
             #topbar item { padding: 0 6px; } \
             #topbar .logo { width: 22px; height: 22px; }",
        );
        style_tree(&mut bar, &sheet, NodeState::default());
        layout_tree(&mut bar, Rect::new(0, 0, 400, 28), &ctx());

        assert_eq!(bar.rect, Rect::new(0, 0, 400, 28));
        // Logo: fixed 22x22, vertically centered in the 28px bar.
        let logo = &bar.children[0];
        assert_eq!(logo.rect, Rect::new(8, 3, 22, 22));
        // App name: text width 24 + 6px padding each side, centered on the
        // cross axis (measure: "Foot" → 24x13 → y = (28-13)/2 rounded = 8).
        let app = &bar.children[1];
        assert_eq!(app.rect, Rect::new(8 + 22 + 8, 8, 24 + 12, 13));
        // Clock grows to fill the rest and ends flush at the right padding.
        let clock = &bar.children[2];
        assert!(clock.rect.w > 100, "grew: {}", clock.rect.w);
        assert_eq!(clock.rect.right(), 400 - 8, "flush against right padding");
    }

    #[test]
    fn vertical_dock_layout() {
        let mut dock = WidgetNode::new("dock")
            .id("dock")
            .axis(Axis::Vertical)
            .gap(4.0)
            .child(WidgetNode::new("item").icon(crate::text::IconSpec::new("foot", 32)))
            .child(WidgetNode::new("item").icon(crate::text::IconSpec::new("firefox", 32)));
        let sheet = torx_style::parser::parse_stylesheet("#dock { padding: 6px; }");
        style_tree(&mut dock, &sheet, NodeState::default());
        layout_tree(&mut dock, Rect::new(900, 1000, 60, 100), &ctx());
        let (a, b) = (&dock.children[0].rect, &dock.children[1].rect);
        assert_eq!(a.y + a.h as i32 + 4, b.y, "vertical gap applied");
        assert_eq!(a.x, b.x, "icons centered");
    }

    #[test]
    fn paint_list_order() {
        let mut node = WidgetNode::new("dock")
            .id("dock")
            .child(WidgetNode::new("item").text(TextSpec::new("x", 12.0)));
        let sheet = torx_style::parser::parse_stylesheet(
            "#dock { background: rgba(10,10,10,0.8); border-radius: 12px; color: #fff; }",
        );
        style_tree(&mut node, &sheet, NodeState::default());
        layout_tree(&mut node, Rect::new(0, 0, 100, 50), &ctx());
        let mut out = crate::paint::PaintList::new();
        paint_tree(&node, &mut out);
        assert_eq!(out.len(), 2, "background + text");
        assert!(matches!(out.cmds[0], crate::paint::PaintCmd::Rect { .. }));
        assert!(matches!(out.cmds[1], crate::paint::PaintCmd::Text { .. }));
    }

    #[test]
    fn style_matching_by_type() {
        let mut node = WidgetNode::new("dock").id("dock");
        let sheet = torx_style::parser::parse_stylesheet("dock { padding: 4px; }");
        style_tree(&mut node, &sheet, NodeState::default());
        assert_eq!(node.style.padding, [4.0; 4]);
    }
}
