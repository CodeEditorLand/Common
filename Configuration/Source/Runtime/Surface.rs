//! # Common::Surface: the single surface identity and path owner
//!
//! ## Contract
//!
//! - `Identity`: validates and classifies surface ids
//!   (`VSCodeAPI/<namespace>/<member>`, `ExtHostRPC/<Shape>[/$<method>]`,
//!   `MainThreadRPC/<Shape>[/$<method>]`, `Node/<builtin>`,
//!   `VSCode/<module-path>/<Symbol>/<member>` and `Other`).
//! - `Path`: owns the tree roots (`SourceRoot`, `GeneratedRoot`,
//!   `SurfaceGeneratedRoot`, `SurfaceOverrideRoot`, `RestGeneratedRoot`), the
//!   file builders (`SourceFile`, `RestFile`, `TileID`) and their `FromSource`,
//!   `FromRest` and `FromTile` extractors.
//! - `MUST` keep every consumer spelling these ids and paths through this
//!   module instead of a local literal.
//! - Refuses malformed known-prefix ids with `Err(String)` and paths outside
//!   their tree with `None` (mechanism: `Result`/`Option`).
//!
//! ## Limits
//!
//! - Pure string grammar and paths: does not check filesystem existence.
//! - `Other` accepts any non-empty id without whitespace or control characters;
//!   it does not verify an upstream symbol.
//!
//! Because: Maintain, Mountain and the generated-table gates must spell the
//! same surface ids and tree paths, so one owner keeps them from drifting.

/// The surface id grammar and validator.
pub mod Identity;

/// The tree path scheme, its builders and extractors.
pub mod Path;
