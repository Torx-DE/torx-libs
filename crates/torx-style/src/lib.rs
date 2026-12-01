//! CSS subset engine for the Torx shell: type/`#id`/`.class` selectors,
//! descendant combinator, pseudo-classes, attribute selectors, box model,
//! colors, opacity, borders, fonts, custom properties and `var()`,
//! transitions and `@keyframes`. Everything else produces a
//! [`diagnostics::Diagnostic`] with a clear "unsupported" message, never
//! a silent ignore. This is a styling engine, not a browser.

pub mod cascade;
pub mod color;
pub mod computed;
pub mod diagnostics;
pub mod keyframes;
pub mod parser;
pub mod properties;
pub mod selectors;
pub mod transitions;
pub mod values;
pub mod variables;

pub use color::Color;
pub use computed::ComputedStyle;
pub use parser::{parse_stylesheet, Rule, Stylesheet};
pub use properties::Property;
pub use selectors::{Selector, SelectorPart};
pub use values::Value;
