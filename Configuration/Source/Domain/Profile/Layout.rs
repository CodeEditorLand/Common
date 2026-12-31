//! # Common::Profile::Layout: the one typed path-layout owner
//!
//! ## Contract
//!
//! - `Table::Rows::All`: the one typed path-layout table. Every storage,
//!   runtime, build, manifest and test-output path the product names is a `Row
//!   { Entry, Category, Base, Relative }`; a relative fragment is written only
//!   there.
//! - `Entry`: the closed set of path entries; `Entry::All` lists every entry
//!   and `Entry::Key` is its generated TypeScript constant name.
//! - `Resolve::Relative(Entry)` / `Resolve::BaseOf(Entry)` / `Resolve::Join`:
//!   the typed lookup that derives every named constant at compile time.
//! - `Validate::Fn() -> Result<(), String>`: refuses a missing or duplicate
//!   entry, an absolute/backslash/trailing-slash/`.`/`..` relative path and a
//!   base that disagrees with the row's category and entry.
//! - `Project::Fn() -> String`: renders the one generated TypeScript projection
//!   `Element/Common/TypeScript/Generated/PathLayout.ts` (rows, constants,
//!   bases, categories and `ValidatePathLayout`) from the same table; the
//!   generated-output freshness gate enforces the checked-in projection.
//! - `Table::Dirs::Const`, `Table::Files::Const` and `Table::Resources::Const`:
//!   the startup directory, seed-file and default-profile resource tables, each
//!   row derived from `Table::Rows::All`.
//! - `Storage::*`, `File::*`, `Build::*`, `Manifest::*`, `Runtime::*`,
//!   `Home::*`, `Product::*` and `TestOutput::*`: the named constants, each
//!   derived from the one table (no duplicate literal).
//! - `MUST` every path be relative to its `Base` (app-data, `<app-data>/User`,
//!   a workspace storage directory, the home directory or the repository root),
//!   with no leading slash, so a consumer joins it once.
//! - `MUST` the home-scoped data directory leaf derive from
//!   `Common::Generated::ProductIdentity::ProductDataFolderName` through
//!   `Product::DataFolderName`; `MUST` build paths be repository-relative so
//!   the build plan (`land.build-plan/1`) and generators resolve the same rows.
//!
//! ## Limits
//!
//! - Does not resolve absolute roots (app-data, home, repository) or create
//!   anything; `Binary::Main::AppLifecycle` owns the runtime writes and the
//!   build/test owners own their writes.
//! - Does not include route-specific directories below `Target/` that the build
//!   plan derives from a route descriptor, nor the Tauri production and store
//!   override manifests.
//! - Substrate crates that cannot depend on Common keep their own path
//!   literals; consumers in Element crates use this owner.
//!
//! Because: the startup layout and the build/test paths were named in several
//! Elements; one typed table lets every Element name the same path and lets
//! Rust and TypeScript share one projection.

/// startup directory, seed-file, resource and typed path-row tables
pub mod Table;

/// profile and memento storage path fragments
pub mod Storage;

/// settings, keybindings, global-state and trust file names
pub mod File;

/// the typed row, base, category and entry definitions
pub mod Row;

/// derive a path and its base from the one table
pub mod Resolve;

/// validate the one table
pub mod Validate;

/// render the generated TypeScript projection
pub mod Project;

/// repository-relative build and generated paths
pub mod Build;

/// repository-relative authored manifests
pub mod Manifest;

/// app-data runtime path fragments
pub mod Runtime;

/// home-scoped path fragments
pub mod Home;

/// product-identity-derived path fragments
pub mod Product;

/// repository-relative test and verification outputs
pub mod TestOutput;

pub use Row::{Base, Category, Entry};

#[cfg(test)]
#[path = "Layout/Test.rs"]
mod Test;
