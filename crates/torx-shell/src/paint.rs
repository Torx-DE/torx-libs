//! Paint commands: the output of the shell pipeline, rasterized by the
//! compositor's CPU renderer into textures.

use torx_layout::Rect;
use torx_style::Color;

use crate::text::{IconSpec, TextSpec};

/// One drawing primitive, in logical pixels of the output.
#[derive(Debug, Clone, PartialEq)]
pub enum PaintCmd {
    /// Filled rounded rectangle with optional border.
    Rect {
        rect: Rect,
        color: Color,
        radius: [f32; 4],
        border_width: f32,
        border_color: Color,
    },
    /// A text run at a position (top-left of the layout box).
    Text {
        pos: (f32, f32),
        spec: TextSpec,
    },
    /// A rasterized icon.
    Icon {
        pos: (f32, f32),
        spec: IconSpec,
    },
    /// Vertical two-stop gradient (the wallpaper).
    GradientV {
        rect: Rect,
        top: Color,
        bottom: Color,
    },
    /// Clip hint for the rasterizer: clip subsequent commands to this
    /// rect until PopClip.
    PushClip(Rect),
    PopClip,
    /// Opacity multiplier applied until PopClip-equivalent.
    PushOpacity(f32),
    PopOpacity,
    /// Circular arc stroke (loading spinner). Angles in degrees, y-down.
    Arc {
        center: (f32, f32),
        radius: f32,
        width: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Color,
    },
}

/// Accumulated draw list for one shell surface.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PaintList {
    pub cmds: Vec<PaintCmd>,
}

impl PaintList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, cmd: PaintCmd) {
        self.cmds.push(cmd);
    }

    /// A text run (top-left of its layout box).
    pub fn text(&mut self, pos: (f32, f32), spec: crate::text::TextSpec) {
        self.push(PaintCmd::Text { pos, spec });
    }

    pub fn rect(&mut self, rect: Rect, color: Color, radius: [f32; 4]) {
        self.push(PaintCmd::Rect { rect, color, radius, border_width: 0.0, border_color: Color::TRANSPARENT });
    }

    pub fn len(&self) -> usize {
        self.cmds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cmds.is_empty()
    }
}
