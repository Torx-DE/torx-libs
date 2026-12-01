//! JSONC configuration for Torx: JSON plus `//` and `/* */` comments and
//! trailing commas; the parser keeps positions for line/column errors.
//! Defaults live in the binary ([`defaults`]); user files override them
//! (`~/.config/torx/config.jsonc`, then `/etc/torx/config.jsonc`).

pub mod defaults;
pub mod error;
pub mod jsonc;
pub mod keybinds;
pub mod loader;
pub mod migrate;
pub mod mode_file;
pub mod schema;
pub mod types;
pub mod validate;
pub mod watcher;

pub use error::{ConfigError, Span};
pub use jsonc::{parse, Value};
pub use loader::load;
pub use types::{Config, SCHEMA_VERSION};
