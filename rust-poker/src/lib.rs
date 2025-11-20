//! Rust Poker library entry point.
//!
//! This crate exposes the `core` game logic and the `network` layer used by
//! the server and clients. Small CLI rendering helpers are provided in `cli`.

#[path = "cli.rs"]
pub mod cli;
pub mod core;
pub mod network;

// Re-export core and network for easier imports by binaries and tests.
pub use core::*;
pub use network::*;
