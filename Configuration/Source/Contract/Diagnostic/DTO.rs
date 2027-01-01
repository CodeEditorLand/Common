//! # Diagnostic::DTO: diagnostic-collection data transfer objects
//!
//! ## Contract
//!
//! - `DiagnosticChangeEvent::DTODiagnosticChangeEvent`: the URIs whose
//!   diagnostics changed in one `languages.onDidChangeDiagnostics`
//!   notification, fields serialised `camelCase`.
//! - `DiagnosticCollection::DTODiagnosticCollection`: the observable state of
//!   one `languages.createDiagnosticCollection` collection (`Handle`, `Name`
//!   and `EntryCount`), fields serialised `camelCase`.
//! - `MarkerData::DTOMarkerData`: the `IMarkerData`-compatible marker wire
//!   shape (`severity`, one-based start/end line and column, `message`,
//!   `source`, `code`, `modelVersionId`, `relatedInformation`, `tags`,
//!   `origin`), fields serialised `camelCase` with the optional fields omitted
//!   when `None` and an empty `Message` omitted; owns marker construction and
//!   position/source validation so every Element shares one marker
//!   implementation.
//! - `MarkerSeverity::DTOMarkerSeverity`: the numeric VS Code marker severity
//!   wire values.
//! - `MUST` keep `URIs` as string URIs so the event payload stays a flat
//!   serializable carrier (mechanism: `Vec<String>` field).
//!
//! ## Limits
//!
//! - Does not hold the diagnostics themselves: `Diagnostic::Manager` owns the
//!   entry map and the `GetAllDiagnostics` read.

/// The URIs whose diagnostics changed.
#[path = "DTO/DiagnosticChangeEvent.rs"]
pub mod DiagnosticChangeEvent;

/// One diagnostic collection.
#[path = "DTO/DiagnosticCollection.rs"]
pub mod DiagnosticCollection;

/// One diagnostic marker, compatible with VS Code's `IMarkerData`.
///
/// The one diagnostic marker wire payload: 1-based start/end positions plus
/// optional source, code, model version, related information, tags and
/// reporting origin.
#[path = "DTO/MarkerData.rs"]
pub mod MarkerData;

/// Marker severity levels aligned with VS Code's numeric wire values.
#[path = "DTO/MarkerSeverity.rs"]
pub mod MarkerSeverity;
