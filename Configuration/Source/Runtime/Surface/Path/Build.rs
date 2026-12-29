//! # Surface::Path::Build: file and tile-id builders

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub mod SourceFile;

/// Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`.
pub mod RestFile;

/// Tile id for `Surface` under `Element`: `<Element>/<Surface>`.
pub mod TileID;
