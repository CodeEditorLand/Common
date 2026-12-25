//! # Telemetry::EmitOTLPSpan::Endpoint::Test: endpoint splitter tests
//!
//! ## Contract
//!
//! - `SplitsHostAndDefaultPath`, `KeepsAnExplicitPath`,
//!   `TreatsABareHostAsPlaintext`, `TrailingSlashUsesTheDefaultPath`,
//!   `RefusesTLS`: the splitter keeps the host and path, defaults the path to
//!   `/v1/traces`, treats a bare host as plaintext and refuses `https://`.

mod SplitsHostAndDefaultPath;

mod KeepsAnExplicitPath;

mod TreatsABareHostAsPlaintext;

mod TrailingSlashUsesTheDefaultPath;

mod RefusesTLS;
