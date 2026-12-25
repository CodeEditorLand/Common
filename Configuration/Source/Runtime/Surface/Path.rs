//! # Surface::Path: the single tree path scheme
//!
//! ## Contract
//!
//! - Constants: `Roots::Root::Const` (`Configuration`),
//!   `Roots::SourceRoot::Const` (`Configuration/Source`),
//!   `Roots::GeneratedRoot::Const` (`Configuration/Generated`, the Cocoon/Vine
//!   Water root), `Roots::WaterGeneratedRoot::Const`
//!   (`Configuration/Generated/Water`), `Roots::WaterOverrideRoot::Const`
//!   (`Configuration/Override/Water`) and `Roots::RestGeneratedRoot::Const`
//!   (`Configuration/Generated/Rest`).
//! - `Build::SourceFile::Fn(<Surface>)`, `Build::GeneratedFile::Fn(<Surface>)`,
//!   `Build::OverrideFile::Fn(<Surface>)`, `Build::RestFile::Fn(<Table>)`,
//!   `Build::ElementGeneratedFile::Fn(<Element>, <Surface>)`,
//!   `Build::Module::Fn(<Surface>)` and `Build::TileID::Fn(<Element>,
//!   <Surface>)`: build the manual, Water-generated, Water-override,
//!   Rest-generated, per-Element generated, module and tile-id spellings.
//! - `Extract::FromSource::Fn`, `Extract::FromGenerated::Fn`,
//!   `Extract::FromOverride::Fn`, `Extract::FromRest::Fn`,
//!   `Extract::FromElementGenerated::Fn`, `Extract::FromFile::Fn` and
//!   `Extract::FromTile::Fn`: extract the surface or table id from a path or
//!   tile id and round-trip every builder.
//! - `MUST` keep one spelling of every root, the `.rs` suffix and the
//!   `<Element>/<Surface>` tile prefix.
//! - Refuses paths outside the tree, paths without a `.rs` suffix, empty
//!   surfaces, and `Build::Module::Fn`/`Matrix`/`ILanguageFeaturesService`
//!   table files in the Generated, Override and Element-generated trees with
//!   `None` (mechanism: `strip_*`/`match`); `Extract::FromTile::Fn` refuses an
//!   id without the `<Element>/` prefix or with an empty surface (mechanism:
//!   `strip_prefix`/`then_some`).
//!
//! ## Limits
//!
//! - Does not check filesystem existence or validate surface characters; the
//!   surface grammar lives in `Identity`.
//! - `Extract::FromSource::Fn` does not refuse index-like names; only the
//!   generated trees refuse the table files.
//! - `Extract::FromFile::Fn` tries Source, then Generated, then Override;
//!   callers needing Rest or Override-first lookup precedence must call the
//!   specific extractor.
//!
//! Because: Water, the build script and ProviderLookup must spell the same
//! paths and tile id, so deriving them here keeps one spelling instead of a
//! literal in each consumer.

/// tree roots and the generated-root selector
pub mod Roots;

/// file, module and tile-id builders
pub mod Build;

/// path and tile-id extractors and their shared helper
pub mod Extract;
