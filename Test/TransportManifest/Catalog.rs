//! # Common::Test::TransportManifest::Catalog: catalog lookup and refusal tests

/// Catalog lookups resolve rows by id, numeric id, kind, owner, priority,
/// wire, channel and method.
mod Catalog_Lookups;

/// `Catalog::New` refuses a manifest that fails validation.
mod Catalog_Refuses_Invalid_Manifests;
