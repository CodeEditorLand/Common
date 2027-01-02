//! # Telemetry::Schema::Vocabulary: the closed telemetry vocabularies and tier list
//!
//! ## Contract
//!
//! - `Privacy`, `Severity`, `PropertyType`, `EventKind` and `Refusal` are
//!   closed enums declared through `Carrier::Define_Closed_Enum!`; each enum
//!   leaf declares an `AsStr` method leaf with its canonical lowercase word.
//! - `Tier::Const` is the closed list of tiers accepted in `{tier}` templates.
//!
//! ## Limits
//!
//! - Pure vocabulary; no I/O, no state.

/// privacy class of an event or property
#[path = "Vocabulary/Privacy.rs"]
pub mod Privacy;

/// severity class of an event
#[path = "Vocabulary/Severity.rs"]
pub mod Severity;

/// declared value type of a property
#[path = "Vocabulary/PropertyType.rs"]
pub mod PropertyType;

/// kind of emitted telemetry record
#[path = "Vocabulary/EventKind.rs"]
pub mod EventKind;

/// why an event or property set was refused
#[path = "Vocabulary/Refusal.rs"]
pub mod Refusal;

/// closed list of tiers accepted in tier templates
#[path = "Vocabulary/Tier.rs"]
pub mod Tier;
