//! # InitData: the typed extension-host InitData defaults shared by Mountain and Cocoon
//!
//! ## Contract
//!
//! - `Defaults::Rows`: the one authored `InitData` defaults table (12 rows:
//!   field path, typed value and reason) shared by Mountain's
//!   `ConstructExtensionHostInitializationData` builder and Cocoon's generated
//!   `Protocol/Tiles/Value/InitDataDefaults.ts` projection.
//! - `Project::TypeScript()` renders the Cocoon projection bytes through
//!   `Syntactic::TypeScript::Emit` from `Defaults::Rows`; no second hand table.
//!   The Maintain `Codegen InitData` verb writes the projection to Cocoon
//!   (`cargo run -q -p Maintain -- Codegen InitData`); never hand-edit it.
//!
//! ## Limits
//!
//! - Pure typed data and a renderer: the payload assembly, product resolution
//!   and runtime overrides stay with Mountain and Cocoon.

/// The explicit `InitData` defaults rows and typed constants.
pub mod Defaults;

/// The generated Cocoon TypeScript defaults projection renderer.
pub mod Project;
