//! Core game logic for the Rust Poker prototype.
//!
//! This module contains the primary game abstractions:
//! - `deck` — card and deck utilities
//! - `player` — player state and helpers
//! - `table` — game table, betting flow, and pot handling
//! - `hand_eval` — hand-ranking and evaluation routines

pub mod deck;
pub mod hand_eval;
pub mod player;
pub mod table;

pub use deck::*;
pub use hand_eval::*;
pub use player::*;
pub use table::*;
