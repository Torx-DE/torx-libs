//! The widget tree. Pure data; every frame the state builds a fresh tree.

use torx_layout::Rect;
use torx_style::ComputedStyle;

/// Node content beyond styling.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// Nothing: a styled box (spacer, container).
    None,
    /// A text run (shaped and rasterized by the compositor).
    Text(crate::text::TextSpec),
    /// An icon from the icon theme.
    Icon(crate::text::IconSpec),
    /// A loading spinner (arc whose phase is baked at build time; the
    /// compositor rebuilds the tree each frame while it animates).
    Spinner { size: u32, start_deg: f32 },
}

/// One widget node. `rect` is filled by layout; `style` by the cascade.
#[derive(Debug, Clone, PartialEq)]
pub struct WidgetNode {
    /// Stable id for CSS `#id` and hit-test callbacks.
    pub id: String,
    /// CSS classes.
    pub classes: Vec<String>,
    /// Element type name for CSS type selectors (`bar`, `dock`, `item`…).
    pub type_name: String,
    /// Content.
    pub content: Content,
    /// Children stack inside this node.
    pub children: Vec<WidgetNode>,
    /// Which axis a container lays its children out on.
    pub axis: Axis,
    /// Main-axis distribution of children.
    pub justify: Justify,
    /// Extra gap between children (px), on top of padding.
    pub gap: f32,
    /// Action emitted when this node is clicked.
    pub on_click: Option<crate::actions::ShellAction>,
    /// Layout output (filled by [`crate::layout`]).
    pub rect: Rect,
    /// Cascade output (filled by [`crate::layout::style_tree`]).
    pub style: ComputedStyle,
    /// Growth factor in the container's main axis (like flex-grow).
    pub grow: f32,
    /// How the parent places this child on the cross axis.
    pub cross_align: CrossAlign,

    /// Extra left inset (px) on top of CSS padding, for pixel-aligned overlays.
    pub extra_pad_left: f32,
}

/// Layout axis for a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Axis {
    #[default]
    Horizontal,
    Vertical,
}

/// Main-axis distribution (a slice of CSS justify-content).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Justify {
    #[default]
    Start,
    Center,
    End,
}

/// Cross-axis alignment a parent applies to this child (default Center,
/// the bar/launcher behaviour). Start pins the child to the cross-axis
/// edge: needed for the app menu (top-left) and similar popovers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CrossAlign {
    #[default]
    Center,
    Start,
    End,
}

impl WidgetNode {
    pub fn new(type_name: &str) -> Self {
        WidgetNode {
            id: String::new(),
            classes: Vec::new(),
            type_name: type_name.to_string(),
            content: Content::None,
            children: Vec::new(),
            axis: Axis::Horizontal,
            justify: Justify::Start,
            gap: 0.0,
            on_click: None,
            rect: Rect::ZERO,
            style: ComputedStyle::default(),
            grow: 0.0,
            cross_align: CrossAlign::default(),
            extra_pad_left: 0.0,
        }
    }

    pub fn id(mut self, id: &str) -> Self {
        self.id = id.to_string();
        self
    }

    pub fn class(mut self, class: &str) -> Self {
        self.classes.push(class.to_string());
        self
    }

    pub fn text(mut self, spec: crate::text::TextSpec) -> Self {
        self.content = Content::Text(spec);
        self
    }

    pub fn icon(mut self, spec: crate::text::IconSpec) -> Self {
        self.content = Content::Icon(spec);
        self
    }

    pub fn spinner(mut self, size: u32, start_deg: f32) -> Self {
        self.content = Content::Spinner { size, start_deg };
        self
    }

    pub fn child(mut self, child: WidgetNode) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, kids: Vec<WidgetNode>) -> Self {
        self.children = kids;
        self
    }

    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    pub fn on_click(mut self, action: crate::actions::ShellAction) -> Self {
        self.on_click = Some(action);
        self
    }

    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }

    pub fn cross_align(mut self, align: CrossAlign) -> Self {
        self.cross_align = align;
        self
    }

    /// Set multiple classes at once.
    pub fn classes(mut self, classes: Vec<String>) -> Self {
        self.classes = classes;
        self
    }

    /// Pre-set the rect (used by tests and direct tree construction).
    pub fn rect(mut self, rect: Rect) -> Self {
        self.rect = rect;
        self
    }

    /// Explicit left inset for this node (logical px), applied on top of
    /// any CSS padding. Used for pixel-aligned overlays (app-menu
    /// dropdowns under their topbar titles).
    pub fn padding_left(mut self, px: f32) -> Self {
        self.extra_pad_left = px;
        self
    }

    /// Walk the laid-out tree and return the first node whose id matches.
    pub fn find_id(&self, id: &str) -> Option<&WidgetNode> {
        if self.id == id {
            return Some(self);
        }
        for c in &self.children {
            if let Some(found) = c.find_id(id) {
                return Some(found);
            }
        }
        None
    }
}
