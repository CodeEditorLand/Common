//! # Surface::Path::Extract: path and tile-id extractors and their shared helper

/// Surface id from a manual source file path.
pub mod FromSource;

/// Table id from a Rest-generated file path.
pub mod FromRest;

/// Surface id from a tile id; `None` unless it starts with `<Element>/`.
pub mod FromTile;

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix.
mod FromTree;
