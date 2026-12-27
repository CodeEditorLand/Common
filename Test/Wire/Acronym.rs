//! # Common::Test::Wire::Acronym: acronym wire-name guards
//!
//! ## Contract
//!
//! - `URI_Fields_Use_CamelCase_And_Accept_Legacy`: `URI` fields serialize as
//!   `uri`/`oldUri`/`newUri` and accept `uRI`/`oldURI`/`newURI`.
//! - `ID_Fields_Use_CamelCase_And_Accept_Legacy`: `ID` fields serialize as `id`
//!   and accept `iD`.
//! - `Plural_Acronym_Fields_Use_CamelCase`: `URIs` serializes as `uris` and
//!   accepts `uRIs`.
//! - `Acronym_Fields_Are_Explicitly_Renamed_And_Aliased`: every acronym-named
//!   field in the audited DTO sources carries an explicit `serde(rename)` with
//!   the camelCase spelling and an `alias` for the legacy spelling.

#[path = "Acronym/URI_Fields_Use_CamelCase_And_Accept_Legacy.rs"]
pub mod URI_Fields_Use_CamelCase_And_Accept_Legacy;

#[path = "Acronym/ID_Fields_Use_CamelCase_And_Accept_Legacy.rs"]
pub mod ID_Fields_Use_CamelCase_And_Accept_Legacy;

#[path = "Acronym/Plural_Acronym_Fields_Use_CamelCase.rs"]
pub mod Plural_Acronym_Fields_Use_CamelCase;

#[path = "Acronym/Acronym_Fields_Are_Explicitly_Renamed_And_Aliased.rs"]
pub mod Acronym_Fields_Are_Explicitly_Renamed_And_Aliased;
