//! Control IPC for Torx: `torxctl` talks to the compositor over a unix
//! socket with line-delimited JSONC framing (design doc, section 9 /
//! docs/architecture/ipc.md).

pub mod client;
pub mod protocol;
pub mod server;
pub mod socket;

pub use client::Client;
pub use protocol::{Request, Response, WindowInfoMsg};
pub use server::{bind, serve};
