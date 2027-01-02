//! # Surface::Path: the single tree path scheme
//!
//! ## Contract
//!
//! - Constants: `Roots::Root::Const` (`Configuration`),
//!   `Roots::SourceRoot::Const` (`Configuration/Source`),
//!   `Roots::GeneratedRoot::Const` (`Configuration/Generated`, the shared
//!   generated-tree root), `Roots::SurfaceGeneratedRoot::Const`
//!   (`Configuration/Generated/Surface`), `Roots::SurfaceOverrideRoot::Const`
//!   (`Configuration/Override/Surface`) and `Roots::RestGeneratedRoot::Const`
//!   (`Configuration/Generated/Rest`).
//! - `Build::SourceFile::Fn(<Surface>)`, `Build::RestFile::Fn(<Table>)` and
//!   `Build::TileID::Fn(<Element>, <Surface>)`: build the manual source,
//!   Rest-generated table and tile-id spellings.
//! - `Extract::FromSource::Fn`, `Extract::FromRest::Fn` and
//!   `Extract::FromTile::Fn`: extract the surface or table id from a path or
//!   tile id and round-trip every builder.
//! - `MUST` keep one spelling of every root, the `.rs` suffix and the
//!   `<Element>/<Surface>` tile prefix.
//! - Refuses paths outside the tree, paths without a `.rs` suffix and empty
//!   surfaces with `None` (mechanism: `strip_*`/`match`);
//!   `Extract::FromTile::Fn` refuses an id without the `<Element>/` prefix or
//!   with an empty surface (mechanism: `strip_prefix`/`then_some`).
//!
//! ## Limits
//!
//! - Does not check filesystem existence or validate surface characters; the
//!   surface grammar lives in `Identity`.
//! - Does not spell the fixed generated table files under
//!   `Configuration/Generated/Surface` or Mountain's override rows under
//!   `Configuration/Override/Surface`; Maintain's generated-table owners
//!   (`Maintain.Codegen.Transport` for the `SurfaceDescriptor` transport
//!   projection, `Maintain.Codegen.Protocol` and
//!   `Maintain.Codegen.LanguageFeatureSurface`) own those paths.
//!
//! Because: Maintain's build pipeline, Mountain's tile paths and the
//! generated-table gates must spell the same roots, source/table paths and
//! tile id, so deriving them here keeps one spelling instead of a literal in
//! each consumer.

/// tree roots
pub mod Roots;

/// file and tile-id builders
pub mod Build;

/// path and tile-id extractors and their shared helper
pub mod Extract;
