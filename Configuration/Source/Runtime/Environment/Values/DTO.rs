//! # Environment::Values::DTO: `env` namespace data transfer objects
//!
//! ## Contract
//!
//! - `UIKind::DTOUIKind`: fixed discriminant enum mirroring VS Code's `UIKind`.
//! - `LogLevel::DTOLogLevel`: fixed discriminant enum mirroring VS Code's
//!   `LogLevel::DTOLogLevel`.
//! - `TelemetryConfiguration::DTOTelemetryConfigurationRow`: serializable
//!   telemetry state, fields serialised `camelCase`.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate or persist telemetry consent: the host owns it.

/// The kind of UI the extension host runs in.
pub mod UIKind;

/// The extension host log level.
pub mod LogLevel;

/// The telemetry configuration the extension host exposes.
pub mod TelemetryConfiguration;
