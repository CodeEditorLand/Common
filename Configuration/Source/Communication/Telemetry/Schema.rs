//! # Telemetry::Schema: the one authored telemetry schema for every Element
//!
//! ## Contract
//!
//! - `Row::Event::Table::Const` is the closed table of first-party telemetry
//!   events: stable wire id, generated Rust/TS variant, kind (span, event or
//!   browser mark), severity, privacy class, OTel span name, 1DS event name and
//!   typed properties. `Mark::Table::Const` is the closed table of `land:*`
//!   browser performance marks that Sky's OTel bridge exports as spans.
//! - `Validate::Table::Fn` refuses duplicate ids or variants, empty names,
//!   malformed property keys and duplicate property keys (mechanism: `Result`).
//! - `Validate::Event::Fn(ID, Properties)` refuses unknown events, unknown
//!   properties, missing required properties and values that do not match the
//!   declared type (mechanism: `Refusal`).
//! - `Render::Rust::Fn`, `Render::TypeScript::Fn` and
//!   `Render::TypeScriptConstants::Fn` are pure functions of this table;
//!   Common's build script validates the schema, writes all checked-in
//!   projections and reruns when this file and its leaf tree change. The
//!   projections share one packed string pool, parallel `u16` columns and const
//!   `fn` builders instead of per-row literals; the compact
//!   `TelemetrySchema/Constants.ts` module carries the event and property
//!   constants and is re-exported by the main TypeScript projection.
//! - `Provenance::Digest::Fn` is the FNV-1a 64-bit provenance stamp carried in
//!   both generated projections.
//! - Wire identifiers are a frozen external contract: `ID`, `OTelName` and
//!   `OneDSName` are emitted verbatim over OTLP/1DS and matched by name in the
//!   Maintain performance catalog and external dashboards, so historical
//!   lowercase slugs such as `lifecycle:config:initialize` and
//!   `mountain:exthost:request` are preserved verbatim. The generated Rust/TS
//!   `Variant` names and property constants follow `work-naming`
//!   (`LifecycleConfigurationInitialize`, `MountainExtensionHostRequest`,
//!   `ExtHostMethod`); renaming a wire identifier requires an explicit
//!   compatibility/migration decision, not a naming pass.
//!
//! ## Limits
//!
//! - Pure `std` only: no I/O, no clock, no serialization crate; the build
//!   script owns writing the rendered files.
//! - Privacy classes are classification only; consent stays with
//!   `Telemetry::Allowed` and the runtime configuration.
//! - Dynamic rows carry `{tier}` or `{command}`; `Lookup::Event::Fn` matches
//!   them against the closed `Vocabulary::Tier::Const` list or a non-empty wire
//!   command.
//!
//! ## Categories
//!
//! - `Identity` owns the schema version and owner constants.
//! - `Vocabulary` owns the closed Privacy, Severity, PropertyType, EventKind
//!   and Refusal enums plus the closed Tier list.
//! - `Row` owns the Property and Event row shapes and the authored event table;
//!   `Construct` owns the private typed row constructors.
//! - `Mark` owns the closed browser performance mark table and its mark
//!   property helpers; `Name` owns the generated variant and OTel span name
//!   builders.
//! - `Validate` owns authored-schema and event property validation; `Lookup`
//!   owns exact and templated event and mark resolution.
//! - `Provenance` owns the FNV-1a digest; `Render` owns the pure Rust and
//!   TypeScript projection renderers and their private packing and writer
//!   helpers.
//!
//! Schema index: this file declares its children only.

/// the telemetry schema version and owner identifiers
#[path = "Schema/Identity.rs"]
pub mod Identity;

/// the closed telemetry vocabularies and tier list
#[path = "Schema/Vocabulary.rs"]
pub mod Vocabulary;

/// the authored property and event row shapes and event table
#[path = "Schema/Row.rs"]
pub mod Row;

/// the closed browser performance mark table and its property helpers
#[path = "Schema/Mark.rs"]
pub mod Mark;

/// private typed row constructors for the authored tables
#[path = "Schema/Construct.rs"]
mod Construct;

/// authored-schema and event property validation
#[path = "Schema/Validate.rs"]
pub mod Validate;

/// exact and templated event and mark id lookup
#[path = "Schema/Lookup.rs"]
pub mod Lookup;

/// generated variant and OTel span name builders
#[path = "Schema/Name.rs"]
pub mod Name;

/// FNV-1a provenance digest over the authored rows
#[path = "Schema/Provenance.rs"]
pub mod Provenance;

/// pure renderers for the generated Rust and TypeScript projections
#[path = "Schema/Render.rs"]
pub mod Render;
