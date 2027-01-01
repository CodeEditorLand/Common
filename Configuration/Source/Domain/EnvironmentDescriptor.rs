//! # Common::EnvironmentDescriptor: the typed host environment descriptor and its TypeScript projection
//!
//! ## Contract
//!
//! - `Schema::EnvironmentDescriptorSchema`: the one typed
//!   `LandEnvironmentDescriptor` shared by Mountain's `GetEnvironmentPaths` and
//!   the Wind/Cocoon consumers; `Schema::Const` is the schema identifier
//!   `Land.EnvironmentDescriptor/1`; `Schema::Fields` pairs every wire field
//!   name with its TypeScript projection kind in wire order.
//! - `Project::Fn() -> String`: renders the one generated TypeScript projection
//!   (`Element/Common/TypeScript/Generated/EnvironmentDescriptor.ts`) from
//!   `Schema` and `Common::Profile::Layout`: the typed
//!   `LandEnvironmentDescriptor` interface, the ordered wire keys, the
//!   `ProjectEnvironmentDescriptor` decoder, the degraded descriptor builder,
//!   and the default-profile identity, directories and resources.
//! - `MUST` own the one schema, field and decoder tables here; Mountain's
//!   `EnvironmentDescriptor::Resolve` resolves the descriptor through this
//!   shared owner and Maintain Codegen EnvironmentDescriptor renders through
//!   `Project::Fn` through the declared Common dependency (no `#[path]`
//!   cross-Element source inclusion).
//! - `MUST` emit deterministic bytes so the checked-in projection is
//!   byte-identical (mechanism: pure `String` push order, no map iteration).
//!
//! ## Limits
//!
//! - Does not resolve runtime paths or create directories; Mountain's
//!   `EnvironmentDescriptor::Resolve` owns resolution.
//! - Does not write the projection; Maintain Codegen EnvironmentDescriptor
//!   writes the bytes verbatim and the generated-output freshness gate enforces
//!   the checked-in projection (no source-text drift test).

/// The typed host environment descriptor schema and field table.
pub mod Schema;

/// Render the generated TypeScript projection.
pub mod Project;
