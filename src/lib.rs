//! Terminal image rendering parts shared by the rs-games terminal games.
//!
//! - [`graphics`]: image protocol detection (kitty / sixel / iTerm2 / off) and cell pixel size.
//! - [`terminal`]: raw mode and alternate screen setup with a panic-safe, kitty-aware teardown.
//! - [`strokes`]: a built-in stroke font (digits and a few capital letters) drawn with `tiny-skia`.
//! - [`image_cache`]: reuse of built image protocols and placement that keeps text off image cells.
//! - [`version`]: `v0.1.0 (abc1234)` formatting.
//!
//! The crate carries no user-facing text: reasons are enums and each game words them.

#![warn(missing_docs)]

pub mod graphics;
pub mod image_cache;
pub mod strokes;
pub mod terminal;
pub mod version;
