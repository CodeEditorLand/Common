//! # Surface::Path::Build: file, module and tile-id builders

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub mod SourceFile;

/// Mountain's generated file for `Surface`:
/// `Configuration/Generated/Surface/<Surface>.rs`.
pub mod GeneratedFile;

/// Mountain's override file for `Surface`:
/// `Configuration/Override/Surface/<Surface>.rs`.
pub mod OverrideFile;

/// Rest-generated table file: `Configuration/Generated/Rest/<Table>.rs`.
pub mod RestFile;

/// Generated file for `Element` under its Water root:
/// `Configuration/Generated/Surface/<Surface>.rs` for Mountain and
/// `Configuration/Generated/<Surface>.rs` for Cocoon/Vine.
pub mod ElementGeneratedFile;

/// Module identifier for `Surface` in a `Module.rs` index: the surface with
/// `/` replaced by `_`.
pub mod Module;

/// Tile id for `Surface` under `Element`: `<Element>/<Surface>`.
pub mod TileID;
