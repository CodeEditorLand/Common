//! # Common::Test::TransportManifest::Catalog: catalog lookup and refusal tests

/// Catalog lookups resolve rows by id, numeric id, kind, owner, priority,
/// wire, channel and method.
#[path = "Catalog/Catalog_Lookups.rs"]
mod Catalog_Lookups;

/// `Catalog::New` refuses a manifest that fails validation.
#[path = "Catalog/Catalog_Refuses_Invalid_Manifests.rs"]
mod Catalog_Refuses_Invalid_Manifests;
