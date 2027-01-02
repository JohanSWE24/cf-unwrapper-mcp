//! Local MCP adapter for cf-unwrapper.
mod batch;
mod bsl;
pub mod cli;
mod error;
mod server;
mod session;
mod tools;
mod util;
pub use server::Server;
mod ollama;
mod tui;
