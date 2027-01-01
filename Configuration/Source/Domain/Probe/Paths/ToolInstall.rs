//! # Common::Probe::ToolInstall: the tool install-root table
//!
//! ## Contract
//!
//! - `Shape::Table::Const:&[Shape::Root::ShapeRootRow]`: every hand-authored tool
//!   install root, keyed by `Tool` and classified by `Shape::Kind::Enum`
//!   (`Absolute`, `HomeRelative`, `EnvDir` with env var name and `$HOME`
//!   fallback, `ResourceRelative`, `ExecutableRelative`).
//! - `Query::Rows::Fn(Tool) -> impl Iterator<Item=&'static
//!   Shape::Root::ShapeRootRow>`: the rows for one tool in probe order;
//!   `Query::FirstDir::Fn(Tool)` resolves the first row to a directory.
//! - `Query::Dir::Fn(Row) -> Option<PathBuf>`: resolves a directory row,
//!   preferring the env var for `EnvDir` rows and falling back to `$HOME` +
//!   fallback name.
//! - `Query::ShippedResource::Fn(Name)` / `Query::ShippedSidecar::Fn(Name)`:
//!   the platform-selected bundled relative path and sidecar filename for a
//!   Node executable name.
//! - `MUST` each `Try*.rs` probe read its rows here, never re-list a path or
//!   env var name (mechanism: `Query::Rows::Fn` iterates
//!   `Shape::Table::Const`).
//!
//! ## Limits
//!
//! - Does not check existence, executability or versions; probes do that.
//! - Does not order probes across tools; `ResolveUncached` owns the ladder.
//!
//! Because: Mountain's NodeResolver carried these literals by hand; one table
//! keeps every Element's copy from drifting.

/// tool keys and the home environment variable name
pub mod Environment;

/// install-root anchoring kind, row shape and table
pub mod Shape;

/// table lookup, directory resolution and shipped-path helpers
pub mod Query;
