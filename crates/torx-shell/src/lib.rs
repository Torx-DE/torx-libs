//! Declarative shell UI for Torx. The shell is a client of the same
//! scene graph as the windows: each frame a pure pipeline runs (state +
//! config -> tree -> CSS cascade -> flex layout -> paint list) and the
//! compositor rasterizes the paint list into composited textures.
//! Rebuilding the tree per state change is cheap at shell scale.

pub mod actions;
pub mod assets;
pub mod icons;
pub mod animation;
pub mod build;
pub mod hit_test;
pub mod input;
pub mod layout;
pub mod paint;
pub mod state;
pub mod surface;
pub mod text;
pub mod tree;
pub mod widgets;

pub use actions::ShellAction;
pub use paint::{PaintCmd, PaintList};
pub use tree::{Content, WidgetNode};
