//! Terminal image rendering utilities for ratatui applications.
//!
//! - [`graphics`]: image protocol detection (kitty / sixel / iTerm2 / off) and cell pixel size.
//! - [`terminal`]: raw mode and alternate screen setup with a panic-safe, kitty-aware teardown.
//! - [`strokes`]: a built-in stroke font (digits and a few capital letters) drawn with `tiny-skia`.
//! - [`image_cache`]: reuse of built image protocols and placement that keeps text off image cells.
//! - [`version`]: `v0.1.0 (abc1234)` formatting.
//!
//! The crate carries no user-facing text: reasons are enums and each application supplies its own
//! wording. It grew out of the rs-games terminal games.

#![warn(missing_docs)]

pub mod graphics;
pub mod image_cache;
pub mod strokes;
pub mod terminal;
pub mod version;
