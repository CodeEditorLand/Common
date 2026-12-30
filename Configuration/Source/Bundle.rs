//! # Bundle: the one resource-table, asset-graph and host-entry owner
//!
//! ## Contract
//!
//! - `AssetGraph`: one typed node per materialized file with path, kind,
//!   MIME, route, bytes and optional SHA-256, its canonical digest and its
//!   reader/writer/validator.
//! - `ResourceTable`: the typed `land.rest.resource-table.v1` document, its
//!   classifier, collector, digest, reader, writer, validator, materializer and
//!   the deterministic Rust/TypeScript constant renderers (`Render::Runtime`
//!   emits Mountain's `ResourcePath.rs`).
//! - `Workbench::Entries`: the authored working boot-entry names and constants.
//! - `Manifest::Model::File`: the one declared manifest file row.
//! - `Resource_Key`: the Tauri resource key of one repository-relative source.
//!
//! ## Limits
//!
//! - Metadata only: the table and graph never embed resource bytes.
//! - Moved here from the Rest Bundle so Rest, Maintain and MountainComposition
//!   share one owner without Rest in the Mountain build-script graph.

pub mod AssetGraph;

pub mod Manifest;

pub mod ResourceKey;

pub mod ResourceTable;

pub mod Workbench;
