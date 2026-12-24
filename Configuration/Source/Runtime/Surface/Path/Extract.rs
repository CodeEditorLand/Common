//! # Surface::Path::Extract: path and tile-id extractors and their shared helper

/// Surface id from a manual source file path.
pub mod FromSource;

/// Surface id from Mountain's generated file path; refuses the tree's index
/// files.
pub mod FromGenerated;

/// Surface id from Mountain's override file path; refuses the tree's index
/// files.
pub mod FromOverride;

/// Table id from a Rest-generated file path.
pub mod FromRest;

/// Surface id from `Element`'s generated file path; refuses the tree's index
/// files.
pub mod FromElementGenerated;

/// Surface id from a file in the Source, Generated or Override tree.
pub mod FromFile;

/// Surface id from a tile id; `None` unless it starts with `<Element>/`.
pub mod FromTile;

/// Extracts the surface id under `Prefix`, requiring a `/` separator and `.rs`
/// suffix, and optionally refusing index names.
mod FromTree;
